//! High-craft `tiny-skia` vector renderer for `ncom-overlay`.
//!
//! Renders adaptive dual-stroke dynamic glass controls, concentric top-right close arc,
//! hover-to-reveal bottom-right resize arc (+ non-resizable bounce/toast), snap previews,
//! minimized restore chips, and Info/AppMenu/Settings popovers into an ARGB8888 Wayland buffer.

use crate::controller::{
    bottom_right_arc_center, short_app_name, HoverTarget, LocalWindow, OutputView,
    OverlayController, PopoverKind,
};
use crate::protocol::RectF;
use crate::text::TextEngine;
use crate::theme::{
    GlassPalette, Rgba, accent, accent_soft, EMBER_CLOSE, EMBER_CLOSE_SOFT,
    INK_ON_ACCENT,
};
use ncom_core::anatomy::{Part, ARC_RADIUS, ARC_THICKNESS, DOTS_RADIUS};
use tiny_skia::{
    BlendMode, FillRule, GradientStop, LineCap, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    PixmapMut, Point, Shader, SpreadMode, Stroke, Transform,
};

/// Cubic Bezier control factor for an exact 90-degree circular arc: 4/3 * (sqrt(2) - 1).
const KAPPA: f32 = 0.552_284_8;

pub struct Renderer {
    text: TextEngine,
    icons: std::cell::RefCell<std::collections::HashMap<String, Option<Pixmap>>>,
    /// Persistent scene surface for damage-region rendering: only the
    /// changed chrome bounds are cleared and redrawn per frame.
    surface: std::cell::RefCell<Option<Pixmap>>,
    /// Dial numeral pixmaps, cached so a frame never re-rasterizes text.
    numerals: std::cell::RefCell<std::collections::HashMap<(String, u32, u32), Pixmap>>,
}

/// Bounds of everything a window's chrome can paint (controls, dial,
/// shadows, resize outline), for damage tracking.
pub fn window_chrome_bounds(w: &crate::controller::LocalWindow) -> RectF {
    let mut b = w.rect.inflate(46.0, 46.0);
    if let Some(d) = &w.dial {
        let dr = d.rect.inflate(14.0, 14.0);
        b = rect_union(b, dr);
    }
    if let Some(d) = &w.hdial {
        let dr = d.rect.inflate(14.0, 14.0);
        b = rect_union(b, dr);
    }
    if w.show_resize_zone {
        b = rect_union(b, w.resize_hit.inflate(48.0, 48.0));
    }
    b
}

pub fn rect_union(a: RectF, b: RectF) -> RectF {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    RectF::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}

pub fn rect_intersects(a: RectF, b: RectF) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// Resolve an app id to a circular-masked 96x96 icon pixmap (transparent
/// background), converting the system icon once via ffmpeg into a cache.
fn load_app_icon(app: &str) -> Option<Pixmap> {
    let key: String = app.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let cache_dir = std::path::PathBuf::from(std::env::var("HOME").ok()?).join(".cache/ncom-icons");
    let raw_path = cache_dir.join(format!("{key}.rgba"));
    if !raw_path.exists() {
        // Find the .desktop file by app id / StartupWMClass, read Icon=.
        let mut icon_name: Option<String> = None;
        for dir in ["/usr/share/applications", "/usr/local/share/applications"] {
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    if name.contains(&app.to_lowercase()) {
                        if let Ok(txt) = std::fs::read_to_string(e.path()) {
                            // First Icon= wins: later ones belong to
                            // [Desktop Action] sections (e.g. view-private).
                            for line in txt.lines() {
                                if let Some(v) = line.strip_prefix("Icon=") {
                                    icon_name = Some(v.trim().to_string());
                                    break;
                                }
                            }
                        }
                        if icon_name.is_some() { break; }
                    }
                }
            }
            if icon_name.is_some() { break; }
        }
        let icon_name = icon_name.unwrap_or_else(|| app.to_lowercase());
        let mut src: Option<std::path::PathBuf> = None;
        if icon_name.starts_with('/') {
            src = Some(std::path::PathBuf::from(&icon_name));
        } else {
            for size in ["256x256", "128x128", "64x64", "48x48", "32x32"] {
                let cand = std::path::PathBuf::from(format!(
                    "/usr/share/icons/hicolor/{size}/apps/{icon_name}.png"
                ));
                if cand.exists() { src = Some(cand); break; }
            }
            if src.is_none() {
                let cand = std::path::PathBuf::from(format!("/usr/share/pixmaps/{icon_name}.png"));
                if cand.exists() { src = Some(cand); }
            }
        }
        let src = src?;
        std::fs::create_dir_all(&cache_dir).ok()?;
        let ok = std::process::Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-i"])
            .arg(&src)
            .args(["-vf", "scale=96:96:force_original_aspect_ratio=decrease,pad=96:96:(ow-iw)/2:(oh-ih)/2:color=black@0",
                   "-f", "rawvideo", "-pix_fmt", "rgba"])
            .arg(&raw_path)
            .status().map(|st| st.success()).unwrap_or(false);
        if !ok { return None; }
    }
    let data = std::fs::read(&raw_path).ok()?;
    if data.len() < 96 * 96 * 4 { return None; }
    let mut pm = Pixmap::new(96, 96)?;
    {
        let px = pm.pixels_mut();
        for i in 0..(96 * 96) {
            let x = (i % 96) as f32 - 47.5;
            let y = (i / 96) as f32 - 47.5;
            let d = (x * x + y * y).sqrt();
            let mask = if d <= 43.0 { 1.0 } else if d >= 47.0 { 0.0 } else { let t = (47.0 - d) / 4.0; t * t * (3.0 - 2.0 * t) };
            let a = (data[i * 4 + 3] as f32 * mask) as u8;
            // PNG data is unpremultiplied: clamp channels to alpha or
            // from_rgba rejects semi-transparent edge pixels.
            let r = ((data[i * 4] as f32 * mask) as u8).min(a);
            let g = ((data[i * 4 + 1] as f32 * mask) as u8).min(a);
            let b = ((data[i * 4 + 2] as f32 * mask) as u8).min(a);
            px[i] = tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, a)?;
        }
    }
    Some(pm)
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            text: TextEngine::load_system(),
            icons: std::cell::RefCell::new(std::collections::HashMap::new()),
            surface: std::cell::RefCell::new(None),
            numerals: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }

    /// Render the entire output overlay into a premultiplied RGBA `Pixmap` of `(px_w, px_h)`.
    pub fn render_to_pixmap(
        &self,
        ctrl: &OverlayController,
        view: &OutputView,
        px_w: u32,
        px_h: u32,
        scale: f32,
        now_ms: f64,
    ) -> Option<Pixmap> {
        let mut pixmap = Pixmap::new(px_w.max(1), px_h.max(1))?;
        let mut pm = pixmap.as_mut();
        let pal = GlassPalette::adaptive(ctrl.state.theme, ctrl.settings.high_contrast);

        // 1. Live edge snap-zone preview (underneath window chrome).
        if let Some(snap_r) = view.snap_preview_rect {
            self.draw_snap_preview(&mut pm, snap_r, &pal, scale);
        }
        if let Some((slot_r, frac, vertical)) = view.dwell_preview {
            self.draw_dwell_preview(&mut pm, slot_r, frac, vertical, &pal, scale);
        }

        // 2. Per-window NCOM Arch controls.
        for w in &view.windows {
            self.draw_window_controls(&mut pm, ctrl, w, &pal, scale, now_ms);
        }

        // 3. Floating minimized window restore chips above Noctalia's dock.
        for chip in &view.chips {
            let hovered = matches!(
                &ctrl.hover,
                Some(HoverTarget::MinimizedChip { address }) if address == &chip.address
            );
            self.draw_minimized_chip(&mut pm, chip.rect, &chip.label, &chip.app, hovered, &pal, scale);
        }

        // 4. Open popover (Properties / App Menu / Settings).
        if let Some(pop) = &view.popover {
            let win = view.windows.iter().find(|w| match &pop.kind {
                PopoverKind::Properties { address }
                | PopoverKind::AppMenu { address }
                | PopoverKind::Settings { address } => &w.info.address == address,
            });
            if let Some(win) = win {
                match &pop.kind {
                    PopoverKind::Properties { .. } => {
                        self.draw_properties_popover(&mut pm, ctrl, win, pop.rect, &pal, scale);
                    }
                    PopoverKind::AppMenu { .. } => {
                        self.draw_app_menu_popover(&mut pm, ctrl, win, pop.rect, &pal, scale);
                    }
                    PopoverKind::Settings { .. } => {
                        self.draw_settings_popover(&mut pm, ctrl, pop.rect, &pal, scale);
                    }
                }
            }
        }

        Some(pixmap)
    }

    /// Dial glass layer: ONLY the band alpha shapes (+ cast shadow) for
    /// the ncom-dial-glass surface that hyprliquid refracts. Geometry is
    /// identical to the marks layer (same J-path, same covered-rect
    /// clipping) so knurl/numerals/index land exactly on the glass.
    pub fn render_dial_glass(
        &self,
        view: &OutputView,
        px_w: u32,
        px_h: u32,
        scale: f32,
    ) -> Option<Pixmap> {
        let mut pixmap = Pixmap::new(px_w.max(1), px_h.max(1))?;
        let mut pm = pixmap.as_mut();
        for w in &view.windows {
            for (dial_opt, horizontal) in [(w.dial, false), (w.hdial, true)] {
                let Some(d) = dial_opt else { continue };
                if d.alpha <= 0.01 {
                    continue;
                }
                let a = d.alpha;
                let rect = w.rect;
                let half = if horizontal {
                    crate::controller::hdial_path_len(rect) / 2.0
                } else {
                    crate::controller::dial_path_len(rect) / 2.0
                };
                let covered_rects = if horizontal { &w.hdial_covered_rects } else { &w.dial_covered_rects };
                let point_covered = |x: f64, y: f64| -> bool {
                    covered_rects.iter().any(|r| r.inflate(9.0, 9.0).contains(x, y))
                };
                let band_path = |offset: f64| -> Vec<tiny_skia::Path> {
                    let mut paths = Vec::new();
                    let mut pb = PathBuilder::new();
                    let mut sp = -half + 8.5;
                    let mut drawing = false;
                    while sp <= half {
                        let (px, py, nx, ny) = if horizontal {
                            crate::controller::hdial_path_point(rect, sp)
                        } else {
                            crate::controller::dial_path_point(rect, sp)
                        };
                        if point_covered(px, py) {
                            if drawing {
                                if let Some(path) = pb.finish() { paths.push(path); }
                                pb = PathBuilder::new();
                                drawing = false;
                            }
                        } else {
                            let x = (px + nx * offset) as f32 * scale;
                            let y = (py + ny * offset) as f32 * scale;
                            if !drawing {
                                pb.move_to(x, y);
                                drawing = true;
                            } else {
                                pb.line_to(x, y);
                            }
                        }
                        sp += 3.0;
                        if sp > half - 8.5 {
                            break;
                        }
                    }
                    if drawing {
                        if let Some(path) = pb.finish() { paths.push(path); }
                    }
                    paths
                };
                // Cast shadow just inside the band (under the glass).
                for path in band_path(-10.5) {
                    stroke_path(&mut pm, &path, Rgba::new(0, 0, 0, (90.0 * a) as u8), 5.0 * scale, LineCap::Round);
                }
                // The glass itself: translucent accent-tinted alpha shape.
                // hyprliquid refracts the backdrop through this alpha;
                // tint stays dark/smoked so marks above stay legible.
                for path in band_path(0.0) {
                    let fill_a = (if d.dragging { 0xB0 } else { 0x8C }) as f64 * a;
                    let acc = accent();
                    let glass = Rgba::new(
                        (14.0 + acc.r as f64 * 0.16) as u8,
                        (16.0 + acc.g as f64 * 0.16) as u8,
                        (20.0 + acc.b as f64 * 0.16) as u8,
                        fill_a as u8,
                    );
                    stroke_path(&mut pm, &path, glass, 17.0 * scale, LineCap::Round);
                }
            }
        }
        Some(pixmap)
    }

    /// Popover glass layer: ONLY the panel alpha shape (+ cast shadow)
    /// for the ncom-popover-glass surface hyprliquid refracts (corner 24).
    /// Info panel / dots menu / settings share the dial's glass
    /// translation instead of painted raster panels (Saidie 2026-12-18:
    /// "the inner settings and stuff don't share the same translation
    /// with the transparency blur").
    pub fn render_popover_glass(
        &self,
        view: &OutputView,
        px_w: u32,
        px_h: u32,
        scale: f32,
    ) -> Option<Pixmap> {
        let mut pixmap = Pixmap::new(px_w.max(1), px_h.max(1))?;
        let mut pm = pixmap.as_mut();
        if let Some(pop) = &view.popover {
            let r = pop.rect;
            // Cast shadow under the glass.
            for i in (0..4).rev() {
                let e = i as f32 * 2.0;
                let sh = RectF::new(r.x - e as f64, r.y + 4.0 - e as f64 * 0.5, r.w + e as f64 * 2.0, r.h + e as f64 * 2.0);
                if let Some(p) = rounded_rect_path(sh, 18.0 + e, scale) {
                    fill_path(&mut pm, &p, Rgba::new(0, 0, 0, 26 - i * 5));
                }
            }
            // Smoked accent-tinted alpha shape; hyprliquid refracts and
            // blurs the backdrop through it. Alpha low enough that scene
            // color shows, high enough that text above stays legible.
            if let Some(p) = rounded_rect_path(r, 18.0, scale) {
                let acc = accent();
                let glass = Rgba::new(
                    (12.0 + acc.r as f64 * 0.10) as u8,
                    (14.0 + acc.g as f64 * 0.10) as u8,
                    (18.0 + acc.b as f64 * 0.10) as u8,
                    0xA8,
                );
                fill_path(&mut pm, &p, glass);
            }
        }
        Some(pixmap)
    }

    /// Damage-region render: clear only `damage` (logical coords) on the
    /// persistent surface and redraw the scene elements intersecting it.
    /// Returns false when the surface had to be (re)created, meaning the
    /// caller must treat the whole output as damaged.
    pub fn render_damage(
        &self,
        ctrl: &OverlayController,
        view: &OutputView,
        px_w: u32,
        px_h: u32,
        scale_in: f32,
        now_ms: f64,
        damage: &[RectF],
    ) -> bool {
        // latUX vector translation (2026-12-18): marks are path geometry
        // translated mathematically, rasterized at 2x and box-downscaled
        // into the persistent surface. Scale-1 rasterization aliased the
        // knurl (3.2px spacing), numerals and tightline edges — the
        // artifacts Saidie called out. Honest name: supersampled vector
        // rendering, not SVG document rendering (resvg measured available
        // but per-frame SVG parsing is the wrong mechanism for animated
        // marks).
        const SS: u32 = 2;
        let scale = scale_in * SS as f32;
        let mut slot = self.surface.borrow_mut();
        let recreated = match slot.as_ref() {
            Some(pm) => pm.width() != px_w || pm.height() != px_h,
            None => true,
        };
        if recreated {
            *slot = Pixmap::new(px_w.max(1), px_h.max(1));
            if slot.is_none() {
                return false;
            }
        }
        // Draw into a 2x temp; downscaled into the persistent surface below.
        let mut temp = match Pixmap::new(px_w.saturating_mul(SS).max(1), px_h.saturating_mul(SS).max(1)) {
            Some(t) => t,
            None => return false,
        };
        let mut pm = temp.as_mut();
        let pal = GlassPalette::adaptive(ctrl.state.theme, ctrl.settings.high_contrast);
        // Clear damaged regions.
        let mut clear = Paint::default();
        clear.blend_mode = BlendMode::Clear;
        for d in damage {
            if let Some(r) = tiny_skia::Rect::from_xywh(
                d.x as f32 * scale,
                d.y as f32 * scale,
                d.w as f32 * scale,
                d.h as f32 * scale,
            ) {
                pm.fill_rect(r, &clear, Transform::identity(), None);
            }
        }
        let hits = |b: RectF| damage.iter().any(|d| rect_intersects(b, *d));
        if let Some(snap_r) = view.snap_preview_rect {
            if hits(snap_r.inflate(30.0, 30.0)) {
                self.draw_snap_preview(&mut pm, snap_r, &pal, scale);
            }
        }
        if let Some((slot_r, frac, vertical)) = view.dwell_preview {
            if hits(slot_r.inflate(30.0, 30.0)) {
                self.draw_dwell_preview(&mut pm, slot_r, frac, vertical, &pal, scale);
            }
        }
        for w in &view.windows {
            if hits(window_chrome_bounds(w)) {
                self.draw_window_controls(&mut pm, ctrl, w, &pal, scale, now_ms);
            }
        }
        for chip in &view.chips {
            if hits(chip.rect.inflate(30.0, 30.0)) {
                let hovered = matches!(
                    &ctrl.hover,
                    Some(HoverTarget::MinimizedChip { address }) if address == &chip.address
                );
                self.draw_minimized_chip(&mut pm, chip.rect, &chip.label, &chip.app, hovered, &pal, scale);
            }
        }
        if let Some(pop) = &view.popover {
            if hits(pop.rect.inflate(48.0, 48.0)) {
                let win = view.windows.iter().find(|w| match &pop.kind {
                    PopoverKind::Properties { address }
                    | PopoverKind::AppMenu { address }
                    | PopoverKind::Settings { address } => &w.info.address == address,
                });
                if let Some(win) = win {
                    match &pop.kind {
                        PopoverKind::Properties { .. } => {
                            self.draw_properties_popover(&mut pm, ctrl, win, pop.rect, &pal, scale);
                        }
                        PopoverKind::AppMenu { .. } => {
                            self.draw_app_menu_popover(&mut pm, ctrl, win, pop.rect, &pal, scale);
                        }
                        PopoverKind::Settings { .. } => {
                            self.draw_settings_popover(&mut pm, ctrl, pop.rect, &pal, scale);
                        }
                    }
                }
            }
        }
        // Box-downscale damaged rects from the 2x temp into the persistent
        // surface (premultiplied RGBA both sides, plain average is correct).
        {
            let pixmap = slot.as_mut().unwrap();
            let (tw, th) = (temp.width() as i32, temp.height() as i32);
            let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
            let src = temp.data().to_vec();
            let dst = pixmap.data_mut();
            for d in damage {
                let x0 = ((d.x as f32 * scale_in).floor() as i32).clamp(0, pw);
                let y0 = ((d.y as f32 * scale_in).floor() as i32).clamp(0, ph);
                let x1 = ((d.right() as f32 * scale_in).ceil() as i32).clamp(0, pw);
                let y1 = ((d.bottom() as f32 * scale_in).ceil() as i32).clamp(0, ph);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let mut acc = [0u32; 4];
                        for dy in 0..SS as i32 {
                            for dx in 0..SS as i32 {
                                let sx = (x * SS as i32 + dx).clamp(0, tw - 1);
                                let sy = (y * SS as i32 + dy).clamp(0, th - 1);
                                let i = ((sy * tw + sx) * 4) as usize;
                                for c in 0..4 { acc[c] += src[i + c] as u32; }
                            }
                        }
                        let o = ((y * pw + x) * 4) as usize;
                        for c in 0..4 { dst[o + c] = (acc[c] / (SS * SS)) as u8; }
                    }
                }
            }
        }
        !recreated
    }

    /// Blit only the damaged pixel rects from the persistent surface.
    pub fn blit_damage(&self, dst: &mut [u8], px_w: u32, damage: &[RectF], scale: f32) {
        let slot = self.surface.borrow();
        let Some(pm) = slot.as_ref() else { return };
        let src = pm.data();
        let stride = (px_w * 4) as usize;
        for d in damage {
            let x0 = ((d.x as f32 * scale).floor() as i32).clamp(0, px_w as i32);
            let y0 = ((d.y as f32 * scale).floor() as i32).clamp(0, pm.height() as i32);
            let x1 = ((d.right() as f32 * scale).ceil() as i32).clamp(0, px_w as i32);
            let y1 = ((d.bottom() as f32 * scale).ceil() as i32).clamp(0, pm.height() as i32);
            for y in y0..y1 {
                let row = (y as usize) * stride;
                let mut i = row + (x0 as usize) * 4;
                let end = row + (x1 as usize) * 4;
                while i + 3 < end && i + 3 < src.len() && i + 3 < dst.len() {
                    dst[i] = src[i + 2];
                    dst[i + 1] = src[i + 1];
                    dst[i + 2] = src[i];
                    dst[i + 3] = src[i + 3];
                    i += 4;
                }
            }
        }
    }

    /// Copy premultiplied RGBA `Pixmap` into Wayland `wl_shm::Format::Argb8888` (little-endian BGRA).
    pub fn blit_rgba_to_argb8888(pixmap: &Pixmap, dst: &mut [u8]) {
        let src = pixmap.data();
        let len = src.len().min(dst.len());
        let mut i = 0;
        while i + 3 < len {
            dst[i] = src[i + 2]; // B
            dst[i + 1] = src[i + 1]; // G
            dst[i + 2] = src[i]; // R
            dst[i + 3] = src[i + 3]; // A
            i += 4;
        }
    }

    // ---- Liquid glass optical layers (Apple Liquid Glass model) ----
    // Glass is defined by its rim, not by transparency: a directional
    // specular rim light (bright at top, faint counter-glint at bottom),
    // an inner counter-rim, a light-concentration band just inside the
    // edge, top illumination, a soft inner bottom shadow, and a blurred
    // multi-layer drop shadow. The compositor's acrylic blur supplies the
    // real backdrop lensing; these layers supply the light response.
    fn vgrad(x: f32, y0: f32, y1: f32, stops: &[(f32, Rgba)]) -> Option<Shader<'static>> {
        let gs: Vec<GradientStop> = stops
            .iter()
            .map(|(p, c)| GradientStop::new(*p, c.to_skia()))
            .collect();
        LinearGradient::new(
            Point::from_xy(x, y0),
            Point::from_xy(x, y1),
            gs,
            SpreadMode::Pad,
            Transform::identity(),
        )
    }

    fn fill_grad(pm: &mut PixmapMut<'_>, path: &Path, shader: Shader<'static>) {
        let mut paint = Paint::default();
        paint.shader = shader;
        paint.anti_alias = true;
        pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    fn stroke_grad(pm: &mut PixmapMut<'_>, path: &Path, shader: Shader<'static>, width: f32, cap: LineCap) {
        let mut paint = Paint::default();
        paint.shader = shader;
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: cap,
            ..Default::default()
        };
        pm.stroke_path(path, &paint, &stroke, Transform::identity(), None);
    }

    fn lighten(c: Rgba, amt: f32) -> Rgba {
        let add = (amt * 255.0).round() as i32;
        Rgba::new(
            (c.r as i32 + add).clamp(0, 255) as u8,
            (c.g as i32 + add).clamp(0, 255) as u8,
            (c.b as i32 + add).clamp(0, 255) as u8,
            c.a,
        )
    }

    /// Full liquid-glass surface: soft shadow, gradient body, rim light
    /// band, top illumination, inner bottom shadow, dual specular rims.
    fn draw_glass_surface(&self, pm: &mut PixmapMut<'_>, r: RectF, radius: f32, fill: Rgba, pal: &GlassPalette, s: f32) {
        // Soft shadow: stacked expanding silhouettes (blurred-shadow feel).
        for i in (0..4).rev() {
            let e = i as f32 * 2.0;
            let sh = RectF::new(r.x - e as f64, r.y + 3.0 - e as f64 * 0.5, r.w + e as f64 * 2.0, r.h + e as f64 * 2.0);
            if let Some(p) = rounded_rect_path(sh, radius + e, s) {
                let a = ((pal.surface_shadow.a as f32) * (0.32 - i as f32 * 0.07).max(0.05)).round() as u8;
                fill_path(pm, &p, pal.surface_shadow.with_alpha(a));
            }
        }
        let Some(path) = rounded_rect_path(r, radius, s) else { return };
        // Body: vertical gradient, lighter at top (light from above).
        let top_c = Self::lighten(fill, 0.06);
        if let Some(g) = Self::vgrad(
            r.x as f32 * s,
            r.y as f32 * s,
            r.bottom() as f32 * s,
            &[(0.0, top_c), (1.0, fill)],
        ) {
            Self::fill_grad(pm, &path, g);
        } else {
            fill_path(pm, &path, fill);
        }
        // Rim light band: light concentrated just inside the edge.
        let band = RectF::new(r.x + 2.2, r.y + 2.2, (r.w - 4.4).max(1.0), (r.h - 4.4).max(1.0));
        if let Some(bp) = rounded_rect_path(band, (radius - 2.0).max(2.0), s) {
            if let Some(g) = Self::vgrad(
                r.x as f32 * s,
                r.y as f32 * s,
                r.bottom() as f32 * s,
                &[
                    (0.0, Rgba::new(255, 255, 255, 38)),
                    (0.45, Rgba::new(255, 255, 255, 7)),
                    (1.0, Rgba::new(255, 255, 255, 18)),
                ],
            ) {
                Self::stroke_grad(pm, &bp, g, 3.0 * s, LineCap::Round);
            }
        }
        // Top illumination + inner bottom shadow (clipped to the card).
        {
            let mut clip = Mask::new(pm.width(), pm.height()).unwrap();
            clip.fill_path(&path, FillRule::Winding, true, Transform::identity());
            let illum = RectF::new(r.x, r.y, r.w, r.h * 0.45);
            if let Some(ip) = rounded_rect_path(illum, radius, s) {
                if let Some(g) = Self::vgrad(
                    r.x as f32 * s,
                    r.y as f32 * s,
                    (r.y + r.h * 0.45) as f32 * s,
                    &[
                        (0.0, Rgba::new(255, 255, 255, 23)),
                        (1.0, Rgba::new(255, 255, 255, 0)),
                    ],
                ) {
                    let mut paint = Paint::default();
                    paint.shader = g;
                    paint.anti_alias = true;
                    pm.fill_path(&ip, &paint, FillRule::Winding, Transform::identity(), Some(&clip));
                }
            }
            let ish = RectF::new(r.x, r.bottom() - r.h * 0.30, r.w, r.h * 0.30);
            if let Some(sp) = rounded_rect_path(ish, radius, s) {
                if let Some(g) = Self::vgrad(
                    r.x as f32 * s,
                    (r.bottom() - r.h * 0.30) as f32 * s,
                    r.bottom() as f32 * s,
                    &[
                        (0.0, Rgba::new(0, 0, 0, 0)),
                        (1.0, Rgba::new(0, 0, 0, 26)),
                    ],
                ) {
                    let mut paint = Paint::default();
                    paint.shader = g;
                    paint.anti_alias = true;
                    pm.fill_path(&sp, &paint, FillRule::Winding, Transform::identity(), Some(&clip));
                }
            }
        }
        // Dual specular rims: outer rim light (bright top, counter-glint
        // bottom), inner counter-rim (inverse falloff).
        if let Some(g) = Self::vgrad(
            r.x as f32 * s,
            r.y as f32 * s,
            r.bottom() as f32 * s,
            &[
                (0.0, Rgba::new(255, 255, 255, 195)),
                (0.5, Rgba::new(255, 255, 255, 48)),
                (1.0, Rgba::new(255, 255, 255, 95)),
            ],
        ) {
            Self::stroke_grad(pm, &path, g, 1.2 * s, LineCap::Round);
        }
        let inner = RectF::new(r.x + 1.4, r.y + 1.4, (r.w - 2.8).max(1.0), (r.h - 2.8).max(1.0));
        if let Some(ip) = rounded_rect_path(inner, (radius - 1.2).max(2.0), s) {
            if let Some(g) = Self::vgrad(
                r.x as f32 * s,
                r.y as f32 * s,
                r.bottom() as f32 * s,
                &[
                    (0.0, Rgba::new(255, 255, 255, 13)),
                    (1.0, Rgba::new(255, 255, 255, 41)),
                ],
            ) {
                Self::stroke_grad(pm, &ip, g, 1.0 * s, LineCap::Round);
            }
        }
    }

    fn draw_snap_preview(&self, pm: &mut PixmapMut<'_>, r: RectF, pal: &GlassPalette, s: f32) {
        self.draw_glass_surface(pm, r, 20.0, pal.snap_fill, pal, s);
        if let Some(path) = rounded_rect_path(r, 20.0, s) {
            stroke_path(pm, &path, pal.snap_rim, 1.6 * s, LineCap::Round);
        }
    }

    /// Dwell-to-insert slot preview: glass slot outline plus a fill
    /// that grows from the boundary side by exactly the elapsed dwell
    /// fraction (real timer progress, no easing).
    fn draw_dwell_preview(
        &self,
        pm: &mut PixmapMut<'_>,
        r: RectF,
        frac: f64,
        vertical: bool,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.draw_glass_surface(pm, r, 20.0, pal.snap_fill, pal, s);
        let f = frac.clamp(0.0, 1.0);
        if f > 0.0 {
            let fill = if vertical {
                RectF::new(r.x, r.y, (r.w * f).max(2.0), r.h)
            } else {
                RectF::new(r.x, r.y, r.w, (r.h * f).max(2.0))
            };
            if let Some(path) = rounded_rect_path(fill, 20.0, s) {
                fill_path(pm, &path, accent().with_alpha(110));
            }
        }
        if let Some(path) = rounded_rect_path(r, 20.0, s) {
            stroke_path(pm, &path, pal.snap_rim, 1.6 * s, LineCap::Round);
        }
    }

    fn draw_window_controls(
        &self,
        pm: &mut PixmapMut<'_>,
        ctrl: &OverlayController,
        w: &LocalWindow,
        pal: &GlassPalette,
        s: f32,
        now_ms: f64,
    ) {
        let addr = &w.info.address;
        let base_fill = if w.info.focused {
            pal.chrome_fill
        } else {
            pal.chrome_fill_unfocused
        };

        // Pill + arc fade out while a scroll dial is in use.
        let ca = w.controls_alpha;

        // 1. Top-Right Concentric Close Arc (tracks inward drag visibly!)
        if w.show_arc && ca > 0.02 {
            let hovered = is_control_hovered(&ctrl.hover, addr, Part::CornerArc);
            let drag = ctrl.active_arc_drag(addr);
            let (dx, dy, ready_close) = match drag {
                Some(((dx, dy), ready)) => (dx as f32, dy as f32, ready),
                None => (0.0, 0.0, false),
            };
            let cx = (w.anatomy.arc_center.x as f32 + dx) * s;
            let cy = (w.anatomy.arc_center.y as f32 + dy) * s;
            let rad = (ARC_RADIUS as f32) * s;
            let thick = (ARC_THICKNESS as f32) * s;

            // Resting arc is scene blue (wallpaper accent, 95,177,242 family),
            // never neutral grey/orange (audit 2026-12-11 night, Track O).
            // Focused: accent at the focused chrome alpha (parity with the
            // hover/active accent); unfocused: same hue dimmed, not grey.
            let color = if ready_close {
                EMBER_CLOSE
            } else if drag.is_some() || hovered {
                accent()
            } else if w.info.focused {
                accent().with_alpha(base_fill.a)
            } else {
                let a = accent();
                Rgba::new(
                    (a.r as f32 * 0.60) as u8,
                    (a.g as f32 * 0.60) as u8,
                    (a.b as f32 * 0.60) as u8,
                    0xA6,
                )
            };


            if let Some(arc) = top_right_quarter_arc(cx, cy, rad) {
                stroke_path(pm, &arc, pal.chrome_counter_stroke.scale_alpha(ca), thick + 2.4 * s, LineCap::Round);
                stroke_path(pm, &arc, color.scale_alpha(ca), thick, LineCap::Round);
                stroke_path(
                    pm,
                    &arc,
                    pal.chrome_specular_stroke.scale_alpha(0.65 * ca),
                    (thick * 0.28).max(1.0),
                    LineCap::Round,
                );
            }
        }

        // 2. Top-Right Pill (28 x 6 px)
        if w.show_pill && ca > 0.02 {
            let hovered = is_control_hovered(&ctrl.hover, addr, Part::Pill);
            let active_pop = matches!(
                &ctrl.popover,
                Some(PopoverKind::Properties { address }) if address == addr
            );
            let color = if active_pop {
                accent()
            } else if hovered {
                pal.chrome_hover
            } else {
                base_fill
            };
            let pr = RectF::new(w.anatomy.pill.x, w.anatomy.pill.y, w.anatomy.pill.w, w.anatomy.pill.h);
            let outer = RectF::new(pr.x - 1.1, pr.y - 1.1, pr.w + 2.2, pr.h + 2.2);
            if let Some(p_out) = rounded_rect_path(outer, (outer.h * 0.5) as f32, s) {
                fill_path(pm, &p_out, pal.chrome_counter_stroke.scale_alpha(ca));
            }
            if let Some(p_in) = rounded_rect_path(pr, (pr.h * 0.5) as f32, s) {
                if let Some(g) = Self::vgrad(
                    pr.x as f32 * s,
                    pr.y as f32 * s,
                    pr.bottom() as f32 * s,
                    &[(0.0, Self::lighten(color, 0.10).scale_alpha(ca)), (1.0, color.scale_alpha(ca))],
                ) {
                    Self::fill_grad(pm, &p_in, g);
                } else {
                    fill_path(pm, &p_in, color.scale_alpha(ca));
                }
                if let Some(g) = Self::vgrad(
                    pr.x as f32 * s,
                    pr.y as f32 * s,
                    pr.bottom() as f32 * s,
                    &[
                        (0.0, Rgba::new(255, 255, 255, (153.0 * ca) as u8)),
                        (1.0, Rgba::new(255, 255, 255, (46.0 * ca) as u8)),
                    ],
                ) {
                    Self::stroke_grad(pm, &p_in, g, 0.9 * s, LineCap::Round);
                }
            }
        }

        // 3. Top-Center ••• Dots
        if w.show_dots {
            let hovered = is_control_hovered(&ctrl.hover, addr, Part::Dots);
            let lifted = ctrl.is_dots_lifted(addr);
            let active_pop = matches!(
                &ctrl.popover,
                Some(PopoverKind::AppMenu { address } | PopoverKind::Settings { address }) if address == addr
            );
            let color = if lifted || active_pop {
                accent()
            } else if hovered {
                pal.chrome_hover
            } else {
                base_fill
            };
            let dot_r = if hovered || lifted {
                (DOTS_RADIUS as f32 + 0.35) * s
            } else {
                (DOTS_RADIUS as f32) * s
            };
            // No capsule behind the dots (Saidie, 2026-12-10): the three
            // dots stand on their own with a counter-stroke for legibility.
            for pt in w.anatomy.dots {
                let cx = pt.x as f32 * s;
                let cy = pt.y as f32 * s;
                if let Some(c_out) = circle_path(cx, cy, dot_r + 1.15 * s) {
                    fill_path(pm, &c_out, pal.chrome_counter_stroke);
                }
                if let Some(c_in) = circle_path(cx, cy, dot_r) {
                    fill_path(pm, &c_in, color);
                }
                // Specular glint: light catching the top of each dot.
                if let Some(g) = circle_path(cx - dot_r * 0.32, cy - dot_r * 0.36, dot_r * 0.34) {
                    fill_path(
                        pm,
                        &g,
                        Rgba::new(255, 255, 255, 115),
                    );
                }
            }
        }

        // 4. Bottom-Right Hover-to-Reveal Concentric Resize Arc (INVISIBLE AT REST!)
        let resize_alpha = ctrl.resize_arc_alpha(addr);
        if w.show_resize_zone && resize_alpha > 0.005 {
            let bounce = ctrl.resize_bounce_visual(addr, now_ms);
            let (bounce_off, show_toast) = bounce.unwrap_or((0.0, false));
            let center = bottom_right_arc_center(w.rect);
            let cx = (center.x as f32 + bounce_off) * s;
            let cy = (center.y as f32 + bounce_off) * s;
            let rad = (ARC_RADIUS as f32) * s;
            let thick = (ARC_THICKNESS as f32) * s;

            let color = if bounce.is_some() {
                pal.resize_arc_blocked.scale_alpha(resize_alpha)
            } else if ctrl.is_resizing(addr) {
                pal.resize_arc_active.scale_alpha(resize_alpha)
            } else {
                pal.resize_arc.scale_alpha(resize_alpha)
            };

            if let Some(arc) = bottom_right_quarter_arc(cx, cy, rad) {
                stroke_path(
                    pm,
                    &arc,
                    pal.chrome_counter_stroke.scale_alpha(resize_alpha * 0.7),
                    thick + 1.2 * s,
                    LineCap::Round,
                );
                stroke_path(pm, &arc, color, thick, LineCap::Round);
                stroke_path(
                    pm,
                    &arc,
                    pal.chrome_specular_stroke.scale_alpha(resize_alpha * 0.65),
                    (thick * 0.28).max(1.0),
                    LineCap::Round,
                );
            }

            if show_toast {
                let toast_w = 84.0;
                let toast_h = 24.0;
                let tr = RectF::new(
                    (w.rect.right() - toast_w - 22.0).max(8.0),
                    (w.rect.bottom() - toast_h - 14.0).max(8.0),
                    toast_w,
                    toast_h,
                );
                self.draw_glass_card(pm, tr, 12.0, pal, s);
                self.text.draw(
                    pm,
                    "Fixed size",
                    tr.x as f32 + 12.0,
                    tr.y as f32 + 5.0,
                    11.5,
                    true,
                    EMBER_CLOSE,
                    s,
                );
            }
        }
        // 5. Scroll dial (Saidie's sketch + camera-dial reference): a
        // knurled camera top-dial band following the window's right edge
        // and curving around both corners, ending where the corner arcs
        // end. Dense knurl teeth with light/shadow facets on the outer
        // rim, numerals rotated tangentially like camera markings, a
        // fixed scene-blue index at the path midpoint. Hidden until
        // hover/scroll/drag.
        for (dial_opt, horizontal) in [(w.dial, false), (w.hdial, true)] {
        if let Some(d) = dial_opt {
            if d.alpha > 0.01 {
                let a = d.alpha;
                let rect = w.rect;
                let half = if horizontal {
                    crate::controller::hdial_path_len(rect) / 2.0
                } else {
                    crate::controller::dial_path_len(rect) / 2.0
                };
                let path_point = |r: RectF, s: f64| -> (f64, f64, f64, f64) {
                    if horizontal {
                        crate::controller::hdial_path_point(r, s)
                    } else {
                        crate::controller::dial_path_point(r, s)
                    }
                };
                let step = 38.0f64;
                let s_scale = s;
                // Clip around windows covering the strip: the dial draws
                // only where its own window is actually visible.
                let covered_rects = if horizontal { &w.hdial_covered_rects } else { &w.dial_covered_rects };
                let point_covered = |x: f64, y: f64| -> bool {
                    covered_rects.iter().any(|r| r.inflate(9.0, 9.0).contains(x, y))
                };
                let band_path = |offset: f64| -> Vec<tiny_skia::Path> {
                    let mut paths = Vec::new();
                    let mut pb = PathBuilder::new();
                    // Inset by half the band width: the round end caps
                    // (radius 8.5) then land exactly at the arch ends, and
                    // both edges flow into the cap tangentially — inner
                    // radius = outer radius - band width, same center.
                    let mut s = -half + 8.5;
                    let mut drawing = false;
                    while s <= half {
                        let (px, py, nx, ny) = path_point(rect, s);
                        if point_covered(px, py) {
                            if drawing {
                                if let Some(path) = pb.finish() { paths.push(path); }
                                pb = PathBuilder::new();
                                drawing = false;
                            }
                        } else {
                            let x = (px + nx * offset) as f32 * s_scale;
                            let y = (py + ny * offset) as f32 * s_scale;
                            if !drawing {
                                pb.move_to(x, y);
                                drawing = true;
                            } else {
                                pb.line_to(x, y);
                            }
                        }
                        s += 3.0;
                        if s > half - 8.5 {
                            break;
                        }
                    }
                    if drawing {
                        if let Some(path) = pb.finish() { paths.push(path); }
                    }
                    paths
                };
                // Band fill/shadow/rim are NOT painted here anymore
                // (2026-12-18, Saidie: "Fail glass imitation"). The band
                // alpha shape lives on the ncom-dial-glass layer surface
                // where hyprliquid refracts it for real; this surface
                // carries only the marks above the lens (isolated lens
                // layer: scene bends through glass, marks undisplaced).
                // Knurl teeth: dense facets on the outer rim, alternating
                // light/shadow so the rim reads tactile like a camera dial.
                {
                    let mut s_pos = -half + 2.0;
                    let mut i = 0i64;
                    while s_pos < half - 2.0 {
                        let (px, py, nx, ny) = path_point(rect, s_pos);
                        if point_covered(px, py) {
                            s_pos += 3.2;
                            i += 1;
                            continue;
                        }
                        let end_t = (s_pos.abs() / half).clamp(0.0, 1.0);
                        let fade = (1.0 - end_t * end_t * 0.5) * a;
                        let light = i % 2 == 0;
                        let col = if light {
                            Rgba::new(255, 255, 255, (210.0 * fade) as u8)
                        } else {
                            Rgba::new(0, 0, 0, (170.0 * fade) as u8)
                        };
                        let ox = px + nx * 8.6;
                        let oy = py + ny * 8.6;
                        let ix = px + nx * 3.8;
                        let iy = py + ny * 3.8;
                        let mut pb = PathBuilder::new();
                        pb.move_to(ox as f32 * s, oy as f32 * s);
                        pb.line_to(ix as f32 * s, iy as f32 * s);
                        if let Some(path) = pb.finish() {
                            stroke_path(pm, &path, col, 1.7 * s, LineCap::Round);
                        }
                        s_pos += 3.2;
                        i += 1;
                    }
                }
                // Index percent readout: 1% per scroll unit (10px of
                // travel), so the number tracks the scroll 1:1 from
                // the first movement — no dead band.
                {
                    let pct = (d.rotation / 10.0).round() as i64;
                    let label = format!("{pct}%");
                    let (ix, iy, inx, iny) = path_point(rect, 0.0);
                    if point_covered(ix, iy) {
                        // midpoint hidden under another window: no label
                    } else {
                    let cx = ix - inx * 22.0;
                    let cy = iy - iny * 22.0;
                    let col = accent().with_alpha((255.0 * a) as u8);
                    let size = 12.0f32;
                    // Dark glass backing so the readout stays legible over
                    // any app content (was bare 10px text on the window).
                    {
                        let tw0 = self.text.measure(&label, size, true);
                        let back = RectF::new(cx - (tw0 as f64 / 2.0 + 7.0), cy - 10.0, tw0 as f64 + 14.0, 20.0);
                        if let Some(bp) = rounded_rect_path(back, 10.0, s) {
                            fill_path(pm, &bp, Rgba::new(10, 12, 16, (190.0 * a) as u8));
                            stroke_path(pm, &bp, accent().with_alpha((120.0 * a) as u8), 1.0 * s, LineCap::Round);
                        }
                    }
                    let tw = self.text.measure(&label, size, true);
                    let pw = ((tw + 4.0) * s).ceil() as u32;
                    let ph = ((size + 4.0) * s).ceil() as u32;
                    let key = (
                        label.clone(),
                        size.to_bits(),
                        ((col.r as u32) << 24) | ((col.g as u32) << 16) | ((col.b as u32) << 8) | col.a as u32,
                    );
                    let mut cache = self.numerals.borrow_mut();
                    if !cache.contains_key(&key) {
                        if let Some(mut tpm) = tiny_skia::Pixmap::new(pw.max(1), ph.max(1)) {
                            self.text.draw(&mut tpm.as_mut(), &label, 2.0, 2.0, size, true, col, s);
                            cache.insert(key.clone(), tpm);
                        }
                    }
                    if let Some(tpm) = cache.get(&key) {
                        let tf = tiny_skia::Transform::from_translate(-(pw as f32) / 2.0, -(ph as f32) / 2.0)
                            .post_translate(cx as f32 * s, cy as f32 * s);
                        let paint = tiny_skia::PixmapPaint {
                            quality: tiny_skia::FilterQuality::Bilinear,
                            opacity: 1.0,
                            blend_mode: tiny_skia::BlendMode::SourceOver,
                        };
                        pm.draw_pixmap(0, 0, tpm.as_ref(), &paint, tf, None);
                    }
                    }
                }
                // Numerals + major ticks along the path, rotated
                // tangentially (tops pointing outward, camera-style).
                let base = (d.rotation / step).floor() as i64;
                for n in (base - 16)..=(base + 16) {
                    // Declutter (2026-12-18): numerals every other step;
                    // major ticks still mark every step.
                    let show_numeral = n % 2 == 0;
                    let u = n as f64 * step;
                    let off = u - d.rotation;
                    if off.abs() > half - 4.0 {
                        continue;
                    }
                    let (px, py, nx, ny) = path_point(rect, off);
                    if point_covered(px, py) {
                        continue;
                    }
                    let end_t = (off.abs() / half).clamp(0.0, 1.0);
                    let fade = (1.0 - end_t * end_t * 0.55) * a;
                    let near_index = off.abs() < step * 0.5;
                    // Major tick over the knurl at each numeral.
                    let col = if near_index {
                        accent().with_alpha((255.0 * a) as u8)
                    } else {
                        Rgba::new(255, 255, 255, (230.0 * fade) as u8)
                    };
                    let mut pb = PathBuilder::new();
                    pb.move_to((px + nx * 8.4) as f32 * s, (py + ny * 8.4) as f32 * s);
                    pb.line_to((px + nx * 3.4) as f32 * s, (py + ny * 3.4) as f32 * s);
                    if let Some(path) = pb.finish() {
                        stroke_path(pm, &path, col, (if near_index { 2.4 } else { 1.8 }) * s, LineCap::Round);
                    }
                    if !show_numeral && !near_index {
                        continue;
                    }
                    let value = -n;
                    let label = format!("{value}");
                    let size = if near_index { 10.5 } else { 9.5 };
                    let tw = self.text.measure(&label, size, true);
                    let ncol = if near_index {
                        accent().with_alpha((255.0 * a) as u8)
                    } else {
                        Rgba::new(255, 255, 255, (240.0 * fade) as u8)
                    };
                    // Numeral center on the inner side; rotate so the
                    // text top points outward along the normal.
                    let cx = px - nx * 2.6;
                    let cy = py - ny * 2.6;
                    let angle = if horizontal {
                        (ny.atan2(nx) - std::f64::consts::FRAC_PI_2).to_degrees() as f32
                    } else {
                        (ny.atan2(nx) + std::f64::consts::FRAC_PI_2).to_degrees() as f32
                    };
                    let pw = ((tw + 4.0) * s).ceil() as u32;
                    let ph = ((size + 4.0) * s).ceil() as u32;
                    let key = (
                        label.clone(),
                        size.to_bits(),
                        ((ncol.r as u32) << 24) | ((ncol.g as u32) << 16) | ((ncol.b as u32) << 8) | ncol.a as u32,
                    );
                    let mut cache = self.numerals.borrow_mut();
                    if !cache.contains_key(&key) {
                        if let Some(mut tpm) = tiny_skia::Pixmap::new(pw.max(1), ph.max(1)) {
                            self.text.draw(&mut tpm.as_mut(), &label, 2.0, 2.0, size, true, ncol, s);
                            cache.insert(key.clone(), tpm);
                        }
                    }
                    if let Some(tpm) = cache.get(&key) {
                        let tf = tiny_skia::Transform::from_translate(-(pw as f32) / 2.0, -(ph as f32) / 2.0)
                            .post_rotate(angle)
                            .post_translate(cx as f32 * s, cy as f32 * s);
                        let paint = tiny_skia::PixmapPaint {
                            quality: tiny_skia::FilterQuality::Bilinear,
                            ..Default::default()
                        };
                        pm.draw_pixmap(0, 0, tpm.as_ref(), &paint, tf, None);
                    }
                }
                // Fixed center index: scene-blue thick notch across the band + dot.
                let (px, py, nx, ny) = path_point(rect, 0.0);
                if !point_covered(px, py) {
                let mut pb = PathBuilder::new();
                pb.move_to((px - nx * 8.0) as f32 * s, (py - ny * 8.0) as f32 * s);
                pb.line_to((px + nx * 8.0) as f32 * s, (py + ny * 8.0) as f32 * s);
                if let Some(path) = pb.finish() {
                    // Internal light halo (rocker pick, restrained): glow
                    // gathers around the notch, then the thick notch itself.
                    stroke_path(pm, &path, accent().with_alpha((70.0 * a) as u8), 7.0 * s, LineCap::Round);
                    stroke_path(pm, &path, accent().with_alpha((255.0 * a) as u8), 3.0 * s, LineCap::Round);
                }
                let dot = RectF::new(px + nx * 8.0 - 3.5, py + ny * 8.0 - 3.5, 7.0, 7.0);
                if let Some(dp) = rounded_rect_path(dot, 3.5, s) {
                    fill_path(pm, &dp, accent().with_alpha((255.0 * a) as u8));
                }
                }
            }
        }
        }

    }

    fn draw_minimized_chip(
        &self,
        pm: &mut PixmapMut<'_>,
        r: RectF,
        label: &str,
        app: &str,
        hovered: bool,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.draw_glass_surface(
            pm,
            r,
            15.0,
            if hovered { pal.chip_hover } else { pal.chip_fill },
            pal,
            s,
        );

        // Centered group: circular app logo (transparent bg) + label.
        // Falls back to the warm restore dot when no icon resolves.
        let icon_d = 20.0f32;
        let gap = 6.0f32;
        let max_text_w = (r.w as f32 - icon_d - gap - 24.0).max(20.0);
        let text = self.text.ellipsize(label, 12.0, true, max_text_w);
        let text_w = self.text.measure(&text, 12.0, true);
        let group_w = icon_d + gap + text_w;
        let start_x = r.x as f32 + ((r.w as f32 - group_w) * 0.5).max(8.0);
        let cy = r.y as f32 + r.h as f32 * 0.5;

        let icon = {
            let mut cache = self.icons.borrow_mut();
            cache.entry(app.to_string()).or_insert_with(|| load_app_icon(app)).clone()
        };
        if let Some(icon_pm) = icon {
            let scale_i = icon_d * s / 96.0;
            let tf = tiny_skia::Transform::from_scale(scale_i, scale_i)
                .post_translate(start_x * s, (cy - icon_d * 0.5) * s);
            let paint = tiny_skia::PixmapPaint {
                quality: tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            };
            pm.draw_pixmap(0, 0, icon_pm.as_ref(), &paint, tf, None);
        } else if let Some(dot) = circle_path((start_x + icon_d * 0.5) * s, cy * s, 3.5 * s) {
            fill_path(pm, &dot, accent());
        }

        self.text.draw(
            pm,
            &text,
            start_x + icon_d + gap,
            r.y as f32 + (r.h as f32 - 12.0) * 0.5 + 1.0,
            12.0,
            true,
            pal.ink_primary,
            s,
        );
    }

    fn draw_properties_popover(
        &self,
        pm: &mut PixmapMut<'_>,
        ctrl: &OverlayController,
        win: &LocalWindow,
        r: RectF,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.draw_glass_card(pm, r, 18.0, pal, s);

        let app_label = short_app_name(&win.info.app);
        let title_line = if win.info.title.is_empty() {
            app_label.clone()
        } else {
            win.info.title.clone()
        };

        // Header + accent pill badge (black ink on scene-blue accent)
        let badge_text = if win.info.pinned {
            "PINNED"
        } else if win.info.floating {
            "FLOAT"
        } else {
            "TILED"
        };
        let badge_w = 56.0;
        let badge_r = RectF::new(r.right() - badge_w - 14.0, r.y + 14.0, badge_w, 20.0);
        if let Some(bp) = rounded_rect_path(badge_r, 10.0, s) {
            fill_path(pm, &bp, accent());
        }
        let bw = self.text.measure(badge_text, 9.5, true);
        self.text.draw(
            pm,
            badge_text,
            badge_r.x as f32 + ((badge_w as f32 - bw) * 0.5).max(4.0),
            badge_r.y as f32 + 4.5,
            9.5,
            true,
            INK_ON_ACCENT,
            s,
        );

        let app_trunc = self.text.ellipsize(&app_label, 14.0, true, (r.w as f32) - 92.0);
        self.text.draw(pm, &app_trunc, r.x as f32 + 14.0, r.y as f32 + 13.0, 14.0, true, pal.ink_primary, s);
        let title_trunc = self.text.ellipsize(&title_line, 11.5, false, (r.w as f32) - 28.0);
        self.text.draw(pm, &title_trunc, r.x as f32 + 14.0, r.y as f32 + 34.0, 11.5, false, pal.ink_secondary, s);

        self.draw_divider(pm, r.x + 14.0, r.y + 56.0, r.w - 28.0, pal, s);

        // Spec metadata rows
        let size_val = format!("{} × {} px", win.info.rect.w.round() as i64, win.info.rect.h.round() as i64);
        let ws_val = format!("Workspace {}", win.info.workspace);
        let mode_val = if win.info.resizable { "Resizable" } else { "Fixed size" };
        self.draw_kv_row(pm, r.x + 14.0, r.y + 64.0, r.w - 28.0, "Size", &size_val, pal, s);
        self.draw_kv_row(pm, r.x + 14.0, r.y + 84.0, r.w - 28.0, "Workspace", &ws_val, pal, s);
        self.draw_kv_row(pm, r.x + 14.0, r.y + 104.0, r.w - 28.0, "Geometry", mode_val, pal, s);

        self.draw_divider(pm, r.x + 14.0, r.y + 125.0, r.w - 28.0, pal, s);

        // Quick Toggles
        let row_x = r.x + 12.0;
        let row_w = r.w - 24.0;
        self.draw_toggle_row(
            pm,
            RectF::new(row_x, r.y + 132.0, row_w, 30.0),
            "Keep on Top",
            win.info.pinned,
            is_popover_hovered(&ctrl.hover, "prop_pin"),
            pal,
            s,
        );
        self.draw_toggle_row(
            pm,
            RectF::new(row_x, r.y + 166.0, row_w, 30.0),
            "Floating Window",
            win.info.floating,
            is_popover_hovered(&ctrl.hover, "prop_float"),
            pal,
            s,
        );
        self.draw_toggle_row(
            pm,
            RectF::new(row_x, r.y + 200.0, row_w, 30.0),
            "Liquid Glass",
            ctrl.state.glass.enabled,
            is_popover_hovered(&ctrl.hover, "prop_glass"),
            pal,
            s,
        );

        // Open Settings CTA button (accent fill with pure black #111111 text on hover/default)
        let btn_r = RectF::new(row_x, r.y + 242.0, row_w, 32.0);
        let btn_hov = is_popover_hovered(&ctrl.hover, "prop_settings");
        if let Some(bp) = rounded_rect_path(btn_r, 10.0, s) {
            fill_path(pm, &bp, if btn_hov { accent() } else { pal.surface_elevated });
            stroke_path(pm, &bp, pal.surface_rim_inner, 0.9 * s, LineCap::Round);
        }
        let label = "Open Settings…";
        let lw = self.text.measure(label, 12.0, true);
        self.text.draw(
            pm,
            label,
            btn_r.x as f32 + (btn_r.w as f32 - lw) * 0.5,
            btn_r.y as f32 + 9.0,
            12.0,
            true,
            if btn_hov { INK_ON_ACCENT } else { pal.ink_primary },
            s,
        );
    }

    fn draw_app_menu_popover(
        &self,
        pm: &mut PixmapMut<'_>,
        ctrl: &OverlayController,
        win: &LocalWindow,
        r: RectF,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.draw_glass_card(pm, r, 18.0, pal, s);

        let app_label = short_app_name(&win.info.app);
        let app_trunc = self.text.ellipsize(&app_label, 13.0, true, (r.w as f32) - 68.0);
        self.text.draw(pm, &app_trunc, r.x as f32 + 14.0, r.y as f32 + 12.0, 13.0, true, pal.ink_primary, s);
        let ws = format!("WS {}", win.info.workspace);
        let wsw = self.text.measure(&ws, 10.5, false);
        self.text.draw(
            pm,
            &ws,
            r.right() as f32 - 14.0 - wsw,
            r.y as f32 + 14.0,
            10.5,
            false,
            pal.ink_muted,
            s,
        );
        self.draw_divider(pm, r.x + 12.0, r.y + 36.0, r.w - 24.0, pal, s);

        let row_x = r.x + 10.0;
        let row_w = r.w - 20.0;
        self.draw_menu_row(pm, RectF::new(row_x, r.y + 42.0, row_w, 28.0), "Minimize", "↓", is_popover_hovered(&ctrl.hover, "menu_min"), false, pal, s);
        let max_label = if win.info.maximized { "Restore Size" } else { "Maximize" };
        self.draw_menu_row(pm, RectF::new(row_x, r.y + 72.0, row_w, 28.0), max_label, "↑", is_popover_hovered(&ctrl.hover, "menu_max"), false, pal, s);

        // Compact 3-way Snap Strip
        let snap_w = (row_w - 12.0) / 3.0;
        let snap_y = r.y + 108.0;
        for (idx, (id, lbl)) in [
            ("menu_snap_left", "Left"),
            ("menu_snap_top", "Full"),
            ("menu_snap_right", "Right"),
        ]
        .iter()
        .enumerate()
        {
            let sr = RectF::new(row_x + (snap_w + 6.0) * (idx as f64), snap_y, snap_w, 26.0);
            let hov = is_popover_hovered(&ctrl.hover, id);
            if let Some(sp) = rounded_rect_path(sr, 8.0, s) {
                fill_path(pm, &sp, if hov { accent() } else { pal.surface_elevated });
                stroke_path(pm, &sp, pal.surface_rim_inner.scale_alpha(0.7), 0.8 * s, LineCap::Round);
            }
            let tw = self.text.measure(lbl, 11.0, true);
            self.text.draw(
                pm,
                lbl,
                sr.x as f32 + (sr.w as f32 - tw) * 0.5,
                sr.y as f32 + 7.0,
                11.0,
                true,
                if hov { INK_ON_ACCENT } else { pal.ink_primary },
                s,
            );
        }

        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 144.0, row_w, 28.0), "Floating", win.info.floating, is_popover_hovered(&ctrl.hover, "menu_float"), pal, s);
        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 174.0, row_w, 28.0), "Keep on Top", win.info.pinned, is_popover_hovered(&ctrl.hover, "menu_pin"), pal, s);

        self.draw_divider(pm, r.x + 12.0, r.y + 204.0, r.w - 24.0, pal, s);
        self.draw_menu_row(pm, RectF::new(row_x, r.y + 208.0, row_w, 28.0), "Info & Properties", "", is_popover_hovered(&ctrl.hover, "menu_props"), false, pal, s);
        self.draw_menu_row(pm, RectF::new(row_x, r.y + 238.0, row_w, 28.0), "Settings…", "", is_popover_hovered(&ctrl.hover, "menu_settings"), false, pal, s);

        self.draw_divider(pm, r.x + 12.0, r.y + 271.0, r.w - 24.0, pal, s);
        self.draw_menu_row(pm, RectF::new(row_x, r.y + 276.0, row_w, 30.0), "Close Window", "↗", is_popover_hovered(&ctrl.hover, "menu_close"), true, pal, s);
    }

    fn draw_settings_popover(
        &self,
        pm: &mut PixmapMut<'_>,
        ctrl: &OverlayController,
        r: RectF,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.draw_glass_card(pm, r, 18.0, pal, s);

        self.text.draw(pm, "NCOM Arch Glass", r.x as f32 + 14.0, r.y as f32 + 14.0, 13.5, true, pal.ink_primary, s);

        // Back pill
        let back_r = RectF::new(r.right() - 64.0, r.y + 12.0, 52.0, 24.0);
        let back_hov = is_popover_hovered(&ctrl.hover, "set_back");
        if let Some(bp) = rounded_rect_path(back_r, 8.0, s) {
            fill_path(pm, &bp, if back_hov { accent() } else { pal.surface_elevated });
        }
        let bw = self.text.measure("Back", 11.0, true);
        self.text.draw(
            pm,
            "Back",
            back_r.x as f32 + (back_r.w as f32 - bw) * 0.5,
            back_r.y as f32 + 6.0,
            11.0,
            true,
            if back_hov { INK_ON_ACCENT } else { pal.ink_primary },
            s,
        );

        self.draw_divider(pm, r.x + 12.0, r.y + 42.0, r.w - 24.0, pal, s);

        let row_x = r.x + 12.0;
        let row_w = r.w - 24.0;
        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 50.0, row_w, 30.0), "Liquid Glass Refraction", ctrl.state.glass.enabled, is_popover_hovered(&ctrl.hover, "set_glass"), pal, s);
        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 84.0, row_w, 30.0), "Soft Window Shadows", ctrl.state.glass.shadow, is_popover_hovered(&ctrl.hover, "set_shadow"), pal, s);

        self.draw_stepper_row(
            pm,
            row_x,
            r.y + 124.0,
            row_w,
            "Edge Refraction",
            ctrl.state.glass.refraction,
            is_popover_hovered(&ctrl.hover, "set_ref_dec"),
            is_popover_hovered(&ctrl.hover, "set_ref_inc"),
            pal,
            s,
        );
        self.draw_stepper_row(
            pm,
            row_x,
            r.y + 162.0,
            row_w,
            "Edge Bulb",
            ctrl.state.glass.bulb,
            is_popover_hovered(&ctrl.hover, "set_bulb_dec"),
            is_popover_hovered(&ctrl.hover, "set_bulb_inc"),
            pal,
            s,
        );

        self.draw_divider(pm, r.x + 12.0, r.y + 198.0, r.w - 24.0, pal, s);

        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 206.0, row_w, 30.0), "Hover Resize Arc", ctrl.settings.hover_resize_enabled, is_popover_hovered(&ctrl.hover, "set_hover_resize"), pal, s);
        self.draw_toggle_row(pm, RectF::new(row_x, r.y + 240.0, row_w, 30.0), "High-Contrast Glass", ctrl.settings.high_contrast, is_popover_hovered(&ctrl.hover, "set_high_contrast"), pal, s);

        let mode_note = match ctrl.state.theme {
            crate::protocol::ThemeMode::Dark => "Adaptive Glass · Dark Surface",
            crate::protocol::ThemeMode::Light => "Adaptive Glass · Light Surface",
        };
        self.text.draw(pm, mode_note, row_x as f32 + 4.0, r.y as f32 + 279.0, 10.5, false, pal.ink_muted, s);
    }

    fn draw_glass_card(&self, pm: &mut PixmapMut<'_>, r: RectF, radius: f32, pal: &GlassPalette, s: f32) {
        // Panel body is real compositor glass now (ncom-popover-glass
        // layer under this overlay). Above the lens only the tightline
        // rim + top specular remain — no painted fill, no fake blur.
        if let Some(p) = rounded_rect_path(r, radius, s) {
            stroke_path(pm, &p, pal.surface_rim_inner, 0.9 * s, LineCap::Round);
        }
        let band = RectF::new(r.x + 2.2, r.y + 2.2, (r.w - 4.4).max(1.0), (r.h - 4.4).max(1.0));
        if let Some(bp) = rounded_rect_path(band, (radius - 2.0).max(2.0), s) {
            if let Some(g) = Self::vgrad(
                r.x as f32 * s,
                r.y as f32 * s,
                r.bottom() as f32 * s,
                &[
                    (0.0, Rgba::new(255, 255, 255, 34)),
                    (0.45, Rgba::new(255, 255, 255, 6)),
                    (1.0, Rgba::new(255, 255, 255, 14)),
                ],
            ) {
                Self::stroke_grad(pm, &bp, g, 3.0 * s, LineCap::Round);
            }
        }
    }

    fn draw_divider(&self, pm: &mut PixmapMut<'_>, x: f64, y: f64, w: f64, pal: &GlassPalette, s: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(x as f32 * s, y as f32 * s);
        pb.line_to((x + w) as f32 * s, y as f32 * s);
        if let Some(p) = pb.finish() {
            stroke_path(pm, &p, pal.divider, 1.0 * s, LineCap::Butt);
        }
    }

    fn draw_kv_row(
        &self,
        pm: &mut PixmapMut<'_>,
        x: f64,
        y: f64,
        w: f64,
        key: &str,
        val: &str,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.text.draw(pm, key, x as f32, y as f32, 11.0, false, pal.ink_muted, s);
        let vw = self.text.measure(val, 11.0, true);
        self.text.draw(pm, val, (x + w) as f32 - vw, y as f32, 11.0, true, pal.ink_primary, s);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_menu_row(
        &self,
        pm: &mut PixmapMut<'_>,
        r: RectF,
        label: &str,
        hint: &str,
        hovered: bool,
        destructive: bool,
        pal: &GlassPalette,
        s: f32,
    ) {
        if hovered {
            if let Some(p) = rounded_rect_path(r, 8.0, s) {
                fill_path(pm, &p, if destructive { EMBER_CLOSE_SOFT } else { pal.surface_hover });
            }
        }
        let ink = if destructive { EMBER_CLOSE } else { pal.ink_primary };
        self.text.draw(pm, label, r.x as f32 + 8.0, r.y as f32 + 7.5, 12.0, destructive, ink, s);
        if !hint.is_empty() {
            let hw = self.text.measure(hint, 11.0, false);
            self.text.draw(
                pm,
                hint,
                r.right() as f32 - 8.0 - hw,
                r.y as f32 + 8.0,
                11.0,
                false,
                if destructive { EMBER_CLOSE } else { pal.ink_muted },
                s,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_toggle_row(
        &self,
        pm: &mut PixmapMut<'_>,
        r: RectF,
        label: &str,
        on: bool,
        hovered: bool,
        pal: &GlassPalette,
        s: f32,
    ) {
        if hovered {
            if let Some(p) = rounded_rect_path(r, 8.0, s) {
                fill_path(pm, &p, pal.surface_hover);
            }
        }
        self.text.draw(pm, label, r.x as f32 + 6.0, r.y as f32 + 8.0, 12.0, false, pal.ink_primary, s);

        let tw = 34.0;
        let th = 18.0;
        let tr = RectF::new(r.right() - tw - 6.0, r.y + (r.h - th) * 0.5, tw, th);
        if let Some(p) = rounded_rect_path(tr, 9.0, s) {
            fill_path(pm, &p, if on { accent() } else { pal.toggle_off });
        }
        let knob_x = if on { tr.right() - 9.0 } else { tr.x + 9.0 };
        let knob_y = tr.y + tr.h * 0.5;
        if let Some(k) = circle_path(knob_x as f32 * s, knob_y as f32 * s, 6.2 * s) {
            fill_path(pm, &k, if on { pal.toggle_knob_on } else { pal.toggle_knob_off });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_stepper_row(
        &self,
        pm: &mut PixmapMut<'_>,
        x: f64,
        y: f64,
        w: f64,
        label: &str,
        val: f64,
        hov_dec: bool,
        hov_inc: bool,
        pal: &GlassPalette,
        s: f32,
    ) {
        self.text.draw(pm, label, x as f32 + 4.0, y as f32 + 5.0, 12.0, false, pal.ink_primary, s);
        let norm = if val > 1.5 { (val / 100.0).clamp(0.0, 1.0) } else { val.clamp(0.0, 1.0) };
        let pct = if val > 1.5 {
            format!("{}", val.round() as i32)
        } else {
            format!("{}%", (norm * 100.0).round() as i32)
        };
        let pw = self.text.measure(&pct, 10.5, true);
        self.text.draw(pm, &pct, (x + 144.0) as f32 - pw, y as f32 + 6.0, 10.5, true, pal.ink_secondary, s);

        let dec_r = RectF::new(x + 150.0, y, 26.0, 24.0);
        let inc_r = RectF::new(x + w - 26.0, y, 26.0, 24.0);
        for (br, sym, hov) in [(dec_r, "-", hov_dec), (inc_r, "+", hov_inc)] {
            if let Some(bp) = rounded_rect_path(br, 7.0, s) {
                fill_path(pm, &bp, if hov { accent() } else { pal.surface_elevated });
            }
            let sw = self.text.measure(sym, 13.0, true);
            self.text.draw(
                pm,
                sym,
                br.x as f32 + (br.w as f32 - sw) * 0.5,
                br.y as f32 + 5.0,
                13.0,
                true,
                if hov { INK_ON_ACCENT } else { pal.ink_primary },
                s,
            );
        }

        // Progress bar between `-` and `+`
        let bar_x = dec_r.right() + 6.0;
        let bar_w = (inc_r.x - 6.0 - bar_x).max(12.0);
        let bar_r = RectF::new(bar_x, y + 9.0, bar_w, 6.0);
        if let Some(p) = rounded_rect_path(bar_r, 3.0, s) {
            fill_path(pm, &p, pal.toggle_off);
        }
        let fill_w = (bar_w * norm).max(4.0);
        let fill_r = RectF::new(bar_x, y + 9.0, fill_w, 6.0);
        if let Some(p) = rounded_rect_path(fill_r, 3.0, s) {
            fill_path(pm, &p, accent());
        }
        let _ = accent_soft();
    }
}

fn is_control_hovered(hover: &Option<HoverTarget>, addr: &str, part: Part) -> bool {
    matches!(
        hover,
        Some(HoverTarget::Control { address, part: p }) if address == addr && *p == part
    )
}

fn is_popover_hovered(hover: &Option<HoverTarget>, id: &'static str) -> bool {
    matches!(hover, Some(HoverTarget::PopoverItem { id: hid }) if *hid == id)
}

fn fill_path(pm: &mut PixmapMut<'_>, path: &Path, color: Rgba) {
    if color.a == 0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_color(color.to_skia());
    paint.anti_alias = true;
    pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

fn stroke_path(pm: &mut PixmapMut<'_>, path: &Path, color: Rgba, width: f32, cap: LineCap) {
    if color.a == 0 {
        return;
    }
    let mut paint = Paint::default();
    paint.set_color(color.to_skia());
    paint.anti_alias = true;
    let stroke = Stroke {
        width,
        line_cap: cap,
        ..Stroke::default()
    };
    pm.stroke_path(path, &paint, &stroke, Transform::identity(), None);
}

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(cx, cy, r)
}

fn top_right_quarter_arc(cx: f32, cy: f32, r: f32) -> Option<Path> {
    let k = r * KAPPA;
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - r);
    pb.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
    pb.finish()
}

fn bottom_right_quarter_arc(cx: f32, cy: f32, r: f32) -> Option<Path> {
    let k = r * KAPPA;
    let mut pb = PathBuilder::new();
    pb.move_to(cx + r, cy);
    pb.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    pb.finish()
}

fn rounded_rect_path(r: RectF, radius: f32, scale: f32) -> Option<Path> {
    let x = r.x as f32 * scale;
    let y = r.y as f32 * scale;
    let w = (r.w as f32 * scale).max(1.0);
    let h = (r.h as f32 * scale).max(1.0);
    let rad = (radius * scale).min(w * 0.5).min(h * 0.5);
    let k = rad * KAPPA;

    let mut pb = PathBuilder::new();
    pb.move_to(x + rad, y);
    pb.line_to(x + w - rad, y);
    pb.cubic_to(x + w - rad + k, y, x + w, y + rad - k, x + w, y + rad);
    pb.line_to(x + w, y + h - rad);
    pb.cubic_to(x + w, y + h - rad + k, x + w - rad + k, y + h, x + w - rad, y + h);
    pb.line_to(x + rad, y + h);
    pb.cubic_to(x + rad - k, y + h, x, y + h - rad + k, x, y + h - rad);
    pb.line_to(x, y + rad);
    pb.cubic_to(x, y + rad - k, x + rad - k, y, x + rad, y);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{BridgeState, GlassState, MonitorInfo, ThemeMode, WindowInfo};
    use crate::theme::is_prohibited_hue;

    #[test]
    fn renders_both_light_and_dark_frames_with_no_purple_or_indigo_pixels() {
        let renderer = Renderer::new();
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let mut ctrl = OverlayController::new();
            ctrl.update_bridge_state(BridgeState {
                windows: vec![WindowInfo {
                    address: "0x1".into(),
                    title: "Demo App".into(),
                    app: "kitty".into(),
                    rect: RectF::new(100.0, 60.0, 500.0, 360.0),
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
                    address: "0x2".into(),
                    title: "Hidden".into(),
                    app: "files".into(),
                    rect: RectF::new(0.0, 0.0, 400.0, 300.0),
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
                    rect: RectF::new(0.0, 0.0, 800.0, 600.0),
                    work_area: RectF::new(0.0, 34.0, 800.0, 490.0),
                }],
                theme: mode,
                glass: GlassState::default(),
            });
            ctrl.popover = Some(PopoverKind::Properties { address: "0x1".into() });
            let view = ctrl.build_output_view("eDP-1", 800, 600);
            let pm = renderer.render_to_pixmap(&ctrl, &view, 800, 600, 1.0, 100.0).unwrap();

            let mut non_transparent = 0usize;
            for px in pm.data().chunks_exact(4) {
                let a = px[3];
                if a == 0 {
                    continue;
                }
                non_transparent += 1;
                // Unpremultiply to check RGB hue
                let af = a as f32 / 255.0;
                let r = ((px[0] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let g = ((px[1] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let b = ((px[2] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                if a >= 32 {
                    assert!(
                        !is_prohibited_hue(Rgba::new(r, g, b, a)),
                        "Rendered prohibited pixel ({r},{g},{b},a={a}) in {mode:?} mode"
                    );
                }
            }
            assert!(non_transparent > 5000, "expected drawn overlay pixels in {mode:?}");
        }
    }
}
