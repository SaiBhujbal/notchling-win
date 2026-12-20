//! Where the island lives on Windows: the empty strip of a centre-aligned taskbar between the Widgets
//! button (or the taskbar's left end) and the Start button. Pure math over rectangles in physical pixels,
//! so it is tested on any platform; `win::taskbar` gathers the rectangles.

use serde_json::{json, Value};

/// A rectangle in physical pixels, edges exclusive on the right and bottom (like Win32 RECT).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn to_json(self) -> Value {
        json!({ "left": self.left, "top": self.top, "right": self.right, "bottom": self.bottom })
    }
}

/// Which screen edge the taskbar is on (ABE_* values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Top,
    Right,
    Bottom,
}

impl Edge {
    pub fn from_abe(v: u32) -> Self {
        match v {
            0 => Edge::Left,
            1 => Edge::Top,
            2 => Edge::Right,
            _ => Edge::Bottom,
        }
    }
}

/// What the taskbar looks like right now.
#[derive(Clone, Debug, PartialEq)]
pub struct Taskbar {
    pub bar: Rect,
    pub edge: Edge,
    pub autohide: bool,
    /// Icons centred (TaskbarAl = 1, the Windows 11 default).
    pub centred: bool,
    pub start: Option<Rect>,
    pub widgets: Option<Rect>,
    /// Display scale of the taskbar's monitor: 1.0 at 96 DPI, 1.5 at 144.
    pub scale: f64,
}

/// How the island fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Room for the face and a status line.
    Standard,
    /// Room for the face only.
    Compact,
    /// No room in the taskbar: float just above it instead.
    Float,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Standard => "standard",
            Mode::Compact => "compact",
            Mode::Float => "float",
        }
    }
}

/// The strip the island may use, in physical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub left: i32,
    pub right: i32,
    pub mode: Mode,
    /// Why it floats, when it does; "" otherwise. Shown in the spike's diagnostics.
    pub reason: &'static str,
}

/// Gap kept on each side of the island, in device-independent pixels.
pub const MARGIN_DIP: f64 = 8.0;
/// Narrowest strip, in DIP, that still fits the face and a status line.
pub const STANDARD_DIP: f64 = 160.0;
/// Narrowest strip, in DIP, that still fits the face.
pub const COMPACT_DIP: f64 = 48.0;

/// Works out the strip between Widgets (or the taskbar's left end) and Start.
pub fn zone(t: &Taskbar) -> Zone {
    let float = |reason| Zone { left: t.bar.left, right: t.bar.left, mode: Mode::Float, reason };
    if t.autohide {
        return float("autohide");
    }
    if t.edge != Edge::Bottom {
        return float("taskbar not at the bottom");
    }
    if !t.centred {
        return float("icons aligned left");
    }
    let Some(start) = t.start else {
        return float("start button not found");
    };
    let scale = if t.scale.is_finite() && t.scale > 0.0 { t.scale } else { 1.0 };
    let margin = (MARGIN_DIP * scale).round() as i32;
    // Widgets sits at the left end when icons are centred; ignore it if it is anywhere else.
    let from = t.widgets.filter(|w| w.right <= start.left && w.left >= t.bar.left).map_or(t.bar.left, |w| w.right);
    let left = (from + margin).clamp(t.bar.left, t.bar.right);
    let right = (start.left - margin).clamp(t.bar.left, t.bar.right);
    let dip = f64::from((right - left).max(0)) / scale;
    let mode = if dip >= STANDARD_DIP {
        Mode::Standard
    } else if dip >= COMPACT_DIP {
        Mode::Compact
    } else {
        return float("no room left of the icons");
    };
    Zone { left, right: right.max(left), mode, reason: "" }
}

/// The `{"event":"taskbar"}` payload (also the `taskbar` op's reply).
pub fn to_json(t: &Taskbar, z: &Zone) -> Value {
    json!({
        "bar": t.bar.to_json(),
        "zone": { "left": z.left, "right": z.right, "width": z.right - z.left },
        "mode": z.mode.name(),
        "reason": z.reason,
        "scale": t.scale,
        "autohide": t.autohide,
        "centred": t.centred,
        "start": t.start.map(Rect::to_json),
        "widgets": t.widgets.map(Rect::to_json),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1920x1080 screen at 100%: 48 px taskbar, Widgets at the far left, nine centred icons.
    fn base() -> Taskbar {
        Taskbar {
            bar: Rect::new(0, 1032, 1920, 1080),
            edge: Edge::Bottom,
            autohide: false,
            centred: true,
            start: Some(Rect::new(744, 1032, 792, 1080)),
            widgets: Some(Rect::new(0, 1032, 160, 1080)),
            scale: 1.0,
        }
    }

    #[test]
    fn strip_between_widgets_and_start() {
        let z = zone(&base());
        assert_eq!((z.left, z.right, z.mode), (168, 736, Mode::Standard));
    }

    #[test]
    fn without_widgets_it_starts_at_the_taskbar_edge() {
        let t = Taskbar { widgets: None, ..base() };
        assert_eq!(zone(&t).left, 8);
    }

    #[test]
    fn margins_scale_with_dpi() {
        let t = Taskbar {
            bar: Rect::new(0, 2088, 3840, 2160),
            start: Some(Rect::new(1500, 2088, 1572, 2160)),
            widgets: Some(Rect::new(0, 2088, 240, 2160)),
            scale: 1.5,
            ..base()
        };
        let z = zone(&t);
        assert_eq!((z.left, z.right), (252, 1488));
    }

    #[test]
    fn many_icons_shrink_it_to_compact() {
        let t = Taskbar { start: Some(Rect::new(260, 1032, 308, 1080)), ..base() };
        let z = zone(&t);
        assert_eq!(z.mode, Mode::Compact);
        assert_eq!(z.right - z.left, 84);
    }

    #[test]
    fn no_room_floats() {
        let t = Taskbar { start: Some(Rect::new(200, 1032, 248, 1080)), ..base() };
        assert_eq!(zone(&t).mode, Mode::Float);
    }

    #[test]
    fn left_aligned_autohide_and_side_taskbars_float() {
        assert_eq!(zone(&Taskbar { centred: false, ..base() }).reason, "icons aligned left");
        assert_eq!(zone(&Taskbar { autohide: true, ..base() }).reason, "autohide");
        assert_eq!(zone(&Taskbar { edge: Edge::Top, ..base() }).mode, Mode::Float);
    }

    #[test]
    fn missing_start_floats() {
        assert_eq!(zone(&Taskbar { start: None, ..base() }).reason, "start button not found");
    }

    #[test]
    fn widgets_in_an_odd_place_is_ignored() {
        let t = Taskbar { widgets: Some(Rect::new(1700, 1032, 1800, 1080)), ..base() };
        assert_eq!(zone(&t).left, 8);
    }

    #[test]
    fn bad_scale_falls_back_to_one() {
        let t = Taskbar { scale: 0.0, ..base() };
        assert_eq!(zone(&t).left, 168);
    }

    #[test]
    fn json_has_what_electron_reads() {
        let t = base();
        let v = to_json(&t, &zone(&t));
        assert_eq!(v["zone"]["width"], 568);
        assert_eq!(v["mode"], "standard");
        assert_eq!(v["bar"]["bottom"], 1080);
    }
}
