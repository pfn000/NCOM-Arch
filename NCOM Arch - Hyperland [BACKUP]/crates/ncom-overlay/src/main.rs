//! `ncom-overlay`: native Wayland `wlr-layer-shell` dynamic Liquid Glass overlay for NCOM Arch.

mod bridge;
mod controller;
mod protocol;
mod render;
mod scroll_inject;
mod text;
mod theme;
mod wayland;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_signal(_sig: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::Relaxed);
}

fn install_signal_handlers() {
    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, handle_signal as *const () as libc::sighandler_t);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("ncom-overlay {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "ncom-overlay {} — Native Wayland Liquid Glass overlay for NCOM Arch\n\
             \n\
             ENV:\n\
               NCOM_BRIDGE_SOCKET   Path to ncom-hyprland Unix socket (default: $XDG_RUNTIME_DIR/ncom-hyprland.sock)\n\
               WAYLAND_DISPLAY      Wayland compositor socket",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    install_signal_handlers();

    let sock = bridge::default_socket_path();
    let bridge_handle = bridge::BridgeHandle::spawn(sock);

    // Bridge atomic signal flag into run loop.
    let stop = Arc::new(AtomicBool::new(false));
    let stop_poller = Arc::clone(&stop);
    let _watcher = std::thread::Builder::new()
        .name("ncom-signal-watch".into())
        .spawn(move || {
            while !SHUTDOWN_REQUESTED.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
            stop_poller.store(true, Ordering::Relaxed);
        });

    if let Err(err) = wayland::run(bridge_handle, stop) {
        eprintln!("ncom-overlay: {err}");
        std::process::exit(1);
    }
}
