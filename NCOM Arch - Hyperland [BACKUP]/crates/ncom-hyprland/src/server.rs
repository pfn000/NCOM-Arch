use crate::bridge::{encode_err, BridgeCore, MAX_IPC_LINE_BYTES};
use crate::hypr::HyprBackend;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const MAX_CONCURRENT_CLIENTS: usize = 64;
const CLIENT_IO_TIMEOUT: Duration = Duration::from_secs(5);

struct ActiveClientGuard(Arc<AtomicUsize>);
impl Drop for ActiveClientGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Binds a Unix socket with strict `0600` permissions BEFORE exposing it at `path`
/// via temporary bind + chmod + atomic rename, eliminating any permission race window.
pub fn bind_private_unix_listener(path: &Path) -> Result<UnixListener, String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create socket dir {}: {e}", parent.display()))?;
        }
    }

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("ncom-hyprland.sock");
    let tmp_name = format!(
        ".{file_name}.tmp.{}",
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);
    if tmp_path.exists() {
        let _ = std::fs::remove_file(&tmp_path);
    }

    let listener = UnixListener::bind(&tmp_path)
        .map_err(|e| format!("Cannot bind temporary socket {}: {e}", tmp_path.display()))?;

    if let Err(e) = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o600)) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("Cannot chmod 0600 {}: {e}", tmp_path.display()));
    }

    if let Err(e) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!(
            "Cannot atomically publish socket {}: {e}",
            path.display()
        ));
    }

    Ok(listener)
}

/// Reads a single bounded line (stopping at `\n` or EOF).
/// Returns `Ok(None)` on clean EOF with 0 bytes read, `Err(too_large)` if > max_bytes.
fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, ReadLineError> {
    let mut buf = Vec::with_capacity(256);
    let mut limited = reader.take((max_bytes + 1) as u64);
    let n = limited
        .read_until(b'\n', &mut buf)
        .map_err(ReadLineError::Io)?;

    if n == 0 {
        return Ok(None);
    }
    if buf.len() > max_bytes {
        return Err(ReadLineError::TooLarge);
    }

    String::from_utf8(buf)
        .map(Some)
        .map_err(|_| ReadLineError::InvalidUtf8)
}

enum ReadLineError {
    TooLarge,
    InvalidUtf8,
    Io(std::io::Error),
}

fn handle_client<B: HyprBackend + 'static>(stream: UnixStream, core: Arc<BridgeCore<B>>) {
    let _ = stream.set_read_timeout(Some(CLIENT_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(CLIENT_IO_TIMEOUT));

    let mut writer = match stream.try_clone() {
        Ok(w) => w,
        Err(_) => return,
    };
    let mut reader = BufReader::new(stream);

    loop {
        match read_bounded_line(&mut reader, MAX_IPC_LINE_BYTES) {
            Ok(Some(line)) => {
                if line.trim().is_empty() {
                    continue;
                }
                let response = core.handle_line(&line);
                if writeln!(writer, "{response}").is_err() || writer.flush().is_err() {
                    break;
                }
            }
            Ok(None) => break,
            Err(ReadLineError::TooLarge) => {
                let err = encode_err("Request exceeds maximum allowed size");
                let _ = writeln!(writer, "{err}");
                let _ = writer.flush();
                break;
            }
            Err(ReadLineError::InvalidUtf8) => {
                let err = encode_err("Request must be valid UTF-8");
                let _ = writeln!(writer, "{err}");
                let _ = writer.flush();
                break;
            }
            Err(ReadLineError::Io(_)) => break,
        }
    }
}

pub struct ServerHandle {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    join: Option<thread::JoinHandle<()>>,
}

impl ServerHandle {
    pub fn socket_path(&self) -> &Path {
        &self.path
    }

    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Release);
        // Poke listener to wake accept() immediately
        let _ = UnixStream::connect(&self.path);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        if self.join.is_some() {
            self.shutdown();
        }
    }
}

pub fn start_ipc_server<B: HyprBackend + 'static>(
    path: PathBuf,
    core: Arc<BridgeCore<B>>,
) -> Result<ServerHandle, String> {
    let listener = bind_private_unix_listener(&path)?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let active_clients = Arc::new(AtomicUsize::new(0));
    let display_path = path.clone();

    let join = thread::spawn(move || {
        println!("[IPC READY] {} (mode 0600)", display_path.display());

        for incoming in listener.incoming() {
            if stop_flag.load(Ordering::Acquire) {
                break;
            }
            match incoming {
                Ok(mut stream) => {
                    if stop_flag.load(Ordering::Acquire) {
                        break;
                    }
                    let prev = active_clients.fetch_add(1, Ordering::AcqRel);
                    if prev >= MAX_CONCURRENT_CLIENTS {
                        active_clients.fetch_sub(1, Ordering::AcqRel);
                        let _ = writeln!(
                            stream,
                            "{}",
                            encode_err("Bridge busy: too many concurrent IPC clients")
                        );
                        continue;
                    }
                    let guard = ActiveClientGuard(Arc::clone(&active_clients));
                    let core = Arc::clone(&core);
                    thread::spawn(move || {
                        let _guard = guard;
                        handle_client(stream, core);
                    });
                }
                Err(error) => {
                    if !stop_flag.load(Ordering::Acquire) {
                        eprintln!("[IPC ACCEPT ERROR] {error}");
                    }
                }
            }
        }
    });

    Ok(ServerHandle {
        path,
        stop,
        join: Some(join),
    })
}
