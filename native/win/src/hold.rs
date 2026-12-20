//! Hold Ctrl+Win to dictate, and Esc twice to stop: the keyboard logic, kept free of Win32 so it can be
//! tested anywhere. The low-level hook in `win::hook` feeds it physical key events and acts on the result.
//!
//! The chord starts when Ctrl and Win are both down and nothing else is held. Any other key pressed while
//! it is held (Ctrl+Win+D, Ctrl+Win+Left, Shift) makes it a Windows shortcut instead: Bob reports `Cancel`
//! and stays quiet until both keys are up again. Releasing Ctrl or Win ends a hold with `Up`.

/// A key as the hold logic sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Ctrl,
    Win,
    Esc,
    /// Any other key, by virtual-key code.
    Other(u32),
}

/// What Bob should report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    Down,
    Up,
    Cancel,
}

/// The result of one key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub out: Option<Out>,
    /// True when the chord has just formed: the hook sends an unassigned key so that letting go of Win
    /// does not open the Start menu.
    pub mask: bool,
}

/// Ctrl+Win hold tracking. Holds at most a handful of other keys, so a small Vec is enough.
#[derive(Debug, Default)]
pub struct Hold {
    ctrl: bool,
    win: bool,
    others: Vec<u32>,
    active: bool,
    spoiled: bool,
}

impl Hold {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a hold is in progress (Down sent, no Up or Cancel yet).
    pub fn active(&self) -> bool {
        self.active
    }

    /// Feeds one physical key event. Auto-repeat downs are harmless: they change nothing.
    pub fn on(&mut self, key: Key, down: bool) -> Step {
        match key {
            Key::Ctrl | Key::Win => {
                if key == Key::Ctrl {
                    self.ctrl = down;
                } else {
                    self.win = down;
                }
                if down {
                    if self.ctrl && self.win && !self.active && !self.spoiled && self.others.is_empty() {
                        self.active = true;
                        return Step { out: Some(Out::Down), mask: true };
                    }
                    return Step::default();
                }
                if !self.ctrl && !self.win {
                    self.spoiled = false;
                }
                if self.active {
                    self.active = false;
                    return Step { out: Some(Out::Up), mask: false };
                }
                Step::default()
            }
            Key::Esc | Key::Other(_) => {
                let vk = match key {
                    Key::Other(vk) => vk,
                    _ => ESC_VK,
                };
                if down {
                    if !self.others.contains(&vk) {
                        self.others.push(vk);
                    }
                    if self.active {
                        self.active = false;
                        self.spoiled = true;
                        return Step { out: Some(Out::Cancel), mask: false };
                    }
                    if self.ctrl && self.win {
                        self.spoiled = true;
                    }
                } else {
                    self.others.retain(|&k| k != vk);
                }
                Step::default()
            }
        }
    }

    /// Corrects state the hook may have missed: key-ups are not delivered while a secure desktop
    /// (Ctrl+Alt+Del, a UAC prompt) is up, so a key can look stuck. `is_down` reports the physical state.
    pub fn resync(&mut self, is_down: impl Fn(Key) -> bool) {
        self.ctrl = self.ctrl && is_down(Key::Ctrl);
        self.win = self.win && is_down(Key::Win);
        self.others.retain(|&vk| is_down(Key::Other(vk)));
        if !self.ctrl && !self.win {
            self.spoiled = false;
        }
    }

    /// The other key of the chord, for `resync` before a chord-forming key-down.
    pub fn holding(&self, key: Key) -> bool {
        match key {
            Key::Ctrl => self.ctrl,
            Key::Win => self.win,
            Key::Esc => self.others.contains(&ESC_VK),
            Key::Other(vk) => self.others.contains(&vk),
        }
    }
}

const ESC_VK: u32 = 0x1B;

/// Esc pressed twice within `window_ms`, anywhere: stop whatever Bob is doing (same as on the Mac).
#[derive(Debug, Default)]
pub struct EscTwice {
    last: Option<u64>,
}

impl EscTwice {
    pub const WINDOW_MS: u64 = 600;

    /// Call on each physical Esc key-down (not repeats) with a millisecond clock. True means stop.
    pub fn press(&mut self, now_ms: u64) -> bool {
        match self.last {
            Some(t) if now_ms.saturating_sub(t) < Self::WINDOW_MS => {
                self.last = None;
                true
            }
            _ => {
                self.last = Some(now_ms);
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(h: &mut Hold, seq: &[(Key, bool)]) -> Vec<Option<Out>> {
        seq.iter().map(|&(k, d)| h.on(k, d).out).collect()
    }

    #[test]
    fn ctrl_then_win_holds_and_releases() {
        let mut h = Hold::new();
        assert_eq!(h.on(Key::Ctrl, true), Step::default());
        assert_eq!(h.on(Key::Win, true), Step { out: Some(Out::Down), mask: true });
        assert!(h.active());
        assert_eq!(h.on(Key::Win, false).out, Some(Out::Up));
        assert_eq!(h.on(Key::Ctrl, false).out, None);
    }

    #[test]
    fn win_then_ctrl_also_holds() {
        let mut h = Hold::new();
        let outs = run(&mut h, &[(Key::Win, true), (Key::Ctrl, true), (Key::Ctrl, false), (Key::Win, false)]);
        assert_eq!(outs, vec![None, Some(Out::Down), Some(Out::Up), None]);
    }

    #[test]
    fn auto_repeat_does_not_resend_down() {
        let mut h = Hold::new();
        run(&mut h, &[(Key::Ctrl, true), (Key::Win, true)]);
        assert_eq!(h.on(Key::Win, true).out, None);
        assert_eq!(h.on(Key::Ctrl, true).out, None);
    }

    #[test]
    fn another_key_turns_it_into_a_shortcut() {
        let mut h = Hold::new();
        let d = Key::Other(0x44);
        let outs = run(
            &mut h,
            &[(Key::Ctrl, true), (Key::Win, true), (d, true), (d, false), (Key::Win, false), (Key::Ctrl, false)],
        );
        assert_eq!(outs, vec![None, Some(Out::Down), Some(Out::Cancel), None, None, None]);
    }

    #[test]
    fn stays_quiet_after_cancel_until_both_are_up() {
        let mut h = Hold::new();
        let left = Key::Other(0x25);
        run(&mut h, &[(Key::Ctrl, true), (Key::Win, true), (left, true), (left, false)]);
        // Win let go and pressed again while Ctrl is still down: still the same shortcut gesture.
        assert_eq!(h.on(Key::Win, false).out, None);
        assert_eq!(h.on(Key::Win, true).out, None);
        run(&mut h, &[(Key::Win, false), (Key::Ctrl, false)]);
        assert_eq!(run(&mut h, &[(Key::Ctrl, true), (Key::Win, true)]), vec![None, Some(Out::Down)]);
    }

    #[test]
    fn shift_held_first_blocks_the_chord() {
        let mut h = Hold::new();
        let shift = Key::Other(0xA0);
        let outs = run(&mut h, &[(shift, true), (Key::Ctrl, true), (Key::Win, true)]);
        assert_eq!(outs, vec![None, None, None]);
    }

    #[test]
    fn a_key_pressed_between_ctrl_and_win_is_not_held_after_release() {
        let mut h = Hold::new();
        let a = Key::Other(0x41);
        let outs = run(&mut h, &[(Key::Ctrl, true), (a, true), (a, false), (Key::Win, true)]);
        assert_eq!(outs, vec![None, None, None, Some(Out::Down)]);
    }

    #[test]
    fn tapping_win_twice_under_ctrl_holds_twice() {
        let mut h = Hold::new();
        let outs =
            run(&mut h, &[(Key::Ctrl, true), (Key::Win, true), (Key::Win, false), (Key::Win, true), (Key::Win, false)]);
        assert_eq!(outs, vec![None, Some(Out::Down), Some(Out::Up), Some(Out::Down), Some(Out::Up)]);
    }

    #[test]
    fn resync_clears_a_stuck_key() {
        let mut h = Hold::new();
        let shift = Key::Other(0xA0);
        h.on(shift, true); // its key-up was lost (secure desktop)
        h.on(Key::Ctrl, true);
        h.resync(|k| k != shift);
        assert_eq!(h.on(Key::Win, true).out, Some(Out::Down));
    }

    #[test]
    fn resync_drops_a_ctrl_that_is_no_longer_down() {
        let mut h = Hold::new();
        h.on(Key::Ctrl, true); // released on the secure desktop
        h.resync(|k| k != Key::Ctrl);
        assert!(!h.holding(Key::Ctrl));
        assert_eq!(h.on(Key::Win, true).out, None);
    }

    #[test]
    fn esc_during_hold_cancels() {
        let mut h = Hold::new();
        let outs = run(&mut h, &[(Key::Ctrl, true), (Key::Win, true), (Key::Esc, true)]);
        assert_eq!(outs, vec![None, Some(Out::Down), Some(Out::Cancel)]);
    }

    #[test]
    fn esc_twice_inside_the_window_stops() {
        let mut e = EscTwice::default();
        assert!(!e.press(1_000));
        assert!(e.press(1_500));
        assert!(!e.press(1_550)); // a third press starts a new pair
        assert!(!e.press(3_000));
        assert!(!e.press(3_600)); // exactly the window apart is too slow
    }
}
