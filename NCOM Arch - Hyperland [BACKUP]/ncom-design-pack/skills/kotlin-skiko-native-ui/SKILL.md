# Kotlin Skiko Native UI

Saidie chose Kotlin for NCOM UI on 2026-12-11 ("Yep, fuck it. we're
going with Kotlin"; language freedom granted the same hour: whatever
makes it look better). The proven stack on her HP (Arch + Hyprland,
3.5 GiB RAM): Kotlin/Native + Skiko raster Skia + SDL2 window/input,
compiled to a native binary with no JVM weight. First live program:
`ncom-files-kt` (glass-folder file manager), click-nav and Back
frame-verified. Pair with `ncom-design-language` for what to build
and `measured-ui-verification` for how to prove it.

## Toolchain (installed and proven 2026-12-11)

- Packages: `jdk21-openjdk`, `kotlin` 2.4.21 (JRE 21.0.13.1+2),
  `sdl2`, `libxcrypt-compat` (supplies the `libcrypt.so.1` the
  native binary needs at runtime).
- Kotlin/Native 2.4.21 prebuilt at `~/kotlin-native/` on the laptop
  (tarball removed after extraction).
- Skiko klib at `~/ncom-kotlin/libs/skiko.klib` (skiko-linuxx64
  0.9.47); SDL2 cinterop generated as `~/ncom-kotlin/sdl2.klib` from
  `sdl2.def`.
- Build with `konanc` plus the two klibs. Linker needs
  `-L/usr/lib -lfontconfig -lfreetype -lEGL --allow-shlib-undefined`
  (the `-L/usr/lib` path is required for ld.lld to find SDL2).
- Build with `TMPDIR=~/tmp-build`: `/tmp` is a small tmpfs and
  konan's `included*` work dirs fill it mid-build.
- Source lives at `~/ncom-kotlin/src/` (`Main.kt` for files,
  `Phone.kt` for the OuijaBoard phone shell); binaries land in
  `~/bin/` (e.g. `ncom-files-kt`, ~24MB native).

## Raster, not GPU — the proven presentation path

- Skia's GPU route failed on this stack: `DirectContext.makeGL()`
  threw "Can't create OpenGL DirectContext" even with SDL reporting
  the GL context current on the Wayland driver, and the X11 fallback
  died earlier at `SDL_Init` (no X authorization). Do not describe
  the Kotlin build as GPU-accelerated; the GPU route is unproven.
- The working path is raster Skia surfaces composited to an SDL
  streaming texture (RGBA32) via `readPixels`. Blur, gradients, and
  shadows are still real Skia effects, CPU-rendered. Budget draw
  cost accordingly on the N200.
- The Rust wgpu route was closed the same day (5 compile errors,
  wayland raw-handle mismatches) and superseded by this stack. Do
  not revive it without a new decision from Saidie.

## Material bar (what counts as real)

- Flat solid fills and weak gradients do not count as material —
  Saidie's verdict on both was "glorified Java and CSS UI."
- Real frost is an actual blur of the rendered scene behind the
  glass, clipped to a hard silhouette, with hue-preserving tint
  (see the measured criteria in `ncom-design-language`).
- Surfaces carry modeled light: gradient-lit panels, specular
  streaks where light catches, contact shadows, gloss band,
  scene-light color pooling. Judge with pixel tests, not adjectives.
- File previews come from a pre-built thumbnail cache, never
  live-rendered heavy at view time.
- Every program is a real functional program: real directories, real
  counts, click navigation, file opening. A decorative overlay is
  not a build.

## Redeploy discipline

- Stop the old binary with `pkill -x <name>`, never `pkill -f`: over
  SSH, `-f` matches the remote shell's own command line and kills
  the shell, leaving the stale binary running so frames show the
  old build (hit 2026-12-11).
- Verify the copied binary by md5 against the build output before
  relaunch, then prove the new build with a fresh jena-eyes frame
  and a real interaction (navigate, go back), not a process listing.
- Launch GUI programs with the session environment exported
  (`XDG_RUNTIME_DIR=/run/user/1000`, `WAYLAND_DISPLAY=wayland-1`);
  a bare launch over SSH silently produces no window.
- When a build supersedes an older one (Rust `ncom-files`,
  `ncom-folders` overlay, Rust `ncom-phone`), the old binary is a
  cleanup candidate on her acceptance — remove it then, and never
  describe a superseded overlay as the current UI.
