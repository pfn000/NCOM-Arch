//! Scroll injection via a uinput virtual keyboard (arrow keys).
//!
//! Wheel injection cannot work while the dial is being dragged: the
//! physical pointer holds an implicit grab on the overlay, so injected
//! wheel axis events (uinput or Wayland virtual pointer alike) are
//! delivered back to the overlay instead of the app. Keyboard focus is
//! separate from the pointer grab, so arrow keys reach the focused app
//! and scroll it. One arrow press per wheel unit (apps scroll ~3 lines
//! per press, matching a wheel notch). If /dev/uinput is not writable,
//! injection is disabled with one log line and the dial still renders.

use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::sync::mpsc::{channel, Sender};

pub struct ScrollInjector {
    tx: Option<Sender<(i32, bool)>>,
}

impl ScrollInjector {
    pub fn new() -> Self {
        let (tx, rx) = channel::<(i32, bool)>();
        std::thread::spawn(move || {
            let mut dev = UinputWheel::open();
            if dev.is_none() {
                eprintln!(
                    "ncom-overlay: /dev/uinput not writable; scroll dial injection disabled \
                     (udev rule needed: KERNEL==\"uinput\", GROUP=\"input\", MODE=\"0660\")"
                );
            }
            while let Ok((units, horiz)) = rx.recv() {
                if let Some(d) = dev.as_mut() {
                    if units == i32::MIN {
                        d.press(KEY_ESC);
                    } else if horiz {
                        d.hwheel(units);
                    } else {
                        d.wheel(units);
                    }
                }
            }
        });
        Self { tx: Some(tx) }
    }

    pub fn wheel(&self, units: i32) {
        if units != 0 {
            if let Some(tx) = &self.tx {
                let _ = tx.send((units, false));
            }
        }
    }

    /// Blur any focused text field so arrow keys scroll the page.
    pub fn escape(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send((i32::MIN, false));
        }
    }

    pub fn hwheel(&self, units: i32) {
        if units != 0 {
            if let Some(tx) = &self.tx {
                let _ = tx.send((units, true));
            }
        }
    }
}

struct UinputWheel {
    file: std::fs::File,
}

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const KEY_ESC: u16 = 1;
const KEY_UP: u16 = 103;
const KEY_LEFT: u16 = 105;
const KEY_RIGHT: u16 = 106;
const KEY_DOWN: u16 = 108;
const SYN_REPORT: u16 = 0x00;

impl UinputWheel {
    fn open() -> Option<Self> {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/uinput")
            .ok()?;
        let fd = file.as_raw_fd();
        unsafe {
            if libc::ioctl(fd, 0x4004_5564 as _, EV_KEY as i32) < 0 {
                return None;
            }
            for key in [KEY_ESC, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT] {
                if libc::ioctl(fd, 0x4004_5565 as _, key as i32) < 0 {
                    return None;
                }
            }
            let mut dev: libc::uinput_user_dev = std::mem::zeroed();
            let name = b"ncom-scroll-dial\0";
            dev.name[..name.len()].copy_from_slice(&name.iter().map(|b| *b as i8).collect::<Vec<_>>());
            dev.id.bustype = 0x03; // BUS_USB
            dev.id.vendor = 0x4e43; // "NC"
            dev.id.product = 0x0001;
            dev.id.version = 1;
            let bytes = std::slice::from_raw_parts(
                &dev as *const _ as *const u8,
                std::mem::size_of::<libc::uinput_user_dev>(),
            );
            let mut f = &file;
            if f.write_all(bytes).is_err() {
                return None;
            }
            if libc::ioctl(fd, 0x5501 as _, 0) < 0 {
                return None;
            }
        }
        Some(Self { file })
    }

    fn press(&mut self, key: u16) {
        self.event(EV_KEY, key, 1);
        self.event(EV_SYN, SYN_REPORT, 0);
        self.event(EV_KEY, key, 0);
        self.event(EV_SYN, SYN_REPORT, 0);
    }

    fn wheel(&mut self, units: i32) {
        // units carry evdev sign: positive = scroll up.
        let key = if units > 0 { KEY_UP } else { KEY_DOWN };
        for _ in 0..units.abs().min(24) {
            self.press(key);
        }
    }

    fn hwheel(&mut self, units: i32) {
        let key = if units > 0 { KEY_RIGHT } else { KEY_LEFT };
        for _ in 0..units.abs().min(24) {
            self.press(key);
        }
    }

    fn event(&mut self, ty: u16, code: u16, value: i32) {
        let ev = libc::input_event {
            time: libc::timeval { tv_sec: 0, tv_usec: 0 },
            type_: ty,
            code,
            value,
        };
        let bytes = unsafe {
            std::slice::from_raw_parts(
                &ev as *const _ as *const u8,
                std::mem::size_of::<libc::input_event>(),
            )
        };
        let _ = self.file.write_all(bytes);
    }
}
