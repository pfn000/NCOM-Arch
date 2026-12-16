# NCOM Android Hybrid

Saidie's direction (2026-12-11): an Arch-based distro with a native
Android hybrid — Android-x86 substance with a Samsung-tablet-desktop
feel, a Phosh-style phone version (OuijaBoard), and a three-finger-up
launcher on PC. Goal: Android Studio apps compatible. Plan at
`~/workspace/proactivity/ncom-hybrid-2026-12-11/HYBRID-PLAN.md`;
Phase A ready pack at `phase-a-ready-pack-2026-12-11/PHASE-A-READY.md`
beside it. UI language is Kotlin/Skiko (see `kotlin-skiko-native-ui`);
design rules live in `ncom-design-language`.

## Hard constraints (her words, non-negotiable)

- **No containers, no Waydroid, no emulation containers, ever.**
  Android is ported/built natively into the Arch-based OS so Android
  Studio apps run as native processes.
- **Phone control is native IP, never VNC.** The phone shell talks to
  the PC over the native control port; a VNC dependency in the phone
  path is a defect (flagged NOT-CHECKABLE until proven out).
- **The mobile shell never covers the desktop.** Bottom bar belongs
  to the mobile version only; on PC the shell is a side panel, and
  the auto-takeover watcher covering her desktop was a defect.
- **Double-check and keep working until correct** (2026-12-11): every
  reference and claim gets verified against her instructions and the
  quality pass; a failed check means fix and re-check, not report
  and move on. Pull Android Studio / Material 3 Expressive (2026)
  as the UI spec source.
- Keep what already works: the tab pill / arc / three-dots window
  controls are her proven-good pattern.

## Foundation (checker-verified live 2026-12-11)

- **Binder native:** binderfs mounted (`dev-binderfs.mount`),
  `binder`/`hwbinder`/`vndbinder` devices (242:1–3) created at boot
  by `ncom-binder.service`. The kernel's Rust binder is built in —
  no kernel rebuild needed.
- **Gesture daemon:** Hyprland 0.57's Lua dispatch does not support
  gesture exec (proven by configerrors), so `ncom-gestures` reads
  evdev multitouch directly (ELAN touchpad, event10): three-finger
  up opens the launcher, down closes. User service enabled;
  sensitivity is one number (`THRESHOLD=180` in `ncom-gestures.py`)
  and her hand is the final proof.
- **Launcher:** `ncom-launcher` (Kotlin/Skiko), fullscreen glass,
  real apps and icons (SVG rasterized via rsvg-convert cache),
  scene-blur backdrop, dock pill. Click-launch verified.
- **Native control port:** `ncom-control` on tailnet
  100.99.75.100:8920, JSON input protocol, no VNC. Move test
  verified (cursor centered in frame).
- **Phone shell:** `ncom-phone-kt` (Kotlin/Skiko), floating panel;
  Home is a scene clock card plus favorites, Apps is the slide-up
  launcher grid, Desktop maps taps through the control port. The
  old Rust `ncom-phone` is superseded.
- Laptop headroom at verification: 91G free of 116G, 1.4Gi RAM
  available of 3.5Gi. Build heavy things with that budget in mind.

## Phase A routes (hardware-honest)

A full AOSP source build cannot run here: AOSP needs at least 400 GB
free disk and 64 GB RAM (source.android.com, re-read 2026-12-11);
the VM measured 146 GB free / 7.8 GiB RAM and the laptop 124 GB /
3.5 GiB. Never claim "the VM does the building" for AOSP.

- **Route 1 — binder service proof:** rsbinder services on binderfs
  (megabytes, fits hardware). Proves the servicemanager pattern;
  does NOT prove ART or APK compatibility. Say exactly that.
- **Route 2 — native Android userspace:** prebuilt x86_64 bionic
  binaries as native processes (servicemanager, then ART, then a
  real APK window). This is the substance Saidie directed
  ("ART+framework+services must be added").
- **Route 3 — full source build:** only on a spec-meeting build
  host. That is a money decision; park it until she says go.
- Route choice was presented 2026-12-11; build only the route she
  picks, and re-verify the foundation checker before starting.

## Checker discipline (bugs caught by running it)

- A stub-proven checker still needs its first live run treated as a
  test of the checker itself. The foundation checker's first live
  run failed a healthy service for checker reasons.
- User units need `systemctl --user is-active`; without `--user` the
  check queries the system manager and lies. Apply the flag to the
  user-unit loop only — putting it on system units is the same bug
  mirrored.
- Over SSH, export `XDG_RUNTIME_DIR=/run/user/$(id -u)` (and
  `DBUS_SESSION_BUS_ADDRESS`) or user-manager queries fail.
- Never write `systemctl is-active ... || echo unknown`: the echo
  appends a second line that breaks string comparisons downstream.
  Capture the output once and compare the whole value.
- Print PASS / FAIL / NOT-CHECKABLE per check and stop at the first
  FAIL. NOT-CHECKABLE is an honest state (e.g. wayvnc still running
  while the phone path must not depend on it), never a silent pass.
- Re-run the checker after every fix and keep the exit code as the
  verdict (foundation final run: EXIT=0, all PASS).
