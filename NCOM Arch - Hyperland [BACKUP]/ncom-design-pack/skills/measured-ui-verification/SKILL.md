# Measured UI Verification

Saidie's 1:1 fidelity rule (2026-12-11) cannot be met by looking and
saying "closer." Impressions misled twice on the glass folders: a
report claimed content-sampled tint while pixels proved a fixed
blue-grey wash, and a shortfall list missed a hairline, a duplicate
count, and blank papers in an empty folder. This skill is the fix:
measure the reference and the build, encode acceptance as scripted
tests, and let numbers — not adjectives — decide done. It pairs with
the Detail Guard frame checklist: Detail Guard catches what looks
wrong; this skill proves what matches.

## Write the measured spec before building

- Sample pixels from the reference and from the current build at the
  same semantic spots (content source, surface over it, edges, empty
  states). Record exact RGB values, not descriptions. Worked example:
  Pictures sun (255, 157, 86) vs front panel under it (71, 80, 97) —
  the zero-orange gap named the defect no adjective had.
- Measure geometry as percentages of the element (tab top, shoulder,
  panel start), and state the uncertainty honestly: a photo of a
  screen carries roughly ±3–5% geometry error; pixel samples are
  exact. Ask for a clean original when geometry must tighten.
- Hunt for defects the impression list missed: straight hairlines,
  duplicated information (text plus chip saying the same count),
  dishonest empty states, dead grid slots, instruction text in the
  UI. Name each with its measured location.
- Order fixes by mechanism first (the glass itself), then content
  honesty, then polish. Present the spec with reply options so a
  pick starts the build the same day.

## Encode acceptance as a pixel judge

- Turn every spec criterion into a scripted test over a real frame:
  hue relations (R > B where content is warm), neutrality bounds
  (|R−B| and saturation caps), edge steps (luminance step within a
  few pixels), straight-line coverage (a hairline spans most columns
  at one row), zone luminance caps for empty states, zone-to-zone
  deltas. Exit 0 means all pass; print the measured numbers beside
  every verdict.
- Prove the judge both ways before trusting it: the current bad
  build must fail for the spec's measured reasons, and a synthetic
  fixture built to the spec's numbers must pass. A judge that has
  never failed anything proves nothing.
- Calibrate ruthlessly. Two first-draft tests in the worked example
  were wrong (one measured the wrong edge; one passed extra blueness
  as "difference") and were rebuilt before the proof counted. When a
  test passes something it should fail, the test is the bug.
- Keep card/region boxes in a data file beside the judge so a new
  layout re-aims the tests without rewriting them.

## Run the loop

- Build, capture a fresh frame from the real surface (jena-eyes
  latest frame, artifact screenshot), run the judge, and read the
  numbers before forming an opinion.
- Report shortfalls from the measurements, plainly and first: which
  tests fail, by how much, and what changes next. Never say "looks
  good" over a failing judge.
- A fix is done when the judge passes on a fresh frame AND Saidie
  sees it. The judge proves the spec; her eyes prove the result.
- Keep the ready pack beside the spec: judge, fixture, proof log,
  and a day-one checklist per pending decision, so her reply starts
  work with the verdict already wired.

## Worked example (2026-12-11, re-verified this run)

- Spec: `~/workspace/proactivity/ncom-files-measured-spec-2026-12-11/MEASURED-SPEC.md`
  with `side-by-side-measured.png`.
- Judge: `scripts/pixel_tests.py` in this skill (copied from
  `~/workspace/proactivity/ncom-files-ready-pack-2026-12-11/`).
  Run `python3 scripts/pixel_tests.py <frame.jpg> [boxes.json]`.
- Proof: the Kotlin build frame `ncom-files-kotlin5.jpg` fails 6/6
  (front R−B = −26; Downloads |R−B| = 57, saturation 0.41; hairline
  coverage 78%; silhouette steps 7.1 / 4.6; Documents luminance 245;
  warm-zone delta −4) and `scripts/fixture-pass.png` passes 6/6.
  Full output in `scripts/judge-proof-2026-12-11.txt`. The fixture is
  unit-test data built to the spec's numbers, never design imagery.
- Needs Pillow (`~/.cache/pw-venv` has it). If imports fail, fix the
  environment and re-prove the fixtures before judging a build.
