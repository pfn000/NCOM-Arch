# Hyprland Overlay Anchoring — controls that stay locked to their window (Saidie, 2026-12-10)

For NCOM-Arch overlay work (window chrome: •••, pill, arcs, dials) and any
layer-shell overlay that must track compositor window geometry during drags
and resizes. Distilled from 2026-12-10, when Saidie reported floating
controls through four fix rounds before the cause was measured.

## The core lesson: float is a render-budget problem first

Controls leading or lagging their window during a drag are usually not an
offset bug. They are latency: `px of lead ≈ frame time × pointer speed`.
At 91ms/frame (~14fps) a normal hand drag outruns the overlay by 11–22px.
Tuning lead offsets, poll rates, and glide times before measuring frame
time wastes rounds. Measure first:

1. Instrument: log pointer-commanded rect vs compositor state rect per drag
   frame (2026-12-10: `/tmp/ncom-drag-delta.log`). Report max |dx|/|dy| and
   mean |d| over ≥50 samples. First measurement: 20 samples, max 16/7,
   mean 12.6px — state trailed ~100ms.
2. Time the render itself. Full-screen software repaint measured 91ms/frame
   on the N200 laptop, and the overlay had been running a **debug build**
   all day. Check the binary before the algorithm: `cargo build --release`
   is a fix, not a nicety.
3. Only after frame time is in single-digit ms do offsets and springs mean
   anything.

## The fix stack (in order, each re-measured)

- **Optimistic state on dispatch:** when the bridge dispatches Move/Resize,
  write the target rect into cached clients and rebuild state JSON
  immediately (`optimistic_rect()` in `crates/ncom-hyprland/src/bridge.rs`).
  Verified: Move→GetState reflects the new rect in 3ms. Necessary but not
  sufficient — alone it left max 22/10, mean 15.5, because render was the
  bottleneck.
- **Damage-region repaint:** persistent surface, repaint only changed
  bounds (`window_chrome_bounds`, `render_damage`, `blit_damage` in
  render.rs; damage vs cached view in wayland.rs; >60% area falls back to
  full repaint). Cache static pixmaps (dial numerals). Debug-build damage
  renders were still 79–172ms — damage without release is not enough.
- **Release binaries deployed and restarted.** Release + damage + optimistic
  state: 73 samples, max |dx| 6 / |dy| 3, mean 2.7px, one 36.8ms render.
- **Kill compositor move animation:** Hyprland's `windowsMove` spring makes
  windows lag the pointer by design. Disable it so windows track 1:1:
  `hl.animation({ leaf = "windowsMove", enabled = false })` in
  hyprland.lua; confirm `hyprctl configerrors` clean.
- **Ride the state rect, event-driven:** after the above, chrome position
  derives from the freshest compositor rect with no independent glide;
  poll intervals (120ms→33ms→16ms) were tried for hours and were never the
  root cause.

## Proof standard (the part that bit us)

- A slow synthetic drag measuring 2.7px mean lead did **not** feel locked
  at Saidie's real hand speed — her verdict at ~14:05 EST was "no".
  Synthetic proof must run at realistic pointer speeds, and her drag
  verdict is the deciding test. Assistant-measured ≠ anchored.
- Synthetic input mutates user state: a virtual-pointer proof tore her
  Falkon "Projects" tab into its own window; test drags moved her kitty
  window and the layout was never restored. Snapshot window layout before
  synthetic proofs, restore after, and say what moved.
- Verify synthetic-arg semantics before trusting a proof: a dial drag with
  absolute instead of delta args produced identical before/after frames —
  that is "inconclusive", not "works". Identical before/after = NOT proven.
- Remove drag instrumentation after measuring; keep the numbers in the
  day's memory note.

## Glass rendering truth table (Hyprland)

- Hyprland blur is acrylic blur, not refraction. A layer-shell overlay
  cannot sample the backdrop, so true liquid-glass lensing (Snell bend,
  SDF displacement) is impossible from the overlay; the honest build is
  gradient rim-light + inner shadow over compositor blur. Say so; never
  fake refraction with painted highlights and call it lensing.
- Real refraction needs a compositor shader or backdrop capture. Reference
  model: displacement-first, blur-second; superellipse bevel
  `h(e) = T·(1 − (1−e)^p)^(1/p)` (p=4 squircle, p=2 circular); Snell bend
  self-bounds at `√(n²−1) = 1.118` for n=1.5; wide-epsilon SDF gradient
  `eps = clamp(uBand * 0.3, 1, 16)` avoids a medial-axis pop.
  (liquidglass.shayxo.dev/research/optical-model/, read 2026-12-10.)
- Compositor shadows replace painted offset-rect shadows (a flat painted
  shadow rect is an impersonation element — remove it).
- 8-digit hex colors misparse silently in some config paths (a cyan
  misparse shipped once); verify glass color on a real frame, not config.

## Hyprland 0.57 facts used here

- Dispatch is Lua: `hyprctl eval` with `hl.dsp.window.move/pin` and
  `hl.get_windows()` title match. Classic `hyprctl dispatch` syntax is
  rejected.
- Bridge protocol: Unix socket `/run/user/1000/ncom-hyprland.sock`,
  newline-delimited JSON (`{"op":"Snap",...}`, `{"op":"Restore",...}`).
- Hyprland resizes around center; re-anchor top-left explicitly after
  resize and cap at work-area edge.
- Pinned windows are excluded from chrome; any real overlap with app
  buttons hides the control rather than covering the button.
