# NCOM Arch for Arch Linux (Hyprland + Noctalia)

NCOM Arch brings the N•OS gesture-driven window system to Arch Linux running **Hyprland 0.57.2+** and **Noctalia**:

- **24 px rounded glass windows** with Hyprland's native GPU **Liquid Glass** edge refraction (`decoration:blur:variant = "acrylic"`) and soft drop shadows behind windows.
- **Single adaptive glass material** that responds automatically to Noctalia's light/dark mode (`shell_mode`) with translucent luminance-adaptive fills and dual-edge specular strokes — no separate static themes to juggle.
- **Zero title-bar clutter:** all controls live on a lightweight native Wayland `wlr-layer-shell` overlay (`ncom-overlay`) with strict click-through input regions so apps and Noctalia remain completely unobstructed.
- **Noctalia untouched:** your Noctalia bar, dock, wallpaper, and settings are preserved intact, and maximize/snap work areas automatically respect Noctalia's reserved monitor insets.
- **Reboot-persistent by default:** managed by `systemd --user` units designed for UWSM (`wayland-session-envelope@hyprland.desktop.target` / `graphical-session.target`) as well as direct Hyprland logins.

---

## Quick Install

From the root of your local `NCOM-Arch` checkout (no `sudo` required):

```bash
./install.sh
```

### Installer Options

| Flag | Behavior |
|---|---|
| `-y`, `--yes` | Non-interactive install (skips the confirmation prompt). |
| `--dry-run` | Runs preflight checks and prints the install plan without building or changing any files, configs, or services. |
| `--no-reload` | Installs binaries, config module, and enables `systemd --user` units for future logins/reboots without reloading Hyprland or restarting running services now. |
| `--use-system` | Uses packaged binaries in `/usr/bin` (from the `ncom-arch-hyprland` Arch package) instead of compiling with `cargo` into `~/.local/bin`. |
| `--skip-build` | Installs already-compiled `target/release/ncom-hyprland` and `target/release/ncom-overlay` binaries without invoking `cargo build`. |
| `--bin-dir <dir>` | Installs user binaries to a custom directory (default: `~/.local/bin`). |

### What `install.sh` Does

1. **Preflight checks** — verifies `python3`, `cargo` (or `/usr/bin` binaries under `--use-system`), `hyprctl`, `systemctl`, and all required NCOM Arch files.
2. **Persistent backups** — saves a timestamped snapshot in `~/.local/state/ncom-arch/backups/<timestamp>/` and creates a one-time `~/.config/hypr/hyprland.lua.pre-ncom-installer.bak` (never overwrites `.pre-ncom-installer.bak`, `.backup`, or `.ncom-backup`).
3. **Builds & installs atomically** — compiles `ncom-hyprland` and `ncom-overlay`, installs binaries into `~/.local/bin/` (unless `--use-system`), copies `ncom-arch.lua` to `~/.config/hypr/ncom-arch.lua`, adds a single idempotent managed `require("ncom-arch")` block to `~/.config/hypr/hyprland.lua`, and installs `ncom-hyprland.service` and `ncom-overlay.service` into `~/.config/systemd/user/`.
4. **Enables reboot persistence & verifies live** — runs `systemctl --user enable`, reloads Hyprland (`hyprctl reload config-only`), checks `hyprctl configerrors` is empty, restarts bridge → overlay in order via `ncom-arch-session-start --restart`, and checks live IPC bridge health (`GetState`).
5. **Automatic rollback** — if Hyprland reports config errors or services fail health checks, `install.sh` automatically restores your pre-install snapshot and reloads Hyprland back to its previous working state.

---

## Gesture Reference

| Control | Location | Gesture | Action |
|---|---|---|---|
| **Corner arc** | Top-right corner (`24 px` concentric, `7 px` inset) | Drag / flick inward | **Close** window (arc visibly tracks inward drag; closes only on deliberate flick) |
| **Pill** | Top-right (`28 × 6 px`, `13 px` left of arc) | Swipe down | **Minimize** to a floating glass restore chip above Noctalia's dock |
| **Pill** | Top-right | Swipe up | **Maximize / Restore** cleanly inside Noctalia's safe work area |
| **Pill** | Top-right | Tap | **Info / Properties** popover (app, title, size, workspace, quick toggles for On Top, Floating, Liquid Glass, and Settings) |
| **••• dots** | Top-center edge | Tap | **App Menu** (Minimize, Maximize/Restore, Snap Left/Right/Top, Toggle Float, Pin on Top, Settings…, Close) |
| **••• dots** | Top-center edge | Press & hold + drag | **Move** window smoothly; drag to top, left, or right screen edge for a live glass snap preview |
| **Hover resize arc** | Bottom-right corner | Hover to reveal, then drag | **Resize** smoothly in real time (invisible at rest; shows concentric arc on hover; bounces with feedback on fixed-size windows) |

---

## Liquid Glass & Noctalia Customization

All compositor styling lives in `~/.config/hypr/ncom-arch.lua` (installed from `linux/hyprland/ncom-arch.lua`):

- **Liquid Glass:** `decoration.blur.variant = "acrylic"` with `refraction`, `bulb`, `clarity`, `aberration = 0.0`, and a neutral warm glass `tint` (`rgba(b3a79412)`). `new_optimizations = false` and `xray = false` keep edge refraction updating live as windows move.
- **Soft window shadows:** `decoration.shadow` renders a soft neutral shadow (`range = 28`, `render_power = 3`, `offset = { 0, 8 }`).
- **Translucent glass rims:** neutral `1 px` glass border (`rgba(ffffff3a)` active / `rgba(ffffff18)` inactive).
- **Noctalia layer rules:** applies live Liquid Glass blur (`blur = true`, `blur_popups = true`, `ignore_alpha = 0.2`) to Noctalia surfaces and `^ncom-arch-.*$` overlay surfaces without editing any Noctalia config files.

You can also adjust Liquid Glass refraction, bulb intensity, shadow toggle, and glass toggle live from the **••• → Settings…** sheet in the overlay.

---

## Reboot Persistence & UWSM Architecture

NCOM Arch uses two ordered `systemd --user` services plus a shared session launcher:

- `ncom-hyprland.service` — runs `ncom-arch-session-start --exec .../ncom-hyprland`. Ordered `After=graphical-session-pre.target wayland-session-waitenv.service`, `PartOf=graphical-session.target`, `WantedBy=graphical-session.target`, `Restart=on-failure`, `RestartSec=2`.
- `ncom-overlay.service` — runs `ncom-arch-session-start --wait-bridge --exec .../ncom-overlay`. Adds `Requires=ncom-hyprland.service` and `After=ncom-hyprland.service`, and waits until `$XDG_RUNTIME_DIR/ncom-hyprland.sock` is actively listening before starting the Wayland overlay.
- `ncom-arch-session-start` — validates and resolves `XDG_RUNTIME_DIR`, `HYPRLAND_INSTANCE_SIGNATURE`, and `WAYLAND_DISPLAY` (preferring current env when validated against `hyprctl instances -j`, with socket discovery fallback), imports **only** the 5 allowlisted Wayland/Hyprland variables into `systemctl --user` (never dumps unrelated environment secrets), and is also invoked idempotently by `hl.on("hyprland.start", ...)` in `ncom-arch.lua` so both UWSM (`wayland-session-envelope@hyprland.desktop.target`) and non-UWSM Hyprland launches work reliably after every reboot.

---

## Arch Linux Package (`PKGBUILD`)

Build a native Arch Linux package (`ncom-arch-hyprland`) directly from your local checkout with zero remote downloads:

```bash
cd linux/arch
makepkg -f
```

To build and install via `pacman`:

```bash
cd linux/arch
makepkg -si
```

Then activate it for your user account using the packaged `/usr/bin` binaries:

```bash
/usr/share/ncom-arch-hyprland/install.sh --use-system
```

If building outside the checkout directory, pass `NCOM_ARCH_SRC`:

```bash
NCOM_ARCH_SRC=/path/to/NCOM-Arch makepkg -f
```

To force strictly offline Cargo builds (default `auto` proves offline cache completeness via `cargo metadata --locked --offline` first and falls back to normal `--locked` if any crate is missing):

```bash
NCOM_CARGO_OFFLINE=1 makepkg -f
```

---

## Clean Uninstall & Rollback

To remove NCOM Arch cleanly at any time:

```bash
./uninstall.sh
```

What `uninstall.sh` does:

- Stops and disables `ncom-overlay.service` and `ncom-hyprland.service`.
- Removes **only** the `-- >>> NCOM-ARCH MANAGED START >>> ... -- <<< NCOM-ARCH MANAGED END <<<` block from `~/.config/hypr/hyprland.lua` — all unrelated edits you made before or after installing are kept intact.
- Removes NCOM Arch's managed module, user systemd units, and user-installed binaries (or restores any pre-existing files that were replaced during the initial install).
- Never touches Noctalia and never deletes `~/.config/hypr/hyprland.lua.backup`, `.ncom-backup`, `.pre-ncom-installer.bak`, or `~/.local/state/ncom-arch/backups/`.

---

## Troubleshooting

Check Hyprland configuration errors:

```bash
hyprctl configerrors
```

Inspect resolved session environment (prints only the 5 allowlisted Wayland/Hyprland vars):

```bash
~/.local/bin/ncom-arch-session-start --check-env
```

Inspect service status and logs:

```bash
systemctl --user status ncom-hyprland.service ncom-overlay.service
journalctl --user -u ncom-hyprland.service -u ncom-overlay.service -n 50 --no-pager
```

Restart both services in order manually:

```bash
~/.local/bin/ncom-arch-session-start --restart
```
