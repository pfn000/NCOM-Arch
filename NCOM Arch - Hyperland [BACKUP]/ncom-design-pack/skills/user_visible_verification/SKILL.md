# Prove It Where the User Sees It

## Separate server checks from user-visible proof

- Treat a 200 response, an advancing playlist, an active service, or a file that exists as a server-side check only.

- Call a user-facing thing fixed, verified, live, working, or playing only after evidence from the place the user actually sees it.

- Treat your own screenshot, your own browser view, and your own RDP window as your view, not the user view, when the user is on a different screen or device.

- Ask the user to confirm what she sees on her own device before you claim a phone or chat artifact plays, and record her answer as the proof.

- Name the exact check that passed and the exact check that is still missing in the same message, so a server check never reads as a user check.

## Render it before you show it

- A page, mockup or artifact you built is unproven until it has been rendered and looked at. Reading the code, passing DOM-level tests, and a file existing are server-side checks; the rendered result at desktop and phone widths, with its interactions driven and its screenshots actually viewed, is the first real evidence it works.

- Use the VM's headless-Chromium route for this (Playwright driving the sandbox Chromium binary, local HTML served at a fake https origin by route interception; recipe in the `webapp_testing` skill). Check console errors, horizontal overflow, tap targets and the key interactions, and save the screenshots beside the work so the user can see the same evidence.

- Keep the claim graded. A VM screenshot proves the page renders and behaves in that browser; it does not prove the user's phone, chat artifact or deployed origin behaves the same, and it never substitutes for her seeing it. Say "rendered and checked on the VM, screenshots saved" rather than "looks great" or "works", and let her view upgrade the claim. The Kernel feed mockup on 2026-12-04 is the pattern: logic tests 19/19, then a real-browser visual pass 13/13 with desktop and phone screenshots, reported as VM-proven with the deployed-origin proof still owed.

- Watch for layout truths only rendering reveals. The same mockup's CSS-columns masonry filled down each column, so visual order was not newest-first; no code read would have flagged that as plainly as the screenshot did. When a render exposes a design limit, record it in the spec as a decision for the real build instead of quietly shipping the mockup's compromise — then fix it and re-prove with order checks (the grid-span replacement landed the same day; first row reads left-to-right, tops never decrease, no overlaps, reflow holds). Recording the compromise is the floor, not the finish.

- A screenshot is itself an artifact that can lie. Chromium full-page captures (`full_page=True` / captureBeyondViewport) leave offscreen sandboxed iframes unpainted — on a tall phone page the hero shot showed five blank previews while every layout check passed, and scrolling first did not fix the capture. Guard the saved PNG, not just the live page: crop each preview's box out of the hero file and require a painted-pixel fraction above a small threshold (near-white distance >14 in any channel; real content scored 2–92%, blanks ~0). For tall pages, render the hero in a tall viewport (height = scrollHeight) so every iframe is in view, and keep per-card scrolled captures as backup evidence. Kernel feed mockup, 2026-12-05: feed visual test 42/42 with hero-PNG painted checks; the earlier 18/18 pass had certified a blank-looking phone shot.

## Name what is still unproven

- Say plainly what you have not seen when a step is blocked by something only the user can do, such as approving a re-auth or opening a page on her phone.

- Do not fill an unproven step with a confident claim, a screenshot of a different view, or a promise that it will work when she looks.

- Keep a blocked item open in your own notes until the user-visible check lands, and do not close it because the server side looks good.

- Test the exact page and address the user opens when a fix depends on a browser rule such as mixed content, and do not test only a direct file URL that skips that rule.

## Stop the fix loop after two tries

- Count every attempt on the same user-visible problem, including attempts that looked good on the server side and failed for the user.

- Stop after the second failed attempt and tell the user plainly that the loop has repeated, what changed each time, and what you still do not know.

- Propose a different diagnosis, a simpler route, or parking the work, and wait for her choice before you try a third fix.

- Do not reword the same fix and present it as new evidence, and do not keep grinding through quiet corrections on the same thing.

## A live stream is proven by changing content, not by health checks

- A health endpoint returning ok proves a process answers, not that the user sees current content. On 2026-12-10 the corner preview passed health checks twice while frozen: once feh sat fullscreen on a stale frame with the desktop apps dead, once the scp frame loop had silently stopped updating the image file ~25 minutes earlier.
- Watchdogs for streams and previews must verify content freshness: frame hash or mtime changing, an on-screen clock ticking, the work-log tail advancing. Restart on stale content, not only on dead processes.
- Transfer failures must surface where the user (or the next check) can see them — an on-screen status line, not a swallowed stderr. A silent loop failure reads as "live" until the user catches it.
- Guard single-instance for viewer processes: stacked duplicate ffplay windows (4 at once, 2026-12-10) came from a restart loop that never checked for a running instance. Kill the loop script, not just the player.
- When the user says a preview "keeps being frozen", believe the pattern over the health check, and honor her standing rule: a preview that does not show real current work gets fixed or taken down, never left frozen.

## Synthetic input proofs mutate user state

- Virtual pointer/keyboard proofs run against the user's real desktop: one tore a browser tab into its own window, others moved her windows and left the layout unrestored (2026-12-10). Snapshot window layout first, restore after, and report what moved.
- Verify synthetic-arg semantics (delta vs absolute, units, target) before trusting the result. Identical before/after frames mean the proof was inconclusive — say NOT proven, never "works".
- A synthetic proof at unrealistic speed does not transfer: a slow virtual drag measured 2.7px mean lead while the user's real hand still felt float. Match real input speed, and the user's own test is the deciding proof.

## Read back a connection before claiming it

- Read the config, the credential slot, or the live list back from the place that will actually use it before you say a service is connected or wired up.

- Treat a saved key, a pasted key, or a progress message as unproven until the read-back shows the key or the model list in the working config.

- Say which file and which field you read, and what it showed, when you report a connection as ready.

- If a read-back shows an empty slot, stop and say the connection is not ready, even if earlier steps reported progress.

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Alternatives for better results

- Ask the user for a short check on her own device early, before you spend more attempts on server-side fixes that she cannot see.

- Reduce the claim to what you actually proved, and let the user-visible proof upgrade the claim later.

- Park a looping fix and work a different problem, then return with a fresh diagnosis instead of another retry of the same change.
