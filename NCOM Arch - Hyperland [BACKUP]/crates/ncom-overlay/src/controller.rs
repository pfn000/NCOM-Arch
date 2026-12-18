//! Pure UI & gesture state machine for `ncom-overlay`.
//!
//! Completely decoupled from Wayland handles so every gesture, occlusion filter,
//! hover-to-reveal resize arc, non-resizable bounce, popover hit-test, and minimal
//! click-through input region is deterministically unit-testable.

use crate::protocol::{BridgeRequest, BridgeState, MonitorInfo, RectF, SnapEdge, WindowInfo};
use ncom_core::anatomy::{self, Anatomy, Part, CORNER_RADIUS, RESIZE_ZONE};
use ncom_core::geometry::Point;
use ncom_core::gesture::{Gesture, PointerKind, PointerSample, Recognizer};

pub const MIN_WIN_W: f64 = 120.0;
pub const MIN_WIN_H: f64 = 64.0;
pub const RESIZE_MIN_W: f64 = 240.0;
pub const RESIZE_MIN_H: f64 = 160.0;
pub const SNAP_EDGE_BAND: f64 = 24.0;
pub const CHIP_H: f64 = 30.0;
pub const CHIP_GAP: f64 = 8.0;
pub const CHIP_BOTTOM_MARGIN: f64 = 10.0;
pub const HOVER_FADE_MS: f64 = 140.0;
pub const BOUNCE_DURATION_MS: f64 = 520.0;
pub const TOAST_DURATION_MS: f64 = 950.0;
/// Dwell-to-insert: hold a dragged window in the slot between two
/// tiled neighbors this long and it tiles in between them (Saidie
/// 2026-12-11: "two seconds or 2.5 seconds" — 2.2s middle ground).
pub const DWELL_INSERT_MS: f64 = 2200.0;
/// Half-width of the boundary zone (px) around the line between two
/// adjacent tiled windows where a dwell counts.
pub const SLOT_ZONE_HALF: f64 = 30.0;
/// Largest gap (px) between two tiled windows that still reads as one
/// shared boundary (covers gaps_in/out plus rounding).
pub const SLOT_MAX_GAP: f64 = 24.0;
/// Minimum shared-edge overlap, as a fraction of the smaller window's
/// side, for two tiled windows to count as neighbors.
pub const SLOT_MIN_OVERLAP_FRAC: f64 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorHint {
    Default,
    Pointer,
    Grab,
    Grabbing,
    ResizeNwse,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocalWindow {
    pub info: WindowInfo,
    /// Window rectangle in output-local logical coordinates.
    pub rect: RectF,
    pub anatomy: Anatomy,
    pub show_arc: bool,
    pub corner_busy: bool,
    pub show_pill: bool,
    pub show_dots: bool,
    pub show_resize_zone: bool,
    pub arc_hit: RectF,
    pub pill_hit: RectF,
    pub dots_hit: RectF,
    pub resize_hit: RectF,
    /// Scroll dial on the focused window's right edge (tucked notched
    /// dial; the colored thick notch marks scroll position).
    pub dial: Option<DialView>,
    pub hdial: Option<DialView>,
    /// Windows above this one that overlap the dial strips. The dials
    /// clip around these instead of vanishing when partly covered
    /// (Saidie, 2026-12-11: bottom dial dead under overlapping windows).
    pub dial_covered_rects: Vec<RectF>,
    pub hdial_covered_rects: Vec<RectF>,
    /// Pill + arc fade while a dial is in use (Saidie: they hide while
    /// scrolling and return when done). 1.0 = fully visible.
    pub controls_alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialView {
    pub rect: RectF,
    /// 0..1 notch position (0 = top).
    pub frac: f64,
    /// Dial rotation in scale pixels (camera-dial model).
    pub rotation: f64,
    pub dragging: bool,
    /// Reveal fade 0..1 (hover/scroll shows the dial, idle hides it).
    pub alpha: f64,
}

/// Scroll-dial state. The notch tracks scroll injected through the dial
/// since focus (true page position is not observable from outside the
/// app); it resets when focus changes.
#[derive(Clone, Debug, Default)]
pub struct DialState {
    pub accum: f64,
    pub dragging: bool,
    pub last_y: f64,
    pub last_x: f64,
    pub pending_wheel: f64,
    pub pending_hwheel: f64,
    pub active_until_ms: f64,
    pub focus_addr: Option<String>,
    pub show_until_ms: f64,
    pub alpha: f64,
}

impl DialState {
    pub fn frac(&self) -> f64 {
        0.5 + 0.5 * (self.accum / 900.0).tanh()
    }
    /// Whole wheel units ready to inject (drains the accumulator).
    pub fn take_wheel_units(&mut self) -> i32 {
        let u = self.pending_wheel.trunc() as i32;
        self.pending_wheel -= u as f64;
        u
    }
    pub fn take_hwheel_units(&mut self) -> i32 {
        let u = self.pending_hwheel.trunc() as i32;
        self.pending_hwheel -= u as f64;
        u
    }
}

pub fn dial_rect_for(rect: RectF) -> Option<RectF> {
    if rect.h < 240.0 || rect.w < 300.0 {
        return None;
    }
    // Activation bounds: ONLY the straight scroll strip where a normal
    // scrollbar would live. The corners belong to the arches and never
    // activate the dial (Saidie, 2026-12-10).
    Some(RectF::new(
        rect.right() - 26.0,
        rect.y + 36.0,
        24.0,
        rect.h - 72.0,
    ))
}

/// True when the pointer is directly over the straight scroll strip
/// (normal scrollbar bounds), excluding both corner/arch zones.
pub fn dial_strip_contains(rect: RectF, x: f64, y: f64) -> bool {
    x >= rect.right() - 26.0
        && x <= rect.right()
        && y >= rect.y + 36.0
        && y <= rect.bottom() - 36.0
}

pub const DIAL_CORNER_R: f64 = 24.0;
pub const DIAL_INSET: f64 = 7.0; // Files spacing standard: dial arc concentric with corner arc (Saidie 2026-12-11)
pub const DIAL_RUN: f64 = 4.0;

/// Total path length of the dial J-path for a window rect.
pub fn dial_path_len(rect: RectF) -> f64 {
    // Corner precedence (Saidie, 2026-12-11): the path ends at each
    // corner arc's midpoint (45 degrees) instead of running around the
    // corner. At the bottom-right the vertical and horizontal dials meet
    // at that midpoint instead of overlapping through the shared arc.
    let arc = (DIAL_CORNER_R - DIAL_INSET) * std::f64::consts::FRAC_PI_2;
    arc + (rect.h - DIAL_CORNER_R * 2.0)
}

/// Path point at signed offset `s` from the straight-run midpoint
/// (positive = downward). Returns (x, y, normal_x, normal_y) with the
/// normal pointing outward, away from the window interior.
pub fn dial_path_point(rect: RectF, s: f64) -> (f64, f64, f64, f64) {
    let arc_r = DIAL_CORNER_R - DIAL_INSET;
    let arc_len = arc_r * std::f64::consts::FRAC_PI_2;
    let straight = rect.h - DIAL_CORNER_R * 2.0;
    let s_mid = arc_len / 2.0 + straight / 2.0;
    let mut t = s + s_mid;
    let right = rect.right();
    // Top corner arc, second half only: starts at the arc midpoint so
    // the dial never runs into the close arc's corner zone.
    if t < arc_len / 2.0 {
        let a = -std::f64::consts::FRAC_PI_4 + t / arc_r;
        let (cx, cy) = (right - DIAL_CORNER_R, rect.y + DIAL_CORNER_R);
        return (cx + arc_r * a.cos(), cy + arc_r * a.sin(), a.cos(), a.sin());
    }
    t -= arc_len / 2.0;
    // Straight run down the right edge.
    if t < straight {
        return (right - DIAL_INSET, rect.y + DIAL_CORNER_R + t, 1.0, 0.0);
    }
    t -= straight;
    // Bottom corner arc, first half only: ends at the arc midpoint,
    // where the horizontal dial's path ends too (they meet, not overlap).
    let a = (t / arc_r).min(std::f64::consts::FRAC_PI_4);
    let (cx, cy) = (right - DIAL_CORNER_R, rect.bottom() - DIAL_CORNER_R);
    (cx + arc_r * a.cos(), cy + arc_r * a.sin(), a.cos(), a.sin())
}

/// Distance from a point to the dial path (sampled every 4px).
pub fn dial_path_distance(rect: RectF, x: f64, y: f64) -> f64 {
    let half = dial_path_len(rect) / 2.0;
    let mut best = f64::MAX;
    let mut s = -half;
    while s <= half {
        let (px, py, _, _) = dial_path_point(rect, s);
        let d = (px - x).hypot(py - y);
        if d < best {
            best = d;
        }
        s += 4.0;
    }
    best
}

/// Bottom-edge horizontal dial: activation bounds are ONLY the straight
/// bottom strip (normal horizontal-scrollbar bounds); corners belong to
/// the arches and never activate it (Saidie, 2026-12-10).
pub fn hdial_rect_for(rect: RectF) -> Option<RectF> {
    if rect.h < 240.0 || rect.w < 300.0 {
        return None;
    }
    Some(RectF::new(
        rect.x + 36.0,
        rect.bottom() - 26.0,
        rect.w - 72.0,
        24.0,
    ))
}

pub fn hdial_strip_contains(rect: RectF, x: f64, y: f64) -> bool {
    y >= rect.bottom() - 26.0
        && y <= rect.bottom()
        && x >= rect.x + 36.0
        && x <= rect.right() - 36.0
}

pub fn hdial_path_len(rect: RectF) -> f64 {
    // Corner precedence (Saidie, 2026-12-11): ends at each corner arc's
    // midpoint; at the bottom-right it meets the vertical dial there.
    let arc = (DIAL_CORNER_R - DIAL_INSET) * std::f64::consts::FRAC_PI_2;
    arc + (rect.w - DIAL_CORNER_R * 2.0)
}

/// Path point at signed offset `s` from the straight-run midpoint
/// (positive = rightward). Normal points outward (down on the straight).
pub fn hdial_path_point(rect: RectF, s: f64) -> (f64, f64, f64, f64) {
    let arc_r = DIAL_CORNER_R - DIAL_INSET;
    let arc_len = arc_r * std::f64::consts::FRAC_PI_2;
    let straight = rect.w - DIAL_CORNER_R * 2.0;
    let s_mid = arc_len / 2.0 + straight / 2.0;
    let mut t = s + s_mid;
    let bottom = rect.bottom();
    // Left corner arc, second half only: starts at the arc midpoint.
    if t < arc_len / 2.0 {
        let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::FRAC_PI_4 - t / arc_r;
        let (cx, cy) = (rect.x + DIAL_CORNER_R, bottom - DIAL_CORNER_R);
        return (cx + arc_r * a.cos(), cy + arc_r * a.sin(), a.cos(), a.sin());
    }
    t -= arc_len / 2.0;
    // Straight run along the bottom edge.
    if t < straight {
        return (rect.x + DIAL_CORNER_R + t, bottom - DIAL_INSET, 0.0, 1.0);
    }
    t -= straight;
    // Right corner arc, first half only: ends at the arc midpoint,
    // meeting the vertical dial instead of overlapping it.
    let a = (std::f64::consts::FRAC_PI_2 - t / arc_r).max(std::f64::consts::FRAC_PI_4);
    let (cx, cy) = (rect.right() - DIAL_CORNER_R, bottom - DIAL_CORNER_R);
    (cx + arc_r * a.cos(), cy + arc_r * a.sin(), a.cos(), a.sin())
}

pub fn hdial_path_distance(rect: RectF, x: f64, y: f64) -> f64 {
    let half = hdial_path_len(rect) / 2.0;
    let mut best = f64::MAX;
    let mut s = -half;
    while s <= half {
        let (px, py, _, _) = hdial_path_point(rect, s);
        let d = (px - x).hypot(py - y);
        if d < best {
            best = d;
        }
        s += 4.0;
    }
    best
}

/// Subtract every cut rect from `base`, returning the remaining pieces.
/// Used to keep dial input regions out from under covering windows.
pub fn subtract_rects(base: RectF, cuts: &[RectF]) -> Vec<RectF> {
    let mut pieces = vec![base];
    for cut in cuts {
        let mut next = Vec::new();
        for p in pieces {
            let ix0 = p.x.max(cut.x);
            let iy0 = p.y.max(cut.y);
            let ix1 = p.right().min(cut.right());
            let iy1 = p.bottom().min(cut.bottom());
            if ix1 <= ix0 || iy1 <= iy0 {
                next.push(p);
                continue;
            }
            if ix0 > p.x { next.push(RectF::new(p.x, p.y, ix0 - p.x, p.h)); }
            if ix1 < p.right() { next.push(RectF::new(ix1, p.y, p.right() - ix1, p.h)); }
            if iy0 > p.y { next.push(RectF::new(ix0, p.y, ix1 - ix0, iy0 - p.y)); }
            if iy1 < p.bottom() { next.push(RectF::new(ix0, iy1, ix1 - ix0, p.bottom() - iy1)); }
        }
        pieces = next.into_iter().filter(|r| r.w > 0.5 && r.h > 0.5).collect();
    }
    pieces
}

#[derive(Clone, Debug, PartialEq)]
pub struct MinimizedChip {
    pub address: String,
    pub label: String,
    pub app: String,
    pub rect: RectF,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopoverKind {
    Properties { address: String },
    AppMenu { address: String },
    Settings { address: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopoverAction {
    #[allow(dead_code)]
    ClosePopover,
    OpenProperties(String),
    OpenAppMenu(String),
    OpenSettings(String),
    Minimize(String),
    MaximizeOrRestore { address: String, maximized: bool },
    Snap { address: String, edge: SnapEdge },
    ToggleFloat(String),
    TogglePin(String),
    CloseWindow(String),
    ToggleGlass,
    ToggleShadow,
    AdjustRefraction(f64),
    AdjustBulb(f64),
    ToggleHoverResize,
    ToggleHighContrast,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopoverHitItem {
    pub id: &'static str,
    pub rect: RectF,
    pub action: PopoverAction,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopoverLayout {
    pub kind: PopoverKind,
    pub rect: RectF,
    pub items: Vec<PopoverHitItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HoverTarget {
    Control { address: String, part: Part },
    MinimizedChip { address: String },
    PopoverItem { id: &'static str },
}

/// A slot between two adjacent tiled windows on one workspace.
/// `vertical` = neighbors side by side (boundary is a vertical line);
/// `preview` = the rect the inserted window will occupy (the half of
/// `after` nearest the boundary, matching dwindle preselect+settiled).
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub before: String,
    pub after: String,
    pub vertical: bool,
    pub preview: RectF,
}

#[derive(Clone, Debug)]
struct Dwell {
    slot: Slot,
    since_ms: f64,
}

#[derive(Clone, Debug)]
struct ActiveGesture {
    address: String,
    part: Part,
    recognizer: Recognizer,
    orig_rect: RectF,
    start_pointer: Point,
    lifted: bool,
    resizable: bool,
    arc_pull: (f64, f64),
    arc_ready_close: bool,
    snap_preview: Option<SnapEdge>,
    /// Dwell-to-insert state while the dragged window's center sits in
    /// the slot between two tiled neighbors.
    dwell: Option<Dwell>,
    /// Live local preview rect during move/resize so controls track smoothly before next bridge poll.
    live_rect: Option<RectF>,
    last_sent_size: Option<(f64, f64)>,
    last_send_ms: f64,
    pending_move: Option<(f64, f64)>,
    pending_resize: Option<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct ResizeBounce {
    pub address: String,
    pub started_ms: f64,
}

#[derive(Clone, Debug)]
pub struct OverlaySettings {
    pub hover_resize_enabled: bool,
    pub high_contrast: bool,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            hover_resize_enabled: true,
            high_contrast: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct OutputView {
    pub monitor: MonitorInfo,
    pub local_work_area: RectF,
    pub windows: Vec<LocalWindow>,
    pub chips: Vec<MinimizedChip>,
    pub popover: Option<PopoverLayout>,
    pub snap_preview_rect: Option<RectF>,
    /// Dwell-to-insert slot preview: (slot rect, elapsed dwell
    /// fraction 0..1, vertical boundary). The fraction is the real
    /// timer state, never an easing curve.
    pub dwell_preview: Option<(RectF, f64, bool)>,
    pub input_regions: Vec<RectF>,
}

pub struct OverlayController {
    pub state: BridgeState,
    pub settings: OverlaySettings,
    pub hover: Option<HoverTarget>,
    pub popover: Option<PopoverKind>,
    active: Option<ActiveGesture>,
    /// Smooth 0..1 opacity per hovered bottom-right resize corner (keyed by window address).
    resize_hover_addr: Option<String>,
    pub resize_hover_alpha: f32,
    pub resize_bounce: Option<ResizeBounce>,
    /// After a drop/resize-end, hold the preview rect until bridge state catches
    /// up (or 800ms passes) so chrome never snaps to a stale rect mid-flight.
    settling: Option<(String, RectF, f64)>,
    /// Windows whose top-right corner holds an app button (from the corner
    /// watcher): chrome yields there instead of overlapping the button.
    corner_busy: std::collections::HashMap<String, bool>,
    dots_busy: std::collections::HashMap<String, [bool; 5]>,
    pub dial: DialState,
    pub h_dial: DialState,
    pub last_tick_ms: f64,
    pub pointer_pos: Option<Point>,
    pub pointer_output: Option<String>,
    /// Global wheel events from evdev (scroll anywhere, incl. window
    /// middle): (vertical_down_units, horizontal_right_units).
    wheel_rx: Option<std::sync::mpsc::Receiver<(f64, f64)>>,
    wheel_started: bool,
    cursor_cache: Option<(f64, f64, f64)>,
}

impl Default for OverlayController {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayController {
    pub fn new() -> Self {
        Self {
            state: BridgeState::default(),
            settings: OverlaySettings::default(),
            hover: None,
            popover: None,
            active: None,
            resize_hover_addr: None,
            resize_hover_alpha: 0.0,
            resize_bounce: None,
            settling: None,
            corner_busy: std::collections::HashMap::new(),
            dots_busy: std::collections::HashMap::new(),
            dial: DialState::default(),
            h_dial: DialState::default(),
            last_tick_ms: 0.0,
            pointer_pos: None,
            pointer_output: None,
            wheel_rx: None,
            wheel_started: false,
            cursor_cache: None,
        }
    }

    pub fn update_bridge_state(&mut self, next: BridgeState) {
        // Dial notch resets when focus moves to another window.
        let focused_addr = next
            .windows
            .iter()
            .find(|w| w.focused)
            .map(|w| w.address.clone());
        if focused_addr != self.dial.focus_addr {
            self.dial.focus_addr = focused_addr;
            self.dial.accum = 0.0;
            self.dial.dragging = false;
        }
        self.state = next;
        if let Ok(txt) = std::fs::read_to_string("/run/user/1000/ncom-corner-busy.json") {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                let mut cmap = std::collections::HashMap::new();
                let mut dmap = std::collections::HashMap::new();
                if let Some(obj) = v.as_object() {
                    for (k, val) in obj {
                        if let Some(b) = val.as_bool() {
                            cmap.insert(k.clone(), b);
                        } else if let Some(o) = val.as_object() {
                            cmap.insert(
                                k.clone(),
                                o.get("corner").and_then(|x| x.as_bool()).unwrap_or(false),
                            );
                            let mut dots = [false; 5];
                            if let Some(arr) = o.get("dots").and_then(|x| x.as_array()) {
                                for (i, d) in arr.iter().take(5).enumerate() {
                                    dots[i] = d.as_bool().unwrap_or(false);
                                }
                            }
                            dmap.insert(k.clone(), dots);
                        }
                    }
                }
                self.corner_busy = cmap;
                self.dots_busy = dmap;
            }
        }
        // Close popover if target window disappeared.
        if let Some(pop) = &self.popover {
            let addr = match pop {
                PopoverKind::Properties { address }
                | PopoverKind::AppMenu { address }
                | PopoverKind::Settings { address } => address,
            };
            if !self.state.windows.iter().any(|w| &w.address == addr) {
                self.popover = None;
            }
        }
        // Clear active gesture if target window disappeared.
        if let Some(act) = &self.active {
            if !self.state.windows.iter().any(|w| w.address == act.address) {
                self.active = None;
            }
        }
    }

    pub fn is_animating(&self) -> bool {
        let hovering_resize = matches!(
            self.hover,
            Some(HoverTarget::Control {
                part: Part::ResizeCorner,
                ..
            })
        );
        let resizing_now = matches!(
            self.active,
            Some(ActiveGesture {
                part: Part::ResizeCorner,
                ..
            })
        );
        let target_alpha = if hovering_resize || resizing_now { 1.0 } else { 0.0 };
        let alpha_moving = (self.resize_hover_alpha - target_alpha).abs() > 0.01;
        let waiting_for_hold = matches!(
            self.active,
            Some(ActiveGesture {
                part: Part::Dots,
                lifted: false,
                ..
            })
        );
        // A running dwell timer must keep ticking (and redrawing its
        // progress) even while the pointer holds perfectly still.
        let dwelling = matches!(
            self.active,
            Some(ActiveGesture {
                dwell: Some(_),
                ..
            })
        );
        alpha_moving || waiting_for_hold || dwelling || self.resize_bounce.is_some()
    }

    /// Advance animations and press-and-hold timer; returns `(needs_redraw, actions)`.
    pub fn tick(&mut self, now_ms: f64) -> (bool, Vec<BridgeRequest>) {
        let dt = if self.last_tick_ms > 0.0 {
            (now_ms - self.last_tick_ms).clamp(0.0, 100.0)
        } else {
            16.0
        };
        self.last_tick_ms = now_ms;

        let mut redraw = false;
        let mut actions = Vec::new();

        // Global wheel (evdev): scrolling anywhere over the focused
        // window — including the middle — wakes both dials and rolls
        // them 1:1 with the wheel. The app scrolls natively; no
        // injection here.
        if !self.wheel_started {
            self.wheel_started = true;
            self.wheel_rx = spawn_wheel_watch();
        }
        if let Some(rx) = &self.wheel_rx {
            let mut v = 0.0f64;
            let mut h = 0.0f64;
            while let Ok((dv, dh)) = rx.try_recv() {
                v += dv;
                h += dh;
            }
            if v != 0.0 || h != 0.0 {
                if let Some((cx, cy)) = self.cursor_pos(now_ms) {
                    let over_focused = self.state.windows.iter().any(|w| {
                        w.focused
                            && cx >= w.rect.x
                            && cx <= w.rect.x + w.rect.w
                            && cy >= w.rect.y
                            && cy <= w.rect.y + w.rect.h
                    });
                    if over_focused {
                        self.dial.accum += v * 10.0;
                        self.h_dial.accum += h * 10.0;
                        self.dial.show_until_ms = now_ms + 1200.0;
                        self.h_dial.show_until_ms = now_ms + 1200.0;
                        self.dial.active_until_ms = now_ms + 150.0;
                        self.h_dial.active_until_ms = now_ms + 150.0;
                        redraw = true;
                    }
                }
            }
        }

        // Dial reveal fade: hover/scroll/drag shows it, idle hides it.
        // A pointer resting inside a strip keeps its dial revealed.
        if let Some(p) = self.pointer_pos {
            for w in &self.state.windows {
                if w.focused {
                    let r = RectF::new(w.rect.x, w.rect.y, w.rect.w, w.rect.h);
                    if dial_strip_contains(r, p.x, p.y) {
                        self.dial.show_until_ms = now_ms + 900.0;
                    }
                    if hdial_strip_contains(r, p.x, p.y) {
                        self.h_dial.show_until_ms = now_ms + 900.0;
                    }
                }
            }
        }
        {
            let target = if self.dial.dragging || now_ms < self.dial.show_until_ms {
                1.0
            } else {
                0.0
            };
            let step = dt * 0.007;
            let next = if self.dial.alpha < target {
                (self.dial.alpha + step).min(target)
            } else {
                (self.dial.alpha - step).max(target)
            };
            if (next - self.dial.alpha).abs() > 0.001 {
                self.dial.alpha = next;
                redraw = true;
            }
        }
        {
            let target = if self.h_dial.dragging || now_ms < self.h_dial.show_until_ms {
                1.0
            } else {
                0.0
            };
            let step = dt * 0.007;
            let next = if self.h_dial.alpha < target {
                (self.h_dial.alpha + step).min(target)
            } else {
                (self.h_dial.alpha - step).max(target)
            };
            if (next - self.h_dial.alpha).abs() > 0.001 {
                self.h_dial.alpha = next;
                redraw = true;
            }
        }

        // Dwell-to-insert completion: the timer is real elapsed time
        // in the slot; on completion the drag ends and the window
        // tiles in between its two neighbors.
        let dwell_done = match &self.active {
            Some(act) => act
                .dwell
                .as_ref()
                .is_some_and(|d| now_ms - d.since_ms >= DWELL_INSERT_MS),
            None => false,
        };
        if dwell_done {
            if let Some(act) = self.active.take() {
                if let Some(d) = act.dwell {
                    actions.push(BridgeRequest::InsertBetween {
                        address: act.address.clone(),
                        before: d.slot.before.clone(),
                        after: d.slot.after.clone(),
                        vertical: d.slot.vertical,
                    });
                    self.settling = Some((act.address.clone(), d.slot.preview, now_ms));
                    redraw = true;
                }
            }
        } else if matches!(&self.active, Some(act) if act.dwell.is_some()) {
            // Progress fill advances with the timer; redraw each tick.
            redraw = true;
        }

        // Flush coalesced drag sends (latest target wins, max ~83/s).
        if let Some(act) = &mut self.active {
            if now_ms - act.last_send_ms >= 4.0 {
                if let Some((mx, my)) = act.pending_move.take() {
                    act.last_send_ms = now_ms;
                    actions.push(BridgeRequest::Move {
                        address: act.address.clone(),
                        x: mx,
                        y: my,
                    });
                } else if let Some(sz) = act.pending_resize.take() {
                    act.last_send_ms = now_ms;
                    act.last_sent_size = Some(sz);
                    actions.push(BridgeRequest::Resize {
                        address: act.address.clone(),
                        w: sz.0,
                        h: sz.1,
                    });
                }
            }
        }

        // 1. Update bottom-right hover resize arc fade.
        let desired_addr = match (&self.active, &self.hover) {
            (
                Some(ActiveGesture {
                    address,
                    part: Part::ResizeCorner,
                    ..
                }),
                _,
            ) => Some(address.clone()),
            (
                _,
                Some(HoverTarget::Control {
                    address,
                    part: Part::ResizeCorner,
                }),
            ) if self.settings.hover_resize_enabled => Some(address.clone()),
            _ => None,
        };

        if let Some(addr) = desired_addr {
            if self.resize_hover_addr.as_deref() != Some(addr.as_str()) {
                self.resize_hover_addr = Some(addr);
            }
            if self.resize_hover_alpha < 1.0 {
                self.resize_hover_alpha =
                    (self.resize_hover_alpha + (dt / HOVER_FADE_MS) as f32).min(1.0);
                redraw = true;
            }
        } else if self.resize_hover_alpha > 0.0 {
            self.resize_hover_alpha =
                (self.resize_hover_alpha - (dt / HOVER_FADE_MS) as f32).max(0.0);
            if self.resize_hover_alpha <= 0.005 {
                self.resize_hover_alpha = 0.0;
                self.resize_hover_addr = None;
            }
            redraw = true;
        }

        // 2. Non-resizable bounce animation lifecycle.
        if let Some(b) = &self.resize_bounce {
            if now_ms - b.started_ms >= TOAST_DURATION_MS {
                self.resize_bounce = None;
                redraw = true;
            } else {
                redraw = true;
            }
        }

        // 3. Dots hold-to-lift timer: even if pointer stays completely still for HOLD_MS,
        // lift immediately so the user sees immediate tactile feedback.
        if let Some(act) = &mut self.active {
            if act.part == Part::Dots && !act.lifted {
                if let Some(Gesture::DotsLift) = act.recognizer.tick(now_ms) {
                    act.lifted = true;
                    actions.push(BridgeRequest::Focus {
                        address: act.address.clone(),
                    });
                    redraw = true;
                }
            }
        }

        (redraw, actions)
    }

    pub fn active_arc_drag(&self, address: &str) -> Option<((f64, f64), bool)> {
        let act = self.active.as_ref()?;
        if act.part == Part::CornerArc && act.address == address {
            Some((act.arc_pull, act.arc_ready_close))
        } else {
            None
        }
    }

    pub fn is_dots_lifted(&self, address: &str) -> bool {
        matches!(
            &self.active,
            Some(ActiveGesture {
                address: a,
                part: Part::Dots,
                lifted: true,
                ..
            }) if a == address
        )
    }

    pub fn is_resizing(&self, address: &str) -> bool {
        matches!(
            &self.active,
            Some(ActiveGesture {
                address: a,
                part: Part::ResizeCorner,
                ..
            }) if a == address
        )
    }

    pub fn resize_arc_alpha(&self, address: &str) -> f32 {
        if let Some(b) = &self.resize_bounce {
            if b.address == address {
                return 1.0;
            }
        }
        if self.resize_hover_addr.as_deref() == Some(address) {
            self.resize_hover_alpha
        } else {
            0.0
        }
    }

    /// Returns `(offset_px, show_fixed_toast)` when a non-resizable window bounce is active.
    pub fn resize_bounce_visual(&self, address: &str, now_ms: f64) -> Option<(f32, bool)> {
        let b = self.resize_bounce.as_ref()?;
        if b.address != address {
            return None;
        }
        let elapsed = (now_ms - b.started_ms).max(0.0);
        let offset = if elapsed < BOUNCE_DURATION_MS {
            let t = elapsed / BOUNCE_DURATION_MS;
            let damped = (-4.2 * t).exp() * (t * std::f64::consts::TAU * 2.5).sin();
            (damped * 6.5) as f32
        } else {
            0.0
        };
        Some((offset, elapsed < TOAST_DURATION_MS))
    }

    pub fn cursor_hint(&self) -> CursorHint {
        if let Some(act) = &self.active {
            return match act.part {
                Part::Dots if act.lifted => CursorHint::Grabbing,
                Part::ResizeCorner => CursorHint::ResizeNwse,
                _ => CursorHint::Pointer,
            };
        }
        match &self.hover {
            Some(HoverTarget::Control {
                part: Part::ResizeCorner,
                ..
            }) => CursorHint::ResizeNwse,
            Some(HoverTarget::Control {
                part: Part::Dots, ..
            }) => CursorHint::Grab,
            Some(HoverTarget::Control { .. })
            | Some(HoverTarget::MinimizedChip { .. })
            | Some(HoverTarget::PopoverItem { .. }) => CursorHint::Pointer,
            None => CursorHint::Default,
        }
    }

    /// Project current bridge state into one Wayland output's local coordinate space.
    pub fn build_output_view(&self, output_name: &str, width: u32, height: u32) -> OutputView {
        let monitor = self.resolve_monitor(output_name, width, height);
        let local_work_area = RectF::new(
            (monitor.work_area.x - monitor.rect.x).clamp(0.0, monitor.rect.w),
            (monitor.work_area.y - monitor.rect.y).clamp(0.0, monitor.rect.h),
            monitor.work_area.w.clamp(0.0, monitor.rect.w),
            monitor.work_area.h.clamp(0.0, monitor.rect.h),
        );

        // 1. Collect windows on this monitor, excluding fullscreen/tiny/off-workspace.
        let mut on_mon: Vec<WindowInfo> = self
            .state
            .windows
            .iter()
            .filter(|w| !w.fullscreen && !w.pinned && w.rect.w >= MIN_WIN_W && w.rect.h >= MIN_WIN_H)
            .filter(|w| self.window_on_monitor(w, &monitor))
            .cloned()
            .collect();

        // Determine active workspace for this monitor (focused non-pinned window, else first).
        let active_ws = on_mon
            .iter()
            .find(|w| w.focused && !w.pinned)
            .or_else(|| on_mon.iter().find(|w| !w.pinned))
            .map(|w| w.workspace);

        if let Some(ws) = active_ws {
            on_mon.retain(|w| w.pinned || w.workspace == ws);
        }

        // Sort bottom-to-top z-order: tiled < focused-tiled < floating < focused-floating < pinned.
        on_mon.sort_by_key(|w| {
            let tier = if w.pinned {
                4u8
            } else if w.floating && w.focused {
                3u8
            } else if w.floating {
                2u8
            } else if w.focused {
                1u8
            } else {
                0u8
            };
            tier
        });

        // Build local rects (incorporating smooth live preview during drag/resize).
        let local_rects: Vec<RectF> = on_mon
            .iter()
            .map(|w| {
                // During drags the chrome rides the state rect, not the
                // sub-frame pointer rect: the bridge writes the dispatched
                // target into state immediately and the compositor applies
                // it on the next frame, so controls and window move in the
                // same frame. Riding the pointer rect put the controls up
                // to a frame ahead of the window pixels — the float
                // Saidie felt at real drag speeds.
                let _ = &self.active;
                if let Some((addr, srect, started)) = &self.settling {
                    if addr == &w.address && self.last_tick_ms - started < 800.0 {
                        let state_rect = RectF::new(
                            w.rect.x - monitor.rect.x,
                            w.rect.y - monitor.rect.y,
                            w.rect.w,
                            w.rect.h,
                        );
                        let differs = (state_rect.x - srect.x).abs() > 1.0
                            || (state_rect.y - srect.y).abs() > 1.0
                            || (state_rect.w - srect.w).abs() > 1.0
                            || (state_rect.h - srect.h).abs() > 1.0;
                        if differs {
                            // Glide to the compositor's rect instead of snapping:
                            // hold 120ms for state to catch up, then ease over 250ms.
                            let t = ((self.last_tick_ms - started - 60.0) / 110.0)
                                .clamp(0.0, 1.0);
                            let e = t * t * (3.0 - 2.0 * t);
                            return RectF::new(
                                srect.x + (state_rect.x - srect.x) * e,
                                srect.y + (state_rect.y - srect.y) * e,
                                srect.w + (state_rect.w - srect.w) * e,
                                srect.h + (state_rect.h - srect.h) * e,
                            );
                        }
                    }
                }
                RectF::new(
                    w.rect.x - monitor.rect.x,
                    w.rect.y - monitor.rect.y,
                    w.rect.w,
                    w.rect.h,
                )
            })
            .collect();

        // Occluders: every window on this monitor (pinned ones get no chrome
        // but still cover windows below them), in z order.
        let all_rects: Vec<(String, RectF)> = self
            .state
            .windows
            .iter()
            .filter(|w| w.monitor == monitor.id && !w.fullscreen)
            .map(|w| {
                (
                    w.address.clone(),
                    RectF::new(
                        w.rect.x - monitor.rect.x,
                        w.rect.y - monitor.rect.y,
                        w.rect.w,
                        w.rect.h,
            ),
                )
            })
            .collect();

        // 2. Compute per-control visibility with strict occlusion + Noctalia safe-area checks.
        let mut windows = Vec::with_capacity(on_mon.len());
        for (i, w) in on_mon.into_iter().enumerate() {
            let rect = local_rects[i];
            let mut anat = anatomy::anatomy(&rect.to_core());
            let corner_busy = self.corner_busy.get(&w.address).copied().unwrap_or(false);
            if corner_busy {
                // An app button (e.g. tab-close X) owns the corner: yield left.
                anat.pill.x -= 14.0;
            }
            // Dots yield: slide along the top edge to the first spot clear
            // of app UI (tabs/buttons), so chrome never sits on app controls.
            if let Some(dots) = self.dots_busy.get(&w.address) {
                const CANDIDATES: [f64; 5] = [0.0, -46.0, 46.0, -92.0, 92.0];
                if let Some(idx) = dots.iter().position(|b| !b) {
                    let dx = CANDIDATES[idx];
                    if dx != 0.0 {
                        anat.dots_center.x += dx;
                        for pt in anat.dots.iter_mut() {
                            pt.x += dx;
                        }
                    }
                }
            }

            let arc_hit = RectF::new(rect.right() - 34.0, rect.y, 34.0, 34.0);
            let pill_hit = RectF::new(
                anat.pill.x - 7.0,
                (anat.pill.y - 9.0).max(rect.y),
                anat.pill.w + 14.0,
                24.0,
            );
            let dots_hit = RectF::new(
                anat.dots_center.x - 21.0,
                (anat.dots_center.y - 11.0).max(rect.y),
                42.0,
                24.0,
            );
            let resize_hit = RectF::new(
                rect.right() - RESIZE_ZONE,
                rect.bottom() - RESIZE_ZONE,
                RESIZE_ZONE,
                RESIZE_ZONE,
            );

            let my_idx = all_rects
                .iter()
                .position(|(a, _)| a == &w.address)
                .unwrap_or(all_rects.len());
            let above_rects: Vec<RectF> =
                all_rects[my_idx + 1..].iter().map(|(_, r)| *r).collect();
            let above = &above_rects;
            // Hard rule: chrome never draws over another window. Any real
            // overlap (not just center coverage) hides the control.
            let not_covered = |r: RectF| -> bool {
                !above.iter().any(|upper| {
                    let ix = (r.right().min(upper.right()) - r.x.max(upper.x)).max(0.0);
                    let iy = (r.bottom().min(upper.bottom()) - r.y.max(upper.y)).max(0.0);
                    ix * iy > 4.0
                })
            };
            let inside_safe_area = |r: RectF| -> bool {
                let c = r.center();
                c.x >= local_work_area.x
                    && c.x <= local_work_area.right()
                    && c.y >= local_work_area.y - 2.0
                    && c.y <= local_work_area.bottom() + 2.0
            };

            let show_arc = not_covered(arc_hit) && inside_safe_area(arc_hit);
            let show_pill = not_covered(pill_hit) && inside_safe_area(pill_hit);
            let show_dots = not_covered(dots_hit) && inside_safe_area(dots_hit);
            let show_resize_zone = self.settings.hover_resize_enabled
                && not_covered(resize_hit)
                && inside_safe_area(resize_hit);

            // Clip the dial around windows above its strip; hide it only
            // when the strip is almost fully covered (>90%).
            let dial_covered_rects: Vec<RectF> = {
                let strip = RectF::new(rect.right() - 26.0, rect.y + 36.0, 24.0, rect.h - 72.0);
                above.iter().copied().filter(|upper| {
                    let ix = (strip.right().min(upper.right()) - strip.x.max(upper.x)).max(0.0);
                    let iy = (strip.bottom().min(upper.bottom()) - strip.y.max(upper.y)).max(0.0);
                    ix * iy > 4.0
                }).collect()
            };
            let dial_covered = {
                let strip = RectF::new(rect.right() - 26.0, rect.y + 36.0, 24.0, rect.h - 72.0);
                let strip_area = (strip.w * strip.h).max(1.0);
                let mut covered = 0.0;
                for upper in dial_covered_rects.iter() {
                    let ix = (strip.right().min(upper.right()) - strip.x.max(upper.x)).max(0.0);
                    let iy = (strip.bottom().min(upper.bottom()) - strip.y.max(upper.y)).max(0.0);
                    covered += ix * iy;
                }
                covered / strip_area > 0.9
            };
            let dial = if w.focused && !dial_covered {
                dial_rect_for(rect).map(|dr| DialView {
                    rect: dr,
                    frac: self.dial.frac(),
                    rotation: self.dial.accum,
                    dragging: self.dial.dragging,
                    alpha: self.dial.alpha,
                })
            } else {
                None
            };
            let hdial_covered_rects: Vec<RectF> = {
                let strip = RectF::new(rect.x + 36.0, rect.bottom() - 26.0, rect.w - 72.0, 24.0);
                above.iter().copied().filter(|upper| {
                    let ix = (strip.right().min(upper.right()) - strip.x.max(upper.x)).max(0.0);
                    let iy = (strip.bottom().min(upper.bottom()) - strip.y.max(upper.y)).max(0.0);
                    ix * iy > 4.0
                }).collect()
            };
            let hdial_covered = {
                let strip = RectF::new(rect.x + 36.0, rect.bottom() - 26.0, rect.w - 72.0, 24.0);
                let strip_area = (strip.w * strip.h).max(1.0);
                let mut covered = 0.0;
                for upper in hdial_covered_rects.iter() {
                    let ix = (strip.right().min(upper.right()) - strip.x.max(upper.x)).max(0.0);
                    let iy = (strip.bottom().min(upper.bottom()) - strip.y.max(upper.y)).max(0.0);
                    covered += ix * iy;
                }
                covered / strip_area > 0.9
            };
            let hdial = if w.focused && !hdial_covered {
                hdial_rect_for(rect).map(|dr| DialView {
                    rect: dr,
                    frac: self.h_dial.frac(),
                    rotation: self.h_dial.accum,
                    dragging: self.h_dial.dragging,
                    alpha: self.h_dial.alpha,
                })
            } else {
                None
            };
            // Pill + arc hide while scrolling (Saidie) - active wheel/drag
            // only. Hover-revealing a dial must not make the perfected
            // controls vanish (measured 2026-12-18: hover frame had no
            // pill/arc). Fade tracks the active window, not reveal alpha.
            let dial_active = self.dial.dragging
                || self.h_dial.dragging
                || self.last_tick_ms < self.dial.active_until_ms
                || self.last_tick_ms < self.h_dial.active_until_ms;
            let controls_alpha = if w.focused && dial_active {
                (1.0 - self.dial.alpha.max(self.h_dial.alpha)) as f32
            } else {
                1.0
            };
            windows.push(LocalWindow {
                info: w,
                rect,
                anatomy: anat,
                dial_covered_rects,
                hdial_covered_rects,
                show_arc,
                corner_busy,
                show_pill,
                show_dots,
                show_resize_zone,
                arc_hit,
                pill_hit,
                dots_hit,
                resize_hit,
                dial,
                hdial,
                controls_alpha,
            });
        }

        // 3. Minimized restore chips safely docked above Noctalia's bottom dock.
        let chips = self.layout_minimized_chips(&monitor, local_work_area);

        // 4. Open popover layout (if its target window is on this output).
        let popover = self.layout_popover(&windows, local_work_area);

        // 5. Snap preview rect if dragging near an edge.
        let snap_preview_rect = self.active.as_ref().and_then(|act| {
            let edge = act.snap_preview?;
            if windows.iter().any(|w| w.info.address == act.address) {
                Some(snap_rect_for_edge(local_work_area, edge))
            } else {
                None
            }
        });

        // 5b. Dwell-to-insert slot preview with real timer progress.
        let dwell_preview = self.active.as_ref().and_then(|act| {
            let d = act.dwell.as_ref()?;
            if windows.iter().any(|w| w.info.address == act.address) {
                let frac = ((self.last_tick_ms - d.since_ms) / DWELL_INSERT_MS).clamp(0.0, 1.0);
                Some((d.slot.preview, frac, d.slot.vertical))
            } else {
                None
            }
        });

        // 6. Compute minimal click-through input regions.
        let mut input_regions = Vec::new();
        let active_on_this_output = self
            .active
            .as_ref()
            .is_some_and(|a| windows.iter().any(|w| w.info.address == a.address));

        if active_on_this_output || popover.is_some() {
            // While actively dragging or while a popover is open (click-outside dismiss),
            // capture pointer on this output; immediately restores tiny regions on release/close.
            input_regions.push(RectF::new(0.0, 0.0, monitor.rect.w, monitor.rect.h));
        } else {
            for w in &windows {
                if w.show_arc {
                    input_regions.push(w.arc_hit);
                }
                if w.show_pill {
                    input_regions.push(w.pill_hit);
                }
                if w.show_dots {
                    input_regions.push(w.dots_hit);
                }
                if w.show_resize_zone {
                    input_regions.push(w.resize_hit);
                }
                if let Some(d) = w.dial {
                    // While the dial is actively scrolling, its rect leaves
                    // the input region so injected wheel events land on the
                    // app beneath; the implicit pointer grab keeps drag
                    // motion flowing to the overlay until release.
                    if !self.dial.dragging && self.last_tick_ms >= self.dial.active_until_ms {
                        let r = w.rect;
                        let strip = RectF::new(r.right() - 26.0, r.y + 36.0, 24.0, r.h - 72.0);
                        input_regions.extend(subtract_rects(strip, &w.dial_covered_rects));
                        let _ = d;
                    }
                }
                if w.hdial.is_some() {
                    if !self.h_dial.dragging && self.last_tick_ms >= self.h_dial.active_until_ms {
                        let r = w.rect;
                        let strip = RectF::new(r.x + 36.0, r.bottom() - 26.0, r.w - 72.0, 24.0);
                        // Dock-click fix (2026-12-11 track L): the focused
                        // window's hdial strip sits in the Noctalia dock
                        // band (layer 0,706 1366x62 measured) and ate dock
                        // icon clicks in the pill's lower half. Subtract
                        // the dock pill span (center +-320px, bottom 62px)
                        // from hdial input; hdial keeps left/right thirds.
                        let dock_pill = RectF::new(
                            monitor.rect.x + monitor.rect.w / 2.0 - 320.0,
                            monitor.rect.bottom() - 62.0,
                            640.0,
                            62.0,
                        );
                        let mut cuts = w.hdial_covered_rects.clone();
                        cuts.push(dock_pill);
                        input_regions.extend(subtract_rects(strip, &cuts));
                    }
                }
            }
            for chip in &chips {
                input_regions.push(chip.rect);
            }
        }

        OutputView {
            monitor,
            local_work_area,
            windows,
            chips,
            popover,
            snap_preview_rect,
            dwell_preview,
            input_regions,
        }
    }

    pub fn handle_pointer_motion(
        &mut self,
        output_name: &str,
        view: &OutputView,
        x: f64,
        y: f64,
        now_ms: f64,
    ) -> (bool, Vec<BridgeRequest>) {
        self.pointer_pos = Some(Point::new(x, y));
        self.pointer_output = Some(output_name.to_string());

        let mut actions = Vec::new();
        let mut redraw = false;

        if self.dial.dragging {
            let dy = y - self.dial.last_y;
            self.dial.last_y = y;
            self.dial.accum += dy * 2.5;
            self.dial.pending_wheel -= dy * 2.5 / 10.0;
            self.dial.active_until_ms = now_ms + 150.0;
            self.dial.show_until_ms = now_ms + 900.0;
            self.h_dial.show_until_ms = now_ms + 900.0;
            return (true, actions);
        }
        if self.h_dial.dragging {
            let dx = x - self.h_dial.last_x;
            self.h_dial.last_x = x;
            self.h_dial.accum += dx * 2.5;
            self.h_dial.pending_hwheel += dx * 2.5 / 10.0;
            self.h_dial.active_until_ms = now_ms + 150.0;
            self.h_dial.show_until_ms = now_ms + 900.0;
            self.dial.show_until_ms = now_ms + 900.0;
            return (true, actions);
        }

        // Hovering the dial strip reveals the dial.
        for w in view.windows.iter().rev() {
            if w.dial.is_some() && dial_strip_contains(w.rect, x, y) {
                if now_ms >= self.dial.show_until_ms {
                    redraw = true;
                }
                self.dial.show_until_ms = now_ms + 900.0;
                break;
            }
        }
        for w in view.windows.iter().rev() {
            if w.hdial.is_some() && hdial_strip_contains(w.rect, x, y) {
                if now_ms >= self.h_dial.show_until_ms {
                    redraw = true;
                }
                self.h_dial.show_until_ms = now_ms + 900.0;
                break;
            }
        }

        if let Some(act) = &mut self.active {
            let sample = PointerSample::new(PointerKind::Move, x, y, now_ms);
            let gestures = act.recognizer.update(&sample);

            match act.part {
                Part::CornerArc => {
                    // Track inward pull (down-left) visually with soft clamping up to 12px.
                    let dx = (x - act.start_pointer.x).clamp(-12.0, 3.0);
                    let dy = (y - act.start_pointer.y).clamp(-3.0, 12.0);
                    let inward = (-dx + dy) * 0.7071;
                    let ready = inward >= ncom_core::gesture::FLICK_MIN_DIST;
                    if (act.arc_pull.0 - dx).abs() > 0.25
                        || (act.arc_pull.1 - dy).abs() > 0.25
                        || act.arc_ready_close != ready
                    {
                        act.arc_pull = (dx, dy);
                        act.arc_ready_close = ready;
                        redraw = true;
                    }
                    let _ = gestures;
                }
                Part::Dots => {
                    for g in gestures {
                        match g {
                            Gesture::DotsLift => {
                                act.lifted = true;
                                // Rebase on the freshest bridge rect so a stale
                                // press-time rect can't teleport the window back.
                                if let Some(w) = self
                                    .state
                                    .windows
                                    .iter()
                                    .find(|w| w.address == act.address)
                                {
                                    act.orig_rect = RectF::new(
                                        w.rect.x - view.monitor.rect.x,
                                        w.rect.y - view.monitor.rect.y,
                                        w.rect.w,
                                        w.rect.h,
                                    );
                                }
                                actions.push(BridgeRequest::Focus {
                                    address: act.address.clone(),
                                });
                                redraw = true;
                            }
                            Gesture::DotsDrag { dx, dy, .. } => {
                                act.lifted = true;
                                let new_local_x = (act.orig_rect.x + dx).clamp(
                                    view.local_work_area.x - act.orig_rect.w * 0.5,
                                    view.local_work_area.right() - 80.0,
                                );
                                let new_local_y = (act.orig_rect.y + dy).clamp(
                                    view.local_work_area.y,
                                    view.local_work_area.bottom() - 48.0,
                                );
                                act.live_rect = Some(RectF::new(
                                    new_local_x,
                                    new_local_y,
                                    act.orig_rect.w,
                                    act.orig_rect.h,
                                ));
                                act.snap_preview = detect_snap_edge(view.local_work_area, x, y);
                                // Dwell-to-insert: edge snap owns the screen
                                // edges; the slot dwell only counts between
                                // two tiled neighbors. Leaving the zone (or
                                // entering a different slot) resets the timer.
                                let slot = if act.snap_preview.is_some() {
                                    None
                                } else {
                                    let ws = view
                                        .windows
                                        .iter()
                                        .find(|w| w.info.address == act.address)
                                        .map(|w| w.info.workspace)
                                        .unwrap_or(0);
                                    act.live_rect.and_then(|lr| {
                                        detect_slot(lr.center(), &act.address, ws, &view.windows)
                                    })
                                };
                                match slot {
                                    Some(s) => {
                                        let same = act.dwell.as_ref().is_some_and(|d| {
                                            d.slot.before == s.before
                                                && d.slot.after == s.after
                                                && d.slot.vertical == s.vertical
                                        });
                                        if same {
                                            if let Some(d) = &mut act.dwell {
                                                d.slot.preview = s.preview;
                                            }
                                        } else {
                                            act.dwell = Some(Dwell {
                                                slot: s,
                                                since_ms: now_ms,
                                            });
                                        }
                                    }
                                    None => act.dwell = None,
                                }
                                let target = (
                                    (view.monitor.rect.x + new_local_x).round(),
                                    (view.monitor.rect.y + new_local_y).round(),
                                );
                                if now_ms - act.last_send_ms >= 4.0 {
                                    act.last_send_ms = now_ms;
                                    act.pending_move = None;
                                    actions.push(BridgeRequest::Move {
                                        address: act.address.clone(),
                                        x: target.0,
                                        y: target.1,
                                    });
                                } else {
                                    act.pending_move = Some(target);
                                }
                                redraw = true;
                            }
                            _ => {}
                        }
                    }
                }
                Part::ResizeCorner => {
                    for g in gestures {
                        if let Gesture::ResizeDrag { dx, dy } = g {
                            if !act.resizable {
                                if self.resize_bounce.is_none() {
                                    self.resize_bounce = Some(ResizeBounce {
                                        address: act.address.clone(),
                                        started_ms: now_ms,
                                    });
                                    redraw = true;
                                }
                            } else {
                                // Anchor: top-left never moves during resize. Cap size
                                // at the work-area edge from the anchor so the
                                // compositor never has to shift the window to fit.
                                let max_w = (view.local_work_area.right() - act.orig_rect.x)
                                    .max(RESIZE_MIN_W);
                                let max_h = (view.local_work_area.bottom() - act.orig_rect.y)
                                    .max(RESIZE_MIN_H);
                                let new_w = (act.orig_rect.w + dx).clamp(RESIZE_MIN_W, max_w);
                                let new_h = (act.orig_rect.h + dy).clamp(RESIZE_MIN_H, max_h);
                                // Apply live so window and chrome stay locked together.
                                let sent = (new_w.round(), new_h.round());
                                if act.last_sent_size != Some(sent) {
                                    if now_ms - act.last_send_ms >= 4.0 {
                                        act.last_send_ms = now_ms;
                                        act.last_sent_size = Some(sent);
                                        act.pending_resize = None;
                                        actions.push(BridgeRequest::Resize {
                                            address: act.address.clone(),
                                            w: sent.0,
                                            h: sent.1,
                                        });
                                    } else {
                                        act.pending_resize = Some(sent);
                                    }
                                }
                                act.live_rect = Some(RectF::new(
                                    act.orig_rect.x,
                                    act.orig_rect.y,
                                    new_w,
                                    new_h,
                                ));
                                redraw = true;
                            }
                        }
                    }
                }
                Part::Pill | Part::Content => {}
            }
            return (redraw, actions);
        }

        // Update hover state when not actively dragging.
        let next_hover = hit_test_view(view, x, y);
        if next_hover != self.hover {
            self.hover = next_hover;
            redraw = true;
        }
        (redraw, actions)
    }

    /// Wheel over the dial: accumulate + queue injection. Returns redraw.
    pub fn handle_pointer_axis(
        &mut self,
        view: &OutputView,
        x: f64,
        y: f64,
        vertical: f64,
        now_ms: f64,
    ) -> bool {
        for w in view.windows.iter().rev() {
            if let Some(d) = w.dial {
                if d.rect.contains(x, y) {
                    self.dial.accum += vertical * 1.5;
                    self.dial.pending_wheel -= vertical * 1.5 / 10.0;
                    self.dial.active_until_ms = now_ms + 150.0;
                    self.dial.show_until_ms = now_ms + 1400.0;
                    return true;
                }
            }
            if let Some(d) = w.hdial {
                if d.rect.contains(x, y) {
                    // Vertical wheel over the bottom strip scrolls
                    // horizontally through the bottom dial.
                    self.h_dial.accum += vertical * 1.5;
                    self.h_dial.pending_hwheel += vertical * 1.5 / 10.0;
                    self.h_dial.active_until_ms = now_ms + 150.0;
                    self.h_dial.show_until_ms = now_ms + 1400.0;
                    return true;
                }
            }
        }
        false
    }

    pub fn handle_pointer_leave(&mut self) -> bool {
        self.pointer_pos = None;
        if self.active.is_none() && self.hover.is_some() {
            self.hover = None;
            return true;
        }
        false
    }

    pub fn handle_pointer_press(
        &mut self,
        output_name: &str,
        view: &OutputView,
        x: f64,
        y: f64,
        now_ms: f64,
    ) -> (bool, Vec<BridgeRequest>) {
        self.pointer_pos = Some(Point::new(x, y));
        self.pointer_output = Some(output_name.to_string());

        let mut actions = Vec::new();

        // 1. If a popover is open, handle item click or click-outside dismiss.
        if let Some(pop) = &view.popover {
            if let Some(item) = pop.items.iter().find(|it| it.rect.contains(x, y)) {
                let mut reqs = self.execute_popover_action(item.action.clone());
                actions.append(&mut reqs);
                return (true, actions);
            }
            if !pop.rect.contains(x, y) {
                self.popover = None;
                return (true, actions);
            }
            // Click on non-interactive padding inside popover consumes click safely.
            return (false, actions);
        }

        // 2. Check minimized restore chips.
        if let Some(chip) = view.chips.iter().find(|c| c.rect.contains(x, y)) {
            actions.push(BridgeRequest::Restore {
                address: chip.address.clone(),
            });
            return (true, actions);
        }

        // 2b. Scroll dial capture (focused window's right edge path).
        // Window controls win where they overlap the path (corner arc
        // top-right, resize corner bottom-right, pill, dots).
        for w in view.windows.iter().rev() {
            let on_control = (w.show_arc && w.arc_hit.contains(x, y))
                || (w.show_pill && w.pill_hit.contains(x, y))
                || (w.show_dots && w.dots_hit.contains(x, y))
                || (w.show_resize_zone && w.resize_hit.contains(x, y));
            if w.dial.is_some() && !on_control && dial_strip_contains(w.rect, x, y) && dial_path_distance(w.rect, x, y) < 15.0
                && !w.dial_covered_rects.iter().any(|r| r.contains(x, y)) {
                self.dial.dragging = true;
                self.dial.last_y = y;
                self.dial.active_until_ms = now_ms + 150.0;
                self.dial.show_until_ms = now_ms + 900.0;
                return (true, actions);
            }
            if w.hdial.is_some() && !on_control && hdial_strip_contains(w.rect, x, y) && hdial_path_distance(w.rect, x, y) < 15.0
                && !w.hdial_covered_rects.iter().any(|r| r.contains(x, y)) {
                self.h_dial.dragging = true;
                self.h_dial.last_x = x;
                self.h_dial.active_until_ms = now_ms + 150.0;
                self.h_dial.show_until_ms = now_ms + 900.0;
                return (true, actions);
            }
        }

        // 3. Check window controls (top-most window first).
        for w in view.windows.iter().rev() {
            let hit_part = if w.show_arc && w.arc_hit.contains(x, y) {
                Some(Part::CornerArc)
            } else if w.show_pill && w.pill_hit.contains(x, y) {
                Some(Part::Pill)
            } else if w.show_dots && w.dots_hit.contains(x, y) {
                Some(Part::Dots)
            } else if w.show_resize_zone && w.resize_hit.contains(x, y) {
                Some(Part::ResizeCorner)
            } else {
                None
            };

            if let Some(part) = hit_part {
                let sample = PointerSample::new(PointerKind::Down, x, y, now_ms);
                let recognizer = Recognizer::begin(part, &sample);
                if part == Part::ResizeCorner && !w.info.resizable {
                    self.resize_bounce = Some(ResizeBounce {
                        address: w.info.address.clone(),
                        started_ms: now_ms,
                    });
                }
                self.active = Some(ActiveGesture {
                    address: w.info.address.clone(),
                    part,
                    recognizer,
                    orig_rect: w.rect,
                    start_pointer: Point::new(x, y),
                    lifted: false,
                    resizable: w.info.resizable,
                    arc_pull: (0.0, 0.0),
                    arc_ready_close: false,
                    snap_preview: None,
                    dwell: None,
                    live_rect: None,
                    last_sent_size: None,
                    last_send_ms: 0.0,
                    pending_move: None,
                    pending_resize: None,
                });
                return (true, actions);
            }
        }

        (false, actions)
    }

    pub fn handle_pointer_release(
        &mut self,
        view: &OutputView,
        x: f64,
        y: f64,
        now_ms: f64,
    ) -> (bool, Vec<BridgeRequest>) {
        if self.dial.dragging {
            self.dial.dragging = false;
            self.dial.active_until_ms = now_ms + 120.0;
            return (true, Vec::new());
        }
        if self.h_dial.dragging {
            self.h_dial.dragging = false;
            self.h_dial.active_until_ms = now_ms + 120.0;
            return (true, Vec::new());
        }
        let Some(mut act) = self.active.take() else {
            return (false, Vec::new());
        };
        let mut actions = Vec::new();
        let sample = PointerSample::new(PointerKind::Up, x, y, now_ms);
        let gestures = act.recognizer.update(&sample);

        for gesture in gestures {
            match gesture {
                Gesture::ArcFlickClose { .. } => {
                    actions.push(BridgeRequest::Close {
                        address: act.address.clone(),
                    });
                }
                Gesture::ArcRelease => {
                    // Deliberate flick required; spring back without closing.
                }
                Gesture::PillSwipeDown => {
                    actions.push(BridgeRequest::Minimize {
                        address: act.address.clone(),
                    });
                }
                Gesture::PillSwipeUp => {
                    let is_max = self
                        .state
                        .windows
                        .iter()
                        .find(|w| w.address == act.address)
                        .is_some_and(|w| w.maximized);
                    if is_max {
                        actions.push(BridgeRequest::Restore {
                            address: act.address.clone(),
                        });
                    } else {
                        actions.push(BridgeRequest::Maximize {
                            address: act.address.clone(),
                        });
                    }
                }
                Gesture::PillTap => {
                    self.popover = Some(PopoverKind::Properties {
                        address: act.address.clone(),
                    });
                }
                Gesture::DotsTap => {
                    self.popover = Some(PopoverKind::AppMenu {
                        address: act.address.clone(),
                    });
                }
                Gesture::DotsDrop { .. } => {
                    if act.snap_preview.is_none() {
                        if let Some(lr) = act.live_rect {
                            self.settling = Some((act.address.clone(), lr, now_ms));
                        }
                    }
                    if let Some(edge) = act.snap_preview {
                        actions.push(BridgeRequest::Snap {
                            address: act.address.clone(),
                            edge,
                        });
                    }
                }
                Gesture::ResizeEnd { dx, dy } => {
                    if !act.resizable {
                        self.resize_bounce = Some(ResizeBounce {
                            address: act.address.clone(),
                            started_ms: now_ms,
                        });
                    } else if dx.hypot(dy) > 2.0 {
                        let max_w = (view.local_work_area.right() - act.orig_rect.x)
                            .max(RESIZE_MIN_W);
                        let max_h = (view.local_work_area.bottom() - act.orig_rect.y)
                            .max(RESIZE_MIN_H);
                        let new_w = (act.orig_rect.w + dx).clamp(RESIZE_MIN_W, max_w);
                        let new_h = (act.orig_rect.h + dy).clamp(RESIZE_MIN_H, max_h);
                        actions.push(BridgeRequest::Resize {
                            address: act.address.clone(),
                            w: new_w.round(),
                            h: new_h.round(),
                        });
                        let srect = act.live_rect.unwrap_or(RectF::new(
                            act.orig_rect.x,
                            act.orig_rect.y,
                            new_w.round(),
                            new_h.round(),
                        ));
                        self.settling = Some((act.address.clone(), srect, now_ms));
                    }
                }
                _ => {}
            }
        }

        // Refresh hover under release point.
        self.hover = hit_test_view(view, x, y);
        (true, actions)
    }

    fn execute_popover_action(&mut self, action: PopoverAction) -> Vec<BridgeRequest> {
        let mut reqs = Vec::new();
        match action {
            PopoverAction::ClosePopover => {
                self.popover = None;
            }
            PopoverAction::OpenProperties(address) => {
                self.popover = Some(PopoverKind::Properties { address });
            }
            PopoverAction::OpenAppMenu(address) => {
                self.popover = Some(PopoverKind::AppMenu { address });
            }
            PopoverAction::OpenSettings(address) => {
                self.popover = Some(PopoverKind::Settings { address });
            }
            PopoverAction::Minimize(address) => {
                self.popover = None;
                reqs.push(BridgeRequest::Minimize { address });
            }
            PopoverAction::MaximizeOrRestore { address, maximized } => {
                self.popover = None;
                if maximized {
                    reqs.push(BridgeRequest::Restore { address });
                } else {
                    reqs.push(BridgeRequest::Maximize { address });
                }
            }
            PopoverAction::Snap { address, edge } => {
                self.popover = None;
                reqs.push(BridgeRequest::Snap { address, edge });
            }
            PopoverAction::ToggleFloat(address) => {
                reqs.push(BridgeRequest::ToggleFloat { address });
            }
            PopoverAction::TogglePin(address) => {
                reqs.push(BridgeRequest::TogglePin { address });
            }
            PopoverAction::CloseWindow(address) => {
                self.popover = None;
                reqs.push(BridgeRequest::Close { address });
            }
            PopoverAction::ToggleGlass => {
                let next = !self.state.glass.enabled;
                self.state.glass.enabled = next;
                reqs.push(BridgeRequest::SetGlass {
                    enabled: Some(next),
                    shadow: None,
                    refraction: None,
                    bulb: None,
                });
            }
            PopoverAction::ToggleShadow => {
                let next = !self.state.glass.shadow;
                self.state.glass.shadow = next;
                reqs.push(BridgeRequest::SetGlass {
                    enabled: None,
                    shadow: Some(next),
                    refraction: None,
                    bulb: None,
                });
            }
            PopoverAction::AdjustRefraction(delta) => {
                let cur = self.state.glass.refraction;
                let next = if cur > 1.5 {
                    (cur + delta * 50.0).round().clamp(0.0, 100.0)
                } else {
                    (((cur + delta) * 10.0).round() / 10.0).clamp(0.0, 1.0)
                };
                self.state.glass.refraction = next;
                reqs.push(BridgeRequest::SetGlass {
                    enabled: None,
                    shadow: None,
                    refraction: Some(next),
                    bulb: None,
                });
            }
            PopoverAction::AdjustBulb(delta) => {
                let cur = self.state.glass.bulb;
                let next = if cur > 1.5 {
                    (cur + delta * 50.0).round().clamp(0.0, 100.0)
                } else {
                    (((cur + delta) * 10.0).round() / 10.0).clamp(0.0, 1.0)
                };
                self.state.glass.bulb = next;
                reqs.push(BridgeRequest::SetGlass {
                    enabled: None,
                    shadow: None,
                    refraction: None,
                    bulb: Some(next),
                });
            }
            PopoverAction::ToggleHoverResize => {
                self.settings.hover_resize_enabled = !self.settings.hover_resize_enabled;
            }
            PopoverAction::ToggleHighContrast => {
                self.settings.high_contrast = !self.settings.high_contrast;
            }
        }
        reqs
    }

    fn resolve_monitor(&self, output_name: &str, width: u32, height: u32) -> MonitorInfo {
        if let Some(m) = self.state.monitors.iter().find(|m| m.name == output_name) {
            return m.clone();
        }
        if let Some(m) = self.state.monitors.first() {
            return m.clone();
        }
        let w = width.max(1) as f64;
        let h = height.max(1) as f64;
        MonitorInfo {
            id: 0,
            name: output_name.to_string(),
            rect: RectF::new(0.0, 0.0, w, h),
            work_area: RectF::new(0.0, 0.0, w, h),
        }
    }

    fn window_on_monitor(&self, w: &WindowInfo, monitor: &MonitorInfo) -> bool {
        if self.state.monitors.len() <= 1 {
            return true;
        }
        if w.monitor == monitor.id {
            return true;
        }
        let c = w.rect.center();
        monitor.rect.contains(c.x, c.y)
    }

    fn layout_minimized_chips(&self, monitor: &MonitorInfo, work_area: RectF) -> Vec<MinimizedChip> {
        let mins: Vec<&WindowInfo> = self
            .state
            .minimized
            .iter()
            .filter(|w| self.state.monitors.len() <= 1 || w.monitor == monitor.id)
            .collect();
        if mins.is_empty() {
            return Vec::new();
        }

        let max_total_w = (work_area.w - 32.0).max(160.0);
        let mut widths: Vec<f64> = Vec::with_capacity(mins.len());
        let mut labels: Vec<String> = Vec::with_capacity(mins.len());
        for w in &mins {
            let base = if !w.app.is_empty() {
                short_app_name(&w.app)
            } else if !w.title.is_empty() {
                w.title.clone()
            } else {
                "Window".into()
            };
            let approx_w = (base.chars().count() as f64 * 7.6 + 44.0).clamp(84.0, 176.0);
            labels.push(base);
            widths.push(approx_w);
        }

        // Trim chip count if too many to fit cleanly in one tidy row above Noctalia's dock.
        let mut total_w = 0.0;
        let mut count = 0;
        for w in &widths {
            let add = if count == 0 { *w } else { *w + CHIP_GAP };
            if total_w + add > max_total_w && count > 0 {
                break;
            }
            total_w += add;
            count += 1;
        }

        let mut x = work_area.x + (work_area.w - total_w) * 0.5;
        let y = (work_area.bottom() - CHIP_BOTTOM_MARGIN - CHIP_H).max(work_area.y + 8.0);

        let mut chips = Vec::with_capacity(count);
        for i in 0..count {
            chips.push(MinimizedChip {
                address: mins[i].address.clone(),
                label: labels[i].clone(),
                app: mins[i].app.clone(),
                rect: RectF::new(x, y, widths[i], CHIP_H),
            });
            x += widths[i] + CHIP_GAP;
        }
        chips
    }

    fn layout_popover(
        &self,
        windows: &[LocalWindow],
        work_area: RectF,
    ) -> Option<PopoverLayout> {
        let kind = self.popover.as_ref()?.clone();
        let addr = match &kind {
            PopoverKind::Properties { address }
            | PopoverKind::AppMenu { address }
            | PopoverKind::Settings { address } => address,
        };
        let win = windows.iter().find(|w| &w.info.address == addr)?;

        match &kind {
            PopoverKind::Properties { address } => {
                let card_w = 274.0;
                let card_h = 318.0;
                let x = (win.anatomy.pill.right() - card_w + 18.0)
                    .clamp(work_area.x + 8.0, (work_area.right() - card_w - 8.0).max(work_area.x + 8.0));
                let y = (win.rect.y + 28.0)
                    .clamp(work_area.y + 8.0, (work_area.bottom() - card_h - 8.0).max(work_area.y + 8.0));
                let rect = RectF::new(x, y, card_w, card_h);

                let row_x = x + 12.0;
                let row_w = card_w - 24.0;
                let items = vec![
                    PopoverHitItem {
                        id: "prop_pin",
                        rect: RectF::new(row_x, y + 132.0, row_w, 30.0),
                        action: PopoverAction::TogglePin(address.clone()),
                    },
                    PopoverHitItem {
                        id: "prop_float",
                        rect: RectF::new(row_x, y + 166.0, row_w, 30.0),
                        action: PopoverAction::ToggleFloat(address.clone()),
                    },
                    PopoverHitItem {
                        id: "prop_glass",
                        rect: RectF::new(row_x, y + 200.0, row_w, 30.0),
                        action: PopoverAction::ToggleGlass,
                    },
                    PopoverHitItem {
                        id: "prop_settings",
                        rect: RectF::new(row_x, y + 242.0, row_w, 32.0),
                        action: PopoverAction::OpenSettings(address.clone()),
                    },
                ];
                Some(PopoverLayout { kind, rect, items })
            }
            PopoverKind::AppMenu { address } => {
                let card_w = 236.0;
                let card_h = 316.0;
                let x = (win.anatomy.dots_center.x - card_w * 0.5)
                    .clamp(work_area.x + 8.0, (work_area.right() - card_w - 8.0).max(work_area.x + 8.0));
                let y = (win.rect.y + 28.0)
                    .clamp(work_area.y + 8.0, (work_area.bottom() - card_h - 8.0).max(work_area.y + 8.0));
                let rect = RectF::new(x, y, card_w, card_h);

                let row_x = x + 10.0;
                let row_w = card_w - 20.0;
                let snap_w = (row_w - 12.0) / 3.0;
                let snap_y = y + 108.0;
                let quarter_w = (row_w - 18.0) / 4.0;
                let quarter_y = y + 140.0;
                let items = vec![
                    PopoverHitItem {
                        id: "menu_min",
                        rect: RectF::new(row_x, y + 42.0, row_w, 28.0),
                        action: PopoverAction::Minimize(address.clone()),
                    },
                    PopoverHitItem {
                        id: "menu_max",
                        rect: RectF::new(row_x, y + 72.0, row_w, 28.0),
                        action: PopoverAction::MaximizeOrRestore {
                            address: address.clone(),
                            maximized: win.info.maximized,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_snap_left",
                        rect: RectF::new(row_x, snap_y, snap_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::Left,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_snap_top",
                        rect: RectF::new(row_x + snap_w + 6.0, snap_y, snap_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::Top,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_snap_right",
                        rect: RectF::new(row_x + (snap_w + 6.0) * 2.0, snap_y, snap_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::Right,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_q_tl",
                        rect: RectF::new(row_x, quarter_y, quarter_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::TopLeft,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_q_tr",
                        rect: RectF::new(row_x + quarter_w + 6.0, quarter_y, quarter_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::TopRight,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_q_bl",
                        rect: RectF::new(row_x + (quarter_w + 6.0) * 2.0, quarter_y, quarter_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::BottomLeft,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_q_br",
                        rect: RectF::new(row_x + (quarter_w + 6.0) * 3.0, quarter_y, quarter_w, 26.0),
                        action: PopoverAction::Snap {
                            address: address.clone(),
                            edge: SnapEdge::BottomRight,
                        },
                    },
                    PopoverHitItem {
                        id: "menu_float",
                        rect: RectF::new(row_x, y + 176.0, row_w, 28.0),
                        action: PopoverAction::ToggleFloat(address.clone()),
                    },
                    PopoverHitItem {
                        id: "menu_pin",
                        rect: RectF::new(row_x, y + 206.0, row_w, 28.0),
                        action: PopoverAction::TogglePin(address.clone()),
                    },
                    PopoverHitItem {
                        id: "menu_props",
                        rect: RectF::new(row_x, y + 240.0, row_w, 28.0),
                        action: PopoverAction::OpenProperties(address.clone()),
                    },
                    PopoverHitItem {
                        id: "menu_settings",
                        rect: RectF::new(row_x, y + 272.0, row_w, 28.0),
                        action: PopoverAction::OpenSettings(address.clone()),
                    },
                    PopoverHitItem {
                        id: "menu_close",
                        rect: RectF::new(row_x, y + 308.0, row_w, 30.0),
                        action: PopoverAction::CloseWindow(address.clone()),
                    },
                ];
                Some(PopoverLayout { kind, rect, items })
            }
            PopoverKind::Settings { address } => {
                let card_w = 290.0;
                let card_h = 304.0;
                let x = (win.anatomy.dots_center.x - card_w * 0.5)
                    .clamp(work_area.x + 8.0, (work_area.right() - card_w - 8.0).max(work_area.x + 8.0));
                let y = (win.rect.y + 28.0)
                    .clamp(work_area.y + 8.0, (work_area.bottom() - card_h - 8.0).max(work_area.y + 8.0));
                let rect = RectF::new(x, y, card_w, card_h);

                let row_x = x + 12.0;
                let row_w = card_w - 24.0;
                let items = vec![
                    PopoverHitItem {
                        id: "set_back",
                        rect: RectF::new(x + card_w - 64.0, y + 12.0, 52.0, 24.0),
                        action: PopoverAction::OpenAppMenu(address.clone()),
                    },
                    PopoverHitItem {
                        id: "set_glass",
                        rect: RectF::new(row_x, y + 50.0, row_w, 30.0),
                        action: PopoverAction::ToggleGlass,
                    },
                    PopoverHitItem {
                        id: "set_shadow",
                        rect: RectF::new(row_x, y + 84.0, row_w, 30.0),
                        action: PopoverAction::ToggleShadow,
                    },
                    PopoverHitItem {
                        id: "set_ref_dec",
                        rect: RectF::new(row_x + 150.0, y + 124.0, 26.0, 24.0),
                        action: PopoverAction::AdjustRefraction(-0.1),
                    },
                    PopoverHitItem {
                        id: "set_ref_inc",
                        rect: RectF::new(row_x + row_w - 26.0, y + 124.0, 26.0, 24.0),
                        action: PopoverAction::AdjustRefraction(0.1),
                    },
                    PopoverHitItem {
                        id: "set_bulb_dec",
                        rect: RectF::new(row_x + 150.0, y + 162.0, 26.0, 24.0),
                        action: PopoverAction::AdjustBulb(-0.1),
                    },
                    PopoverHitItem {
                        id: "set_bulb_inc",
                        rect: RectF::new(row_x + row_w - 26.0, y + 162.0, 26.0, 24.0),
                        action: PopoverAction::AdjustBulb(0.1),
                    },
                    PopoverHitItem {
                        id: "set_hover_resize",
                        rect: RectF::new(row_x, y + 206.0, row_w, 30.0),
                        action: PopoverAction::ToggleHoverResize,
                    },
                    PopoverHitItem {
                        id: "set_high_contrast",
                        rect: RectF::new(row_x, y + 240.0, row_w, 30.0),
                        action: PopoverAction::ToggleHighContrast,
                    },
                ];
                Some(PopoverLayout { kind, rect, items })
            }
        }
    }
}


fn hit_test_view(view: &OutputView, x: f64, y: f64) -> Option<HoverTarget> {
    if let Some(pop) = &view.popover {
        if let Some(item) = pop.items.iter().find(|it| it.rect.contains(x, y)) {
            return Some(HoverTarget::PopoverItem { id: item.id });
        }
        return None;
    }
    if let Some(chip) = view.chips.iter().find(|c| c.rect.contains(x, y)) {
        return Some(HoverTarget::MinimizedChip {
            address: chip.address.clone(),
        });
    }
    for w in view.windows.iter().rev() {
        if w.show_arc && w.arc_hit.contains(x, y) {
            return Some(HoverTarget::Control {
                address: w.info.address.clone(),
                part: Part::CornerArc,
            });
        }
        if w.show_pill && w.pill_hit.contains(x, y) {
            return Some(HoverTarget::Control {
                address: w.info.address.clone(),
                part: Part::Pill,
            });
        }
        if w.show_dots && w.dots_hit.contains(x, y) {
            return Some(HoverTarget::Control {
                address: w.info.address.clone(),
                part: Part::Dots,
            });
        }
        if w.show_resize_zone && w.resize_hit.contains(x, y) {
            return Some(HoverTarget::Control {
                address: w.info.address.clone(),
                part: Part::ResizeCorner,
            });
        }
    }
    None
}

/// Find the slot between two adjacent tiled windows whose boundary
/// zone contains `center` (the dragged window's center). Only tiled,
/// non-fullscreen windows on the dragged window's workspace count.
/// Returns the closest boundary when several qualify.
pub fn detect_slot(
    center: Point,
    dragged: &str,
    dragged_workspace: i64,
    windows: &[LocalWindow],
) -> Option<Slot> {
    let tiled: Vec<&LocalWindow> = windows
        .iter()
        .filter(|w| {
            w.info.address != dragged
                && !w.info.floating
                && !w.info.fullscreen
                && !w.info.maximized
                && w.info.workspace == dragged_workspace
        })
        .collect();
    let mut best: Option<(f64, Slot)> = None;
    for a in &tiled {
        for b in &tiled {
            if a.info.address == b.info.address {
                continue;
            }
            // Side-by-side neighbors: a left of b, vertical boundary.
            let gap_x = b.rect.x - a.rect.right();
            if (-4.0..=SLOT_MAX_GAP).contains(&gap_x) {
                let top = a.rect.y.max(b.rect.y);
                let bottom = a.rect.bottom().min(b.rect.bottom());
                let overlap = bottom - top;
                if overlap >= SLOT_MIN_OVERLAP_FRAC * a.rect.h.min(b.rect.h) {
                    let boundary = (a.rect.right() + b.rect.x) * 0.5;
                    let dist = (center.x - boundary).abs();
                    if dist <= SLOT_ZONE_HALF && center.y >= top && center.y <= bottom {
                        let preview = RectF::new(
                            b.rect.x,
                            b.rect.y,
                            ((b.rect.w - gap_x.max(0.0)) * 0.5).max(1.0),
                            b.rect.h,
                        );
                        let slot = Slot {
                            before: a.info.address.clone(),
                            after: b.info.address.clone(),
                            vertical: true,
                            preview,
                        };
                        if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                            best = Some((dist, slot));
                        }
                    }
                }
            }
            // Stacked neighbors: a above b, horizontal boundary.
            let gap_y = b.rect.y - a.rect.bottom();
            if (-4.0..=SLOT_MAX_GAP).contains(&gap_y) {
                let left = a.rect.x.max(b.rect.x);
                let right = a.rect.right().min(b.rect.right());
                let overlap = right - left;
                if overlap >= SLOT_MIN_OVERLAP_FRAC * a.rect.w.min(b.rect.w) {
                    let boundary = (a.rect.bottom() + b.rect.y) * 0.5;
                    let dist = (center.y - boundary).abs();
                    if dist <= SLOT_ZONE_HALF && center.x >= left && center.x <= right {
                        let preview = RectF::new(
                            b.rect.x,
                            b.rect.y,
                            b.rect.w,
                            ((b.rect.h - gap_y.max(0.0)) * 0.5).max(1.0),
                        );
                        let slot = Slot {
                            before: a.info.address.clone(),
                            after: b.info.address.clone(),
                            vertical: false,
                            preview,
                        };
                        if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                            best = Some((dist, slot));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, slot)| slot)
}

pub fn detect_snap_edge(work_area: RectF, x: f64, y: f64) -> Option<SnapEdge> {
    // Corners win first: aiming at a corner tiles a quarter (split in fours),
    // aiming at an edge keeps the half/full snap. Quarters are opt-in by aim.
    let cb = 64.0;
    let near_l = x <= work_area.x + cb;
    let near_r = x >= work_area.right() - cb;
    let near_t = y <= work_area.y + cb;
    let near_b = y >= work_area.bottom() - cb;
    if near_t && near_l {
        Some(SnapEdge::TopLeft)
    } else if near_t && near_r {
        Some(SnapEdge::TopRight)
    } else if near_b && near_l {
        Some(SnapEdge::BottomLeft)
    } else if near_b && near_r {
        Some(SnapEdge::BottomRight)
    } else if y <= work_area.y + SNAP_EDGE_BAND {
        Some(SnapEdge::Top)
    } else if y >= work_area.bottom() - SNAP_EDGE_BAND {
        Some(SnapEdge::Bottom)
    } else if x <= work_area.x + SNAP_EDGE_BAND {
        Some(SnapEdge::Left)
    } else if x >= work_area.right() - SNAP_EDGE_BAND {
        Some(SnapEdge::Right)
    } else {
        None
    }
}

pub fn snap_rect_for_edge(work_area: RectF, edge: SnapEdge) -> RectF {
    let pad = 8.0;
    let half_w = (work_area.w - pad * 3.0) * 0.5;
    let half_h = (work_area.h - pad * 3.0) * 0.5;
    match edge {
        SnapEdge::Top => RectF::new(
            work_area.x + pad,
            work_area.y + pad,
            work_area.w - pad * 2.0,
            work_area.h - pad * 2.0,
        ),
        SnapEdge::Left => RectF::new(
            work_area.x + pad,
            work_area.y + pad,
            half_w,
            work_area.h - pad * 2.0,
        ),
        SnapEdge::Right => RectF::new(
            work_area.x + pad * 2.0 + half_w,
            work_area.y + pad,
            half_w,
            work_area.h - pad * 2.0,
        ),
        SnapEdge::Bottom => RectF::new(
            work_area.x + pad,
            work_area.y + pad * 2.0 + half_h,
            work_area.w - pad * 2.0,
            half_h,
        ),
        SnapEdge::TopLeft => RectF::new(work_area.x + pad, work_area.y + pad, half_w, half_h),
        SnapEdge::TopRight => RectF::new(
            work_area.x + pad * 2.0 + half_w,
            work_area.y + pad,
            half_w,
            half_h,
        ),
        SnapEdge::BottomLeft => RectF::new(
            work_area.x + pad,
            work_area.y + pad * 2.0 + half_h,
            half_w,
            half_h,
        ),
        SnapEdge::BottomRight => RectF::new(
            work_area.x + pad * 2.0 + half_w,
            work_area.y + pad * 2.0 + half_h,
            half_w,
            half_h,
        ),
    }
}

pub fn short_app_name(app: &str) -> String {
    let tail = app.rsplit('.').next().unwrap_or(app);
    let mut chars = tail.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => "App".into(),
    }
}

pub fn bottom_right_arc_center(rect: RectF) -> Point {
    Point::new(rect.right() - CORNER_RADIUS, rect.bottom() - CORNER_RADIUS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{GlassState, ThemeMode};

    fn sample_state() -> BridgeState {
        BridgeState {
            windows: vec![WindowInfo {
                address: "0x100".into(),
                title: "Saidie Terminal".into(),
                app: "kitty".into(),
                rect: RectF::new(160.0, 80.0, 640.0, 420.0),
                monitor: 0,
                workspace: 1,
                focused: true,
                floating: true,
                pinned: false,
                resizable: true,
                fullscreen: false,
                maximized: false,
            }],
            minimized: vec![WindowInfo {
                address: "0x200".into(),
                title: "Design Notes".into(),
                app: "org.gnome.TextEditor".into(),
                rect: RectF::new(0.0, 0.0, 500.0, 400.0),
                monitor: 0,
                workspace: -98,
                focused: false,
                floating: true,
                pinned: false,
                resizable: true,
                fullscreen: false,
                maximized: false,
            }],
            monitors: vec![MonitorInfo {
                id: 0,
                name: "eDP-1".into(),
                rect: RectF::new(0.0, 0.0, 1366.0, 768.0),
                work_area: RectF::new(0.0, 34.0, 1366.0, 658.0),
            }],
            theme: ThemeMode::Dark,
            glass: GlassState::default(),
        }
    }

    #[test]
    fn minimal_click_through_input_regions_never_cover_screen_at_rest() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        // 4 tiny controls + 2 scroll-dial strips (right + bottom,
        // straight edges only) + 1 minimized chip = 7 regions
        assert_eq!(view.input_regions.len(), 7);
        for r in &view.input_regions {
            // The dials are thin strips on the right and bottom edges;
            // everything else stays a tiny control region.
            let is_dial = (r.w <= 26.0 && r.h > 40.0) || (r.h <= 26.0 && r.w > 40.0);
            assert!(
                is_dial || (r.w < 200.0 && r.h <= 40.0),
                "region too large: {r:?}"
            );
            // Must never overlap Noctalia top bar (y < 34) or bottom dock (y > 692)
            assert!(r.center().y >= 32.0 && r.center().y <= 694.0, "overlaps Noctalia: {r:?}");
        }
    }

    #[test]
    fn hdial_input_never_covers_dock_pill() {
        // Bottom-flush focused window (Files geometry 173,108 1020x660):
        // hdial strip y742..766 lies inside the dock band y706..768.
        let mut state = sample_state();
        state.windows[0].rect = RectF::new(173.0, 108.0, 1020.0, 660.0);
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(state);
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let covered = |x: f64, y: f64| {
            view.input_regions
                .iter()
                .any(|r| x >= r.x && x < r.right() && y >= r.y && y < r.bottom())
        };
        // Dock icon centers / lower halves must reach the dock.
        assert!(!covered(550.0, 752.0), "kitty dock icon low click eaten");
        assert!(!covered(682.0, 752.0), "Files dock icon low click eaten");
        assert!(!covered(805.0, 752.0), "launcher dock icon low click eaten");
        // hdial survives outside the pill span.
        assert!(covered(300.0, 752.0), "hdial left third lost");
    }

    #[test]
    fn corner_arc_requires_deliberate_inward_flick_to_close() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let arc_c = view.windows[0].arc_hit.center();

        // Tap without flick does NOT close.
        let (_, a1) = ctrl.handle_pointer_press("eDP-1", &view, arc_c.x, arc_c.y, 100.0);
        assert!(a1.is_empty());
        let (_, a2) = ctrl.handle_pointer_release(&view, arc_c.x - 1.0, arc_c.y + 1.0, 180.0);
        assert!(a2.is_empty(), "accidental tap on close arc must not close window");

        // Deliberate inward drag/flick closes.
        ctrl.handle_pointer_press("eDP-1", &view, arc_c.x, arc_c.y, 300.0);
        ctrl.handle_pointer_motion("eDP-1", &view, arc_c.x - 24.0, arc_c.y + 24.0, 340.0);
        let (pull, ready) = ctrl.active_arc_drag("0x100").unwrap();
        assert!(pull.0 < 0.0 && pull.1 > 0.0 && ready);
        let (_, a3) = ctrl.handle_pointer_release(&view, arc_c.x - 28.0, arc_c.y + 28.0, 360.0);
        assert_eq!(a3, vec![BridgeRequest::Close { address: "0x100".into() }]);
    }

    #[test]
    fn pill_swipe_down_minimizes_up_maximizes_tap_opens_properties() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let p = view.windows[0].pill_hit.center();

        // Swipe down -> Minimize
        ctrl.handle_pointer_press("eDP-1", &view, p.x, p.y, 10.0);
        ctrl.handle_pointer_motion("eDP-1", &view, p.x, p.y + 30.0, 40.0);
        let (_, acts) = ctrl.handle_pointer_release(&view, p.x, p.y + 32.0, 50.0);
        assert_eq!(acts, vec![BridgeRequest::Minimize { address: "0x100".into() }]);

        // Swipe up -> Maximize
        ctrl.handle_pointer_press("eDP-1", &view, p.x, p.y, 100.0);
        ctrl.handle_pointer_motion("eDP-1", &view, p.x, p.y - 30.0, 130.0);
        let (_, acts) = ctrl.handle_pointer_release(&view, p.x, p.y - 32.0, 140.0);
        assert_eq!(acts, vec![BridgeRequest::Maximize { address: "0x100".into() }]);

        // Tap -> Info / Properties popover
        ctrl.handle_pointer_press("eDP-1", &view, p.x, p.y, 200.0);
        let (_, acts) = ctrl.handle_pointer_release(&view, p.x, p.y, 260.0);
        assert!(acts.is_empty());
        assert_eq!(
            ctrl.popover,
            Some(PopoverKind::Properties { address: "0x100".into() })
        );
    }

    #[test]
    fn dots_tap_opens_menu_and_hold_drag_moves_and_snaps() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let d = view.windows[0].dots_hit.center();

        // Tap -> App menu
        ctrl.handle_pointer_press("eDP-1", &view, d.x, d.y, 10.0);
        ctrl.handle_pointer_release(&view, d.x, d.y, 80.0);
        assert_eq!(
            ctrl.popover,
            Some(PopoverKind::AppMenu { address: "0x100".into() })
        );
        // Dismiss popover by clicking outside
        let view_pop = ctrl.build_output_view("eDP-1", 1366, 768);
        ctrl.handle_pointer_press("eDP-1", &view_pop, 20.0, 60.0, 120.0);
        assert!(ctrl.popover.is_none());

        // Hold >= 350ms + drag to left edge -> Move + Snap Left
        ctrl.handle_pointer_press("eDP-1", &view, d.x, d.y, 200.0);
        let (_, lift_acts) = ctrl.handle_pointer_motion("eDP-1", &view, d.x, d.y, 580.0);
        assert!(lift_acts.contains(&BridgeRequest::Focus { address: "0x100".into() }));
        let (_, drag_acts) = ctrl.handle_pointer_motion("eDP-1", &view, 10.0, 200.0, 620.0);
        assert!(drag_acts.iter().any(|a| matches!(a, BridgeRequest::Move { .. })));
        let view_drag = ctrl.build_output_view("eDP-1", 1366, 768);

    #[test]
    fn snap_corners_tile_quarters_and_edges_keep_halves() {
        let work = RectF::new(0.0, 34.0, 1366.0, 734.0);
        // corners -> quarters
        assert_eq!(detect_snap_edge(work, 10.0, 40.0), Some(SnapEdge::TopLeft));
        assert_eq!(detect_snap_edge(work, 1360.0, 40.0), Some(SnapEdge::TopRight));
        assert_eq!(detect_snap_edge(work, 10.0, 760.0), Some(SnapEdge::BottomLeft));
        assert_eq!(detect_snap_edge(work, 1360.0, 760.0), Some(SnapEdge::BottomRight));
        // edges -> halves/full
        assert_eq!(detect_snap_edge(work, 683.0, 40.0), Some(SnapEdge::Top));
        assert_eq!(detect_snap_edge(work, 683.0, 760.0), Some(SnapEdge::Bottom));
        assert_eq!(detect_snap_edge(work, 5.0, 400.0), Some(SnapEdge::Left));
        assert_eq!(detect_snap_edge(work, 1362.0, 400.0), Some(SnapEdge::Right));
        assert_eq!(detect_snap_edge(work, 683.0, 400.0), None);
        // quarter rects split the work area in fours
        let tl = snap_rect_for_edge(work, SnapEdge::TopLeft);
        let br = snap_rect_for_edge(work, SnapEdge::BottomRight);
        assert!((tl.w - 671.0).abs() < 0.01 && (tl.h - 355.0).abs() < 0.01);
        assert!((br.x - 695.0).abs() < 0.01 && (br.y - 413.0).abs() < 0.01);
        assert!((br.right() - (work.right() - 8.0)).abs() < 0.01);
        assert!((br.bottom() - (work.bottom() - 8.0)).abs() < 0.01);
    }

        assert!(view_drag.snap_preview_rect.is_some());
        assert!(view_drag.dwell_preview.is_none(), "edge snap owns edges, no dwell");
        let (_, drop_acts) = ctrl.handle_pointer_release(&view_drag, 10.0, 200.0, 640.0);
        assert_eq!(
            drop_acts,
            vec![BridgeRequest::Snap {
                address: "0x100".into(),
                edge: SnapEdge::Left
            }]
        );
    }

    fn dwell_state() -> BridgeState {
        let mut st = sample_state();
        // Dragged floating window, 400x300 at (820,260): center (1020,410).
        st.windows[0].rect = RectF::new(820.0, 260.0, 400.0, 300.0);
        let tiled = |addr: &str, y: f64| WindowInfo {
            address: addr.into(),
            title: "Falkon".into(),
            app: "org.kde.falkon".into(),
            rect: RectF::new(688.0, y, 658.0, 342.0),
            monitor: 0,
            workspace: 1,
            focused: false,
            floating: false,
            pinned: false,
            resizable: true,
            fullscreen: false,
            maximized: false,
        };
        // Dragged window topmost (focused, as during a real drag) so
        // its dots are not occluded by the tiled neighbors.
        let dragged = st.windows.remove(0);
        st.windows.push(tiled("0x300", 54.0));
        st.windows.push(tiled("0x301", 406.0));
        st.windows.push(dragged);
        st
    }

    #[test]
    fn detect_slot_finds_stacked_and_side_by_side_boundaries() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(dwell_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        // Boundary between stacked Falkons: y = (396 + 406) / 2 = 401.
        let slot = detect_slot(Point::new(1017.0, 401.0), "0x100", 1, &view.windows)
            .expect("stacked slot");
        assert_eq!(slot.before, "0x300");
        assert_eq!(slot.after, "0x301");
        assert!(!slot.vertical);
        // Preview = top half of the lower window (minus the 10px gap).
        assert!((slot.preview.y - 406.0).abs() < 0.01);
        assert!((slot.preview.h - 166.0).abs() < 0.01);
        // Center over a window middle: no slot.
        assert!(detect_slot(Point::new(1017.0, 225.0), "0x100", 1, &view.windows).is_none());
        // Center outside the shared-edge overlap: no slot.
        assert!(detect_slot(Point::new(300.0, 401.0), "0x100", 1, &view.windows).is_none());
        // Wrong workspace: no slot.
        assert!(detect_slot(Point::new(1017.0, 401.0), "0x100", 2, &view.windows).is_none());
    }

    #[test]
    fn dwell_inserts_after_2_2s_and_resets_when_leaving() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(dwell_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let d = view
            .windows
            .iter()
            .find(|w| w.info.address == "0x100")
            .unwrap()
            .dots_hit
            .center();
        ctrl.handle_pointer_press("eDP-1", &view, d.x, d.y, 200.0);
        ctrl.handle_pointer_motion("eDP-1", &view, d.x, d.y, 580.0);
        // Drag out past the gesture slop, then settle so the window
        // center lands on the boundary (1017,401): center starts at
        // (1020,410), so final pointer delta (-3,-9). Dwell starts 700.
        ctrl.handle_pointer_motion("eDP-1", &view, d.x - 120.0, d.y + 40.0, 620.0);
        let (_, acts) = ctrl.handle_pointer_motion("eDP-1", &view, d.x - 3.0, d.y - 9.0, 700.0);
        assert!(!acts.iter().any(|a| matches!(a, BridgeRequest::InsertBetween { .. })));
        // Halfway: progress is real elapsed fraction, no insert yet.
        let (_, acts) = ctrl.tick(700.0 + 1100.0);
        assert!(!acts.iter().any(|a| matches!(a, BridgeRequest::InsertBetween { .. })));
        let view_mid = ctrl.build_output_view("eDP-1", 1366, 768);
        let (_, frac, vertical) = view_mid.dwell_preview.expect("dwell preview");
        assert!((frac - 0.5).abs() < 0.02, "frac={frac}");
        assert!(!vertical);
        // Past 2.2s: insert fires, drag ends.
        let (_, acts) = ctrl.tick(700.0 + 2300.0);
        assert_eq!(
            acts,
            vec![BridgeRequest::InsertBetween {
                address: "0x100".into(),
                before: "0x300".into(),
                after: "0x301".into(),
                vertical: false,
            }]
        );
        assert!(ctrl.active.is_none());

        // Negative: dwell 1s, move away, wait — no insertion.
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(dwell_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let d = view
            .windows
            .iter()
            .find(|w| w.info.address == "0x100")
            .unwrap()
            .dots_hit
            .center();
        ctrl.handle_pointer_press("eDP-1", &view, d.x, d.y, 200.0);
        ctrl.handle_pointer_motion("eDP-1", &view, d.x, d.y, 580.0);
        ctrl.handle_pointer_motion("eDP-1", &view, d.x - 120.0, d.y + 40.0, 620.0);
        ctrl.handle_pointer_motion("eDP-1", &view, d.x - 3.0, d.y - 9.0, 700.0);
        ctrl.tick(1700.0);
        ctrl.handle_pointer_motion("eDP-1", &view, 400.0, 300.0, 1700.0);
        let (_, acts) = ctrl.tick(1700.0 + 3000.0);
        assert!(!acts.iter().any(|a| matches!(a, BridgeRequest::InsertBetween { .. })));
        let view_after = ctrl.build_output_view("eDP-1", 1366, 768);
        assert!(view_after.dwell_preview.is_none());
    }

    #[test]
    fn hover_resize_arc_invisible_at_rest_appears_on_hover_and_bounces_when_fixed() {
        let mut ctrl = OverlayController::new();
        let mut st = sample_state();
        st.windows[0].resizable = false;
        ctrl.update_bridge_state(st);
        let view = ctrl.build_output_view("eDP-1", 1366, 768);

        // Invisible at rest!
        assert_eq!(ctrl.resize_arc_alpha("0x100"), 0.0);

        // Hover bottom-right corner -> smoothly fades in.
        let rz = view.windows[0].resize_hit.center();
        ctrl.handle_pointer_motion("eDP-1", &view, rz.x, rz.y, 100.0);
        ctrl.tick(200.0);
        ctrl.tick(300.0);
        assert!(ctrl.resize_arc_alpha("0x100") > 0.5);

        // Dragging non-resizable triggers bounce and sends ZERO Resize ops.
        ctrl.handle_pointer_press("eDP-1", &view, rz.x, rz.y, 310.0);
        let (_, drag_acts) = ctrl.handle_pointer_motion("eDP-1", &view, rz.x + 40.0, rz.y + 30.0, 350.0);
        assert!(drag_acts.is_empty());
        assert!(ctrl.resize_bounce_visual("0x100", 360.0).is_some());
        let (_, end_acts) = ctrl.handle_pointer_release(&view, rz.x + 40.0, rz.y + 30.0, 380.0);
        assert!(end_acts.is_empty());
    }

    #[test]
    fn occluded_and_fullscreen_and_off_workspace_windows_hide_controls() {
        let mut ctrl = OverlayController::new();
        let mut st = sample_state();
        // Add a higher-z floating window directly covering 0x100's top-right controls
        st.windows.push(WindowInfo {
            address: "0x101".into(),
            title: "Cover".into(),
            app: "cover".into(),
            rect: RectF::new(500.0, 60.0, 400.0, 200.0),
            monitor: 0,
            workspace: 1,
            focused: true,
            floating: true,
            pinned: true,
            resizable: true,
            fullscreen: false,
            maximized: false,
        });
        // Add a fullscreen window and an off-workspace window
        st.windows.push(WindowInfo {
            address: "0x102".into(),
            title: "Fullscreen Video".into(),
            app: "mpv".into(),
            rect: RectF::new(0.0, 0.0, 1366.0, 768.0),
            monitor: 0,
            workspace: 1,
            focused: false,
            floating: false,
            pinned: false,
            resizable: true,
            fullscreen: true,
            maximized: false,
        });
        st.windows.push(WindowInfo {
            address: "0x103".into(),
            title: "Other WS".into(),
            app: "browser".into(),
            rect: RectF::new(100.0, 100.0, 600.0, 400.0),
            monitor: 0,
            workspace: 2,
            focused: false,
            floating: true,
            pinned: false,
            resizable: true,
            fullscreen: false,
            maximized: false,
        });
        ctrl.update_bridge_state(st);
        let view = ctrl.build_output_view("eDP-1", 1366, 768);

        assert!(view.windows.iter().all(|w| w.info.address != "0x102"));
        assert!(view.windows.iter().all(|w| w.info.address != "0x103"));
        let base = view.windows.iter().find(|w| w.info.address == "0x100").unwrap();
        assert!(!base.show_arc, "covered top-right arc must be hidden");
        assert!(!base.show_pill, "covered top-right pill must be hidden");
    }

    #[test]
    fn clicking_minimized_chip_emits_restore() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        assert_eq!(view.chips.len(), 1);
        let c = view.chips[0].rect.center();
        let (_, acts) = ctrl.handle_pointer_press("eDP-1", &view, c.x, c.y, 50.0);
        assert_eq!(acts, vec![BridgeRequest::Restore { address: "0x200".into() }]);
    }

    #[test]
    fn resizable_bottom_right_drag_emits_resize() {
        let mut ctrl = OverlayController::new();
        ctrl.update_bridge_state(sample_state());
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let rz = view.windows[0].resize_hit.center();
        ctrl.handle_pointer_press("eDP-1", &view, rz.x, rz.y, 100.0);
        let (_, acts) = ctrl.handle_pointer_motion("eDP-1", &view, rz.x + 60.0, rz.y + 40.0, 140.0);
        assert_eq!(
            acts,
            vec![BridgeRequest::Resize {
                address: "0x100".into(),
                w: 700.0,
                h: 460.0
            }]
        );
    }

    #[test]
    fn settings_sheet_adjusts_compositor_acrylic_refraction_and_bulb_scales() {
        let mut ctrl = OverlayController::new();
        let mut st = sample_state();
        st.glass.refraction = 36.0;
        st.glass.bulb = 48.0;
        ctrl.update_bridge_state(st);
        ctrl.popover = Some(PopoverKind::Settings { address: "0x100".into() });
        let view = ctrl.build_output_view("eDP-1", 1366, 768);
        let pop = view.popover.as_ref().unwrap();
        let inc_ref = pop.items.iter().find(|i| i.id == "set_ref_inc").unwrap().rect.center();
        let (_, acts) = ctrl.handle_pointer_press("eDP-1", &view, inc_ref.x, inc_ref.y, 10.0);
        assert_eq!(
            acts,
            vec![BridgeRequest::SetGlass {
                enabled: None,
                shadow: None,
                refraction: Some(41.0),
                bulb: None
            }]
        );
        let dec_bulb = pop.items.iter().find(|i| i.id == "set_bulb_dec").unwrap().rect.center();
        let (_, acts2) = ctrl.handle_pointer_press("eDP-1", &view, dec_bulb.x, dec_bulb.y, 20.0);
        assert_eq!(
            acts2,
            vec![BridgeRequest::SetGlass {
                enabled: None,
                shadow: None,
                refraction: None,
                bulb: Some(43.0)
            }]
        );
    }
}


impl OverlayController {
    fn cursor_pos(&mut self, now_ms: f64) -> Option<(f64, f64)> {
        if let Some((t, x, y)) = self.cursor_cache {
            if now_ms - t < 100.0 {
                return Some((x, y));
            }
        }
        let pos = query_hypr_cursor()?;
        self.cursor_cache = Some((now_ms, pos.0, pos.1));
        Some(pos)
    }
}

fn query_hypr_cursor() -> Option<(f64, f64)> {
    use std::io::{Read, Write};
    let uid = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let hypr_dir = std::path::Path::new(&uid).join("hypr");
    let mut socks: Vec<_> = std::fs::read_dir(&hypr_dir)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path().join(".socket.sock"))
        .filter(|p| p.exists())
        .collect();
    socks.sort();
    let sock = socks.last()?;
    let mut stream = std::os::unix::net::UnixStream::connect(sock).ok()?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_millis(50)))
        .ok()?;
    stream.write_all(b"cursorpos").ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    let mut parts = buf.split(',');
    let x: f64 = parts.next()?.trim().parse().ok()?;
    let y: f64 = parts.next()?.trim().parse().ok()?;
    Some((x, y))
}

/// Watch evdev mouse/touchpad devices for wheel events. Returns a
/// receiver of (vertical_down_units, horizontal_right_units); one
/// unit = one wheel notch. None when no device is readable.
fn spawn_wheel_watch() -> Option<std::sync::mpsc::Receiver<(f64, f64)>> {
    let (tx, rx) = std::sync::mpsc::channel::<(f64, f64)>();
    std::thread::spawn(move || {
        eprintln!("[wheel] manager started");
        let mut watched: std::collections::HashSet<String> = std::collections::HashSet::new();
        loop {
            if let Ok(devices) = std::fs::read_to_string("/proc/bus/input/devices") {
                for block in devices.split("\n\n") {
                    if let Some(h) = block.lines().find(|l| l.starts_with("H: Handlers=")) {
                        if true {
                            for tok in h.split_whitespace() {
                                let tok = tok.strip_prefix("Handlers=").unwrap_or(tok);
                                if tok.starts_with("event") {
                                    let path = format!("/dev/input/{tok}");
                                    if watched.insert(path.clone()) {
                                        spawn_wheel_reader(path, tx.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    });
    Some(rx)
}

fn spawn_wheel_reader(path: String, tx: std::sync::mpsc::Sender<(f64, f64)>) {
    use std::io::Read;
    std::thread::spawn(move || {
        let Ok(mut f) = std::fs::File::open(&path) else {
            eprintln!("[wheel] cannot open {path}");
            return;
        };
        // EVIOCGBIT(EV_REL): keep only devices with REL_WHEEL (bit 8)
        {
            use std::os::unix::io::AsRawFd;
            let mut rel = [0u8; 8];
            let req_rel: libc::c_ulong = 0x80084522; // EVIOCGBIT(EV_REL=2, 8)
            let rc1 = unsafe { libc::ioctl(f.as_raw_fd(), req_rel, rel.as_mut_ptr()) };
            let has_wheel = rc1 >= 0 && (rel[1] & 0x01) != 0;
            let mut abs = [0u8; 16];
            let req_abs: libc::c_ulong = (2 << 30) | (16 << 16) | (0x45 << 8) | (0x20 + 3);
            let rc2 = unsafe { libc::ioctl(f.as_raw_fd(), req_abs, abs.as_mut_ptr()) };
            let has_mt = rc2 >= 0 && (abs[54 / 8] >> (54 % 8)) & 1 != 0;
            if !has_wheel && !has_mt {
                eprintln!("[wheel] {path} no wheel/mt (rc1={rc1} rc2={rc2})");
                return;
            }
        }
        eprintln!("[wheel] watching {path}");
        let mut buf = [0u8; 24];
        // Multitouch two-finger scroll state (touchpads report ABS,
        // libinput synthesizes scroll in the compositor).
        let mut slot = 0usize;
        let mut slots: [Option<(i32, i32)>; 10] = [None; 10];
        let mut last_centroid: Option<f64> = None;
        loop {
            if f.read_exact(&mut buf).is_err() {
                break;
            }
            let ty = u16::from_ne_bytes([buf[16], buf[17]]);
            let code = u16::from_ne_bytes([buf[18], buf[19]]);
            let value = i32::from_ne_bytes([buf[20], buf[21], buf[22], buf[23]]);
            if ty == 3 {
                // EV_ABS
                match code {
                    47 => slot = (value.max(0) as usize).min(9),
                    57 => {
                        if value < 0 {
                            slots[slot] = None;
                        } else if slots[slot].is_none() {
                            slots[slot] = Some((0, 0));
                        }
                    }
                    53 => {
                        if let Some(p) = &mut slots[slot] {
                            p.0 = value;
                        }
                    }
                    54 => {
                        if let Some(p) = &mut slots[slot] {
                            p.1 = value;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if ty == 0 && code == 0 {
                // SYN_REPORT: evaluate two-finger centroid movement
                let active: Vec<(i32, i32)> = slots.iter().flatten().copied().collect();
                if active.len() >= 2 {
                    let cy = active.iter().map(|p| p.1 as f64).sum::<f64>() / active.len() as f64;
                    if let Some(prev) = last_centroid {
                        let dy = cy - prev;
                        if dy.abs() > 0.5 {
                            // fingers up (dy<0) = scroll down; ~12 device units/notch
                            let units = -dy / 12.0;
                            eprintln!("[wheel] two-finger {units:.2}");
                            if tx.send((units, 0.0)).is_err() {
                                break;
                            }
                        }
                    }
                    last_centroid = Some(cy);
                } else {
                    last_centroid = None;
                }
                continue;
            }
            if ty != 2 {
                continue;
            }
            let msg = match code {
                8 => Some((-(value as f64), 0.0)),
                11 => Some((-(value as f64) / 120.0, 0.0)),
                6 => Some((0.0, value as f64)),
                12 => Some((0.0, (value as f64) / 120.0)),
                _ => None,
            };
            if let Some(m) = msg {
                eprintln!("[wheel] event {m:?} from {path}");
                if tx.send(m).is_err() {
                    break;
                }
            }
        }
    });
}
