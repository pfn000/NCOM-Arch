# NCOM spec inventory — everything Saidie specified, checked every audit
# Saidie 2026-12-12: "I feel like I'm keep having to remind you these things,
# and this is a very bad problem." If it's on this list, nobody waits for her
# to remind us. Status verified by frame/click-test, dated.

## Window controls (README spec)
- [ ] Pill (white, 28x6, Files spacing): swipe down minimize, up maximize, tap Info
- [ ] Arc: flick-inward close, scene blue, concentric 24px radius
- [ ] •••: tap app menu, hold move/lift, hold-to-edge snap preview
- [ ] Resize: hidden corner drag, dashed old-size line, live size label
- [ ] Controls anchored to own window, single set, never cover app UI
- [ ] Corners seamless/concentric, no cut-off ends, no hidden corners

## Bar
- [ ] Slim scene-blended frost, boot logo far-left real asset, clock format
- [ ] Real icon assets right, battery % bar, no SSID/app-menu text
- [ ] One bar only, small size

## Glass + taste
- [ ] Actual liquid glass: blur/refraction/dispersion, hue preserved
- [ ] Glow edge emissions, scene-sampled (hopeless beauty)
- [ ] Side-by-side vs her-picks photos every change

## Icons/labels
- [ ] Real assets only, no drawn vectors, no letter tiles, transparent logos
- [ ] No gray squares behind icons — icons + text only
- [ ] Labels one-line, no spill, uniform optical size

## Phone
- [ ] Swipe-up pill (her term): white mobile bottom pill, push up inside app lifts+closes to home
- [ ] Real nav icons, glass nav, Now dedup, no stretch/cut-off

## Apps
- [ ] Store: catalog/detail/download/verify/install real
- [ ] Browser: single controls, real favicons, seamless corners
- [ ] Launcher: no bleed, search clear, icons+text
- [ ] Single-instance, focus=raise, duplicates zero

## Process
- [ ] Quality gate + taste gate every change, output in report
- [ ] Sequential builds, RAM checked

## Message-audit additions (2026-12-12, owed until frame/click-proven)
### Window/gestures
- [ ] Quarter snaps split-in-fours option (2026-12-10, "split in fours")
- [ ] Dwell-to-insert: hold dragged window 2-2.5s between windows inserts it (2026-12-11)
- [ ] Minimized pill: circular real app logo + name centered, no dead space, no orange dot (2026-12-10)
- [ ] Files tab-pill/arc spacing translated to ALL windows; undo regressions (2026-12-11)
- [ ] No app trapped behind bar / unclosable; layering click-tested (2026-12-11)
- [ ] Controls/dials compositor-native, not fake overlay (2026-12-10, "stop the fake overlay")
### Scroll dial
- [ ] Camera-dial scroll replacement, native scrollbar gone, vertical+horizontal (2026-12-10, "looks so out of style")
- [ ] Dial shows only on direct strip hover, not corners (2026-12-10)
- [ ] Dial concentric radius, rounded ends; bottom dial too (2026-12-10)
- [ ] Pill+arc hide while scrolling (2026-12-10)
- [ ] Dial syncs 1:1 from first scroll movement, both dials move (2026-12-10)
### Bar/status
- [ ] Battery: handsome pill bar, black solid bolt charging, yellow 20/red 10/blink red 5, fills whole at 100% (2026-12-10)
- [ ] Clock 12-hour, one clock only, no pill-nesting, no sun-arc bar (2026-12-10/11)
- [ ] Tailscale: circular real icon, loading state, failure triple-flash, no visible number (2026-12-10/11)
- [ ] Device pill beside Tailscale with real service icon (2026-12-11)
- [ ] Hotspot icon-only, blinks green connected, no amber glow; single network spot, loading ticks connecting (2026-12-10)
- [ ] System status actions (reboot etc.) on top bar (2026-12-11)
- [ ] Glass pill tooltips matching glass elements (2026-12-10)
- [ ] Glass notifications, 24/36 corners, not overbearing (2026-12-10)
- [ ] Progress pill: app bubble, phase colors, real MB no fake % (2026-12-10)
### Dock/launcher/desktop
- [ ] Dock compact bottom pill, smaller icons, auto-hide, no reserved dead space, launcher not oversized (2026-12-10/11)
- [ ] Design blend: HyperOS Soft Light Glass + One UI structure + Huawei detail (2026-12-12)
- [ ] Kotlin/Compose-style UI language; Android Studio 2026 design as spec source (2026-12-11)
- [ ] No dashboards, no prototype-looking UI, no generated design images; real pins only (2026-12-11)
- [ ] No flat UI / glorified Java-CSS look; physical material with light (2026-12-11)
- [ ] Files etc. real programs, full-bleed content, hard silhouette, honest empty states (2026-12-11)
### Wallpaper/login/boot
- [ ] Layered parallax wallpaper, high-res, Pinterest scenic themes; ethereal-castle kept, Nebula/sunset deleted never restored (2026-12-11)
- [ ] Scene clock in clouds, raised; no fake subtle movement/breathing; PC hardware only, no phone/mouse gyro (2026-12-11)
- [ ] Living-wallpaper login, sun rises with real update progress; no login/PIN breaking flow (2026-12-10/11)
- [ ] OuijaBoard dominant boot: real boot logo, no Arch logo, no choose-boot menu (2026-12-11)
### Browser/store/apps
- [ ] Browser light on RAM, sign-ins persist incl. Google; OS-level Google auth (2026-12-10/11)
- [ ] Apps look complete: uniform icon optical size, no spill (2026-12-12, "apps don't look complete")
### Phone/mobile
- [ ] Phone shell Phosh-style, movable real phone (not mislabeled preview), not covering desktop (2026-12-11)
- [ ] Three-finger-up launcher gesture (2026-12-11)
- [ ] Mobile connect works without watchdog wait; RDP seats get current binary (2026-12-12)
- [ ] OuijaBoard hub: click opens status, exact 1:1 device photo/model, history tracker, authenticator handshake (2026-12-10/11)
### Process/accountability
- [ ] No unasked additions ever (2026-12-11, "STOP PUTTING SHIT IN THAT I NEVER ASKED")
- [ ] Quality automation every change + hourly; skipped item escalates louder each skip (2026-12-12)
- [ ] Message-audit automation: her chat asks become to-dos, never dropped until done (2026-12-12)
- [ ] Screenshots sent while away; preview shows real current work or taken down (2026-12-11)
- [ ] Design pack on PC for another AI, kept current (2026-12-12)

## Full-scan additions (2026-12-12, all 345 laptop-related user msgs, owed)
- [ ] Bar icons expand on hover to full detail (speaker → speaker 40%) (seq4115)
- [ ] Wake laptop remotely from anywhere, only this laptop (seq1354)
- [ ] No sleep lid-closed/autosleep off; network survives lid close (seq1456/6020/7552)
- [ ] Live desktop mirror/stream she can watch, visible cursor, no fake claims (seq1452/1691)
- [ ] Loading bar with % during installs/debugging (seq968)
- [ ] All drivers/hardware working, persist every boot (seq6416/6732)
- [ ] Close browser tabs when done testing, no tab spam (seq6600)
- [ ] REA + KiCad usable on laptop, access her apps (seq1961)
- [ ] OpenCode kept latest (seq2682)
- [ ] Ouija PCB topology: real bus-enumeration mapping, laptop facing camera, no made-up boxes (seq7721/7938/7985)
- [ ] Glass folders: live file preview inside, open/close/zip animation, blur (seq9172)
- [ ] Theme adapts natively to any background (bright/cyber/anime/shitpost) (seq9358-9392)
- [ ] No two exit buttons — arc is the close (seq10966)
- [ ] RDP landscape = normal desktop, portrait = mobile (seq12440)
- [ ] Boot: single white NCOM logo centered, no loading bar (seq11288)
- [ ] SELinux working + Android UI system-wide (seq10814)
- [ ] Browser: low RAM, adblock, native scroll dial, HEIC support (seq7142)

## Unfiltered audit additions (2026-12-12, all 1008 user msgs read, owed)
### Lock/login — newest wins
- [ ] Skip/bypass lock+login by default, keep it that way (seq1683/7716/10896 "get rid of that ugly ass login screen"); living-wallpaper login item above is SUPERSEDED unless she re-asks
- [ ] Jena can log in at login screen when needed, own visible colored cursor typing (seq1478/1506/1508)
### Mirror/cursor/access
- [ ] Live mirror in chat, 120 FPS target, not buffering/black (seq1691/1701/1721/1892/1908)
- [ ] Jena's OWN cursor: colored, different shape, fast, never her main cursor (seq1713/1717/1849)
- [ ] Control+stream when laptop not on her lap / not logged in by her (seq1830)
- [ ] Commands given correctly + backticked; never re-ask access/steps already given/tried (seq1384/1430/1979/6328)
- [ ] No token/usage burn with nothing working (seq1981)
### Hard rules/process
- [ ] Real by default; prototype/fake only if she says so; no fake cursors/animations/claims (seq528/875/1335/2169)
- [ ] Full access blunt take-charge on her machines: call out bad RAM/bloat/trackers, clean clutter, no useless downloads (seq354/359/565/2238)
- [ ] Auto self-upgrade + skill hunting/vetting; memory never loses detail (seq246/337/342)
- [ ] Watch/record her usage to spot defects herself (seq4386/4579)
- [ ] Don't break her PC; remove unused; learn from mistakes, no apology letters (seq9715/9759/9764/9774)
- [ ] Jena terminal: sexy TUI, live tasks/commands, two-way messaging (seq614/626)
### Capability (laptop)
- [ ] RE powerhouse: plug device → debug, board map, schematic from pulses, 1:1 KiCad rebuild (seq2692); REA+KiCad+apps access (seq1961/2004)
- [ ] OpenCode (not Claude Code) + Fable 5.2/Astra, key actually usable, she can fix key herself with given steps (seq2692/3036)
- [ ] Real named agent swarm, no fake; projects reach functional; no ship/sell push (seq2789/2801/2881)
- [ ] Desktop optimized for 3.5GiB; browser Rust+Kotlin tiny-but-powerful (seq8766/8938)
- [ ] Replace Hyprland+Noctalia with NCOM desktop system eventually (seq8766)
- [ ] USB-C charging driver/fast charge — hardware-blocked, stays owed/blocked honestly (seq6721)
### Controls/dial detail
- [ ] Glass wraps around elements, not a line (seq4115); dial camera side-view numbers, notches outward, tactile, normal-scrollbar width (seq4801/4902/5027/5187)
- [ ] ••• move must not reset location; resize arc must not move window (seq4203/4247)
- [ ] Any-photo 3-layer wallpaper segmentation (seq4859); parallax sourced online, full-res/4K, hopeless-beauty ethereal (seq8886/9511/7572)
### Network/remote
- [ ] Reachability must not depend on her Wi-Fi or hotspot; Remote-PC connectable lid-closed (seq12513/12537/12540) — supersedes hotspot-dependent route
- [ ] Wi-Fi auth loop fixed permanently; autoconnect Shadow+Hummingbird (seq6328/6444/7266)
- [ ] Bluetooth fallback network worst-case; Bluetooth discovery works (seq6020/7242)
- [ ] Tailscale: green = icon dots not background, real logo not star, disconnected never flashes connected, connecting blinking white + real status text (seq8629/8706)
- [ ] No invisible clickable elements (seq8729); single Hyprland session, no login lockout (seq7312)
- [ ] Pac-Man icon Easter egg for pacman progress (seq6451)
### OuijaBoard/Android
- [ ] Boot staged sequence (seq7608) SUPERSEDED by single centered white logo, no loading bar (seq11288) + dominant boot mgmt (seq11482)
- [ ] Hub: CPU/memory/GPU bars with real logos, correct drive icon, QR Bluetooth hail, exact red-lid device, no-bg photo, sketch layout exact (seq7721/7916/7950)
- [ ] Master options (browser/files/terminal/Stage/lock/reboot), minimizes to bar icon; OS lives on OuijaBoard (seq11213/11229)
- [ ] Android: ART/framework/services, binder proof, prebuilt userspace, Android Studio apps compatible, APK store functioning, light+dark icons, XR eventually (seq10233/10246)
- [ ] Bottom bar mobile-only; phone not front-center locally, remote defaults mobile; native port not VNC (seq10018/10233/10945)
- [ ] Three-swipe launcher replaces old, dock works, phone bg not blurred, launcher actual glass (seq10945/10956)
- [ ] Authenticator/passkeys via bar icon, OpenMinis handshake, QR fallback; logs on Minis accessible (seq11291/11571)
- [ ] USB device → hostmaster reboot → bare-metal binary RE; Muse+OuijaBoard↔Minis MCP; Minis native desktop (seq11598/11620/11660)
### Minis/iOS
- [ ] No Straitly key for Minis ever; preview-short in terminal; one-line commands; real app not URL (seq8096/8149/8615)
- [ ] Toggles already ON — never re-instruct; history/data home = PC (seq12312/12322)
- [ ] siboot/SideInstaller iOS app background audio hail-able; OuijaBoard iOS hub/service cellular fallback, magic connect, don't break it, Minis≠OuijaBoard (seq12204/12210/12218/12299)
### Design detail
- [ ] Realism/texture/shadow alive physical; no useless space; layering; tight edges solid; lighting effects; skeuomorphism restraint (not FL Studio) (seq9267/9304/9319/9327/9455)
- [ ] Kotlin final UI language, steer away XML; taste from her Pinterest pins, generated images banned (seq9099/9209/9882)
- [ ] Don't delete Bazzite/App Store (seq9059/9077)
- [ ] Mobile pill: swipe up on white home-indicator pill inside app closes app to home
- [ ] RAM offload: when laptop intense/memory lacking, call OuijaBoard on phone via Minis (2026-12-12)
- [ ] Minis installer prints 'agent started correctly, safe to close Minis' when verified (2026-12-12)

## Verification 2026-12-12 (frames 350-396)
- [x] Corners seamless/concentric browser (367, zooms 368-371) — fade junction, no square notch; floating-panel melt visible, her verdict pending
- [x] No gray squares launcher (372) + phone grid/dock (376/395); hub tiles are glass action cards, no per-icon square (383)
- [x] Mobile pill swipe-up closes app to home (394->395, pill overlay above apps, log pill-swipe mode=2)
- [x] Store catalog 40 apps + Installed badge (377/396); install proven earlier pass
- [x] Bar boot logo/clock/real icons/no SSID (367); one bar
- [x] Labels one-line no spill, real assets, transparent logos (372/376)
- [x] Quality+taste+hidden-corner gate PASS; sequential builds RAM-checked
- [ ] Desktop pill/arc/•••/resize gestures: single set visible, gestures NOT re-proven this pass
- [ ] Glass refraction/emission: present on phone/bar, not re-judged this pass
- [ ] RDP seats: old phone binary, pill overlay desktop-seat only (Weston layer-shell unproven)
