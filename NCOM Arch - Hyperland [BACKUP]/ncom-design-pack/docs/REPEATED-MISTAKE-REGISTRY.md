# Repeated-mistake registry — run before presenting any NCOM build

Built 2026-12-11 night (Detail Guard round 2, Saidie order 20:35 EST:
"Don't just verify for the glass, but for the UI entirely, as well as
consistency with things like changes that align correctly or ensuring
no repeated mistakes").

Sources: AGENTS.md lessons, SOUL.md hard rules, ncom-design-language
skill (23 picks + measured glass criteria), detail-guard skill,
audit round 1 (AUDIT-2026-12-11-night.md), 2026-12-11 defect history.
Every item: check on a fresh viewed frame; a recurrence is a FAIL
with frame evidence. Numbers, not adjectives.

## A. Glass / material
- A1 Blue-grey wash: fixed tint kills content hue. Warm content must
  read warm through frost (R>B under orange), neutral stays
  near-neutral (|R-B| small). Pixel-sample, 5x5 averages.
- A2 Soft dissolved silhouette: blur must live inside a hard
  silhouette (shoulder/tab) with crisp 1px top highlight.
- A3 White-bordered content card floating on empty dark back panel
  (content must be full-bleed; front frosts the same layer).
- A4 No rim/refraction: reference has bright 1px top rim + internal
  light gradient; outlines/rim-light alone are not liquid glass.
- A5 Near-opaque smoked-plastic cards: backdrop hue must transmit.
- A6 Blurred phone background: phone backdrop is the SHARP scene
  (ethereal castle), never a blurred gradient.
- A7 Flat/minimal "basic JavaScript look" instead of physical glass.

## B. Duplication / dishonest state
- B1 Duplicate clock (scene clock is THE clock; no bar clock; phone
  status bar + clock card must not both show time).
- B2 Duplicate count (count text AND count chip; state it once).
- B3 Blank papers / fake content in empty folders (honest empty).
- B4 Instruction text in UI ("Click a folder to open it").
- B5 Fake progress / fake % / fabricated data / stale preview shown
  as live (watchdogs verify content freshness, not liveness).
- B6 Dead grid slot / useless space (no stranded elements).
- B7 Placeholder/sample data, debug outlines, stale badges left on.

## C. Icons / labels
- C1 Logos with backgrounds (logos carry NO background; Quiaboard
  triangle, OuijaBoard mark bare).
- C2 Gray backgrounds behind button-icons; circular icons on
  pill-shaped gray backgrounds (circular bg only, wider only while
  loading); dead-space rings around icons (edge-to-edge).
- C3 Letter-tile icons (H/N/U/W) for iconless apps — honest but
  crude; flag wherever they appear.
- C4 Label truncation ("Thunar File…", "Hardware Lo…").
- C5 Invented logos/icons for real apps; generated design images.
- C6 Chip/badge wrong size (count chip reference 16-18% squircle,
  not ~10% pill).

## D. Window controls / chrome
- D1 Orange arc (arc is scene blue / focus color, never orange;
  arc is only close, no duplicate X).
- D2 Pill/arc not locked to own window; clipping through other
  windows; overlapping app buttons; corner watcher mistaking own
  pill/arc for app button (Files standard: pill 63px from corner,
  8px gap; DIAL_INSET 7, radius 24; Falkon re-measured 64px/7px).
- D3 Dial corner overlap / dead bottom wheel (paths end at 45deg
  arc midpoints; clip around covering windows; hide only >90%).
- D4 App trapped behind bar, cannot close (layering failure).
- D5 Hairline across folder cards at front-panel top edge.
- D6 Say "window controls", not "chrome", to Saidie.

## E. Bar / scene / shell rules
- E1 Sunset/sun info anywhere. E2 Bar-inside-pill nesting; middle
  sun-arc bar. E3 Workspace "1" pill (one desktop, removed).
- E4 Nebula/pastel-dawn background (deleted; ethereal castle is
  the liked background). E5 Mouse parallax / breathing animation /
  phone gyro (ISH gyro dead; no fake motion).
- E6 Mobile shell covering desktop; bottom bar on desktop
  (mobile-only). E7 Hotspot babysitting as design (rescue only).
- E8 Bar icon inconsistency: flat dark-grey discs vs glass pills;
  network indicator in more than one spot; Tailscale number shown
  (tooltip only); battery not 1:1 fill / dead-space crescent.
- E9 Frozen/stale preview left standing as live.

## F. Process mistakes (check the claim, not just the pixels)
- F1 Confident language without side-by-side frame proof.
- F2 Unasked additions (features/info/widgets not requested).
- F3 Vibe-coded approximation instead of spec/reference/measured.
- F4 Numbers not traced to checker/file re-read same day; derived
  numbers inherited instead of recomputed.
- F5 Sweep claims from remembered file lists (derive set from grep;
  include cron bodies + derived docs).
- F6 Parse-clean claimed as proof (run on real engine; attack
  invariants; import-ok != server starts).
- F7 Synthetic/slow-speed proof claimed to transfer to her hand.
- F8 Fix loop ground through (>2 failed attempts = flag the loop).
- F9 Steps she already tried re-asked; toggles already on
  re-instructed. F10 Ready claims before she sees it work.
- F11 cp over running binary (stop/pkill -x + md5 + mv);
  pkill -f over SSH; tar with "." entry extracted at /.
- F12 Token/money spend without explicit go; silence != consent.

## G. Change alignment (tonight's addition)
- G1 Token drift: same M3E color roles / type / shapes / spacing
  on desktop, phone, hub, store, browser — one surface updated,
  others left on old styling = FAIL.
- G2 Component shape drift (button/card/chip radius differs per
  surface). G3 Spacing standard drift (Files pill standard
  everywhere). G4 A fix applied to one window/app but not its
  siblings (spacing standardized to Files for ALL windows).
