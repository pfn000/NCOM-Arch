# NCOM Design Language

Saidie's taste, taught pick by pick on 2026-12-11 (23 picks at
`~/workspace/taste-game/her-picks-*.jpg`, leading the NCOM Taste Game
Space `ncom-taste-game`). North star: "sexy, clean, and intuitive…
fluid and very playful" but "still clean in the way that felt very
professional" — one continuous living scene.

Read `DESIGN-LANGUAGE.md` in this folder for the full spec with her
words and the pick-to-build-demand table. The short form:

## Six axes

1. **Material** — physical glass (real blur/refraction/dispersion,
   never an outline), texture and weight welcome, folders are real
   containers with live previews and physical open/zip animations.
   Tight edges + real cast shadow = solid object. Controls feel
   lifted: a 3-D item with depth and internal light, restrained —
   never fake-hardware costume (the FL Studio guardrail, pick 22).
2. **Light** — light comes from somewhere and elements change it:
   edge-glow bleed through glass (premium micro-detail, restrained),
   prism dispersion and colored spill into the scene, real shadows.
   In scenic themes the emission color is sampled from the scene's
   own skyline light, softened and tuned down (pick 21).
3. **Space** — no useless space. Controls/labels inside the surface
   they serve; one card anatomy repeated with discipline (full-bleed
   surface, in-surface info zone, aligned action row, quiet lines).
4. **Layering** — stack with each layer in its zone, or bleed layers
   into one surface. Never strand elements in dead space.
5. **Depth** — focal plane: foreground crisp and lit, background
   pushed back with blurred shadow/illumination. The clock lives
   inside the parallax wallpaper layers (middle plane), giant clean
   numerals, quiet date; dark scenes get glowing glass digits with
   glow gathering at the base. One clock only — the scene clock is
   THE clock; the bar carries no second time display.
6. **Adaptation** — the system answers the scene, not a settings
   page: sample the wallpaper's dominant palette + luminance; derive
   glass tint, glow color/intensity, blur softness, shadow depth.
   Works for ANY background, including playful or shitpost ones
   (pick 20): bright vibrant blues/greens get bright design and
   liquid glass with slight bluish glow. Ethereal bright (milky
   glass, gentle light), cyber (dark smoky glass, selective neon),
   painterly/Ghibli (softer blur, pastel tints; system states like
   "No Internet" live inside the mood), hopeless beauty (softened
   skyline-sampled emission).

## Measured glass criteria (proven 2026-12-11)

Flatness has a measured cause: a fixed blue-grey wash over the frost
kills content hue. Real NCOM glass must pass pixel tests, not vibes:

- **Hue-preserving frost** — content under the frost keeps its hue
  zone by zone. Warm content reads warm through the front panel
  (R > B under an orange sun); neutral content stays near-neutral.
  A uniform tint that makes everything blue-grey fails.
- **Hard silhouette clip** — blur lives inside a hard folder
  silhouette (shoulder/tab) with a crisp 1px top highlight. Blur
  must never dissolve the panel edge into a soft mound.
- **Full-bleed content** — the back panel is filled by the content
  layer itself; the front frosts that same layer. No white-bordered
  content card floating on an empty dark shape.
- **Honest states** — an empty folder shows no papers; a count is
  stated once; no instruction text ("Click a folder") in the UI.
- Judge with the `measured-ui-verification` skill: scripted pixel
  tests over a real frame, proven to fail the bad build and pass a
  spec-built fixture before any fix is claimed.

## Hard anti-rules

- No dashboards, ever; no prototype-looking examples. Real product
  UI only.
- No generated images for design work (real pins, her picks, real
  screenshots) until she says otherwise.
- No invented logos/icons; real artwork or honest placeholder.
  NCOM's own mark is the white double-slash (two parallelograms);
  brand assets live at `~/workspace/brand/ncom/`.
- No broken images, no crude mocks; examples accurate 1:1.
- **1:1 layout fidelity** — proportions, spacing, and anatomy match
  the reference, verified side by side with measurements. A costume
  approximation is a failure, however close it feels.
- **Build only what was asked** — no unrequested features, info, or
  widgets (the sunset-info rule). An addition goes in a question to
  Saidie, never into her system unasked.
- **Real programs only** — UI work is a working program (navigate,
  open, act), never a decorative overlay pretending to be one.
- **No fake movement** — no idle breathing, no mouse-as-gyro, no
  phone-as-sensor. Motion comes from the PC's own hardware or does
  not happen; this HP has no working gyro (ISH hw-start fails), so
  wallpaper and clock stay static unless real PC motion hardware
  exists.
- Window controls locked to their window, built into the system,
  never an overlay pretending. The mobile shell (OuijaBoard phone)
  never covers the desktop; its bottom bar belongs to the mobile
  version only.
- Real is the default: live data, real state, her eyes are the proof.

## Applying it

- Before building any NCOM surface, check the design against all six
  axes and name which picks it answers. For Android-flavored UI,
  pull Android Studio / Material 3 Expressive (2026) as the spec
  source — real references, not invention.
- Before calling a visual change done, view a fresh frame against
  the Detail Guard checklist and run the pixel judge; name defects
  even when fixed, and state every shortfall against the reference
  plainly before she has to find it.
- File previews come from a pre-built thumbnail cache, never
  live-rendered heavy at view time.
- Shipped state (2026-12-11): parallax scene clock live in
  `ncom-wallpaper` (scene-adaptive contrast via sky-luminance
  sampling); glass folders rebuilt as the real Kotlin file manager
  `ncom-files-kt`, awaiting her fix-order pick from the measured
  spec (`~/workspace/proactivity/ncom-files-measured-spec-2026-12-11/`).
- New picks from Saidie extend this language: read each for material,
  motion, layout, attitude; add at full weight; update the spec and
  this skill in the same turn.
