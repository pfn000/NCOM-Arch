# Detail Guard audit ROUND 3 — full UI (2026-12-12, 09:22–09:35 EST)

Skill: **full_ui_audit** (`~/workspace/custom-skills/full-ui-audit/SKILL.md`,
Saidie 2026-12-12 — mandatory auto-trigger on ANY coding/UI/programming;
this audit is its first run) + REPEATED-MISTAKE-REGISTRY.md gate +
detail-guard checklist. Order (Saidie 09:22 EST): "run through checks
like avoiding duplicate things or things that look off or stretched or
things that aren't aligned and if things in code are missing or buttons
are not working and so forth because I see there's quite a lot of
things that still need some work." Mobile emphasis added 09:27 EST:
she still doesn't see a lot of the changes on mobile, icons look
stretched or cut off. Home indicator clarified 09:29 EST (see §9).

Method: fresh eyes frames 190–214 (every frame viewed), RDP portrait
capture 430×800 (frame 212, true mobile session), click-tests with
vmouse.py absolute coords, pixel judge re-run, code grep sweep.
Audit only — no fixes applied. Bar swap executed by a concurrent crew
mid-audit (~09:30 EST, her approval): findings 1–3 describe the state
at audit start; finding 4 the state after.

## Headline

She is right: a lot still needs work. The overnight surfaces exist and
mostly function, but (a) window layering is broken — focused windows
stay buried, browser window-controls strip floats over everything;
(b) duplicates are everywhere (bars until 09:30, battery ×3, logos ×3,
generic icons ×3, servoshell ×2, store ×2, phone processes ×3);
(c) mobile did not receive several desktop fixes (icon chain, label
chips) and has no home indicator; (d) icon rendering stretches
non-square logos into squares (root cause in code, Phone.kt:551).

## Numbered findings

### Desktop / bars / dock / window controls
1. **KNOWN→FIXED mid-audit (duplicate bars).** At 09:22: Noctalia bar
   (y0–40) + NCOM bar (y48–104), reserved top 122px, battery 100%
   twice, Wi-Fi twice (frame 190/190-crop). Registry B/E8 recurrence,
   open since round 2. Swap approved by Saidie and executed ~09:30.
2. **DEFECT (logo triplication).** Ouija/NCOM mark appears 3× in one
   bar: big left, slash left, small right (frames 190, 213). C1/B.
3. **DEFECT (floating windows ignore reserved area).** Hub window top
   y68, Karui y60, browser controls y104 — all under/overlapping the
   bar; hub title clipped by bar (190). D4 layering.
4. **DEFECT (post-swap bar gaps).** Single NCOM bar now (213, reserved
   88px) but: no Bluetooth/brightness/notifications/clipboard
   indicators (Noctalia had them — swap cost, not yet replaced);
   tooltip is a flat dark box, not glass/M3E; bar height ~56px is
   large vs "keep small size" approval note. Her-call: which
   indicators return.
5. **DEFECT (dock).** Auto-hide dock bottom clipped by screen edge;
   page text readable through dock glass (blur too weak), rainbow
   chromatic fringing on pill edge, icons washed out (browser icon
   nearly invisible), tooltip flat black box (191, 192). Dock grid
   click at (855,745) did not open launcher (193) — either hitbox or
   dock hid first; not proven working.
6. **DEFECT (focus does not raise).** Hub focused (focusHistory 0)
   stayed buried under Files+browser (199); Files focus likewise
   (198); Karui focus likewise (214). User cannot bring a window
   forward reliably. Severity high.
7. **DEFECT (browser controls always-on-top).** Browser tab/address
   strip floats over Files search/back, hub tabs, launcher search —
   those controls unreachable while browser open (195–200). Glue
   z-order raising. D2/D4.
8. **DEFECT (duplicate processes/windows).** ncom-phone-kt ×3
   processes (01:50, 02:06, +audit instance since closed);
   servoshell ×2 windows (Example Domain + about:blank, identical
   geometry 90,160 1180×600); ncom-store-kt ×2 instances (ws1+ws2);
   lstopo window stranded ws1. B-class duplication, RAM cost on
   3.5GiB.
9. **DEFECT (tiling mutation).** Opening store/lstopo tiled and shrank
   kitty 1326→327px wide; NCOM apps (store) tile full-width instead
   of floating phone-like (206: content stretched, search pill far
   right, dead middle). Layout not restored.
10. **PASS.** Scene clock single, sharp castle, no sunset/workspace
    pill/bar clock. Arc scene-blue, pill/dots present (213, 214).
    Window-control geometry vs Files standard not re-measured this
    round (windows overlapped) — stated plainly, not claimed.

### Launcher (194–195)
11. **DEFECT (duplicate generic icons).** Bulk Rename / Thunar File
    Manager / Thunar Preferences share one generic executable icon;
    Hardware Locality + WisprFlow share blue gear. C3-adjacent.
12. **DEFECT (icon glyph size inconsistency).** Star/folder large in
    tile; kitty/Falkon/generic small with dead-space rings (C2).
    NCOM Browser text-logo illegible at tile size; NCOM Store icon
    black-bands placeholder look.
13. **DEFECT (scrim too weak over bright backdrop).** Page text
    readable through launcher over white page (194); search pill
    overlaps browser address pill + window-control dots.
14. **DEFECT (dead space).** 15 apps, third row 1 item, bottom-right
    half empty (B6). "AboutXfce" label missing space (source name).
15. **UNPROVEN (search behavior).** Clicking search pill + typing
    "files" closed launcher and opened Files with no Enter pressed
    (195) — auto-launch on filter or click-through; needs code read
    + retest. Esc/click-outside not retested this round (proven
    02:33, not re-claimed).

### Phone shell / mobile (207–212) — her emphasis
16. **DEFECT (home indicator missing — asked-for).** No white
    swipe-up home-indicator bar below the app on mobile (212).
    Saidie 09:29: "the app bar thing •-------•" = home indicator,
    "not app status bar, we don't need that." Missing = DEFECT.
17. **DEFECT (icon stretch, root-caused).** Phone.kt:551
    `drawImageRect` stretches every icon into a square
    (tile−2·inset) regardless of source aspect. Wide logos squished:
    NCOM Browser logo compressed/illegible (207, 208, 212), NCOM
    Store bands. Tiles measure square ~56px; glyphs range ~26px
    (generic/kitty) to ~40px (Falkon/star) — inconsistent optical
    size, dead-space rings vary (C2).
18. **DEFECT (mobile didn't get desktop icon fixes).** Desktop
    launcher icon chain (real icons, zero letter tiles, 02:33) did
    not reach phone: drawer still has green "H" letter tile
    (Hardware Locality), generic ×3, different Wispr/uuctl icons
    than launcher (208 vs 194). G1/G4 drift — exactly her "still
    don't see changes on mobile."
19. **DEFECT (label contrast, no chips on mobile).** Launcher labels
    got outline+chip fix; phone labels bare white over bright
    flowers/pink sky — "About Xfce" nearly unreadable (207, 212),
    drawer row 1 washed (208). G4.
20. **DEFECT (nav bar).** Opaque black strip, not glass/M3E floating
    pill; labels clipped at bottom edge in window mode (207);
    **Desktop nav tap does nothing** (two taps, 209/210, still
    drawer); Home tap works but Apps indicator pill stays lit empty
    (211) — indicator state bug.
21. **DEFECT (Now card duplication + memory figure).** Battery/Wi-Fi/
    Tailscale duplicated vs status bar; "Memory 0.0–0.1 GiB free of
    3.4" (free≠available, reads as broken/alarming). B5-adjacent.
22. **DEFECT (dead space + home grid).** Only 8 home icons, ~180px
    empty flowers between grid and nav (212). B6.
23. **DEFECT (window-mode clipping).** Phone window spawns y28 under
    desktop bars: status bar + clock card top + drawer search pill
    clipped (207, 208). RDP fullscreen (212) is clean — window mode
    only.
24. **PASS mobile.** Sharp castle, single clock, status icons-only,
    glass cards hue-transmitting, drawer labels wrap (no ellipsis),
    search present. Landscape Desktop not retested this round.

### Files (195–198)
25. **PASS with one FAIL (glass judge re-run today).** 5/6: T1 R−B
    +11, T2 |R−B| 4, T3 27%, T4 pass, T5 lum 50, **T6 FAIL delta 8**
    (overnight claim 6/6 delta 11 — regression or box-aim variance;
    boxes re-aimed by auditor, stated plainly). Chip ~50/300px =
    16.7% (reference 16–18% ✓). Folder open works, list rows aligned,
    real thumbnails/sizes (197).
26. **KNOWN (dead grid slot).** Bottom-right cell + bottom band empty
    (196). Her call since round 1 (bigger cards vs Recent).
27. **BLOCKED-BY-7.** Back/search unreachable under browser strip —
    not click-tested today, not claimed.

### Hub (200)
28. **DEFECT (tabs unreachable).** Tab row hidden under browser strip
    + bar; only tiles visible. Tiles text-only, no icons — drift vs
    phone/launcher icon tiles (G1). Subtitles lowercase descriptive
    ("glass file manager") — instruction-adjacent copy.
29. **DEFECT (Now strip duplication).** Battery 100% third place on
    screen (bars + hub + phone). Tiles not click-tested today
    (Lock/Reboot never clicked by auditor; Phone/Files/Browser
    proven in prior rounds, not re-claimed).

### Browser v1 (201–204, 214)
30. **PASS.** History panel, downloads panel, new tab, tab close all
    click-proven today.
31. **DEFECT.** History duplicates (example.com ×3, .org ×2, no
    dedup); downloads duplicate-ish (example.com.html + "download",
    both 577B, stale watcher); two similar download icons in toolbar
    (unclear distinction); panels huge dead space right, no visible
    close affordance; new-tab page blank white (no start page, white
    flash, not M3E); back/reload enabled on new tab (state truth);
    page content blank white after tab close (214, about:blank
    servoshell on top). Letter favicon known.

### Store (205–206)
32. **KNOWN/NOT PROVEN.** Honest bridge-down state, Retry click
    re-attempts (no fake catalog) ✓. Bridge start still needs her
    approval — not started. Search pill cursor block oddity at right
    edge; full-width tiling stretches layout (finding 9).

### APK host (214)
33. **BLOCKED-BY-6/7.** Karui window buried under servoshell; content
    not auditable today. Prior-round proofs stand, not re-claimed.
    Window 480×800 at y60 overlaps bar.

### Code-missing sweep
34. **DEFECT (backup pileup, rule 7).** 42 .bak files across ~/bin +
    ~/ncom-kotlin/src, ~25MB each binary backup (17 in ~/bin alone,
    e.g. 5× ncom-phone-kt.bak, 4× ouijaboard-kt.bak, 4×
    ncom-apk-host.bak). List-first per skill; fix crew to prune to
    latest-known-good per binary. ncom-folders/ncom-folders-toggle
    (Dec 11 13:16) appear unused — verify before removal.
35. **PASS.** No TODO/FIXME/fake-data strings in deployed Kotlin
    sources (grep clean except honest-placeholder comment Phone.kt:
    522); no empty onClick found by grep. Dead buttons found by
    clicking instead: phone Desktop nav (20), dock grid (5).

## 9. Feature cross-check against Saidie's messages

Quotes from recorded messages; verdict: available? here? 1:1?

- "we need to do the massive overhaul… plus we're still missing the
  Android UI and the bar and the apps and store" (12-11 19:53) —
  Android UI: present desktop+mobile, partial (findings 17–20).
  Bar: present, swapped 12-12 ~09:30, partial (4). Apps: drawer/
  launcher present, icon defects (11, 17, 18). **Store: NOT
  available** — built, bridge down pending her approval (32).
- "build and make the apps more android or aligned to the android UI
  element" (19:53) — M3E tokens present; drift remains (18, 28, 31).
- "make sure we get the our web browser built" (20:33) — present,
  working, defects 31. 1:1 partial (no find/bookmarks/passwords —
  never explicitly asked; not counted missing).
- "optimizing makes the glass look actual glass… verify in
  comparisons to references" (20:33) — judge 5/6 today (25), not 1:1.
- "create little agents… consistency… details… accuracy… completed
  all the tasks" (20:33) + "Don't just verify for the glass, but for
  the UI entirely… no repeated mistakes" (20:35) — registry + audits
  exist; repeats still occurring (duplicates B-class findings 1,2,8,
  18,21) = partial.
- "Tonight keep working and keep making the desktop MUCH better"
  (20:31) — done overnight; her 09:22 verdict says quality pass owed
  (this audit).
- Home indicator "•-------•… not app status bar, we don't need
  that" (12-12 09:29) — **missing on mobile (16)**. Note: phone
  status bar exists (icons-only); she said no app status bar needed
  — flag for her: keep icons-only status row or remove?
- Bar swap approval (12-12, keep small + consistency) — executed
  mid-audit; size/consistency verdict hers on frame 213.
- Standing: three-finger swipe launcher (daemon built, glass real;
  her hand verdict owed; Noctalia launcher retirement pending);
  authenticator/vault + Google sign-in (not built, pending her
  direction); Minis MCP + revive line (hers to run); History sync
  (blocked on revive); CUIN (her typo, resolved — not a feature).
- Unasked-built check: Now cards/strips (hub+phone) duplicate bar
  data — were they asked? Record shows hub Now strip from hub v2
  build; flag as possible unasked duplication (21, 29), her call.

## 10. Self-check — assumptions

- Assumed: audit clicks on her live desktop acceptable under 09:22
  order (snapshot taken; layout mutated by tiling finding 9 and
  audit-opened store/phone windows — phone audit instance closed,
  store ws2 + lstopo left as found/opened, named here).
- Assumed: RDP test capture with the RDP-only password acceptable
  (prior proof method); client killed after.
- Crew assumptions flagged: clock placement (card = THE clock,
  reversible, her call); icon containers vs no-background logos
  (still her call, OuijaBoard mark on grey squircle in drawer);
  dead slot (her call); glass saturation strength (her eyes);
  launcher search auto-launch behavior (15, unasked?); Now-card
  duplication (21/29); bar indicator set post-swap (4).
- Her calls remaining: store bridge approval; bar indicators/size;
  clock placement; icon containers; dead slot; glass saturation;
  home indicator + status row; launcher pill position; authenticator/
  Minis priorities. Silence parks all of these.

## Fix-order recommendation

1. Window layering: focus-raises + browser strip not always-on-top
   (6, 7) — blocks using everything else.
2. Mobile: home indicator (16), icon aspect-fit + glyph sizing (17),
   port launcher icon chain + label chips to phone (18, 19), Desktop
   nav + indicator bug (20).
3. Duplicates: single-instance guards (phone/store/servoshell, 8),
   logo triplication (2), Now-card dedup (21, 29).
4. Dock clip/blur/tooltip + grid click (5); bar indicators (4).
5. Browser dedup/panels/start page/state (31); launcher generics/
   scrim/dead space (11–14); hub tabs/icons (28).
6. Glass T6 (25); backup prune (34); tiling/floating rules for NCOM
   apps (9).

## Not audited / why
Landscape Desktop mode, hub tab contents, Files back/search, Karui
content, SatStat (not running), gesture feel (her hand), dock icon
clicks beyond grid — blocked by layering (6, 7) or not running.
Nothing above is claimed working without a frame or click today.
