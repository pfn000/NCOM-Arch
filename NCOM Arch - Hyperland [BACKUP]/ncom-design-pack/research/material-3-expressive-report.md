# Android UI design 2025–2026 — look and feel for a 1:1 custom implementation

*Researched 2026-12-12. Primary = Google (m3.material.io, developer.android.com, blog.google). Secondary values are labelled **[secondary]** — usually transcriptions of Google's Compose token files / spec diagrams, because m3.material.io token tables are JS modules not present in fetched text. A live-browser attempt on the shape page rendered mostly blank, so evidence is `index` (crawls dated in Sources), not `verified live`, except where noted.*

## Summary — verdict

**“Matching Android UI 2026” concretely means: Material 3 Expressive (M3E) as shipped on Pixel in Android 16 QPR1 (Sept 2025), carried unchanged as the design language through Android 17 (shipped 16 June 2026), plus Android 17's windowing additions (App Bubbles / Bubble Bar / desktop) and Dec 2026 granular color controls.** There is no “M4” and no new 2026 design language: Google explicitly said M3E “isn't a new version of the system… this isn't ‘M4’” (https://m3.material.io/blog/building-with-m3-expressive, published 2025-05-13), and Gemini Intelligence (announced May 2026) “comes with an updated design language that builds upon Material 3 Expressive” (https://blog.google/products-and-platforms/platforms/android/gemini-intelligence/).

The five things that make it read as 2026 Android rather than generic M3, in priority order:

1. **Spring physics motion everywhere** (expressive scheme, spatial overshoot), replacing easing+duration.
2. **Shape contrast + morphing**: 10-step corner scale up to 48dp/full, round↔square morph on press/select, 35-shape library for hero/decorative moments, grouped items with small *inner* corners.
3. **Dynamic, vibrant tonal color** from wallpaper/source color, surface-container layering (not shadows/elevation tint), emphasized type for selected/unread/primary.
4. **Blurred, springy system surfaces**: notification shade/QS blur with elastic dismissal, resizable QS tiles, Live Updates (status-bar chip + top of shade + lock screen), predictive back previews.
5. **New component set**: flexible (shorter) nav bar, expanded nav rail replacing drawer, docked/floating toolbars replacing bottom app bar, button groups, split buttons, FAB menu, loading indicator (shape-morph), wavy progress, thick sliders with a thin vertical-bar handle.

If you implement only tokens (shape/type/color/springs) + nav bar/rail + shade/QS/lock screen + gesture pill + predictive back, you will match; the rest is component-level fidelity.

---

## Findings

### 1. Material 3 Expressive

**What / when.** Announced 13 May 2025 (https://blog.google/products-and-platforms/platforms/android/material-3-expressive-android-wearos-launch/): “more fluid, personal and glanceable”, builds on Material You, springy animations, blurred shade, customizable Quick Settings, Live Updates, updated dynamic color, responsive components, emphasized typography; coming to Android 16 + Wear OS 6, Pixel first “later this year”. Android 16 itself launched 10 June 2025 and only “lays the foundation” for M3E, with “more Material 3 Expressive design updates… later this year” (https://blog.google/products-and-platforms/platforms/android/android-16/). Pixel 10 was first to ship with it (Aug 2025), then it rolled to Pixel 6 and newer in Sept 2025 (https://blog.google/intl/en-in/products/hardware/material-3-expressive-updates-in-the-latest-pixel-drop/ — “starting today, Material 3 Expressive is coming to Pixel 6 and newer”, 04 Sep 2025; secondary sources date QPR1 stable 3 Sept 2025 **[secondary]** https://techstuffs.net/android-16-material-3-expressive-release-date/).

**Principles / difference from base M3.** M3E = “a set of new features, updated components, and design tactics for creating emotionally impactful UX”; 14 new/updated components; most-researched update since 2014 (46 studies, >18,000 participants; key elements spotted up to 4× faster) (https://m3.material.io/blog/building-with-m3-expressive). Seven tactics, verbatim in substance: (1) variety of shapes / round-square tension, (2) rich nuanced color mixing primary/secondary/tertiary + surface tones, (3) guide attention with emphasized typography, (4) contain content for emphasis (brightest surface, ample space), (5) fluid natural motion / shape morph, (6) component flexibility incl. foldable/large-screen canonical layouts, (7) combine tactics for 1–2 hero moments only (same source). Base M3 (Material You, Android 12) already had dynamic color, tonal surfaces, pill active indicators, fully-rounded buttons; M3E adds springs, emphasized type, expanded shapes, vibrant color use, and the new components below, and *deprecates*: baseline nav bar, bottom app bar, navigation drawer (use expanded rail), segmented buttons (use connected button group).

#### Shape system
Corner-radius scale, 10 steps (primary, https://m3.material.io/styles/shape/corner-radius-scale):

| Token | None | Extra-small | Small | Medium | Large | Large-increased | Extra-large | XL-increased | Extra-extra-large | Full |
|---|---|---|---|---|---|---|---|---|---|---|
| Radius | 0dp | 4dp | 8dp | 12dp | 16dp | 20dp | 28dp | 32dp | 48dp | fully rounded |

- Symmetric or asymmetric corners from same scale; grouped items (menus, split buttons) use small **inner corners** (same source).
- Optical roundness for nesting: `inner radius = outer radius − padding` (e.g. 48−14=34dp) (same source).
- **35-shape library** for decorative elements (image crops, avatars) with built-in **shape-morph** animation between shapes; morph uses expressive motion by default; used in standard button group + loading indicator (https://m3.material.io/blog/building-with-m3-expressive; https://m3.material.io/styles/shape/shape-morph). Individual shape names were not enumerated in fetched primary text — see Could-not-verify.
- Buttons default to **full** radius; remapping a component to another scale step is the sanctioned customization (shape page).

#### Color system
- **Dynamic color**: single source color (wallpaper or in-app content) → 5 key colors (primary, secondary, tertiary, neutral, neutral-variant) → tonal palettes (tones 0–100 in 10s, plus 95/98/99) → tones assigned to color roles, light+dark; powered by Material Color Utilities / HCT (hue-chroma-tone) (https://m3.material.io/styles/color/system/how-the-system-works).
- **Roles** (semantic, tokenized, accessible pairings, min 3:1 for paired roles): primary/on-primary/primary-container/on-primary-container, secondary…, tertiary…, error…, surface, surface-dim, surface-bright, surface-container-lowest/low/(default)/high/highest, on-surface, on-surface-variant, outline, outline-variant, inverse-surface/on-inverse-surface/inverse-primary, scrim, shadow, plus fixed accent roles (https://m3.material.io/styles/color/roles). Example assignment: primary40 → primary role, primary100 → on-primary (color-system page). Tone-based surface-container roles replaced elevation-tint surfaces (https://m3.material.io/blog/material-3-compose-1-3).
- **Contrast levels**: standard (default) / medium (min 3:1) / high (7:1 for essential content), applied to light+dark automatically if you use roles (color-system page).
- M3E change is *usage*, not new roles: “expanded range of colors… sharpen hierarchy”, mix primary/secondary/tertiary, surface-tone layering for grouping (expressive blog). Dec 2026 adds hue slider + intensity natural/soft/bright/bold (see §6).

#### Typography
One scale, **15 baseline + 15 emphasized** styles, Display Large → Label Small; emphasized = higher weight + minor tracking adjustments, used *with* baseline for selection/actions/headlines/unread; components don't use emphasized by default — swap token `md.sys.typescale.display-large` → `md.sys.typescale.emphasized.display-large`. Brand typeface for Display/Headline, plain for Body/Label; **Roboto default for both** (Roboto Flex suggested) (https://m3.material.io/styles/typography/type-scale-tokens).

Numeric scale **[secondary — consistent transcriptions of the primary token table: https://github.com/pipster439/md3e-frontend/blob/HEAD/references/typography.md and https://pub.dev/documentation/material_design/1.8.1/material_design/M3EmphasizedTypeScale-class.html]**:

| Role | Size/line (sp) | Baseline wt | Emphasized wt |
|---|---|---|---|
| Display L/M/S | 57/64, 45/52, 36/44 | 400 | 500 |
| Headline L/M/S | 32/40, 28/36, 24/32 | 400 | 500 |
| Title L | 22/28 | 400 | 500 |
| Title M/S | 16/24, 14/20 | 500 | 700 |
| Body L/M/S | 16/24, 14/20, 12/16 | 400 | 500 |
| Label L/M/S | 14/20, 12/16, 11/16 | 500 | 700 |

Emphasized never changes size/line-height (no reflow). Tracking is near-zero except body/label small styles (0.1–0.5) **[secondary, same sources; minor disagreements on exact tracking — flag]**.

#### Motion
**Motion-physics system (May 2025) replaces easing+duration** (https://m3.material.io/m3/pages/motion-overview/). Two schemes: **expressive** (default/opinionated, overshoots/bounces, hero + key interactions) and **standard** (minimal bounce, utilitarian). Springs = stiffness + damping (1.0 = no bounce) + initial velocity; handle interruption/retargeting. Tokens: `md.sys.motion.spring.<fast|default|slow>.<spatial|effects>`; spatial = position/rotation/size/corner-radius (overshoots), effects = color/opacity (no overshoot). Fast = small components (switches, buttons), default = partial-screen (bottom sheet, expanded rail), slow = full-screen. All component motion driven by expressive fast spatial + fast effects tokens (same source).

Spring parameters **[secondary — Compose `ExpressiveMotionTokens`/`StandardMotionTokens` transcriptions, mutually agreeing: https://github.com/pipster439/md3e-frontend/blob/HEAD/references/motion.md, https://www.expressivecss.com/css-transitions.html]**:

| Token | Expressive damping / stiffness | Standard damping / stiffness | Approx settle **[secondary]** |
|---|---|---|---|
| fast spatial | 0.6 / 800 | 0.9 / 1400 | ~360–380ms, ~9.5% overshoot |
| default spatial | 0.8 / 380 | 0.9 / 700 | ~435–460ms, ~1.5% |
| slow spatial | 0.8 / 200 | 0.9 / 300 | ~600–620ms |
| fast effects | 1.0 / 3800 | same | ~150–170ms |
| default effects | 1.0 / 1600 | same | ~231–260ms |
| slow effects | 1.0 / 800 | same | ~327–350ms |

Legacy M3 easing (for non-spring surfaces / web fallback) is commonly `cubic-bezier(0.2,0,0,1)` emphasized **[secondary]** — do not use it as the primary system; springs are the 2026 feel. Note one secondary warning: MDC-Android Views XML documents the *standard* values; only Compose carries expressive values **[secondary]**.

#### Component updates (primary unless labelled)
- **Buttons**: default + toggle variants; elevated/filled/tonal/outlined/text; XS/S/M/L/XL sizes; round or square; shape morphs when pressed and when selected; small padding now 16dp (24dp legacy not recommended); default (small) 40dp tall, fully rounded, 20dp icons (https://m3.material.io/components/buttons). Sizes **[secondary]**: heights XS 32 / S 40 / M 56 / L 96 / XL 136dp; square corners 12/12/16/28/28dp; pressed corners 8/8/12/16/16dp; icon 20/20/24/32/40dp (https://github.com/pipster439/md3e-frontend/blob/HEAD/references/components/action.md).
- **Icon buttons**: five sizes, round/square, width variants, morph rounder→squarer on press, toggle flips resting shape round↔square (https://m3.material.io/components/icon-buttons/specs).
- **Button groups**: standard (adjacent buttons change width/shape/padding on press/select — shape morph) + connected (replaces segmented buttons; 2dp inner padding, inner corners XS4/S8/M8/L16/XL20dp); standard inner padding XS18/S12/M8/L8/XL8dp to preserve 48dp targets (https://m3.material.io/components/button-groups/specs).
- **Split buttons**: new; leading action + trailing menu button that spins 180° inward and morphs; XS–XL; elevated/filled/tonal/outlined; 2dp gap; inner corner XS/S/M 4dp, L 8dp, XL 12dp; uses *standard* motion for the rotation (https://m3.material.io/components/split-button, /specs, /guidelines).
- **FAB / extended FAB / FAB menu**: FAB menu new (2–6 items, close button always 56dp, 16dp FAB margins, 4dp FAB↔menu gap recommended) (https://m3.material.io/components/fab-menu/specs). FAB sizes **[secondary]**: 56dp/16dp corner/24dp icon; medium 80dp/20dp/28dp; large 96dp/28dp/36dp; small 40dp deprecated (action.md above; https://www.expressivecss.com/floating-action-button.html — note icon-size disagreement 26 vs 28dp for medium).
- **Navigation bar**: new **flexible** bar replaces baseline — shorter, horizontal items in medium windows, active label color secondary (was on-surface-variant); 3–5 destinations, compact <600dp (also medium); pill active indicator, filled icon when selected, no shadow (https://m3.material.io/components/navigation-bar). Baseline height 80dp / indicator 64×32dp, flexible ~64dp **[secondary]** (https://saglitz.com/design/android-patterns).
- **Navigation rail**: collapsed (3–7 items, leading edge, menu + FAB on top) and **expanded** (standard/modal, opens from menu icon, replaces drawer); selected icon fills + active indicator; container fill optional with ≥3:1 contrast (https://m3.material.io/components/navigation-rail/guidelines). Collapsed ~96dp, expanded ~220dp **[secondary]** (saglitz). **Navigation drawer no longer recommended** — use expanded rail; drawer container 360dp, 16dp end corners, 56dp active indicator (https://m3.material.io/components/navigation-drawer/specs).
- **App bars**: search / small / medium-flexible / large-flexible; medium+large collapse to small on scroll; same color as background, fill contrasting color on scroll; search container grows to 312dp then 50% (https://m3.material.io/components/app-bars/guidelines). Heights small 64 / medium 112 / large 152dp **[secondary]** (saglitz; also measured https://docs.modaal.dev/articles/screen-design-constraints).
- **Toolbars**: new **docked** (replaces bottom app bar, shorter) + **floating** (horizontal/vertical, can pair with FAB); standard (surface-container) or vibrant (primary-container); default 64dp high, min 16dp outside padding; don't show with nav bar (https://m3.material.io/components/toolbars, /specs).
- **Cards**: 12dp corner radius, 16dp left/right padding, ≤8dp between cards (https://m3.material.io/components/cards/specs). (Grouped/connected card lists with inner corners are a Pixel Settings pattern **[secondary]**, not in fetched card spec.)
- **Chips**: assist/filter/input/suggestion; expressive filter+input variants; 8dp gap, 48×48dp targets, trailing-icon target 48dp, multi-action min width 88dp, leading image 24dp vs icon 18dp (https://m3.material.io/components/chips/guidelines). Chip height 32dp, 8dp corners is the long-standing M3 spec **[secondary — not in fetched primary text]**.
- **Sliders**: XS–XL track heights 16/24/40/56/96dp; track shape 8/8/12/16/28dp; handle width 4dp (thin vertical bar), handle heights 44/44/52/68/108dp; inset icon M/L 24dp, XL 32dp; value indicator 48×44dp; gap between active/inactive track + stop indicators for 3:1 non-text contrast (https://m3.material.io/components/sliders/specs, /guidelines). This thick-track/thin-handle look is *the* QS brightness/volume signature.
- **Switch**: track 52×32dp full-round, 2dp outline; handle 16dp unselected / 24dp selected-or-with-icon / 28dp pressed; 48dp target (https://m3.material.io/components/switch/specs).
- **Progress indicators**: linear + circular, flat or **wavy** active track (wavy = expressive, increases container height), configurable track height, 4dp stop dot, ≥3:1 contrast, circular 24–240dp (https://m3.material.io/components/progress-indicators, /guidelines).
- **Loading indicator**: new; shape-morphing active indicator, contained (circle container, on-primary-container) or uncontained (primary); default 48dp (shape container 38dp), range 24–240dp; replaces indeterminate circular for <5s waits; used in pull-to-refresh (https://m3.material.io/components/loading-indicator, /guidelines, /specs).
- **Menus**: new expressive **vertical menus** (round corners, shape/color change on selection, 3:1 selected-vs-unselected, shape-morph focus between submenus) vs baseline menu (112–280dp wide, 4dp corners, 48dp items, 12dp padding, 24dp icons) (https://m3.material.io/components/menus/specs).

### 2. Android 16 / 17 system UI

**Timeline (primary):** Android 16 stable 10 June 2025 (blog.google/android-16); M3E system UI on Pixel 10 Aug 2025, Pixel 6+ Sept 2025 (Pixel Drop, above); Android 17 stable 16 June 2026, Pixel first (https://blog.google/products-and-platforms/platforms/android/android-17-features/); Android 17 December release 1 Dec 2026 (https://blog.google/products-and-platforms/platforms/android/android-17-december-2026-release/). OEM skins vary — Pixel is the reference implementation; do not claim Samsung etc. match 1:1.

- **Status bar**: transparent/edge-to-edge is mandatory for apps targeting Android 16 (opt-out removed) (https://developer.android.com/about/versions/16/behavior-changes-16); system icons adapt light/dark to content. Live Updates appear as a **chip in the status bar** (https://developer.android.com/develop/ui/views/notifications/live-update). Exact status-bar height is device/cutout-dependent (measured ~50.3dp on Pixel 8 incl. cutout, 24dp gesture-nav inset **[secondary]** https://docs.modaal.dev/articles/screen-design-constraints) — implement from insets, never hardcode.
- **Notification shade**: subtly **blurred background** for depth; dismissing a notification makes neighbours subtly respond to the drag + haptic rumble on snap-off; same springiness in recents, volume slider, flinging the shade (blog.google M3E launch). Auto-grouping per app, compact vs full lock-screen notification views, pill-shaped shade action buttons **[secondary]** (https://techstuffs.net/android-16-material-3-expressive-release-date/).
- **Quick Settings**: customizable, **resizable tiles** (half-size icon-only tiles; up to 16/page **[secondary]**), grouped tile categories in edit mode, rectangular brightness slider with prominent handle, tile icon in circle when off / rounded-rect when on **[secondary]** (techstuffs; https://www.gadgets360.com/mobiles/news/android-16-release-qpr1-beta-1-google-os-features-8469078). Primary confirms only: customize QS to fit more actions e.g. Flashlight/DND (M3E launch blog) + “sleek redesign for your most-used Quick Settings” (Pixel Drop).
- **Lock screen**: Live Updates front-and-center; Live Effects wallpaper animations (shapes/weather), new clock styles **[secondary for clock styles]** (Pixel Drop blog; techstuffs). Android 17 Dec: hearing-aid controls on lock screen (primary, Dec blog).
- **Home screen / launcher**: automatic themed icons in Android 16 (https://DEVELOPER.ANDROID.COM/about/versions/16/summary); app drawer as a sheet, new grid sizes, At-a-Glance sizes **[secondary]** (techstuffs/gadgets360). Android 17: option to hide app names on home screen; long-press icon → App Bubble (primary, Android 17 blog).
- **Recents**: springy dismiss (primary, M3E blog); uniform grid + pill-shaped options button over previews on large screens **[secondary]** (gadgets360).
- **Gesture navigation + home indicator**: swipe up from bottom = home, swipe up + hold = recents, edge swipe = back (long-standing; predictive-back docs assume gesture nav, https://developer.android.com/codelabs/predictive-back?authuser=1). AOSP dimens: navigation_bar_height 48dp, gesture height = same, larger gesture height 80dp, taskbar frame 60dp, status-bar icon 22dip (https://cs.android.com/android/platform/superproject/+/master:/frameworks/base/core/res/res/values/dimens.xml — primary AOSP, but generic, not Pixel-tuned). **Exact pill width/height/color could not be verified from primary sources** — visually it is a short, thick, fully-rounded bar centred at the bottom, contrasting with content (white on dark / dark on light, translucent over apps), sitting inside a ~24dp gesture inset **[secondary measurement, modaal]**. A common builder approximation (~108×4–5dp) is **unverified** — flag, don't present as spec.
- **Predictive back**: preview destination while swiping; back-to-home (window shrinks toward home icon), cross-activity, cross-task animations; enabled by default for apps targeting Android 16; Android 16 adds 3-button-nav predictive back + observer/finish callbacks (https://developer.android.com/about/versions/16/features; https://developer.android.com/develop/ui/compose/system/predictive-back-setup). Cancel by reversing swipe — animation must be scrubbed by gesture progress, not timed.
- **Live Updates / progress notifications**: Android 16 `Notification.ProgressStyle` (segments + milestone points) for rideshare/delivery/navigation; promoted notifications rank top of shade, show on lock screen + status-bar chip; must be ongoing, user-initiated, time-sensitive, standard/BigText/Call/Progress/Metric style, no custom RemoteViews (https://developer.android.com/develop/ui/views/notifications/live-update; https://developer.android.com/develop/ui/compose/notifications/progress-centric). Android 17 adds **MetricStyle** (health/fitness, timers, travel) + semantic colors (safety/danger/caution) (https://developer.android.com/about/versions/17/summary).
- **Widgets**: fill host grid bounds (rectangular widgets hit all 4 edges for top tier), 48×48dp touch targets, accurate picker previews, rearrange—don't linearly scale—on resize (https://developer.android.com/docs/quality-guidelines/widget-quality?hl=en&authuser=1030075090). Glance canonical samples use 12–16dp widget padding, 16dp image/item corners (developer.android.com Glance sample code, search index). Create-My-Widget (Gemini-generated widgets) announced May 2026 **[secondary]**.
- **Desktop / large screen**: Android 16 desktop windowing (with Samsung, later in 2025) + custom keyboard shortcuts + taskbar overflow (blog.google/android-16). Android 17: mandatory resizability on large screens (sw>600dp, no opt-out when targeting API 37), App Bubbles, Bubble Bar in taskbar on tablets/foldables, interactive desktop PiP (https://developer.android.com/blog/posts/android-17-is-here).

### 3. Iconography
- **Material Symbols** is the current set (variable font, Apr 2022; Material Icons classic/no longer updated): Outlined/Rounded/Sharp; axes optical size 20–48 (default 24), weight 100–700 (default 400), grade −50–200 (default 0; −50 for light-on-dark), fill 0–1 (default 0) (https://github.com/google/material-design-icons — Google's repo). Android system UI reads as Rounded/Outlined, 24dp default, filled (FILL 1) + emphasized label for selected nav destinations (nav-bar accessibility guidance via search index: filled icon + bold label selected, outlined + medium unselected).
- **Adaptive app icons**: foreground+background (+monochrome) layers 108×108dp; inner 72×72dp in masked viewport; outer 18dp/side reserved for parallax/pulse; mask defined by device config (Pixel = circle; others squircle/rounded-square) (https://developer.android.com/reference/android/graphics/drawable/AdaptiveIconDrawable.html). Safe zone 66×66dp, logo 48–66dp **[secondary, consistent]** (https://www.2140s.com/guides/android-adaptive-icons/).
- **Themed icons**: monochrome layer tinted by wallpaper/theme (since Android 13); Android 16 automatically themes icons lacking a monochrome layer (developer summary, above; QPR2 detail **[secondary]**).
- Launcher displayed icon size/grid: not specified in fetched primary sources (launcher-dependent; grid sizes expanded in QPR1 **[secondary]**). Builder default: ~56–64dp icon in a ≥72dp cell with label-medium (12sp) below, or no label (Android 17 option) — **approximation, flag**.

### 4. Spacing / layout
- **Touch targets ≥48×48dp** regardless of density (https://m3.material.io/foundations/layout/grids-spacing/density; widget quality page).
- **Density**: scale 0/−1/−2/−3, each step −4dp component height, horizontal spacing unchanged; opt-in only, never below 48dp targets by default (density page).
- **Window size classes** (width): compact <600dp, medium 600–839, expanded 840–1199, large 1200–1599, extra-large ≥1600dp; height compact <480, medium 480–899, expanded ≥900dp (https://developer.android.com/develop/adaptive-apps/guides/use-window-size-classes).
- **Margins/spacers**: medium, expanded, large/XL layouts 24dp margins + 24dp pane spacer; expanded fixed pane 360dp, large/XL 412dp (https://m3.material.io/foundations/layout/breakpoints/medium, /expanded, /large-extra-large). Compact margin 16dp is the standard M3 value **[secondary — not in fetched primary text, but corroborated by component padding: cards/toolbars/FAB all 16dp]**.
- Navigation by breakpoint: compact = nav bar; medium = nav rail (or flexible nav bar horizontal) single-pane; expanded+ = nav rail (collapsed/expanded), two-pane list-detail/supporting-pane (canonical layouts, https://developer.android.com/develop/ui/views/layout/canonical-layouts). Foldables: treat unfolded as medium/expanded, hinge-aware pane split; Android 17 foldable gaming 50/50, Dec 2026 split-screen top window handle **[secondary for handle]**.

### 5. Implementable look-and-feel + Keep/Adopt checklist

Token table (dp = px at 1× for a web/desktop builder; sp = dp for type):

| System | Tokens |
|---|---|
| Corner radii | 0 / 4 / 8 / 12 / **16 (cards, FAB)** / 20 / **28 (sheets, dialogs, large FAB)** / 32 / 48 / full (buttons, chips, pills, switch, nav indicator) |
| Springs | expressive fast-spatial ζ0.6 k800; default-spatial ζ0.8 k380; slow-spatial ζ0.8 k200; effects ζ1.0 k3800/1600/800 **[secondary numbers, primary system]** |
| Type | Roboto; body 16/14, title 22/16, headline 32/28/24, display 57/45/36; emphasized = +1 weight step (400→500, 500→700) |
| Color | dynamic tonal roles; surface-container ladder for layering; primary-container for FAB/selected; secondary-container for nav indicator/tonal buttons; outline-variant hairlines; no drop shadows on bars (shadow only FAB/elevated) |
| Sizes | button S40/M56; FAB 56/80/96; nav bar ~64 flexible (80 baseline); app bar 64/112/152; toolbar 64; slider track 16–96 (QS ≈ M/L); switch 52×32; icon 24 (20 in buttons); target 48 |
| Spacing | 4dp grid; 16dp compact margin/padding; 24dp medium+ margin; 8dp chip/card gaps; 2dp connected-group/split gap |

Keep/Adopt mapping (P0 = identity, P1 = fidelity, P2 = delight):

| Element | Phone shell | Desktop bar | Launcher | App drawer | Priority |
|---|---|---|---|---|---|
| Dynamic color roles + surface-container layering, light/dark, contrast levels | Adopt | Adopt (bar = surface-container) | Adopt (themed icons) | Adopt | P0 |
| Expressive springs (spatial overshoot, effects no-overshoot) | Adopt everywhere | Adopt (window/taskbar motion) | Adopt (open/close, icon press morph) | Adopt | P0 |
| Shape scale + round↔square morph, inner corners | Adopt | Adopt (taskbar pills, menus) | Adopt (icon mask circle/squircle) | Adopt (grouped sheet, 28dp top) | P0 |
| Status bar transparent, adaptive icons, Live Update chip | Adopt | n/a (use top bar clock/status) | — | — | P0 |
| Gesture pill + swipe-up home / hold recents / edge back + predictive-back scrub | Adopt | Adapt: pill→taskbar/bubble bar | — | Swipe-up opens drawer | P0 |
| Shade + QS: blur, resizable tiles, thick slider/thin handle, elastic dismiss | Adopt | Adapt as control-center panel | — | — | P0 |
| Lock screen: big clock, compact notifications, Live Updates | Adopt | Lock screen equivalent | — | — | P1 |
| Flexible nav bar / expanded rail (not drawer/bottom app bar) | Adopt in apps | Rail = dock; bubble bar for floating apps | — | — | P1 |
| Button groups, split buttons, FAB menu, docked/floating toolbar | Adopt in apps | Toolbar = floating action bar | Long-press menu = vertical expressive menu | — | P1 |
| Loading indicator morph, wavy progress | Adopt | Adopt | — | — | P1 |
| 35-shape library hero moments (avatars, empty states, clock) | Adopt sparingly | Sparingly | Widget shapes | — | P2 |
| App Bubbles, desktop windowing, taskbar overflow (A16/17) | Bubbles on phone | Adopt fully | Long-press → bubble | — | P1 desktop / P2 phone |
| Hue slider + intensity natural/soft/bright/bold (Dec 2026) | Adopt in wallpaper/settings | Adopt | Adopt | — | P2 |

### 6. 2026 specifically — shipped vs announced vs rumored
- **Shipped**: Android 17 stable 16 June 2026 — Bubbles/Bubble Bar, Screen Reactions, foldable gaming, hide app names, expanded dark-theme control, mandatory large-screen resizability, MetricStyle Live Updates (blog.google/android-17-features; developer.android.com/blog/posts/android-17-is-here). Wear OS 7 alongside June Pixel Drop (https://blog.google/products-and-platforms/devices/pixel/june-2026-pixel-drop/). Android Auto full M3E refresh with widgets + edge-to-edge Maps, announced May 2026 (https://blog.google/products-and-platforms/platforms/android/android-in-cars-updates/) — rollout timing not verified.
- **Shipped (Dec 2026)**: Android 17 December release 1 Dec 2026 — hue slider, intensity natural/soft/bright/bold, per-app light/dark wallpaper themes, Auracast voice broadcast **in preview**, hearing-aid lock-screen controls (blog.google Dec release). Compose Material3 Expressive stable 1.5.0 + Material2 deprecated, Dec 2026 **[secondary]** (https://dev.to/marlonlom/jetpack-compose-material-3-expressive-is-stable-and-material-2-is-officially-deprecated-3m1d).
- **Announced / rolling out in waves**: Gemini Intelligence updated design language building on M3E, purpose-driven animation, Create My Widget; Pixel/Samsung first summer 2026, watch/car/glasses/laptops later (blog.google/gemini-intelligence). No published token changes found — treat as M3E + AI surfaces, not a new system.
- **Rumored / unverified**: any “M4”, Liquid-Glass-style redesign, or Android 18 design changes — no primary source found; secondary claims of glass/blur beyond shade blur are **not** Google-stated. Do not build to them.

## Could not verify (from primary sources)
- Exact gesture-pill dimensions/color/opacity; exact Pixel status-bar/QS-tile/launcher-icon displayed sizes; QS tile grid metrics (16/page, half-tiles are secondary).
- Numeric spring parameters, type-scale numbers, button/FAB/app-bar/nav-bar heights — primary pages exist but token tables weren't in fetched text; values above are labelled secondary transcriptions (mutually consistent, but re-check against Compose token files before locking).
- Names/geometry of the 35 expressive shapes; baseline (static) color hex values; chip height/corner; compact 16dp margin as a stated layout token.
- Whether Gemini Intelligence changes any visual tokens; Android Auto/Wear OS 7 exact rollout dates; OEM (non-Pixel) fidelity.

## Sources
Primary (index, read 2026-12-12; crawl dates as returned): https://m3.material.io/blog/building-with-m3-expressive · https://m3.material.io/m3/pages/motion-overview/ · https://m3.material.io/styles/shape/corner-radius-scale · https://m3.material.io/styles/shape/shape-morph · https://m3.material.io/styles/typography/type-scale-tokens · https://m3.material.io/styles/color/system/how-the-system-works · https://m3.material.io/styles/color/roles · https://m3.material.io/components/buttons · https://m3.material.io/components/navigation-bar · https://m3.material.io/components/navigation-rail/guidelines · https://m3.material.io/components/navigation-drawer/specs · https://m3.material.io/components/app-bars/guidelines · https://m3.material.io/components/toolbars · https://m3.material.io/components/cards/specs · https://m3.material.io/components/chips/guidelines · https://m3.material.io/components/sliders/specs · https://m3.material.io/components/switch/specs · https://m3.material.io/components/button-groups/specs · https://m3.material.io/components/split-button · https://m3.material.io/components/loading-indicator · https://m3.material.io/components/progress-indicators · https://m3.material.io/components/menus/specs · https://m3.material.io/foundations/layout/grids-spacing/density · https://blog.google/products-and-platforms/platforms/android/material-3-expressive-android-wearos-launch/ · https://blog.google/products-and-platforms/platforms/android/android-16/ · https://blog.google/products-and-platforms/platforms/android/android-17-features/ · https://blog.google/products-and-platforms/platforms/android/android-17-december-2026-release/ · https://blog.google/products-and-platforms/platforms/android/gemini-intelligence/ · https://developer.android.com/about/versions/16/features · https://developer.android.com/about/versions/17/summary · https://developer.android.com/develop/ui/views/notifications/live-update · https://developer.android.com/develop/adaptive-apps/guides/use-window-size-classes · https://developer.android.com/reference/android/graphics/drawable/AdaptiveIconDrawable.html · https://github.com/google/material-design-icons · https://cs.android.com/android/platform/superproject/+/master:/frameworks/base/core/res/res/values/dimens.xml

Secondary (labelled in text): techstuffs.net QPR1 timeline/QS details; gadgets360 QPR1 beta details; github md3e-frontend motion/typography/component transcriptions; expressivecss.com; saglitz.com pattern numbers; docs.modaal.dev measured insets; 2140s.com adaptive-icon safe zone; dev.to Compose 1.5.0 note.
