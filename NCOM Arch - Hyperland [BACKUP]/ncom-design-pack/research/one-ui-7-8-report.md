# Samsung One UI 7 and One UI 8 — Look and Feel for 1:1 Matching

Read 2026-12-12. Primary source of truth per mission update: Samsung Developer One UI Design Guidelines, https://developer.samsung.com/one-ui (verified live), and its Docs sub-pages (index reads, same date, unless noted). One UI 7/8-specific look is taken from Samsung Newsroom / Samsung support / Samsung-published changelogs where available; reputable secondary press is labeled **[secondary]** and measured/observed values are labeled **[approx.]**. Samsung's developer guideline pages carry no version date and largely describe the enduring One UI foundations, not a One UI 7/8 token dump — that gap drives most of "Could not verify."

## Summary — verdict

Matching One UI 7/8 is **not** "Android with rounder corners." It requires, in priority order:

1. **Reachability layout:** every app/settings screen split into a top *viewing area* (large, often center-aligned title, wide margins, nothing tappable) and a lower *interaction area* (grouped lists/cards, dialogs and primary actions pushed to the bottom). This is Samsung's defining structural signature and the opposite of Pixel's top-anchored app bars/search.
2. **Curves-and-circles geometry:** squircle app icons, pill buttons/sliders/search/Now Bar/battery, very large-radius grouped cards, circular QS toggles. One UI 7's own changelog phrase is a redesign of "buttons, menus, notifications and control bars… with curves and circles," plus "soft animations, and an innovative blur effect" (Samsung changelog via SamMobile/Android Authority, index).
3. **Split shade:** notifications (swipe top-left/elsewhere) and Quick Settings (swipe top-right) as separate blurred panels by default, horizontal swipe to switch, optional "Together" recombination.
4. **Now Bar / live notifications:** a pill at the bottom of the lock screen (between the two corner shortcuts), mirrored as a status-bar chip and at the top of the notification panel.
5. **Calm ground, saturated accents:** near-white/light-grey or true-black grounds, white/charcoal grouped cards separated by tone not shadow, one Samsung blue for system actions, and each app's icon color carried into that app. No wallpaper-derived tonal system recoloring everything (contrast Material You/M3 Expressive dynamic color).
6. **Blur+dim depth, soft shadow only for related layers** — Samsung's published visual-depth rule.
7. **Motion:** fast-start, gentle-settle, interruptible/non-linear app open-close that follows the finger and zooms into/out of the icon; published basic interpolator `[0.22, 0.25, 0.00, 1.00]`, 100–500 ms.

**One UI 8 is a refinement, not a second redesign.** Secondary consensus (SamMobile: "looks and feels almost identical to its predecessor"; Android Authority/SamMobile guide) and Samsung's own One UI 8 messaging (multimodal AI, form-factor UX, proactive suggestions) agree: keep the One UI 7 visual system, add adaptive lock clock, bordered QS sections, 90:10 split, Back Swipe Preview, floating notification/QS island on tablets, deeper Now Bar/Now Brief. Build One UI 7 geometry; layer One UI 8 behaviors.

**Deliberate divergence from Google Material 3 Expressive / Pixel:** Samsung = fixed brand blue + per-app saturated icon colors, squircle masks (Pixel: circle), bottom-anchored search/dialogs/actions, huge empty title zone, split shade, favorites tray with no mandatory Google search pill on home (7/8), grouped-card settings with Samsung's own taxonomy, edge panel + pop-up view + app pairs. Google M3 Expressive (Google, 13 May 2025) = dynamic color, emphasized/variable typography, springy shape-morphing components, customizable QS tiles, subtle shade blur, Pixel-first. Both now blur and round things; the *structure and color logic* are what read as Samsung vs Google.

Confidence: high on structure/surfaces/behaviors (primary + changelog + multiple secondary agree); medium on exact geometry (Samsung does not publish One UI 7/8 radii/sizes — values below are labeled approximations); low/none on exact blur radius, type scale, and spring constants (not published).

## Findings

### 1. One UI 7 vs 8, principles, divergence from Material 3 Expressive

**Versions.** One UI 7 = Android 15, debuted Galaxy S25 series Jan 2025, wider rollout from 7 Apr 2025 (Samsung Newsroom, index: https://news.samsung.com/global/samsung-announces-official-rollout-of-one-ui-7-starting-from-april-7). One UI 8 = Android 16, shipped Galaxy Z Fold7/Flip7 Jul 2025, rollout from 15 Sep 2025 starting Galaxy S25 (Samsung Newsroom, index: https://news.samsung.com/global/samsung-begins-official-rollout-of-one-ui-8-to-galaxy-devices ; interview: https://news.samsung.com/global/interview-when-foldables-meet-ai-behind-the-scenes-of-one-ui-8s-development).

**Stated philosophy.** Developer guidelines (verified live landing + index overview https://developer.samsung.com/one-ui/index.html): "create joyful and comfortable experiences"; four principles — 1 Focus on the task at hand, 2 Interact naturally (viewing area top / interaction area below, buttons in reach), 3 Be visibly comfortable (dark mode, variable font), 4 Make things responsive. One UI 7 layer (Samsung Newsroom beta/rollout, index: https://news.samsung.com/global/samsung-one-ui-7-beta-starts-to-roll-out-in-select-markets): "simple, impactful and emotive design," bold iconic choices, reduced clutter, simplified home, redesigned widgets/lock screen. Samsung Design (index: https://design.samsung.com/global/contents/one-ui-7/): "Essential Visual Elegance / Emotive Effects, Expansive Experiences / Beauty in Form and Function," "A New Look, Evolved from Essence" — marketing framing, few specs. One UI 8 layer (Newsroom interview, index): core concepts "multimodal AI, a form factor–optimized UX and a proactive personalized experience"; design concept "When Foldables Meet AI."

**What changed visually 7 → 8.** Little. [secondary] SamMobile (index: https://www.sammobile.com/news/samsung-one-ui-8-everything-to-know/): minor app changes, encircled buttons in pop-out menus (Gallery), new background blur, "almost identical." SamMobile guide (index: https://www.sammobile.com/news/complete-samsung-one-ui-8-guide-galaxy/): border around each QS section; Back Swipe Preview (edge back-swipe pulls window, previews previous). Samsung Newsroom One UI 8 (index, above): adaptive lock clock that "stretches and adapts" around faces/pets, customizable thickness/size/color; Now Bar on Flip FlexWindow + more third-party apps; AI Results View in Split/Floating View. [secondary] SamMobile tablet piece (index: https://www.sammobile.com/news/one-ui-8-makes-fundamental-ui-design-change-galaxy-tablets): on tablets notifications/QS become a floating island (center/left/right by swipe origin) instead of full-screen blurred sheet. [secondary] Android Authority (index: https://www.androidauthority.com/one-reason-to-download-one-ui-8-beta-multitasking-3562185/): 90:10 split, tap 10% strip to swap. Do **not** import One UI 8.5 leaks (floating pill bottom bars, 3D icons, bottom Settings search) — those are post-8 and would break a 7/8 match.

**Vs Google.** Google M3 Expressive (primary Google, index: https://blog.google/products-and-platforms/platforms/android/material-3-expressive-android-wearos-launch/): personalization core, dynamic color themes, responsive components, emphasized typography, natural springy animations, subtle shade blur, customizable QS, Pixel first. Practical contrast table:

| Axis | One UI 7/8 (Samsung) | M3 Expressive / Pixel (Google) |
|---|---|---|
| Color logic | Fixed Samsung blue system accent + saturated per-app colors; optional wallpaper Color palette, restrained | Wallpaper-derived dynamic tonal palettes recolor system+apps |
| Icon mask | Squircle (rounded square), colorful gradient/solid, white symbol | Circle mask; themed monochrome icons prominent |
| Screen structure | Viewing (top, empty, big title) / interaction (bottom) | Top app bar + search at top; content starts high |
| Search placement | Apps-screen Finder search at **bottom** (One UI 7); Settings search pill under large title | Search bar at top (home widget / drawer top) |
| Shade | Split notifications vs QS by swipe origin; grouped QS cards | Unified shade→QS (Pixel), tile grid, M3E customizable tiles |
| Live activity | Now Bar pill bottom of lock screen + status chip | At-a-glance / Live Updates chips, lock shortcuts |
| Settings | Grouped rounded cards on grey/black, Samsung taxonomy (Connections, Lock screen and AOD…) | Flat/grouped Material lists, Google taxonomy |
| Extras | Edge panel, pop-up view, app pairs, DeX, Good Lock | Desktop mode (Android 16, co-developed with Samsung per Google) |
| Motion signature | Interruptible icon-zoom, blur/dim layering, gentle settle | Spring physics, shape morphing |

### 2. Visual system

**Color.** Primary (index: https://developer.samsung.com/one-ui/color/system.html): rich solid colors; icon palette continues into the app (Phone green → call button/tab/scrollbar); calm colors in large areas, bright distinctive in small areas; gradients analogous (≤3 colors for icon backgrounds, https://developer.samsung.com/one-ui/iconography/color.html), bright vibrant icon backgrounds with white symbols. Published system blues: primary-dark contained-button background `#0072de` light / `#3e91ff` dark; primary `#0381fe` (FAB, sliders); activated control `#3e91ff` (checkboxes, toggles). [approx., secondary] grounds: light `#F6F6F6`-ish background / white cards; dark true black `#000000` / charcoal `#171717`-ish cards; secondary text grey ~`#737373` light. Treat hex grounds as observed, not Samsung-published tokens. Dark mode is a true-black OLED ground, not Material's dark-grey tonal surface ladder.

**Blur/translucency.** Primary (index: https://developer.samsung.com/one-ui/structure/visual-depth.html): blur+dim for unrelated new screen, shadow-only for closely related; blur even across background, always combined with light dim (light theme, "clean, bright, lively") or dark dim; never blur alone; too weak/strong both fail. In 7/8 this shows as frosted shade/QS over wallpaper/app, blurred folder/app-drawer backgrounds, translucent widgets (per-widget transparency setting, changelog). No published blur radius/opacity — [approx.] strong backdrop blur (~25–40px at phone density) + white/black dim overlay; tune by eye against screenshots, label as approximation.

**Corner radius / shape.** Samsung publishes almost nothing current. Older developer button example uses `18dp` corner radius (index search result for https://developer.samsung.com/one-ui/comp/button.html — note http in result; treat as legacy foundation, pre-pill era). One UI 7 changelog: curves and circles everywhere; menu cards visibly larger radius than One UI 6 [secondary SammyFans]. [approx. observed ranges, not Samsung specs]: grouped/settings/notification cards ~20–28dp; QS section cards ~24–32dp; dialogs/bottom sheets ~24–28dp top corners; buttons/search/sliders/Now Bar/battery = full pill (radius = height/2); QS toggle buttons = circle; app icons = squircle with corner ≈ 22–28% of icon size; widgets ~20–28dp, shape adjustable per widget. One secondary measurement claim (menu/notification ~18dp, up from ~12dp) conflicts with larger observed card radii — report disagreement; safest is the range above, verified visually per surface.

**Typography.** SamsungOne is Samsung's universal typeface (primary Newsroom design story, index: https://news.samsung.com/global/design-story-samsungone-the-new-universal-typeface-for-samsung): humanist, squared curves, angled terminals, prominent dots, wide weight range, 26 writing systems. **Caveat:** on Galaxy phones "Default" is the out-of-box font and SamsungOne is a selectable alternative (Samsung support, index: https://www.samsung.com/au/support/mobile-devices/download-different-font-on-my-samsung-phone/ ; [secondary] Android Authority One UI 7 font list: Default, Samsung One, Gothic Bold, Roboto). So a 1:1 default look is Samsung's default sans (Roboto-derived metrics in guidelines) with SamsungOne as the brand-correct option; do not claim SamsungOne is the shipped default. No published One UI 7/8 type scale found. [approx.] large viewing-area title ~28–34sp regular/medium center-aligned, collapsed app-bar title ~18–20sp, settings row title ~16–17sp, subtext ~13–14sp grey, QS/notification body ~14–15sp, icon labels ~11–12sp. Hierarchy by size/space more than heavy weight; bold is sparing (clock, numbers, selected states).

**Iconography.** Squircle mask for all apps (Samsung + third-party forced into same shape/size); bright solid or analogous-gradient background, bold white/front-facing symbol, minimal detail (developer icon color page, index, above). One UI 7 icons: more colorful, new metaphors, some skeuomorphic/gradient depth (Gallery rainbow flower, Camera lens-like) [secondary Android Authority hands-on, index: https://www.androidauthority.com/samsung-one-ui-7-beta-hands-on-3506502]. Icon color carries into app accents. [approx.] home icon visual size ~58–64dp in 4-column grid, smaller in 5-column; labels below, can be hidden (One UI 7 app/widget style setting). System glyphs (status/QS/settings) are filled, rounded, chunky — not Material's outlined style.

**Spacing/density.** Primary grid (index: https://developer.samsung.com/one-ui/layout/grid.html): ≥24dp left/right margins for interactive content (curved-edge avoidance), reject/grip zones. Basic layout (index: https://developer.samsung.com/one-ui/layout/basic.html): focus blocks (card/list/image), grouped lists. Density is airy at top, compact-but-large-target below; cards separated by ~8–16dp gaps [approx.], generous row height (~56–72dp settings rows [approx.]).

**Shadows/elevation.** Primary visual-depth page: soft, light, clean shadow; not 3D; avoid strong contrast; don't combine dim+shadow repeatedly. In practice elevation is mostly tone (white card on grey, charcoal on black) + blur/dim; floating elements (Now Bar, pop-up windows, FAB) get the only noticeable soft shadow.

### 3. System surfaces

**Status bar.** Clock left, notification/live-activity chip left-of-center (Now Bar chip shifted left of selfie camera [secondary]), status icons right, ending in One UI 7's **pill battery with percentage inside** (Samsung support, index: https://www.samsung.com/in/support/mobile-devices/charging-icon-changes-in-one-ui-7/ — battery icon+percentage integrated; charging shows numerically top-right, lock-screen charging at bottom). Icons are solid white/black by background, small and dense; no Pixel-style centered clock.

**Notification shade + Quick Settings.** Separate panels default (Samsung support, index: https://www.samsung.com/us/support/answer/ANS10002874/): swipe top-left = notifications, top-right = QS, horizontal swipe switches; Edit (pencil) → Panel settings → Together recombines. Notifications: grouped stack-of-cards, home-screen app icon on each notification, live notifications pinned top, conversations prioritized (developer basic structure, index: https://developer.samsung.com/one-ui/structure/basic.html). QS layout [secondary SammyFans, index: https://www.sammyfans.com/2024/12/19/samsung-one-ui-7-0-reinvented-quick-settings-panel/]: four reorderable sections — (1) two large Wi-Fi/Bluetooth pills with labels (tap icon toggles, tap label opens detail), (2) expandable toggle grid, 2 rows visible of circular icon buttons (labels largely removed in grid), swipe/scroll for more, (3) brightness + volume slider cards with small toggles (Eye comfort/Dark mode; sound mode/output), (4) SmartThings/Device control + Smart View pills. Whole sections drag-reorder in edit mode; individual toggles reorder inside grid. One UI 8 adds a border/outline around each QS section [secondary SamMobile guide]. Background = blurred/dimmed wallpaper or app. Media player card sits in shade/QS area as large rounded card [observed].

**Lock screen.** Large customizable clock (styles incl. animated, font/thickness/color, resize + drag position; One UI 8 adaptive wrap-around-subject clock), date/weather line, brief widgets under clock (battery, weather, calendar, Gallery, health), notification style options, **Now Bar pill bottom-center between two corner shortcut circles** (flashlight/camera default, customizable), swipe up on Now Bar to cycle activities, tap to expand. AOD shares clock style; charging pill bottom. (Changelog via SamMobile, index: https://www.sammobile.com/news/samsung-one-ui-7-features-improvements-changelog/?p=16595176 ; Samsung S25 page, index: https://www.samsung.com/sa_en/smartphones/galaxy-s25-ultra/.)

**Home / launcher.** Grids: One UI 7 supports **4×6 and 5×6 only** (Samsung support, index: https://www.samsung.com/ae/support/mobile-devices/why-has-the-home-screen-layout-changed-or-a-blank-space-appeared-after-updating-to-one-ui-7/; 4×5/5×5 dropped). Favorites tray (dock) bottom, up to 5 apps, no background pill by default, persists across pages; page dots above tray. Widgets redesigned, standardized sizes, per-widget shape/background/transparency; folders can enlarge to 2×2 and launch from enlarged folder. Icon size + label visibility adjustable. No forced Google search bar in 7/8 default (that's a later-version complaint). Long-press empty space → Wallpaper and style / Widgets / Settings bottom row; pinch to edit.

**App drawer (Apps screen).** Swipe up (or down) from home. **Alphabetical = vertical scroll** (new in One UI 7), **Custom order = horizontal pages** retained. **Finder search pill at the bottom** (moved from top for one-hand use, changelog). Drawer remembers scroll position [secondary Android Authority]. Background blurred wallpaper. Same squircle grid; 3-dot menu in search area for sort/settings [observed/secondary].

**Recents.** Horizontal paginated cards, 2–3 visible in a rolodex/carousel stack, current app pulled right on entry [secondary 9to5Google, index: https://9to5google.com/samsung-one-ui-7-android-15-update-changelog-everything-new/]. Tap app icon above card → split screen / pop-up view / app info (developer basic structure). Search bar + close-all at bottom area [observed]. Blurred home wallpaper behind.

**Gesture navigation.** Default: swipe-from-sides-and-bottom (side = back, up = home, up+hold = recents, swipe along bottom = switch app) with a thin centered gesture-hint bar (can hide). Legacy Samsung three-zone "Swipe from bottom" (three short hint lines: recents/home/back zones) hidden since 6.1, restorable via Good Lock NavStar (Samsung support, index: https://www.samsung.com/lb/support/mobile-devices/how-to-enable-swipe-gestures-swipe-from-bottom-gesture-hints-on-the-galaxy-s24/). Three-button option remains, Samsung order recents–home–back by default (reverse of Pixel). One UI 8 Back Swipe Preview [secondary].

**Edge panels.** Thin handle on right edge (position/size/transparency adjustable); swipe in → floating rounded panel over blurred/dimmed app: Apps edge (drag app out to split/pop-up), People, Tasks, Clipboard, Galaxy AI tools at top in One UI 7 (changelog). Developer basic structure confirms drag-to-pop-up/split.

**Pop-up view / multi-window.** Split screen with center divider circles (drag to resize, drag to edge to maximize; One UI 8 90:10 + tap-to-swap), pop-up floating windows with top toolbar (minimize to floating icon, split, fullscreen, close), resizable by corners/edges, minimized pop-ups combine per app (One UI 7 changelog). Large-screen developer guidance (index: https://developer.samsung.com/one-ui/largescreen-and-foldable/intro.html): up to 3 split + 5 pop-up simultaneously; multi-pane ratios 42:58 (600–960dp), 38:62 (≥960dp), 50:50 foldable; compact <600dp bottom nav, medium 600–840 rail, expanded ≥840 rail/drawer. Foldables (index: https://developer.samsung.com/one-ui/largescreen-and-foldable/designing_for_foldable.html): app continuity cover↔main, Flex mode content top / controls bottom, avoid crease. Layout for large screens (via developer search index): keep menu+content together, adjust grids, pop-overs instead of fullscreen, controls reachable (e.g. camera controls right side).

### 4. Signature components

- **Buttons:** pill contained (Samsung blue high emphasis, grey medium, flat text low — developer buttons foundation; One UI 7 pill geometry from changelog "curves and circles"). One button style per screen. Dialog buttons often two large pills side by side at bottom.
- **Toggles/switches:** pill track, white circular thumb; on = Samsung blue `#3e91ff` (published activated color) or app/palette color; off = grey. In settings rows, toggle at right edge (developer lists, index: https://developer.samsung.com/one-ui/comp/list.html). QS toggles are circular icon buttons instead (filled blue/color when on, dark grey translucent when off).
- **Sliders:** thick pill track with filled portion, large circular/pill thumb; brightness/volume in QS are fat horizontal pills you drag anywhere on; settings sliders similar with icon ends. Primary `#0381fe` published for sliders.
- **Cards:** grouped focus-block cards — white/charcoal, large radius, internal hairline dividers only between rows, section header small grey above card. This is the settings/notification/widget/Now Brief container.
- **Dialogs/bottom sheets:** choice/confirmation dialogs anchored **bottom** (developer dialog, index: https://developer.samsung.com/one-ui/comp/dialog.html), information/progress center; bottom pop-ups for menus (camera More modes, share, sort) with grabber, large top radius, blurred backdrop.
- **Menus:** long-press context = untitled dropdown card (developer dialog page); More-options (⋮) menu = floating rounded card, icon+text rows; pop-out menus in One UI 8 apps use encircled icon buttons [secondary SamMobile].
- **Search bar:** full pill, magnifier + hint text, light grey/white fill; Finder at drawer bottom, Settings search under large title, in-app search often expands from app-bar icon. Developer search (index: https://developer.samsung.com/one-ui/comp/search.html): autocomplete/predictive, recent/suggested terms before typing.
- **Settings list:** huge "Settings" viewing-area title collapsing to app bar on scroll, search pill, account/profile card, then grouped cards with colorful squircle/circle leading icons, title + grey subtext showing current value, chevron or toggle right; Samsung taxonomy (Connections, Connected devices, Modes and Routines, Sounds and vibration, Notifications, Display, Wallpaper and style, Lock screen and AOD, Security and privacy, Battery and device care, Advanced features…). Lists guidance: names ≤31 chars, subtext only if needed, sub-headers to chunk (developer lists).
- **App bar / bottom bar / bottom nav (developer foundations):** expandable app bar two states only (expanded viewing area ↔ collapsed), titles may differ per state; bottom bar max 5 icon+text actions, overflow to More; bottom navigation text-only tabs, <4 preferred, max 5, no swipe between tabs (index: https://developer.samsung.com/one-ui/comp/bottom-navigation.html , https://developer.samsung.com/one-ui/comp/bottom-bar.html). Note: shipping Samsung apps in 7/8 often use icon+label bottom tabs — foundation text is older; match shipping apps for 1:1, cite foundation for structure.
- **Galaxy AI visuals:** four-point sparkle icon (Galaxy AI mark) in toolbars/menus, gradient blue-violet shimmer in AI surfaces [observed; Samsung does not publish a sparkle spec found]; AI Select invoked from Edge panel, selects screen region → floating action card (Writing Assist, GIF, etc.); Now Brief = stack of large rounded briefing cards (weather/energy/commute/health) accessed via Now Bar/widget, card-deck swipe; Writing/Drawing Assist bottom sheets. Samsung S25/Newsroom confirm features; exact AI gradient values not published.

### 5. Motion / animation feel

Published (developer motion, index: https://developer.samsung.com/one-ui/motion/basic.html and https://developer.samsung.com/one-ui/motion/intro.html): motion shows cause/effect and depth; AOD elements move aside → lock screen → zoom to home; new interface foreground while old dims/blurs; basic motion accelerates quickly then slows, elements "gently settle"; interpolator `[0.22, 0.25, 0.00, 1.00]`; duration 100–500 ms by size/variance; linear only for transparency, ease-in for exits, ease-out for dialogs, ease-in-out for app enter/exit; image crossfades overlap, text crossfades don't; immediate response to subtle touch; lively icon animations.
One UI 7 feel [secondary Android Authority/SamMobile]: non-linear, interruptible/parallel app open-close following finger velocity, icon-pattern zoom on return, spring rebound on shade pull-down, wallpaper shrink on screen-on, bounce on unlock, press rebound micro-animation in Settings, elastic live-notification pill. One UI 8: same, smoother/more consistent, Back Swipe Preview. No published spring stiffness/damping — implement as interruptible gesture-driven animation with the published interpolator for non-gesture transitions and a lightly underdamped settle for shade/Now Bar; label spring constants as tuned approximations, not Samsung specs. Icon morphing in the Material sense is **not** a One UI signature; Samsung morphs containers (Now Bar expand, folder open, pop-up minimize to icon) rather than button shapes.

### 6. Implementable summary

**Concrete published values (primary):** margins ≥24dp; system blues `#0072de`/`#3e91ff`/`#0381fe`; motion interpolator `[0.22,0.25,0,1]`, 100–500ms; home grids 4×6/5×6; favorites ≤5; bottom bar ≤5 actions; bottom-nav tabs ≤5; multi-pane 42:58 / 38:62 / 50:50; breakpoints 600/840/960dp; up to 3 split + 5 pop-up; settings names ≤31 chars.
**[Approx.] tokens to start from (tune vs screenshots):** card radius 24dp, QS/dialog radius 28dp, pill = full, squircle corner 25%, icon 60dp (4-col), card gap 12dp, screen side margin 16–24dp (shade cards ~12–16dp), settings row 64dp, QS circle toggle 56–64dp, Wi-Fi/BT pill height ~64–72dp, slider height ~48–56dp in QS, Now Bar height ~56–64dp pill, status bar ~28–32dp, gesture bar ~120×4dp pill, blur strong + 20–40% dim, title 32sp / row 16sp / subtext 13sp.

**Prioritized adoption checklist**

*Phone shell (P0):* split shade (left notifications / right QS, swipe-switch, Together option); QS four-section layout with Wi-Fi/BT pills, circular toggle grid, brightness+volume pill sliders, SmartThings/Smart View pills, edit/reorder; notification grouped cards with app icons + live pinned card; status bar clock-left + live chip + pill battery-%; lock screen big clock + widgets + Now Bar pill between corner shortcuts; gesture nav + thin hint bar (+ optional 3-zone Samsung mode, 3-button recents-home-back); recents carousel with icon menu (split/pop-up); edge handle + panels; pop-up windows + 90:10 split (8).
*Desktop top bar (P1, adaptation — note DeX 7/8 is bottom-taskbar, so a top bar is a translation, not a copy):* borrow status-bar language — clock/date left, live-activity chip, right-side pill battery-% + connectivity icons, click right cluster → QS panel (same four sections, blurred), click left → notifications/calendar; floating rounded panels under bar with blur+dim; window controls in Samsung pill/circle style; keep bottom dock/favorites separate if present. Do not use Material top-app-bar search field.
*Launcher (P0):* 4×6/5×6 grid, squircle icons with labels (hideable), favorites tray ≤5 no pill background, page dots, standardized widgets with adjustable shape/transparency, 2×2 enlargeable folders, long-press bottom edit row, blurred drawer/folder backgrounds, no forced search pill.
*App drawer (P0):* vertical alphabetical scroll (custom = pages), Finder search pill pinned bottom, remembers position, squircle grid, sort via ⋮.
*Apps/settings (P1):* viewing/interaction split, collapsing large title, grouped cards on grey/black, Samsung blue toggles/sliders/pill buttons, bottom dialogs/sheets, bottom-anchored primary actions, per-app accent from icon color, sparkle AI entry + Now Brief cards if AI features exist.
*Motion (P1):* interruptible icon-zoom app transitions, blur/dim layering, shade spring rebound, Now Bar elastic expand, published interpolator + 100–500ms for non-gesture motion.

## Could not verify

- Exact One UI 7/8 corner radii, icon dp size, QS tile size, type scale/weights, blur radius/opacity, shadow values, spring constants — not in primary sources found; ranges above are labeled approximations and one secondary radius claim conflicts with observed cards.
- Whether developer-guideline component pages (buttons 18dp, text-only bottom nav) reflect shipping One UI 7/8 or older foundations — pages are undated; shipping behavior was preferred where they conflict.
- Exact Galaxy AI sparkle geometry/gradient and Now Brief card specs — features confirmed primary, visual tokens not published.
- Default font identity: SamsungOne is brand/selectable; shipped "Default" face not named by Samsung in sources found.
- Status-bar icon set/order beyond clock-left, live chip, pill battery; exact shade media-card layout.
- One UI 8 visual deltas beyond QS borders, adaptive clock, tablet floating island, Back Swipe Preview, 90:10 — secondary-reported, Samsung messaging is AI/form-factor focused.

## Sources

Primary — Samsung Developer (primary source of truth; landing verified live 2026-12-12, sub-pages index read 2026-12-12):
- https://developer.samsung.com/one-ui
- https://developer.samsung.com/one-ui/index.html
- https://developer.samsung.com/one-ui/layout/basic.html
- https://developer.samsung.com/one-ui/layout/grid.html
- https://developer.samsung.com/one-ui/structure/basic.html
- https://developer.samsung.com/one-ui/structure/visual-depth.html
- https://developer.samsung.com/one-ui/color/system.html
- https://developer.samsung.com/one-ui/iconography/color.html
- https://developer.samsung.com/one-ui/comp/dialog.html
- https://developer.samsung.com/one-ui/comp/list.html
- https://developer.samsung.com/one-ui/comp/search.html
- https://developer.samsung.com/one-ui/comp/bottom-bar.html
- https://developer.samsung.com/one-ui/comp/bottom-navigation.html
- https://developer.samsung.com/one-ui/motion/intro.html
- https://developer.samsung.com/one-ui/motion/basic.html
- https://developer.samsung.com/one-ui/largescreen-and-foldable/intro.html
- https://developer.samsung.com/one-ui/largescreen-and-foldable/designing_for_foldable.html

Primary — Samsung Newsroom / Design / support (index, 2026-12-12):
- https://news.samsung.com/global/samsung-announces-official-rollout-of-one-ui-7-starting-from-april-7
- https://news.samsung.com/global/samsung-one-ui-7-beta-starts-to-roll-out-in-select-markets
- https://news.samsung.com/global/samsung-begins-official-rollout-of-one-ui-8-to-galaxy-devices
- https://news.samsung.com/global/interview-when-foldables-meet-ai-behind-the-scenes-of-one-ui-8s-development
- https://design.samsung.com/global/contents/one-ui-7/
- https://news.samsung.com/global/design-story-samsungone-the-new-universal-typeface-for-samsung
- https://www.samsung.com/us/support/answer/ANS10002874/
- https://www.samsung.com/ae/support/mobile-devices/why-has-the-home-screen-layout-changed-or-a-blank-space-appeared-after-updating-to-one-ui-7/
- https://www.samsung.com/in/support/mobile-devices/charging-icon-changes-in-one-ui-7/
- https://www.samsung.com/lb/support/mobile-devices/how-to-enable-swipe-gestures-swipe-from-bottom-gesture-hints-on-the-galaxy-s24/
- https://www.samsung.com/au/support/mobile-devices/download-different-font-on-my-samsung-phone/
- https://www.samsung.com/sa_en/smartphones/galaxy-s25-ultra/

Primary — Google (contrast only, index):
- https://blog.google/products-and-platforms/platforms/android/material-3-expressive-android-wearos-launch/

Secondary (labeled in text; index, 2026-12-12):
- https://www.androidauthority.com/samsung-one-ui-7-beta-hands-on-3506502
- https://www.sammobile.com/news/samsung-one-ui-8-everything-to-know/
- https://www.sammobile.com/news/complete-samsung-one-ui-8-guide-galaxy/
- https://www.sammobile.com/news/samsung-one-ui-7-features-improvements-changelog/?p=16595176
- https://www.sammobile.com/news/one-ui-8-makes-fundamental-ui-design-change-galaxy-tablets
- https://www.androidauthority.com/one-reason-to-download-one-ui-8-beta-multitasking-3562185/
- https://9to5google.com/samsung-one-ui-7-android-15-update-changelog-everything-new/
- https://www.sammyfans.com/2024/12/19/samsung-one-ui-7-0-reinvented-quick-settings-panel/
