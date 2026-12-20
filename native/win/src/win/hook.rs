//! The hook thread: a low-level keyboard hook for hold Ctrl+Win and Esc twice, a foreground-change hook
//! that keeps the island above the taskbar, and a hidden message-only window that owns the clipboard while
//! Bob pastes. All three need a thread that pumps messages, and this one does nothing else, so the
//! keyboard hook always answers fast (Windows drops a low-level hook that keeps it waiting).

use super::{input, send, taskbar};
use crate::hold::{EscTwice, Hold, Key, Out};
use serde_json::json;
use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc;
use std::sync::OnceLock;
use std::thread;
use std::time::Instant;
use windows::core::w;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DispatchMessageW, GetMessageW, KillTimer, SetTimer, SetWindowsHookExW,
    TranslateMessage, EVENT_SYSTEM_FOREGROUND, HC_ACTION, HWND_MESSAGE, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    WH_KEYBOARD_LL, WINDOW_EX_STYLE, WINDOW_STYLE, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_KEYDOWN,
    WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

/// The hidden window that owns the clipboard during a paste (0 until the hook thread has made it).
static CLIP_OWNER: AtomicIsize = AtomicIsize::new(0);

pub(crate) fn clip_owner() -> Option<HWND> {
    match CLIP_OWNER.load(Ordering::Acquire) {
        0 => None,
        h => Some(HWND(h as *mut _)),
    }
}

struct State {
    hold: Hold,
    esc: EscTwice,
    esc_down: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { hold: Hold::new(), esc: EscTwice::default(), esc_down: false });
}

static EPOCH: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u64 {
    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64
}

const VK_CONTROL: i32 = 0x11;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;

fn key_of(vk: u32) -> Key {
    match vk {
        0x11 | 0xA2 | 0xA3 => Key::Ctrl, // VK_CONTROL, VK_LCONTROL, VK_RCONTROL
        0x5B | 0x5C => Key::Win,
        0x1B => Key::Esc,
        other => Key::Other(other),
    }
}

fn physically_down(vk: i32) -> bool {
    // SAFETY: GetAsyncKeyState only reads global key state; any vk value is accepted.
    (unsafe { GetAsyncKeyState(vk) }) < 0
}

fn is_down(key: Key) -> bool {
    match key {
        Key::Ctrl => physically_down(VK_CONTROL),
        Key::Win => physically_down(VK_LWIN) || physically_down(VK_RWIN),
        Key::Esc => physically_down(0x1B),
        Key::Other(vk) => physically_down(vk as i32),
    }
}

fn on_key(vk: u32, down: bool) {
    let key = key_of(vk);
    // The borrow ends before any key is injected, in case Windows calls the hook again for it.
    let step = STATE.with_borrow_mut(|s| {
        if key == Key::Esc {
            if down && !s.esc_down && s.esc.press(now_ms()) {
                send(json!({ "event": "stop" }));
            }
            s.esc_down = down;
        }
        if down && matches!(key, Key::Ctrl | Key::Win) && !s.hold.active() {
            // The key being pressed now is not in the async state yet; earlier ones are.
            s.hold.resync(is_down);
        }
        s.hold.on(key, down)
    });
    if step.mask {
        input::mask_start_menu();
    }
    match step.out {
        Some(Out::Down) => send(json!({ "event": "fn", "down": true })),
        Some(Out::Up) => send(json!({ "event": "fn", "down": false })),
        Some(Out::Cancel) => send(json!({ "event": "fn", "cancel": true })),
        None => {}
    }
}

unsafe extern "system" fn keyboard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for WH_KEYBOARD_LL with HC_ACTION, lparam points at a KBDLLHOOKSTRUCT valid for this call.
        let k = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        // Injected keys (Bob's own paste and Start mask, other automation) are never yours.
        if !k.flags.contains(LLKHF_INJECTED) {
            match wparam.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => on_key(k.vkCode, true),
                WM_KEYUP | WM_SYSKEYUP => on_key(k.vkCode, false),
                _ => {}
            }
        }
    }
    // Never swallow a key: Ctrl+Win shortcuts keep working, Bob only listens.
    // SAFETY: passes the same arguments on, as the hook contract requires.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Clicking the taskbar brings it above every other topmost window, the island included; put the island
/// back on top right away and once more a moment later, after the taskbar has finished raising itself.
unsafe extern "system" fn foreground(
    _hook: HWINEVENTHOOK,
    event: u32,
    _hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if event == EVENT_SYSTEM_FOREGROUND {
        taskbar::raise();
        // SAFETY: a thread timer on this (message-pumping) thread; `later` kills it on its first tick.
        unsafe { SetTimer(None, 0, 150, Some(later)) };
    }
}

unsafe extern "system" fn later(_hwnd: HWND, _msg: u32, id: usize, _time: u32) {
    // SAFETY: `id` is the timer SetTimer made on this thread.
    let _ = unsafe { KillTimer(None, id) };
    taskbar::raise();
}

/// Starts the hook thread and waits until its hooks are in, so failures are reported at startup.
pub(crate) fn start() -> Result<(), String> {
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    thread::spawn(move || {
        let _ = now_ms();
        // SAFETY: plain Win32 calls on this thread; the hooks and the window live until the process exits.
        unsafe {
            let module = GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).ok();
            match CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("bob-hands clipboard"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                module,
                None,
            ) {
                Ok(h) => CLIP_OWNER.store(h.0 as isize, Ordering::Release),
                Err(e) => eprintln!("bob-hands: no clipboard window ({e}); paste will not work"),
            }
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
            let events = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            if events.is_invalid() {
                eprintln!("bob-hands: no foreground hook; the island may slip under the taskbar");
            }
            let _ = tx.send(hook.map(|_| ()).map_err(|e| format!("keyboard hook refused: {e}")));
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
    rx.recv().unwrap_or_else(|_| Err("hook thread died".into()))
}
