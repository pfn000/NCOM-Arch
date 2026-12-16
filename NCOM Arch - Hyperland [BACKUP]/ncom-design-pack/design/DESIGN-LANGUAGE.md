# NCOM Design Language v2

Distilled 2026-12-11 from Saidie's 23 Pinterest picks (saved at
`~/workspace/taste-game/her-picks-*.jpg`, leading the NCOM Taste Game),
extended the same day with picks 20–23, the 1:1 fidelity rules, and
the measured glass criteria from the ncom-files spec. Her words are
quoted; the rules are what her picks demand of a build. North star
(her words, 2026-12-10): "sexy, clean, and intuitive… fluid and very
playful" but "still clean in the way that felt very professional" —
one continuous living scene, not glued-together screens.

## The six axes

### 1. Material — physical, textured, alive
- Glass behaves like a physical material: real blur, refraction,
  dispersion, reflections (actual liquid glass, never an outline or a
  single white line). Liquid glass is a theme, not copyright — no
  hesitation, implement the real material.
- "UI elements with elements of realism and texture, as well as the
  shadowing and elements that make the thing feel more alive and
  realistic in physical, as well as interactive" (shelf folders pick).
  Texture, weight, wear are welcome; flat pretending is not.
- Folders are real containers: frosted glass, live preview of the files
  inside, physical open/close/zip/unzip animations. Previews come from
  a pre-built thumbnail cache, never live-rendered heavy at view time.
- Tight, crisp edges + a real cast shadow behind the element = solid
  physical object. Soft/fuzzy edges read as "graphic"; tight edges read
  as "object" (her critique of her own hero-card pick).
- Controls feel lifted: the item itself is 3-D with depth, raised off
  the surface (pick 23, qualified "not my best option" — the lift is
  the lesson, not the whole example). Physical elements carry light,
  distortion, and effects from inside themselves (pick 22, rocker
  switches) — with restraint: "be very careful about the [skeuomorphic]
  elements because if we go too hard on it, we could risk it looking
  like an FL studio wannabe." Internal light yes, fake-hardware
  costume never.

### 2. Light — real light, with consequences
- "Glowing emissions on the side of things through glass… that level of
  attention to detail just makes things feel so fucking premium"
  (glass slab pick). Edge-glow bleed + chromatic fringes are premium
  micro-detail, used with restraint: one slab, subtle warm emission.
- Elements change the light around them: a glass card acts like a prism
  and casts spectrum across the scene (prism pick). Light comes from
  somewhere; glass refracts and disperses it; elements cast shadows and
  colored spill. The desktop is one lit scene, not a stack of stickers.
- Scenic emission colors are sampled from the scene's own skyline and
  background lighting, softened and tuned down so the scenic energy
  carries the UI (pick 21, hopeless beauty).
- Our compositor glass (hyprliquid) already does real refraction and
  dispersion; the language says push further: elements emit their
  effects into the scene.

### 3. Space — no useless space
- "A design language specifically that aims towards utilizing space as
  well as appropriate treatment with ensuring avoidance with useless
  space." Controls and labels live inside the surface they serve (over
  the dark foreground of the photo, inside the card), never dangling
  under it in dead space.
- Premium = one card anatomy repeated with discipline: full-bleed
  surface, in-surface info zone (title + price on one line, two-line
  description, tag pills, action), same rhythm every time. "Attention
  to this type of stuff matters and goes a long way."
- Layout discipline underneath the material: two clear zones (artwork
  top, information below), one aligned icon/name/action row, quiet
  structured info lines. "Appropriate layout and proper design, as
  well as alignment and information."
- Every card-like NCOM surface — files, window previews, notifications,
  browser tabs — shares one anatomy with in-surface info zones.
- A count is stated once. No instruction text in the UI ("Click a
  folder to open it" is a defect). No dead grid slots.

### 4. Layering — stack with discipline, or bleed into one surface
- Stacked layers each know their job and stay in their zone (player
  card: artwork, glass artist pill, glass circles, progress, transport
  — five layers, never crowded).
- Or merge layers: artwork cut into a soft blob bleeding into the
  card's gradient, image and card one surface (blob player pick).
- Never leave elements stranded in dead space.

### 5. Depth — a focal plane, and a clock inside the scene
- Depth of field as a UI tool: the foreground card stays sharp and lit;
  what is behind it is pushed back with a subtle blurred shadow or soft
  illumination wash. Depth is felt, not announced. NCOM window focus:
  active window crisp and lit, background falls off into gentle
  blur-shadow (real compositor blur, not a dimming hack).
- The desktop clock lives *inside* the parallax scene, between the
  wallpaper layers, so foreground drifts in front of the numerals
  (parallax clock picks). Giant clean numerals, date quiet underneath,
  one small info line at most. "A clean, handsome clock that's properly
  sized as well as legible and very attractive that is simple, not
  cluttered, yet useful."
- Dark scenes: numerals become thin glowing glass digits rising out of
  the horizon, glow gathering at the base; a disciplined info column
  (date, weather, battery) kept out of the scene's way.
- **One clock only.** A bar clock competing with the scene clock is
  "a little messy" — the scene clock is THE clock; the bar loses its
  time/date. Clock contrast is scene-adaptive: sample sky luminance
  (bright sky = deep saturated glyphs, dark sky = luminous
  white/accent, soft shadow). Glow is baked into the glyph render,
  never offset ghost copies.
- **No fake movement.** Idle breathing and ghosted glow copies were
  rejected ("I really don't like the fake subtle movement"). Motion
  comes from the PC's own hardware or does not happen: no
  mouse-as-gyro, no iPhone-as-sensor. This HP 15-fd0083wm has no
  working accelerometer/gyro (ISH hw-start fails, zero IIO sensors,
  no firmware blob), so wallpaper and clock stay static; a USB IMU
  is the only real-tilt route and is her purchase call.

### 6. Adaptation — the system answers the scene
- "Depending on the background and theme, the person has the system
  natively adjusts with elegancy to the theme design." Not ten themes
  in a settings page: one system with taste, sampling its palette and
  light from the scene itself. Layout and material rules never change;
  tint, glow color, glow intensity, blur softness, and shadow depth do.
- Ethereal bright: glass goes lighter and milkier, illuminations
  gentler, edge-glow tinted from the scene's pastel palette.
- Cyber/Blade Runner: glass goes dark and smoky, illumination turns
  selective and neon, glow lives on specific elements with blurred
  spill.
- Ghibli/painterly: glass softens (more blur, gentler reflections,
  pastel tints sampled from the painting) — and system states live
  inside the scene's mood: "No Internet" as a quiet moment in the
  world, not a sterile dialog slapped over it. The scene is the system.
- Hopeless beauty (pick 21): softer, tuned-down scenic tones that take
  full advantage of scenic energy; emission and immersive-lighting
  colors sampled from the soft skyline/background lighting, softened
  and turned down.
- **Any background works (pick 20, the shitpost stress test).**
  Adaptation is palette sampling, not a curated theme list: a bright
  vibrant shitpost wallpaper gets bright design and liquid glass with
  slight bluish glow, "despite the silliness of the background, it
  dynamically adjusts to work with the elements."
- Mechanism: sample the composited wallpaper's dominant palette and
  luminance at load; derive accent, glass tint, glow character.
  Proven in miniature by `parallax_clock_proof.py` (scene-sampled
  accents: ice blue, solar gold, rose pink from the real Nebula pack)
  and shipped in `ncom-wallpaper` (accent + sky-luminance contrast).

## Measured glass criteria (ncom-files spec, 2026-12-11)

Impressions misled; pixels did not. The Kotlin build's remaining
flatness was measured, not vibes: Pictures' orange sun sampled
(255, 157, 86) while the front panel under it sampled (71, 80, 97) —
blue-grey, zero orange. The frost blurred, but the wash over it
killed content hue; her pick preserves hue zone by zone. Criteria
every glass build must pass (judged by the `measured-ui-verification`
skill's pixel tests):

- **Hue-preserving frost** — warm content reads warm through the
  front (R > B under the sun); neutral content stays near-neutral
  (|R−B| ≤ 20, saturation < 0.20); frost zones differ (centre warmer
  than left where the content is warmer).
- **Hard folder silhouette** — a real shoulder/tab with an edge step
  > 20 within 3px on both sides and the tab rising > 5% of card
  height above the left edge; blur only inside the silhouette, crisp
  1px top highlight. A soft blurred mound fails.
- **Full-bleed content** — content fills the back silhouette; the
  front frosts that same layer. No white-bordered card, no straight
  hairline edge spanning the card.
- **Honest empty state** — an empty folder's paper zone stays dark
  (luminance < 170); no blank papers pretending to be content.
- Reference geometry from a photo of a screen carries ±3–5%
  uncertainty; pixel samples are exact. A clean original (her board
  link) tightens the geometry — ask, don't guess.

## Hard anti-rules (her words, standing)
- No dashboards, ever. "Stay far away from fucking dashboards because
  nobody fucking likes dashboards, nor prototype looking shit." Real
  product UI only: browsers, desktops, apps, components, windows
  people live in.
- No generated images for design work. Real pins, her picks, real
  screenshots only, until she says otherwise.
- No invented logos or icons for real apps; real artwork or an honest
  placeholder. NCOM's own mark: white double-slash (two
  parallelograms); "NCOM Systems" is her company. Assets at
  `~/workspace/brand/ncom/`. Accrescent (purple crescent moon) is the
  dedicated APK app store that must function on the PC.
- No broken images, no crude mocks: examples must be accurate 1:1,
  visual and concrete.
- **1:1 layout fidelity.** "You have to make it as 1 to 1 accuracy of
  the layout and not a shitty ass costume." Proportions, spacing, and
  anatomy match the reference, verified side by side with
  measurements before claiming done. Jena takes full responsibility
  for fidelity; generous self-grading ("looks good" with no
  correlation to the reference) is the failure mode.
- **Build only what was asked.** "STOP PUTTING SHIT IN THAT I NEVER
  ASKED FOR" (sunset info). No unrequested features, info, or
  widgets; an addition goes in a question to Saidie, never into her
  system unasked.
- **Real programs only.** A decorative overlay is not UI building.
  Every surface is a working program: navigate, open, act.
- Window controls locked to their own window, never clipping through
  other windows or covering app buttons. Controls built into the
  system, not drawn as an overlay. The tab pill / arc / three-dots
  controls are the proven-good pattern — keep them.
- The mobile shell (OuijaBoard phone) is never front-and-center on
  the desktop; its bottom bar belongs to the mobile version only.
- Real is the default: live, connected to real data and real state.
  Fake/prototype only when she explicitly says so.

## What each pick demands of the build
| Pick | Build demand |
|---|---|
| Glass slab, edge emissions | Emissive edge bleed + dispersion fringe on glass elements (shell bar, dock, cards) |
| Glass folders, live previews | NCOM file manager: frosted folders, real file previews inside (thumbnail cache), open/close/zip animations |
| Daily memo folder card | Folder-card anatomy: dark silhouette, content peeking out, big confident numerals |
| Fanned amber glass cards | Card stacks with physical tilt/depth; window previews fan like objects |
| Disciplined profile card | Two-zone card anatomy, one aligned action row, quiet info lines |
| Shelf folders (texture/shadow) | Tactile materials + real cast shadows in files/launcher; objects in a lit room |
| Clean handsome clock | Type does the work; date quiet; one small line max |
| Parallax clock (light + dark) | Clock rendered as a middle wallpaper plane; glowing glass digits in dark scenes; one clock only |
| No useless space (×2) | In-surface controls/labels; one repeated card anatomy; every pixel earns its place |
| Layered players (×2) | Stack-with-zones or bleed-into-one-surface; media UI in the scene, not on it |
| Solid hero card | Tight edges + background shadow = physical solidity |
| Prism light | Elements refract/disperse/spill light into the scene (compositor glass, pushed further) |
| Depth-of-field card | Focus = focal plane: crisp lit foreground, blurred-shadow background |
| Ethereal / Cyber / Ghibli | Adaptive material: scene-sampled palette + light character; system states inside the mood |
| Shitpost stress test (20) | Adaptation by dominant-palette sampling works for any background; bright palette → bright design + bluish-glow glass |
| Hopeless beauty (21) | Emission colors sampled from soft skyline light, softened and tuned down; scenic energy carries the UI |
| Rocker switches (22) | Internal light/distortion inside physical elements, restrained — never FL Studio costume |
| Lifted icons (23, qualified) | Controls lifted off the surface: 3-D depth + cast shadow; take the lift, not the whole example |

## Shipped state and next builds (2026-12-11)
1. **Parallax clock — shipped live** in `ncom-wallpaper` (fontdue
   plane at factor 3.2, scene-sampled accent, sky-luminance contrast,
   glow baked into glyphs, breathing removed, base raised per her
   verdict). Ethereal-castle is the restored background; the Nebula
   water-drop and pastel-dawn were deleted outright — never restore.
2. **Glass folders — rebuilt as a real program** (`ncom-files-kt`,
   Kotlin/Skiko; see the `kotlin-skiko-native-ui` skill). Measured
   spec + pixel judge ready at
   `~/workspace/proactivity/ncom-files-measured-spec-2026-12-11/` and
   `ncom-files-ready-pack-2026-12-11/`; fix order awaits her pick:
   (1) glass mechanism, (2) papers/empty-state/artifact/count,
   (3) grid/shadow/chip.
3. **Adaptive material pass** — scene-sampled tint/glow on shell bar
   + dock glass, character derived from scene luminance/saturation
   (any background, pick 20), not a settings page.
4. **Focus depth-of-field** — compositor blur-shadow falloff behind
   the active window.
5. **Android-flavored surfaces** — pull Android Studio / Material 3
   Expressive (2026) as the spec source; the hybrid foundation lives
   in the `ncom-android-hybrid` skill.

## Direction blend (Saidie, 2026-12-12)

**HyperOS glass, One UI structure.** Material from Xiaomi HyperOS 4 "Soft Light
Glass" (backdrop blur, ambient/wallpaper tint, edge highlight, adaptive opacity,
tap-glow/drag-light, circles + pills + large squircles). Structure from Samsung
One UI 7/8 (viewing-area top / interaction-area bottom, grouped cards, bottom
dialogs/actions, split shade, Now Bar pill, margins ≥24dp, Samsung blue accents).
Not Google Material/Pixel. References: https://www.mi.com/global/event/2026/hyperos-2026/
and https://developer.samsung.com/one-ui. Research reports:
~/workspace/research_notes/xiaomi-hyperos-look-feel-20261212-1442/report.md and
~/workspace/research_notes/samsung-one-ui-7-8-look-feel-20261212-1436/report.md
(labeled approximations are not vendor specs).

## Originality principle (Saidie, 2026-12-12)

NCOM is a hybrid of its own: design concepts and look-and-feel inspiration from
HyperOS/One UI, implemented in original NCOM code. No copied vendor code, assets,
icons, fonts, logos, or names in the product — references guide proportions and
behavior, NCOM branding and implementation stay ours. (Same rule as the Accrescent
client: their name/logo are trademarks; NCOM-built surfaces carry NCOM branding.)

## This document on the PC (Saidie, 2026-12-12)

This file lives on the system itself so the design language travels with the
machine: Saidie's tastes, the hopeless-beauty principle, the measured glass
criteria, and every rule a build must pass. Any program, agent, or person
building NCOM UI reads this first. It is updated whenever Saidie's picks or
decisions change the language — dated, with her words quoted.

### Hopeless beauty

Pick 21's lesson, named by Saidie: scenic emission colors sampled from the
scene's own skyline and background lighting, softened and tuned down so the
scenic energy carries the UI. Beauty that comes from the scene itself — the
castle, the sky, the light already there — rather than decoration pasted on
top. The interface glows because the world behind it glows. When in doubt,
sample the scene; never invent a palette against it.

### Current direction (2026-12-12)

- Blend: HyperOS 4 Soft Light Glass material + Samsung One UI structure.
  Not Google Material. Original hybrid implementation; concepts as
  inspiration, no copied code/assets/logos/names.
- Top bar: slim scene-blended frost strip; white slashed NCOM logo top-left
  at the edge, aligned; small clock `12:30 | Dec 4 Tue 2026`; plain white
  glyphs right-aligned, no containers; battery percentage bar kept; no
  app-menu text; no desktop scene clock.
- Mobile: home indicator white swipe-up pill; icons never stretched or cut
  off; labels readable on any backdrop; viewing area top, interaction
  bottom; split shade; Now Bar pill.
- Every build passes the full_ui_audit skill: duplicates, off/stretched/
  misaligned, missing code, broken buttons, feature cross-check against
  Saidie's messages, assumption self-check.
