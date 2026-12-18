use crate::protocol::{
    GlassState, MonitorInfo, RectDto, WindowInfo, BLUR_ACRYLIC, DEFAULT_BULB, DEFAULT_REFRACTION,
};
use ncom_core::Rect;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAX_HYPR_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const SOCKET_IO_TIMEOUT: Duration = Duration::from_secs(2);

/// Hyprland `eFullscreenMode` bitmask values (`FullscreenTypes.hpp`).
pub const FSMODE_MAXIMIZED: i64 = 1;
pub const FSMODE_FULLSCREEN: i64 = 2;

#[derive(Clone, Debug)]
pub struct RawHyprSnapshot {
    pub monitors: Value,
    pub clients: Value,
    pub active_window: Value,
    pub blur_enabled: Option<Value>,
    pub blur_variant: Option<Value>,
    pub shadow_enabled: Option<Value>,
    pub acrylic_refraction: Option<Value>,
    pub acrylic_bulb: Option<Value>,
}

pub trait HyprBackend: Send + Sync {
    fn query_snapshot(&self) -> Result<RawHyprSnapshot, String>;
    fn query_clients_and_monitors(&self) -> Result<(Value, Value), String>;
    fn exec_command(&self, cmd: &str) -> Result<(), String>;
    fn exec_batch(&self, cmds: &[String]) -> Result<(), String> {
        for cmd in cmds {
            self.exec_command(cmd)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Socket1Backend {
    socket_path: PathBuf,
}

impl Socket1Backend {
    pub fn new(socket_path: PathBuf) -> Self {
        Self { socket_path }
    }

    pub fn from_runtime(runtime_dir: &Path, instance: &str) -> Self {
        Self::new(
            runtime_dir
                .join("hypr")
                .join(instance)
                .join(".socket.sock"),
        )
    }

    fn send_raw(&self, payload: &str) -> Result<String, String> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .map_err(|e| format!("Hyprland socket1 connect ({}): {e}", self.socket_path.display()))?;
        let _ = stream.set_read_timeout(Some(SOCKET_IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(SOCKET_IO_TIMEOUT));

        stream
            .write_all(payload.as_bytes())
            .map_err(|e| format!("Hyprland socket1 write: {e}"))?;

        let mut buf = Vec::with_capacity(4096);
        let mut limited = stream.take((MAX_HYPR_RESPONSE_BYTES + 1) as u64);
        limited
            .read_to_end(&mut buf)
            .map_err(|e| format!("Hyprland socket1 read: {e}"))?;

        if buf.len() > MAX_HYPR_RESPONSE_BYTES {
            return Err("Hyprland socket1 response exceeded safety limit".into());
        }

        String::from_utf8(buf).map_err(|e| format!("Hyprland socket1 UTF-8: {e}"))
    }

    fn query_json(&self, command: &str) -> Result<Value, String> {
        let raw = self.send_raw(command)?;
        serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON from `{command}`: {e}"))
    }
}

impl HyprBackend for Socket1Backend {
    fn query_snapshot(&self) -> Result<RawHyprSnapshot, String> {
        const BATCH: &str = "[[BATCH]]j/monitors;j/clients;j/activewindow;j/getoption decoration:blur:enabled;j/getoption decoration:blur:variant;j/getoption decoration:shadow:enabled;j/getoption decoration:blur:acrylic:refraction;j/getoption decoration:blur:acrylic:bulb";

        if let Ok(raw) = self.send_raw(BATCH) {
            let parts: Vec<&str> = raw.split("\n\n\n").collect();
            if parts.len() == 8 {
                if let (Ok(monitors), Ok(clients), Ok(active_window)) = (
                    serde_json::from_str::<Value>(parts[0]),
                    serde_json::from_str::<Value>(parts[1]),
                    serde_json::from_str::<Value>(parts[2]),
                ) {
                    return Ok(RawHyprSnapshot {
                        monitors,
                        clients,
                        active_window,
                        blur_enabled: serde_json::from_str(parts[3]).ok(),
                        blur_variant: serde_json::from_str(parts[4]).ok(),
                        shadow_enabled: serde_json::from_str(parts[5]).ok(),
                        acrylic_refraction: serde_json::from_str(parts[6]).ok(),
                        acrylic_bulb: serde_json::from_str(parts[7]).ok(),
                    });
                }
            }
        }

        // Fallback to individual queries if batch delimiter ever splits unexpectedly
        let monitors = self.query_json("j/monitors")?;
        let clients = self.query_json("j/clients")?;
        let active_window = self.query_json("j/activewindow").unwrap_or(Value::Null);
        let blur_enabled = self.query_json("j/getoption decoration:blur:enabled").ok();
        let blur_variant = self.query_json("j/getoption decoration:blur:variant").ok();
        let shadow_enabled = self.query_json("j/getoption decoration:shadow:enabled").ok();
        let acrylic_refraction = self
            .query_json("j/getoption decoration:blur:acrylic:refraction")
            .ok();
        let acrylic_bulb = self
            .query_json("j/getoption decoration:blur:acrylic:bulb")
            .ok();

        Ok(RawHyprSnapshot {
            monitors,
            clients,
            active_window,
            blur_enabled,
            blur_variant,
            shadow_enabled,
            acrylic_refraction,
            acrylic_bulb,
        })
    }

    fn query_clients_and_monitors(&self) -> Result<(Value, Value), String> {
        const BATCH: &str = "[[BATCH]]j/monitors;j/clients";
        if let Ok(raw) = self.send_raw(BATCH) {
            let parts: Vec<&str> = raw.split("\n\n\n").collect();
            if parts.len() == 2 {
                if let (Ok(monitors), Ok(clients)) = (
                    serde_json::from_str::<Value>(parts[0]),
                    serde_json::from_str::<Value>(parts[1]),
                ) {
                    return Ok((monitors, clients));
                }
            }
        }
        Ok((self.query_json("j/monitors")?, self.query_json("j/clients")?))
    }

    fn exec_command(&self, cmd: &str) -> Result<(), String> {
        let reply = self.send_raw(cmd)?;
        let trimmed = reply.trim();
        if trimmed == "ok" {
            Ok(())
        } else {
            Err(format!("Hyprland rejected command: {trimmed}"))
        }
    }

    fn exec_batch(&self, cmds: &[String]) -> Result<(), String> {
        if cmds.is_empty() {
            return Ok(());
        }
        if cmds.len() == 1 {
            return self.exec_command(&cmds[0]);
        }
        if cmds.iter().any(|c| c.contains(';')) {
            for cmd in cmds {
                self.exec_command(cmd)?;
            }
            return Ok(());
        }
        let payload = format!("[[BATCH]]{}", cmds.join(";"));
        let reply = self.send_raw(&payload)?;
        for part in reply.split("\n\n\n") {
            let trimmed = part.trim();
            if trimmed != "ok" {
                return Err(format!("Hyprland batch step failed: {trimmed}"));
            }
        }
        Ok(())
    }
}

/// Discovers an active Hyprland instance signature: prefers `HYPRLAND_INSTANCE_SIGNATURE`
/// if its `.socket.sock` exists, otherwise picks the most recently modified instance dir
/// under `$XDG_RUNTIME_DIR/hypr/`.
pub fn discover_hypr_instance(runtime_dir: &Path) -> Result<String, String> {
    let hypr_dir = runtime_dir.join("hypr");
    if let Ok(sig) = std::env::var("HYPRLAND_INSTANCE_SIGNATURE") {
        let sig = sig.trim().to_string();
        if !sig.is_empty() && hypr_dir.join(&sig).join(".socket.sock").exists() {
            return Ok(sig);
        }
    }

    let entries = std::fs::read_dir(&hypr_dir)
        .map_err(|e| format!("Cannot read {}: {e}", hypr_dir.display()))?;

    let mut candidates: Vec<(std::time::SystemTime, String)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && path.join(".socket.sock").exists() {
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            if let Some(name) = entry.file_name().to_str() {
                candidates.push((mtime, name.to_string()));
            }
        }
    }

    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates
        .into_iter()
        .next()
        .map(|(_, sig)| sig)
        .ok_or_else(|| format!("No active Hyprland instance socket under {}", hypr_dir.display()))
}

#[derive(Clone, Debug)]
pub struct ParsedMonitor {
    pub info: MonitorInfo,
    pub focused: bool,
    pub active_workspace_id: Option<i64>,
    pub special_workspace_id: Option<i64>,
    pub special_workspace_name: String,
    pub reserved: [f64; 4],
}

#[derive(Clone, Debug)]
pub struct RawClient {
    pub address: String,
    pub mapped: bool,
    pub hidden: bool,
    pub visible: Option<bool>,
    pub title: String,
    pub app: String,
    pub rect: Rect,
    pub monitor: i64,
    pub workspace_id: i64,
    pub workspace_name: String,
    pub floating: bool,
    pub pinned: bool,
    pub fullscreen_mode: i64,
    pub focus_history_id: i64,
}

impl RawClient {
    pub fn is_minimized(&self) -> bool {
        self.mapped && self.workspace_name == "special:minimized"
    }

    pub fn is_true_fullscreen(&self) -> bool {
        (self.fullscreen_mode & FSMODE_FULLSCREEN) != 0
    }

    pub fn is_hypr_maximized(&self) -> bool {
        self.fullscreen_mode == FSMODE_MAXIMIZED
    }
}

#[derive(Clone, Debug)]
pub struct SavedWindowState {
    pub workspace: i64,
    pub was_floating: bool,
    pub was_pinned: bool,
    pub restore_rect: Rect,
    pub maximized: bool,
    pub snapped: bool,
    pub minimized: bool,
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

fn pair(v: Option<&Value>) -> (f64, f64) {
    match v.and_then(Value::as_array) {
        Some(arr) if arr.len() >= 2 => (num(arr.first()), num(arr.get(1))),
        _ => (0.0, 0.0),
    }
}

fn quad(v: Option<&Value>) -> [f64; 4] {
    match v.and_then(Value::as_array) {
        Some(arr) if arr.len() >= 4 => [
            num(arr.first()),
            num(arr.get(1)),
            num(arr.get(2)),
            num(arr.get(3)),
        ],
        _ => [0.0, 0.0, 0.0, 0.0],
    }
}

/// Parses `j/monitors` into logical-coordinate `ParsedMonitor` entries,
/// applying scale, rotation transform (odd transforms swap W/H), and
/// `reserved = [left, top, right, bottom]` insets so `work_area` never
/// overlaps Noctalia's bar or dock.
pub fn parse_monitors(monitors_json: &Value) -> Vec<ParsedMonitor> {
    let Some(arr) = monitors_json.as_array() else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for m in arr {
        if m.get("disabled").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let id = m.get("id").and_then(Value::as_i64).unwrap_or(0);
        let name = m
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();

        let x = num(m.get("x"));
        let y = num(m.get("y"));
        let raw_w = num(m.get("width"));
        let raw_h = num(m.get("height"));
        let scale = {
            let s = num(m.get("scale"));
            if s.is_finite() && s > 0.0 {
                s
            } else {
                1.0
            }
        };
        let transform = m.get("transform").and_then(Value::as_i64).unwrap_or(0);
        let (oriented_w, oriented_h) = if transform.rem_euclid(2) == 1 {
            (raw_h, raw_w)
        } else {
            (raw_w, raw_h)
        };
        let logical_w = (oriented_w / scale).round();
        let logical_h = (oriented_h / scale).round();

        let reserved = quad(m.get("reserved"));
        let [left, top, right, bottom] = reserved;
        let work_x = x + left;
        let work_y = y + top;
        let work_w = (logical_w - left - right).max(0.0);
        let work_h = (logical_h - top - bottom).max(0.0);

        let focused = m.get("focused").and_then(Value::as_bool).unwrap_or(false);
        let active_workspace_id = m
            .get("activeWorkspace")
            .and_then(|ws| ws.get("id"))
            .and_then(Value::as_i64);
        let special_workspace_name = m
            .get("specialWorkspace")
            .and_then(|ws| ws.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let special_workspace_id = m
            .get("specialWorkspace")
            .and_then(|ws| ws.get("id"))
            .and_then(Value::as_i64);

        out.push(ParsedMonitor {
            info: MonitorInfo {
                id,
                name,
                rect: RectDto {
                    x,
                    y,
                    w: logical_w,
                    h: logical_h,
                },
                work_area: RectDto {
                    x: work_x,
                    y: work_y,
                    w: work_w,
                    h: work_h,
                },
            },
            focused,
            active_workspace_id,
            special_workspace_id,
            special_workspace_name,
            reserved,
        });
    }
    out
}

pub fn parse_raw_clients(clients_json: &Value) -> Vec<RawClient> {
    let Some(arr) = clients_json.as_array() else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(arr.len());
    for c in arr {
        let Some(address) = c.get("address").and_then(Value::as_str) else {
            continue;
        };
        if address.is_empty() {
            continue;
        }

        let mapped = c.get("mapped").and_then(Value::as_bool).unwrap_or(false);
        let hidden = c.get("hidden").and_then(Value::as_bool).unwrap_or(false);
        let visible = c.get("visible").and_then(Value::as_bool);

        let title = c
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| c.get("initialTitle").and_then(Value::as_str))
            .unwrap_or("Untitled")
            .to_string();

        let app = c
            .get("class")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| c.get("initialClass").and_then(Value::as_str))
            .unwrap_or("unknown")
            .to_string();

        let (x, y) = pair(c.get("at"));
        let (w, h) = pair(c.get("size"));
        let monitor = c.get("monitor").and_then(Value::as_i64).unwrap_or(0);
        let workspace_id = c
            .get("workspace")
            .and_then(|ws| ws.get("id"))
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let workspace_name = c
            .get("workspace")
            .and_then(|ws| ws.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        let floating = c.get("floating").and_then(Value::as_bool).unwrap_or(false);
        let pinned = c.get("pinned").and_then(Value::as_bool).unwrap_or(false);
        let fullscreen_mode = c.get("fullscreen").and_then(Value::as_i64).unwrap_or(0);
        let focus_history_id = c
            .get("focusHistoryID")
            .and_then(Value::as_i64)
            .unwrap_or(i64::MAX);

        out.push(RawClient {
            address: address.to_string(),
            mapped,
            hidden,
            visible,
            title,
            app,
            rect: Rect::new(x, y, w, h),
            monitor,
            workspace_id,
            workspace_name,
            floating,
            pinned,
            fullscreen_mode,
            focus_history_id,
        });
    }
    out
}

pub fn active_window_address(active_json: &Value) -> Option<String> {
    active_json
        .get("address")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && *s != "0x0")
        .map(str::to_string)
}

/// Checks whether a non-minimized mapped window is visible on an active monitor workspace.
fn is_on_active_workspace(client: &RawClient, monitors: &[ParsedMonitor]) -> bool {
    if monitors.is_empty() {
        return client.workspace_id > 0;
    }

    if let Some(mon) = monitors.iter().find(|m| m.info.id == client.monitor) {
        if client.pinned {
            return true;
        }
        if mon.active_workspace_id == Some(client.workspace_id) {
            return true;
        }
        if !mon.special_workspace_name.is_empty()
            && mon.special_workspace_name != "special:minimized"
            && mon.special_workspace_id == Some(client.workspace_id)
        {
            return true;
        }
        return false;
    }

    // Fallback if client's monitor ID didn't match any enabled monitor
    if client.pinned {
        return true;
    }
    monitors.iter().any(|mon| {
        mon.active_workspace_id == Some(client.workspace_id)
            || (!mon.special_workspace_name.is_empty()
                && mon.special_workspace_name != "special:minimized"
                && mon.special_workspace_id == Some(client.workspace_id))
    })
}

/// Separates raw Hyprland clients into `(visible_windows, minimized_windows)`,
/// filtering out unmapped, hidden, off-workspace, and zero-area surfaces.
pub fn classify_clients(
    raw_clients: &[RawClient],
    active_addr: Option<&str>,
    monitors: &[ParsedMonitor],
    saved_states: &HashMap<String, SavedWindowState>,
) -> (Vec<WindowInfo>, Vec<WindowInfo>) {
    let mut visible_entries: Vec<(bool, i64, WindowInfo)> = Vec::new();
    let mut minimized: Vec<WindowInfo> = Vec::new();

    for c in raw_clients {
        if !c.mapped {
            continue;
        }
        // Servoshell is a child window of the NCOM Browser chrome: the
        // overlay controls attach to the chrome only, never the child
        // (duplicate controls defect, Saidie 2026-12-12).
        if c.app == "org.servo.Servo" {
            continue;
        }
        // Phone shell has its own nav + home-indicator pill; desktop
        // overlay gestures on it steal the pill swipe and close the
        // shell (Saidie 2026-12-12 pill test).
        if c.app == "ncom-phone-kt" {
            continue;
        }

        let saved = saved_states.get(&c.address);

        if c.is_minimized() {
            let display_ws = saved
                .map(|s| s.workspace)
                .filter(|ws| *ws > 0)
                .unwrap_or(c.workspace_id);
            let display_rect = if c.rect.w > 0.0 && c.rect.h > 0.0 {
                c.rect
            } else if let Some(s) = saved {
                s.restore_rect
            } else {
                c.rect
            };
            let fullscreen = c.is_true_fullscreen();
            let maximized = c.is_hypr_maximized()
                || saved.map(|s| s.maximized).unwrap_or(false);
            minimized.push(WindowInfo {
                address: c.address.clone(),
                title: c.title.clone(),
                app: c.app.clone(),
                rect: display_rect.into(),
                monitor: c.monitor,
                workspace: display_ws,
                focused: false,
                floating: c.floating,
                pinned: c.pinned || saved.map(|s| s.was_pinned).unwrap_or(false),
                resizable: !fullscreen,
                fullscreen,
                maximized,
            });
            continue;
        }

        // Strict visibility & active-workspace filtering
        if c.hidden || c.visible == Some(false) {
            continue;
        }
        if c.rect.w <= 0.0 || c.rect.h <= 0.0 {
            continue;
        }
        if !is_on_active_workspace(c, monitors) {
            continue;
        }

        let focused = active_addr == Some(c.address.as_str());
        let fullscreen = c.is_true_fullscreen();
        let maximized = c.is_hypr_maximized()
            || saved
                .map(|s| s.maximized && !s.minimized)
                .unwrap_or(false);

        let info = WindowInfo {
            address: c.address.clone(),
            title: c.title.clone(),
            app: c.app.clone(),
            rect: c.rect.into(),
            monitor: c.monitor,
            workspace: c.workspace_id,
            focused,
            floating: c.floating,
            pinned: c.pinned,
            resizable: !fullscreen,
            fullscreen,
            maximized,
        };
        visible_entries.push((c.floating, c.focus_history_id, info));
    }

    // Deterministic painter's order (back-to-front): tiled before floating,
    // older focus history before newer, focused on top.
    visible_entries.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.focused.cmp(&b.2.focused))
            .then_with(|| a.2.address.cmp(&b.2.address))
    });

    let visible = visible_entries.into_iter().map(|(_, _, w)| w).collect();
    (visible, minimized)
}

pub fn parse_glass(snapshot: &RawHyprSnapshot) -> GlassState {
    let blur_enabled = snapshot
        .blur_enabled
        .as_ref()
        .and_then(|v| v.get("bool").and_then(Value::as_bool).or_else(|| v.get("int").and_then(Value::as_i64).map(|i| i != 0)))
        .unwrap_or(true);
    let blur_variant = snapshot
        .blur_variant
        .as_ref()
        .and_then(|v| v.get("int").and_then(Value::as_i64))
        .unwrap_or(0);
    let shadow = snapshot
        .shadow_enabled
        .as_ref()
        .and_then(|v| v.get("bool").and_then(Value::as_bool).or_else(|| v.get("int").and_then(Value::as_i64).map(|i| i != 0)))
        .unwrap_or(true);
    let refraction = snapshot
        .acrylic_refraction
        .as_ref()
        .and_then(|v| v.get("float").and_then(Value::as_f64))
        .filter(|v| v.is_finite())
        .unwrap_or(DEFAULT_REFRACTION);
    let bulb = snapshot
        .acrylic_bulb
        .as_ref()
        .and_then(|v| v.get("float").and_then(Value::as_f64))
        .filter(|v| v.is_finite())
        .unwrap_or(DEFAULT_BULB);

    GlassState {
        enabled: blur_enabled && blur_variant == BLUR_ACRYLIC,
        shadow,
        refraction,
        bulb,
    }
}

pub fn find_monitor_work_area(monitors: &[ParsedMonitor], monitor_id: i64) -> Option<Rect> {
    monitors
        .iter()
        .find(|m| m.info.id == monitor_id)
        .or_else(|| monitors.iter().find(|m| m.focused))
        .or_else(|| monitors.first())
        .map(|m| m.info.work_area.into())
}

pub fn find_restore_workspace(monitors: &[ParsedMonitor], monitor_id: i64) -> i64 {
    monitors
        .iter()
        .find(|m| m.info.id == monitor_id)
        .and_then(|m| m.active_workspace_id)
        .filter(|ws| *ws > 0)
        .or_else(|| {
            monitors
                .iter()
                .find(|m| m.focused)
                .and_then(|m| m.active_workspace_id)
                .filter(|ws| *ws > 0)
        })
        .or_else(|| {
            monitors
                .first()
                .and_then(|m| m.active_workspace_id)
                .filter(|ws| *ws > 0)
        })
        .unwrap_or(1)
}
