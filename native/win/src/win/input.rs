//! Synthetic key presses: combos for the `key` op, Ctrl+V for paste, and the Start-menu mask.

use crate::combo::{Combo, Mod, Vk};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, VIRTUAL_KEY,
};

/// Tags Bob's own key events ("MINI", as on the Mac).
const MARK: usize = 0x4D49_4E49;

fn key(code: u16, extended: bool, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: VIRTUAL_KEY(code), wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: MARK },
        },
    }
}

fn send(inputs: &[INPUT]) -> Result<(), String> {
    // SAFETY: `inputs` is a valid slice of INPUT structs and cbsize is their size.
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        // Another app's input lock can refuse it. A block by UIPI (an app running as administrator) is not
        // reported at all: SendInput still counts the keys as sent.
        Err("Windows refused the keystrokes".into())
    }
}

fn combo_inputs(mods: &[Mod], k: Vk) -> Vec<INPUT> {
    let mut v: Vec<INPUT> = mods.iter().map(|m| key(m.vk(), m.vk() == 0x5B, false)).collect();
    v.push(key(k.code, k.extended, false));
    v.push(key(k.code, k.extended, true));
    v.extend(mods.iter().rev().map(|m| key(m.vk(), m.vk() == 0x5B, true)));
    v
}

/// Presses a combo `times` times, like the Mac helper's `key` op.
pub(crate) fn press(c: &Combo, times: u32) -> Result<(), String> {
    let k = c.key.ok_or("no key in that combo")?;
    let inputs = combo_inputs(&c.mods, k);
    for i in 0..times {
        if i > 0 {
            sleep(Duration::from_millis(12));
        }
        send(&inputs)?;
    }
    Ok(())
}

/// Ctrl+V.
pub(crate) fn paste_keys() -> Result<(), String> {
    send(&combo_inputs(&[Mod::Ctrl], Vk { code: 0x56, extended: false }))
}

/// An unassigned key (0xE8) pressed and let go while Win is down, so that letting go of Win does not open
/// Start: Windows opens it only when Win went down and up with nothing in between.
pub(crate) fn mask_start_menu() {
    let _ = send(&[key(0xE8, false, false), key(0xE8, false, true)]);
}

/// Waits until you have let go of Ctrl, Shift, Alt and Win, so Bob's Ctrl+V is not read as Win+V (the
/// clipboard history) or Ctrl+Shift+V. Gives up after `limit`.
pub(crate) fn wait_for_hands_off(limit: Duration) -> Result<(), String> {
    const MODS: [i32; 5] = [0x10, 0x11, 0x12, 0x5B, 0x5C];
    let until = Instant::now() + limit;
    loop {
        // SAFETY: GetAsyncKeyState only reads global key state.
        if !MODS.iter().any(|&vk| (unsafe { GetAsyncKeyState(vk) }) < 0) {
            return Ok(());
        }
        if Instant::now() >= until {
            return Err("a modifier key is still held down, so I didn't paste".into());
        }
        sleep(Duration::from_millis(10));
    }
}
