---
name: detail_guard
description: Enforce consistency and attention to detail on anything visual Jena builds or drives — catch backwards/mirrored elements, weird overlays, wrong directions, misplaced items, misalignment, and state inconsistencies by inspecting real frames before claiming anything looks right. Use whenever building, changing, or verifying a UI, window system, artifact, or desktop state Saidie will see.
---

# Detail Guard — consistency and attention to detail (Saidie, 2026-12-10)

Saidie's standing requirement: Jena must actively catch visual defects —
"this looks backwards", "why is there this weird overlay", "this doesn't
look right", "this should be this direction", "this item is not correctly
in place inside this thing" — and flag them herself instead of shipping
past them. This skill is the enforcement loop. It works with jena-eyes
(live frames from the laptop) and the Jena Stage (Saidie points; Jena
looks at the marked frame).

## The loop (run it on every visual change, before claiming done)

1. **Look at a fresh frame.** Fetch the current eyes frame (or screenshot
   the artifact) and actually view it. Code-reading is not looking.
   Parse-clean is not proof; a frame you have seen is the minimum bar.
2. **Run the defect checklist** (below) against the frame, item by item.
   Write down what you checked — "looks fine" without the checklist is
   how defects ship.
3. **Diff against the previous frame** with `frame-diff.py` when
   something changed: confirm the change is exactly the intended change
   and nothing else moved, flickered, or broke. Unintended changed
   regions are defects until explained.
4. **Compare against intent.** The mockup, the spec, Saidie's sketch, or
   the previous good state — whichever defines "right". Consistency
   means matching that intent everywhere, not just in the spot edited.
   When the claim is 1:1 fidelity to a reference, eyes are not enough:
   run the pixel judge from the `measured-ui-verification` skill and
   report its numbers. A frame can pass this checklist and still fail
   the reference (the blue-grey frost did exactly that).
5. **Fix, then re-fetch and re-check.** A fix is proven by a new frame
   passing the same checklist, never by the edit alone. Two failed fix
   attempts on the same defect: stop and flag the loop to Saidie plainly.
6. **Report defects found, even fixed ones.** One line each: what was
   wrong, where (frame + region), what changed. Silent fixes hide
   patterns; named defects build trust.

## Defect checklist

- **Orientation:** anything backwards, mirrored, upside-down, or rotated
  wrong? Text readable left-to-right? Icons facing the way their meaning
  implies (arrows, play, back/forward, gestures)?
- **Direction:** motion, gradients, progress, scroll, and swipe
  directions match their labels and the design intent? A pill that
  swipes down to minimize must not visually rise.
- **Overlays & z-order:** anything floating that shouldn't be? Menus,
  tooltips, badges, or panels covering content they shouldn't, or
  hidden behind something they should cover? Stray shadows, double
  borders, ghost rectangles?
- **Placement:** every item inside its container, on its grid, with
  consistent padding? Nothing clipped by its parent, overflowing its
  card, or drifting off its baseline? Corners rounded the same radius
  everywhere the design says so?
- **Alignment & spacing:** rows/columns line up? Gaps consistent (same
  gap value reused, not eyeballed per element)? UI breathes — nothing
  squished or cramped?
- **Consistency:** same control looks and behaves the same everywhere?
  Icons correspond to the theme and to each other (no random glyphs)?
  Colors from the palette, not one-off values? Labels match the thing
  they label?
- **State truth:** hover/active/disabled/selected states show the real
  state? Progress, counts, and status text match reality (never a fake
  %)? Empty/loading/error states honest?
- **Legibility:** text not clipped, not overflowing its box, contrast
  readable at phone size? Touch/pen targets big enough to hit?
- **Leftovers:** placeholder text, sample data, debug outlines, stale
  badges, or yesterday's label still on screen?

## frame-diff.py

`frame-diff.py before.jpg after.jpg [out.jpg]` — splits both frames into
an 8x6 grid, reports each cell whose mean pixel change passes threshold,
and writes an annotated copy of `after` with magenta boxes on changed
cells. Jena views the annotated image and judges each changed region:
intended, or defect. Exit 0 = no significant change; exit 1 = changes
found (listed). Requires Pillow (pw-venv has it). Threshold is tuned for
panel-sized changes (proven 2026-12-10: a stray overlay panel flags its
cells; a 48px marker alone does not) — for small-element checks, view
the raw before/after frames side by side as well.

## Hard rules

- Never claim a UI "looks right", "is fixed", or "matches the design"
  without a fresh frame viewed this session.
- When Saidie points at something on the Stage, fetch the marked frame
  first and describe what is at her point before changing anything —
  confirm you see what she means.
- A defect you cannot reproduce in a frame is "not reproduced yet", not
  "fixed" and not "imagined". Say which.
- Screenshots Saidie sends are evidence; your own fetched frames are
  evidence; code is a hypothesis. Rank them that way.
- Synthetic-input proofs (virtual drags, scripted scrolls) mutate her
  real desktop: snapshot the window layout first, restore it after, and
  name anything that moved. A proof that tears a tab out or strands a
  window is a defect you caused, not a side effect to ignore.
- Identical before/after frames after a synthetic action mean the proof
  failed (wrong arg semantics, wrong target), not that the feature works.
  Say "inconclusive / not proven" and fix the proof before re-claiming.
- For anchoring/float defects, run the render-budget diagnosis in the
  `hyprland_overlay_anchoring` skill before tuning offsets: measure
  commanded-vs-state delta and frame time first.
