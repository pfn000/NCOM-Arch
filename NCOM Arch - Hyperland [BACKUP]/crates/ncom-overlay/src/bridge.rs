//! Non-blocking Unix socket bridge client for `ncom-hyprland`.
//!
//! Runs all socket I/O on a dedicated background thread so transient socket
//! failures or bridge restarts NEVER block the Wayland event loop or compositor.
//! Coalesces rapid `Move` / `Resize` drag updates so pointer tracking stays smooth.

use crate::protocol::{ActionResponse, BridgeRequest, BridgeState, StateResponse};
use std::io::{BufRead, BufReader, Write};
use std::os::fd::RawFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const IO_TIMEOUT: Duration = Duration::from_millis(250);
const POLL_INTERVAL_CONNECTED: Duration = Duration::from_millis(6);
const POLL_BACKOFF_MAX: Duration = Duration::from_millis(1500);

pub fn default_socket_path() -> PathBuf {
    if let Ok(over) = std::env::var("NCOM_BRIDGE_SOCKET") {
        if !over.trim().is_empty() {
            return PathBuf::from(over);
        }
    }
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(runtime).join("ncom-hyprland.sock")
}

/// Send one newline-delimited JSON request to the bridge and read one JSON line (or EOF).
pub fn send_request_raw(socket_path: &Path, req: &BridgeRequest) -> Result<String, String> {
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| format!("connect {}: {e}", socket_path.display()))?;
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));

    let mut line = serde_json::to_string(req).map_err(|e| format!("serialize: {e}"))?;
    line.push('\n');
    stream
        .write_all(line.as_bytes())
        .map_err(|e| format!("write: {e}"))?;
    let _ = stream.flush();

    let mut reader = BufReader::new(stream);
    let mut resp = String::new();
    let n = reader
        .read_line(&mut resp)
        .map_err(|e| format!("read: {e}"))?;
    if n == 0 {
        return Err("empty response (EOF)".into());
    }
    Ok(resp)
}

pub fn fetch_state(socket_path: &Path) -> Result<BridgeState, String> {
    let raw = send_request_raw(socket_path, &BridgeRequest::GetState)?;
    let parsed: StateResponse =
        serde_json::from_str(raw.trim()).map_err(|e| format!("parse state: {e}"))?;
    parsed.into_result()
}

pub fn send_action(socket_path: &Path, req: &BridgeRequest) -> Result<(), String> {
    let raw = send_request_raw(socket_path, req)?;
    let parsed: ActionResponse =
        serde_json::from_str(raw.trim()).map_err(|e| format!("parse action: {e}"))?;
    if parsed.ok {
        Ok(())
    } else {
        Err(parsed.error.unwrap_or_else(|| "action returned ok=false".into()))
    }
}

#[derive(Clone, Debug)]
pub struct SharedBridgeSnapshot {
    pub state: BridgeState,
    pub connected: bool,
    pub version: u64,
    pub last_error: Option<String>,
}

impl Default for SharedBridgeSnapshot {
    fn default() -> Self {
        Self {
            state: BridgeState::default(),
            connected: false,
            version: 0,
            last_error: None,
        }
    }
}

pub struct BridgeHandle {
    tx: mpsc::Sender<BridgeRequest>,
    shared: Arc<Mutex<SharedBridgeSnapshot>>,
    shutdown: Arc<AtomicBool>,
    wake_read_fd: RawFd,
    wake_write_fd: RawFd,
    thread: Option<JoinHandle<()>>,
}

impl BridgeHandle {
    pub fn spawn(socket_path: PathBuf) -> Self {
        let (wake_read_fd, wake_write_fd) = make_nonblocking_pipe();
        let (tx, rx) = mpsc::channel::<BridgeRequest>();
        let shared = Arc::new(Mutex::new(SharedBridgeSnapshot::default()));
        let shutdown = Arc::new(AtomicBool::new(false));

        let t_shared = Arc::clone(&shared);
        let t_shutdown = Arc::clone(&shutdown);
        let handle = thread::Builder::new()
            .name("ncom-bridge-io".into())
            .spawn(move || {
                bridge_worker_loop(socket_path, rx, t_shared, t_shutdown, wake_write_fd);
            })
            .expect("spawn bridge worker thread");

        Self {
            tx,
            shared,
            shutdown,
            wake_read_fd,
            wake_write_fd,
            thread: Some(handle),
        }
    }

    pub fn wake_fd(&self) -> RawFd {
        self.wake_read_fd
    }

    pub fn drain_wakeup(&self) {
        let mut buf = [0u8; 64];
        loop {
            let n = unsafe {
                libc::read(
                    self.wake_read_fd,
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len(),
                )
            };
            if n <= 0 {
                break;
            }
        }
    }

    pub fn send(&self, req: BridgeRequest) {
        let _ = self.tx.send(req);
    }

    pub fn snapshot(&self) -> SharedBridgeSnapshot {
        self.shared.lock().unwrap().clone()
    }
}

impl Drop for BridgeHandle {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = self.tx.send(BridgeRequest::GetState);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
        unsafe {
            libc::close(self.wake_read_fd);
            libc::close(self.wake_write_fd);
        }
    }
}

fn bridge_worker_loop(
    socket_path: PathBuf,
    rx: mpsc::Receiver<BridgeRequest>,
    shared: Arc<Mutex<SharedBridgeSnapshot>>,
    shutdown: Arc<AtomicBool>,
    wake_write_fd: RawFd,
) {
    let mut backoff = POLL_INTERVAL_CONNECTED;
    let mut next_poll = Instant::now();

    while !shutdown.load(Ordering::Relaxed) {
        let now = Instant::now();
        let wait = next_poll.saturating_duration_since(now);
        let mut pending: Vec<BridgeRequest> = Vec::new();

        match rx.recv_timeout(wait) {
            Ok(req) => {
                pending.push(req);
                while let Ok(more) = rx.try_recv() {
                    pending.push(more);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        if shutdown.load(Ordering::Relaxed) {
            break;
        }

        // Coalesce consecutive Move/Resize for the same window so dragging never lags.
        let coalesced = coalesce_requests(pending);
        let mut need_immediate_poll = false;
        let mut had_action = false;

        for req in coalesced {
            if matches!(req, BridgeRequest::GetState) {
                need_immediate_poll = true;
                continue;
            }
            had_action = true;
            if let Err(err) = send_action(&socket_path, &req) {
                let mut guard = shared.lock().unwrap();
                guard.last_error = Some(err);
            } else {
                need_immediate_poll = true;
            }
        }

        if need_immediate_poll || Instant::now() >= next_poll {
            match fetch_state(&socket_path) {
                Ok(new_state) => {
                    backoff = POLL_INTERVAL_CONNECTED;
                    let changed = {
                        let mut guard = shared.lock().unwrap();
                        let diff = !guard.connected || guard.state != new_state;
                        guard.connected = true;
                        guard.last_error = None;
                        if diff {
                            guard.state = new_state;
                            guard.version = guard.version.wrapping_add(1);
                        }
                        diff
                    };
                    if changed || had_action {
                        notify_pipe(wake_write_fd);
                    }
                    next_poll = Instant::now() + POLL_INTERVAL_CONNECTED;
                }
                Err(err) => {
                    let changed = {
                        let mut guard = shared.lock().unwrap();
                        let was_conn = guard.connected;
                        guard.connected = false;
                        guard.last_error = Some(err);
                        if was_conn {
                            guard.state.windows.clear();
                            guard.state.minimized.clear();
                            guard.version = guard.version.wrapping_add(1);
                        }
                        was_conn
                    };
                    if changed {
                        notify_pipe(wake_write_fd);
                    }
                    backoff = (backoff * 2).min(POLL_BACKOFF_MAX);
                    next_poll = Instant::now() + backoff;
                }
            }
        }
    }
}

fn coalesce_requests(reqs: Vec<BridgeRequest>) -> Vec<BridgeRequest> {
    let mut out: Vec<BridgeRequest> = Vec::with_capacity(reqs.len());
    for req in reqs {
        let replace_last = match (out.last(), &req) {
            (
                Some(BridgeRequest::Move { address: a1, .. }),
                BridgeRequest::Move { address: a2, .. },
            ) if a1 == a2 => true,
            (
                Some(BridgeRequest::Resize { address: a1, .. }),
                BridgeRequest::Resize { address: a2, .. },
            ) if a1 == a2 => true,
            (Some(BridgeRequest::GetState), BridgeRequest::GetState) => true,
            _ => false,
        };
        if replace_last {
            *out.last_mut().unwrap() = req;
        } else {
            out.push(req);
        }
    }
    out
}

fn make_nonblocking_pipe() -> (RawFd, RawFd) {
    let mut fds = [0 as RawFd; 2];
    let rc = unsafe { libc::pipe(fds.as_mut_ptr()) };
    assert_eq!(rc, 0, "pipe() failed");
    for fd in fds {
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
            let cflags = libc::fcntl(fd, libc::F_GETFD);
            libc::fcntl(fd, libc::F_SETFD, cflags | libc::FD_CLOEXEC);
        }
    }
    (fds[0], fds[1])
}

fn notify_pipe(fd: RawFd) {
    let byte = [1u8; 1];
    let _ = unsafe { libc::write(fd, byte.as_ptr() as *const libc::c_void, 1) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn coalesces_rapid_moves_and_resizes() {
        let list = vec![
            BridgeRequest::Move { address: "0x1".into(), x: 10.0, y: 10.0 },
            BridgeRequest::Move { address: "0x1".into(), x: 20.0, y: 20.0 },
            BridgeRequest::Resize { address: "0x1".into(), w: 400.0, h: 300.0 },
            BridgeRequest::Resize { address: "0x1".into(), w: 450.0, h: 320.0 },
            BridgeRequest::Close { address: "0x1".into() },
        ];
        let c = coalesce_requests(list);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0], BridgeRequest::Move { address: "0x1".into(), x: 20.0, y: 20.0 });
        assert_eq!(c[1], BridgeRequest::Resize { address: "0x1".into(), w: 450.0, h: 320.0 });
        assert_eq!(c[2], BridgeRequest::Close { address: "0x1".into() });
    }

    #[test]
    fn talks_to_isolated_fake_bridge_socket() {
        let dir = std::env::temp_dir().join(format!("ncom-overlay-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let sock = dir.join("fake-bridge.sock");
        let _ = std::fs::remove_file(&sock);

        let listener = UnixListener::bind(&sock).unwrap();
        let received = Arc::new(Mutex::new(Vec::<String>::new()));
        let rec_clone = Arc::clone(&received);

        let server = thread::spawn(move || {
            for stream in listener.incoming().take(3) {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let trimmed = line.trim().to_string();
                rec_clone.lock().unwrap().push(trimmed.clone());
                let reply = if trimmed.contains("GetState") {
                    r#"{"ok":true,"windows":[{"address":"0x42","title":"Terminal","app":"kitty","rect":{"x":100,"y":60,"w":800,"h":500},"monitor":0,"workspace":1,"focused":true,"floating":true,"pinned":false,"resizable":true,"fullscreen":false,"maximized":false}],"minimized":[],"monitors":[{"id":0,"name":"eDP-1","rect":{"x":0,"y":0,"w":1366,"h":768},"work_area":{"x":0,"y":34,"w":1366,"h":658}}],"theme":"dark","glass":{"enabled":true,"shadow":true,"refraction":0.6,"bulb":0.25}}"#
                } else {
                    r#"{"ok":true}"#
                };
                let _ = writeln!(stream, "{reply}");
            }
        });

        let st = fetch_state(&sock).unwrap();
        assert_eq!(st.windows.len(), 1);
        assert_eq!(st.windows[0].address, "0x42");

        send_action(&sock, &BridgeRequest::Minimize { address: "0x42".into() }).unwrap();
        send_action(
            &sock,
            &BridgeRequest::SetGlass {
                enabled: Some(true),
                shadow: Some(true),
                refraction: Some(0.7),
                bulb: Some(0.3),
            },
        )
        .unwrap();

        server.join().unwrap();
        let log = received.lock().unwrap();
        assert_eq!(log.len(), 3);
        assert!(log[0].contains("GetState"));
        assert!(log[1].contains("Minimize"));
        assert!(log[2].contains("SetGlass"));

        let _ = std::fs::remove_file(&sock);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn missing_socket_fails_gracefully_without_blocking() {
        let missing = PathBuf::from("/tmp/ncom-overlay-nonexistent-socket-999999.sock");
        let t0 = Instant::now();
        let res = fetch_state(&missing);
        assert!(res.is_err());
        assert!(t0.elapsed() < Duration::from_secs(1));
    }
}
