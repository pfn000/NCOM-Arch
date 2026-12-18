//! Native Wayland `wlr-layer-shell` multi-output overlay runtime.
//!
//! Creates one `Layer::Overlay` surface per `wl_output` with namespace `ncom-arch-overlay`,
//! `exclusive_zone = -1`, `KeyboardInteractivity::None` (never grabs keyboard),
//! HiDPI buffer scaling, and strict minimal `wl_surface.set_input_region` click-through.

use crate::bridge::BridgeHandle;
use crate::controller::{CursorHint, OutputView, OverlayController};
use crate::protocol::RectF;
use crate::render::Renderer;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry,
    delegate_seat, delegate_shm,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        pointer::{
            CursorIcon, PointerEvent, PointerEventKind, PointerHandler, ThemeSpec, ThemedPointer,
            BTN_LEFT,
        },
        Capability, SeatHandler, SeatState,
    },
    shell::{
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
        WaylandSurface,
    },
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use wayland_client::{
    Dispatch,
    globals::registry_queue_init,
    protocol::{wl_output, wl_pointer, wl_seat, wl_shm, wl_surface},
    Connection, Proxy, QueueHandle,
};

pub const LAYER_NAMESPACE: &str = "ncom-arch-overlay";
/// Dial-only glass surface: hyprliquid refracts its band alpha shape;
/// marks (knurl/numerals/index/percent) render on the main overlay above.
pub const DIAL_GLASS_NAMESPACE: &str = "ncom-dial-glass";
/// Popover glass surface: info panel / dots menu / settings panel alpha
/// shape, refracted by hyprliquid (corner_radius 24); text/marks render
/// on the main overlay above, undisplaced.
pub const POPOVER_GLASS_NAMESPACE: &str = "ncom-popover-glass";

struct OutputSurface {
    wl_output: wl_output::WlOutput,
    output_name: String,
    layer: LayerSurface,
    pool: SlotPool,
    glass_layer: LayerSurface,
    glass_pool: SlotPool,
    glass_configured: bool,
    last_glass_sig: Vec<(String, i64, i64, i64, i64, i64, i64, bool)>,
    pop_glass_layer: LayerSurface,
    pop_glass_pool: SlotPool,
    pop_glass_configured: bool,
    last_pop_sig: Option<(String, i64, i64, i64, i64)>,
    width: u32,
    height: u32,
    scale: i32,
    configured: bool,
    dirty: bool,
    last_input_regions: Vec<(i32, i32, i32, i32)>,
    cached_view: Option<OutputView>,
    last_theme: Option<crate::protocol::ThemeMode>,
}

struct AppState {
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    themed_pointer: Option<ThemedPointer>,
    last_cursor: CursorHint,
    outputs: Vec<OutputSurface>,
    controller: OverlayController,
    renderer: Renderer,
    bridge: BridgeHandle,
    bridge_version: u64,
    scroll_injector: crate::scroll_inject::ScrollInjector,
    vpointer: Option<wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1>,
    dial_was_dragging: bool,
    started: Instant,
    exit: bool,
}

impl AppState {
    fn now_ms(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1000.0
    }

    fn sync_bridge_state(&mut self) -> bool {
        let snap = self.bridge.snapshot();
        if snap.version != self.bridge_version {
            self.bridge_version = snap.version;
            self.controller.update_bridge_state(snap.state);
            self.mark_all_dirty();
            return true;
        }
        false
    }

    fn mark_all_dirty(&mut self) {
        for out in &mut self.outputs {
            out.dirty = true;
        }
    }

    fn ensure_output_surface(&mut self, qh: &QueueHandle<Self>, wl_output: wl_output::WlOutput) {
        if self.outputs.iter().any(|o| o.wl_output == wl_output) {
            self.update_output_metadata(&wl_output);
            return;
        }

        let info = self.output_state.info(&wl_output);
        let output_name = info
            .as_ref()
            .and_then(|i| i.name.clone())
            .unwrap_or_else(|| format!("output-{}", wl_output.id().protocol_id()));
        let scale = info.as_ref().map(|i| i.scale_factor.max(1)).unwrap_or(1);

        // Glass surface first so the marks overlay stacks above it.
        let glass_surface = self.compositor.create_surface(qh);
        glass_surface.set_buffer_scale(scale);
        let glass_layer = self.layer_shell.create_layer_surface(
            qh,
            glass_surface,
            Layer::Overlay,
            Some(DIAL_GLASS_NAMESPACE),
            Some(&wl_output),
        );
        glass_layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        glass_layer.set_margin(0, 0, 0, 0);
        glass_layer.set_exclusive_zone(-1);
        glass_layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        glass_layer.set_size(0, 0);
        // Always click-through: dial input stays on the main overlay.
        if let Ok(empty) = Region::new(&self.compositor) {
            glass_layer.wl_surface().set_input_region(Some(empty.wl_region()));
        }
        glass_layer.commit();

        let pop_surface = self.compositor.create_surface(qh);
        pop_surface.set_buffer_scale(scale);
        let pop_glass_layer = self.layer_shell.create_layer_surface(
            qh,
            pop_surface,
            Layer::Overlay,
            Some(POPOVER_GLASS_NAMESPACE),
            Some(&wl_output),
        );
        pop_glass_layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        pop_glass_layer.set_margin(0, 0, 0, 0);
        pop_glass_layer.set_exclusive_zone(-1);
        pop_glass_layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        pop_glass_layer.set_size(0, 0);
        if let Ok(empty) = Region::new(&self.compositor) {
            pop_glass_layer.wl_surface().set_input_region(Some(empty.wl_region()));
        }
        pop_glass_layer.commit();

        let surface = self.compositor.create_surface(qh);
        surface.set_buffer_scale(scale);
        let layer = self.layer_shell.create_layer_surface(
            qh,
            surface,
            Layer::Overlay,
            Some(LAYER_NAMESPACE),
            Some(&wl_output),
        );
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_margin(0, 0, 0, 0);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(0, 0);

        // Start strictly click-through (empty input region) before first configure!
        if let Ok(empty) = Region::new(&self.compositor) {
            layer.wl_surface().set_input_region(Some(empty.wl_region()));
        }
        layer.commit();

        let pool = SlotPool::new(512 * 512 * 4, &self.shm).expect("create wl_shm SlotPool");
        let glass_pool = SlotPool::new(512 * 512 * 4, &self.shm).expect("create glass wl_shm SlotPool");
        let pop_glass_pool = SlotPool::new(512 * 512 * 4, &self.shm).expect("create popover glass wl_shm SlotPool");
        self.outputs.push(OutputSurface {
            wl_output,
            output_name,
            layer,
            pool,
            glass_layer,
            glass_pool,
            glass_configured: false,
            last_glass_sig: Vec::new(),
            pop_glass_layer,
            pop_glass_pool,
            pop_glass_configured: false,
            last_pop_sig: None,
            width: 0,
            height: 0,
            scale,
            configured: false,
            dirty: true,
            last_input_regions: Vec::new(),
            cached_view: None,
            last_theme: None,
        });
    }

    fn update_output_metadata(&mut self, wl_output: &wl_output::WlOutput) {
        if let Some(info) = self.output_state.info(wl_output) {
            if let Some(slot) = self.outputs.iter_mut().find(|o| &o.wl_output == wl_output) {
                if let Some(name) = info.name {
                    slot.output_name = name;
                }
                let new_scale = info.scale_factor.max(1);
                if new_scale != slot.scale {
                    slot.scale = new_scale;
                    slot.layer.wl_surface().set_buffer_scale(new_scale);
                    slot.dirty = true;
                }
            }
        }
    }

    fn render_dirty_outputs(&mut self) {
        let now_ms = self.now_ms();
        for out in &mut self.outputs {
            if !out.configured || !out.dirty || out.width == 0 || out.height == 0 {
                continue;
            }
            out.dirty = false;

            let view = self
                .controller
                .build_output_view(&out.output_name, out.width, out.height);

            // Dial glass surface: redraw when dial alpha/rotation/rect
            // changes (fade included — alpha is in the signature, and we
            // commit even when only alpha moved).
            {
                let sig: Vec<(String, i64, i64, i64, i64, i64, i64, bool)> = view
                    .windows
                    .iter()
                    .flat_map(|w| {
                        [(w.dial, 0i64), (w.hdial, 1i64)].into_iter().filter_map(move |(d, horiz)| {
                            d.map(|d| (
                                w.info.address.clone(),
                                horiz,
                                (d.alpha * 200.0) as i64,
                                (d.rotation * 4.0) as i64,
                                (w.rect.x * 2.0) as i64,
                                (w.rect.y * 2.0) as i64,
                                ((w.rect.w + w.rect.h) * 2.0) as i64,
                                d.dragging,
                            ))
                        })
                    })
                    .collect();
                if out.glass_configured && sig != out.last_glass_sig {
                    out.last_glass_sig = sig;
                    let gscale = out.scale.max(1);
                    let gpx_w = out.width.saturating_mul(gscale as u32);
                    let gpx_h = out.height.saturating_mul(gscale as u32);
                    if let Some(pixmap) = self.renderer.render_dial_glass(&view, gpx_w, gpx_h, gscale as f32) {
                        if let Ok((buffer, canvas)) = out.glass_pool.create_buffer(
                            gpx_w as i32,
                            gpx_h as i32,
                            (gpx_w * 4) as i32,
                            wl_shm::Format::Argb8888,
                        ) {
                            Renderer::blit_rgba_to_argb8888(&pixmap, canvas);
                            let surf = out.glass_layer.wl_surface();
                            surf.set_buffer_scale(gscale);
                            let _ = buffer.attach_to(surf);
                            surf.damage_buffer(0, 0, gpx_w as i32, gpx_h as i32);
                            surf.commit();
                        }
                    }
                }
            }

            // Popover glass surface: redraw on open/move/close.
            {
                let sig = view.popover.as_ref().map(|p| (
                    format!("{:?}", p.kind),
                    (p.rect.x * 2.0) as i64,
                    (p.rect.y * 2.0) as i64,
                    (p.rect.w * 2.0) as i64,
                    (p.rect.h * 2.0) as i64,
                ));
                if out.pop_glass_configured && sig != out.last_pop_sig {
                    out.last_pop_sig = sig;
                    let gscale = out.scale.max(1);
                    let gpx_w = out.width.saturating_mul(gscale as u32);
                    let gpx_h = out.height.saturating_mul(gscale as u32);
                    if let Some(pixmap) = self.renderer.render_popover_glass(&view, gpx_w, gpx_h, gscale as f32) {
                        if let Ok((buffer, canvas)) = out.pop_glass_pool.create_buffer(
                            gpx_w as i32,
                            gpx_h as i32,
                            (gpx_w * 4) as i32,
                            wl_shm::Format::Argb8888,
                        ) {
                            Renderer::blit_rgba_to_argb8888(&pixmap, canvas);
                            let surf = out.pop_glass_layer.wl_surface();
                            surf.set_buffer_scale(gscale);
                            let _ = buffer.attach_to(surf);
                            surf.damage_buffer(0, 0, gpx_w as i32, gpx_h as i32);
                            surf.commit();
                        }
                    }
                }
            }

            // Update strict minimal click-through input region whenever it changes.
            let quantized: Vec<(i32, i32, i32, i32)> = view
                .input_regions
                .iter()
                .filter_map(|r| quantize_region(*r, out.width as i32, out.height as i32))
                .collect();
            let mut input_region_changed = false;
            if quantized != out.last_input_regions {
                if let Ok(region) = Region::new(&self.compositor) {
                    for &(x, y, w, h) in &quantized {
                        region.add(x, y, w, h);
                    }
                    out.layer
                        .wl_surface()
                        .set_input_region(Some(region.wl_region()));
                    input_region_changed = true;
                }
                out.last_input_regions = quantized;
            }

            let scale = out.scale.max(1);
            let px_w = out.width.saturating_mul(scale as u32);
            let px_h = out.height.saturating_mul(scale as u32);
            let stride = (px_w * 4) as i32;

            // Damage: only the chrome bounds that changed since the last
            // committed view are cleared/redrawn/blitted. Full-screen
            // software renders took ~90ms on this CPU and made the
            // controls trail the window during drags.
            let full = RectF::new(0.0, 0.0, out.width as f64, out.height as f64);
            let mut damage: Vec<RectF> = Vec::new();
            let theme_changed = out.last_theme != Some(self.controller.state.theme);
            out.last_theme = Some(self.controller.state.theme);
            match &out.cached_view {
                None => damage.push(full),
                Some(prev) if theme_changed => damage.push(full),
                Some(prev) => {
                    let hover_addr = match &self.controller.hover {
                        Some(crate::controller::HoverTarget::Control { address, .. }) => Some(address.clone()),
                        _ => None,
                    };
                    let sig = |w: &crate::controller::LocalWindow| {
                        (
                            (w.rect.x * 2.0) as i64,
                            (w.rect.y * 2.0) as i64,
                            (w.rect.w * 2.0) as i64,
                            (w.rect.h * 2.0) as i64,
                            w.show_arc,
                            w.show_pill,
                            w.show_dots,
                            w.show_resize_zone,
                            w.corner_busy,
                            w.info.focused,
                            (
                                w.dial.as_ref().map(|d| ((d.alpha * 100.0) as i64, (d.rotation * 4.0) as i64, d.dragging)),
                                w.hdial.as_ref().map(|d| ((d.alpha * 100.0) as i64, (d.rotation * 4.0) as i64, d.dragging)),
                                (w.controls_alpha * 100.0) as i64,
                            ),
                            hover_addr.as_deref() == Some(w.info.address.as_str()),
                        )
                    };
                    for w in &view.windows {
                        let b = crate::render::window_chrome_bounds(w);
                        match prev.windows.iter().find(|p| p.info.address == w.info.address) {
                            None => damage.push(b),
                            Some(p) => {
                                if sig(p) != sig(w) {
                                    damage.push(crate::render::rect_union(crate::render::window_chrome_bounds(p), b));
                                }
                            }
                        }
                    }
                    for p in &prev.windows {
                        if !view.windows.iter().any(|w| w.info.address == p.info.address) {
                            damage.push(crate::render::window_chrome_bounds(p));
                        }
                    }
                    if prev.snap_preview_rect != view.snap_preview_rect {
                        if let Some(r) = prev.snap_preview_rect {
                            damage.push(r.inflate(30.0, 30.0));
                        }
                        if let Some(r) = view.snap_preview_rect {
                            damage.push(r.inflate(30.0, 30.0));
                        }
                    }
                    // Dwell progress advances every tick; quantized to
                    // 1% steps so damage tracks the real fill growth.
                    let dwell_sig = |v: &crate::controller::OutputView| {
                        v.dwell_preview
                            .map(|(r, f, vert)| (r, (f * 100.0) as i64, vert))
                    };
                    if dwell_sig(prev) != dwell_sig(&view) {
                        if let Some((r, _, _)) = prev.dwell_preview {
                            damage.push(r.inflate(30.0, 30.0));
                        }
                        if let Some((r, _, _)) = view.dwell_preview {
                            damage.push(r.inflate(30.0, 30.0));
                        }
                    }
                    let pop_sig = |v: &crate::controller::OutputView| {
                        v.popover.as_ref().map(|p| (format!("{:?}", p.kind), (p.rect.x * 2.0) as i64, (p.rect.y * 2.0) as i64, (p.rect.w * 2.0) as i64, (p.rect.h * 2.0) as i64, p.items.len()))
                    };
                    if pop_sig(prev) != pop_sig(&view) {
                        if let Some(p) = &prev.popover {
                            damage.push(p.rect.inflate(48.0, 48.0));
                        }
                        if let Some(p) = &view.popover {
                            damage.push(p.rect.inflate(48.0, 48.0));
                        }
                    }
                    for c in &view.chips {
                        match prev.chips.iter().find(|p| p.address == c.address) {
                            None => damage.push(c.rect.inflate(30.0, 30.0)),
                            Some(p) => {
                                if p.rect != c.rect || p.label != c.label {
                                    damage.push(crate::render::rect_union(p.rect, c.rect).inflate(30.0, 30.0));
                                }
                            }
                        }
                    }
                    for p in &prev.chips {
                        if !view.chips.iter().any(|c| c.address == p.address) {
                            damage.push(p.rect.inflate(30.0, 30.0));
                        }
                    }
                }
            }
            // Any active gesture (drag/resize) repaints its window bounds
            // every frame: dashed resize outlines and snap lines move
            // outside the static signature.
            if self.controller.is_animating() {
                // Only windows with live animation state repaint: hovered
                // resize corner fade + dial alpha are in the signature;
                // the dragged window's rect changes every frame anyway.
                for w in &view.windows {
                    if w.show_resize_zone {
                        damage.push(crate::render::window_chrome_bounds(w));
                    }
                }
            }
            let area: f64 = damage.iter().map(|d| d.w * d.h).sum();
            if area > (out.width as f64 * out.height as f64) * 0.6 {
                damage = vec![full];
            }
            if damage.is_empty() {
                // set_input_region is double-buffered: without a commit the
                // fullscreen capture region for an active gesture never
                // applies, and the pointer release outside the tiny control
                // rect is lost (arc flick-close silently did nothing,
                // measured live 2026-12-18). Commit region-only changes.
                if input_region_changed {
                    out.layer.wl_surface().commit();
                }
                out.cached_view = Some(view);
                continue;
            }

            let t_render = std::time::Instant::now();
            let surface_ok = self.renderer.render_damage(
                &self.controller,
                &view,
                px_w,
                px_h,
                scale as f32,
                now_ms,
                &damage,
            );
            if !surface_ok {
                damage = vec![full];
                self.renderer.render_damage(&self.controller, &view, px_w, px_h, scale as f32, now_ms, &damage);
            }
            if let Ok((buffer, canvas)) = out.pool.create_buffer(
                px_w as i32,
                px_h as i32,
                stride,
                wl_shm::Format::Argb8888,
            ) {
                self.renderer.blit_damage(canvas, px_w, &damage, scale as f32);
                let surf = out.layer.wl_surface();
                surf.set_buffer_scale(scale);
                let _ = buffer.attach_to(surf);
                for d in &damage {
                    surf.damage_buffer(
                        (d.x as f32 * scale as f32).floor() as i32,
                        (d.y as f32 * scale as f32).floor() as i32,
                        (d.w as f32 * scale as f32).ceil() as i32,
                        (d.h as f32 * scale as f32).ceil() as i32,
                    );
                }
                surf.commit();
                let ms = t_render.elapsed().as_secs_f64() * 1000.0;
                if ms > 25.0 {
                    eprintln!("[render] slow {:.1}ms damage={} rects", ms, damage.len());
                }
            }

            out.cached_view = Some(view);
        }
    }

    fn update_cursor(&mut self, conn: &Connection) {
        let hint = self.controller.cursor_hint();
        if hint == self.last_cursor {
            return;
        }
        self.last_cursor = hint;
        if let Some(tp) = &self.themed_pointer {
            let icon = match hint {
                CursorHint::Default => CursorIcon::Default,
                CursorHint::Pointer => CursorIcon::Pointer,
                CursorHint::Grab => CursorIcon::Grab,
                CursorHint::Grabbing => CursorIcon::Grabbing,
                CursorHint::ResizeNwse => CursorIcon::NwseResize,
            };
            let _ = tp.set_cursor(conn, icon);
        }
    }
}

fn quantize_region(r: RectF, max_w: i32, max_h: i32) -> Option<(i32, i32, i32, i32)> {
    let x1 = (r.x.floor() as i32).clamp(0, max_w);
    let y1 = (r.y.floor() as i32).clamp(0, max_h);
    let x2 = (r.right().ceil() as i32).clamp(0, max_w);
    let y2 = (r.bottom().ceil() as i32).clamp(0, max_h);
    let w = x2 - x1;
    let h = y2 - y1;
    if w > 0 && h > 0 {
        Some((x1, y1, w, h))
    } else {
        None
    }
}

impl CompositorHandler for AppState {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        if let Some(out) = self
            .outputs
            .iter_mut()
            .find(|o| o.layer.wl_surface() == surface || o.glass_layer.wl_surface() == surface || o.pop_glass_layer.wl_surface() == surface)
        {
            let f = new_factor.max(1);
            if out.scale != f {
                out.scale = f;
                out.dirty = true;
            }
        }
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for AppState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.ensure_output_surface(qh, output);
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.update_output_metadata(&output);
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.outputs.retain(|o| o.wl_output != output);
    }
}

impl LayerShellHandler for AppState {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, layer: &LayerSurface) {
        for o in &mut self.outputs {
            if o.glass_layer.wl_surface() == layer.wl_surface() {
                o.glass_configured = false;
            }
            if o.pop_glass_layer.wl_surface() == layer.wl_surface() {
                o.pop_glass_configured = false;
            }
        }
        self.outputs.retain(|o| o.layer.wl_surface() != layer.wl_surface());
        if self.outputs.is_empty() {
            self.exit = true;
        }
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        if let Some(out) = self
            .outputs
            .iter_mut()
            .find(|o| o.glass_layer.wl_surface() == layer.wl_surface())
        {
            out.glass_configured = true;
            out.last_glass_sig.clear();
            out.dirty = true;
        }
        if let Some(out) = self
            .outputs
            .iter_mut()
            .find(|o| o.pop_glass_layer.wl_surface() == layer.wl_surface())
        {
            out.pop_glass_configured = true;
            // Sentinel so the first render attaches an (empty) buffer and
            // the surface exists before the first popover opens.
            out.last_pop_sig = Some(("__init__".to_string(), 0, 0, 0, 0));
            out.dirty = true;
        }
        if let Some(out) = self
            .outputs
            .iter_mut()
            .find(|o| o.layer.wl_surface() == layer.wl_surface())
        {
            if configure.new_size.0 > 0 {
                out.width = configure.new_size.0;
            }
            if configure.new_size.1 > 0 {
                out.height = configure.new_size.1;
            }
            out.configured = true;
            out.dirty = true;
        }
    }
}

impl SeatHandler for AppState {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer && self.themed_pointer.is_none() {
            let surf = self.compositor.create_surface(qh);
            if let Ok(tp) =
                self.seat_state
                    .get_pointer_with_theme(qh, &seat, self.shm.wl_shm(), surf, ThemeSpec::default())
            {
                self.themed_pointer = Some(tp);
            }
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer {
            self.themed_pointer = None;
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for AppState {
    fn pointer_frame(
        &mut self,
        conn: &Connection,
        _qh: &QueueHandle<Self>,
        _pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        let now_ms = self.now_ms();
        let mut any_redraw = false;

        for event in events {
            let Some(out_idx) = self
                .outputs
                .iter()
                .position(|o| o.layer.wl_surface() == &event.surface)
            else {
                continue;
            };
            let out_name = self.outputs[out_idx].output_name.clone();
            let view = self.outputs[out_idx]
                .cached_view
                .clone()
                .unwrap_or_else(|| {
                    self.controller.build_output_view(
                        &out_name,
                        self.outputs[out_idx].width,
                        self.outputs[out_idx].height,
                    )
                });
            let (x, y) = event.position;

            let (redraw, actions) = match event.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                    self.controller
                        .handle_pointer_motion(&out_name, &view, x, y, now_ms)
                }
                PointerEventKind::Leave { .. } => {
                    (self.controller.handle_pointer_leave(), Vec::new())
                }
                PointerEventKind::Press { button, .. } if button == BTN_LEFT => {
                    self.controller
                        .handle_pointer_press(&out_name, &view, x, y, now_ms)
                }
                PointerEventKind::Release { button, .. } if button == BTN_LEFT => {
                    self.controller.handle_pointer_release(&view, x, y, now_ms)
                }
                PointerEventKind::Axis { vertical, .. } => {
                    let v = if vertical.discrete != 0 {
                        vertical.discrete as f64 * 15.0
                    } else {
                        vertical.absolute
                    };
                    (
                        self.controller
                            .handle_pointer_axis(&view, x, y, v, now_ms),
                        Vec::new(),
                    )
                }
                _ => (false, Vec::new()),
            };

            let wheel_units = self.controller.dial.take_wheel_units();
            let hwheel_units = self.controller.h_dial.take_hwheel_units();
            // On dial grab, blur any focused text field with Escape so
            // arrow-key scroll reaches the page (wheel axis is eaten
            // by the pointer grab; a click could hit a link).
            let dragging_now = self.controller.dial.dragging || self.controller.h_dial.dragging;
            if dragging_now && !self.dial_was_dragging {
                self.scroll_injector.escape();
            }
            self.dial_was_dragging = dragging_now;
            if hwheel_units != 0 {
                self.scroll_injector.hwheel(hwheel_units);
            }
            if wheel_units != 0 {
                self.scroll_injector.wheel(wheel_units);
            }

            for act in actions {
                self.bridge.send(act);
            }
            if redraw {
                any_redraw = true;
            }
        }

        if any_redraw {
            self.mark_all_dirty();
        }
        self.update_cursor(conn);
    }
}

impl ShmHandler for AppState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

delegate_compositor!(AppState);
delegate_output!(AppState);
delegate_shm!(AppState);
delegate_seat!(AppState);
delegate_pointer!(AppState);
delegate_layer!(AppState);
delegate_registry!(AppState);

impl ProvidesRegistryState for AppState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

impl Dispatch<wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, ()> for AppState {
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
        _event: <wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1 as wayland_client::Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &wayland_client::QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1, ()> for AppState {
    fn event(
        _state: &mut Self,
        _proxy: &wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
        _event: <wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1 as wayland_client::Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &wayland_client::QueueHandle<Self>,
    ) {
    }
}

pub fn run(bridge: BridgeHandle, stop_flag: Arc<AtomicBool>) -> Result<(), String> {
    let conn = Connection::connect_to_env().map_err(|e| format!("Wayland connect failed: {e}"))?;
    let (globals, mut event_queue) =
        registry_queue_init(&conn).map_err(|e| format!("Wayland registry init failed: {e}"))?;
    let qh = event_queue.handle();

    let compositor =
        CompositorState::bind(&globals, &qh).map_err(|e| format!("wl_compositor unavailable: {e}"))?;
    let layer_shell =
        LayerShell::bind(&globals, &qh).map_err(|e| format!("zwlr_layer_shell_v1 unavailable: {e}"))?;
    let shm = Shm::bind(&globals, &qh).map_err(|e| format!("wl_shm unavailable: {e}"))?;

    let mut state = AppState {
        registry_state: RegistryState::new(&globals),
        seat_state: SeatState::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),
        compositor,
        layer_shell,
        shm,
        themed_pointer: None,
        last_cursor: CursorHint::Default,
        outputs: Vec::new(),
        controller: OverlayController::new(),
        renderer: Renderer::new(),
        bridge,
        bridge_version: 0,
        scroll_injector: crate::scroll_inject::ScrollInjector::new(),
        vpointer: None,
        dial_was_dragging: false,
        started: Instant::now(),
        exit: false,
    };

    // Initial roundtrip discovers outputs and seats.
    event_queue
        .roundtrip(&mut state)
        .map_err(|e| format!("initial Wayland roundtrip failed: {e}"))?;

    // Virtual pointer for dial scroll injection: axis events from a
    // virtual pointer are hit-tested against input regions, so they
    // reach the app under the cursor even while the physical pointer
    // holds an implicit grab on the overlay (uinput wheel was eaten
    // by that grab).
    if let Ok(manager) = globals.bind::<wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, _, _>(&qh, 1..=2, ()) {
        if let Some(seat) = state.seat_state.seats().next() {
            state.vpointer = Some(manager.create_virtual_pointer(Some(&seat), &qh, ()));
            eprintln!("ncom-overlay: virtual pointer ready for dial scroll");
        }
    } else {
        eprintln!("ncom-overlay: no virtual-pointer manager; dial scroll falls back to uinput");
    }

    let existing_outputs: Vec<wl_output::WlOutput> = state.output_state.outputs().collect();
    for out in existing_outputs {
        state.ensure_output_surface(&qh, out);
    }

    // Second roundtrip receives initial layer-shell configure events.
    event_queue
        .roundtrip(&mut state)
        .map_err(|e| format!("configure Wayland roundtrip failed: {e}"))?;

    state.sync_bridge_state();
    state.render_dirty_outputs();

    let wake_fd = state.bridge.wake_fd();

    while !state.exit && !stop_flag.load(Ordering::Relaxed) {
        let _ = event_queue.flush();

        if let Some(guard) = event_queue.prepare_read() {
            let wl_fd = guard.connection_fd().as_raw_fd();
            let timeout_ms = if state.controller.is_animating() { 16 } else { 180 };
            let mut fds = [
                libc::pollfd {
                    fd: wl_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: wake_fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            let rc = unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout_ms) };
            if rc > 0 && (fds[0].revents & libc::POLLIN) != 0 {
                if let Err(e) = guard.read() {
                    if !matches!(e, wayland_client::backend::WaylandError::Io(ref io) if io.kind() == std::io::ErrorKind::WouldBlock) {
                        return Err(format!("Wayland read error: {e}"));
                    }
                }
            } else {
                drop(guard);
            }
            if rc > 0 && (fds[1].revents & libc::POLLIN) != 0 {
                state.bridge.drain_wakeup();
            }
            if rc > 0 && (fds[0].revents & (libc::POLLHUP | libc::POLLERR)) != 0 {
                break;
            }
        }

        event_queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("Wayland dispatch failed: {e}"))?;

        state.sync_bridge_state();

        let now_ms = state.now_ms();
        let (tick_redraw, tick_actions) = state.controller.tick(now_ms);
        for act in tick_actions {
            state.bridge.send(act);
        }
        if tick_redraw {
            state.mark_all_dirty();
            state.update_cursor(&conn);
        }

        state.render_dirty_outputs();
    }

    Ok(())
}
