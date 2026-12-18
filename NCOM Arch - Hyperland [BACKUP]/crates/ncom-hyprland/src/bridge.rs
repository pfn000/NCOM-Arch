use crate::hypr::{
    active_window_address, classify_clients, find_monitor_work_area, find_restore_workspace,
    parse_glass, parse_monitors, parse_raw_clients, HyprBackend, ParsedMonitor, RawClient,
    SavedWindowState,
};
use crate::protocol::{
    lua_close, lua_float, lua_focus, lua_layout_preselect, lua_move_to_minimized,
    lua_move_to_workspace_id, lua_move_xy,
    lua_pin, lua_resize_wh, lua_set_glass, lua_unmaximize_fullscreen, validate_address,
    validate_coord, validate_size, ErrorResponse, OverlayRequest, SimpleOkResponse, SnapEdge,
    StateResponse, ToggleAction, SIZE_MIN_H, SIZE_MIN_W,
};
use crate::theme::ThemeDetector;
use ncom_core::ipc::Response as LegacyResponse;
use ncom_core::wm::{snap_rect, SnapZone};
use ncom_core::{Desktop, Rect, Request as LegacyRequest, Session, WindowState};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

pub const MAX_IPC_LINE_BYTES: usize = 16 * 1024;

struct BridgeState {
    session: Session,
    mappings: HashMap<String, u32>,
    restore_map: HashMap<String, SavedWindowState>,
    theme: ThemeDetector,
    desktop: Desktop,
    /// Last reconciled clients/monitors (fast path for drag moves).
    cached_clients: Vec<RawClient>,
    cached_monitors: Vec<ParsedMonitor>,
    /// Serialized GetState response + when built (event-driven refresh).
    cached_state_json: Option<(std::time::Instant, String)>,
    cached_glass: Option<crate::protocol::GlassState>,
}

pub struct BridgeCore<B: HyprBackend> {
    backend: Arc<B>,
    state: Mutex<BridgeState>,
}

impl<B: HyprBackend> BridgeCore<B> {
    pub fn new(backend: Arc<B>, desktop: Desktop, theme: ThemeDetector) -> Self {
        Self {
            backend,
            state: Mutex::new(BridgeState {
                session: Session::new(desktop),
                mappings: HashMap::new(),
                restore_map: HashMap::new(),
                theme,
                desktop,
                cached_clients: Vec::new(),
                cached_monitors: Vec::new(),
                cached_state_json: None,
                cached_glass: None,
            }),
        }
    }

    /// Synchronizes internal `ncom-core` session and desktop work area with live Hyprland
    /// state. Strictly read-only with respect to Hyprland (never mutates compositor state).
    pub fn reconcile(&self) -> Result<(), String> {
        let snapshot = self.backend.query_snapshot()?;
        let monitors = parse_monitors(&snapshot.monitors);
        let raw_clients = parse_raw_clients(&snapshot.clients);
        let active_addr = active_window_address(&snapshot.active_window);

        // Refresh the GetState cache from this same snapshot so the
        // overlay's next poll (6ms) sees event-fresh state.
        if let Ok(resp) = self.build_state_response_from(&monitors, &raw_clients, &active_addr, parse_glass(&snapshot)) {
            if let Ok(json) = serde_json::to_string(&resp) {
                if let Ok(mut shared) = self.state.lock() {
                    shared.cached_state_json = Some((std::time::Instant::now(), json));
                }
            }
        }
        let mut shared = self
            .state
            .lock()
            .map_err(|_| "Bridge state lock poisoned".to_string())?;
        shared.cached_clients = raw_clients.clone();
        shared.cached_monitors = monitors.clone();

        // Update Desktop work area from focused/primary monitor reserved insets
        if let Some(primary) = monitors
            .iter()
            .find(|m| m.focused)
            .or_else(|| monitors.first())
        {
            let next_desktop = Desktop {
                width: primary.info.rect.w,
                height: primary.info.rect.h,
                top_bar: primary.reserved[1],
                dock: primary.reserved[3],
                margin: 0.0,
            };
            if next_desktop != shared.desktop {
                shared.desktop = next_desktop;
                let _ = shared.session.handle(LegacyRequest::Configure {
                    desktop: next_desktop,
                });
            }
        }

        let live_addresses: HashSet<&str> = raw_clients
            .iter()
            .filter(|c| c.mapped)
            .map(|c| c.address.as_str())
            .collect();

        // Prune closed windows from restore_map
        shared
            .restore_map
            .retain(|addr, _| live_addresses.contains(addr.as_str()));

        // Reconcile tracked maximized/snapped flags if the user manually moved/resized away
        for c in &raw_clients {
            if !c.mapped || c.is_minimized() {
                continue;
            }
            if let Some(saved) = shared.restore_map.get_mut(&c.address) {
                saved.minimized = false;
                if saved.maximized && !c.is_hypr_maximized() {
                    if let Some(wa) = find_monitor_work_area(&monitors, c.monitor) {
                        if !c.rect.approx_eq(&wa, 24.0) {
                            saved.maximized = false;
                        }
                    }
                }
            }
        }

        // Keep legacy ncom-core Session windows synced for backward compatibility
        let (visible, _minimized) =
            classify_clients(&raw_clients, active_addr.as_deref(), &monitors, &shared.restore_map);

        let mut seen_visible: HashSet<String> = HashSet::new();
        for w in &visible {
            seen_visible.insert(w.address.clone());
            let rect: Rect = w.rect.into();
            let id = if let Some(&id) = shared.mappings.get(&w.address) {
                id
            } else {
                let resp = shared.session.handle(LegacyRequest::Open {
                    title: w.title.clone(),
                    app: Some(w.app.clone()),
                    rect: Some(rect),
                    resizable: w.resizable,
                    document: None,
                });
                if !resp.ok {
                    continue;
                }
                let Some(id) = resp
                    .result
                    .as_ref()
                    .and_then(|v| v.get("id"))
                    .and_then(Value::as_u64)
                    .map(|v| v as u32)
                else {
                    continue;
                };
                shared.mappings.insert(w.address.clone(), id);
                id
            };

            if let Some(existing) = shared.session.wm().window(id).cloned() {
                if !existing.rect.approx_eq(&rect, 0.5) {
                    let _ = shared.session.handle(LegacyRequest::Move {
                        id,
                        x: rect.x,
                        y: rect.y,
                    });
                    let _ = shared.session.handle(LegacyRequest::Resize {
                        id,
                        w: rect.w,
                        h: rect.h,
                    });
                }
            }
        }

        // Remove windows that closed completely from legacy session mappings
        let removed: Vec<String> = shared
            .mappings
            .keys()
            .filter(|addr| !live_addresses.contains(addr.as_str()))
            .cloned()
            .collect();
        for addr in removed {
            if let Some(id) = shared.mappings.remove(&addr) {
                let _ = shared.session.handle(LegacyRequest::Close { id });
            }
        }

        if let Some(addr) = active_addr.as_deref() {
            if let Some(&id) = shared.mappings.get(addr) {
                if shared.session.wm().focused() != Some(id) {
                    let _ = shared.session.handle(LegacyRequest::Focus { id });
                }
            }
        }

        Ok(())
    }

    /// Processes a single JSON request line (Overlay ABI `op` or legacy `ncom-core` `cmd`).
    pub fn handle_line(&self, line: &str) -> String {
        if line.len() > MAX_IPC_LINE_BYTES {
            return encode_err("Request exceeds maximum allowed size");
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return encode_err("Empty request");
        }

        let raw: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => return encode_err(format!("Malformed JSON request: {e}")),
        };

        let Some(obj) = raw.as_object() else {
            return encode_err("Request must be a JSON object");
        };

        if obj.contains_key("op") {
            let req: OverlayRequest = match serde_json::from_value(raw) {
                Ok(r) => r,
                Err(e) => return encode_err(format!("Invalid overlay request: {e}")),
            };
            self.handle_overlay_request(req)
        } else if obj.contains_key("cmd") {
            let req: LegacyRequest = match serde_json::from_value(raw) {
                Ok(r) => r,
                Err(e) => return encode_err(format!("Invalid legacy request: {e}")),
            };
            self.handle_legacy_request(req)
        } else {
            encode_err("Missing required `op` field")
        }
    }

    fn handle_overlay_request(&self, req: OverlayRequest) -> String {
        match req {
            OverlayRequest::GetState => match self.op_get_state() {
                Ok(resp) => serde_json::to_string(&resp)
                    .unwrap_or_else(|e| encode_err(format!("Serialization error: {e}"))),
                Err(e) => encode_err(e),
            },
            OverlayRequest::Focus { address } => self.run_simple(self.op_focus(&address)),
            OverlayRequest::Close { address } => self.run_simple(self.op_close(&address)),
            OverlayRequest::Minimize { address } => self.run_simple(self.op_minimize(&address)),
            OverlayRequest::Maximize { address } => self.run_simple(self.op_maximize(&address)),
            OverlayRequest::Restore { address } => self.run_simple(self.op_restore(&address)),
            OverlayRequest::Snap { address, edge } => {
                self.run_simple(self.op_snap(&address, edge))
            }
            OverlayRequest::InsertBetween {
                address,
                before,
                after,
                vertical,
            } => self.run_simple(self.op_insert_between(&address, &before, &after, vertical)),
            OverlayRequest::Move { address, x, y } => {
                self.run_simple(self.op_move(&address, x, y))
            }
            OverlayRequest::Resize { address, w, h } => {
                self.run_simple(self.op_resize(&address, w, h))
            }
            OverlayRequest::ToggleFloat { address } => {
                self.run_simple(self.op_toggle_float(&address))
            }
            OverlayRequest::TogglePin { address } => self.run_simple(self.op_toggle_pin(&address)),
            OverlayRequest::SetGlass {
                enabled,
                shadow,
                refraction,
                bulb,
            } => self.run_simple(self.op_set_glass(enabled, shadow, refraction, bulb)),
        }
    }

    fn run_simple(&self, res: Result<(), String>) -> String {
        match res {
            Ok(()) => serde_json::to_string(&SimpleOkResponse { ok: true })
                .unwrap_or_else(|_| r#"{"ok":true}"#.to_string()),
            Err(e) => encode_err(e),
        }
    }

    fn op_get_state(&self) -> Result<StateResponse, String> {
        // Event-driven cache: reconcile() (fired by Hyprland events)
        // refreshes this; polls just read it. Rebuild only when stale.
        {
            let shared = self
                .state
                .lock()
                .map_err(|_| "Bridge state lock poisoned".to_string())?;
            if let Some((built, json)) = &shared.cached_state_json {
                if built.elapsed() < std::time::Duration::from_millis(30) {
                    if let Ok(parsed) = serde_json::from_str::<StateResponse>(json) {
                        return Ok(parsed);
                    }
                }
            }
        }
        let resp = self.build_state_response()?;
        if let Ok(json) = serde_json::to_string(&resp) {
            if let Ok(mut shared) = self.state.lock() {
                shared.cached_state_json = Some((std::time::Instant::now(), json));
            }
        }
        Ok(resp)
    }

    fn build_state_response(&self) -> Result<StateResponse, String> {
        let snapshot = self.backend.query_snapshot()?;
        let monitors = parse_monitors(&snapshot.monitors);
        let raw_clients = parse_raw_clients(&snapshot.clients);
        let active_addr = active_window_address(&snapshot.active_window);
        let glass = parse_glass(&snapshot);
        self.build_state_response_from(&monitors, &raw_clients, &active_addr, glass)
    }

    fn build_state_response_from(
        &self,
        monitors: &[ParsedMonitor],
        raw_clients: &[RawClient],
        active_addr: &Option<String>,
        glass: crate::protocol::GlassState,
    ) -> Result<StateResponse, String> {
        let monitors = monitors.to_vec();
        let raw_clients = raw_clients.to_vec();
        let active_addr = active_addr.clone();

        let live_addresses: HashSet<&str> = raw_clients
            .iter()
            .filter(|c| c.mapped)
            .map(|c| c.address.as_str())
            .collect();

        let (windows, minimized, theme_str) = {
            let mut shared = self
                .state
                .lock()
                .map_err(|_| "Bridge state lock poisoned".to_string())?;
            shared.cached_clients = raw_clients.clone();
            shared.cached_monitors = monitors.clone();
            shared.cached_glass = Some(glass.clone());

            // Prune stale entries for closed windows
            shared
                .restore_map
                .retain(|addr, _| live_addresses.contains(addr.as_str()));

            let (windows, minimized) = classify_clients(
                &raw_clients,
                active_addr.as_deref(),
                &monitors,
                &shared.restore_map,
            );
            let theme = shared.theme.detect().as_str().to_string();
            (windows, minimized, theme)
        };

        Ok(StateResponse {
            ok: true,
            windows,
            minimized,
            monitors: monitors.into_iter().map(|m| m.info).collect(),
            theme: theme_str,
            glass,
        })
    }

    /// After a successful Move/Resize dispatch, write the target rect
    /// into the cache and rebuild the state JSON immediately. The
    /// compositor applies the dispatch on its next frame; without this,
    /// the overlay's state rect trails the pointer by ~100ms and the
    /// window controls visibly float ahead of the window.
    fn optimistic_rect(&self, address: &str, rect: ncom_core::Rect) {
        let (clients, monitors, glass) = {
            let mut shared = match self.state.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            for c in shared.cached_clients.iter_mut() {
                if c.address == address {
                    c.rect = rect;
                }
            }
            (
                shared.cached_clients.clone(),
                shared.cached_monitors.clone(),
                shared.cached_glass.clone(),
            )
        };
        if let Some(glass) = glass {
            // active addr unknown here; preserve via last state if needed:
            // classify uses focus only for ordering hints; fetch fresh is
            // overkill mid-drag, so pass None and let reconcile correct.
            if let Ok(resp) = self.build_state_response_from(&monitors, &clients, &None, glass) {
                if let Ok(json) = serde_json::to_string(&resp) {
                    if let Ok(mut shared) = self.state.lock() {
                        shared.cached_state_json = Some((std::time::Instant::now(), json));
                    }
                }
            }
        }
    }

    /// Drag fast path: cached client if present (reconcile keeps it fresh
    /// at poll rate); None means fall back to a live fetch.
    fn cached_client(&self, address: &str) -> Option<(RawClient, Vec<ParsedMonitor>)> {
        let addr = validate_address(address).ok()?;
        let shared = self.state.lock().ok()?;
        let client = shared
            .cached_clients
            .iter()
            .find(|c| c.mapped && c.address == addr)?
            .clone();
        Some((client, shared.cached_monitors.clone()))
    }

    fn fetch_client_and_monitors(&self, address: &str) -> Result<(RawClient, Vec<ParsedMonitor>), String> {
        let addr = validate_address(address)?;
        let (monitors_json, clients_json) = self.backend.query_clients_and_monitors()?;
        let monitors = parse_monitors(&monitors_json);
        let raw_clients = parse_raw_clients(&clients_json);

        let client = raw_clients
            .into_iter()
            .find(|c| c.mapped && c.address == addr)
            .ok_or_else(|| format!("Window {addr} not found"))?;

        Ok((client, monitors))
    }

    fn op_focus(&self, address: &str) -> Result<(), String> {
        let (client, _monitors) = self.fetch_client_and_monitors(address)?;
        if client.is_minimized() {
            return Err(format!("Window {} is minimized; restore before focusing", client.address));
        }
        let cmd = lua_focus(&client.address)?;
        self.backend.exec_command(&cmd)
    }

    fn op_close(&self, address: &str) -> Result<(), String> {
        let (client, _monitors) = self.fetch_client_and_monitors(address)?;
        let cmd = lua_close(&client.address)?;
        self.backend.exec_command(&cmd)?;
        if let Ok(mut shared) = self.state.lock() {
            shared.restore_map.remove(&client.address);
        }
        Ok(())
    }

    fn op_minimize(&self, address: &str) -> Result<(), String> {
        let (client, monitors) = self.fetch_client_and_monitors(address)?;
        if client.is_minimized() {
            return Ok(());
        }

        let orig_ws = if client.workspace_id > 0 {
            client.workspace_id
        } else {
            find_restore_workspace(&monitors, client.monitor)
        };

        let mut cmds = Vec::new();
        if client.pinned {
            cmds.push(lua_pin(&client.address, ToggleAction::Disable)?);
        }
        cmds.push(lua_move_to_minimized(&client.address)?);
        self.backend.exec_batch(&cmds)?;

        if let Ok(mut shared) = self.state.lock() {
            let entry = shared
                .restore_map
                .entry(client.address.clone())
                .or_insert(SavedWindowState {
                    workspace: orig_ws,
                    was_floating: client.floating,
                    was_pinned: client.pinned,
                    restore_rect: client.rect,
                    maximized: client.is_hypr_maximized(),
                    snapped: false,
                    minimized: true,
                });
            entry.workspace = orig_ws;
            entry.was_pinned = client.pinned;
            entry.minimized = true;
        }
        Ok(())
    }

    fn op_maximize(&self, address: &str) -> Result<(), String> {
        let (client, monitors) = self.fetch_client_and_monitors(address)?;
        let work_area = find_monitor_work_area(&monitors, client.monitor)
            .ok_or_else(|| "No active monitor available for maximize".to_string())?;

        let saved_ws = self
            .state
            .lock()
            .ok()
            .and_then(|s| s.restore_map.get(&client.address).map(|r| r.workspace));

        let mut cmds = Vec::new();
        if client.is_minimized() {
            let target_ws = saved_ws
                .filter(|ws| *ws > 0)
                .unwrap_or_else(|| find_restore_workspace(&monitors, client.monitor));
            cmds.push(lua_move_to_workspace_id(&client.address, target_ws)?);
        }
        if !client.floating {
            cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
        }
        cmds.push(lua_resize_wh(&client.address, work_area.w, work_area.h)?);
        cmds.push(lua_move_xy(&client.address, work_area.x, work_area.y)?);

        self.backend.exec_batch(&cmds)?;

        if let Ok(mut shared) = self.state.lock() {
            let orig_ws = if client.workspace_id > 0 {
                client.workspace_id
            } else {
                saved_ws
                    .filter(|ws| *ws > 0)
                    .unwrap_or_else(|| find_restore_workspace(&monitors, client.monitor))
            };
            let entry = shared
                .restore_map
                .entry(client.address.clone())
                .or_insert(SavedWindowState {
                    workspace: orig_ws,
                    was_floating: client.floating,
                    was_pinned: client.pinned,
                    restore_rect: client.rect,
                    maximized: true,
                    snapped: false,
                    minimized: false,
                });
            entry.maximized = true;
            entry.snapped = false;
            entry.minimized = false;
        }
        Ok(())
    }

    fn op_snap(&self, address: &str, edge: SnapEdge) -> Result<(), String> {
        let (client, monitors) = self.fetch_client_and_monitors(address)?;
        let work_area = find_monitor_work_area(&monitors, client.monitor)
            .ok_or_else(|| "No active monitor available for snap".to_string())?;

        let zone = match edge {
            SnapEdge::Top => SnapZone::Full,
            SnapEdge::Left => SnapZone::Left,
            SnapEdge::Right => SnapZone::Right,
            SnapEdge::Bottom => SnapZone::Bottom,
            SnapEdge::TopLeft => SnapZone::TopLeft,
            SnapEdge::TopRight => SnapZone::TopRight,
            SnapEdge::BottomLeft => SnapZone::BottomLeft,
            SnapEdge::BottomRight => SnapZone::BottomRight,
        };
        let target = snap_rect(&work_area, zone);

        let saved_ws = self
            .state
            .lock()
            .ok()
            .and_then(|s| s.restore_map.get(&client.address).map(|r| r.workspace));

        let mut cmds = Vec::new();
        if client.is_minimized() {
            let target_ws = saved_ws
                .filter(|ws| *ws > 0)
                .unwrap_or_else(|| find_restore_workspace(&monitors, client.monitor));
            cmds.push(lua_move_to_workspace_id(&client.address, target_ws)?);
        }
        if !client.floating {
            cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
        }
        cmds.push(lua_resize_wh(&client.address, target.w, target.h)?);
        cmds.push(lua_move_xy(&client.address, target.x, target.y)?);

        self.backend.exec_batch(&cmds)?;

        if let Ok(mut shared) = self.state.lock() {
            let orig_ws = if client.workspace_id > 0 {
                client.workspace_id
            } else {
                saved_ws
                    .filter(|ws| *ws > 0)
                    .unwrap_or_else(|| find_restore_workspace(&monitors, client.monitor))
            };
            let entry = shared
                .restore_map
                .entry(client.address.clone())
                .or_insert(SavedWindowState {
                    workspace: orig_ws,
                    was_floating: client.floating,
                    was_pinned: client.pinned,
                    restore_rect: client.rect,
                    maximized: edge == SnapEdge::Top,
                    snapped: true,
                    minimized: false,
                });
            entry.maximized = edge == SnapEdge::Top;
            entry.snapped = true;
            entry.minimized = false;
        }
        Ok(())
    }

    /// Dwell-to-insert: tile `address` between tiled neighbors `before`
    /// and `after`. Proven sequence (live, 2026-12-11): focus `after`,
    /// dwindle `preselect` toward `before`, then settiled the dragged
    /// window — it splits `after`'s node and lands between the two.
    fn op_insert_between(
        &self,
        address: &str,
        before: &str,
        after: &str,
        vertical: bool,
    ) -> Result<(), String> {
        let addr = validate_address(address)?;
        let before_addr = validate_address(before)?;
        let after_addr = validate_address(after)?;
        let (_monitors_json, clients_json) = self.backend.query_clients_and_monitors()?;
        let raw_clients = parse_raw_clients(&clients_json);
        let find = |a: &str| {
            raw_clients
                .iter()
                .find(|c| c.mapped && c.address == a)
                .ok_or_else(|| format!("Window {a} not found"))
        };
        let dragged = find(&addr)?;
        let before_c = find(&before_addr)?;
        let after_c = find(&after_addr)?;
        if dragged.is_minimized() {
            return Err(format!("Cannot insert minimized window {}", dragged.address));
        }
        if before_c.floating || after_c.floating {
            return Err("InsertBetween neighbors must be tiled".to_string());
        }
        if before_c.workspace_id != after_c.workspace_id
            || dragged.workspace_id != after_c.workspace_id
        {
            return Err("InsertBetween windows must share a workspace".to_string());
        }

        let mut cmds = Vec::new();
        if !dragged.floating {
            // A tiled window must float first so settiled re-inserts it
            // at the preselected split instead of keeping its old node.
            cmds.push(lua_float(&dragged.address, ToggleAction::Enable)?);
        }
        cmds.push(lua_focus(&after_c.address)?);
        cmds.push(lua_layout_preselect(if vertical { "l" } else { "u" })?);
        cmds.push(lua_float(&dragged.address, ToggleAction::Disable)?);
        self.backend.exec_batch(&cmds)?;

        if let Ok(mut shared) = self.state.lock() {
            if let Some(entry) = shared.restore_map.get_mut(&dragged.address) {
                entry.maximized = false;
                entry.snapped = false;
                entry.minimized = false;
            }
        }
        Ok(())
    }

    fn op_restore(&self, address: &str) -> Result<(), String> {
        let (client, monitors) = self.fetch_client_and_monitors(address)?;
        let saved = self
            .state
            .lock()
            .ok()
            .and_then(|s| s.restore_map.get(&client.address).cloned());

        // Case 1: Restore from special:minimized
        if client.is_minimized() {
            let target_ws = saved
                .as_ref()
                .map(|s| s.workspace)
                .filter(|ws| *ws > 0)
                .unwrap_or_else(|| find_restore_workspace(&monitors, client.monitor));

            let mut cmds = vec![lua_move_to_workspace_id(&client.address, target_ws)?];
            if saved.as_ref().map(|s| s.was_pinned).unwrap_or(false) && client.floating {
                cmds.push(lua_pin(&client.address, ToggleAction::Enable)?);
            }
            let target_is_active = monitors
                .iter()
                .any(|m| m.active_workspace_id == Some(target_ws));
            if target_is_active {
                cmds.push(lua_focus(&client.address)?);
            }
            self.backend.exec_batch(&cmds)?;

            if let Ok(mut shared) = self.state.lock() {
                if let Some(entry) = shared.restore_map.get_mut(&client.address) {
                    entry.minimized = false;
                    if !entry.maximized && !entry.snapped {
                        shared.restore_map.remove(&client.address);
                    }
                }
            }
            return Ok(());
        }

        // Case 2: Unmaximize Hyprland native FSMODE_MAXIMIZED
        if client.is_hypr_maximized() {
            let cmd = lua_unmaximize_fullscreen(&client.address)?;
            self.backend.exec_command(&cmd)?;
            if let Ok(mut shared) = self.state.lock() {
                shared.restore_map.remove(&client.address);
            }
            return Ok(());
        }

        // Case 3: Restore from bridge Maximize / Snap
        if let Some(saved) = saved {
            let mut cmds = Vec::new();
            if saved.was_floating {
                if !client.floating {
                    cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
                }
                if saved.restore_rect.w > 0.0 && saved.restore_rect.h > 0.0 {
                    cmds.push(lua_resize_wh(
                        &client.address,
                        saved.restore_rect.w,
                        saved.restore_rect.h,
                    )?);
                    cmds.push(lua_move_xy(
                        &client.address,
                        saved.restore_rect.x,
                        saved.restore_rect.y,
                    )?);
                }
            } else if client.floating {
                if client.pinned {
                    cmds.push(lua_pin(&client.address, ToggleAction::Disable)?);
                }
                cmds.push(lua_float(&client.address, ToggleAction::Disable)?);
            }

            if !cmds.is_empty() {
                self.backend.exec_batch(&cmds)?;
            }

            if let Ok(mut shared) = self.state.lock() {
                shared.restore_map.remove(&client.address);
            }
        }

        Ok(())
    }

    fn op_move(&self, address: &str, x: f64, y: f64) -> Result<(), String> {
        let _ = validate_coord("x", x)?;
        let _ = validate_coord("y", y)?;
        let (client, monitors) = match self.cached_client(address) {
            Some(cached) if cached.0.floating && !cached.0.is_minimized() => cached,
            _ => self.fetch_client_and_monitors(address)?,
        };
        if client.is_minimized() {
            return Err(format!("Cannot move minimized window {}", client.address));
        }

        let mut cmds = Vec::new();
        if !client.floating {
            cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
        }
        cmds.push(lua_move_xy(&client.address, x, y)?);
        self.backend.exec_batch(&cmds)?;
        self.optimistic_rect(
            &client.address,
            ncom_core::Rect::new(x, y, client.rect.w, client.rect.h),
        );

        if let Ok(mut shared) = self.state.lock() {
            if !client.floating {
                let orig_ws = if client.workspace_id > 0 {
                    client.workspace_id
                } else {
                    find_restore_workspace(&monitors, client.monitor)
                };
                shared
                    .restore_map
                    .entry(client.address.clone())
                    .or_insert(SavedWindowState {
                        workspace: orig_ws,
                        was_floating: false,
                        was_pinned: client.pinned,
                        restore_rect: client.rect,
                        maximized: false,
                        snapped: false,
                        minimized: false,
                    });
            }
            if let Some(entry) = shared.restore_map.get_mut(&client.address) {
                entry.maximized = false;
                entry.snapped = false;
            }
        }
        Ok(())
    }

    fn op_resize(&self, address: &str, w: f64, h: f64) -> Result<(), String> {
        let _ = validate_size("w", w, SIZE_MIN_W)?;
        let _ = validate_size("h", h, SIZE_MIN_H)?;
        let (client, monitors) = match self.cached_client(address) {
            Some(cached) if cached.0.floating && !cached.0.is_minimized() => cached,
            _ => self.fetch_client_and_monitors(address)?,
        };
        if client.is_minimized() {
            return Err(format!("Cannot resize minimized window {}", client.address));
        }
        if client.is_true_fullscreen() {
            return Err(format!("Window {} is fullscreen and not resizable", client.address));
        }

        let mut cmds = Vec::new();
        if !client.floating {
            cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
        }
        cmds.push(lua_resize_wh(&client.address, w, h)?);
        // Hyprland resizes around the window center; anchor the top-left by
        // moving straight back so a resize never relocates the window.
        cmds.push(lua_move_xy(&client.address, client.rect.x, client.rect.y)?);
        self.backend.exec_batch(&cmds)?;
        self.optimistic_rect(
            &client.address,
            ncom_core::Rect::new(client.rect.x, client.rect.y, w, h),
        );

        if let Ok(mut shared) = self.state.lock() {
            if !client.floating {
                let orig_ws = if client.workspace_id > 0 {
                    client.workspace_id
                } else {
                    find_restore_workspace(&monitors, client.monitor)
                };
                shared
                    .restore_map
                    .entry(client.address.clone())
                    .or_insert(SavedWindowState {
                        workspace: orig_ws,
                        was_floating: false,
                        was_pinned: client.pinned,
                        restore_rect: client.rect,
                        maximized: false,
                        snapped: false,
                        minimized: false,
                    });
            }
            if let Some(entry) = shared.restore_map.get_mut(&client.address) {
                entry.maximized = false;
                entry.snapped = false;
            }
        }
        Ok(())
    }

    fn op_toggle_float(&self, address: &str) -> Result<(), String> {
        let (client, _monitors) = self.fetch_client_and_monitors(address)?;
        if client.is_minimized() {
            return Err(format!("Cannot toggle float on minimized window {}", client.address));
        }

        let mut cmds = Vec::new();
        if client.floating && client.pinned {
            cmds.push(lua_pin(&client.address, ToggleAction::Disable)?);
        }
        cmds.push(lua_float(&client.address, ToggleAction::Toggle)?);
        self.backend.exec_batch(&cmds)?;

        if client.floating {
            if let Ok(mut shared) = self.state.lock() {
                shared.restore_map.remove(&client.address);
            }
        }
        Ok(())
    }

    fn op_toggle_pin(&self, address: &str) -> Result<(), String> {
        let (client, monitors) = self.fetch_client_and_monitors(address)?;
        if client.is_minimized() {
            return Err(format!("Cannot pin minimized window {}", client.address));
        }

        let mut cmds = Vec::new();
        if client.pinned {
            cmds.push(lua_pin(&client.address, ToggleAction::Disable)?);
        } else {
            // Hyprland only pins floating windows; float first if currently tiled
            if !client.floating {
                cmds.push(lua_float(&client.address, ToggleAction::Enable)?);
                if let Ok(mut shared) = self.state.lock() {
                    let orig_ws = if client.workspace_id > 0 {
                        client.workspace_id
                    } else {
                        find_restore_workspace(&monitors, client.monitor)
                    };
                    shared
                        .restore_map
                        .entry(client.address.clone())
                        .or_insert(SavedWindowState {
                            workspace: orig_ws,
                            was_floating: false,
                            was_pinned: false,
                            restore_rect: client.rect,
                            maximized: false,
                            snapped: false,
                            minimized: false,
                        });
                }
            }
            cmds.push(lua_pin(&client.address, ToggleAction::Enable)?);
        }
        self.backend.exec_batch(&cmds)
    }

    fn op_set_glass(
        &self,
        enabled: Option<bool>,
        shadow: Option<bool>,
        refraction: Option<f64>,
        bulb: Option<f64>,
    ) -> Result<(), String> {
        if let Some(cmd) = lua_set_glass(enabled, shadow, refraction, bulb)? {
            self.backend.exec_command(&cmd)?;
        }
        Ok(())
    }

    /// Preserves prior public `ncom-core` IPC compatibility (`cmd` protocol).
    fn handle_legacy_request(&self, request: LegacyRequest) -> String {
        if matches!(&request, LegacyRequest::Hello | LegacyRequest::List) {
            let mut shared = match self.state.lock() {
                Ok(s) => s,
                Err(_) => return encode_legacy(LegacyResponse::err("Bridge state lock poisoned")),
            };
            return encode_legacy(shared.session.handle(request));
        }

        let Some(id) = legacy_window_id(&request) else {
            return encode_legacy(LegacyResponse::err(
                "This operation is not implemented by the Hyprland backend",
            ));
        };

        let address = {
            let shared = match self.state.lock() {
                Ok(s) => s,
                Err(_) => return encode_legacy(LegacyResponse::err("Bridge state lock poisoned")),
            };
            match shared
                .mappings
                .iter()
                .find(|(_, mapped_id)| **mapped_id == id)
                .map(|(addr, _)| addr.clone())
            {
                Some(addr) => addr,
                None => {
                    return encode_legacy(LegacyResponse::err(format!(
                        "No Hyprland window mapped to NCOM window {id}"
                    )))
                }
            }
        };

        let op_result = match &request {
            LegacyRequest::Focus { .. } => self.op_focus(&address),
            LegacyRequest::Close { .. } => self.op_close(&address),
            LegacyRequest::Minimize { .. } => self.op_minimize(&address),
            LegacyRequest::Maximize { .. } => self.op_maximize(&address),
            LegacyRequest::Restore { .. } => self.op_restore(&address),
            LegacyRequest::Snap { zone, .. } => {
                let edge = match zone {
                    SnapZone::Full => SnapEdge::Top,
                    SnapZone::Left => SnapEdge::Left,
                    SnapZone::Right => SnapEdge::Right,
                    SnapZone::Bottom => SnapEdge::Bottom,
                    SnapZone::TopLeft => SnapEdge::TopLeft,
                    SnapZone::TopRight => SnapEdge::TopRight,
                    SnapZone::BottomLeft => SnapEdge::BottomLeft,
                    SnapZone::BottomRight => SnapEdge::BottomRight,
                };
                self.op_snap(&address, edge)
            }
            LegacyRequest::Move { x, y, .. } => self.op_move(&address, *x, *y),
            LegacyRequest::Resize { w, h, .. } => self.op_resize(&address, *w, *h),
            _ => Err("This operation is not implemented by the Hyprland backend".into()),
        };

        if let Err(e) = op_result {
            return encode_legacy(LegacyResponse::err(format!("Hyprland operation failed: {e}")));
        }

        let mut shared = match self.state.lock() {
            Ok(s) => s,
            Err(_) => return encode_legacy(LegacyResponse::err("Bridge state lock poisoned")),
        };
        let resp = shared.session.handle(request);
        if resp.ok {
            if let Some(w) = shared.session.wm().window(id) {
                if w.state == WindowState::Normal {
                    shared.restore_map.remove(&address);
                }
            }
        }
        encode_legacy(resp)
    }
}

fn legacy_window_id(request: &LegacyRequest) -> Option<u32> {
    match request {
        LegacyRequest::Close { id }
        | LegacyRequest::Minimize { id }
        | LegacyRequest::Maximize { id }
        | LegacyRequest::Restore { id }
        | LegacyRequest::Focus { id }
        | LegacyRequest::Snap { id, .. }
        | LegacyRequest::Move { id, .. }
        | LegacyRequest::Resize { id, .. } => Some(*id),
        _ => None,
    }
}

fn encode_legacy(resp: LegacyResponse) -> String {
    serde_json::to_string(&resp)
        .unwrap_or_else(|e| encode_err(format!("Legacy response serialization failed: {e}")))
}

pub fn encode_err(msg: impl Into<String>) -> String {
    serde_json::to_string(&ErrorResponse::new(msg))
        .unwrap_or_else(|_| r#"{"ok":false,"error":"Internal serialization error"}"#.to_string())
}
