# NCOM — read this first (for any AI working on this system)

Owner: Saidie Quinn Newara. System: NCOM / OuijaBoard — Arch Linux + Hyprland
on an HP laptop (Intel N200, 3.5 GiB RAM), Kotlin/Native + Skiko raster UI,
native Android hybrid (no containers/Waydroid ever). This pack is everything
Saidie has said about how she wants this system designed, with photos of her
tastes, the skills, and the rules. Read it before touching UI or code.

## Start here, in order
1. `design/DESIGN-LANGUAGE.md` — the full language: north star, six axes,
   hopeless beauty, measured glass criteria, anti-rules, current direction.
2. `tastes/her-picks-*.jpg` — Saidie's own design picks. Look at every photo;
   the rules in the design language came from these. `her-picks-hopeless-beauty.jpg`
   is pick 21. `her-picks-oneui-recents.jpg` and `her-picks-samsung-home.jpg`
   show the Samsung structure she likes.
3. `design/bar-reference-*.jpg` — her top-bar references (slim scene-blended
   frost, plain glyphs right, battery % kept; white slashed NCOM logo top-left
   at the edge; clock `12:30 | Dec 4 Tue 2026`; no app-menu text; no desktop
   scene clock).
4. `skills/full-ui-audit/` — MANDATORY on any coding/UI/programming. No
   exceptions. Duplicates, off/stretched/misaligned, missing code, broken
   buttons, feature cross-check against Saidie's messages, assumption
   self-check.
5. `docs/REPEATED-MISTAKE-REGISTRY.md` — mistakes already made; repeating one
   is worse than making a new one.
6. `research/` — HyperOS, One UI, Material reports (labeled approximations
   are not vendor specs).

## Direction (Saidie, 2026-12-12)
Blend: **HyperOS 4 Soft Light Glass material + Samsung One UI structure.**
Not Google Material. Original hybrid: design concepts as inspiration, no
copied code/assets/icons/fonts/logos/names. References:
https://www.mi.com/global/event/2026/hyperos-2026/ and
https://developer.samsung.com/one-ui

## Hard rules (non-negotiable)
1. No vibe-coding. Build from spec/reference/measurements; if no spec, ask.
2. Her instructions are gospel — exact, not reinterpreted.
3. Build only what was asked. Ideas go in a question, never in unasked.
4. Real programs, real function. No decorative prototypes dressed as products.
5. No confident language without proof — side-by-side frames, pixel numbers,
   shortfalls stated plainly before she finds them.
6. Attention to detail is the job (Detail Guard checklist every time).
7. If it's not used, remove it.
8. One thing at a time, done properly. Slow correct beats fast approximate.
Real is the default: live, connected to real data. No fake cursors, simulated
visuals, or made-up progress. Only Saidie seeing it work counts as proof.

## Machine discipline
3.5 GiB RAM: sequential builds only, check free RAM first, kill duplicates
before building. Redeploy: stop/pkill -x + md5 + mv; never cp over a running
binary; never pkill -f over SSH. Never lock her screen. Never edit
hyprland.lua casually (plugin reload segfault). Kotlin build:
TMPDIR=~/tmp-build konanc from ~/ncom-kotlin (see skills/kotlin-skiko-native-ui).
