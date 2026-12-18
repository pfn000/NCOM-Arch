mod bridge;
mod hypr;
mod protocol;
mod server;
mod theme;

use crate::bridge::BridgeCore;
use crate::hypr::{discover_hypr_instance, parse_monitors, HyprBackend, Socket1Backend};
use crate::server::start_ipc_server;
use crate::theme::ThemeDetector;
use ncom_core::Desktop;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn is_relevant_event(kind: &str) -> bool {
    matches!(
        kind,
        "openwindow"
            | "closewindow"
            | "windowtitle"
            | "windowtitlev2"
            | "movewindow"
            | "movewindowv2"
            | "resizewindow"
            | "resizewindowv2"
            | "activewindow"
            | "activewindowv2"
            | "workspace"
            | "workspacev2"
            | "focusedmon"
            | "focusedmonv2"
            | "activespecial"
            | "activespecialv2"
            | "changefloatingmode"
            | "pin"
            | "fullscreen"
            | "monitoradded"
            | "monitoraddedv2"
            | "monitorremoved"
            | "monitorremovedv2"
            | "configreloaded"
    )
}

fn resolve_ipc_socket_path(runtime_dir: &str) -> PathBuf {
    if let Ok(override_path) = std::env::var("NCOM_BRIDGE_SOCKET") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    PathBuf::from(runtime_dir).join("ncom-hyprland.sock")
}

fn main() -> Result<(), String> {
    println!("====================================");
    println!("       NCOM HYPRLAND BRIDGE");
    println!("====================================");

    let runtime = std::env::var("XDG_RUNTIME_DIR")
        .map_err(|e| format!("XDG_RUNTIME_DIR not set: {e}"))?;
    let runtime_path = PathBuf::from(&runtime);
    let instance = discover_hypr_instance(&runtime_path)?;

    let backend = Arc::new(Socket1Backend::from_runtime(&runtime_path, &instance));

    // Read-only initial monitor discovery (never mutates live Hyprland settings)
    let snapshot = backend.query_snapshot()?;
    let monitors = parse_monitors(&snapshot.monitors);
    let primary = monitors
        .iter()
        .find(|m| m.focused)
        .or_else(|| monitors.first())
        .ok_or_else(|| "No active monitor found".to_string())?;

    if primary.info.rect.w <= 0.0 || primary.info.rect.h <= 0.0 {
        return Err("Invalid monitor dimensions".into());
    }

    let desktop = Desktop {
        width: primary.info.rect.w,
        height: primary.info.rect.h,
        top_bar: primary.reserved[1],
        dock: primary.reserved[3],
        margin: 0.0,
    };

    let core = Arc::new(BridgeCore::new(
        Arc::clone(&backend),
        desktop,
        ThemeDetector::default(),
    ));

    if let Err(e) = core.reconcile() {
        eprintln!("[INIT SYNC WARNING] {e}");
    }

    let ipc_path = resolve_ipc_socket_path(&runtime);
    let _server = start_ipc_server(ipc_path.clone(), Arc::clone(&core))?;

    let socket2_path = runtime_path
        .join("hypr")
        .join(&instance)
        .join(".socket2.sock");

    println!(
        "Monitor {}: {:.0}x{:.0} (work area: {:.0}x{:.0}+{:.0}+{:.0})",
        primary.info.name,
        primary.info.rect.w,
        primary.info.rect.h,
        primary.info.work_area.w,
        primary.info.work_area.h,
        primary.info.work_area.x,
        primary.info.work_area.y
    );
    println!("Event socket: {}", socket2_path.display());
    println!("IPC socket: {}", ipc_path.display());

    loop {
        match UnixStream::connect(&socket2_path) {
            Ok(stream) => {
                println!("[CONNECTED] Hyprland event stream");
                if let Err(e) = core.reconcile() {
                    eprintln!("[SYNC ERROR] {e}");
                }

                let reader = BufReader::new(stream);
                for line in reader.lines() {
                    match line {
                        Ok(event) => {
                            if let Some((kind, _)) = event.split_once(">>") {
                                if is_relevant_event(kind) {
                                    if let Err(e) = core.reconcile() {
                                        eprintln!("[SYNC ERROR] {e}");
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("[DISCONNECTED] {e}");
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("[CONNECT ERROR] {e}");
            }
        }

        thread::sleep(Duration::from_secs(2));
    }
}
