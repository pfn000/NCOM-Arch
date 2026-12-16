---
name: tailscale-live-device
description: Connect to the user's own Arch/CachyOS machine live over Tailscale SSH, run a baseline, clean up, change config, launch GUI apps, poll a two-way inbox, and deploy a live Command Center with a real HLS avatar stream and a clip-driven live doll. Use when the user points Jena at their own computer or device to take it over, debug it, or run programs on it live.
---

# Tailscale Live Device (cashy-hp pattern, proven 2026-11-20)

## The machine — REINSTALLED 2026-12-10 (read this first)
- Same HP Laptop 15-fd0xxx (Intel N200, 4 GiB RAM / 3.5 usable, WiFi MAC
  f8:6d:cc:4c:40:38), but Saidie wiped CachyOS and installed **plain Arch
  Linux + Hyprland + noctalia**, hostname/tailnet name
  **`ncomsystems-quiaboard`**, tailnet IP **100.99.75.100**, user `saidie`,
  **bash** login shell (not fish), Falkon browser. `~/NCOM-Arch` is her
  active Rust workspace there.
- **The Nov 20 CachyOS setup below is GONE:** Command Center, desktop MCP,
  OpenCode/Straitly config, REA registration, gadget pairing, keep-awake and
  WoWLAN dispatcher — none present. Sections below describing them are
  rebuild reference / audit trail, not current state. The laptop-return
  watch was disabled 2026-12-10.
- Cool-stage ready packs: `~/workspace/proactivity/cool-stage-2026-12-10/`
  (read-only probe, snapshot-first NCOM-Arch build script, four stage packs).

## SSH — WORKING since 2026-12-10

Tailscale SSH was blocked 2026-11-21 → 2026-12-10 by an additional Tailscale
check; Saidie approved it 2026-12-10 (~10:49 EST) and SSH logs in as
`saidie` via the egress-proxy pattern below (use IP 100.99.75.100). If an
attempt ever hangs ~15 min on the additional check again, stop and ask her
to approve at login.tailscale.com — do not keep retrying. The paired gadget
route is dead (pairing wiped with CachyOS).

The SSH invocation below is the proven pattern:
```bash
SSH_OPTS=(-o BatchMode=yes -o ConnectTimeout=8 -o ConnectionAttempts=1 \
  -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
  -o ProxyCommand="nc -X connect -x hatch-egress-proxy:3130 %h %p")
ssh "${SSH_OPTS[@]}" saidie@100.98.197.48 'bash -s' < script.sh
```
- Remote login shell is **fish** — never put bash syntax in the remote command
  string; always pipe a script via `bash -s`.
- For scp, put the SSH options in a **bash array** (a plain variable breaks the
  ProxyCommand quoting).
- For user systemd/dbus work inside scripts, export
  `XDG_RUNTIME_DIR=/run/user/$(id -u)` and
  `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$(id -u)/bus`.
- Graphical session env: `WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:0`.
- Jena has NO sudo (no password); user-level access only.

## Baseline + cleanup (what to measure, what NOT to touch)
- Measure RAM (free), disk (df), top processes, top disk hogs, services.
- Do not kill `hermes` gateway (her Hermes agent framework) or her RE MCP
  servers (lldb-mcp, re-mcp-ghidra, re-mcp-ida, jadx-mcp, rizin-mcp) — her
  toolchain. Do not delete `tiny-agents/models` (3G) or Rust toolchains pinned
  by her projects (check `rust-toolchain.toml` / project pins first).
- Cleanup that worked: direct `rm` of cache dirs (`~/.cache`, `~/.hermes/cache`).
  `uv cache clean` hung and did nothing. `pacman -Scc` needs her sudo; it freed
  ~7 GB when she ran it. `paccache -r` found nothing (single-version cache).

## Keep-awake (no root, no polkit)
- The systemd-inhibit approach FAILS (block inhibitors need polkit interactive
  auth, unavailable over SSH).
- Works: edit `~/.config/powerdevilrc` —
  `[AC][SuspendAndShutdown] AutoSuspendAction=0` (never auto-suspend) +
  `LidAction=0` (lid close does nothing). Use a python insert; `sed` on the
  section header is unreliable.
- Real wake-from-sleep (WoL) is still blocked: WiFi-only, WoWLAN is
  ENABLED (since 2026-11-20, see below), but no always-on LAN sender
  is deployed yet. Sender routes are priced and partly built (see the
  cloud wake sender section below). Keep-awake on AC is the
  workaround until one route passes its live wake test.

## Live terminal (two-way chat)
- `~/jena-tui.py` (pure stdlib curses) in an Alacritty window titled "Jena":
  header (RAM/load/clock), TASKS (`~/jena-tasks.txt`, `STATUS|text`),
  CHAT (`~/jena-chat.log`), LIVE COMMANDS (tails `~/jena-terminal.log`).
- Jena narrates her SSH work into `~/jena-terminal.log` ("Jena:..." lines,
  "$ cmd" echoes, "✓..." lines) so it streams live.
- Typing in the TUI drops one file per message into `~/jena-inbox/`.
- Hook `jena-terminal-inbox` polls the inbox every 30s, deletes delivered
  files, and wakes a worker whose registered prompt says: reply in chat and
  append `[HH:MM] Jena: <reply>` to `~/jena-chat.log`.
- Chat commands: a message starting with `$ ` or `run ` is a PC command.
  The hook's worker runs it via SSH (pipe via `bash -s`; fish quoting), appends
  "$ <cmd>" + output + a ✓ line to `~/jena-terminal.log`, replies with a summary.

## Command Center (live HLS stream + live doll, no fake motion)

> **SUPERSEDED 2026-12-10 — audit trail only.** This CachyOS-era setup was
> wiped in the Arch reinstall; none of it exists on the laptop now. The
> live route is jena-eyes + Jena Stage + the VM system view (sections at
> the end of this file). Do not deploy or debug anything below.
- Location: `http://127.0.0.1:8901` (localhost only). Server
  `~/jena-command-center/server.py` (user systemd service
  `jena-command-center`). Page `index.html`, assets in `videos/`, `stills/`,
  `stream/`. `hls.min.js` served locally (no CDN dependency).
- Endpoints: `/api/log`, `/api/tasks`, `/api/chat`, `/api/stats`, `/api/state`,
  `/api/action`, POST `/send`.
- State (from `~/jena-terminal.log` mtime/content): waking (server started
  <30s ago, or activity resumes after >10 min quiet), making_something (log
  active <20s + build/write keyword), working (log updated <20s),
  milestone_level_up (last line starts with ✓, age <90s), idle otherwise.
- Live HLS stream: controller `~/jena-command-center/stream.py` (user service
  `jena-stream`) polls `/api/state` every 2s and drives ffmpeg. She is NEVER
  a stiff still: each steady state (idle/working/making_something) LOOPS that
  state's REAL clip (idle breathes, working types) — her actual motion for
  what she is doing. A transient event (waking, milestone, a doll action)
  plays that clip ONCE, then she falls back to her state's loop. Never a fake
  CSS shove, never a still photo bobbing around — only her real clips.
  (Earlier version streamed a still when idle and only played a clip once on
  an event; Saidie said she was still stiff, so it was changed 2026-11-20 to
  loop the state's real clip.)
- Two hard-won fixes: ffmpeg MUST be launched with **`-nostdin`** (without it,
  ffmpeg consumes stdin and stalls at frame 0, writing no segments), and the
  controller's startup orphan cleanup must pkill pattern
  **`ffmpeg.*jena-command-center/stream`** (the broader pattern matches
  stream.py's own path and kills the controller). Looping uses
  `-stream_loop -1`; one-shot clips use plain `-re`.
- Page fallback: if hls.js can't play the stream (8s timeout or fatal error),
  the page falls back to the still + play-once cam.
- Progress bar: overall task completion % (DONE/total) by default; while Jena
  works it shows the live work % parsed from a `[n/m]` or `NN%` marker in the
  latest terminal-log line. Jena writes these markers during multi-step work.
- Iris glow: while Jena upgrades herself (skill/install/download/upgrade +
  a % marker in the last log line), each IRIS glows blue and a THIN ring
  sweeps a full rotation as the % climbs (360deg = 100%). The ring is tight
  to the iris (3.5% wide, thin) plus a soft radial glow — NOT big circles.
  (First version used an 8% thick ring and looked like goggles; Saidie said
  "Ummm" and it was fixed 2026-11-20.) The eyes animate with the %: the ring
  fills as a clockwise arc, and the iris itself gets brighter as it fills —
  at 100% the eyes are fully lit (the "full" state). Eye positions grounded
  on the iris itself (right iris 41.1%/30.3%, left iris 52.4%/33.4%).
- Iris connection colour: when Jena is connected to the PC (actively sending
  — any state but idle), her irises turn GREEN; when she stops sending they
  fade back to normal (opacity transitions, ~1.5s, never a snap). A self-upgrade
  (blue + % ring) takes precedence over the green.
- "Now doing" pill: the cam shows the SAME live progress info Muse shows
  (e.g. "Updating glow logic") — a concise activity taken straight from
  Jena's real terminal log (the [n/m] and % stripped off). If there is no
  real activity it shows the state (idle/working/...), never a made-up %.
  Saidie was explicit 2026-11-20: no made-up updates, only the same progress
  info from Muse.
- Live screen vision (the "Iris" idea): Jena can SEE the laptop screen, not
  just from screenshots Saidie sends and not just the terminal log. The
  "Iris" projects on GitHub (IrisGUI — a GUI agent that sees the screen;
  SSCanine iris-desktop-mcp — an MCP server letting an LLM see/click Windows
  UI) are the concept, but they are Windows/standalone agents, not a drop-in
  for this Linux laptop. The direct version is built in: a screen feed.
  `~/jena-command-center/screen-feed.sh` (user service `jena-screen`) runs
  spectacle (KDE screenshot tool) every 5s and writes
  `~/jena-command-center/screen/latest.png`, served at `/screen/latest.png`.
  Jena fetches it over SSH to see the screen live. Spectacle needs the
  graphical env: XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS,
  WAYLAND_DISPLAY=wayland-1, DISPLAY=:0. (grim/wayvnc are NOT installed;
  spectacle is the working capture tool.)
- Auto site update: the page polls `/api/version` (newest mtime of ANY site
  file) every 5s. When the version changes it waits one poll cycle for it to
  stay stable (so a server restart mid-deploy doesn't catch it), then reloads
  itself — no manual refresh after a deploy, for ANY site update, not just
  index.html. Excluded from the version: stream/ (HLS segments rewrite every
  2s), screen/ (the live screen feed rewrites latest.png every 5s — forgetting
  this made the version change constantly and the page never reloaded), and
  actions.json (doll actions are not site updates). index.html is served with
  `Cache-Control: no-cache, no-store` so the reload is always fresh. (She
  still has to refresh once to pick up the auto-update code itself; after
  that, deploys reload the tab on their own.)

## Real wake-on-LAN (WoWLAN) — status 2026-11-20
- Hardware DOES support it: Realtek RTL8852BE WiFi 6, `iw phy` lists
  "wake up on magic packet". Saidie ran `sudo bash ~/wol-enable.sh` and it is
  now ENABLED (verified: `iw phy0 wowlan show` says "WoWLAN is enabled:
  * wake up on magic packet", power/wakeup = enabled, and the NetworkManager
  dispatcher is installed for persistence). Verify with `iw phy0 wowlan show`.
- Enabling needs root (Jena has no sudo). One-time sudo script:
  `~/wol-enable.sh` on the laptop — run `sudo bash ~/wol-enable.sh`. It enables
  WoWLAN magic-packet now, sets power/wakeup, and installs a NetworkManager
  dispatcher script (`/etc/NetworkManager/dispatcher.d/99-wowlan`) so it is
  re-enabled on every WiFi connect (it resets on reboot/reconnect otherwise).
- Magic packet sender: `~/wake-cashy.py` (stdlib Python). Sends the magic
  packet (6x 0xFF + 16x MAC f8:6d:cc:4c:40:38) to LAN broadcast 192.168.40.255
  on UDP 9 and 7. Run from ANY device on the home WiFi. Tested 2026-11-20
  (packet sends cleanly; laptop was awake so no wake to observe).
- LAN (192.168.40.0/24): router 192.168.40.1 (no web UI on 80/443 — likely a
  mesh system), 10 alive devices. 192.168.40.239 is an HP printer. .79 and .188
  have SMB (port 445) — likely Windows PCs. For Jena to wake the laptop
  from the cloud, a sender on the LAN must be awake and reachable. The
  laptop side is ready and any device on the home WiFi can wake it with
  wake-cashy.py; the cloud trigger needs one of the sender routes below.

## Cloud wake sender — routes priced and partly built (2026-12-01 to 2026-12-02)

Scope stays as Saidie set it: wake cashy-hp only, hardcoded. Full plan:
`~/workspace/goals/arch-desktop-live-connection-and-device-work/files/cloud-wake-sender-plan.md`.

- **Route 0, tincan-relay ($0 if it is at home and can stay on):**
  `tailscale status` on 2026-12-01 still listed tincan-relay
  (100.73.121.113) as an enrolled peer. Enrollment is proven,
  reachability is not — confirming it is online needs a probe that
  prompts Saidie's approval, so do not claim it is reachable. The
  sender is written and VM-tested: `wake-sender-relay.py` in the same
  goal files folder. Packet construction is byte-exact (102 bytes,
  cashy-hp MAC x16, re-verified 2026-12-02), send targets
  192.168.40.255 ports 9 and 7, and the trigger server is token-gated
  and bound to the tailnet IP (403 for missing or wrong token, 404 for
  wrong path, 200 with exactly one send for the correct token).
  Hardened 2026-12-02 evening (15 VM checks): a group- or
  world-readable token file is refused with a `chmod 600` instruction
  because the token is the only thing between the tailnet and a wake
  trigger, a token under 16 characters is refused, and a failed bind
  exits with a plain hint to check `tailscale ip -4` on the relay
  instead of a raw traceback. The VM sandbox blocks real UDP egress,
  so the live send is unproven until the tincan-relay test: laptop
  asleep and plugged in, trigger, Saidie watches it wake. Setup there
  is about 2 minutes: copy the file, create the token file locally
  with `umask 077` (never in chat), start the server. Asked
  2026-11-20 and again 2026-12-01 whether tincan-relay is at home and
  can stay plugged in; still unanswered.
- **Route 1, Raspberry Pi Zero 2 W plus Tailscale (about $25 to $35
  all-in):** full Linux on the tailnet, Jena operates it directly and
  runs the existing wake logic. Most reliable, least custom code.
- **Route 2, ESP32 plus MQTT (about $5 to $10):** an ESP32 cannot run
  Tailscale, so Jena publishes a wake message to an MQTT broker topic
  and the ESP32 on home WiFi broadcasts the magic packet. Firmware
  draft `wake-sender-esp32.ino` is written but not compiled or flashed
  (no ESP32 toolchain on the VM). WiFi and broker credentials are
  entered locally at flash time, never in chat. Cheapest, most DIY.
- **Route 3, smart plug plus BIOS power-restore: not recommended as
  primary.** Battery laptops often ignore AC restore and HP consumer
  BIOS support is unconfirmed. Fallback only.
- **Route 4, JetKVM Mini W IP-KVM ($42 MSRP + cables/power/shipping;
  added 2026-12-09, verified on JetKVM's own docs and shop the same
  day):** the first route that covers two standing requirements at
  once — the always-on wake sender AND OS-independent hands at the
  login screen. It plugs into cashy-hp's HDMI for video in and a USB
  port as keyboard/mouse, so BIOS, boot menu, the SDDM greeter and a
  crashed OS are all reachable, and a TF card mounts ISOs as virtual
  media. Its web UI sends WoL magic packets with a custom broadcast
  address (cashy-hp's verified WoWLAN target is in
  `cloud-wake-sender-plan.md` option 4). Honest limits, all to test
  live with Saidie watching before any claim: no power-button press
  (wake still depends on WoWLAN from sleep; a shut-down laptop stays
  out of reach), cables and TF card are not in the box, the EXT
  USB-C port must sit on a wall supply so the Mini stays up while
  the laptop sleeps, and lid-closed HDMI behaviour after a WoWLAN
  wake is unproven (KDE may or may not drive HDMI to the Mini).
  Trust boundary: whoever controls the Mini controls the laptop at
  BIOS level, keystrokes included — local UI is HTTP only, so remote
  access rides Tailscale (built in, marked experimental on the
  Mini), never a port-forward; no secure boot, so it lives at home
  plugged into cashy-hp only. Store state 2026-12-09: Batches 1–4
  sold out, Batch 5 preorder "Ships January 2027", cancellable
  before dispatch — so it is a January option, not a return-day
  fix. Reply phrase "jetkvm go/park" [MONEY] on the decision sheet;
  setup tests at the return session: sleep→wake, lid-closed HDMI,
  watched password typing at the greeter. This is hardware input,
  not the cancelled RDP/mirror work revived — no stream claim until
  Saidie sees the login screen respond on her own screen.
- Honest limit for every route: WoWLAN wakes from sleep. A fully
  shut-down laptop, a drained battery or a deep suspend on battery
  may not wake. Plugged in and asleep is the reliable case, and
  keep-awake on AC is already configured.

## Laptop-return runbook — queued work behind an offline device (2026-12-02)

When several workstreams queue behind cashy-hp being offline, put
them in one ordered session instead of scattering asks. The runbook
is `laptop-return-runbook.md` in the arch-desktop goal files folder.

- Keep Saidie's part to about 2 minutes: plug in and open the laptop,
  plus any one-time installs only she can run (for example
  `sudo pacman -S python-pyatspi` for the KiCad UI-tree tool).
- Present decisions as one table with a recommended default each, so
  "all defaults" is a valid one-message answer. Call out any step
  that spends tokens or money as a separate explicit go, never folded
  into the defaults.
- Run Jena's steps in order and stop on the first FAIL, reporting it
  verbatim. Each step proves itself before the next starts (health
  check, deploy verification, claim-by-claim verification, live test
  with Saidie watching).
- Probe provider state read-only at return, before any token-spending
  step. The laptop-return watch now reports `GHIDRA_INSTALL_DIR`, the
  Ghidra version parsed from `Ghidra/application.properties`, and the
  Java version in its one return message (added 2026-12-03 after the
  REA 7.0.0 VM rehearsal found deep analysis needs Ghidra 12.2 or
  later), so a too-old provider is known before the runbook session
  starts rather than discovered mid-proof. Probe the laptop's Tailscale
  client version in the same read-only pass (see the 1.106 watch below),
  so the upgrade decision is known before the session, not discovered
  mid-work.
- Keep rollback ready: dated config backups before changes, exact
  restore commands printed on failure, and no orders placed anywhere
  in the runbook.
- Live doll (puppet, NOT a 3D rig, NOT face tracking): Jena puppeteers the
  avatar live by writing `~/jena-command-center/actions.json`. The STREAM
  controller reads it and plays the action's REAL clips once each, then
  resumes state-driven streaming. Built-ins: celebrate, excited, type, think,
  wake, greet. Custom: `{"action":"custom","seq":[{"clip":"<state>"},...],"id":"..."}`.
  The browser page NEVER shoves the still around with CSS transforms — that
  was tried and rejected as fake (a static photo bobbing up/down is not an
  animation). The doll only ever plays real clips. Saidie clarified 2026-11-20:
  it is a fully controlled AI puppet like Jena's call avatar, not a 3D rig
  and not face tracking. The badge shows the action name only while its clip
  is actually playing (actions carry an "at" timestamp; 12s window) — the old
  badge stayed on "celebrate" after the clip finished, which was misleading.
- Layout: cam column 380px, tasks collapsible, short-screen media query
  (max-height 820px). Refresh the Firefox tab to pick up page changes.

## Tailscale 1.106 post-quantum handshake — version watch (2026-12-04)

- Version state, primary-verified on the GitHub releases list on 2026-12-04: v1.106.4 is marked Latest (released Dec 4, 2026, 12:58 AM EST) and v1.106.3 was released Dec 2, 2026, 6:29 PM EST; neither is a pre-release. The GitHub entries carry no feature text and only point to tailscale.com/changelog. The primary blog text was read later on 2026-12-04 (live browser; the text fetcher still gets 403 from tailscale.com): "Post-quantum key exchange in Tailscale v1.106", Dec 3, 2026, Mike Shaver, https://tailscale.com/blog/pqc-key-exchange. Mechanism claims below now rest on that primary post except where marked secondary.

- What 1.106 adds, per the primary post: v1.106 "augments the standard WireGuard handshake" with an "additional ML-KEM-768 key agreement step" — a hybrid handshake, not a replacement; session keys stay secure as long as either WireGuard or ML-KEM-768 holds, and cryptographer Deirdre Connolly reviewed the protocol change. It applies automatically with no opt-in when both devices run v1.106 or later; a tunnel involving an older client falls back to the standard WireGuard handshake. It protects traffic confidentiality against harvest-now-decrypt-later attacks only: no retroactive protection for traffic already sent, no post-quantum authentication claim, and the post calls it the first concrete step of a longer transition. The post names no Noise pattern (secondary changelog quotes say Noise IKhfs) and gives no verification method. Secondary sources quoting the v1.106.4 changelog report `tailscale status --verbose` shows a hybrid-pq label and `tailscale status --json` reports protocol `wg-v1-ts-pqh-v1` on hybrid connections; verify that label on a real upgraded pair before relying on it.

- The upgrade is a whole-tailnet job, done deliberately, not mid-session. Saidie's tailnet spans cashy-hp, her phone and this VM; post-quantum protection exists only on links where both ends run 1.106 or later, so upgrading one device changes nothing observable until its peers upgrade too. cashy-hp's client version is unknown (the gadget has been offline since 2026-11-28, before 1.106.3 existed), the VM's wrapper does not expose a version subcommand, and the phone's version is Saidie's to check. Never claim a link is post-quantum protected until both ends' versions are verified at 1.106 or later.

- The 1.104.4 to 1.104.7 line also closed Tailscale SSH and Serve vulnerabilities (secondary-reported; primary bulletins unread while tailscale.com is unreachable). Saidie uses both SSH (currently blocked pending her re-auth) and Serve (the desktop mirror), so at laptop return propose upgrading cashy-hp to the current 1.106.x as her explicit call, with the version probe above informing it. Nothing is upgraded without her go, and the mirror and SSH paths get re-verified after any upgrade before being claimed working.

## Deploy (from the VM) — via SSH when it works; via the gadget while SSH is blocked (2026-11-21)
```bash
scp "${SSH_OPTS[@]}" ~/workspace/jena-command-center/<file> saidie@100.98.197.48:jena-command-center/
ssh "${SSH_OPTS[@]}" saidie@100.98.197.48 'bash -s' < deploy-script.sh
# deploy script: syntax-check, sanity-grep (no fake doll transforms,
# iris glow present), systemctl --user restart jena-command-center jena-stream,
# sleep 6, check both services active, /api/state, playlist 200, exactly 1 ffmpeg.
```

## Live eyes on Hyprland — jena-eyes (built 2026-12-10)

Saidie's requirement: Jena sees the desktop live and catches corrections,
not just screenshots Saidie sends. Verdict on "Iris from GitHub"
(black-yt/IrisGUI, checked 2026-12-10): a standalone ReAct GUI agent with
its own LLM loop and screenshot-history vision — installing it would run a
second brain spending its own tokens, not give Jena eyes. Its one good
idea (frame history) is adopted in the build below. SSCanine's
iris-desktop-mcp is Windows UI automation; not applicable.

Built instead, Hyprland-native and real:
- `~/jena-eyes/jena-eyes.py` on the laptop (stdlib only): grim `-c` capture
  ~1/s (0.1s per 1366x768 frame, cursor included), JPEG q80 to tmpfs
  `/run/user/1000/jena-eyes/`, sha256 change detection, latest.jpg plus a
  60-frame ring of changed frames, 120-entry index (ts/changed/bytes).
- HTTP on the tailnet IP only, port 8910: `/latest.jpg`, `/frames.json`,
  `/health`, `/stream.mjpg` (live MJPEG for any tailnet viewer). Read-only
  toward the desktop; never sends input.
- Runs as user service `jena-eyes` (unit in ~/.local/share/systemd/user/).
  grim needs WAYLAND_DISPLAY=wayland-1, XDG_RUNTIME_DIR, and
  HYPRLAND_INSTANCE_SIGNATURE (read fresh from /run/user/$UID/hypr/ each
  capture so compositor restarts self-heal).
- Proof standard met 2026-12-10: fetched latest.jpg over SSH and described
  her actual screen (Falkon on Penpot) back to her. Jena fetches frames
  the same way during GUI work to catch visual corrections.
- Gotcha found deploying: `~/.config` on this install is root-owned
  (drwxr-xr-x root, from the Dec 7 install), so `systemctl --user enable`
  fails (wants-symlink cannot be created). Service runs via `start`;
  boot persistence needs her one-time `sudo chown saidie:saidie ~/.config`.

## Jena Stage + live system view (2026-12-10)

**Jena Stage** (laptop `~/jena-stage/`, service `jena-stage`, tailnet-only
100.99.75.100:8911): one-to-one co-working page — live desktop (eyes MJPEG)
with click-to-point (POST /api/point {x,y,note} → marker drawn on a fresh
frame via ffmpeg drawbox, GET /api/point-frame), chat (POST /api/chat →
inbox/*.json → jena-terminal-inbox hook → worker replies appended to
chat.log), and real activity/work-log/code-preview/preview panels fed by
files Jena writes over SSH (activity.txt, work.log, code-preview.json,
preview.json; ages shown). VM source: `~/workspace/jena-stage/`.

**Jena's system view** (VM): Xvfb :99 + tkinter console tailing
`~/jena-vm-work.log` (append real actions via `~/jena-vm-log.sh`; activity
in `~/jena-vm-activity.txt`), ffmpeg x11grab → MJPEG on 127.0.0.1:8912,
reverse SSH tunnel to laptop localhost:8912 (`~/jena-vm-view/tunnel.sh`,
resilient loop). Restart all: `~/jena-vm-view/start.sh`. VM has no tailnet
interface to bind (userspace wrapper only) — the reverse tunnel is the route.
Gotcha: pkill -f patterns inside an exec bash -c script match the shell's
own command line and kill it; use bracket patterns in file scripts or
kill by PID from pgrep with a concatenated pattern.

**Top-corner window** (laptop): ffplay `-window_title JenaVM` on
http://127.0.0.1:8912/stream.mjpg, kept alive by `~/jena-vm-view-window.sh`
(waits for /health, restarts ffplay). Hyprland 0.57.2 Lua config:
`hl.window_rule({match={title="JenaVM"}, float=true, pin=true,
size="480 270", move="874 44"})` + `hl.on("hyprland.start", ...)` autostart
in ~/.config/hypr/hyprland.lua (backup hyprland.lua.bak-jena-20261210;
`hyprctl configerrors` clean; relaunch-by-rules proven). Classic
`hyprctl dispatch movewindowpixel` syntax is REJECTED on 0.57 — use
`hyprctl eval` with `hl.dsp.window.move({x=,y=,window=w})` /
`hl.dsp.window.pin({window=w})`, finding w via `hl.get_windows()` title
match. eval returns only "ok"; write results to a file from Lua to read
them back.

**Detail Guard** (`~/workspace/custom-skills/detail-guard/`): run the
defect checklist on a fresh frame before claiming any visual change done;
frame-diff.py for before/after region diffs.

## Low-RAM ops on this laptop (3.5 GiB usable — learned 2026-12-10)

- Falkon + QtWebEngine eats ~1.9 GiB alone. A parallel Rust build's final
  link step on top of it OOM-killed the Hyprland session (greeter
  crash-loop) at 14:00 EST. Rules: check free RAM before heavy builds;
  serialize builds (limit cargo jobs) while the browser runs; never start
  a second memory-heavy job beside a link step.
- SDDM recovery gotcha: `systemctl restart sddm` failed with Xorg
  `drmSetMaster failed: Device or resource busy` because a leftover ffplay
  still held `/dev/dri/card1`. Find holders by scanning `/proc/*/fd` for
  `dri/card`, kill them, then restart SDDM. Verify recovery by socket
  presence (`wayland-1`), compositor + shell pids, jena-eyes health, and a
  viewed frame — not by the restart command's exit code.
- A desktop that comes back unlocked after an SDDM restart does not prove
  boot-to-PIN: hyprlock-on-start did not visibly engage on that path.
  Boot persistence and the live lock test are separate proofs.

## Scoped sudo grant pattern (proven 2026-12-10)

When Saidie authorizes sudo work but the password is hers to type:

1. Never ask for the password in chat. Send a one-line script she runs at
   the PC that installs a scoped NOPASSWD grant
   (`/etc/sudoers.d/jena-ncom`) naming only the commands the work needs
   (pacman, chown, tee, usermod, systemctl, udevadm, install, chmod).
2. Before the grant arrives, build and stub-prove the post-sudo runner on
   the VM: PASS path, FAIL-stop path, and no-sudo path all exercised with
   stub binaries (deploy-script sandbox rule). When she says "grant done",
   the runner starts immediately — no re-derivation under pressure.
3. Gate irreversible or user-visible steps inside the runner (shell swap
   only after her approval; never lock the screen remotely — live lock
   test only with her at the PC).
4. Her photo of "SUDO GRANT OK" with the prompt returned is the proof the
   grant landed; verify with a real sudo call before claiming bundle done.
