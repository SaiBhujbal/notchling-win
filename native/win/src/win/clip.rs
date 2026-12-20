//! Paste for dictation: put the text on the clipboard, press Ctrl+V, then give you your clipboard back.
//! The text is marked so Windows clipboard history and cloud sync skip it, and your clipboard is restored
//! only if nothing else changed it in the meantime (your own copy wins over Bob's restore).

use super::{hook, input};
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;
/// Saved clipboard contents larger than this are dropped rather than copied (a huge image, say).
const SAVE_LIMIT: usize = 64 << 20;
/// How long the front app gets to read the clipboard after Ctrl+V. The Mac helper uses the same.
const READ_TIME: Duration = Duration::from_millis(500);

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Formats whose handle is a GDI object or something else that is not global memory: they cannot be
/// copied byte for byte, so they are left out of the save. CF_DIB and CF_DIBV5 still keep images.
fn copyable(format: u32) -> bool {
    !matches!(format, 2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E | 0x0200..=0x03FF)
}

struct Clipboard;

impl Clipboard {
    /// Opens the clipboard, retrying briefly while another app has it open.
    fn open(owner: HWND) -> Result<Self, String> {
        for _ in 0..25 {
            // SAFETY: `owner` is our message-only window, alive for the whole process.
            if unsafe { OpenClipboard(Some(owner)) }.is_ok() {
                return Ok(Clipboard);
            }
            sleep(Duration::from_millis(20));
        }
        Err("another app is holding the clipboard".into())
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: we opened it in `open`.
        let _ = unsafe { CloseClipboard() };
    }
}

/// Copies every format it can. Call with the clipboard open.
fn save() -> Vec<(u32, Vec<u8>)> {
    let mut saved = Vec::new();
    let mut total = 0usize;
    let mut format = 0;
    loop {
        // SAFETY: the clipboard is open on this thread; EnumClipboardFormats walks its formats.
        format = unsafe { EnumClipboardFormats(format) };
        if format == 0 {
            break;
        }
        if !copyable(format) {
            continue;
        }
        // SAFETY: the clipboard is open; the handle stays valid until it is closed or emptied, and for
        // copyable formats it is an HGLOBAL, which we only lock, read and unlock.
        unsafe {
            let Ok(h) = GetClipboardData(format) else { continue };
            let mem = HGLOBAL(h.0);
            let size = GlobalSize(mem);
            if size == 0 || total + size > SAVE_LIMIT {
                continue;
            }
            let p = GlobalLock(mem) as *const u8;
            if p.is_null() {
                continue;
            }
            saved.push((format, std::slice::from_raw_parts(p, size).to_vec()));
            let _ = GlobalUnlock(mem);
            total += size;
        }
    }
    saved
}

/// Puts `bytes` on the clipboard as `format`. Call with the clipboard open and emptied by us.
fn put(format: u32, bytes: &[u8]) -> Result<(), String> {
    // SAFETY: a fresh movable block of at least one byte, filled while locked; after SetClipboardData
    // succeeds the system owns it, otherwise we free it.
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)).map_err(|e| e.to_string())?;
        let p = GlobalLock(mem) as *mut u8;
        if p.is_null() {
            let _ = GlobalFree(Some(mem));
            return Err("out of memory".into());
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(mem);
        if let Err(e) = SetClipboardData(format, Some(HANDLE(mem.0))) {
            let _ = GlobalFree(Some(mem));
            return Err(e.to_string());
        }
    }
    Ok(())
}

fn registered(name: PCWSTR) -> u32 {
    // SAFETY: `name` is a static NUL-terminated wide string.
    unsafe { RegisterClipboardFormatW(name) }
}

/// Asks clipboard history, cloud clipboard and clipboard managers to skip what is on the clipboard now.
fn keep_out_of_history() {
    let zero = 0u32.to_le_bytes();
    let _ = put(registered(w!("ExcludeClipboardContentFromMonitorProcessing")), &zero);
    let _ = put(registered(w!("CanIncludeInClipboardHistory")), &zero);
    let _ = put(registered(w!("CanUploadToCloudClipboard")), &zero);
}

fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect()
}

/// Pastes `text` where the caret is, then restores the clipboard.
pub(crate) fn paste(text: &str) -> Result<(), String> {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let owner = hook::clip_owner().ok_or("no clipboard window")?;
    input::wait_for_hands_off(Duration::from_millis(1500))?;

    let saved = {
        let _open = Clipboard::open(owner)?;
        let saved = save();
        // SAFETY: the clipboard is open with our window as owner, so SetClipboardData works after this.
        unsafe { EmptyClipboard() }.map_err(|e| e.to_string())?;
        put(CF_UNICODETEXT, &wide(text))?;
        keep_out_of_history();
        saved
    };
    // SAFETY: reads a counter.
    let ours = unsafe { GetClipboardSequenceNumber() };
    let pressed = input::paste_keys();
    sleep(READ_TIME);

    // The text is in by now: a restore that fails is logged, not reported as a failed paste.
    if let Err(e) = restore(owner, &saved, ours) {
        eprintln!("bob-hands: couldn't give the clipboard back ({e})");
    }
    pressed
}

/// Puts `saved` back, unless the clipboard changed since Bob's text went on (`ours`): your own copy wins.
fn restore(owner: HWND, saved: &[(u32, Vec<u8>)], ours: u32) -> Result<(), String> {
    // SAFETY: reads a counter.
    let untouched = || unsafe { GetClipboardSequenceNumber() } == ours;
    if !untouched() {
        return Ok(());
    }
    let mut open = Clipboard::open(owner);
    if open.is_err() {
        sleep(Duration::from_millis(500)); // a clipboard manager may still be reading Bob's text
        open = Clipboard::open(owner);
    }
    let _open = open?;
    if !untouched() {
        return Ok(()); // you copied something while Bob waited for the clipboard
    }
    // SAFETY: the clipboard is open with our window as owner.
    unsafe { EmptyClipboard() }.map_err(|e| e.to_string())?;
    for (format, bytes) in saved {
        let _ = put(*format, bytes);
    }
    if !saved.is_empty() {
        keep_out_of_history(); // your old item is already in history; don't add it twice
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdi_formats_are_not_copied() {
        assert!(copyable(CF_UNICODETEXT));
        assert!(copyable(8)); // CF_DIB
        assert!(!copyable(2)); // CF_BITMAP
        assert!(!copyable(0x0300));
        assert!(copyable(0xC000)); // registered formats
    }

    #[test]
    fn text_is_nul_terminated_utf16() {
        assert_eq!(wide("hé"), vec![b'h', 0, 0xE9, 0, 0, 0]);
    }
}
