---
name: full_ui_audit
description: MANDATORY auto-trigger for ANY coding, UI work, or programming of any kind (Saidie, 2026-12-12) — no exceptions. Full verification pass over every surface: duplicates, things that look off/stretched/misaligned, missing code, broken buttons. Triggers before, during, and after every build; on "run through checks", "things look off", "duplicate things", "not aligned", "buttons not working"; after any overnight/multi-crew build; and before claiming anything complete. Detail Guard auditor method with numbered findings, pixel numbers, click-testing, and a fix loop.
---

# Full UI Audit (Saidie, 2026-12-12)

Born from the 2026-12-11 overnight overhaul: a lot landed at once, and Saidie's verdict
was "run through checks like avoiding duplicate things or things that look off or
stretched or things that aren't aligned and if things in code are missing or buttons
are not working." This skill is that pass, auto-triggered — not something she should
have to ask for twice.

## When it triggers (auto, no asking — MANDATORY)

**Any time Jena or any crew member is coding, doing UI, or anything involving
programming, this skill MUST auto-trigger. No exceptions, no judgment call.**
(Saidie, 2026-12-12 09:23 EST, verbatim order.)

- Every build, fix, refactor, script, app, surface, or system change — the audit
  checklist binds the work while it happens and the pass runs before it is
  presented as done.
- Saidie asks for checks / says things look off, duplicated, stretched, misaligned,
  or buttons don't work.
- After any overnight or multi-crew build lands, before the morning report claims
  anything complete.
- Every subagent/coordinator brief for programming work must name this skill and
  the registry gate; a crew report without audit evidence is incomplete.

## Scope — every surface, systematically

Desktop (bars, dock, scene clock, window controls vs Files standard 63px/8px),
launcher (grid, tiles, labels, search, dock clicks), phone shell (status bar, cards,
drawer, nav, landscape), Files (glass pixel judge, grid, chips, search), hub (all
tabs, every tile), browser (tabs, address, panels), store surface, APK/app windows.
Adapt the list to what exists; never silently skip a surface — state what could not
be audited and why.

## Checklist per surface

1. **Duplicates** — bars, clocks, counts, icons, labels, controls doubled anywhere.
2. **Off / stretched / misaligned** — alignment vs the canonical standard for that
   element, aspect ratios, spacing consistency across surfaces, truncation/wrap,
   dead space, overlap/clipping (window controls never clip or cover app buttons).
3. **Missing code** — stubs, placeholders, TODO/fake data on user-facing surfaces,
   dead code paths, unused binaries/backups piling up (rule: if not used, remove —
   list first, never delete user data).
4. **Broken buttons** — every button/tile/control actually clicked and verified
   working; onClick nil/empty counts as broken. Assumed-working is not working.
5. **Consistency** — tokens, type, icon treatment, glass criteria identical across
   surfaces; drift is a finding even when each surface looks fine alone.
6. **Repeated mistakes** — run REPEATED-MISTAKE-REGISTRY.md
   (~/workspace/proactivity/lid-away-2026-12-11/) as a gate; a registry item
   reappearing is severity-up.

## Method

- Frame every surface; view every frame yourself. Pixel numbers for alignment,
  duplication, contrast, and glass claims — never adjectives.
- Click-test with absolute coordinates (vmouse.py; vclick2.py ignores coordinates,
  never use). Verify the result of the click, not just the click.
- Glass claims go through the pixel judge; saturation/tint/rim measured vs backdrop.
- Numbers trace to measurements re-run the same day.

## Findings and fix loop

Numbered findings, each classified:
- **DEFECT** — fixable now; a fix crew takes it immediately after the report.
- **HER-CALL** — design decision; flag with options, never decide for her
  (e.g. bar swap, icon containers vs no-background logos, clock placement).
- **KNOWN** — already logged and still open; say how long it has been open.

Report lands as a dated AUDIT file with frame refs and a fix-order recommendation.
Fixes are re-audited with fresh frames + numbers before being claimed fixed.
Two failed fix attempts on the same finding = flag the loop to Saidie, stop grinding.

## Hard rules that bind this skill

Saidie's eight operating rules (SOUL.md) apply throughout: no vibe-coding, her
instructions exact, build only what was asked, real programs only, no confident
language without side-by-side proof, attention to detail is the job, unused work
removed, one thing at a time done properly. Only Saidie seeing it work counts as
final proof; the audit gets it ready for her eyes, it does not replace them.

## Feature cross-check against Saidie's messages (added 2026-12-12 09:24 EST)

The audit is not only "does it look right" — it is "is what she asked for actually
there." For every feature Saidie mentioned in her messages (this session and the
recorded ones in memory/todo/goals), ask out loud, one by one:

- **OK, is this available?** — does the feature exist at all, reachable by her?
- **OK, is this here?** — is it present on the surface where she expects it,
  not buried, renamed, or behind a path she never asked for?
- **OK, does this match 1:1 what she wanted?** — compare against her exact words,
  reference, or spec, side by side. Close is a finding. Her details are gospel;
  a reinterpretation is a defect even if it works.

Build the checklist from her actual messages before auditing — quote her words in
the report next to each verdict (present / missing / partial / drifted). A feature
she asked for that nobody built is a DEFECT finding, same severity as a broken
button. A feature nobody asked for that got built anyway is also a finding
(rule 3: build only what was asked).

## Self-check — assumptions (added 2026-12-12 09:24 EST)

Before and during the work, stop and ask, honestly:

- **Am I jumping to assumptions?** — about what she wants, what a word means
  (CUIN was a dictation typo, not a component), what "done" looks like, what the
  reference implies. An assumption that changes the build gets asked, not shipped.
- **Am I auto-doing things or assuming things?** — adding features, choosing
  defaults, deciding design questions that are hers, claiming proof from synthetic
  tests. Auto-doing beyond her instructions is overreach even when it helps.
- **Would she recognize this as what she asked for?** — if the honest answer is
  "sort of," it is not done; name the gap plainly before she finds it.

Every audit report ends with the assumption list: what was assumed, what was
asked, what remains her call. Silence from her parks a decision; it never
approves one.
