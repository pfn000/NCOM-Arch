//! Lightweight anti-aliased text layout and rendering onto `tiny-skia::Pixmap` using `ab_glyph`.
//!
//! Loads an installed system sans font (Adwaita Sans -> FreeSans -> JetBrainsMono Propo -> DejaVu)
//! with a minimal graceful fallback if no font file is present in an isolated test environment.

use crate::theme::Rgba;
use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use std::path::Path;
use tiny_skia::PixmapMut;

const FONT_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/gnu-free/FreeSans.otf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/TTF/JetBrainsMonoNerdFontPropo-Regular.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
];

const BOLD_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/gnu-free/FreeSansBold.otf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/TTF/JetBrainsMonoNerdFontPropo-SemiBold.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
];

pub struct TextEngine {
    regular: Option<FontArc>,
    bold: Option<FontArc>,
}

impl TextEngine {
    pub fn load_system() -> Self {
        let regular = load_first(FONT_CANDIDATES);
        let bold = load_first(BOLD_CANDIDATES).or_else(|| regular.clone());
        Self { regular, bold }
    }

    pub fn has_font(&self) -> bool {
        self.regular.is_some()
    }

    fn font(&self, bold: bool) -> Option<&FontArc> {
        if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        }
    }

    /// Measure text advance width in logical pixels.
    pub fn measure(&self, text: &str, size_px: f32, bold: bool) -> f32 {
        let Some(font) = self.font(bold) else {
            return (text.chars().count() as f32) * size_px * 0.56;
        };
        let scaled = font.as_scaled(PxScale::from(size_px));
        let mut width = 0.0f32;
        let mut prev = None;
        for ch in text.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                width += scaled.kern(p, gid);
            }
            width += scaled.h_advance(gid);
            prev = Some(gid);
        }
        width
    }

    /// Truncate text with a trailing ellipsis `…` so its logical width fits `max_w`.
    pub fn ellipsize(&self, text: &str, size_px: f32, bold: bool, max_w: f32) -> String {
        if max_w <= 0.0 {
            return String::new();
        }
        if self.measure(text, size_px, bold) <= max_w {
            return text.to_string();
        }
        let ell = "…";
        let ell_w = self.measure(ell, size_px, bold);
        if ell_w >= max_w {
            return ell.to_string();
        }
        let mut out = String::new();
        for ch in text.chars() {
            out.push(ch);
            if self.measure(&out, size_px, bold) + ell_w > max_w {
                out.pop();
                break;
            }
        }
        while out.ends_with(' ') {
            out.pop();
        }
        out.push('…');
        out
    }

    /// Draw text at logical top-left `(x, y)` with output buffer scale `scale`.
    /// `y` is the top of the line box; baseline is derived cleanly from font ascent.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        pixmap: &mut PixmapMut<'_>,
        text: &str,
        x: f32,
        y: f32,
        size_px: f32,
        bold: bool,
        color: Rgba,
        scale: f32,
    ) {
        // Saidie 2026-12-18: white text on glass needs a slight glow so it
        // stays visible over refracted content. Soft dark halo under bright
        // glyphs only; geometry/layout identical, slight not neon.
        let lum = 0.2126 * color.r as f32 + 0.7152 * color.g as f32 + 0.0722 * color.b as f32;
        if lum > 150.0 && color.a > 0 {
            let glow = Rgba { r: 10, g: 10, b: 10, a: 110 };
            let o = 0.9;
            for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (-o, -o), (o, -o), (-o, o), (o, o), (0.0, 1.4)] {
                self.draw_impl(pixmap, text, x + dx, y + dy, size_px, bold, glow, scale);
            }
        }
        self.draw_impl(pixmap, text, x, y, size_px, bold, color, scale);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_impl(
        &self,
        pixmap: &mut PixmapMut<'_>,
        text: &str,
        x: f32,
        y: f32,
        size_px: f32,
        bold: bool,
        color: Rgba,
        scale: f32,
    ) {
        let Some(font) = self.font(bold) else {
            return;
        };
        if color.a == 0 || text.is_empty() {
            return;
        }
        let px_size = (size_px * scale).max(6.0);
        let scaled = font.as_scaled(PxScale::from(px_size));
        let baseline = y * scale + scaled.ascent();
        let mut pen_x = x * scale;
        let mut prev = None;

        let pm_w = pixmap.width() as i32;
        let pm_h = pixmap.height() as i32;
        let data = pixmap.data_mut();

        let src_r = color.r as f32;
        let src_g = color.g as f32;
        let src_b = color.b as f32;
        let src_a = color.a as f32 / 255.0;

        for ch in text.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                pen_x += scaled.kern(p, gid);
            }
            let glyph = gid.with_scale_and_position(PxScale::from(px_size), ab_glyph::point(pen_x, baseline));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                let gx0 = bounds.min.x.floor() as i32;
                let gy0 = bounds.min.y.floor() as i32;
                outlined.draw(|lx, ly, cov| {
                    let cov = cov.clamp(0.0, 1.0);
                    let a = cov * src_a;
                    if a <= 0.002 {
                        return;
                    }
                    let px = gx0 + lx as i32;
                    let py = gy0 + ly as i32;
                    if px < 0 || py < 0 || px >= pm_w || py >= pm_h {
                        return;
                    }
                    let idx = ((py * pm_w + px) * 4) as usize;
                    // tiny-skia stores premultiplied RGBA8888
                    let dst_r = data[idx] as f32;
                    let dst_g = data[idx + 1] as f32;
                    let dst_b = data[idx + 2] as f32;
                    let dst_a = data[idx + 3] as f32 / 255.0;

                    let inv = 1.0 - a;
                    let out_r = (src_r * a + dst_r * inv).clamp(0.0, 255.0);
                    let out_g = (src_g * a + dst_g * inv).clamp(0.0, 255.0);
                    let out_b = (src_b * a + dst_b * inv).clamp(0.0, 255.0);
                    let out_a = ((a + dst_a * inv) * 255.0).clamp(0.0, 255.0);

                    data[idx] = out_r as u8;
                    data[idx + 1] = out_g as u8;
                    data[idx + 2] = out_b as u8;
                    data[idx + 3] = out_a as u8;
                });
            }
            pen_x += scaled.h_advance(gid);
            prev = Some(gid);
        }
    }
}

fn load_first(paths: &[&str]) -> Option<FontArc> {
    for p in paths {
        if Path::new(p).is_file() {
            if let Ok(bytes) = std::fs::read(p) {
                if let Ok(font) = FontArc::try_from_vec(bytes) {
                    return Some(font);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_installed_system_font_and_ellipsizes() {
        let engine = TextEngine::load_system();
        assert!(engine.has_font(), "expected at least one installed system sans font");
        let w_short = engine.measure("Notes", 13.0, false);
        let w_long = engine.measure("Very Long Window Title Here", 13.0, false);
        assert!(w_long > w_short && w_short > 10.0);
        let cut = engine.ellipsize("Very Long Window Title Here", 13.0, false, 60.0);
        assert!(cut.ends_with('…'));
        assert!(engine.measure(&cut, 13.0, false) <= 61.0);
    }
}
