//! Key combos such as "ctrl+shift+Tab" or "Page_Down", named the way the Mac helper names them
//! (xdotool style), turned into Windows virtual-key codes. Pure, so it is tested on any platform.
//!
//! "cmd", "command" and "super" stand for Ctrl here: a Mac shortcut like cmd+c then still copies.
//! "win" and "meta" are the Windows key. Punctuation codes assume a US layout, as the Mac table does.

/// A modifier key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mod {
    Ctrl,
    Shift,
    Alt,
    Win,
}

impl Mod {
    /// The virtual-key code to press for this modifier.
    pub fn vk(self) -> u16 {
        match self {
            Mod::Ctrl => 0x11,  // VK_CONTROL
            Mod::Shift => 0x10, // VK_SHIFT
            Mod::Alt => 0x12,   // VK_MENU
            Mod::Win => 0x5B,   // VK_LWIN
        }
    }
}

/// A non-modifier key: its code and whether it needs the extended-key flag (arrows, Home, Delete...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vk {
    pub code: u16,
    pub extended: bool,
}

/// A parsed combo: modifiers in the order given, and the last non-modifier key, if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Combo {
    pub mods: Vec<Mod>,
    pub key: Option<Vk>,
}

fn modifier(name: &str) -> Option<Mod> {
    Some(match name {
        "ctrl" | "control" | "cmd" | "command" | "super" => Mod::Ctrl,
        "shift" => Mod::Shift,
        "alt" | "option" => Mod::Alt,
        "win" | "meta" => Mod::Win,
        _ => return None,
    })
}

fn key(name: &str) -> Option<Vk> {
    let plain = |code| Some(Vk { code, extended: false });
    let ext = |code| Some(Vk { code, extended: true });
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            return plain(c.to_ascii_uppercase() as u16); // 'A'..'Z' and '0'..'9' are their own codes
        }
        return match c {
            ';' => plain(0xBA),
            '=' => plain(0xBB),
            ',' => plain(0xBC),
            '-' => plain(0xBD),
            '.' => plain(0xBE),
            '/' => plain(0xBF),
            '`' => plain(0xC0),
            '[' => plain(0xDB),
            '\\' => plain(0xDC),
            ']' => plain(0xDD),
            '\'' => plain(0xDE),
            _ => None,
        };
    }
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
        return if (1..=24).contains(&n) { plain(0x6F + n) } else { None }; // VK_F1 is 0x70
    }
    match name {
        "return" | "enter" => plain(0x0D),
        "kpenter" => ext(0x0D),
        "tab" => plain(0x09),
        "space" => plain(0x20),
        "backspace" => plain(0x08),
        "escape" | "esc" => plain(0x1B),
        // On a Mac keyboard "delete" is Backspace, but the Mac helper maps it to forward delete; so do we.
        "delete" | "forwarddelete" => ext(0x2E),
        "insert" => ext(0x2D),
        "home" => ext(0x24),
        "end" => ext(0x23),
        "pageup" | "prior" => ext(0x21),
        "pagedown" | "next" => ext(0x22),
        "left" | "arrowleft" => ext(0x25),
        "up" | "arrowup" => ext(0x26),
        "right" | "arrowright" => ext(0x27),
        "down" | "arrowdown" => ext(0x28),
        _ => None,
    }
}

/// Parses "ctrl+shift+Tab" (case and underscores ignored). Unknown names are an error, as on the Mac.
pub fn parse(combo: &str) -> Result<Combo, String> {
    let mut out = Combo::default();
    for part in combo.split('+') {
        let name = part.trim().to_lowercase().replace('_', "");
        if name.is_empty() {
            continue;
        }
        if let Some(m) = modifier(&name) {
            if !out.mods.contains(&m) {
                out.mods.push(m);
            }
        } else if let Some(k) = key(&name) {
            out.key = Some(k);
        } else {
            return Err(format!("unknown key {part}"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_and_a_key() {
        let c = parse("ctrl+shift+Tab").expect("parses");
        assert_eq!(c.mods, vec![Mod::Ctrl, Mod::Shift]);
        assert_eq!(c.key, Some(Vk { code: 0x09, extended: false }));
    }

    #[test]
    fn mac_command_means_ctrl() {
        let c = parse("super+c").expect("parses");
        assert_eq!(c.mods, vec![Mod::Ctrl]);
        assert_eq!(c.key.map(|k| k.code), Some(b'C' as u16));
        assert_eq!(parse("cmd+v").expect("parses").mods, vec![Mod::Ctrl]);
    }

    #[test]
    fn underscores_and_case_are_ignored() {
        assert_eq!(parse("Page_Down").expect("parses").key, Some(Vk { code: 0x22, extended: true }));
        assert_eq!(parse("ArrowLeft").expect("parses").key, Some(Vk { code: 0x25, extended: true }));
    }

    #[test]
    fn function_keys_and_punctuation() {
        assert_eq!(parse("f5").expect("parses").key.map(|k| k.code), Some(0x74));
        assert_eq!(parse("F12").expect("parses").key.map(|k| k.code), Some(0x7B));
        assert_eq!(parse("ctrl+/").expect("parses").key.map(|k| k.code), Some(0xBF));
        assert!(parse("f25").is_err());
    }

    #[test]
    fn digits_are_their_own_codes() {
        assert_eq!(parse("alt+4").expect("parses").key.map(|k| k.code), Some(0x34));
    }

    #[test]
    fn modifiers_alone_have_no_key() {
        let c = parse("win+shift").expect("parses");
        assert_eq!(c.mods, vec![Mod::Win, Mod::Shift]);
        assert_eq!(c.key, None);
    }

    #[test]
    fn unknown_names_fail() {
        assert!(parse("hyper+q").is_err());
        assert!(parse("fn+f5").is_err()); // Fn never reaches Windows, so it cannot be sent
    }
}
