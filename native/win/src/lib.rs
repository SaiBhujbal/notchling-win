//! Bob's hands on Windows. The pure parts (hold-key logic, key combos, the taskbar zone) build and test on
//! any platform; everything that touches Win32 lives in `win` and builds only for Windows.

pub mod combo;
pub mod hold;
pub mod zone;

#[cfg(windows)]
pub mod win;

/// `bob-hands --selftest`: the same quick check the Mac helper answers for the test suite.
pub fn selftest() -> Result<(), String> {
    let c = combo::parse("ctrl+shift+Tab")?;
    let ok = c.mods == [combo::Mod::Ctrl, combo::Mod::Shift]
        && c.key.map(|k| k.code) == Some(0x09)
        && combo::parse("super+c")?.mods == [combo::Mod::Ctrl]
        && combo::parse("Page_Down")?.key.map(|k| k.code) == Some(0x22)
        && combo::parse("hyper+q").is_err();
    if ok {
        Ok(())
    } else {
        Err("key parsing disagrees with the Mac helper".into())
    }
}
