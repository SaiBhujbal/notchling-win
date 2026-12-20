//! `info` and `target`: the screen size, and which app your keystrokes go to.

use super::taskbar;
use serde_json::{json, Value};
use std::path::Path;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetSystemMetrics, GetWindow, GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible, SetForegroundWindow, GWL_EXSTYLE, GW_HWNDNEXT, SM_CXSCREEN, SM_CYSCREEN, WS_EX_TOOLWINDOW,
};

pub(crate) fn info(hooked: bool) -> Value {
    // SAFETY: reads system metrics.
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    json!({ "width": w, "height": h, "accessibility": true, "screen": true, "platform": "win32", "hook": hooked })
}

fn pid_of(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    // SAFETY: writes the owning process id into `pid`.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

/// "chrome", "Code", "WINWORD": the program's file name without ".exe".
fn exe_name(pid: u32) -> Option<String> {
    // SAFETY: the handle is closed before returning; the buffer outlives the call that fills it.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&path).file_stem().map(|s| s.to_string_lossy().into_owned())
    }
}

fn title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    // SAFETY: GetWindowTextW writes at most buf.len() units.
    let n = unsafe { GetWindowTextW(hwnd, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// A normal app window: visible, titled, not a tool palette.
fn app_window(hwnd: HWND) -> bool {
    // SAFETY: reads window state.
    unsafe {
        IsWindowVisible(hwnd).as_bool()
            && GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
            && !title(hwnd).is_empty()
    }
}

/// The app in front. If that is Bob himself (you clicked the island), the next app window down is used
/// instead and brought back to the front, like the Mac helper's `target`.
pub(crate) fn target() -> Value {
    // SAFETY: plain window queries.
    let mut hwnd = unsafe { GetForegroundWindow() };
    let mine = [unsafe { GetCurrentProcessId() }, taskbar::pinned_pid()];
    if !hwnd.is_invalid() && mine.contains(&pid_of(hwnd)) {
        let mut next = hwnd;
        loop {
            // SAFETY: walks the z-order; stops at the end.
            match unsafe { GetWindow(next, GW_HWNDNEXT) } {
                Ok(n) if !n.is_invalid() => next = n,
                _ => break,
            }
            if app_window(next) && !mine.contains(&pid_of(next)) {
                // SAFETY: may be refused by Windows' focus rules; harmless if so.
                let _ = unsafe { SetForegroundWindow(next) };
                hwnd = next;
                break;
            }
        }
    }
    if hwnd.is_invalid() {
        return json!({ "app": "none", "pid": 0 });
    }
    let pid = pid_of(hwnd);
    json!({ "app": exe_name(pid).unwrap_or_else(|| "?".into()), "pid": pid, "title": title(hwnd) })
}
