# Awl progress

2026-12-03 v1.0.0 (AWL_100.md), the first public release. The project folder went from about 47 GB to 0.7 GB. Awl-Flow-Setup.exe installs Awl Flow for the user with no admin rights or terminal: Start menu entry, Settings → Apps uninstall, optional start at sign-in. Update Awl downloads and installs the newest GitHub release and restarts. When Awl Flow starts at sign-in, it prompts when a newer version is out ("Don't show again for this version"). The code is public at JeremiahOladele/Awl-Flow as one fresh commit; the full history is in the local branch history-0.8.0. Gates pass; identity is byte-identical, CPU 8/8 and GPU 8/8. Five older native timing/fixture tests fail; they are outside the gates and reported. Notification access needs Developer Mode until the app is code-signed. Releases: releases/Awl-Flow-1.0.0.exe and releases/Awl-Flow-Setup-1.0.0.exe.

2026-12-03 v0.8.0 (AWL_FLOW_RENAME.md): the product is now Awl Flow (owner). Awl-Flow.exe; data in %LOCALAPPDATA%\Awl-Flow, with settings, favorites, wallpapers and sidebar slots copied once from Awl-Rust-Dev (old folder untouched); package identity Awl.Flow (owner re-registers); logo detail "Awl Flow v0.8.0"; auto start uses Awl-Flow and removes the old value when flipped. No pixel changed (GPU identical to spring-gpu). 384 tests pass. Release releases/Awl-Flow-0.8.0.exe (SHA-256 864EDA1F86F47452B9F749B4E81871FE146CCF626494BBBAED2DEF8806AF4C11); owner steps 1–4 open.

2026-12-03 v0.7.0 (AWL_070.md): Awl Runner slower (200→440 DIP/s, +20 every 100 points) with jump and level-up sounds; the Awl logo detail shows "Awl v0.7.0"; ">Calculator" turns search into a calculator (typed or clicked; brackets, + − × ÷, x², √, ^); Compressor, Converter, Quick Browse and Update show "Coming soon"; Config has "Start Awl when you sign in". All gates H1–H10 pass (382 tests; CPU 8/8, GPU identical to spring-gpu). Release releases/Awl-Rust-Dev-0.7.0.exe (SHA-256 B9817A068CC3B07CFFD89CEDD0267BF3E9841F4704F54BC912A836384B520D27); owner checks 1–5 open; naming undecided.

2026-12-03 v0.6.0: Awl Runner (AWL_RUNNER.md). With no notifications the Notifications tab shows an idle scene; a click opens an original runner game (Awl mascot, rocks, drifting shapes; Space/Up/click jump, Down ducks; score and best). A notification arriving while playing shows a dot on the tab; X, closing the drawer or another tab leaves the game. Space/Up/Down are taken only while the game screen is open. The recording report sits in the top-right corner joined to the top and right borders and can be dragged away (snaps home within 48 DIP); the move cursor shows over the capture region. All gates G1–G9 pass (372 tests; drawer native 128 cases idle 0/0; CPU 8/8, GPU identical to spring-gpu). Release releases/Awl-Rust-Dev-0.6.0.exe (SHA-256 CAF4C68D5FD500671B57FCC2247296A39EDEDE20854D4D3BB6F45167D713074C); owner checks 1–4 open.

2026-12-03 v0.5.1: bug fix of 0.5.0 (owner report): the capture bar was hidden under the dimmed picking layer (composition z-order reversed), and Esc quit Awl (Esc hotkey id = quit hotkey id, since the Performance panel). Both reproduced by failing tests first, fixed in one attempt; all gates pass; CPU 8/8, GPU identical to spring-gpu. Release releases/Awl-Rust-Dev-0.5.1.exe (SHA-256 A438FAE7B10B616C49F3CA5E2481451B37927328022A453B02D8CC488B446912); owner checks 1–6 of 0.5.0 open on 0.5.1.

2026-12-03 v0.5.0: Awl Capture attached to the border. The capture bar, the review panel and the recording report (now top right) are sections of the border's one field; with the topdash open they hang from it and move with it. After a capture the desktop is live and the review stays until Done, close or Esc. Recordings play inside the review (Media Foundation: play/pause, seek, time, sound). The closed topdash's bump is fixed (A1 difference 0). All gates pass (360 tests; A7 player 5/5; CPU 8/8, GPU identical to spring-gpu). Release releases/Awl-Rust-Dev-0.5.0.exe (SHA-256 CAA2A298171871CD62B346C8B7EFC7F81B1D7CB54EE29DBA5ECACAD5E854F3EA); owner checks 1–6 open.

2026-12-03 v0.4.0: Awl Capture (screenshots and recording, one release by owner decision). Print Screen opens a frosted capture bar with a Screenshot/Record switch over a frozen, dimmed screen. Screenshots save as PNG to Pictures › Screenshots; recordings save as MP4 (H.264, AAC from the microphone, quality 144p up to the screen height) to Videos › Screen Recordings, with a top-left recording pill (time, live size, Pause, Stop; Print Screen also stops). Both open a review page (Copy, Save as…, play for videos, Compressor/Converter stubs). Awl's frost is in shots and recordings. All gates pass (355 tests; native R6/R7; CPU 8/8, GPU unchanged). Release releases/Awl-Rust-Dev-0.4.0.exe (SHA-256 2D3815F0D5B39B0FF643E1DD229C87891ED2FCF570FE7D52D4C9762732308E52); owner checks 1–9 open.

2026-12-03 v0.3.0: Config gains Frost, Element contrast, Animation speed and Springiness sliders (saved, applied live; defaults identical to before); Performance values animate slower (1.6 s) with a bell-curve speed. All gates pass (333 tests; CPU 8/8, GPU unchanged). Release releases/Awl-Rust-Dev-0.3.0.exe (SHA-256 C3C892E580835723F695AE8D0CE5A8EBE13947238AF179731910ECA5E07DD286); owner check open.

2026-12-03 v0.2.0: Performance panel values animate into place on open (gauges sweep, bars slide, battery fills like a water tank) and glide on new readings. Project cleaned from ~97 GB to ~5.7 GB (target removed; frozen references moved to evidence/baselines). Versioning MAJOR.MINOR.PATCH begins (0.1.0 = previous state). All gates pass (327 tests; CPU 8/8, GPU unchanged). Release releases/Awl-Rust-Dev-0.2.0.exe (SHA-256 61799880FE050FEB3BD87BE182C9E576C21F9EE87A9866B9776F9135D60C8A74); owner check open.

2026-12-03 bug fix: Performance panel values now update live while it is open (the panel view joined the strip repaint key). Reproduced first; fixed in 1 attempt; all gates pass. Release target/performance-live-release (SHA-256 F6EE619250B56F1C38BC7C549FC1834AC16E6A90E42703899E03AA8ACC6398C4); owner check open.

2026-12-03 top-edge Performance panel: a click on the top border drops it down; one Performance tab with CPU, GPU, Battery, Storage, Network and Memory cards from live, visible-only sampling (no CPU temperature, owner choice); outside click or Esc closes. Picker plate now covers the name. All gates pass (325 tests; CPU 8/8, GPU unchanged). Release target/performance-release (SHA-256 1E406BD385ADEA3550D3B612DB6F15E7B2BE62F55108905C6831009B611DB5EA); owner check open.

2026-12-03 wallpaper picker: Delete removes the middle wallpaper from the list (files untouched) and selects the right neighbour, else the left, else "+"; the selected card sits on a frosted plate instead of an outline. All gates pass (321 tests; CPU 8/8, GPU unchanged). Release target/wallpaper-delete-release (SHA-256 1E553368556981CD8A1FA23A14521376074B39181B0598F7C67301ECAA4AD3A0); owner check open.

2026-12-02 frosted hover everywhere (search rows, dock, drawer tiles and links, notification buttons) and an Update Awl command stub (listed before Quit Awl; does nothing yet). All gates pass (318 tests; CPU 8/8, GPU unchanged). Release target/glass-hover-release (SHA-256 DBCC3DA428B89B0B10A096B78D981EAD23FDEA74C4013CFF08B02FB644B30E55); owner look check open.

2026-12-02 bottom-edge search trigger: only a revealed taskbar or a fullscreen app now blocks it (owner decision); maximized and normal windows no longer do, which made it rarely work. Reproduced and fixed in 1 attempt; all gates pass (318 tests; CPU 8/8, GPU unchanged). Release target/search-edge-release (SHA-256 940F10EA389091F7386B08D2A57AAE43A5FDD40CCEF13F9A8ED98BE85FA2EF21); owner check open.

2026-12-02 bug fix: random exit when opening app search ("invalid active section depths"). Reproduced with irregular frame timing; fixed in 2 attempts (f64 depth cap at the field limit; list top and rows ride with the section while it springs). All gates pass (317 tests; CPU 8/8, GPU unchanged). Release target/search-crash-release (SHA-256 11AF3BF55656C6FA8193578F91F585B95F44B58A4AA8546C2E345B4F87AFF41C); owner check open.

2026-12-02 Quit Awl command: `>quit` closes Awl through the normal teardown (taskbar given back if hidden); listed last, one scroll below Config (owner chose 6 visible rows). All gates pass (316 tests; CPU 8/8, GPU unchanged). Release target/quit-command-release (SHA-256 AB6EE07320E0FEF51C9AADE2435D3847024FDC2A86CE12867880AA0021614089); owner check open.

2026-12-02 notification list checkpoint 3: fixed expanded cards ending under the clear button; expanded cards get a per-notification delete button; a deleted notification swipes right and the gap closes; clear all makes the cards fall out of view (pushing each other, no overlap) before Windows is cleared. All gates pass (316 tests; CPU 8/8, GPU unchanged). Release target/notification-motion-release (SHA-256 3C96DCECC78CECB49E1FAE89C5CC657177A7EE30C3DF750FAD6A59166F26E739); owner check open.

2026-12-02 notification access checkpoint 2: the Notifications tab lists real notifications as one card per app (logo, name, time, count badge that expands), with scrolling, change events and clear all; contents stay in memory and are never logged. All gates pass (310 tests; CPU 8/8, GPU unchanged). Release target/notification-list-release (SHA-256 20E68FBC40D31451E3B2EB33BD4CA9BCF22454C471F61A08FAC20BA433797939); owner check open.

2026-12-02 notification access checkpoint 1: sparse package identity (Awl.Rust.Dev, owner-run register/update/unregister scripts), read-only access status, and an explicit Allow access request; the Notifications tab shows the real state. All gates pass (307 tests; CPU 8/8, GPU unchanged from the accepted spring release). Release target/notification-access-release (SHA-256 80BCC8C55FE7918FBAB3828826CECDBC8F8A40CC8FCC107654A23083CF11D311); owner registration and consent open. Checkpoint 2 (the notification list) not started.

2026-12-02 spring motion COMMITTED (option B, owner accepted): opening, resizing and expanding motion springs with a ~9% overshoot; sections reserve 10% overshoot depth. Workspace, native 2/2, preview pass; identity CPU 8/8, GPU 4/8 identical with the other 4 within 2/255 on seam pixels (accepted). Release target/spring-release; owner feel check open.

2026-12-02 spring motion: STOPPED at gate 3. Spring curve and call sites are in the working tree (uncommitted); workspace tests pass with five in-flight assertions moved to the spring envelope. Section depth may not exceed nominal (geometry rule), so sections cannot overshoot; the owner chooses option A (springs inside sections only) or B (reserve overshoot depth). No release.

2026-12-02 Quick Browse stub command (between Wallpaper and Config; nothing implemented) and level-following slider icons (speaker 0-3 waves with a cross at 0%, sun rays grow with brightness). All gates and CPU8/GPU8 identity pass. Release target/quick-browse-release (SHA-256 06F7B41069AB6C361C606A2733FA7C9C4337E25D0EB64A6A415E49237E4AFC7B); owner slider check open.

2026-12-02 search config: placeholder "Search apps, or type > for commands"; new `>config` command opens a Config view with one flat switch, "Hide Awl from recordings" (saved in settings.json; off makes Awl visible to capture and frosts from the wallpaper image). All gates, native 2/2 and CPU8/GPU8 identity pass. Release target/search-config-release (SHA-256 92429A04455D462B8932B8637686D13520895906D5F7C4AE4DF6A54FDF59164D); owner recording check open.

2026-12-02 frosted-glass border: wallpaper snapshot (Wallpaper Engine preview or Windows still) blurred under a 60% tint, enabled by default config. Blur gates, regressions and feature-off CPU8/GPU8 identity pass. Release target/frost-build (SHA-256 D05FF49CA9FF230826C8F89B7F90F84497D439EE78E3BF5660B58ADEE1A31657); owner look check open.

2026-12-02 polish: slower clock roll, weekday-only smaller, stronger dock inner pills, strip clicks keep the drawer open. Tests and CPU8/GPU8 pass. Release target/polish-build (SHA-256 60DDE4D2DD83BA4EC00579B89F5FDAEAA6135DBA77987E9E67F6EA4137D328BA). Slice 5 owner-confirmed.

2026-12-02 slice 5 software COMPLETE: real hotspot (tethering) and cellular (radio) switches with live state in drawer and sidebar, drawer inner panel with frame border, smaller date, higher-contrast pills, rolling clock lines. All gates and CPU8/GPU8 pass. Release target/panel-live-build (SHA-256 B52BBC6DB987D2DDF08BBF4328023989CD4B6D3E489B0B6E8ABD064B033BD6CC); owner check open.

2026-12-02 slice 4 software COMPLETE: drawer drag-to-swap with gliding/eased animations (Edit removed), Wi-Fi tile shows live connectivity, usage rings animate before values show, Favorites/Pinned click opens Home. All gates and CPU8/GPU8 pass. Release target/drawer-motion-build (SHA-256 BB370E56BF37BF9B74B228404711B0DBAADDB4E6EE25D45683D1B9C7200EECAA); owner check open.

2026-12-02 system panel overhaul (slice 3) software COMPLETE from the approved mock-up; owner desktop acceptance OPEN. All slice-3 gates, regressions and CPU8/GPU8 pass. Release target/panel-overhaul-build (SHA-256 73C965A0FBAF51E69ACB66708893FD9DF4A3A366BFE3D0FDA933168BCE3E57CA).

2026-12-01 OWNER ACCEPTED ("All good"). Fixed: edge-opened panels clipped by a stale live region (edge changes no longer raise the live floor); detail usage rings only for running apps and no Android path matches; detail dismisses after its app closes via X. Release target/section-fix-build (SHA-256 540D6058552B5CA23EDE08230AF31D68F191F833546F1003D79455729ED8B534); owner check open.

2026-12-01 OWNER ACCEPTED ("both work now"). Search takes keyboard focus from any foreground app (AttachThreadInput fallback; cross-process native test 5/5). Edge activation: stale slider-hold repair plus quick_edge diagnostics; not yet reproduced. Release target/focus-edge-build (SHA-256 62D33E984F259094981B70E7D891E17D99788DAD04849E626375AC851D1FD834); owner check open.

2026-12-01 owner bugs fixed: drawer no longer closes on the capture-release Cancel after a pull; open runtime panels (drawer, search, background, power) are no longer sliced by covering windows. Regression tests reproduce both. All checks and CPU8/GPU8 pass. Release target/drawer-fix-build (SHA-256 81438E9204DD5161181FC1AA2EB009BA688C7843645DF6D43D01ADA3EDD75590). Owner desktop check open; the detail panel was already protected (screenshot needed if it still cuts).

2026-12-01 OWNER ACCEPTED BY EYE ("smooth now"). Drawer stays open until outside click (hold_reveal). Animation checkpoint 2: three attempts used and STOPPED as reported. Exact adaptive extractor (identical outlines, 1.5–6x faster synchronous prep) plus owner-approved draw-first/live exact input while moving. Visual frame work is 1–2 ms median (from 29–165 ms); the frozen p95 gate was missed only by the first frame's vsync wait (17 ms) in 2–5 of 8 cases. All correctness gates and CPU8/GPU8 pass. Release target/animation-lag-build (SHA-256 FDBF81777F079F45E58E4389815C51D421203BC7FE5F2CA16EA2E8546887E00B). Owner judges feel.

2026-12-01 right-edge panel slice 2 software COMPLETE; owner desktop acceptance OPEN. Drawer, tabs, 38 settings rows, slot assignment/persistence, sidebar slot icons, inline Wi-Fi/Bluetooth with StateChanged confirmation and Settings fallback. Owner decisions: permanent right-strip reservation (+1.36 MB on 1600x900@96), 512 DIP cap, skip unused text clip. Gates: 100-case budget matrix (12 pre-existing rejects recorded), 88 native drawer states stable/exact/0 rebuilds, 10 s idle 0/0, workspace 239/0/96, existing native regressions PASS, CPU8/GPU8/pre-blur CPU8 identical. New release target/system-drawer-build (SHA-256 1D7C6C53F4B0F1BB41A294A87544FCFE51B54513081747282E11EFAFE1C08C80). Real radio/Settings actions owner-run.

2026-12-01 right-edge panel slice 1 (core model) COMPLETE; nothing visible yet. Git housekeeping: all work committed, branch renamed master→main, LF working copy, partial temp objects removed. New awl-core system_panel: 38-entry setting catalog, three distinct slots with bounded versioned persistence, pull/slider arbitration, f64 drawer geometry/layout matrix, fake-backend radio toggle and NotEnabled/bounded/redacted feed model. All 8 frozen slice-1 gates PASS: 7 new tests, workspace 230/0 failed/92 ignored, fmt clean. No drawing/wiring/radio backend/native/idle/legacy runs or release. Identity spike exe is built (hash re-verified, unregistered); owner commands C–F not run. Next: slice 2 after owner authorization.

2026-11-30 identity spike artifacts REVIEW-READY, unbuilt/unrun. New isolated sibling crate/source/manifests/assets/scripts; exact commands/output/feature inventory in IDENTITY_SPIKE_REVIEW.md. Executable exclusively Awl-Identity-Spike.exe; nine Windows features await approval, none enabled. Product Cargo unchanged; SDK manifest/static/parser checks pass with limits; no registration/access/trust/policy/device changes. STOP after owner step4. Parallel panel/settings later allowed with no feed; inline Wi-Fi/Bluetooth amendment and fake-only device mutation tests recorded in AGENTS/DECISIONS/feasibility. No product release.

2026-11-30 sparse identity research/plan checkpoint COMPLETE; runtime spike and UI NOT started. Owner sparse-only/standalone/opt-in/privacy/staging conditions recorded in DECISIONS.md. Read-only machine checks and four syntax-parsed, unexecuted command blocks; no registration/trust/cert/policy/notification access or product/build changes. NOTIFICATION_IDENTITY_SPIKE.md contains exact proposed commands, rollback, future tool contract and unresolved native consent/count-bound limits; SYSTEM_CONFIGURATION_FEASIBILITY.md maps every setting. STOP at owner-requested research boundary before registration. Real feed remains a later checkpoint.

2026-11-30 right-edge panel: source/API diagnosis and concrete review draft in RIGHT_SYSTEM_PANEL.md. No implementation/release yet. Real Windows notification access needs a package identity/capability plus user grant; ask owner under AGENTS.md architecture rule before changing distribution. Alternative Awl-only events must be an explicit scope choice. Native one-HWND panel, configurable three status slots and frozen gates are specified; no private notification inspection or device changes.

2026-11-30 portable Godot discovery repair complete: registered the unique GUI executable inside the owner-supplied .exe-named folder using a user Start-menu shortcut. AppsFolder changed from absent to present, exact target preserved and Shell item resolution passed; no launch. No Rust changes/new build. Owner restarts Awl and checks search/launch; see PORTABLE_APP_REGISTRATION.md.

2026-11-30 dock/detail actions checkpoint complete: Pinned/Favorites successful selection collapses its category; application icon hover shows name only, actual detail hover expands compact usage; red X posts validated normal close.222 workspace tests,48 staged native states,342 detail/lifecycle frames,72 panel states,B4/idle andCPU8/GPU8/pre-blurCPU8 PASS. Fresh offline release/hash/CMD command in HANDOFF.md; real application/unsaved-work checks remain owner-run. Prior animation repair remains partial; adaptive contour proposal has not started.

2026-11-29 animation three-attempt checkpoint FINISHED; overall stutter OPEN.
Relative performance/geometry/input/image/idle gates pass;219 workspace tests,
88ignored, native72 states, B4/10s0/0 and CPU8/GPU8/pre-blur CPU8 PASS. Active-loop
pacing16.6ms median; geometry-changing preparation still47–87ms p95, not60Hz.
No claim that lag is fully solved. Improved release/commands/hash in HANDOFF.md.
Adaptive exact contour-traversal proposal in ANIMATION_REPAIR.md needs owner
approval for a new checkpoint; not implemented. Three bounded fixes used.

2026-11-29 search/controls crash software repair COMPLETE; owner desktop OPEN.
Attempt1 fixes monitor-cropped attached label contour domains. Reproduced E_FAIL
before repair;36 core cases,216 workspace tests/86ignored, format/diff, native72
open/close/input/lifecycle states and10s idle0/0 PASS. Eight generated frames
reviewed. Fresh offline release CPU8/GPU8/pre-blur CPU8 identity PASS. Earlier
native fixtures missed CPU extraction during partial opening; new regression
covers it. No threshold/architecture/hook changes. Commands/hash/next owner step:
HANDOFF.md and PANEL_CRASH_REPAIR.md. No next checkpoint begun.

2026-11-29 compact usage software slice COMPLETE; owner readability OPEN.
28DIP rings,8DIP labels,11DIP title;236x94DIP panel.215 workspace tests pass,
85ignored; format/diff, native18/342 coverage/input/B4/10s idle, nine-frame review,
fresh offline release and CPU8/GPU8/pre-blur CPU8 PASS. Assertions unchanged.
Final hash, exact start line and owner next step: HANDOFF.md. No next slice begun.

2026-11-29 usage details software slice COMPLETE; owner desktop acceptance OPEN.
Filled category glyphs, logo/app CPU/RAM/GPU rings, title-bound lifetime-validated
process targets and visible-only/coalesced sampling implemented. Workspace215/0,
85ignored; format/diff, native18/342 coverage/input/B4/10s idle, nine-frame privacy
review and fresh offline release CPU8/GPU8/pre-blur CPU8 PASS. No threshold changes.
Real app attribution/GPU providers and physical interactions remain owner-run.
Final commands/hash/change list: HANDOFF.md, USAGE_DETAILS.md. Earlier entries below
are historical; no next checkpoint begun.

2026-11-29 Favorites/overflow/bridge software slice COMPLETE; owner desktop
acceptance OPEN. Empty-hidden/saved-order Favorites, activation/catalog launch,
fit/page/sideways,150ms grace and exact moving input implemented. Workspace
209/0failed/84ignored, format, native field/input/B4/idle, text, fresh offline
release and CPU8/GPU8/pre-blur CPU8 PASS.106 generated frames reviewed. AppsFolder
96/96 resolution/helper matching+launch pass; real installed launches/focus,
physical pointer/taskbar checks remain owner-run. Prior STOPs below historical
and resolved. Current commands/hash/next step: HANDOFF.md, OWNER_VERIFICATION.md.

2026-11-28 dock overflow continuation STOP: fit/page/sideways implementation
compiles; original height matrix3/3 and new three-DPI/five-height paging/overlap
matrix PASS. Native800x300DIP allocation fails existing top+bottom reservation
guard before sideways input checks. No guard/threshold change, no new release.
Next scope needs owner direction on short-height nominal allocation. Evidence:
DOCK_OVERFLOW.md and HANDOFF.md. Prior Favorites stale-count gate is resolved.

2026-11-28 Favorites dock/detail bridge slice STOP: cargo check and four focused
tests pass, workspace fails existing height matrix (six fixture categories vs
Category::ALL now7). No assertion/threshold change. Native fixture written but
not run; no new release or legacy certification. Await owner direction on the
stale fixture assumption. Evidence/next step: FAVORITE_DOCK_BRIDGE.md, HANDOFF.md.

2026-11-28 detail slice: software checks complete, OWNER DESKTOP ACCEPTANCE OPEN.
Owner-authorized diagnosis confirms expected4/5/4 B4 lifecycle before/after;
no extra attached strip. Strengthened90-case/2430-step native gate PASS360.92s,
10s idle11160/2520 unchanged; existing edge regression112 updates/0 rebuilds/
empty commits and idle0/0 PASS. Text BGRA30/30, workspace200/0failed/80ignored,
format, NEW offline detail release and CPU8/GPU8/pre-blur CPU8 PASS.90 generated
frames reviewed. AppsFolder resolution96/96 PASS; actual launches, hover/focus/
taskbar remain owner-run. Clock-hover/top-bottom attachment are not implemented;
only renderer fixtures and top/bottom-adjacent positions are tested. Earlier STOP
is historical and resolved. HANDOFF.md has exact commands/CMD start line.

Current border slice - 2026-11-28: attempt2 repair ready for OWNER DESKTOP CHECKS.
Eight geometry tests, native endpoint/control input, stable surfaces and static
10s idle0/0 PASS. Workspace197/0failed/77ignored, format, NEW offline release
full-edge-reveal-build and CPU8/GPU8/pre-blur CPU8 identity PASS. Fourteen generated
frames privacy-reviewed. Real covering-window/taskbar/corner/DPI and earlier
launch/hardware checks remain open. EDGE_REVEAL_REPAIR.md records protocol;
HANDOFF.md contains exact commands and CMD start line. No next checkpoint begun.

Current launch repair - 2026-11-28: attempt1 resolves96/96 mixed live targets
(32 per kind), preserving all stored identity bytes. Display formatting and
identity reconstruction were ruled out; the fix qualifies failed desktop
lookups within AppsFolder. Generated helper launch/default-command32, workspace193,
format, static idle0/0, NEW offline release and CPU8/GPU8 PASS. Ready for OWNER
real-launch checks, not a claim that installed apps were launched in the sandbox.
Exact release/start line and receipts: HANDOFF.md and APP_SEARCH.md. Historical
STOP records below remain preserved. No new features/dependencies or Git writes.

Latest search checkpoint — 2026-11-28: implementation and available software checks
complete, OWNER HARDWARE ACCEPTANCE OPEN. Workspace191/0failed/72ignored, format,
unarmed/armed hook lifecycle, synthetic quit/shutdown/Escape, native search
motion/10s idle0/0 and fresh release CPU8/GPU8 pass. Build/commands/limits:
[HANDOFF.md](HANDOFF.md). Historical milestone and STOP records below are preserved.

Updated: 2026-11-14. **B2 DONE by owner acceptance with documented limits. B3 CLOSED NOT DONE under D073/D076; D0Dock spike is IN PROGRESS.** The frozen Round 3 WPR + PresentMon trace has 435 active updates and 289/271/254/247 above-2x chain intervals. WPR/PresentMon observer overhead on this Intel iGPU is likely but unproven; the analyzer's refresh-counter deltas also reflect event cadence, so the result does not alone prove a presentation stall untraced. D076's bounded no-wait/single-commit/lower-priority-worker change was compared untraced without a new pacing-gate claim and did not improve every distribution. Owner observation after D076: normal use smooth and the fast-drag hitch is gone. [Trace and closeout](B3_GPU_REPORT.md). B4 remains deferred and unauthorized.

### D075 auto-hide taskbar correction — 2026-11-14

**DONE as a separate bug fix; B3 remains IN PROGRESS.** The real auto-hidden Explorer taskbar reports an off-screen raw rectangle (`0,898,1600×48`) while only 2 px intersects the monitor. Treating raw height as visible caused the full-width bottom bite after margin expansion. Production now excludes a taskbar whose monitor-visible thin dimension is <=8 px; it continues to react through existing location-change events only. The pure test covers hidden/revealed and `yield_to_taskbar=true/false`; live read-only snapshots show collapsed final bites `true=0/false=0`, then revealed (`0,852,1600×48`) final bites `true=1/false=0`. No taskbar setting, registry, polling, work-area, or display change was made. Commits `c4807D4` and `1498c7c`.



## Current B2 closeout — 2026-10-21

**B2 DONE — owner accepted four comparator artifacts and the remaining numeric limits.** [Disposition and hairline counts](evidence/B2/visual/OWNER_DISPOSITION.md). B3 implementation started; not validated as complete. [Final report](B2_REPORT.md).

- DONE implementation/scoped verification: hooks before startup enumeration; stable lifecycle order; real retreat/max removal/fullscreen yield; taskbar switch without settings/work-area mutation. Existing owner snap/desktop/first-click and real exclusive fixture recovery are accepted only within recorded scopes.
- DONE bounded guard correction: C 1 suppression of only the straight-span screen-fillet contribution. Existing rounded bite/radius 18/configurable margin, overlap subtraction order and maximized square policy remain. No new renderer or ordinary raw-rectangle cuts; arbitrary transparency/custom masks are not tracked. This explicitly documented D058Deviation supersedes the unadopted D057 rectangle proposal.
- Renderer remains byte-identical to committed 4 B64 B8c 2x. Experiments preserved on codex/B2-raster-experiments/e7 dd 9 c 1 and removed from active source. Convergence/A8/exact-half work STOPPED by owner; no full 136 converged run.
- Original visual result stays 69/84 PASS,15 FAIL, with [all 15 original crops](evidence/B2/visual/owner-review/README.md). Separate [reference-plus-guard review](evidence/B2/visual/guard-owner-review/README.md):23 cases,12 PASS/11 FAIL, all 8 controlsPASS. Four affected old cases nowPASS; eleven remain numericFAIL, including two 96 DPI topology failures. They are OPEN for review; no product threshold changed or failure hidden.
- PASS current tests:47 enabled Rust tests, strict all-targetClippy, original+separate 6237 sample guard parity,6 geometry/4 adversarialguard tests. Actual real-taskbar GPU/input A/B PASS (revealed y 852,height 48; truealpha 0/regionfalse vs falsealpha 255/regiontrue).23 native matrices/1,586,512 painted pixels:zero base-region AA clipping.
- PASS scoped new computer-use input: maximize/restore; real DWMx 0 move; clickx 1 atstraightedge and typedmarker, under both taskbar policies. Focus is helper-assisted; unaided owner results remain separate. Dedicated fixture and devoverlaycleanlyclosed. Current tracker audit:0 otherAwl-named windows. Taskbar/workareacollapsed/revealed states retained; no historical WPFcause falsely proven.
- MEASURED guard contour overhead normal+3.3411 ms/taskbar+2.4168 ms/overlap+6.0072 ms in 5 alternating release medians; spanstorage 192/384/192 bytes incl 96 header. No new GPUtexture. No refresh-rate claim. Core 44.52 MiBWS/19.54 MiBprivate are measured observations; proposed 64 MiBWS, no memory-targetPASS. Definitive 300 sidleETWwithpositivecontrols deferred to owner B4 capture.
- Sixroles: geometryPASSscoped; visualPASSrim/cornerbehavior/OPEN 11 metrics; inputPASSobserved/LIMITEDunaided scope; trackingPASSrecorded/LIMITEDuniversalexclusive; performanceMEASURED/ETWDEFERRED; adversarialPASSnogaming/acceptanceOPEN. [Audit](evidence/B2/CLOSEOUT_ROLE_AUDIT.md). Privacyreviewed allnewimages; no personal chats/accounts committed.

The remaining chronology below is historical evidence and may describe gates later deferred or superseded by the owner. B2 is not marked DONE before owner acceptance of its explicitly open results.


## Accepted B1 record

| Piece | Status | Real evidence / limitation |
| --- | --- | --- |
| Restore accepted 1 a before changes | DONE | Exact source commit `33934B0436a27dbce06a8f1605cf7342152867db`; clean source comparison, original 3 tests and release build before edits. [Restoration record](evidence/B1/restoration/README.md); archive/restoration commit `eccc121`. |
| History and competing document | DONE | Reachable history/reflog and unreachable snapshots inspected; earlier 1 a logging variants, no recovered competing border implementation. Discarded uncommitted work cannot be disproved. [BORDER_SYSTEM archive](archive/BORDER_SYSTEM.md) is superseded/unverified. |
| Node reference and Rust parity/properties | DONE | Original pinned HTML script executes with stub DOM/inert RAF, no browser. 13 cases / 174,460 numeric samples; production field tolerance 1e-9 DIP; original coverage PNGs. [Generator](../tools/gen-golden.js), [tests](evidence/B1/tests.txt). Native intentionally retains intervals shorter than 2 DIP that the reference omits. |
| Full loop, gaps, fillets, four edges/corner wraps | DONE by owner acceptance | Actual D2D export matrix 52/52 PASS at offscreen DPI 96/120/144/192; shared contours, capped fillets and config-driven geometry. Input acceptance still incomplete. [Matrix](evidence/B1/visual/verified/summary.json). |
| Schema 2 / accepted 1 a migration | DONE for static B1 subset | Strict production parser and 12 adversarial tests, including 2048 deterministic ASCII mutations/truncated prefixes, legacy 1 DIP, precise legacy section depth. Source file never rewritten. Actual sections/hot reload await later scope. |
| Native boundary coverage | DONE for artifact matrix | Production GDI region covers all **7,971,794** actual D2D painted pixels across 52 cases. Earlier rounding failures preserved; direct shared-contour halo fixes thin wedges, bounded to 2 physical pixels. [Explicit native test](evidence/B1/region-coverage-final.txt). This does not prove physical capture or first-click activation. |
| Real app input | DONE by owner acceptance | Earlier distinct binary: Notepad click/type, double-click, drag, wheel, four edge gaps, corner-wrap menu and Explorer navigation observed and independently reviewed. [Input report](evidence/B1/input/README.md). Final corrected build passed 8,387 native probes, but repeat pointer session ended when Notepad/dev process closed; no final pointer action falsely claimed. |
| Unaided first click / occupied-band and fringe capture | DONE by owner acceptance | Owner reports ~10 physical first clicks including rounded corners, no lost clicks/keys, border clicks blocked. Helper activates target and refuses occupied overlay pixels before injection. Activation-assisted first click is explicitly partial evidence. |
| Build health | DONE for historical B1 snapshot | 18 meaningful workspace tests, Clippy warnings denied, release build, fmt check. Additional explicit native artifact test PASS. Build success is not checkpoint acceptance. |
| Static resources / startup counters | IN PROGRESS | Earlier binary: 60.83 s resource sample, observed CPU delta 0, peak WS 29.07 MiB/private 10.87 MiB; stable handles. Final startup/exit counters 4 presents/1 commit. No ETW/wake/GPU proof. Final region build ~260 ms; no refresh-rate motion claim. |
| Simultaneous mixed DPI / negative-origin transfer | NOT STARTED | **UNAVAILABLE** on one monitor. Current B1 runtime reports 1600×900/DPI 96; offscreen DPI matrix and historical sequential 125% are separate. |
| Video / idle ETW / motion A/B / topology / WPE / blur | NOT STARTED | No new successful video/ETW; future B4/carried gates. Optional blur remains optional. |
| Taskbar retreat / work-area / fullscreen | IN PROGRESS — owner closeout review | Implemented/tested in B2 with scoped fullscreen and real taskbar A/B evidence. No settings/reservation mutation. See current B2 closeout below. |
| B2 | IN PROGRESS | Owner authorized event-driven tracking/retreat/fullscreen/taskbar and scripted scenarios; six roles required. No multiple rendered HWNDs; WPF Awl untouched. |
| B3 | IN PROGRESS | Scope reconciliation only; referenced later limits requested. See B3_SCOPE.md. |
| B4 onward | NOT STARTED | Unauthorized. |

## B1 five-role report

| Role | Outcome | Scope / open issues |
| --- | --- | --- |
| Geometry | PASS for independent original 12-case review | Agent generated original oracle and 5 tests. Root added right-edge fixture, clipping-zero regression and legacy depth regression; current tests pass, distinguish root follow-ups from initial independent pass. [Role report](evidence/subagents/geometry-parity.md). |
| Visual | PASS for static B1 scope | Initial role found corner defect and hit usage limit; root repaired it. A fresh independent final visual pass verified all 52 cases/104 output hashes and inspected 7 representative images, with no blocking defect. [Final review](evidence/B1/visual/final-visual-review.md). |
| Input | PASS for observed earlier actions WITH OPEN ISSUES | Owner physical first-click/border-capture report resolves B1 acceptance; earlier agent limitations retained. [Role report](evidence/subagents/input-click-through.md). |
| Performance-idle | PASS only early static sample; OPEN definitive idle/motion | No ETW/GPU/wake/motion result; final region startup cost separately logged. [Role report](evidence/subagents/performance-idle.md). |
| Adversarial | PASS for final source / automated-test scope | Independent final follow-up reran 12 config / 6 geometry and the 52-case native coverage test, verified source identities and reviewed late contour-halo / viewport / migration fixes. Physical input and ETW excluded. [Role report](evidence/subagents/adversarial-reviewer.md). |

## Evidence identity and preservation

Final dev binary SHA-256: `1EE2C39F4B75CC6EA0535EDBB5D317704D514AB4207FE6F99807B891541AA14F`. [Final render equivalence](evidence/B1/visual/verified/final-binary-equivalence.json) shows all 52 BGRA files and contour exports exactly match the frozen matrix binary. Platform region changes do not silently relabel older live pointer/resource evidence as final. Final native logs/counters: [repeat session](evidence/B1/input/final-build/gaps-live.log). Separate state/log folders and executable identity remain intact.

52-case worst geometric distance 0.353553 physical pixel (limit 0.5), worst p99 0.009957 (limit 0.25), minimum IoU 0.9997528 (limit 0.995), maximum whole-image mean alpha error 0.010083/255 (limit 2/255). All crop/topology checks also pass. These are actual native offscreen outputs, not screenshots of a mock UI and not a motion/video gate.

Pinned reference SHA-256 `907BF05A720165BB1FBAAB2B9415A43778599AA91662B857337F6B0B38781A24`. Failed/candidate artifacts remain locally available; ignored raw BGRA/plain contour JSON can be regenerated. Verified PNGs/metrics/compressed contours and meaningful test logs are retained in Git. Reproduction and owner manual cases: [TESTING](TESTING.md). **B1 is DONE by owner acceptance.** Earlier partial records remain truthful historical evidence; owner physical tests resolve acceptance without inventing new agent screenshots or traces.

## Historical 1 a and prior documentation record

The following dated records describe the original native spike only. Their startup counters/geometry probes are not B-series performance evidence. User accepted partial 100%/125% evidence, including retries and unavailable simultaneous mixed-DPI/video. New geometry must earn new evidence.

## Documentation verification

Original documentation-only verification: primary research uses Microsoft and Wallpaper Engine documentation linked beside claims. Checks covered required topics, local links, fences, whitespace and absence of feature code. No application screenshot/test existed at that stage; build health then was NOT APPLICABLE. Current Phase 1 build/runtime evidence is recorded separately below.

Verification run on 2026-10-12: all three files were nonempty; Markdown fences were balanced; all nine requested topic checks passed; the local decision evidence link resolved; `rg --files` listed only these three Markdown files; `git diff --cached --check` passed with no whitespace errors. Git was initialized in the previously empty workspace for the documentation commit.

Revision inputs on 2026-10-12: read design/DESIGN_BRIEF.md and inspected all six reference images. They are user-supplied inspiration, not Awl runtime evidence. Revision verification passed: all three docs nonempty, local links resolved, fences balanced, all 18 revision-topic checks present, `git diff --check` without whitespace errors, and no Rust/Cargo files. Search confirmed the superseded mandatory-blur/compositor-only/universal-adaptation gates were removed. Design files remain user-owned inputs; this revision commit stages only the three docs.

For future DONE entries, attach meaningful tests plus screenshots/video for visible behavior and traces for performance/compositor claims. Identify commit, OS/build, GPU, monitor setup, configuration and limitations. Compilation alone never passes a feature gate.

## Checkpoint 1 a local report — 2026-10-12

Evidence: [local run record](evidence/phase1a/README.md). Source and evidence are committed together; its executable SHA-256 and config identify the tested build. Raw logs are retained alongside this record; larger user captures belong under ignored `evidence/` and are attached separately.

- Implemented: Cargo workspace (five actual crates); PMv2 manifest; one borderless region-shaped HWND per enumerated monitor; solid rounded continuous frame using shared pixel geometry for GDI/D2D; four strip-sized premultiplied BGRA flip-sequential chains under a single DirectComposition root. Frame edge/color/thickness/radius come from the actual initial TOML subset. No fake controls/data or future crate stubs.
- Build evidence: `cargo test --workspace` passed 3 meaningful geometry tests (DPI scaling, strip bounds/disjoint allocation, invalid inset rejection); `cargo clippy --workspace --all-targets -- -D warnings`, release build and format checks passed. PE imports contain only Windows system DLLs; embedded manifest was extracted and confirms PerMonitorV2/asInvoker.
- Runtime environment: Windows 11 Pro build 26200, Intel UHD Graphics, one 1600×900 monitor at DPI 96. All four bar-edge configs completed native startup diagnostics successfully. GDI region excluded the hole; `WindowFromPoint` returned the distinct ChatGPT PID 828 beneath it, while frame points resolved to Awl. This establishes native cross-process target selection at sampled points, **not physical input success**.
- Persistent smoke run: normal blocking loop ran and graceful `--quit` returned exit 0; present/commit counters remained 4/1 from startup to shutdown. Pixel buffer estimate 1,230,336 bytes (about 1.17 MiB). External 5.14-second startup sampler: peak working set 25.68 MiB, private bytes 9.57 MiB, normalized CPU 0.228%. This includes initialization, is not a settled idle trace, and does not pass CPU/RAM or checkpoint 1 d gates.
- At the original report, visible frame/input evidence was pending. The statement that native desktop control was unavailable was incorrect and is corrected by the subsequent computer-use pass below. Simultaneous mixed-DPI and negative-coordinate testing are now UNAVAILABLE on this one-monitor hardware, with partial evidence explicitly accepted by the user.
- Boundaries: Explorer settings/registration unchanged; no reservation helpers, fullscreen handling, morph panels, topology reload, Wallpaper Engine adapter, tray or acrylic implemented. No ETW idle result or motion measurement claimed. Topology/scale changes require restarting this 1 a spike until 1 d. Our test PID 728 exited; two pre-existing Awl processes from the user's separate `Desktop\Awl\dist` application were left untouched. Filter evidence by PID/executable path to avoid name collisions. **Stopped at 1 a; 1 b has not started.**

## Checkpoint 1 a computer-use pass — 100% — 2026-10-12

Evidence: [100% input report](evidence/phase1a/gui-100pct/README.md), original screenshots, timestamped action metadata and actual runtime log. Tested monitor: 1600×900, DPI 96; spike PID 16088. User authorized the computer-use skill and accepted partial evidence because there is no second monitor.

- PASS: pointer click places a caret in real Notepad; typed `AWL_FOCUS_100_PERCENT` appears in the dedicated test file; double-click selects `selection`; drag selects multiple real lines; wheel moves first visible text from line 001 to line 017 and back; title drag changes window origin from (17,37) to (157,168). File menu opens at screen (21,49), near the upper inner curve. Actual screenshot shows solid continuous frame over maximized Notepad, including curved desktop opening.
- PASS: real Explorer opens the dedicated `navigation-test` folder on double-click, displays its existing file, and pointer click focuses its address editor. Underlying apps have distinct processes from Awl. These are native OS input injections through the skill; Awl implements no event forwarding/replay. Helper target activation means unaided click-driven foreground switching is not isolated.
- UNAVAILABLE: simultaneous mixed-DPI, monitor transfer, negative-coordinate monitor, touch hardware. Sequential 120% pass is PENDING until the user changes scale; it will not be labeled mixed DPI.
- UNAVAILABLE: live video through Snipping Tool/helper; recorder selection produced `foreground window did not report a process id`, then no targetable recorder on recovery. Screenshots are actual captures, not synthetic video. Full edge/corner/hardware coverage is not claimed.
- Logging improvement: default diagnostic log moved to `%LOCALAPPDATA%\Awl\logs\phase1a.log`; explicit log parent folders are created. This avoids working-directory-dependent log location. The helper's launch warning is caused by the overlay not exposing a selectable tool window; it is not itself proof of application startup failure. No renderer/input behavior changed for this pass.
- Build remains green: release build, 3 geometry tests, Clippy with warnings denied and format check passed after the log change. Native startup and shutdown counters remain 4 presents/1 commit; no idle ETW gate is claimed.
- Cleanup: saved/closed only the dedicated test document, left original Notepad tabs unmodified, restored Explorer's original `target/release` folder, closed the recorder opened for testing and stopped Awl using its hotkey. No display/taskbar settings changed. **Stop for the user's 120% scale change; 1 b onward remain NOT STARTED.**

## Checkpoint 1 a sequential pass — 125% — 2026-10-12

User selected 125% instead of planned 120%, then instructed continuation after an interrupted turn. Evidence: [125% report](evidence/phase1a/gui-125pct/README.md), original captures/actions and shutdown log. Runtime confirms DPI 120 and actual 10/40/30-pixel frame/bar/radius on the same 1600×900 monitor. Binary SHA-256 matches the 100% pass exactly; no code was changed for this repeat.

- Verified: real Notepad click/caret; typed marker on line 002 after refocus/retry; double-click selection; multi-line drag selection on an interior-point retry; wheel line 001 -> 026 -> 001 after settling; title-bar movement; actual scaled frame over maximized app; inner-curve File-menu click. Real Explorer opens the fixture folder and its address editor receives pointer focus.
- The first typing and drag attempts did not visibly achieve their intended results; their captures are retained and not labeled PASS. Earlier setup was interrupted by helper guard messages, a minimized/closed Notepad window and a non-target dialog-button rejection. No root cause or Awl defect is inferred from that alone. Later successful observed actions establish the limited pass, not perfect first-attempt reliability.
- Hardware gaps remain UNAVAILABLE: simultaneous mixed DPI/monitor transfer, negative-coordinate monitor and touch. Video is unavailable through this helper; actual screenshots are partial evidence. Helper activation assists focus, so unaided click-driven foreground switching is not separately proven. These accepted limitations do not waive product multi-monitor support.
- No new performance gate: 1,534,400-byte pixel-buffer estimate, counters 4/1 startup-to-shutdown; no idle ETW, GPU timing or full process-memory certification. Work-area/fullscreen/motion/topology/WPE/acrylic remain for 1 b–1 d. Maximized title/tab/menu overlap with the frame is expected in this unreserved spike and remains a 1 b concern.
- Cleanup: saved and closed only the dedicated fixture; restored Explorer's observed `C:\Program Files (x86)\Windows Kits\10` folder; Awl exited via its hotkey. No agent change to display/taskbar settings. **1 a recorded DONE under the user's partial-evidence adjustment; stopped for checkpoint review. 1 b onward are NOT STARTED; phases 2 onward remain unauthorized.**

## B2 authorized work

Event-driven shell hooks and SetWinEventHook subscribe before startup enumeration, eligible-window stable lifecycle order, smooth border retreat/maximize removal, fullscreen rendering/input yield, defaulttrue taskbar rectangle bite without settings/work-area changes. Sections remain out of scope. B2 six roles: geometry, visual, input, window-tracking, performance-idle, adversarial. Required real move/resize/maximize/restore/minimize/close/snap/virtual-desktop/Explorer-restart scenarios must retain honest availability/evidence.

Privacy requirement: before native screenshots/recording, dedicated test windows only; minimize personal apps. Review every evidence image, remove/crop personal content before commits. No personal window titles/content in tracking logs. Existing evidence privacy review is in progress. B2 DONE requires working behavior and evidence, not compilation.

## B2 runtime interruption — 2026-10-13

Owner stopped Computer Use with the physical Escape key. No further computer-use input/capture performed. Root requested graceful shutdown of only the Awl-Rust-Dev overlay using its exact native class/quit command. B2 remains IN PROGRESS, not DONE; B3 onward unauthorized.

Implemented working candidate: shell/WinEvent subscriptions before startup enumeration, bounded event queue/lifecycle cache, eligibility/current-desktop query, stable first-observed order approved by owner, window bites, maximized opaque exclusion, taskbar bounds retreat, fullscreen candidate detection, redraw of retained bounded strip chains. No polling/taskbar settings/work-area changes. First live candidate had ~0.5–0.6 s updates; root added cached contour tiles and bulk GDI region assembly. New candidate startup logged ~25 ms contours/~2.3 ms region construction, but this is not completed movement/input/performance evidence and background comparison load differs.

32 workspace tests passed on an earlier B2 source snapshot plus a separate cached-vs-fresh lifecycle regression passed; current candidate release build succeeded. Final all-checks/native pointer validation still pending. Initial frozen 84-case offscreen batch was stopped to release CPU for runtime checks; all 84 exports and partial comparison results are retained, not a complete visual PASS. Six-role geometry and initial pure tracking tests exist; remaining independent role passes interrupted by agent usage limits. No B2 screenshots committed; existing evidence privacy audit removed 8 flagged images.

A maximized ChatGPT window was still eligible in the latest native snapshot despite earlier privacy-ready reply; it carved its covered area as required. This must be minimized by the owner for useful isolated retreat/grow-back tests; root cannot automate Codex itself. Move/resize/maximize/restore/minimize/close/snap/virtual-desktop/Explorer-restart/fullscreen tests remain incomplete. Stop here following the computer-use interruption, preserve code/evidence for continuation.


## B2 resumed validation — 2026-10-14 — IN PROGRESS

B2 alone remains authorized. No sections/B3 work started. Owner ordering clarification recorded in D044: stable first-observed startup order, then observed creation-event order.

- Automated evidence: current workspace run passes 36 tests (native-only probes ignored unless explicitly executed); strict all-target Clippy passes. Pure tests cover original-script parity, cached/fresh contours, eligibility, ordered lifecycle reuse, event overflow and conservative influence culling. These do not replace native scenarios.
- Native input evidence: dedicated Notepad move, real native Size resize, maximize/restore, minimize/recovery and maximized-edge typing; fresh-profile blank Edge F 11 entry/exit and close. Failed mouse-resize and snap attempts remain failures/unestablished in actions.json. Earlier accepted B1 owner first-click result is not newly relabeled B2 first-click evidence.
- Latest native overlay PID 2868 used frozen SHA256 C 022 A 77 B48244C 6 DD 813 B3 BF 4108 B599 DB 788502 A 05 A 3 CC 10284 B9A 7578 E 9 BA 5. Dedicated native fixture PID 28940 F 11 entry generated fullscreen_yield and exit generated generation 1 (8 presents/2 commits, enumeration 1). Separate read-only foreground probe after exit passed expected PID 28940 with no intervening helper activation: [raw probe](evidence/B2/runtime/foreground-after-f11.txt). This is scenario-specific focus evidence, not universal exclusive-game support.
- Test-harness correction: first native fixture F 11 dropped WS_VISIBLE and became hidden. That attempt is invalid for product fullscreen certification. Corrected fixture preserves visibility. Previous exclusive attempt only logged a successful DXGI state request before both processes exited; recovery was not established and owner clarification remains pending.
- Quiet external sample: PID 2868 over 30.633 s used 0.015625 CPU seconds (0.006376% normalized across 8 logical CPUs), peak private 15.375 MiB/working set 38.227 MiB. Background transient HWND events appended logs; no new generation was observed during sampling. This is not ETW/GPU timing, a no-wake claim, or a dynamic-refresh pass. [Performance report](evidence/B2/performance/role-report.md).
- Visual issue diagnosed rather than waived: original 1x D2D output failed a 72 px window-corner crop IoU gate although actual polygon error was 0.00697 px. Exact polygon area and dense original-script sampling agreed; actual raster had only 17 alpha levels. Root added shared bounded 2x raster/linear resolve for attach, redraw and export, with vertical strips transposed into landscape scratch to avoid full-monitor storage. Actual production-path top-bite 96 now passes global and all crop gates (left/right window crop IoU 0.998377/0.998374). Full matrix and new live renderer run remain pending. All thresholds unchanged; prior failed artifacts retained. [Measured diagnosis](evidence/B2/visual/aa-diagnosis.md).
- Independent roles: geometry scalar tests PASS; visual full gate OPEN; input observed subset PASS/full gate OPEN; window-tracking pure/source PASS/real scenario gate OPEN; performance scoped CPU/memory evidence only, full gate OPEN; adversarial repairs PASS with documented API/scenario limits. See role reports under evidence/B2 and evidence/subagents.
- Privacy: independent review passed 13 dedicated Notepad/blank Edge images;8 previous personal captures remain deleted. New native fixture image contains only dedicated test content and needs final independent review before staging. No personal titles/content enter tracking logs.
- Pending owner-assisted scenarios: snap and virtual-desktop switch (computer-use skill forbids Windows-key shortcuts); Explorer restart (Task Manager is at higher integrity than the helper). Requests remain pending; no result inferred. Exclusive-fullscreen recovery, taskbar true/false native comparison, final raster matrix/current-binary input checks and final evidence review remain OPEN. B2 is not DONE.

## B2 resumed native checks - 2026-10-16 - IN PROGRESS

Current native executable: frozen target/B2-raster2x/Awl-Rust-Dev.exe SHA256 `3FAE6C79B8E64069ECB754251BDF5B98CA82009C2506B798A128E6CB85204FD7`, overlay PID 16708, fixture PID 4448, one 1600x900 DPI 96 monitor. Swap-chain estimate 1,920,000 bytes plus shared raster scratch 1,280,000 bytes; neither is total process/GPU residency.

- PASS scoped: real DXGI F 10 request and GetFullscreenState=true, monitor coverage and QUNS_RUNNING_D3D_FULL_SCREEN=3; Awl logged fullscreen_yield; F 10 exit restored the editable fixture and triggered new geometry/presents. Independent foreground probe passed actualPID 4448 after exit. [Fixture log](evidence/B2/runtime/oct16-fixture.log), [foreground probe](evidence/B2/runtime/oct16-exclusive-focus.txt). Universal mode-only transition delivery remains unproven.
- PASS scoped: current renderer maximized-edge pointer click and typed B2_OCT16_EDGE_INPUT_PASS marker; native restore succeeded. Helper-assisted activation does not isolate unaided B2 first-click.
- PASS scoped: authorized exact Windows Explorer PID 11912 was terminated through process management; OS restarted it asPID 14060. Exactly one reconcile=explorer-restart appeared; enumeration 1 became 2. Native maximize/restore afterward produced generations with enumeration 2; fixture survived. [Runtime log](evidence/B2/runtime/oct16-live.log) and before/after process records retained. Work area changed from y 28 to y 0 across Explorer restart; do not claim unchanged work area across that OS event. Awl made no reservation/work-area-setting call.
- Taskbar limit: actual Explorer taskbar was invisible before/after restart; both policies reject it. Eligibility-switch tests pass; visible bite A/B is UNAVAILABLE in this desktop state. No taskbar setting changed.
- Snap UNVERIFIED: title drag positioned fixture at screenleft 0. Helper twice refused snap destination(0,340) because it resolved to Awl, including a refreshed-activation retry. No snap delivered. Boundary fringe may be relevant; cause unproven. Manual snap, virtual-desktop and unaided first-click results pending.
- Current-build quiet observation with visual workers paused:30.405 s, CPU 0.046875 s across 8 logical CPUs (about 0.01927% normalized), peak working set 46,682,112 bytes (44.52 MiB), private 20,492,288 bytes (19.54 MiB). Counters remained 80 presents/20 commits/generation 19/enumerations 2. Working set exceeds approximate 40 MiB target; no memory-target PASS. [Raw sample](evidence/B2/performance/oct16-quiet-16708.csv).
- ETW attempted with GeneralProfile/GPU/DesktopComposition. WPR refused 0 xc 5585011 (failed policy enable); subsequent status confirmed not recording. No idle ETW/zero-present ETW PASS. Elevated owner capture pending per TESTING.md.
- Latest 36 automated tests and strict Clippy passed after fixture corrections and ignored taskbar probe. Visual matrix IN PROGRESS. Test-only oracle optimization passed 704,214 bit-exact checks. Overbroad tile-seam exclusion repaired using aggregate polygon occupancy and six focused tests; previous partial metrics must be recomputed under the corrected comparator.

Role reports distinguish scoped evidence from open gates. B2 remains IN PROGRESS; B3 onward unauthorized. Privacy review precedes staging new images.


### Owner manual B2 input report - 2026-10-16

Owner answered "it all works" to the combined requested cases: native fixture snap/unsnap, switch to another virtual desktop and back, and first-click into the fixture near a retreated border corner after focusing another window and typing. Record these as owner-reported PASS for border recovery, first-click delivery and no stale input; no agent-generated video or scripted execution is inferred. This resolves the pending manual input scenarios above. Agent snap injection remained blocked and is retained as that tool limitation. Final automated visual/region results and performance limits remain separate; B2 is still IN PROGRESS.


## B2 completed visual batch - 2026-10-17 - IN PROGRESS

Frozen 2x candidate 3 FAE 6 C 79... completed the corrected 84-case comparator:69 PASS,15 FAIL. All 84 exports still pass painted-pixel native region coverage. Failed visual cases include custom-margin-radius 96, overlap variants 120/144/192 and thin border remnants in taskbar/two-half/work-area fixtures; several 96 DPI cases also fail topology. No gate was weakened or failing result relabeled. Complete metrics, binary identity and strict receipts are retained in evidence/B2/visual/raster2x-final. Root and an independent visual role are diagnosing the actual raster/reference discrepancies before a new candidate. Manual input/Explorer/fullscreen results remain scoped passes for the measured 2x binary; they do not override visual failures. B2 is not DONE.


Owner authorized a converged coverage reference on 2026-10-17 with unchanged math/thresholds, all 136 cases, preserved old 8x8 results/deltas, no missing-rim tolerance and an explicit adversarial threshold-gaming audit. Protocol is being specified before any new coverage run. Existing 69/84 PASS and 15 FAIL remain the recorded 2x result. This approval is not B2 acceptance or B3 authorization.


## B2 reference certification and native coverage experiments — 2026-10-19 — IN PROGRESS

No B3 work is authorized or started. No new desktop screenshots or recordings were taken in this continuation. The committed 2x matrix remains 69 PASS / 15 FAIL; none of those results was replaced.

- Reference protocol revisions 1 and 2 were frozen before any converged case comparison. Coverage must be enclosed to width <=1/1020 pixel area and quantize unambiguously, or have an exact area certificate. Exact mathematical half coverage rounds to 128. Field math, original source hash, all 136 cases, crops, thresholds and resource caps remain fixed. Original 8x8 evidence remains on disk.
- Scoped reference source/synthetic adversarial review PASS:20 regressions and 29,000 independent scalar enclosures across 136 configurations,384 affine certificates, maximum affine parity error 5.684e-14. This is not a completed visual matrix or missing-rim PASS. Five higher-level runner/provenance/support tests also pass. The runner rejects incomplete cases and emits no final converged PNG for them.
- Fixed predeclared benchmark: quarter-circle 24,463 expression evaluations/~545 ms; original 125% straight half 2 evaluations/~11.9 ms; original smooth corner 125,753 evaluations/~34.27 s for ONE pixel. Initial acceleration reduces that corner to 71,111 evaluations, but loaded wall times vary and remain impractical. Further certified area-envelope design is under review before any full 136 reference run. No failed pixel gets an increased budget or relaxed criterion.
- Native 16x experimental export completed ALL 136 cases into a separate directory; this is export completeness only. No converged comparison PASS is claimed. Original 2x,4x,8x and 16x probes are preserved, with frozen binary identities and unchanged contours. Native supersampling approaches the area oracle but still fails the explicit exact-half triangle-origin test:127 rather than 128. Adding guard padding or using float16 at the first raster stage did not fix it; these unsuccessful variants were reverted and their failure evidence retained.
- Separate test-only analytic contour-area/A8 experiment passes actual offscreen Direct2D readback for 2,178 alpha bytes, including exact half 128, plus primitive/sub-grid-area and hole/tile-join tests. It is not wired to live attach/redraw/export. It does not change the original field, input contours, HWND count or idle policy. Full-contour cost, generality, bounded live storage and all-case native visual/input checks remain unverified.
- Workspace tests and strict all-target Clippy passed before the latest additional analytic scanline test. Explicit hardware supersampling test FAIL is recorded separately; ignored does not mean PASS. Final tests for the latest test-only additions are pending. Performance/ETW, visible-taskbar conditions, final native candidate and full role completion remain open as previously recorded.

B2 remains IN PROGRESS. The owner-reported manual input passes remain valid for the measured 2x binary; no untested renderer inherits them automatically.


Further same-day checks: current optimized reference/runner regression suite 25/25 PASS. The initial independent audit's 9 source files are preserved byte-for-byte with SHA verification under visual/convergence-v2-audited-sources, so later implementation changes cannot rewrite its provenance. The real top-bite 96 analytic prototype processed 22 rings/12,536 vertices into 66,002 positive pixels in 54.6646 ms in one release observation; no refresh-rate performance PASS is inferred. Release prototype suite 4/4 PASS includes holes, shared tile edges, sub-byte area and actual D2D A8 readback. Revision 3 first-order area-envelope design is a draft, not implemented or accepted; required independent review is pending after the reviewing agents reached their usage limit. No full 136 converged matrix was launched.


Baseline provenance repeat: with production render source temporarily restored to committed 2x (plus the test module only), the same analytic suite 4/4 PASS and real-contour conversion took 35.3211 ms in a separate loaded observation. The direct 2x raster's exact-half triangle-origin alpha was 120 (expected 128); the 16x experiment improved it to 127 but did not resolve it. Baseline source was restored to the working 16x experimental source afterward. Both raw results are retained in runtime/analytic-a8-baseline2x-probe.txt and runtime/native-coverage-baseline2x-test.txt. These native failures remain failures, regardless of the passing pure/unit suite.


Final scoped checks for this test/protocol piece:26/26 Node regressions PASS, including refusal to overwrite preserved benchmark output; strict all-target Clippy PASS after all analytic test additions. The first benchmark-preservation regression exposed a duplicate declaration in the launcher, which was corrected and retested; its failed output is retained separately. The test/protocol commit adds no evidence images and does not promote the 16x experimental live renderer. Production coverage remains an open B2 defect.

## B3 implementation — 2026-11-04 (IN PROGRESS)

Owner supplied missing limits. Labels ONLY supersede earlier real-content restriction. Acceptance protocol frozen before tests in B3_ACCEPTANCE.md. Independent geometry reports seven tests PASS and original-script parity over 44,550 samples; parser and tracking tests report bounded PASS. Labels, antialiased section/final-field clip, stable nominal surfaces and transition-only DwmFlush pacing are being integrated, not claimed DONE. Runtime motion/input/privacy-reviewed images and role final verdicts remain outstanding. B4 onward unauthorized.

### B3 stopped on timing failure — 2026-11-04

**IN PROGRESS / NOT DONE.** 65 enabled workspace tests and strict Clippy PASS; independent scalar parity 7 tests and 8 original-script visual comparisons PASS. Native 16 label cases and final-hole checks PASS. Owner reports section capture and first-click typing work but shrink/recovery take full seconds. Live restore 790.541/861.690/745.240 ms per update confirms timing FAIL. No product optimization after discovery; stopped per owner push-back rule, options in B3_REPORT.md. B4 onward unauthorized. Dev shell/fixture closed gracefully. No threshold changes, new oracle, hairline polish or product content.

### B3 bounded optimization result — 2026-11-04

**IN PROGRESS / NOT DONE.** Owner authorized existing-path steps(a)-(e) with frozen 8 ms median/16 ms p99 and roughly 150 ms/~9-update motion gate. Instrumentation was reported before behavior changes. Tile invalidation, distance-bound skips, scoped workers, conservative motion region/exact settle and bounded label caches were implemented and invariant-tested. Font size is now 18 DIP at 96/120/144/192; the rerun native matrix passes all 16 edge/DPI/depth cases plus the final-hole check.

The live CPU gate failed: combined 16-update work-wall median 10.320 ms/p99696.040 ms; restore-only median 492.721 ms/p99696.040 ms, four updates rather than roughly nine at 60 Hz. CPU optimization stopped. Two B2 retreat events on the same path cost 70.291/94.645 ms. Native conservative-region coverage passes 818,270 painted pixels with zero misses and exact settle restoration; no physical motion-click PASS is inferred. Test-only Intel UHD bounded-strip kernel feasibility measured 2.946/3.359 ms GPU median/p99 for 2x2 coverage and 0.965/1.033 ms for one-distance analytic coverage, with explicit missing end-to-end/parity/input scope. Production GPU rendering is not adopted or authorized.

Still OPEN: frozen performance gate, physical clicks during conservative motion, B3 snap/virtual-desktop/Explorer-restart lifecycle matrix, end-to-end GPU architecture approval/proof if pursued, and definitive idle ETW deferred to owner B4. Full details: [B3 report](B3_REPORT.md) and [performance record](B3_PERFORMANCE.md).

### B3-GPU bounded prototype stop — 2026-11-05

**IN PROGRESS / NOT DONE.** The authorized single pixel-shader prototype passes the scoped CPU/GPU field sample gate (48 cases/1,534,158 samples; max 0.000066412 physicalpx, p990.000061035 px, zero sign failures) and 8/8 existing original-script comparisons with unchanged thresholds. Production shader+D2D label GPU observations are 3.394/4.319 ms median/p99 at 1600x900 strips,5.468/6.745 ms at 2560x1440 and 8.220/10.461 ms at 3840x2160. Native conservative-region and label/final-clip tests pass their bounded scopes; strict all-target Clippy and enabled tests pass.

The frozen device-loss gate **FAILED**. Injected `DXGI_ERROR_DEVICE_REMOVED` was detected and selected CPU recovery, but replacement DirectComposition content on the existing overlay HWND failed with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. The process exited and the dedicated fixture closed. Per the owner rule, no rescue change or further live measurement followed. >=100-update maximize/restore and drag CPU gates, per-chain pacing,150 ms completion, marked idle, final process/GPU memory, snap/desktop/Explorer matrix and physical motion click are **NOT RUN**. Complete scope and evidence: [B3_GPU_REPORT.md](B3_GPU_REPORT.md). B4 remains unauthorized.

### B3-GPU Round 2 audited stop — measured 2026-11-10, audited 2026-11-13

**IN PROGRESS / NOT DONE.** Narrow device-loss recovery fix completed under D071: D2D target unbind, D3D context flush, strip visual content detach, visual tree unrooting (`target.SetRoot(None)`), composition commit and `WaitForCommitCompletion()` completely unbinds the existing HWND target without needing HWND recreation. Bytecode cached via `OnceLock` (std-only, no new dependencies/features).

The Round 2 binary is preserved at `target/B3-gpu-round2/Awl-Rust-Dev-DD476694.exe`, SHA-256 `DD476694CCB7D1A6B7339C7285F90D469572AC7AECA9DD60C6AC032A83AC07BA`. The initial 2026-11-10 summary overstated the result. The 2026-11-13 audit gives this disposition:

1. **Frame pacing FAIL / STOP**: during active maximize/restore, chains 2/3 have 13/4 intervals above 2x (max 3x/4x). During active scripted drag, chains 0/1/2/3 have 4/5/5/5 intervals above 2x (max 4x/5x/5x/4x). The runner did not calculate these per-chain deltas.
2. **Render-thread CPU samples PASS within their scope**: maximize/restore 303 updates, median 2.144 ms and p99 4.145 ms; drag 203 updates, median 2.047 ms and p99 5.214 ms.
3. **Recovery PARTIAL**: the retained log has 20 losses, CPU fallbacks and GPU recoveries with no crash. It does not prove zero COM leaks; whole-run handles are 267 to 271, and only 2/40 recorded section-motion samples were active.
4. **Parity NOT MEASURED AS FROZEN**: the test compares stride-3 field values. It does not locate zero crossings on the 0.25 px grid with bisection or compare component/hole topology. The small sampled field delta remains useful evidence, not a frozen-gate PASS.
5. **Visual LIMITED**: eight cases were reported within unchanged thresholds, but Round 2 lacks a comparator receipt tied to this binary and the fixtures have empty labels.
6. **Idle NOT MEASURED AS FROZEN**: only final exit totals were retained, not before/after counters across a marked quiet interval.
7. **Input/exact region and labels OPEN**: existing tests do not exercise the background worker's simplified/coalesced settled region or GPU label composition as claimed. The drag settle exact-region build was 172.592 ms off the render thread and install 0.269 ms; this remains a reported B2-path observation.
8. **Memory MEASURED ONLY**: 49.14 MiB working set, 23.19 MiB private, ~7.39 MiB bounded texture accounting. The ~18 MiB log value is adapter-wide, not Awl-attributed, and the frozen protocol defined no new memory target.

Per the frozen rule, no rescue work followed. The owner subsequently reported PASS for physical click during motion, snap/unsnap, virtual-desktop return and Explorer restart on binary `DD476694`; that evidence is owner-reported only, not agent-scripted, and no push-back smoothness/hitching observation was supplied. Full corrected report: [B3_GPU_REPORT.md](B3_GPU_REPORT.md); independent evidence audit: [adversarial-audit.md](evidence/B3-gpu-round2/adversarial-audit.md). **B3 remains NOT DONE; B4 remains unauthorized.**

Separate current-source verification on 2026-11-13 passed 64 enabled workspace tests (10 native/hardware tests ignored by the default command), strict all-target Clippy, formatting, whitespace and release build. The fresh build hash `68688FCE90813290C4F3F8CB454EFFC39F7D6070C921F60617736FD07E035B66` is not the measured Round 2 binary and inherits none of its runtime evidence.
 
## D0 test tooling - 2026-11-14

D0 remains open. The public WIC sheet alpha audit reported 517 raw violations and zero after correction. Live Winver identity resolved by executable path. Calculator AppsFolder lookup succeeded, but activation-manager COM creation returned 0x80070005. In the posted-click overlay run, normal and minimized targets gained foreground. Restored and topmost targets were denied and emitted shell flash notifications. The owner subsequently reported PASS for all seven physical-click cases (normal, minimized, restored, topmost, snapped, elevated and virtual desktop). Packaged-window identity and the all-samples alpha check remain open. See [D0 report](evidence/dock-D0/D0_REPORT.md).

## D1a dock section - 2026-11-14

Implemented under D079-D1. Strict configuration, bottom/left native offscreen pixels, shared contour hit tests, simulated taskbar retreat/recovery and enabled workspace tests passed. Live Explorer reveal, physical input and owner visual review remain open. Stopped at D1a. See [D1a report](D1A_REPORT.md).

## D1b running dock entries

Implemented tracker-driven running entries and foreground markers, with one
background classic-icon worker, bounded LRU and generic fallback. Enabled
workspace tests and scoped native extraction and CPU/GPU readback passed.
Live lifecycle and visual review remain open. See [D1b report](D1B_REPORT.md).

## D1c dock interactions - 2026-11-14

Partial implementation. Strict TOML pins and dock slot actions are in place.
Outside-dock cross-process pass-through is blocked by the current Win32
window-region design. The full frame remains visible and can still capture
clicks outside the dock. Physical product checks remain open. See
[D1c report](D1C_REPORT.md). Stopped at D1c.

## D1D packaged identity - 2026-11-14

Owner confirmed direct Calculator process AUMID and Winver executable identity.
The worker now resolves hosted CoreWindow process AUMIDs with frame property
and generic fallbacks. Scoped unit tests and workspace build check passed.
Live hosted cases and final D1D gates remain open. See [D1D report](D1D_REPORT.md).

## Pre-B4 verification - 2026-11-15

One-monitor native exact-region test passed (31,902 painted pixels and zero
misses). Marked idle counters could not be measured because live startup
returned 0x80070005. Git staging was blocked by index.lock permissions.
B4 is authorized under D080-B4 and remains pending the idle check.
See [pre-B4 report](PRE_B4_REPORT.md).

## B4a geometry - 2026-11-18

Under D080-B4, free section geometry and strict frame settings are implemented.
See [B4a report](B4A_REPORT.md). B4b is the next slice. The owner will run
[the dock checks](D1_OWNER_CHECKS.md) and tools/run-idle-check.ps1.

## B4b dragging - 2026-11-20

B4a follow-ups set the default detach distance to 6 DIP and bound free strip
coverage to one blend radius plus the contour guard. All eight fresh CPU
exports matched the retained attached images byte for byte. Memory details
are in B4 A_REPORT.md. B4b dragging is implemented under D080-B4 with hardware
mouse handling, SetCapture, cancellation home, conservative motion regions
and exact settle regions. Enabled workspace tests and native free-blob
region containment passed. Physical capture, cancellation, appearance and
settled idle remain owner checks in B4 B_REPORT.md. Stopped before B4c.

B4a follow-up visual receipt is complete, eight of eight PASS with byte-identical
attached output. The release receipt precedes the B4b input changes. Final
B4b dev compilation and the scoped native blob region/hit test passed.

## B4b live flicker correction STOP - 2026-11-21

Owner confirms entire-overlay flicker in live physical dragging. Persistent
blob surfaces and populated root swaps are drafted. The native lifecycle
test failed in contour extraction with unclosed/branching contour before
producing requested measurements. Per AGENTS.md, work stopped at this gate.
The release executable remains the previous build. See B4 B_FLICKER_REPORT.md.
B4c remains pending owner confirmation.

## B4b flicker correction verified in native fixtures - 2026-11-21

The owner renewed the fix instruction. Free label clipping now closes at
viewport boundaries. Fixed blob allocations retain swap chains during
position changes, and size changes commit populated replacement roots.
Release native fixture: 240 updates, zero position rebuilds/empty-root
commits, median 66,830 us and p99 99,995 us including synchronous contour
and GDI work. Ten-second fixture idle deltas were zero, and twenty moving
renderer device-loss trials recovered. All eight fresh attached exports
were byte-identical to retained images. The release binary is rebuilt.
Full-shell startup is blocked by QuitHotkey::new / 0x80070005 in this
sandbox, so full-shell idle and visible flicker acceptance await owner
testing. See B4 B_FLICKER_REPORT.md. B4c remains pending.

## D080-B4 B4b drag latency correction - 2026-11-21

Owner accepted flicker evidence (694/694 border-present frames). Dragging now
uses bounded motion metadata, cached padded rectangle regions and analytic
label clips with unchanged label textures reused. Contours and exact GDI
regions are deferred to the latest-only worker at settle. Release native
1600x900 fixture: 240 updates, CPU median 2,070 us / p99 4,257 us excluding
Present waits; 14 region reinstalls, zero contours/position rebuilds/empty
roots. Ten-second native idle deltas zero; moving renderer recovery 20/20.
Owner live CPU, recording update-rate/blank-frame and full-shell gates remain
pending; sandbox cannot start QuitHotkey::new. See B4 B_LATENCY_REPORT.md.
No B4c work. Release at border contact still leaves the blob logically free.

Final latency build: 84 workspace tests passed; eight retained CPU images
byte-identical; release executable rebuilt. Owner live gates remain open.


## D080-B4 B4c final implementation slice - 2026-11-21

Owner accepts B4b smoothness and no blank frames; no numeric owner drag
summary supplied. B4c adds finite mockup-decay home return, logical reattach,
far-drop persistence only in memory, shared cancel return and re-drag.
Five new state tests pass. Three native lifecycle tests pass: zero return
contours/position rebuilds, populated final attach, ten-second idle deltas
zero, twenty moving renderer device recoveries. Timing fixture median
1,466 us / p99 15,149 us (overlapped workspace tests); unchanged live CPU
acceptance is open. tools/run-idle-trace.ps1 provides owner 300-second WPR
capture after physical section dragging with session/PID/privacy checks.
See B4 C_REPORT.md for known issues and proposed next dock phase. B4 code is
at the end of authorized scope; acceptance awaits owner physical tests,
numeric timings, long idle and full-shell recovery/leak gates. No next
feature phase has started.

Final B4c build: 89 workspace tests passed, three release native lifecycle
tests passed, eight retained images byte-identical; dev release rebuilt.
Numeric live CPU and owner physical/long idle gates remain open.


## Owner sequencing update and top-bar proposal - 2026-11-21

Owner reviewed B4c and accepts it pending returned owner checks. Close B4
implementation only on the owner's subsequent confirmation. Retain known
issues: persistent-GPU-unavailable drag cancel, contended fixture p99 about
15 ms with owner live log deciding, and owner idle trace pending.

The earlier next-dock-phase proposal is superseded. No pin/reorder/grouping
work is authorized. First reconcile D1_OWNER_CHECKS results and remaining
D1 acceptance evidence; D1D packaged-window live tests explicitly remain
open. docs/TOPBAR_PLAN.md is the next feature proposal, for review only.
No product/config/theme changes. The black-border/offset-white-underlay
wording needs clarification before any appearance change.
## B4 accepted; black border appearance slice - 2026-11-21

Owner explicitly accepted B4: B4 implementation is CLOSED. Preserve recorded
limitations (persistent GPU-unavailable drag cancel, contended fixture p99
with owner live log deciding, long idle trace pending) rather than inventing
numeric results. D1 acceptance and D1D packaged live tests remain open.

Owner authorized the whole border/section system pure black with a subtle
white underlay before top-bar work. Shipped configs/default theme use
#000000 plus a one-physical-pixel downward white underlay at 14% opacity.
CPU and GPU paint share existing geometry; no field/input thresholds or
surface lifecycle changes. Native 32-case paint/region tests passed, and the
synthetic preview was privacy-reviewed. BLACK_THEME_REPORT.md records scope
and final verification. TOPBAR_PLAN.md appearance ambiguity is resolved;
no top-bar or dock feature implementation started.
Appearance slice verification: 89 workspace tests passed, 32 native CPU/GPU
paint/region combinations passed, eight legacy exports byte-identical,
release executable rebuilt. See BLACK_THEME_REPORT.md. Owner live review
and earlier long idle evidence remain distinct from this native evidence.

## Owner appearance refinement - 2026-11-21

Owner requests a slightly thicker underlay and reference-image near-black.
Shipped/default fill changes to #080808; CPU and GPU underlay offset becomes
1.5 physical pixels, retaining 14% white opacity. Geometry/input thresholds
and surface lifetime remain unchanged. Native containment/release verification
is recorded in BLACK_THEME_REPORT.md. No top-bar work.

## Owner border sizing preview - 2026-11-21

Owner requests left as the thickest edge before left-side content. First
visual pass keeps left 26 DIP, top/right/bottom 12 DIP in shipped configs.
Optional per-edge config inherits the uniform width for older configs.
Shared ordered boxes feed CPU/GPU paint and input; bounded strips and cache
keys account for edge widths. Existing fillet clamp uses minimum width.
Config/geometry tests and eight native paint-containment cases passed.
Synthetic preview privacy-reviewed. EDGE_SIZING_REPORT.md records evidence.
No left-side element or top-bar implementation; D1 acceptance remains open.
Border sizing verification complete: 91 workspace tests passed, eight legacy
uniform images byte-identical, new native containment cases passed and
shipped config GPU export succeeded. Dev release rebuilt; live look awaits
owner review. No historical baselines changed and no Git commands run.

## Owner left-rail Home dock - 2026-11-21

Owner authorizes first left-side feature: widen rail 26 -> 39 DIP and add a
collapsible Home running-app dock beneath a reserved top area. This specific
authorization supersedes earlier dock-feature deferral; no category, pin,
reorder/grouping or top-bar work. Runtime reuses D1 icon/activation worker.
Home pill height follows app count; overflow is paged, up to existing 128
eligible-window cap. Content updates keep regions/surfaces, with no contours.
94 workspace tests and native paint/content/idle/recovery fixture passed.
Native idle deltas zero; 20 renderer recovery trials; actual physical input
and live app list remain owner-run. See HOME_DOCK_REPORT.md. D1 acceptance
and hosted packaged-window gaps are not silently closed by this feature.
Home dock final receipt: 94 workspace tests, native UI/content/idle/recovery
fixture and eight legacy image byte comparisons passed. Final dev release
rebuilt; physical Home/app clicks and real icon population await owner run.

## Eased nested Home / power / temporary taskbar replacement - 2026-11-21

Owner authorizes smooth UI motion, real power controls and temporary taskbar
suppression, then left rail 39 -> 58.5 DIP without scaling dock content.
Inner Home pill now grows around its app list alongside the outer pill.
Startup border uses visual-offset entry; Home resize uses finite easing.
Red bottom-left power button opens native Sleep/Shut down/Restart menu.
Shipped configs hide Explorer taskbars through an event-driven helper guard
with stop/owner-death restoration and a manual restore command. No registry,
display or Windows work-area changes. Home replacement mode protects the
left rail from normal/maximized windows; fullscreen yielding retained.
100 workspace tests, native motion/UI idle checks, 20 renderer recoveries
and a non-Explorer taskbar-namesake rejection test passed. Real power actions
and taskbar suppression/restoration were not executed in sandbox. Owner live
checks remain open. See MOTION_POWER_REPORT.md for exact scope and evidence.
No top-bar/category/pin/reorder/grouping feature started. B4 remains accepted.
Final motion/power release: offline build/format passed, 100 workspace tests
passed, native motion/UI/recovery and namesake rejection checks passed,
eight retained legacy images byte-identical. Release rebuilt with left 58.5
DIP, fixed-scale dock and growing inner Home section. Actual power actions
and temporary taskbar visibility/restoration await owner normal-shell checks.

## Owner dock selection and covered-edge reveal - 2026-11-21

Owner requests reference motion only, retaining Awl colors, and covered
border auto-hide with cursor contact reveal. Home selection now has an
eased neutral highlight; Home remains the sole section. Left 58.5 DIP and
fixed content scale remain unchanged. The protected-left exception is
superseded: normal/maximized window bounds clip all covered border content.
Physical edge contact reveals the matching edge with finite 200 ms easing,
retained through the control lane and capture, hiding again after leaving.
An event-driven mouse hook ignores injected input and wakes only on edge
state changes. No polling, extra rendered HWND, crate or Cargo feature.

102 workspace tests passed. Native four-edge reveal/exact-input fixture
passed 112 updates with unchanged surfaces, zero rebuilds/empty-content
commits and marked 10-second idle deltas zero. Existing Home fixture passed
20 renderer recovery trials and its marked idle interval. These are native
fixture results; physical edge reveal/fullscreen/multimonitor behavior and
full-shell idle still require owner checks. AUTOHIDE_REPORT.md records
gates, scope, commands and files. D1 acceptance remains open; B4 accepted.
Final auto-hide release rebuilt; affected app tests and format check passed.
All eight retained legacy raw exports are byte-identical. Owner physical
edge reveal and full-shell checks remain open; no Git commands were run.

## Owner running-app category sections - 2026-11-21

Owner authorizes Media, Music, Games and Social sections with matching
vector icons, visible only when their running-app filters are nonempty.
Home remains the complete list. Offline recognition uses 200 exact exe/
package identity hints plus common game-folder paths, through the existing
D1 asynchronous identity worker. Unknown identities stay in Home; no title,
content, browser-tab or installed-app scanning. Catalog is heuristic, not
a universal OS category API. Java/generic/browser-hosted apps can remain
uncategorized. No pin/reorder or top-bar feature added.

Inner pills widen to 29 DIP within a 35-DIP outer container, leaving 3 DIP
each side of the unchanged 23-DIP app icons. Left rail remains 58.5 DIP.
Exclusive selection uses concurrent 200 ms collapse/expansion and continuous
reflow; 120 ms hover transitions use real mouse move/leave notifications.
No polling, extra rendered HWND, dependency or Cargo feature. Existing edge
auto-hide, power, taskbar guard and B4 scene lifetime paths are retained.

107 workspace tests passed; final app and pointer-routing checks passed.
Native synthetic switching passed 84 updates with zero scene rebuilds or
empty-content commits; marked idle presents 340/commits 85 stayed unchanged
for 10 seconds. Existing renderer recovery 20/20 and its marked idle passed.
Synthetic category preview privacy-reviewed. Live mouse/classification,
full-shell idle and D1 acceptance remain owner checks. See
DOCK_CATEGORIES_REPORT.md for exact scope, artifacts and executable path.
Final separate release build and format check passed; eight retained legacy
exports are byte-identical. Standard target/release executable was locked by
the running instance and was left alone. Test the new executable under
target/categories-build/release. No Git commands were run.

## Owner pill spacing and travelling hover refinement - 2026-11-21

Inner section pills widen to 35 DIP within a 41-DIP container, retaining
23-DIP icons (6 DIP side padding) and the 58.5-DIP border. Icons grow/fade
from zero as their rows enter the expanding capsule, using finite 180 ms
easing. Closing reverses the growth while clipping retains visible rows.
Hover now uses one rectangle travelling between targets over 160 ms, with
120 ms entry/exit fading; independent per-item color fading is no longer
the rendered hover effect. Category context distinguishes a filtered app
row from its Home copy during simultaneous close/open transitions.

Native synthetic motion passed 194 updates with zero rebuilds/empty-content
commits and marked 10-second idle counters unchanged (780 presents,
195 commits). Existing renderer recovery passed 20/20. Synthetic preview
privacy-reviewed. DOCK_MOTION_POLISH.md records gates and verification.
Physical feel and full-shell idle remain owner checks; D1 stays open.
Final verification: 108 workspace tests passed, eight retained legacy
exports byte-identical, format check passed and the separate release under
target/polish-build/release rebuilt. No Git commands were run.

## Owner taskbar pins and animated power section - 2026-11-21

Owner authorizes Pinned populated read-only from Windows taskbar shortcuts,
and three animated power-action icons replacing the stock popup. Pinned
uses the existing icon/activation worker, with a bounded notification-driven
shortcut reader; no Windows pin or registry writes. Home/category views keep
running entries, and Pinned references additional shortcut launch entries.
Argument-specific shortcuts keep their Shell launch semantics. Coverage of
modern/policy pins and taskbar ordering is explicitly not certified.

Power toggles Sleep/Shut down/Restart icons from behind the footer button.
The dock eases up when required; insufficient top room switches to a runtime
left-edge section using the existing B4 drag/return implementation. Detached
power panels return home before closing, then the icons retract. Opening
power reveals the left control lane over covered windows. No detached or
menu state persists; config is unchanged. No new crate/feature or HWND.

111 workspace tests passed; final affected app tests passed. Native shortcut
parsing, 216 power motion updates, 230 category/Pinned updates, marked idle
counter checks and 20 renderer recoveries passed. Eight legacy exports are
byte-identical. Release is target/pinned-power-build/release/Awl-Rust-Dev.exe.
Native fixture reserve grows by 212,160 bytes per BGRA plane; report records
rectangles and limits. Real pin coverage, physical dragging and actual power
operations remain owner-run. D1/live idle/leak gates remain open; B4 accepted.
See PINNED_POWER_REPORT.md. No Git commands were run.

## Circular dock refinement: STOP - 2026-11-21

35-DIP circular section headers, 40-DIP app rows and equal-radius hover/
active backgrounds are implemented. Workspace layout gate failed at
pinned_power.rs:23: selected Pinned overlaps the power area at300 DIP height.
The compact-header fit check omits overflow navigation/padding. Assertion
is unchanged; this slice is not accepted. Native category/power motion and
idle checks passed concurrently; release built but eight-image regression
is not yet run. Stopped under AGENTS.md; DOCK_CIRCLE_REPORT.md records the
specific failure and narrow follow-up. Prior accepted slices remain separate.

## Circular dock narrow repair verified - 2026-11-21

Owner-authorized compact fit correction resolves the earlier STOP without
changing the original assertion or circle geometry. The budget includes
selected paging/padding, one usable row and power clearance. Six-section
fixtures use compact at 300/360 DIP and full at 480/600/768/900/1080 DIP.
All requested height, power-open and reachability checks pass at four DPIs.
114 workspace tests pass; eight legacy images are byte-identical; native
category/power motion has zero rebuilds/empty commits; three marked 10-second
idle intervals have zero deltas; renderer recovery passes 20/20. Formatting
and fresh offline release pass. Synthetic image privacy reviewed. See
DOCK_CIRCLE_REPORT.md for evidence, limits and the fresh executable command.
No Git commands or new features; owner visual/live acceptance remains separate.

## Dock artwork and motion refinement - 2026-11-21

Added shortcut AUMID/target artwork fallback, subtle expanded-header dividers
and leading/trailing hover stretch that settles to the existing circle.
Owner's stretch request supersedes the travel-circle requirement only.
114 workspace tests, synthetic shortcut artwork at four sizes, native
category/power surface and marked idle checks, eight byte-identical legacy
images, formatting and fresh offline release pass. Owner pin artwork and
physical visual acceptance remain open. See DOCK_POLISH_REPORT.md.

## Hold shutdown and system status - 2026-11-21

Shutdown now requires a captured three-second hold with red progress ring;
release/off-target/Escape/capture/focus loss cancel. Power dismisses on outside
physical presses or foreground loss. Added a small horizontal Wi-Fi/Bluetooth/
battery pill with notification-driven status and three-second settings holds.
Owner approved five Windows features; no new crate or rendered HWND.
116 workspace tests, native status/subscription cleanup, category/power motion
and idle checks, 20 renderer recoveries, eight byte-identical legacy images,
formatting and fresh offline release pass. Physical actions/status transitions
and Settings destinations remain owner-run. SYSTEM_CONTROLS_REPORT.md records
scope, evidence, changed files, preview and exact executable command. No Git.

Vertical status correction STOP (2026-11-21): stacked geometry implemented, but the unchanged status/dock no-overlap gate failed for power-open layout. No validated vertical release; see SYSTEM_CONTROLS_REPORT.md. Existing accepted horizontal binary remains separate.

## Status clearance repair STOP - 2026-11-21
Derived inline clearance from stacked status bounds with 8-DIP gap. Existing height/DPI tests pass (3/3). Format gate failed on line wrapping; stopped as required. Concurrent workspace/release interrupted, remaining native/idle/recovery/legacy checks not run. Repair remains unaccepted; see SYSTEM_CONTROLS_REPORT.md.

## Status clearance repair verified - 2026-11-21

Owner accepted repair and authorized continuation. Formatting corrected;
actual stacked status bounds determine inline-power clearance with the
existing 8-DIP gap and fallback. Unchanged height/DPI matrix and 116 workspace
tests pass. Native category/status (230 updates), power/status (216 updates),
three marked 10-second idle intervals, 20/20 renderer recoveries, eight
byte-identical legacy exports, formatting and fresh offline release pass.
See SYSTEM_CONTROLS_REPORT.md for logs and limits. Fresh executable:
target/clearance-build/release/Awl-Rust-Dev.exe. Physical/live acceptance and
full-shell idle/leak gates remain open. Stopped at this authorized repair.

## Restart hold and status icon variants - 2026-11-21

Owner requested hold-to-restart, white system-control rings and richer state
icons. Restart now shares Shutdown's three-second hold and cancellation paths;
short clicks do nothing. Settings hold rings are white, power rings stay red.
Typed notification-driven snapshots distinguish Wi-Fi connectivity, Bluetooth
radio state and battery charge/charging/confirmed external supply/absence/unknown.
No polling, dependencies, features or HWNDs added. Synthetic preview inspected.
117 workspace tests, native status cleanup, category/power stable surfaces and
marked idle, 20/20 recoveries, eight identical legacy exports, format and fresh
offline release pass. Physical/live acceptance remains open. See
STATUS_ICONS_REPORT.md. Release: target/status-icons-build/release/Awl-Rust-Dev.exe.
Stopped at this authorized slice; no Git commits or real power actions.

## Hover details and stronger stretch STOP - 2026-11-21

Owner requested 500-ms hover text sections and more stretch. Runtime detail
section, one-shot dwell wake, field growth, existing B4 drag/snap, app Shell
names and UI-only SSID/status labels implemented. Three new unit tests,
height/DPI matrix, stronger-stretch test and native detail growth/drag/idle
fixture pass. Synthetic preview reviewed. Existing hover settle gate fails:
dock_sections.rs:118 requires inactive after 260 ms, but trailing edge is
280 ms. Assertion unchanged; stopped under AGENTS.md. Concurrent release
interrupted; full workspace/regression/recovery incomplete. Slice unaccepted.
See HOVER_DETAILS_REPORT.md for evidence, allocation and narrow follow-up.

## Hover details narrow repair verified; FEATURE FREEZE — 2026-11-21

Owner requested bounded stronger stretch with unchanged dock_sections.rs:118,
full frozen gates, scene memory matrix, synthetic review and owner checklist.
Hover now uses 80-ms lead/180-ms tail with gain 1.6 and 48-DIP extension cap;
constants live at the top of crates/core/src/ui_motion.rs. Adjacent peak is
58.562553 DIP (1.673x), dt=0 reversal is continuous and the 200-ms settle test
and original settle assertion pass. No timing assertions/thresholds relaxed.
121 workspace tests and format pass. Explicit native detail attached growth
has zero rebuilds/empty commits; detached IDs stable. Four marked 10-s idle
intervals have zero counter deltas. Recovery 20/20; legacy images 8/8 identical;
fresh offline release under target/hover-details-final-build/release passes.
Status teardown, six-case scene texture matrix and privacy-reviewed synthetic
adjacent/app/status image complete. See HOVER_DETAILS_REPORT.md for exact bytes,
logs, limits and proposed 24-MiB-per-monitor scene budget (no design changes).
OWNER_VERIFICATION.md consolidates the physical/D1/power/idle pass with results
and elevation markings. Idle trace helper can select this exact exe/config;
syntax checked, not run elevated. No real power actions or Git writes.
FEATURE FREEZE: no new features until owner completes verification and authorizes
new scope. This slice stops here. Physical/live and D1 idle/leak gates stay open.

## Hover detail text refinement verified — 2026-11-21

Owner authorized vertical centering, text-fitted section width and removing
terminal .exe from app display names. DirectWrite measures the same single-line
14-DIP text rendered in the detail, fitting with 10-DIP padding and measured
ellipsis at the existing cap. Only detail labels use centred paragraph alignment
in both CPU/GPU paths. Detached bodies omit rail width and resize for live status
text. Fixed 260-DIP nominal reserve and existing hover/dwell behavior remain.
Display suffix cleanup is case-insensitive and does not change activation paths.
122 workspace tests, format, native glyph-fit/detail growth/drag/10-second idle,
20 recoveries, eight byte-identical legacy exports and fresh offline release
pass. Privacy-reviewed synthetic preview: target/hover-text-preview.png.
Release: target/hover-text-build/release/Awl-Rust-Dev.exe; owner checklist updated.
Physical/live acceptance remains owner-run. Feature freeze continues. No Git writes.

## Detail dwell changed to 200 ms — 2026-11-21

Owner-authorized refinement reduces hover-detail dwell from 500 to 200 ms.
DWELL_SECONDS in apps/awl/src/hover_detail.rs is the tuning constant. Updated
boundary/cancel/retarget and native/review fixture timing, plus owner checklist.
Three targeted detail tests, format, native growth/drag/marked 10-second idle
(zero deltas) and offline release pass. Release:
target/hover-delay-build/release/Awl-Rust-Dev.exe. Full workspace/legacy/recovery
were not repeated for this dwell-only change. Prior results remain historical.
See HOVER_DETAILS_REPORT.md. Feature freeze continues; no Git writes.

## Larger status controls and stacked clock STOP — 2026-11-21

Owner authorizes dock-sized status icons/pill and reference-style date/time.
Implemented 35-DIP rows, 41-DIP outer pill and enlarged glyphs; local weekday/
date/divider/hour/minute/am-pm stack with minute-boundary native timer. Clock is
hidden below 560 logical DIP; dense short layout keeps circle size unchanged.
Workspace separation gate fails at dock_height_matrix.rs:206: enlarged status
controls overlap reflowed dock. Motion still uses old 4/8 spacing instead of
layout's dense 0/3. Assertion unchanged; stopped under AGENTS.md. Concurrent
release failed on CLOCK_MIN_HEIGHT lookup; no current-source rebuild after STOP.
No validated new executable. Native/recovery/legacy/preview gates incomplete;
clock HWND-rebind and full-shell clock-aware idle acceptance remain open.
See CLOCK_STATUS_REPORT.md. Owner checklist retains last validated hover-delay
build. Feature freeze continues; no Git writes or real power actions.

## Clock repair retry - 2026-11-22: STOP, unaccepted
Access restored and saved receipts recovered: workspace tests passed, format
passed, fresh offline release succeeded in target/clock-repair-build. Native
injected-loss/replacement-HWND test passed at the next real minute; measured
minute update cost: 4 presents / 1 commit. Time/settings notification resampling
passed; Windows time/zone settings were not changed.
The next frozen native category gate FAILED at
crates/platform/tests/dock_sections.rs:80 (state.act category-selection assertion).
Receipt: target/clock-repair-category.log. Stopped under the standing gate rule;
no assertions or thresholds relaxed. Remaining native power/status/teardown,
20 recoveries, eight legacy comparisons and synthetic previews NOT RUN for this
repair. Elevated two-run 300-second traces NOT RUN. Build is inspectable, not
validated; feature freeze remains. No Git writes.
The idle script also rejects recovery during the interval/counter receipt;
that final script edit has not been revalidated after the STOP.
Current-slice files: crates/core/src/home_dock.rs, crates/core/src/ui_motion.rs,
crates/core/tests/clock_spacing.rs, crates/config/src/lib.rs,
crates/config/tests/home_dock.rs, config/awl.toml, crates/platform/src/clock.rs,
apps/awl/src/main.rs, apps/awl/src/hover_review_tests.rs,
tools/run-idle-trace.ps1, docs/CLOCK_STATUS_REPORT.md, docs/DECISIONS.md,
docs/PROGRESS.md, docs/OWNER_VERIFICATION.md.
Suggested commit (after acceptance): Share dock layout spacing and preserve clock scheduling across recovery.

## Owner-authorized visual/hold adjustment - 2026-11-22
Reduced status glyph scale 2.3 -> 1.9 (pill geometry unchanged), clock weekday/am-pm
13 -> 12 DIP, day 22 -> 20 DIP, hour/minute 24 -> 21 DIP. Clock divider now
0.6 opacity / 1 DIP instead of the faint rim / 0.65 DIP. System holds (status
and power actions) now activate at one second; cancellation and fire-once test
updated and passed. Format check passed. Release receipt:
target/system-scale-release.log. This does not resolve the earlier native
category gate failure; full slice acceptance remains blocked. No real system
control action was exercised. Files: crates/render/src/home.rs,
crates/core/src/hold.rs, docs/PROGRESS.md, docs/DECISIONS.md.
Release result: original directory replacement was blocked by Windows access
denied on the existing executable. Separate fresh offline release PASSED in
target/system-scale-build (target/system-scale-release-new.log). Run:
.\target\system-scale-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/system-scale-owner.log
Visual appearance has not been reviewed in a running UI. Prior category gate
remains unresolved; no full acceptance claim.

## Clock typography and control spacing - 2026-11-27
Owner-requested refinement: 14-DIP bottom-section spacing (compact heights below
360 retain 8 DIP to preserve paging), clock height 112 DIP, weekday 15 DIP,
day/hour/minute 21 DIP, am/pm 16 DIP. Hour/minute row centers are 18 DIP apart;
am/pm follows closely. Shared fitted geometry owns the gaps and clearance.
Checks: format passed; clock_spacing exact end-state matrix passed;
dock_height_matrix all three tests passed after preserving compact spacing.
Synthetic native export passed at 600/900/1080 DIP. Reviewed combined
 target/clock-spacing-preview.png: synthetic date/status only, no personal data.
Release target: target/clock-spacing-build; receipt target/clock-spacing-release.log.
Earlier category native failure is still unresolved; these targeted checks do
not constitute full frozen-slice acceptance. No real power actions tested.
Files changed: crates/core/src/home_dock.rs, crates/render/src/home.rs,
docs/PROGRESS.md, docs/DECISIONS.md.

## Edge reveal and background apps - 2026-11-27
Owner authorized edge-contact repair and a background-app disclosure above the
clock; scope confirmed as current-user background apps, excluding OS processes.
Edge hook now owns a dedicated message-loop thread so rendering cannot starve
its low-level callback. UI wake reconciles the cursor once (event driven), exact
physical edge is required to enter, rail retention is separated from rendering
reach, active control rectangles retain only an already revealed edge, and an
open panel no longer latches reveal. Reveal/retract duration is 80 ms.
Added an animated up/down disclosure, upward inline list or border-field grid,
paging for large snapshots, asynchronous executable artwork, names/PIDs in hover
details, click-to-open and a two-second hold-to-terminate ring. Existing power
and status holds remain one second. Snapshots refresh on opening and after a
termination, with no idle polling. No-window apps receive an executable launch
request; the app controls whether this reveals its existing UI. No elevation.
Termination checks creation time/path and rejects critical processes; stale PID
entries fail. Windows-directory and other-user processes and Awl itself are
excluded; applications with existing visible windows remain in Home.
Evidence logs: target/background-{preflight,workspace-final,layout,native-process,
native-edge-final,preview,release}.log. Synthetic inline/grid/paged preview
images were visually reviewed; no real app names, process paths, or desktop data.
Native termination test used only a dedicated child of the test executable.
Full physical-pointer owner verification remains outstanding. Earlier native
category-gate issue is not certified resolved by this feature work.
Changed files for this slice: crates/core/src/{auto_hide,background,hold,home_dock,
lib}.rs; crates/platform/src/{background,edge_reveal,lib}.rs;
crates/render/src/{home,lib}.rs; apps/awl/src/{background,main,hover_detail,
hover_review_tests}.rs; docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Improve edge reveal and add background app disclosure.
Final receipts: workspace test run PASSED (background-workspace-final.log),
format PASSED, compact disclosure/app-row and paging tests PASSED
(background-layout.log), native current-user child enumeration/stale identity/
termination PASSED (background-native-process.log), dedicated edge hook startup/
teardown PASSED for three cycles (background-native-edge-final.log), synthetic
inline/grid/paged export PASSED and images reviewed (background-preview.log).
Fresh offline release PASSED in target/background-apps-build
(background-release.log). Additional changed file: apps/awl/src/shell_geometry.rs.
Physical cursor/real background app launch behavior remains owner verification;
full elevated idle traces and earlier frozen renderer/category gates were not
rerun for this feature slice. No real owner process was terminated in testing.

## Background disclosure startup repair - 2026-11-27
Owner startup log ended with FAILED invalid section bounds/id/label. The runtime
closed/growing panel used a one-physical-pixel nominal height, below the shared
field's required two logical DIP. Background::configure now owns this placement
and clamps nominal height to at least two DIP even when active depth is zero.
Regression checks actual BorderField construction at 300/600/900/1080 DIP,
four DPIs, 0/3/40/511 entries and closed/early/half/full growth; PASSED.
Format PASSED. Release receipt: target/background-startup-release.log.
Files: apps/awl/src/{background,main}.rs; docs/{PROGRESS,DECISIONS}.md.
The earlier tests covered fully open previews but missed closed runtime field
construction. No assertion or geometry validity requirement was weakened.
Release rebuild PASSED. Full-shell smoke launch was attempted using a separate
log, but this sandbox denied QuitHotkey::new registration (0x80070005) before
overlay creation. Receipt target/background-startup-smoke.log. The owner's
original log passed that startup call and failed later on invalid section
bounds, which the regression test reproduces and repairs. No claim that the
full shell was running from this sandbox; owner normal-terminal retry required.

## Background click and system hover repair - 2026-11-27
Normal pointer release posts WM_CAPTURECHANGED. The unconditional disclosure
Cancel handler consumed this delayed notification after opening and immediately
closed the panel. Cancel now closes only an unfinished press; a normal completed
release leaves disclosure open. Regression test passed, along with all nine
non-native app tests. Background panel geometry is now installed before DockMotion
computes hover targets, enabling the arrow's shared hover motion. Renderer draws
the same translucent gray hover capsule clipped to arrow/status controls before
their glyphs; settled highlights are circular. Native synthetic previews cover
arrow, Wi-Fi and battery highlights. No real process action exercised here.
Files: apps/awl/src/{background,main,hover_review_tests}.rs,
crates/render/src/home.rs, docs/{PROGRESS,DECISIONS}.md.
Receipts: target/background-click-{tests,preview,release}.log.
Full-shell physical mouse testing remains owner-run: sandbox hotkey registration
was denied on the earlier smoke launch. No full frozen-gate acceptance claim.
Follow-up: foreground restoration after capture release now establishes the first
external foreground as baseline before dismissal, matching the power menu.
Regression test passed for restored foreground and subsequent actual change.
Original release replacement was blocked by Windows access denied; fixed release
is instead built in target/background-hover-build (background-hover-release.log).
Reviewed synthetic arrow/Wi-Fi/battery hover previews; no personal data.

## Compact background programs and attached names - 2026-11-27
Owner requested one icon per program, red termination ring, and hovered name in
an attached top section instead of overlaid per-icon tooltip. Programs now group
all current-user tasks by normalized executable path, keeping different paths
separate. Programs with background tasks retain all their same-executable tasks;
click opens the representative executable, and two-second termination processes
the entire captured group using each original creation identity. User/OS/critical
checks remain. Native grouping/termination test passed with two dedicated child
processes represented by one icon; no owner apps terminated.
The background panel reserves top-header room, creates a shared-field attached
name section, and ellipsizes text with the existing renderer's measurement.
Background entries no longer invoke generic hover details. System holds stay
white; background termination ring is red. Synthetic inline/grid/paged export
passed; reviewed target/background-compact-preview.png contains only fixture
names and generic artwork. Grouping, cancellation, startup field, and core paging
checks passed. Release target target/background-compact-build.
Receipts target/background-compact-{tests,final-tests,native,preview,release}.log.
Physical owner UI test remains pending; full frozen renderer/idle gates were not
rerun for this refinement. No Git writes.
Files: crates/platform/src/background.rs, crates/core/src/background.rs,
apps/awl/src/{background,main,hover_detail,hover_review_tests}.rs,
crates/render/src/home.rs, docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Group background tasks by program and attach hover names above grid.
Final compact build receipts: app/core/platform library tests PASSED, format and
platform check PASSED, native two-child grouped termination PASSED, synthetic
header/red-ring exports PASSED and reviewed, offline release and final-source
confirmation PASSED. Awl's own executable (including its restoration helper) is
excluded at program grouping. Physical owner interaction remains NOT RUN.

## Stable compact background header and icon hover - 2026-11-27
Reconnected Windows workspace; no source edits occurred during the intervening
Linux-only session. Owner requested remaining compaction, stable header, divider,
.exe removal, and icon hover. Grouping now uses case-insensitive executable
filename across paths, preserving every task's original full path/creation ID
for verification. Different executable filenames remain separate; artwork alone
never determines grouping. Display labels remove only a trailing .exe, including
uppercase suffixes. Header state keeps the last hovered name across gaps and
starts with Background apps; header depth no longer depends on text presence.
Added a fine divider between header and icons. Process icons now draw the shared
animated gray circular hover mark beneath artwork. Red two-second ring remains.
App/platform tests passed (11 each, native tests excluded), format passed.
Synthetic inline/grid/paged export passed; reviewed background-steady-preview.png
shows attached name, divider, icon hover and red ring; no personal content.
Release target: target/background-steady-build. Logs target/background-steady-
{tests,native,preview,release}.log. Physical mouse owner verification remains
pending; no full frozen-gate acceptance claim. No Git writes.
Files: crates/platform/src/background.rs, apps/awl/src/{background,main}.rs,
crates/render/src/home.rs, docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Stabilize background header and compact program entries.
Final receipt: offline release PASSED in target/background-steady-build; native grouped two-child termination PASSED. Physical owner interaction remains NOT RUN.

## Background inline details and flat outline - 2026-11-27
Owner requested ordinary delayed details beside inline background apps, no divider,
and correction of protruding background outlines. Inline entries now use existing
0.2-second detail dwell/retraction and app-row anchor; inline title and background
field primitive are inactive so they cannot thicken the rail. Grid retains its
persistent top name but has no divider. Header and grid body now share one active
field primitive; the separate title primitive is inactive, eliminating smooth-union
bulges along their coincident right edges. Artwork and input share unchanged Panel
rectangles. Background names omit PID suffix in ordinary details.
App tests: 13 passed, native excluded. New tests cover .199/.2-second dwell and
leave/retract, unchanged inline rail, full/partial grid rows at nominal right edge,
and valid closed/growing field at four DPIs. Format/check passed.
Native synthetic export log target/background-flat-preview.log; release receipt
 target/background-flat-release.log. Release directory target/background-flat-build.
Physical owner verification still pending; earlier full frozen gate set not rerun.
Files: apps/awl/src/{background,main,hover_detail,hover_review_tests}.rs,
crates/render/src/home.rs, docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Restore inline background details and flatten task panel geometry.
Final: offline release PASSED in target/background-flat-build. Native inline/grid previews passed and were visually reviewed with synthetic content only. No divider, flat rail and single-primitive grid edge confirmed; physical owner test remains pending.

## Awl artwork and wallpaper theme - 2026-11-27
Owner authorized copying old Awl assets, logo above app dock, and ten-color
wallpaper-derived theming per monitor including live-wallpaper sources. Copied
seven PNG/SVG/ICO assets read-only from Desktop/Awl/assets; SHA256 verification
matched all seven. WPF source/settings untouched. Executable resource uses Awl.ico
compiled with installed Windows SDK rc.exe; overlay class uses resource 1. Original
awl-mark.png is embedded and WIC-decoded to premultiplied BGRA for the reserved
35-DIP top-left slot. Hidden at compact heights without that top reservation.
Added deterministic bounded 10-cluster wallpaper quantization (eight weighted
refinements) and named roles: main, main_2, accent, accent_2, secondary,
secondary_2, surface, surface_2, detail, detail_2. UI border is a darkened dominant
color; hover uses a chromatic accent; surfaces/selection/rims derive related shades;
text retains contrast. Safety/power/termination red remains red. Palette and logo
survive renderer replacement, and monitor render passes select their own theme.
[theme] wallpaper=true in config/awl.toml enables automatic mode. False restores
configured frame_color and original neutral UI. Legacy configs default false.
Acquisition order: a wallpaper-owned child render window under WorkerW/Progman
(known Wallpaper Engine/Lively/MPV hosts only), Wallpaper Engine official read-only
getWallpaper -monitor query plus project preview, then Windows IDesktopWallpaper
matched by monitor rectangle. For a single monitor, SPI/cached Windows wallpaper
is also available as fallback. Missing sources preserve configured neutral fallback.
No composed-desktop screenshot, application-window sampling, saved wallpaper image,
Wallpaper Engine playback control, or Windows wallpaper/display setting changes.
Wallpaper processing runs off UI thread. Windows settings/theme/display messages
and blocking directory notifications request refresh; WE/Lively notifications filter
settings-file metadata so unrelated log writes do not trigger capture. Live imagery
is sampled on refresh, not every animation frame. Source and ten named colors log
without wallpaper file paths. No idle polling; CLI wait is bounded to 1.5 s per query.
Verification: workspace tests passed; palette/transparency/single-color tests passed;
config boolean test passed; native WIC logo passed premultiplication checks. Native
worker read Windows wallpaper and returned 10 colors, then shut down cleanly.
Native synthetic three-layout export passed and preview was reviewed: no personal
content. Actual running Wallpaper Engine/Lively rendering and multi-monitor source
association NOT VERIFIED in this environment. GPU-only render windows may require
project-preview or Windows fallback; universal live-frame capture is not claimed.
Earlier full frozen renderer/idle acceptance remains separate; no elevated WPR or
owner hotkey/full-shell launch verification claimed. Git remains read-only.
Receipts: target/wallpaper-{workspace,palette-tests,config-tests,logo-native,native,
preview,release}.log. Preview: target/wallpaper-theme-preview.png.
Files: assets/*; apps/awl/build.rs; apps/awl/src/{main,wallpaper_theme,
hover_review_tests}.rs; crates/core/src/{lib,home_dock,theme}.rs;
crates/config/src/lib.rs; crates/config/tests/home_dock.rs; config/awl.toml;
crates/platform/src/{lib,image,wallpaper}.rs; crates/render/src/{lib,home}.rs;
docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Reuse Awl artwork and derive monitor themes from wallpaper.
Final validation follow-up: new config boolean test initially omitted the
pre-existing required frame_color field in its fixture. Corrected the fixture
without changing that requirement; all three config tests now PASS. Full workspace
receipt predates this fixture-only correction and had passed. Palette tests PASS;
Windows wallpaper native worker produced ten colors; bundled logo decode PASS;
synthetic three-layout preview PASS and reviewed. Resource build succeeded and
Windows extracted an associated icon from the built executable. Release final-source
confirmation receipt: target/wallpaper-release-confirm.log.
API references: https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper
and https://help.wallpaperengine.io/en/functionality/cli.html (getWallpaper is read-only).

## Wallpaper Engine switching and triple-click refresh - 2026-11-27
Owner reported unchanged colors across green/blue Engine scenes. Owner log repeatedly
showed windows-wallpaper with an identical palette: updates were occurring but sampling
the saved Windows image. Original Engine discovery depended on token-readable process
metadata; missed discovery also omitted Engine config notifications. Added Steam/default
and libraryfolders discovery, lightweight same-session process-name detection independent
of token-query rights, direct current-profile Engine config selection with monitor-map
location resolution (UTF-8 BOM supported), and priority for current-project preview over
unreliable GPU HWND GDI pixels. No wallpaper or playback setting is written. Engine
unavailable-source errors preserve last theme instead of replacing it with unrelated
Windows wallpaper. CLI remains a read-only fallback. No screenshots or project paths log.
Notification initialization now waits until watchers are installed. Native dedicated
config fixture confirms updates wake, unrelated log changes are ignored, teardown works.
Native read-only current-project test resolves the owner's active project, WIC-decodes
its preview, extracts ten colors, and confirms they differ from Windows' cached palette.
Full automatic switching in the owner's interactive session remains physical verification;
the sandbox native probe cannot see the Engine process in its own session, so it does not
claim that the full-shell provider selection was exercised here.
Triple-click on the Awl mark uses system click timing. Three completed physical clicks
request fresh wallpaper colors, close/reset Home/categories/Power/background sections,
reset pages and detached/dragging sections, cancel holds/dwell/details, and refresh clock
and system status. It does not restart the process or restore/hide the taskbar anew.
Logo clicks bypass foreground capture so fast click sequences are not rejected by the
physical-button capture guard; moving off mid-press cancels. Other clicks reset sequence.
Palette requests use generations with locked publish checks to reject stale samples.
Tests: app/core tests passed, including scene-switch/monitor mapping, logo hit geometry,
click recognition/timing reset, and all existing app tests. Native active-project and
config notification tests passed. Format/all-target check passed. No real power/app
termination actions, wallpaper changes, elevated traces, or Git writes in this slice.
Logs: target/wallpaper-refresh-{check,tests,release,release-confirm}.log,
target/wallpaper-engine-config-native.log, target/wallpaper-switch-notify.log.
Build: target/wallpaper-refresh-build/release/Awl-Rust-Dev.exe.
Files: apps/awl/src/{main,wallpaper_theme}.rs; crates/core/src/{lib,home_dock,refresh}.rs;
crates/platform/src/{background,clock,pointer,wallpaper}.rs;
docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
Suggested commit: Detect active Wallpaper Engine scenes and add triple-click refresh.
Final receipt: 15 app and 18 core tests passed; native active Engine-project read returned ten colors differing from the cached Windows palette; config-change notification fixture passed; format/all-target checks and offline release/final-source confirmation passed. Physical owner switching and triple-click remain unverified.

## Darker wallpaper-theme hierarchy - 2026-11-27
Owner verified wallpaper switching/refresh works and requested that the border
be the darkest extracted color, with controls leaning toward darker palette
members. Theme now ranks the ten representatives by linear-sRGB relative luminance;
the border uses the darkest exact RGB, rather than darkening the most populous
color (which could be skin/pink or bright sky). Hover uses the third-darkest
representative with only an 8% visibility lift, clamped componentwise above the
border; pill/selection/rim shades blend between these dark tones. This keeps
background fills no darker than the border. Readable text adapts on all-bright
palettes; red action indicators are unchanged. Extraction and wallpaper-source
selection/refresh are unchanged.
Tests: all three palette tests passed, including bright-dominant pink/sky and
control-background hierarchy regression. Format passed. Synthetic three-layout
native export passed; reviewed target/dark-theme-preview.png uses synthetic
pink-dominant wallpaper colors with dark greens. No personal wallpaper exported.
Release target target/dark-wallpaper-build; receipt target/dark-theme-release.log.
Files: crates/core/src/theme.rs, apps/awl/src/hover_review_tests.rs,
docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md. Physical owner appearance pending.
Suggested commit: Use darkest wallpaper colors for frame and control surfaces.
Final dark-theme receipt: fresh offline release PASSED; palette tests, format and synthetic native preview passed. Physical owner appearance remains pending.

## 2026-11-27 — clock, background filtering and wallpaper wipe
Clock day/hour/minute font reduced 21 -> 19 DIP; weekday and am/pm remain unchanged.
Background chooser excludes the requested Node, WhatsApp, Cross Device, Defender
Session Helper and WebView2/Message View 2 entries. Raw discovery stays available
for Wallpaper Engine detection; regular app grouping and verified termination
identities are unchanged.
Wallpaper palette changes now use a paint-only, two-front perimeter wipe from
bottom-center to top-center. Duration: crates/core/src/theme.rs::WIPE_SECONDS
(0.9 seconds). First palette at startup snaps; changes afterward animate. A later
palette queues behind an active wipe, replacing any older queued palette. No
continuous idle sampling/timer is added. GPU tint and D2D complementary clips use
the same front; CPU fallback also clips field fills and controls. Existing label
textures are reused, without an additional scene texture allocation.
Validation receipts: target/theme-swipe-{tests,check,preview,release}.log.
Owner appearance and physical wallpaper-switch verification remain pending.
Slice files changed: apps/awl/src/{main,hover_review_tests}.rs;
crates/core/src/theme.rs; crates/platform/src/background.rs;
crates/render/src/{lib,gpu,home,wipe}.rs; docs/{PROGRESS,DECISIONS,OWNER_VERIFICATION}.md.
No Git writes. Suggested commit: Refine clock and background apps; wipe wallpaper palettes around the UI.
Workspace tests: 149 passed, 46 native/owner tests ignored. Native synthetic GPU
export passed including byte-identical old/new endpoints; reviewed five-frame
image target/theme-wipe-preview.png contains only synthetic UI data. Subsequent
filter-only regression passed for Microsoft-prefixed helper names as well.
Native shader parity passed: 48 cases, 1,534,158 samples, zero sign mismatches,
maximum physical-pixel difference 0.000066412 (gate 0.25). Fresh offline release
in new target/theme-swipe-build passed. Format check passed.

## 2026-11-27 — soften wallpaper wipe front
Replaced the binary color seam with a smoothstep old/new color ramp. Feather
width is WIPE_FEATHER = 0.18 of half-perimeter, next to WIPE_SECONDS in
crates/core/src/theme.rs. Duration stays 0.9 seconds, with exact previous/next
colors at the endpoints. GPU border uses continuous interpolation; D2D controls
and CPU fallback use 24 complementary narrow color bands across the same ramp.
UI coverage stays opaque; this does not introduce a gray overlay or fade icons.
No new texture reserve or persistent idle work. Files changed this slice:
crates/core/src/theme.rs; crates/render/src/{gpu,wipe}.rs; these docs and
OWNER_VERIFICATION.md. Core palette/transition tests: 6 passed. Native synthetic
render: passed, including byte-identical first/last frames. Five-frame synthetic
preview reviewed: target/soft-wipe-preview.png. No desktop/wallpaper image saved.
Format passed. Release receipt: target/soft-wipe-release.log.
Suggested commit: Feather wallpaper palette wipe transitions.
Synthetic raster spot-check at mid-wipe: blue channel gradually 18,20,23,26,29 between previous 16 and next 31; all sampled alpha values remain 255.
Soft-wipe fresh offline release PASSED in target/soft-wipe-build. Physical owner appearance remains pending.

## 2026-11-27 — wallpaper reveal switching backend, picker deferred
Added an explicit helper/CLI API (--switch-wallpaper PATH --monitor INDEX) for a
future picker. Frozen old wallpaper is a transient click-through desktop child;
new wallpaper is revealed live inside a random rounded 3–6 sided shape over
1.2 seconds. Awl and the helper share native timestamps and shape coverage, so
border/control colors follow the reveal. Preparation precedes the supported
Wallpaper Engine switch command; Engine config plus capture readiness is bounded
by five seconds. Global single-switch lock, prepare/begin/cancel IPC, timeout and
native layer RAII cleanup are included. No automatic interception of changes made
in Wallpaper Engine's own browser; those retain the existing perimeter color wipe.
Windows-aware manifest is required for native layered-child fixtures. Bare test
executable initially failed; rerunning with Awl's production manifest passed.

Validation: workspace 154 passed / 49 ignored; native synthetic cover/window
cleanup and native reveal IPC passed with production manifest; CPU shape monotonic
coverage and GPU shared-mask/start/end checks passed; helper path regression and
workspace check passed. Read-only live capture probe returned supported=false
in this sandbox/session. End-to-end owner switching is NOT certified, no owner
wallpaper was changed and no wallpaper/desktop pixels were saved. Renderer
compatibility is limited by GDI wallpaper-only capture; a GPU capture backend may
be needed for unavailable renderers. Initial capture failure refuses the switch.
Full design, limitations, run commands and native manifest test command are in
docs/WALLPAPER_SWITCHING.md. Synthetic shape frames are target/shape-reveal-*.bgra.

Files changed this slice:
apps/awl/src/{main,wallpaper_switch,wallpaper_theme,hover_review_tests}.rs;
crates/core/src/{lib,wallpaper_reveal}.rs;
crates/platform/src/{lib,wallpaper,wallpaper_switch}.rs;
crates/render/src/{lib,gpu,wipe}.rs;
docs/{WALLPAPER_SWITCHING,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Git stayed read-only. Suggested commit: Add controlled wallpaper switching with shared rounded-shape reveals.
Final receipt: fresh offline release and latest-source confirmation passed (target/reveal-release-confirm.log); format passed. Native manifest fixtures rerun passed; capture compatibility remains unverified in the owner session.

## 2026-11-27 — repair wallpaper capture failure
Owner's installed project.json path is valid; command reached the capture stage.
Found and fixed a real full-frame GDI bug: the destination bitmap used requested
sizes, but StretchBlt still painted only 128x128. Native 320x240 regression now
checks center and far-corner pixels and passes.
Added bounded Windows Graphics Capture/D3D11 readback, preferred for explicit
wallpaper transitions with GDI fallback. Capture targets an allowed wallpaper
process; an isolated desktop-host fallback rejects visible non-wallpaper children.
No monitor/composed-desktop capture. Parent/owner traversal now recognizes the
actual desktop host rather than relying only on GA_ROOT. Native errors identify
missing source, incomplete coverage, GPU API stage and GDI empty pixels. The
preparation log names the successful backend.
GPU-only wallpaper readiness no longer depends on the old GDI pixel probe:
selected-project config, a matching live renderer HWND, and 500 ms minimum load
time are used. This remains a documented readiness heuristic, not a fresh-frame
or renderer-ready guarantee. Initial capture still precedes any switch command.

Validation: workspace 154 passed, 52 ignored; native GDI full-frame regression
passed; native GPU cropped readback/row-pitch test passed. Actual own-window GPU
capture was DENIED in this sandbox with 0x80070005 at
GraphicsCaptureSession::IsSupported (capability/access denial), both with and
without production manifest. This is NOT a native capture pass or verified owner
wallpaper switch. No sandbox escalation or capture of desktop/apps was attempted.
New offline release target: target/wallpaper-capture-fix-build.
Docs now give Command Prompt commands, including the owner's exact project path.
Receipts: target/capture-fix-{check,workspace,gdi-tests,gpu-tests,native-manifest,release}.log.
Files changed: apps/awl/src/wallpaper_switch.rs; crates/platform/Cargo.toml;
crates/platform/src/{lib,wallpaper,wallpaper_capture,wallpaper_switch}.rs;
docs/{WALLPAPER_SWITCHING,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Git read-only. Suggested commit: Repair full-frame wallpaper capture and add GPU capture fallback.
Capture repair final receipt: fresh offline release and latest-source confirmation PASSED; format PASSED. Owner GPU wallpaper capture and live switching remain pending.

## 2026-11-27 — prefer live frame, allow replay restart fallback
Owner decision: exact current live frame first; an animation restart is allowed
only when exact capture is unavailable. The backend retains the GPU/GDI exact
capture attempts, then loads the CURRENT selected project into an offscreen,
uniquely named Wallpaper Engine playInWindow instance. It captures the rendered
copy (not the preview image), closes that copy, and only then sends the actual
new-wallpaper desktop command. Replay can differ in pose/time and can briefly
restart audio. Application-type projects are rejected. No picker is added.
Commands and cleanup are scoped to the unique popup name and never include a
monitor selection for replay open/close. Normal errors use RAII cleanup. After
capture, a hidden helper owner also bounds the remaining popup lifetime; binding
is delayed until after capture so a hidden owner cannot affect capture eligibility.
A forced crash during initial warm-up may still leave an offscreen replay; this
is documented rather than claiming universal crash recovery.

Validation: workspace 157 passed / 53 ignored; command/project policy tests passed;
native synthetic owner/popup lifetime test passed; workspace check and format
passed. Actual Wallpaper Engine offscreen rendering/capture remains an owner
check: this sandbox previously denied Windows capture and does not supply a
same-session running wallpaper host. No owner wallpaper was changed by these
checks. New release target: target/wallpaper-replay-build.
Receipts: target/replay-{check,tests,workspace-final,lifetime-native,release,release-confirm}.log.
Files changed: apps/awl/src/{main,wallpaper_switch,wallpaper_replay}.rs;
crates/platform/src/{wallpaper,wallpaper_capture,wallpaper_switch}.rs;
docs/{WALLPAPER_SWITCHING,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Git stayed read-only. Suggested commit: Preserve live wallpaper frames with a scoped replay fallback.
Replay fallback final receipt: fresh offline release and latest-source confirmation PASSED; format PASSED. Native Wallpaper Engine replay capture remains pending owner verification.

## 2026-11-27 — fix invisible/stuttering wallpaper reveal and border hold
Owner confirmed replay capture succeeded, but the desktop snapped and the border
vanished. Log showed 18 frames with max_frame_us=115081. Found that the cover was
raised only before replacement wallpaper creation, and both helper raster work
and 24 repeated D2D control paints were too expensive.

Cover ordering is now maintained above new wallpaper children, below Explorer
icons where present, with no-op reorder suppression. Loading rechecks the current
desktop host and reattaches/recreates the frozen cover if necessary. A visible /
front check is logged and enforced before reveal start. Border reveal is held
from before capture/replay preparation through transition, then normal auto-hide
resumes. Preparation crash expiry is extended to 20 seconds.

CPU masking uses conservative scanline spans and samples only the rounded edge;
regression verifies byte-identical raster output. GPU control planes are rendered
once per content revision and blended spatially in the shader; progress no longer
invalidates labels. Temporary old label planes are reused and released on the next
settled scene update; scene texture accounting includes active old planes. CPU
fallback retains clipped control drawing. Settled allocation design is unchanged.

Validation: workspace 158 passed / 55 ignored; native synthetic replacement-child
ordering passed; native GPU label texture reuse/release passed; synthetic shape
and palette endpoint/shared-mask checks passed; format and workspace check passed.
At 1600x900, release raster benchmark (30 frames) median=4260us, max=20523us.
This excludes layered-window upload and is not an owner desktop FPS certification.
Actual Wallpaper Engine composition and restored border appearance need owner
verification. Begin with a different settled wallpaper to see contrast against Sea.
Receipts: target/reveal-smooth-{check,workspace,raster,zorder,cache-final,
render-final,timing,release,release-confirm}.log.
Files: apps/awl/src/{main,wallpaper_switch}.rs; crates/core/src/wallpaper_reveal.rs;
crates/platform/src/{wallpaper,wallpaper_switch}.rs; crates/render/src/{lib,gpu}.rs;
docs/{WALLPAPER_SWITCHING,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
No Git writes. Suggested commit: Keep wallpaper reveals visible and move transition blending into the GPU.
Reveal visibility/smoothness final receipt: fresh offline release and latest-source confirmation PASSED; format PASSED. Actual owner desktop composition remains pending.

2026-11-27 — Right-edge controls and compact left bar: added centered physical-edge
activation, animated volume/brightness sliders and numeric knob labels while held.
Wallpaper reveal reduced to 900 ms. Left artwork and HH/MM/am-pm reduced; weekday
and date preserved. Workspace 159 passed / 56 ignored; format/check/offline release
passed. Native read-only volume found; brightness access denied in sandbox. UI
synthetic montage reviewed; real hardware setters remain owner verification.
Details, changed files, build/run commands: docs/QUICK_CONTROLS.md. No Git writes.

2026-11-27 — Owner requested clearer knobs, hover tint/growth and smaller date
number only. Added finite 120-ms knob emphasis (hover radius +1 DIP, drag +2 DIP),
near-white thumb over darker bar and date font 17 DIP. Other clock text unchanged.
Validation receipts: target/knob-{tests,motion,preview,release}.log.

2026-11-27 — Fixed residual closed right-edge section blend contribution by
retracting its shared CPU/GPU bounds beyond the blend support. Edge activation
now shares the visible section's full vertical span. Date number alone 15 DIP.
Regression checks sample the closed border against the section-free field and
exercise both ends of the new activation span. Receipts: target/quick-edge-*.log.
Right-edge repair validation: workspace 161 passed / 58 ignored, format and offline release passed. Closed-border/full-span regression passed. Desktop appearance remains owner verification.

2026-11-27 — Left-shell visual refinement: shared 80% geometry/art/text/input
scale, filled Wi-Fi fan, upright battery and 90% border tint. Requested Windows
11 transient acrylic on existing region-clipped overlay; rebind after recovery.
Actual visible blur depends on Windows compositor/policy and is not certified
from API success. The fallback is the same 90% tint. Clock remains hidden below
560 actual DIP. No new HWNDs, dependencies or idle polling. Receipts:
target/compact-glass-{check,layout,tests,preview,format,release}.log.
Compact glass: 162 workspace tests passed, format passed, native synthetic glyph preview exported and privacy-reviewed. Existing running executable was locked; fresh offline build uses target/compact-glass-build. Visible compositor blur remains owner verification.
Compact glass fresh offline release PASSED (target/compact-glass-build, 1m58s). Native compositor blur remains owner visual verification; synthetic previews verify icon paint/scale only.

2026-11-27 — Owner reported whole desktop/application content filled white after
native acrylic change. Removed native backdrop activation on startup/recovery;
Overlay::new explicitly uses DWMSBT_NONE. Prior assumption that window region
would constrain the backdrop was incorrect. Keep 90% translucent paint and compact
controls; true blur disabled. Native regression queries initial/replacement HWNDs.
Receipts: target/glass-center-{native,tests,format,release}.log.
White-center repair validation: workspace 162 passed / 59 ignored; native initial/replacement backdrop regression passed; format passed. Desktop center visibility remains owner confirmation. Native blur is disabled; 90% translucent border tint remains.
White-center repair: fresh offline release PASSED. Use target/glass-center-fix-build; close the faulty compact-glass-build instance first.

2026-11-27 — Left rail 58.5 -> 46.8 DIP, preserving control sizes. Logo 25%
larger with matching hit box; click vibration 180 ms, +/-1.6 logical DIP, no idle
work after settle. Exact config boundary assertion updated to requested width.
Owner approved masked-blur prototype: hidden structural test passed (native
upper/lower targets coexist on one overlay; center excluded; system backdrop NONE).
Prototype remains cfg(test) only; actual blur is NOT enabled in owner build.
Visible generated checker test and remaining gates: MASKED_BLUR_PROPOSAL.md.
Receipts: target/narrow-logo-*.log, target/masked-blur-prototype.log.
Narrow rail/logo validation: 163 workspace tests passed / 60 ignored, latest four-DPI logo/hit/motion check passed, native hidden blur feasibility passed, synthetic preview reviewed, format passed, fresh offline release and latest-source confirmation passed. Current owner executable: target/narrow-left-build/release/Awl-Rust-Dev.exe. Product blur remains disabled pending visual/lifecycle gates.

2026-11-27 — Owner rejected host backdrop after visual test: no visible blur.
STOPPED that approach. Inactive-window fallback is a hypothesis only. New owner-
authorized wallpaper-only prototype uses existing Windows features; all former
composition features remain dev-only. Acceptance and frozen gates recorded in
WALLPAPER_BLUR_PROTOTYPE.md before implementation/measurement.

2026-11-27 — Wallpaper-only prototype STOPPED at frozen disabled-feature legacy
image gate. bottom-attached-96 matched; bottom-pushed-120 CPU export differed
from target/hover-final-legacy-eight (both 1200x675, 3,240,000 bytes). Six remaining
cases not run. Cause unconfirmed. No assertion/threshold changes, workarounds or
further diagnosis. Workspace 165 passed / 63 ignored, format passed; native 20/20
injected recoveries, marked 10s idle 0/0, one texture update = one redraw passed.
Fresh offline release built in target/wallpaper-still-blur-build, NOT accepted.
Default profile remains feature-off. Full evidence, memory, changed files and
inspection-only run command: WALLPAPER_BLUR_PROTOTYPE.md.

2026-11-27 — Bounded legacy investigation COMPLETE. Cause was omitted window
fixture in the prior comparison command, not a blur-disabled rendering change.
Diff: 11,364 pixels in bottom region (221,639)-(857,664), max BGRA 45/37/24/255.
Both retained pre-blur and current compiled-disabled binaries exactly reproduce
baseline when the frozen window input is supplied. Fresh offline build in
legacy-disabled-investigation-build passes CPU 8/8 and GPU 8/8; extra pre-blur CPU
control 8/8. Baselines/thresholds untouched. Only runner/docs changed. Stop here;
stronger blur and the owner's amended prototype requirements are next stage.

2026-11-27 - Bottom app search IN PROGRESS / STOPPED at workspace gate. Owner
placed wallpaper-blur amendments on hold. Implemented existing-field bottom
panel, installed AppsFolder worker, native text input and Windows tap/chord
routing. Targeted core 4/4; format passes. Workspace first binary suite 18 passed,
1 failed, 15 ignored: unchanged shell_geometry.rs:190 assertion, bottom reveal
unexpectedly covers right-edge sample (edge=2/open=true/sample=1). No assertion
or threshold changes. Native/preview/legacy/release gates NOT run after failure;
no new owner build. See APP_SEARCH.md for reproduction, files and pending checks.

2026-11-27 - App-search narrow repair attempted, NOT accepted. Geometry rerun
1 passed/3 failed: original edge test and pair matrix reject duplicate lifecycle
IDs on split window pieces; exact span test detects left boundary90.8 vs60 at
640x300. STOP under project gate rule; no safety rewrite, remaining gates,
preview or release. Owner approved bounded first-chord forwarding; recorded for
next repair. App-search source is not an owner-ready build. See APP_SEARCH.md.

2026-11-27 - Narrow app-search geometry repair COMPLETE for this checkpoint.
Unique tuple order keys for split windows; centered640x300 span[60,580], equal
60-DIP insets; all assertions unchanged. Geometry4/4; workspace171 pass/65ignored;
format pass; native unarmed hook3cycles, stable search surfaces/0rebuilds/0empty
commits,10s static idle0presents/0commits; synthetic preview privacy reviewed.
Fresh offline release target/app-search-repair2-build passes CPU8/GPU8 byte identity
plus8 pre-blur CPU controls. No baseline/threshold/Cargo feature changes; Git
read-only. Mask-key proposal only, not implemented; broader keyboard safety and
300ms/taskbar dwell remain pending. Stop/report. APP_SEARCH_REPAIR_REPORT.md.

2026-11-27 - App-search visual fix COMPLETE for authorized slice. Extract icons
from original AppsFolder shell item before identifier fallbacks; native64/64
original-item icons, no personal exports. Input focus colors/outline, readable
placeholder and steady clipped caret;95% border in normal config. Workspace171
pass/66ignored, format pass; native stable surfaces/0rebuilds/0empty commits,
10s idle0/0; reviewed synthetic preview; fresh offline app-search-visual-build;
CPU8/GPU8 byte-identical plus8 pre-blur CPU controls. Stop/report. No new Cargo
feature/dependency/assertion/baseline changes; no Git writes. Pending keyboard
hardening/dwell is unchanged. Evidence/run command: APP_SEARCH_VISUAL_FIX.md.

2026-11-27 - Search favorites/hidden/hover slice COMPLETE for owner verification.
Borderless focus fill/caret; taller rows; max36 chars thenellipsis; animated
stretching selection; independent heart/eye clicks; favorite-first results;
hidden apps removed from normal search; approved Hidden apps view restores.
Favorite/hidden stable identities persisted in Awl-Rust-Dev local preferences,
no query history; replacement/save-failure rollback tested. Workspace175pass,
66ignored; format/native motion/10s idle0/0/synthetic privacy review pass; fresh
offline search-favorites-build; CPU8/GPU8 byte identity plus8 pre-blur CPU controls.
No assertion/threshold/baseline/dependency/feature changes, Git read-only.
Stop/report. APP_SEARCH_FAVORITES.md. Prior keyboard/dwell safety remains pending.

2026-11-27 - Opaque border/search polish COMPLETE for owner verification.
Full border opacity1.0, subtle18% hover blend; smooth favorite/eye state, pulse,
fading noninteractive departing rows and remaining-row reflow. Local app
subtitles under raised names; blank metadata leaves title centered. Bounded
read-only Start-menu fallback improves useful descriptions0/183→77/183; no
names/text exported. Workspace177pass/67ignored; format/native animation/stable
surfaces/10s idle0/0/synthetic privacy preview pass. Fresh offline
search-polish-build passes CPU8/GPU8 byte identity plus8 pre-blur CPU controls.
No baseline/assertion/dependency/feature changes; Git read-only. Stop/report.
Evidence/limits/command/hash: APP_SEARCH_POLISH.md. Older keyboard/dwell work
remains pending, not certified by this visual slice.

2026-11-28 - Search focus/opening-source slice COMPLETE for owner verification.
Both origins request focus; bottom-edge sessions close on pointer exit; Win
sessions remain until explicit dismissal/existing focus-loss. Edge contact cannot
replace an open session on another monitor. Shared global physical retention and
activation bounds avoid fractional-DPI instant close. Native activation enabled
only during search; one deferred focus attempt, generic click hint on refusal;
owned pointer capture released on close. Workspace178pass/68ignored, format,
native focus/text/cleanup, native motion/stable IDs/10s idle0/0 all pass. New
offline search-entry-build and CPU8/GPU8/pre-blur CPU8 byte identity pass.
Physical owner checks remain NOT RUN; no hook rewrite or dwell changes.
Report/build hash/command/file list: APP_SEARCH_ENTRY.md. Stop/report. Git read-only.

2026-11-28 - Search scroll/favorite order/downward drop IN PROGRESS; STOP at
first core gate. Working changes bottom-align filtered rows and use finite
landing overshoot; native wheel route and insertion-order preference storage
also drafted. Existing ghost-hit assertion fails: surviving row moves over
departing decoration during fade (Some(0), expected None). 7 pass/1 fail.
No assertion/baseline changes. Stop; full gates and new release NOT RUN.
Propose staged fade then drop; APP_SEARCH_SCROLL.md. Prior search-entry build
remains the last validated release. Git read-only.

2026-11-28 - Owner amended search removal to rapid side exit then drop; resize
section to content. Draft80ms exit/110ms drop, hold survivors/height during exit,
shared animated view/depth/reserve/retention. First amended core gate10pass/1fail;
all eight existing tests now pass. New exact dt0 reversal assertion fails by
~0.000061px due to back-ease polynomial rounding. STOP; propose preserve value
without recomputing for dt<=0. Assertion unchanged. No later gates/release run.
APP_SEARCH_SCROLL.md records evidence and unfinished files. Git read-only.

2026-11-28 - Authorized zero-time repair COMPLETE; combined scroll/order/side-exit/
content-fit slice ready for owner verification. Preserve RowEase position when
dt<=0, unchanged exact-equality assertion passes.80ms side exit then110ms finite
drop/bounce; animated bounds shared with section depth/reserve/retention. Wheel
scrolling, partial deltas and saved favorite order/refavorite append tested.
Core11pass; workspace182pass/69ignored; format/native focus+capture/native fit
sequence/stable IDs/zero rebuilds+empty commits/10s idle0/0 pass. Generated-only
six-frame preview privacy-reviewed. Fresh offline search-fit-build; CPU8/GPU8 and
pre-blur CPU8 byte identity pass, receipt matches release hash. Physical owner
checks remain open. No baselines/assertions/features/dependencies or Git writes.
Stop/report. APP_SEARCH_SCROLL.md contains command/hash/files/limits.

2026-11-28 - Reference search landing/resize tuning COMPLETE for owner comparison.
Reviewed provided42-frame30fps clip;60ms side exit then150ms finite normalized
damped row/panel-top response with overshoot/rebound/exact settle. Input anchored;
live-row clipping guarded; exact dt0 position preserved. Core12/workspace183pass
69ignored; format/native fit+motion/stable IDs/no rebuilds or empty commits/10s
idle0/0/native focus+cleanup pass. Privacy-reviewed generated-only preview.
Fresh offline search-reference-build passes CPU8/GPU8/pre-blur CPU8 byte identity;
receipt hash verified. Assertions/baselines unchanged. Git read-only. Stop/report
for visual owner judgment. APP_SEARCH_REFERENCE.md includes files/build/command.

2026-11-28 - Search reopen-focus repair COMPLETE for owner verification. Explicit
foreground/local focus acquisition, apply style cache changes, clear local focus
on close; always one deferred per-session verification, native activation/focus
notifications and generation-tagged stale-event rejection. New native no-retained-
focus4-scenario/8-open regression passes. Original focus/text/capture and unarmed
hook teardown3cycles pass. Workspace183pass/70ignored, format, native motion/fit/
stable IDs/zero rebuilds+empty commits/10s idle0/0 pass. New offline
search-refocus-build and CPU8/GPU8/pre-blur CPU8 byte identity pass, hash verified.
Owner physical Win/edge across apps remains open; no foreground policy bypass.
All assertions/baselines unchanged; no features/dependencies or Git writes.
Stop/report. APP_SEARCH_REFOCUS.md includes command/hash/files/limits.

2026-11-28 - Custom descriptions/default-list slice IN PROGRESS; STOP at native
focus gate. Working JSON description database and query-only size policy in place.
Core13/workspace188pass70ignored, format, native generated subtitle/default-to-
filtered fixture and native motion/idle0/0 pass with stable IDs/no rebuilds+empty
commits. Original native focus test fails unchanged assertion at platform
app_search.rs:517 (Native focus refused on dedicated fixture). Exact cause unknown;
focus logic unchanged this slice. No retry, new release or legacy run. Owner
verification build remains search-refocus-build (does not include new features).
APP_SEARCH_DESCRIPTIONS.md records changes, editable database format and STOP.
No Git/dependency/feature/baseline changes.

## Search continuation — 2026-11-28, STOP at workspace compilation

Both owner-run focus PASS results already recorded, not rerun. Before amendments:
NEW offline search-handoff-build PASS2m50s, CPU8/GPU8/pre-blur CPU8 byte identity
PASS, generated native fit preview PASS (stable IDs, zero rebuilds/empty commits,
six frames privacy-reviewed). Owner then said continue after safety audit.
Drafted bounded callback/native subsequent keys, 300 ms one-shot centered dwell,
tracked edge blockers, recovery hook removal/reinstall, shutdown/panic unhooking.
Current core15 PASS, blocker1 PASS, format PASS. Workspace FAILS TO COMPILE:
E0277 at main.rs:2532, boxed resume_input error cannot convert to Windows Error
required by event-loop closure. This error was introduced here. STOP: no repair,
retry or later measurements. Native unarmed lifecycle/quit/shutdown and amended
release/legacy/idle NOT RUN; slice NOT DONE. No new crates/features/HWNDs, settings
changes, weakened thresholds or Git writes. Current details/commands: HANDOFF.md.

## Search keyboard/dwell completion — 2026-11-28, ready for owner checks

Owner clarified compilation is not an acceptance gate. Fixed the boundary error
with the constant message "Search input restart failed". Callback uses only
Win classification flags, fixed first-chord forwarding and payload-free control
state; no low-level key history, mutex queue, query logging or filesystem work.
Ordinary keys and subsequent chord keys pass natively. Native foreground input
handles search text; Escape immediately releases input. Centered 300 ms dwell
uses one-shot wakes, continuous-contact epochs and tracked edge ownership with
D075's collapsed-taskbar exception. Quit, shutdown, recovery and error/panic
paths remove interception; normal quit does so before exit work/HWND destruction.

PASS: workspace191/0failed/72ignored; format; three unarmed and three armed hook
cycles (no hardware keys generated); four unarmed native quit/shutdown/emergency/
Escape scenarios; native stable surfaces/no rebuilds/empty commits and marked
10s idle0/0. NEW offline release target/search-hook-final-build,2m10s, passes
CPU8/GPU8/pre-blur CPU8 byte identity. All14 generated motion frames reviewed for
privacy. No UI design change. Last validated pre-hook search-handoff-build and
its exact command/hash preserved. No new crates/features/HWNDs, OS changes,
threshold relaxation, real power/launch actions or Git writes. Both owner-run
focus PASS results remain recorded and were not rerun.

Physical Win/Start/chords, real outside click/typing/launch/taskbar and real
foreground permissions remain owner checks. Lifecycle checks do not certify
hardware routing, full renderer recovery with active search, end-to-end leak
freedom or clock-aware full-shell ETW idle. Stop at this authorized slice; blur
and unrelated features remain on hold. APP_SEARCH.md contains exact receipts.

## Frosted sections and screen-snapshot frost — 2026-12-02

- Sections inside the border (dock pill, category pills, power circles, search box, drawer inner panel) are frosted at a higher tint (0.8) than the border (0.6).
- The frost source is now a one-shot screen snapshot, with Awl excluded from capture. It is retaken only on window changes (open, close, move, minimize, focus) or a wallpaper change, debounced by 300 ms, and never while the border is hidden. `source = "wallpaper"` in config/awl.toml switches back.
- All frozen gates pass (WALLPAPER_BLUR_PROTOTYPE.md). Owner look acceptance is open.
- Release SHA-256 7A8A17529AF6BB7F0226C00190B2EF99C238F782C6EF07E55BC60BC5D7E1D442.

## Drawer redesign (in-between mock-up + settings gear) — 2026-12-02

- The drawer now follows the owner-approved in-between mock-up: section headings, quick state tiles with an arrow on Settings-only tiles, and a Settings list (Displays, Personalization, Windows Update, All settings).
- A gear button at the bottom left opens Windows Settings.
- The attached strip shows percentages.
- All frozen gates pass (RIGHT_SYSTEM_PANEL.md). Owner look check is open.
- Release SHA-256 268984783B6487B03126173F60988E64EC78686C888E35061D34D83D79C6A0B1.

## Snapshot on reveal + gear at the bottom right — 2026-12-02

- Opening a panel or section (edge reveal, drawer, strip, app search) now retakes the frost snapshot once if windows changed since the last such capture. This fixes frost that showed the wallpaper inside a maximized app.
- A failed capture keeps the previous snapshot instead of falling back to the wallpaper.
- The drawer's gear moved to the bottom right.
- All frozen gates pass. The owner check in a real fullscreen app is open.
- Release SHA-256 237559D94EEE8EDE1393460F9D3F26D3F4EF1D2DD12929D98AD6075E3E05A5F3.

## App search command mode — 2026-12-02

- Typing `>` in app search lists commands instead of apps: Calculator, Compressor, Converter, Wallpaper.
- Each command has an icon, a name and a description. Running a command is an empty stub for now.
- All frozen gates pass (APP_SEARCH_COMMANDS.md). The owner check is open.
- Release SHA-256 F0782EDDB60B41D96EC6A18F540E3874EF42F69D531BF52C5DD2388FBEBD1FA3.

## Wallpaper picker — 2026-12-02

- The Wallpaper command widens app search to both screen edges and shows a row of wallpapers. The middle card is selected, bigger and lifted.
- A "+" card opens an add sheet: pick an image or a Wallpaper Engine project.json, or paste a Workshop link.
- Picking applies it. Wallpaper Engine items must be subscribed. Local images close Engine's wallpaper on that monitor and set the Windows one.
- All frozen gates pass (WALLPAPER_PICKER.md). Real switching is owner-run.
- Release SHA-256 EBCED44E4A5275AC60EE3D6F0146A3BC26D13DE80BFA18E35504BC1A6B334420.

## Wallpaper picker repair — 2026-12-02

- Local → Wallpaper Engine now sends a plain Engine switch. Before, the helper gave up because a still Windows wallpaper has no Engine frame to freeze or replay.
- The picker panel is one third of the screen height. Cards scale to fit, and the add sheet is a single compact row.
- Gates pass (WALLPAPER_PICKER.md "Repair result"). One gate defect is reported: the 2160 DIP height is capped at 440.
- Release SHA-256 AF1041809DE193E9CF819D87C0AA65EFE9DBE14931FDC9C610E74B16A7A27E8D.

## Wallpaper picker: both-side add, names, switch on selection — 2026-12-02

- A second "+" card appears at the start once the wallpapers fill the screen width.
- The middle wallpaper is applied when the row comes to rest (the 0.22 s settle ease is the debounce), so there's no need for Enter. Search stays open. A failed apply isn't retried until the row moves to a different wallpaper.
- Desktop applies run through a latest-wins worker queue.
- Custom names: click the name or press F2. They are saved with the list, together with the last applied wallpaper.
- All gates pass (WALLPAPER_PICKER.md, "Result: add on both sides…"). Release SHA-256 BE1AE9039BB2CB2869D28F553F46ABC979D561F40AC41DE04110C3AE6FB13F08.

## Picker stays open on a local switch — 2026-12-02

- While the picker is open, a focus loss to the desktop or to Wallpaper Engine no longer closes search; search takes the keyboard back.
- The local switch locks foreground changes while it runs.
- Gates pass. This is not verified on the real desktop yet. Release SHA-256 8ACA4B98F87F835A6ED6242A7094985FDA68DE8B0A9735F53057012E1F1D1DEF.

## Wallpaper switch overlay — 2026-12-02

- Every picker switch (local ↔ Engine, either way) now dims the whole desktop and grows a rounded triangle, square or pentagon from the screen centre, with the new wallpaper inside it. The border recolours as the shape reaches it.
- Local images are drawn by the switch helper and set as the Windows wallpaper under the full cover.
- While Engine runs without a wallpaper on a monitor, the border palette now comes from the Windows wallpaper.
- Gates pass (WALLPAPER_SWITCHING.md "Result: 2026-12-02"). Real switching is owner-run. Release SHA-256 2AE72E99E231298A00FE48F4C23255F50CF962914109F6CE777A350644BFF70C.

## Overlay fix: animation never ran, green border — 2026-12-02

- Root cause: the Windows wallpaper service was created in-process, which fails ("Class not registered"). The helper therefore always switched plainly (no animation), and the palette read a stale legacy wallpaper path (always the same green).
- Both readers now use the out-of-process service, matching the setter.
- The local target decodes in parallel, and the helper logs stage timings.
- Gates pass. Release SHA-256 E45D92A521500EE18A68D19AB0D9C489E0D66B9134F63A8A6B30DE1BF35E38F2.

## Overlay fix: cover invisible over a still wallpaper — 2026-12-02

- Cause: the still cover was a layered child of Progman, which has WS_EX_NOREDIRECTIONBITMAP, so it was never composed. Only the border showed the shape.
- Fix: host it in Progman's visible WorkerW child (the wallpaper layer, below the icons).
- Reproduction fails before and passes after; all gates pass. Real visibility is owner-run. Release SHA-256 8BBA69CCE144F9A10FF2DD9A20B2DADB251AC191B74F634BBEBF38D4ACB85A3D.

## Overlay fix attempt 2: one top-level overlay — 2026-12-02

- Attempt 1 (WorkerW host) did not show on screen; the owner's logs confirm the cover was drawn but not seen.
- The switch overlay is now one top-level layered window over the monitor, directly above the desktop and below apps. It shows the dimmed old wallpaper with the new one inside the shape, and is removed at the end.
- All gates pass. Real visibility is owner-run. Release SHA-256 906C8A0C23DBF52E14CAE293701A1C421B3AC085CE48818D3F5CC17BDBBED10A.

## Switch fixes: rotated photos and border colour during the reveal — 2026-12-02

- Rotated photos (EXIF orientation) are now drawn the way Windows shows them, in the overlay and in the frost blur. Before, they were drawn sideways and zoomed, so the real wallpaper "jumped" at the end.
- During a local switch, the frosted border's backdrop now changes with the shape (old outside, new inside), so the border darkens or lightens progressively instead of snapping at the end.
- Both reproductions failed first and now pass; all gates pass. Real switches are owner-run. Release SHA-256 FA94AF4BBA6AD1FC74FF0839D70B6CD1A0AAEC64852FC5BEF714B72C5D41DC4D.

## Switch fixes: missed switches and a faster reveal — 2026-12-02

- Switches that seemed not to apply were stalling for 4–24 s. The previous slice's photo rotation decoded rotated JPEGs again for every strip (12–16 s per frame). They are now decoded once into memory (about 80 ms).
- The reveal now takes 600 ms instead of 900 ms (owner request).
- Reproduction fails first, then passes; all gates pass. Real switching is owner-run. Release SHA-256 DC5F8057303057D781F54682DA0D5F5C24C2CDAA0053322227572C628F235832.
