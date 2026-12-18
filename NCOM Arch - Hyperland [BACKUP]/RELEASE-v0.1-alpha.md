# NCOM window controls v0.1 alpha — 2026-12-18

First backed-up, click-tested state of the NCOM Hyprland window system:
24px rounded windows, background shadow, pill tab, close arc, resize arc,
three dots, hyprliquid glass. Arch + Hyprland 0.57.2, HP 15-FD0083WM.

## Verified live 2026-12-18 (frames + synthetic pointer, Saidie's verdict pending)
- Geometry measured on frame: pill 28x6, 63px from corner, 8px gap to arc;
  dots centered on window, level with pill, no capsule; arc scene-blue,
  concentric with 24px radius; single control set per window.
- Pill tap opens Info/Properties panel (real size/workspace/geometry).
- Dots tap opens app menu; Floating toggle floats the window.
- Resize corner drag resizes; top-left does not move (687,406 held).
- Arc flick-inward closes the window — after the fix below. Proven three
  times on clean release builds.
- Tests: ncom-core 47/47, ncom-overlay 21/21, ncom-hyprland 0 tests.
- Quality gate: PASS on desktop frame (window-controls-v01-desktop).

## Fixed in this pass
1. **Arc flick-close silently did nothing.** Root cause measured with
   instrumentation: press and motion reached the overlay, the release
   never did. `set_input_region` is double-buffered; when a gesture made
   the capture region fullscreen but produced no paint damage, the render
   loop skipped the commit, so the region never applied and the release
   outside the 34px arc rect was lost. Fix in
   `crates/ncom-overlay/src/wayland.rs`: commit region-only changes.
2. **Stale orange-era tests.** Two overlay tests still prohibited blue
   hues and failed against the scene-blue accent Saidie directed on
   2026-12-11. Accent renamed `ACCENT_ORANGE` -> `ACCENT_SCENE_BLUE`,
   palette rule corrected to no purple/indigo, test now asserts the
   accent reads blue and never orange.

## Known shortfalls (not hidden)
- Dots menu contains a "Close Window" item: a second exit path next to
  the arc, against the no-second-exit spec. Removal is Saidie's call.
- Battery shows 0% in the bar while charging: `/sys/class/power_supply/
  BAT0/capacity` is missing on this boot. Bar defect, next pass.
- Bar right side has a dark smudge artifact around the status icons.
- Two ncom-phone-kt processes run (gate allows max 3); duplicate to audit.
- Pill swipe minimize/maximize, dots hold-drag/snap, scroll-dial hide,
  and drag anchoring at real hand speed were not re-proven this pass;
  unit tests cover the gestures, Saidie's hand is the deciding proof.
- Glass verdict is Saidie's eyes: hyprliquid refraction is compositor
  real on layer surfaces; window glass on SDL apps still flattens alpha.
- Browser and mobile were out of scope this pass and remain owed.

## Backup
This folder is the backup: source for ncom-core / ncom-overlay /
ncom-hyprland, scripts, Hyprland config. First backup commit c819a424;
this release state pushed on top. No credentials included.
