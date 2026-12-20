//! Watches the taskbar's shape once a second and reports it as {"event":"taskbar",...} when it changes,
//! and keeps the pinned island window above the taskbar.
//!
//! The Start and Widgets buttons live inside the taskbar's XAML, so they have no window of their own: UI
//! Automation finds them by AutomationId ("StartButton", "WidgetsButton"). Those ids are what the Windows
//! 11 taskbar is believed to use; `{"op":"taskbar","dump":true}` lists what is really there to check.

use super::send;
use crate::zone::{self, Edge, Rect, Taskbar};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use windows::core::{w, BSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation, IUIAutomationElement, TreeScope_Descendants};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    SHAppBarMessage, SHQueryUserNotificationState, ABM_GETSTATE, ABM_GETTASKBARPOS, APPBARDATA, QUNS_BUSY,
    QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowThreadProcessId, IsWindow, SetWindowPos, HWND_TOPMOST, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
};

const ABS_AUTOHIDE: usize = 1;
const TICK: Duration = Duration::from_secs(1);

static PINNED: AtomicIsize = AtomicIsize::new(0);
static PINNED_PID: AtomicU32 = AtomicU32::new(0);
static LATEST: Mutex<Option<Value>> = Mutex::new(None);

/// Remembers the island's window and puts it on top now.
pub(crate) fn pin(hwnd: isize) -> Result<(), String> {
    let h = HWND(hwnd as *mut _);
    // SAFETY: IsWindow accepts any value.
    if !unsafe { IsWindow(Some(h)) }.as_bool() {
        return Err(format!("no window {hwnd}"));
    }
    let mut pid = 0u32;
    // SAFETY: writes the owning process id.
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    PINNED.store(hwnd, Ordering::Release);
    PINNED_PID.store(pid, Ordering::Release);
    raise();
    Ok(())
}

pub(crate) fn pinned_pid() -> u32 {
    PINNED_PID.load(Ordering::Acquire)
}

/// Puts the pinned window back at the top of the topmost band, without moving, sizing or focusing it.
/// Asynchronous: this runs on the keyboard-hook thread, which must never wait on Electron's UI thread.
pub(crate) fn raise() {
    let h = PINNED.load(Ordering::Acquire);
    if h == 0 {
        return;
    }
    let hwnd = HWND(h as *mut _);
    // SAFETY: z-order only; a window that has gone away is forgotten.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            PINNED.store(0, Ordering::Release);
            return;
        }
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        );
    }
}

/// The last shape seen (what the `taskbar` op answers), or {"mode":"float"} before the first look.
pub(crate) fn latest() -> Value {
    let v = LATEST.lock().unwrap_or_else(|e| e.into_inner()).clone();
    v.unwrap_or_else(|| json!({ "mode": "float", "reason": "not measured yet" }))
}

fn tray() -> Option<HWND> {
    // SAFETY: looks up a window by class.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.ok().filter(|h| !h.is_invalid())
}

fn rect(r: RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

/// TaskbarAl: 0 icons on the left, 1 centred. Missing means the Windows 11 default, centred.
fn centred() -> bool {
    let mut value = 1u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: reads one DWORD into `value`.
    let err = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"),
            w!("TaskbarAl"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    err.is_err() || value != 0
}

fn fullscreen() -> bool {
    // SAFETY: reads the shell's notification state.
    match unsafe { SHQueryUserNotificationState() } {
        Ok(s) => s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE,
        Err(_) => false,
    }
}

fn bstr(r: windows::core::Result<BSTR>) -> String {
    r.map(|b| b.to_string()).unwrap_or_default()
}

struct Buttons {
    uia: IUIAutomation,
    tray: Option<HWND>,
    start: Option<IUIAutomationElement>,
    widgets: Option<IUIAutomationElement>,
    ticks: u32,
}

impl Buttons {
    fn new() -> Option<Self> {
        // SAFETY: COM is initialised (MTA) on this thread before this is called.
        let uia = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok()?;
        Some(Buttons { uia, tray: None, start: None, widgets: None, ticks: 0 })
    }

    fn all(&self, tray: HWND) -> Vec<IUIAutomationElement> {
        // SAFETY: COM calls on this thread's UI Automation object.
        unsafe {
            let Ok(root) = self.uia.ElementFromHandle(tray) else { return vec![] };
            let Ok(cond) = self.uia.CreateTrueCondition() else { return vec![] };
            let Ok(found) = root.FindAll(TreeScope_Descendants, &cond) else { return vec![] };
            let n = found.Length().unwrap_or(0);
            (0..n).filter_map(|i| found.GetElement(i).ok()).collect()
        }
    }

    fn search(&mut self, tray: HWND) {
        for e in self.all(tray) {
            // SAFETY: COM property read.
            let id = bstr(unsafe { e.CurrentAutomationId() });
            if id.eq_ignore_ascii_case("StartButton") {
                self.start = Some(e);
            } else if id.eq_ignore_ascii_case("WidgetsButton") {
                self.widgets = Some(e);
            }
        }
    }

    fn bounds(e: &Option<IUIAutomationElement>) -> Option<Rect> {
        // SAFETY: COM property read; a stale element just errors.
        let r = rect(unsafe { e.as_ref()?.CurrentBoundingRectangle() }.ok()?);
        (r.width() > 0 && r.height() > 0).then_some(r)
    }

    /// The Start and Widgets rectangles, searching again when the taskbar was recreated (Explorer
    /// restarted), when Start is lost, and every 10 s while Widgets is missing (it can be switched on).
    fn read(&mut self, tray: HWND) -> (Option<Rect>, Option<Rect>) {
        self.ticks = self.ticks.wrapping_add(1);
        if self.tray != Some(tray) {
            self.tray = Some(tray);
            self.start = None;
            self.widgets = None;
        }
        let mut start = Self::bounds(&self.start);
        let mut widgets = Self::bounds(&self.widgets);
        if start.is_none() || (widgets.is_none() && self.ticks.is_multiple_of(10)) {
            self.start = None;
            self.widgets = None;
            self.search(tray);
            start = Self::bounds(&self.start);
            widgets = Self::bounds(&self.widgets);
        }
        (start, widgets)
    }
}

fn measure(buttons: &mut Option<Buttons>) -> Value {
    let Some(tray) = tray() else {
        return json!({ "mode": "float", "reason": "no taskbar", "fullscreen": fullscreen() });
    };
    let mut abd = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
    // SAFETY: `abd` is a properly sized APPBARDATA.
    let (pos, state) = unsafe {
        let pos = SHAppBarMessage(ABM_GETTASKBARPOS, &mut abd);
        (pos, SHAppBarMessage(ABM_GETSTATE, &mut abd.clone()))
    };
    if pos == 0 {
        return json!({ "mode": "float", "reason": "taskbar position unknown", "fullscreen": fullscreen() });
    }
    // SAFETY: reads the DPI of the taskbar's monitor.
    let dpi = unsafe { GetDpiForWindow(tray) };
    let (start, widgets) = buttons.as_mut().map_or((None, None), |b| b.read(tray));
    let t = Taskbar {
        bar: rect(abd.rc),
        edge: Edge::from_abe(abd.uEdge),
        autohide: state & ABS_AUTOHIDE != 0,
        centred: centred(),
        start,
        widgets,
        scale: if dpi == 0 { 1.0 } else { f64::from(dpi) / 96.0 },
    };
    let mut v = zone::to_json(&t, &zone::zone(&t));
    v["fullscreen"] = json!(fullscreen());
    v
}

/// Starts the once-a-second watcher.
pub(crate) fn start() {
    thread::spawn(|| {
        // SAFETY: initialises COM for this thread, which keeps it for its whole life.
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut buttons = if com.is_ok() { Buttons::new() } else { None };
        if buttons.is_none() {
            eprintln!("bob-hands: UI Automation unavailable; the island will float above the taskbar");
        }
        loop {
            let v = measure(&mut buttons);
            let changed = {
                let mut last = LATEST.lock().unwrap_or_else(|e| e.into_inner());
                let changed = last.as_ref() != Some(&v);
                *last = Some(v.clone());
                changed
            };
            if changed {
                let mut ev = v;
                ev["event"] = json!("taskbar");
                send(ev);
            }
            raise(); // backstop for anything the foreground hook missed
            thread::sleep(TICK);
        }
    });
}

/// Every element UI Automation sees in the taskbar, to check the AutomationIds on a real machine.
pub(crate) fn dump() -> Result<Value, String> {
    // SAFETY: COM for this short-lived thread.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let b = Buttons::new().ok_or("UI Automation unavailable")?;
    let tray = tray().ok_or("no taskbar")?;
    let list: Vec<Value> = b
        .all(tray)
        .iter()
        .take(200)
        .map(|e| {
            // SAFETY: COM property reads.
            unsafe {
                json!({
                    "id": bstr(e.CurrentAutomationId()),
                    "class": bstr(e.CurrentClassName()),
                    "name": bstr(e.CurrentName()),
                    "rect": e.CurrentBoundingRectangle().map(|r| rect(r).to_json()).unwrap_or(Value::Null),
                })
            }
        })
        .collect();
    Ok(json!({ "elements": list, "shape": latest() }))
}
