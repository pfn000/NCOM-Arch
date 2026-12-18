# NCOM Arch — Hyprland window controls [BACKUP]

Backup made 2026-12-18 from Saidie's HP laptop (ncomsystems-quiaboard, Arch +
Hyprland 0.57.2). Scope is only the window system she named: windows, background
shadow, 24px corner radius, pill tab, close arc, resize arc, three dots, and
the hyprliquid glass effect. Browser, mobile shell, bar/dock/launcher, and
credentials are not in this backup. `.bak-*` files were excluded.

## Anatomy (crates/ncom-core/src/anatomy.rs)
- Corner radius 24px; close arc concentric, inset 7px, 6px thick, radius 17,
  top-right only, scene blue. Arc flick-inward closes; no second exit button.
- Pill tab 28x6, 8px gap to arc, 63px from corner (Files spacing canonical),
  level with arc top. Swipe down minimize, swipe up maximize, tap Info.
- Three dots centered, level with pill, no capsule behind them. Tap = app
  menu, hold = move/lift, hold-to-edge = snap with glass preview.
- Resize: hidden corner drag, handle only while resizing, dashed old-size
  line, live size label; resize arc must not move the window.
- Controls anchored to their own window, single set, never cover app buttons.

## Contents
- `crates/ncom-core` — anatomy, gesture, geometry, wm logic + tests
- `crates/ncom-overlay` — layer-shell window-controls overlay (controller/render)
- `crates/ncom-hyprland` — Hyprland bridge (geometry, dispatch, optimistic state)
- `Cargo.toml.workspace` — workspace manifest as found on the laptop
- `scripts/` — corner watcher, gestures, window-rules reapply, hyprliquid loader
- `hyprland/` — hyprland.lua + ncom-arch.lua as running on 2026-12-18
- `README-upstream.md` — repo README as found (spec source)

## Known state at backup time
- Overlay + bridge running as release binaries; geometry measured on a live
  frame 2026-12-18: pill 28x6 at 63px from corner, 8px gap, dots centered.
- `cargo test` for the three crates: 2 failures in ncom-overlay theme/render
  tests that still prohibit blue hues from the retired orange-accent era —
  the accent is scene blue now (her correction), tests were never updated.
  Fix + re-proof tracked in the v0.1 alpha pass, not hidden here.
- Glass: hyprliquid 0.3.0 compositor plugin; layer/window rules in
  `scripts/ncom-liquid-load.sh`. Painted blur is never called liquid glass.
