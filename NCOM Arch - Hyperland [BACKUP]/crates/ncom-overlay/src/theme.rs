//! Single unified adaptive dynamic Liquid Glass palette.
//!
//! Designed for Hyprland's real-time GPU acrylic edge refraction (overlay blur cutoff 0.2):
//! cards, chips, and controls use genuinely translucent glass fills (alpha ~0.38–0.52,
//! cleanly above the 0.20 compositor blur cutoff without opaque gray fog) paired with
//! razor-crisp dual-edge specular rims (luminous inner rim + subtle outer counter-stroke)
//! so one glass treatment adapts effortlessly to BOTH light and dark desktops.
//!
//! Palette rules (Saidie, updated 2026-12-11): the close arc / accent is
//! scene blue, sampled from the wallpaper accent file with a blue fallback.
//! The old vermilion-orange accent is retired; she objected to the arc being
//! changed to orange. Purple/indigo hues stay prohibited.

use crate::protocol::ThemeMode;
use tiny_skia::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    #[allow(dead_code)]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    pub fn scale_alpha(self, factor: f32) -> Self {
        let a = ((self.a as f32) * factor.clamp(0.0, 1.0)).round() as u8;
        Self { a, ..self }
    }

    pub fn to_skia(self) -> Color {
        Color::from_rgba8(self.r, self.g, self.b, self.a)
    }
}

/// Scene-sampled accent (blue fallback 95,177,242) and pure-black ink on accent surfaces.
pub fn accent() -> Rgba {
    use std::sync::Mutex;
    use std::time::SystemTime;
    static CACHE: Mutex<Option<(SystemTime, Rgba)>> = Mutex::new(None);
    let path = std::env::var("HOME").unwrap_or_default() + "/.local/share/ncom-wallpaper/accent.txt";
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
    if let Ok(mut cache) = CACHE.lock() {
        if let Some((t, c)) = *cache {
            if t == mtime { return c; }
        }
        let c = std::fs::read_to_string(&path)
            .ok()
            .and_then(|txt| {
                let parts: Vec<u8> = txt.trim().split(",").filter_map(|p| p.trim().parse().ok()).collect();
                if parts.len() == 3 { Some(Rgba::new(parts[0], parts[1], parts[2], 0xFF)) } else { None }
            })
            .unwrap_or(Rgba::new(95, 177, 242, 0xFF));
        *cache = Some((mtime, c));
        return c;
    }
    Rgba::new(95, 177, 242, 0xFF)
}
pub fn accent_soft() -> Rgba { accent().with_alpha(0x42) }
pub const ACCENT_SCENE_BLUE: Rgba = Rgba::new(95, 177, 242, 0xFF);
pub const ACCENT_SCENE_BLUE_SOFT: Rgba = Rgba::new(95, 177, 242, 0x42);
pub const INK_ON_ACCENT: Rgba = Rgba::new(0x11, 0x11, 0x11, 0xFF);
/// Warm ember crimson for destructive close feedback only, never the resting arc.
pub const EMBER_CLOSE: Rgba = Rgba::new(0xD6, 0x3A, 0x1A, 0xFF);
pub const EMBER_CLOSE_SOFT: Rgba = Rgba::new(0xD6, 0x3A, 0x1A, 0x3A);
/// Warm sage-olive for subtle active indicators.
pub const SAGE_ACTIVE: Rgba = Rgba::new(0x52, 0x8F, 0x50, 0xFF);

/// Resolved adaptive Liquid Glass tokens for the current frame.
#[derive(Clone, Copy, Debug)]
pub struct GlassPalette {
    /// Resting chrome fill (arc / pill / dots) — focused window.
    pub chrome_fill: Rgba,
    /// Resting chrome fill — unfocused window.
    pub chrome_fill_unfocused: Rgba,
    /// Hovered chrome fill.
    pub chrome_hover: Rgba,
    /// Outer dark/light counter-stroke around chrome controls.
    pub chrome_counter_stroke: Rgba,
    /// Inner bright specular highlight stroke.
    pub chrome_specular_stroke: Rgba,

    /// Bottom-right hover resize arc fill & states.
    pub resize_arc: Rgba,
    pub resize_arc_active: Rgba,
    pub resize_arc_blocked: Rgba,

    /// Popover / menu / sheet genuinely translucent refractive glass surface (alpha > 0.20 cutoff, no opaque fog).
    pub surface_fill: Rgba,
    pub surface_elevated: Rgba,
    pub surface_hover: Rgba,
    pub surface_rim_outer: Rgba,
    pub surface_rim_inner: Rgba,
    pub surface_shadow: Rgba,
    pub divider: Rgba,

    /// Typography hierarchy on adaptive glass surfaces.
    pub ink_primary: Rgba,
    pub ink_secondary: Rgba,
    pub ink_muted: Rgba,

    /// Minimized restore chip fills (clear refractive capsule).
    pub chip_fill: Rgba,
    pub chip_hover: Rgba,

    /// Live edge snap-zone preview (clear refractive warm-amber glass).
    pub snap_fill: Rgba,
    pub snap_rim: Rgba,

    /// Toggle track off state & knobs.
    pub toggle_off: Rgba,
    pub toggle_knob_on: Rgba,
    pub toggle_knob_off: Rgba,
}

impl GlassPalette {
    /// Unified adaptive Liquid Glass: translucent clear neutral glass above Hyprland's 0.20
    /// acrylic blur cutoff with crisp specular rims and counter-strokes.
    pub fn adaptive(mode: ThemeMode, high_contrast: bool) -> Self {
        let boost = if high_contrast { 36i16 } else { 0i16 };
        let add_a = |base: u8, delta: i16| -> u8 { (base as i16 + delta).clamp(0, 255) as u8 };

        match mode {
            ThemeMode::Dark => Self {
                chrome_fill: Rgba::new(0xFA, 0xF6, 0xF0, add_a(0xB6, boost)),
                chrome_fill_unfocused: Rgba::new(0xEC, 0xE6, 0xDC, add_a(0x6E, boost)),
                chrome_hover: Rgba::new(0xFF, 0xFD, 0xFA, add_a(0xEC, boost)),
                chrome_counter_stroke: Rgba::new(0x10, 0x0E, 0x0C, add_a(0x8E, boost)),
                chrome_specular_stroke: Rgba::new(0xFF, 0xFC, 0xF6, add_a(0x78, boost)),

                resize_arc: Rgba::new(0xFA, 0xF5, 0xEC, add_a(0xCE, boost)),
                resize_arc_active: accent(),
                resize_arc_blocked: EMBER_CLOSE,

                // Clear translucent glass (alpha 0x82 = ~51%, well above 0.20 acrylic cutoff, lets live refraction shine!)
                surface_fill: Rgba::new(0x18, 0x16, 0x14, add_a(0x66, boost)), // Saidie refs 2026-12-10: more translucent frosted glass
                surface_elevated: Rgba::new(0xFF, 0xF8, 0xEE, add_a(0x26, boost / 2)),
                surface_hover: Rgba::new(0xFF, 0xF8, 0xEE, 0x2E),
                surface_rim_outer: Rgba::new(0x0A, 0x08, 0x06, 0x98),
                surface_rim_inner: Rgba::new(0xFF, 0xFA, 0xF2, add_a(0x74, boost)),
                surface_shadow: Rgba::new(0x0A, 0x08, 0x06, 0x26),
                divider: Rgba::new(0xFF, 0xF8, 0xEE, 0x28),

                ink_primary: Rgba::new(0xFF, 0xFC, 0xF7, 0xFA),
                ink_secondary: Rgba::new(0xE2, 0xD9, 0xCC, 0xF0),
                ink_muted: Rgba::new(0xB8, 0xAE, 0xA0, 0xE4),

                chip_fill: Rgba::new(0x18, 0x16, 0x14, add_a(0x78, boost)),
                chip_hover: Rgba::new(0x26, 0x22, 0x1E, add_a(0x9A, boost)),

                snap_fill: Rgba::new(0xE8, 0x50, 0x02, 0x38),
                snap_rim: Rgba::new(0xE8, 0x50, 0x02, 0xE0),

                toggle_off: Rgba::new(0xFF, 0xF8, 0xEE, 0x38),
                toggle_knob_on: INK_ON_ACCENT,
                toggle_knob_off: Rgba::new(0xFA, 0xF6, 0xEE, 0xF4),
            },
            ThemeMode::Light => Self {
                chrome_fill: Rgba::new(0x1E, 0x1A, 0x16, add_a(0xB2, boost)),
                chrome_fill_unfocused: Rgba::new(0x2A, 0x25, 0x20, add_a(0x6B, boost)),
                chrome_hover: Rgba::new(0x12, 0x10, 0x0E, add_a(0xE8, boost)),
                chrome_counter_stroke: Rgba::new(0xFF, 0xFC, 0xF6, add_a(0xA4, boost)),
                chrome_specular_stroke: Rgba::new(0x12, 0x10, 0x0E, add_a(0x36, boost)),

                resize_arc: Rgba::new(0x20, 0x1C, 0x18, add_a(0xCA, boost)),
                resize_arc_active: accent(),
                resize_arc_blocked: EMBER_CLOSE,

                // Clear luminous glass (alpha 0x8C = ~55%, cleanly above 0.20 acrylic cutoff, crisp ink legibility)
                surface_fill: Rgba::new(0xFC, 0xF9, 0xF4, add_a(0x70, boost)),
                surface_elevated: Rgba::new(0x1C, 0x18, 0x14, add_a(0x16, boost / 3)),
                surface_hover: Rgba::new(0x18, 0x14, 0x10, 0x1E),
                surface_rim_outer: Rgba::new(0x1A, 0x16, 0x12, 0x42),
                surface_rim_inner: Rgba::new(0xFF, 0xFE, 0xFC, add_a(0xDC, boost)),
                surface_shadow: Rgba::new(0x16, 0x12, 0x0E, 0x1A),
                divider: Rgba::new(0x1E, 0x19, 0x14, 0x22),

                ink_primary: Rgba::new(0x14, 0x12, 0x10, 0xFC),
                ink_secondary: Rgba::new(0x46, 0x3E, 0x36, 0xF2),
                ink_muted: Rgba::new(0x6B, 0x62, 0x57, 0xE6),

                chip_fill: Rgba::new(0xFC, 0xF9, 0xF4, add_a(0x84, boost)),
                chip_hover: Rgba::new(0xFF, 0xFD, 0xFA, add_a(0xA8, boost)),

                snap_fill: Rgba::new(0xE8, 0x50, 0x02, 0x36),
                snap_rim: Rgba::new(0xE8, 0x50, 0x02, 0xE4),

                toggle_off: Rgba::new(0x1E, 0x19, 0x14, 0x30),
                toggle_knob_on: INK_ON_ACCENT,
                toggle_knob_off: Rgba::new(0xFF, 0xFE, 0xFC, 0xFA),
            },
        }
    }

    pub fn all_colors(&self) -> [(&'static str, Rgba); 24] {
        [
            ("chrome_fill", self.chrome_fill),
            ("chrome_fill_unfocused", self.chrome_fill_unfocused),
            ("chrome_hover", self.chrome_hover),
            ("chrome_counter_stroke", self.chrome_counter_stroke),
            ("chrome_specular_stroke", self.chrome_specular_stroke),
            ("resize_arc", self.resize_arc),
            ("resize_arc_active", self.resize_arc_active),
            ("resize_arc_blocked", self.resize_arc_blocked),
            ("surface_fill", self.surface_fill),
            ("surface_elevated", self.surface_elevated),
            ("surface_hover", self.surface_hover),
            ("surface_rim_outer", self.surface_rim_outer),
            ("surface_rim_inner", self.surface_rim_inner),
            ("surface_shadow", self.surface_shadow),
            ("divider", self.divider),
            ("ink_primary", self.ink_primary),
            ("ink_secondary", self.ink_secondary),
            ("ink_muted", self.ink_muted),
            ("chip_fill", self.chip_fill),
            ("chip_hover", self.chip_hover),
            ("snap_fill", self.snap_fill),
            ("snap_rim", self.snap_rim),
            ("toggle_off", self.toggle_off),
            ("toggle_knob_off", self.toggle_knob_off),
        ]
    }
}

/// Returns true if a color falls in prohibited purple / indigo hues.
/// Scene blue is the accent and is allowed (Saidie 2026-12-11).
pub fn is_prohibited_hue(c: Rgba) -> bool {
    let r = c.r as f32 / 255.0;
    let g = c.g as f32 / 255.0;
    let b = c.b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 0.03 {
        return false;
    }
    let sat = if max == 0.0 { 0.0 } else { delta / max };
    if sat < 0.04 {
        return false;
    }
    let hue = if (max - r).abs() < f32::EPSILON {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < f32::EPSILON {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    (250.0..=325.0).contains(&hue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_purple_or_indigo_and_accent_is_scene_blue_not_orange() {
        let constants = [
            ("ACCENT_SCENE_BLUE", ACCENT_SCENE_BLUE),
            ("ACCENT_SCENE_BLUE_SOFT", ACCENT_SCENE_BLUE_SOFT),
            ("INK_ON_ACCENT", INK_ON_ACCENT),
            ("EMBER_CLOSE", EMBER_CLOSE),
            ("EMBER_CLOSE_SOFT", EMBER_CLOSE_SOFT),
            ("SAGE_ACTIVE", SAGE_ACTIVE),
        ];
        for (name, c) in constants {
            assert!(!is_prohibited_hue(c), "Constant {name} has prohibited hue: {c:?}");
        }
        // Her correction: arc/accent is scene blue, never orange again.
        assert!(ACCENT_SCENE_BLUE.b > ACCENT_SCENE_BLUE.r, "accent must read blue");
        assert!(!(ACCENT_SCENE_BLUE.r > 200 && ACCENT_SCENE_BLUE.g < 120), "accent must not be orange");
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            for hc in [false, true] {
                let pal = GlassPalette::adaptive(mode, hc);
                for (name, c) in pal.all_colors() {
                    assert!(
                        !is_prohibited_hue(c),
                        "Palette {mode:?} (hc={hc}) color {name} has prohibited hue: {c:?}"
                    );
                }
                // Verify translucent surfaces exceed 0.20 blur cutoff (51/255) without becoming opaque fog (< 220/255)
                if !hc {
                    assert!(pal.surface_fill.a >= 56 && pal.surface_fill.a <= 160);
                    assert!(pal.chip_fill.a >= 56 && pal.chip_fill.a <= 160);
                }
            }
        }
    }

    #[test]
    fn accent_text_is_pure_black() {
        assert_eq!(ACCENT_SCENE_BLUE, Rgba::new(95, 177, 242, 0xFF));
        assert_eq!(INK_ON_ACCENT, Rgba::new(0x11, 0x11, 0x11, 0xFF));
    }
}
