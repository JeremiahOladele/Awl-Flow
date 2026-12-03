# Awl decisions

2026-12-03 1.0.0 first public release (AWL_100.md):
- Owner: one fresh commit on GitHub (the history holds 2.8 GB of November traces GitHub refuses, and a private address); the full history stays in the local branch `history-0.8.0`. Public repository JeremiahOladele/Awl-Flow, so the updater can read releases without a login.
- Clean-up (owner): target/ (43 GB), apps/awl/target, and the November .etl traces and their .pdb dumps (3 GB). The project went from about 47 GB to 0.7 GB.
- The Windows user name in old evidence paths was replaced with USER in the tracked text files (2,968 places in 744 files), so the public tree carries no personal data. Paths only, no values.
- Installer: our own Awl-Flow-Setup.exe (new crate apps/setup, existing `windows` crate only, owner-approved) instead of an outside installer tool. Install folder %LOCALAPPDATA%\Awl-Flow\app (per user, no admin), Start menu shortcut, Settings → Apps entry, optional Run value. Settings stay on uninstall.
- Updates: WinHTTP to the GitHub API's latest release. Only the asset `Awl-Flow-Setup-<version>.exe` from this repository's download URL is accepted, and GitHub's SHA-256 digest is checked when present. The network work runs on a worker thread that wakes the overlay once per status (no polling).
- The sign-in prompt is a standard Windows task dialog (owner-approved), shown from a worker thread. It appears only when Awl was started by the Run value (`--autostart`). There is one check, plus one retry after 2 minutes if the network wasn't ready.
- The design said the package identity would use the unsigned-package publisher (`CN=Awl-Flow, OID.2.25.311729368913984317654407730594956997722=1`) so no certificate is needed. Windows refuses that publisher in the exe's side-by-side manifest ("The msix publisher must be valid"; tried with and without the space). Microsoft also documents unsigned packages for testing only, needing admin for executable content. The publisher stays `CN=Awl-Flow`. Notification access therefore works only with Developer Mode on until the owner buys a code-signing certificate; setup says so and everything else works.

2026-12-03 0.8.0 the name "Awl Flow" (AWL_FLOW_RENAME.md):
- Owner: "Accepted. build under the name "Awl Flow"". Awl is the family; the WPF original is Awl Classic (untouched); this Rust edition is Awl Flow. Versions continue (0.8.0); 1.0.0 is kept for the first public release.
- Renamed what people or Windows see: Awl-Flow.exe, the data folder Awl-Flow, the package identity Awl.Flow (display name "Awl Flow"), the window title, the logo detail and the auto-start value. Kept internal names (crate names, window class, kernel objects, repository folder) to avoid risk for no visible gain.
- Settings carry over once from the old folder by copying missing files; the old folder is never changed, so 0.7.0 still works. The old auto-start value is removed whenever the new switch is flipped, so two builds never start at sign-in; nothing changes at startup.
- The identity changes, so the owner registers it again (Windows asks for notification access again). Unregister-Identity.ps1 takes -Name Awl.Rust.Dev for the old one.

2026-12-03 0.7.0 (AWL_070.md), owner request before the first release:
- Awl Runner runs slower with Chrome-like speed levels: score = distance/20, speed 200 DIP/s +20 every 100 points up to 440 (was 330 rising continuously to 780). Reason: owner, "the game moves way slower".
- The jump and level-up sounds are synthesized in memory and played with PlaySound (winmm, already in the `windows` crate's Win32_Media_Audio; no new dependency or feature). Tests never play sound.
- The Calculator is a fourth view of the search section (like Config and the wallpaper picker); the search box holds the sum. Square root binds below x² and powers (√9² = √81); a missing ")" is added at the end; a number or bracket after another multiplies.
- "Coming soon" tags Compressor, Converter, Quick Browse and Update Awl; Update's description no longer says it (the tag does). The capture review's Compressor/Converter buttons are too narrow for a tag; they say "… is coming soon" when clicked.
- Auto start writes one value under HKCU\Software\Microsoft\Windows\CurrentVersion\Run named after the running exe, with its --config and --log made absolute. The switch reads the registry each time Config opens. Owner-run only; tests use a memory store.
- Naming: not decided; nothing renamed. Advice given in the 0.7.0 report.

2026-12-03 0.6.0 Awl Runner, report in the corner, move cursor (AWL_RUNNER.md):
- Owner (asked before building): the report sits in the top-right corner joined to the top and right borders and drags like other sections; the game is original (an Awl mascot, rocks and drifting shapes, "Awl Runner"), not a copy of Chrome's dinosaur game; Space, Up and Down belong to the game only while its screen is open in the open drawer's Notifications tab.
- The report's home section reaches 40 DIP past the right edge and above the top so the field joins it to both borders; dragged away it is a free section of its own bounds. Same dead zone (6 DIP) and snap (48 DIP) as other drags. Reason: one corner shape, consistent dragging.
- A click on the report is now press+release (it expands on release), so a press can start a drag. Pause and Stop still act on press.
- Keys go through the existing low-level hook with one more gate (no new hook, no new dependency). Reason: no focus change for the overlay.
- The game is a pure core model with fixed 1/120 s steps and exact integration, drawn into the drawer's existing surface from the same layout the pointer hits; frames run only while a run is going.
- The move cursor answers WM_SETCURSOR in the existing overlay from the capture model's rule.

2026-12-03 0.5.1 bug fix (owner report: no bar, Esc crashed):
- The picking layer is added at the bottom and the player's video at the top of the overlay's visuals (`AddVisual` with no reference: TRUE = bottom, FALSE = top). Reason: 0.5.0 had them reversed and the layer hid the bar.
- The Esc hotkey has its own id (0x415B). Reason: it shared the quit hotkey's id, so Esc quit Awl (since the Performance panel).

2026-12-03 0.5.0 Awl Capture attached to the border (AWL_CAPTURE_ATTACHED.md):
- Owner (asked before building): the capture bar, review panel and recording report are real sections of the border's one distance field ("Yes, real sections"); after a capture the desktop is live and the review stays until Done, close or Esc ("Desktop live"); recordings play inside the review with Media Foundation, with sound ("Yes, with sound").
- Bump fix: the closed topdash (Performance) pulls back past the blend like search, the drawer and quick controls already did, in proportion to how open it is. Reason: a depth-0 section still adds a fillet to the smooth union. A1 measures 0 difference.
- One runtime section `__awl_capture` is reserved on every monitor next to the topdash; closed it has depth 0 and is pulled back; active it is placed as a free section from the capture model's shape. Drawing and input read the same layout.
- Riding: when the topdash is open and the spans meet (widened by the blend radius), the section hangs from the topdash's current depth. On small screens the review's preview shrinks to stay above the bottom border (listed in A3, not asserted exact).
- The player runs on its own D3D11 device (video support, multithread-protected) and composes a swap chain over the preview inside the overlay. The Media Engine notify object is a hand-written COM vtable so `windows-core` does not become a direct dependency (AGENTS.md: ask before adding dependencies). The render crate gained only the `windows` features Win32_Media_MediaFoundation and Win32_System_Com.
- The player is ticked by the main loop only while playing (Media Engine frame-server mode advances with the ticks). Only an S_OK stream tick is a new frame (S_FALSE meant "no frame yet" and drew black: found by A7, fixed).
- 0.4.0 assertions changed by owner decision (commented "0.5.0 (owner)"): the pill is at the top right; a press outside the review no longer closes it; Play plays in the panel instead of opening the video player.

2026-12-03 Awl Capture step 2 (recording), released inside 0.4.0:
- Owner: "put both screenshot and record as 0.4.0, not separately". 0.4.0 was rebuilt with recording and replaces the step-1 build (exception to "raise the version for every release", by owner decision).
- Awl in the recording: frost snapshots pause and Awl's capture exclusion is lifted for the whole recording, then restored and snapshots resume. Reason: the owner wants Awl's frost in recordings; lifting per frame is not possible with Windows Graphics Capture. Cost: the frost holds still and Awl is visible to other capture apps while recording.
- The recording pill is a second temporary composition surface inside the same overlay HWND (no new window); its rectangle is added to the overlay's window region while recording so it takes clicks.
- Esc is not taken while recording (the rest of the desktop keeps working); Stop or Print Screen ends a recording.
- Encoding uses Media Foundation (H.264/AAC MP4) and WASAPI (microphone) through the existing `windows` crate; added features `Win32_Media_MediaFoundation` and `Win32_Security` only. No new dependency.
- Variable frame rate, at most 30 frames a second, written only when the screen changes (event-driven; no frames while idle).

2026-11-30 OWNER AMENDMENT: sparse spike plan/settings feasibility APPROVED WITH CHANGES. Current stop is after artifacts/commands/expected-output preparation (step4), not after runtime registration or UI work.

- Spike is ONLY Awl-Identity-Spike.exe, in the sibling C:/Users/USER/Desktop/Awl-Identity-Spike crate, physically outside the product workspace with its own [workspace]. Product Cargo.toml/Cargo.lock/dependencies stay unchanged. No spike reuse/patch/copy of the product executable.
- Before enabling Cargo features, list exact pinned windows0.62.2 feature names and ask. Nine direct and seven implied parent features are listed in IDENTITY_SPIKE_REVIEW.md; none enabled. The optional dependency has default-features=false and no API feature list; spike-api crate gate disabled. No Cargo build/metadata run, lockfile or binary yet. Source prepared and rustfmt-parsed only; Windows type/link/runtime checks deferred until feature approval.
- Review artifacts prepared: Rust source, Appx and embedded Win32 manifests with matching name/publisher/AwlIdentitySpike application ID, three generated PNG assets, owner-run build and ACL scripts, exact command blocks and expected output. uap3/rescap namespaces confirmed. SDK mt validation and MakeAppx /nv sanity pass, not installability proof. No registration, consent, certificates, trust, Developer Mode or elevation changes.
- Checkpoint1 must attempt inline Wi-Fi and Bluetooth with Windows.Devices.Radios permission request on explicit user action, confirmed actual StateChanged; explicit matching Settings fallback on rejected/denied/unknown/unconfirmed requests. Unpackaged support/consent is runtime-dependent, not promised by adding notification identity. No radio capability is added to the identity spike. Other configuration items may initially be clearly labeled Settings actions.
- HARD RULE: no automated test ever mutates any real device setting (radio, hotspot, airplane mode or otherwise). Fake backends for all action tests; real mutations owner-run only. Added to AGENTS.md.
- Panel/settings work can proceed independently of the pending spike in a later turn; Notifications remains access not enabled. Real feed still needs spike success and a later checkpoint. This supersedes the earlier blanket UI-waits-for-spike sequencing; no UI implementation in this artifact-only turn. Failed spike still stops/reports. All original frozen RIGHT_SYSTEM_PANEL.md gates remain unchanged.

Current review packet: IDENTITY_SPIKE_REVIEW.md and sibling crate README.md (same content). Owner feature approval/build is separate from owner approval/execution of registration/access commands. No new release. Product Cargo baseline hashes verified unchanged.


2026-11-30 OWNER DECISION: right-edge panel APPROVED WITH CONDITIONS (supersedes the earlier package/source question).

1. Only a SPARSE/package-with-external-location identity for Awl-Rust-Dev, including userNotificationListener. Standalone Win32 operation must remain complete without identity; real notifications opt-in. No renderer/HWND-count/data-folder/installer-scope change and no full MSIX installer.
2. SPIKE FIRST: current checkpoint is research and an exact identity-spike plan only, then STOP. A later throwaway test-only native tool must verify GetCurrentPackageFullName, RequestAccessAsync and a bounded count, with boolean/count-only output and no custom UI. No registration, certificate or trust changes before separate approval of exact owner-run commands. Owner executes registration. A failed spike stops work; no UI built on failure.
3. Notification contents only in bounded owned memory, never logged/persisted/transmitted; clear on panel close, revocation and easy off. NotificationChanged plus worker refresh, no polling/private database/scraping. Denied/revoked/unavailable shown truthfully.
4. After the spike prerequisite, implement drawer/two tabs/configurable three sidebar slots/system configuration FIRST, with Notifications showing access not enabled and feed off. Real feed is a later checkpoint, even if the test spike grants access.
5. Report each setting's inline native API or explicit matching ms-settings action and support/off/unknown/permission distinctions. Shortcuts cannot impersonate toggles. Persist only validated enum IDs, bounded reads; invalid data defaults to Wi-Fi/Bluetooth/Battery.
6. All RIGHT_SYSTEM_PANEL.md frozen acceptance remains: surfaces/allocation reporting, shared geometry/input/reveal, zero writes on horizontal/cancelled pulls, matrices, idle, legacy identity, new release target and exact CMD start line. Git read-only; print changed files and suggested commit.

Research outcome: Windows26300.9974/26H2, Developer Mode already enabled, non-elevated process, local RegisterSet supports ExternalLocation, SDK10.0.28000.0 present; proposed isolated test identity absent. No registration/trust/settings/notification access performed. Proposed certificate-free loose development registration and rollback, unresolved native UI-thread consent feasibility, count API limitation and spike stop gates are in NOTIFICATION_IDENTITY_SPIKE.md. Settings coverage: SYSTEM_CONFIGURATION_FEASIBILITY.md. Runtime spike NOT passed or attempted. Current stop is the owner's explicit research boundary, not a renewed request to approve sparse identity in principle.


2026-11-30 right-edge panel: source/API diagnosis and concrete review draft in RIGHT_SYSTEM_PANEL.md. No implementation/release yet. Real Windows notification access needs a package identity/capability plus user grant; ask owner under AGENTS.md architecture rule before changing distribution. Alternative Awl-only events must be an explicit scope choice. Native one-HWND panel, configurable three status slots and frozen gates are specified; no private notification inspection or device changes.

2026-11-30 portable discovery: use Windows app registration via a current-user Start-menu shortcut for the supplied Godot executable, preserving the existing AppsFolder source and exact launch identity. Do not broaden this request into recursive Downloads/drive indexing. The supplied path is an .exe-suffixed directory; selected its sole non-console GUI executable. Native target/presence/resolution checks pass without launch. Existing registrations/builds unchanged; running catalog refresh requires an Awl restart.

2026-11-30 staged application details: icon dwell opens the name only; entering the actual painted detail body starts the existing 180 ms ease to compact usage rings. The retention bridge never triggers expansion. Expansion remains until close/retarget to prevent pointer oscillation; 200 ms source dwell and 150 ms leave grace remain. Usage sampling stays off for name-only details. A tiny red header X shares CPU geometry with native hit testing and posts normal WM_CLOSE to the saved, revalidated HWND lifecycle; no forced termination and no close on the Awl logo or a non-running entry. Successful Pinned/Favorites selection collapses only that selected category, preserving its pagination state; failed activation leaves it open.

The close fixture initially selected its HWND before ShowWindow completed; the expected lifecycle rejection exposed a fixture startup race. Waiting for current_dock_window before exercising close fixes the precondition; stale/dead rejection and normal-exit assertions are unchanged. This is distinct from changing a gate threshold. Final222 workspace tests, native staged/usage/panel/lifecycle/idle andCPU8/GPU8 legacy gates pass; fresh release and owner-run normal-close checks are recorded in HANDOFF.md.

2026-11-29 animation checkpoint after three bounded attempts: relative50% gates
and correctness pass, but geometry-changing preparation remains47–87ms p95.
Report partial improvement, not full60Hz or solved stutter. Prepared bounds and
region reuse stay exact; single compositor pace passes isolated16.6ms check.
219 workspace tests, native panel/B4/idle and CPU8/GPU8 identity pass. Adaptive
traversal proposal requires a new owner-authorized checkpoint; none started.
Final record and commands: ANIMATION_REPAIR.md and HANDOFF.md.

2026-11-29 animation repair: reuse per-monitor contour cache; omit unused CPU text
masks only for GPU native-input preparation. Preserve full CPU rendering masks.
Attempt1 failed the targeted search performance bound; continue within three fixes.
Attempt2 keeps exact math/region coverage while reducing redundant hypot, smooth-min
and hash/sort work. Frozen bounds remain unchanged; no asynchronous stale input or
invisible superset is introduced. ANIMATION_REPAIR.md.

2026-11-29 crash diagnosis: runtime search/quick reveal offsets can move attached
section bounds outside the monitor. The label extraction rectangle was cropped,
but its field remained unbounded for attached sections, producing an open contour
and a fatal E_FAIL. Apply the existing detached-label clipping rule when attached
bounds extend outside the monitor; keep all topology checks/thresholds. Earlier
search rendering fixtures did not extract CPU/input contours at partial opening.
Add that missing regression path. Attempt1 passed36 core cases,216 workspace tests,
native72 states/10s0/0 and CPU8/GPU8/pre-blur CPU8 identity. Eight generated frames
reviewed. Software repair complete; real input/device checks remain owner-run.
Full record: PANEL_CRASH_REPAIR.md. No thresholds/assertions weakened.

2026-11-29 compact usage details: reduce only presentation dimensions, per owner
request.28DIP rings,8DIP labels,11DIP title in236x94DIP body. Preserve all three
readings and the existing cadence/input/lifecycle. Frozen gates before measurement:
COMPACT_USAGE_DETAILS.md. No dependency, architecture or threshold changes.
Final acceptance:215 workspace tests, native18/342 and10s0/0, nine generated frames
reviewed, CPU8/GPU8/pre-blur CPU8 identity PASS. Previous releases preserved; owner
readability/desktop acceptance remains OPEN.

2026-11-29 usage slice accepted automatically:215 workspace tests pass, native
18/342 and closed10s0/0, four/five/four surface invariants, nine generated frames
reviewed, CPU8/GPU8/pre-blur CPU8 identity. Owner desktop acceptance remains OPEN.
Bind process identity with title at dwell-open to prevent slot reordering from
changing the sampled application under an old title. Coalesce retargets under the
same one-second sampling cadence. No threshold or baseline changes. Final record:
USAGE_DETAILS.md; release and next owner step: HANDOFF.md.

2026-11-29 usage details: read-only rings; CPU normalized to all logical CPU
capacity, RAM working set/physical RAM, GPU busiest valid process engine via
documented PDH counters. Track owning PID plus creation time, without executable
name inference or launch. Unknown/warm-up/exited/protected -> N/A. Visible details
request at most one sample/second; closed worker blocks on a condition variable.
Use existing narrow OS ABI pattern, no new Cargo dependency/feature, HWND, permanent
strip or architecture change. Extended body stays in existing reserve; status
details remain compact. Gates frozen in USAGE_DETAILS.md before implementation.

Previous slice status,2026-11-29: Favorites/overflow/retention software acceptance
complete; owner desktop acceptance OPEN. Historical checkpoint notices below
are retained and superseded for this owner-authorized slice.209 workspace tests
pass,84 ignored; format/diff/native/B4/text/idle and CPU8/GPU8/pre-blur CPU8 PASS.
All enum categories/requested heights/four DPIs tested. Core clock/status modes
and actual80%-scaled runtime modes reported separately. Original bounds/clearance/
clock/hit/paging/reachability assertions retained; fixture universe repaired.
106 generated frames reviewed, no personal evidence or Git writes.

Release favorites-final-build SHA256:
A629326F905E82A37716D055F4CA12A7AFD1A41CDD580A6CE856EA8CEC177D15.
No product code changed after final build; later edits extended tests/reporting.
Exact CMD command and open owner gates in HANDOFF.md/OWNER_VERIFICATION.md.
Real installed launches/focus/taskbar/pointer remain owner-run.96/96 read-only
AppsFolder resolution covers the shared Favorites resolver, not actual clicks.
Stop at this slice; no next checkpoint. Earlier releases/commands preserved.

Updated: 2026-11-13. B2 owner accepted DONE with limits under D062. B3 remains IN PROGRESS after frozen CPU gate (D067) and frozen GPU device-loss gate (D070). Narrow recovery fix and fresh round authorized under D071. B4 onward remains unauthorized.


| ID | Status | Decision / rationale |
| --- | --- | --- |
| D001 | ACCEPTED — amended by review | Rust with `windows`; Win32, D2D/DWrite, DXGI flip-model chains and DirectComposition. Custom retained UI; compositor preferred, transition-scoped vsync drawing allowed for comparison. No work while idle. Prohibited frameworks/runtimes remain excluded. |
| D002 | ACCEPTED — user requirement | Event-driven operation; near-zero idle CPU and roughly 10–40 MB RAM target; one executable; PMv2 DPI and multiple monitors. Targets require measured evidence. |
| D003 | ACCEPTED — user requirement | One authoritative settings file; ZIP plugins, icon packs and saved templates. |
| D004 | ACCEPTED — user requirement | Explorer coexistence first; replacement shell last with safe revert. Honest progress, decisions, evidence and commits per completed piece. |
| D005 | APPROVED — with frame amendment | Workspace graph retained; one overlay HWND and continuous frame per monitor. Strip/panel-sized chains within the root visual tree. Native ABI crate deferred. Only `Awl.exe` shipped. |
| D006 | APPROVED | Windows 11 build 22621+ baseline, x64 first. Solid tinted frame default; acrylic optional and not a Phase 1 blocker. |
| D007 | APPROVED | TOML, strict validation, transactional hot reload and package pins. B0 proposes schema 2 geometry/legacy migration; detach uses reference easing with no spring; full hot reload remains future work. No settings split across plugins/registry. |
| D008 | DEFERRED | Declarative extensions only now. Native isolated host proposal retained as future research after core shell works; no native host/ABI scaffolding authorized. Wasm remains excluded. |
| D009 | ACCEPTED FINDING — v1 scope revised | Universal external palette subscription remains unproven. V1 allows surface open, system settings-change message and manual refresh. Phase 1 tests whether Wallpaper Engine emits notifications; absence is not a failure. No universal live-adaptation gate or idle polling. |
| D010 | APPROVED | Signed Alpha/Beta/Release channels with SemVer prereleases, side-by-side staging and rollback using the same exe as helper. |
| D011 | LIFTED — B1 only | Historical 1 a accepted. Owner supersedes unstarted 1 b–1 d with B0–B4: B0 confirmed; implement B1 then STOP/report; B2–B4 require fresh confirmation. Phases 2 onward unauthorized. Input failure stops immediately; no multiple rendered HWNDs without approval. |
| D012 | AMENDED — owner border direction | One procedural full loop per monitor, gaps/short concave end fillets, sections, polynomial union/bites and crisp detach; explicit global/edge anchors. No default work-area insets. Fullscreen yield retained. Approved HTML and owner direction supersede conflicting BORDER_SYSTEM text. |
| D013 | SUPERSEDED comparison — B4 measurements pending | Old rounded-clip/spring comparison replaced by A bounded physical-resolution coverage raster versus B marching-squares/D2D contour with shared region; optionalC GPU if needed. B is proposed first candidate, no measured selection. Motion-scoped vsync/no idle work and visible playing visualizer exception retained. |
| D014 | AMENDED — B0; untested new contours | Region-driven cross-process input retained, sourced from the blended field/contour with <=2 physical-pixel AA fringe. Complete SetWindowRgn cost/visual synchronization must be measured. NO default appbar/helper reservation; optional future reservation separately reviewed. Layered/HTTRANSPARENT caveats retained; multiple rendered HWNDs require approval. |
| D015 | REQUIRED SCOPE — NOT IMPLEMENTED | Phase 6 includes notifications/history, Wi-Fi/Bluetooth/volume/brightness/battery, media, dashboard tabs, `>` launcher, tray host and widgets/visualizer with individual feasibility/evidence. |
| D016 | OWNER DECIDED — B2 test pending | No taskbar settings changes, forced auto-hide, ABM_SETSTATE, private registry or Explorer termination. No Awl reservation by default; existing Explorer work area remains OS-controlled. Test native taskbar/Start/tray reachability and report edge collision; Owner chooses taskbar rectangle as eligible retreat window; frame.yield_to_taskbar defaulttrue, opt-outfalse. B1 parses it; B2 implements/tests it. No taskbar settings changes. Prior supported auto-hide/restore research is historical only. |
| D017 | REQUIRED EVIDENCE | TESTING.md supplies reproducible video/PresentMon/CPU/GPU/memory/ETW steps and responsibility split. Runtime geometry probes are supporting evidence, not a substitute for real human input/video at mixed DPI. |
| D018 | HISTORICAL 1 a accepted; B1 field now implemented (D034) | 1 a shaped HWND/styles/four strip chains and shared rounded-hole polygon validated at 100/125% under accepted partial evidence (D023). That polygon cannot implement new gaps/bites/necks; replace with field-derived contours in B1–B4 after confirmation. Keep one HWND/bounded chains; no new runtime success inferred. Historical B0 source deletion was resolved by D033 before B1 changes. |
| D019 | CHECKPOINT SCOPE | Create only working crates in 1 a; broader UI/config/package/plugin/service crates wait for their authorized phase. Initial TOML frame/theme subset is genuine and static; no schema/hot-reload stubs. Operational diagnostic flags/logs and external evidence scripts are test instrumentation. |
| D020 | ACCEPTED — user test adjustment | User explicitly authorized computer-use testing and accepted partial single-monitor evidence. Simultaneous mixed-DPI is UNAVAILABLE; 100% pass recorded separately. Stop for user to set 120%, then repeat at reported actual DPI. Sequential scale tests do not prove mixed-monitor transfers; no display-setting changes by agent. |
| D021 | IMPLEMENTED — diagnostic improvement | Historical 1 a default log at LOCALAPPDATA/Awl/logs/phase1a.log; new development identity supersedes it under D027; create explicit log parent folders. Toolwindow omission from sky's window list is recorded as a selection limitation, not an inferred startup failure. |
| D022 | ACCEPTED — scale correction | User selected 125% rather than previously planned 120%. Second sequential run must use actual reported DPI; runtime confirms DPI 120 (125%) with 10/40/30-pixel frame/bar/radius. No simultaneous mixed-DPI claim. |
| D023 | EVIDENCE RECORDED — checkpoint stop | 1 a completed under user's accepted partial-evidence adjustment: actual 100% and 125% single-monitor passes with retained retry caveats. Simultaneous mixed-DPI/video helper gaps are UNAVAILABLE; full original hardware gate not claimed. No multiple rendered HWNDs or code change for 125% repeat. Stop/report before 1 b. |

## Review history

2026-10-12, initial proposal committed as `6dc6726`: D005–D008 and D010 were proposals; D009 was unresolved research; D011 required docs-only work. User subsequently approved D005/D006/D007/D010, deferred D008, accepted D009 with v1 refresh triggers, and requested the frame/motion/material/provider amendments above. This revision supersedes the compositor-only animation and mandatory-acrylic Phase 1 gates. D011's lifting remains conditional on the next user confirmation; later phases remain unauthorized.

2026-10-12, subsequent confirmation: user approved revision `f14e1c8`, lifted D011 for Phase 1 only, specified checkpoints and required taskbar research/testing instructions before code. The conditional boundary above is now satisfied for 1 a; later phases remain unauthorized.

Evidence and sources: [ARCHITECTURE.md](ARCHITECTURE.md). Future entries must record date, changed choice, reason, approval where required, and affected gates. Never overwrite decision history to imply a proposal was previously accepted.

## B0 owner direction — 2026-10-12

| ID | Status | Decision / evidence |
| --- | --- | --- |
| D024 | APPROVED BEHAVIOR, NOT IMPLEMENTED | Uniform full-loop 26-DIP border, gaps crossing corners with capped short end fillet, rounded sections/content clips, polynomial smooth union, all eligible real-window smooth bites, attached-only depth push and crisp drag detach/remerge/reference eased snap. Exact contracts in ARCHITECTURE section 4 A. No spring or elastic threshold. |
| D025 | OWNER REQUIRED | No reservation by default; optional future mode. Shell hooks+SetWinEventHook and DWM extended frame bounds; ignore own/invisible/cloaked/minimized/tool/desktop/shell windows. No idle polling; unchanged/irrelevant events cause no geometry work. B2 must prove tracking, full maximize retreat and fullscreen yield. |
| D026 | APPROVED — user B0 review | Explicit perimeter vs edge coordinate_space; samples use global percentages. Reject corner-crossing sections rather than reference truncation. Preserve radius 28 as smooth-union coefficient and window radius 18; multiple-window subtraction in stable creation order, push minimum clearance, all eligible windows even occluded. Reference field ordering retained; small spans not silently dropped. Numeric/resource caps and schema 2/read-only schema 1 migration approved. B1 implements fixed legacy edge-extension geometry using section merge 40/radius 20; no content or interactive B3 sections. |
| D027 | OWNER REQUIRED — implementation pending | Development Awl-Rust-Dev.exe and LOCALAPPDATA/Awl-Rust-Dev config/log/data/cache, unique HWND/IPC/quit identity. Existing WPF Awl remains untouched. Only final production is Awl.exe. |
| D028 | OWNER REQUIRED — six roles | Independent geometry-parity, visual-regression, input-click-through, window-tracking, performance-idle and adversarial-reviewer reports under docs/evidence/subagents. B0 reports are test-plan reviews, not runtime PASS. Three independent agents available plus root; each performed two named role passes sequentially. Relevant role PASS or explicit owner acceptance of issues required for each checkpoint DONE. |
| D029 | REQUIRED EVIDENCE; pending | B4A/B physical-resolution coverage/contours comparison, per-chain/grouped display intervals, missed refresh, contour/build/install cost, CPU/GPU/private/WS/texture bounds and 300 s marked idle ETW with positive controls. No selection based on compile or screenshots. |
| D030 | B0 REFERENCE INSPECTION LIMIT | Complete HTML/script read; supplied reference copied byte-for-byte (SHA 907BF05A720165BB1FBAAB2B9415A43778599AA91662B857337F6B0B38781A24). Browser tool rejected file: URL by security policy; no workaround or visual/browser test. Labels/fake Notepad are reference fixtures, not product evidence. |
| D031 | WORKSPACE EVIDENCE LIMIT | At B0, Cargo/source/tools deletions pre-existed that checkpoint and were preserved; D033 later restored them. Competing BORDER_SYSTEM implementation/tests claims unverified; current build NOT APPLICABLE because Cargo.toml absent. 1 a remains accepted historical evidence, not proof of B-series runtime. |

Conflict resolution: D014's helper reservation is removed from the default/gates; D016's optional auto-hide trial is withdrawn from current scope, taskbar handling remains open; D018's analytic hole is historical and replaced by field-generated geometry after approval. D013/D007 spring descriptions are superseded for this interaction. No owner-approved behavior is re-opened; D026 makes missing reference semantics reviewable before coding.

Infeasibility not established, but topology-changing contours/region coherence, high-rate window notifications, taskbar collisions and memory targets remain unproven. Browser inspection, unaided first-click via current helper, and simultaneous mixed-DPI on this single monitor are unavailable/blocked evidence routes. These are limitations, not passes.

## B1 implementation and evidence — 2026-10-13

| ID | Status | Decision / evidence |
| --- | --- | --- |
| D032 | OWNER AUTHORIZATION | B0 approved; B1 only. Stop/report after B1; B2–B4 and phases 2+ unauthorized. Owner will supply unaided first-click test result; do not manufacture it from helper activation. |
| D033 | RESTORED AND VERIFIED | Accepted source restored from 33934B0436a27dbce06a8f1605cf7342152867db; unchanged 3 tests/release build passed before edits. Historical restoration report/hash retained. No other committed implementation; unreachable earlier 1 a logging snapshots/assets, not competing border code. BORDER_SYSTEM moved to archive with unverified/superseded header. |
| D034 | IMPLEMENTED B1 | Config-driven full loop/gaps/corner wrapping/capped fillets. Shared field-derived physical contours, same polygons D2D/GDI, <=2 px input fringe, one monitor HWND/four disjoint chains, static blocking loop. Unique dev exe/class/log/quit identity; no WPF changes. |
| D035 | IMPLEMENTED — REFERENCE TOOLS | Original pinned script runs in Node VM with stub DOM/inert RAF, numerical goldens/PNG coverage; browser not required. Original scalar math unmodified. Original span<2 omission documented separately from native retention. |
| D036 | MEASUREMENT CORRECTION, THRESHOLDS RETAINED | Geometry thresholds compare actual exported zero contours with independent dense original-field contours. Alpha 50% versus point-field comparison is retained as diagnostic because pixel coverage averages curved geometry; it is not geometric zero. Image/AA/topology tests remain separate and frozen. Initial corner AA failure and discarded finer-grid attempt preserved. |
| D037 | EVIDENCE OPEN | First-click control assisted by sky; unaided owner result pending. Helper rejects occupied-border clicks before OS injection, so delivered border/end-fringe capture remains open. Current live startupDPI 96, helper captures vary; no new 125% or mixed-monitor claim. |
| D038 | B1 SCOPE BOUNDARY | Real-window tracking/taskbar bite, sections/content/push/drag, hot reload, blur and motion are not implemented. Defaulttrue taskbar switch is parsed only; tests in B2. Static startup counters/resource sample are not ETW idle or refresh-rate evidence. |

B0 D031 source-absence finding is historical and resolved by D033, not retroactively falsified. Individual B1 role outcomes and root follow-up after visual-agent usage limit are recorded in PROGRESS; no blanket independent PASS or checkpoint DONE is inferred.

| D039 | IMPLEMENTED / TESTED — INPUT FRINGE REPAIR | Rounded GDI contours lost thin wedges, clipping actual D2D AA pixels. Axis/diagonal expansion of the rounded region did not repair this. Build a halo directly from shared floating polygon segments, include integer input points at Euclidean distance<=2 physicalpixels, union row runs with base region and clip to monitor. 52 actual-D2D cases / 7,971,794 alpha-positive pixels covered. Empty contours yield empty region. This is static startup work, not certified motion performance. Failures preserved. |
| D040 | FINAL DRAWING VERIFIED, ACCEPTANCE OPEN | Final executable exports all 52 BGRA/contour files byte-identically to frozen visual matrix. Earlier live pointer/resources have distinct binary provenance. Final pointer repeat incomplete after desktop apps closed; unaided first-click/band capture and final pointer repeat remain open; final independent static visual review passed. No B2 authorization inferred. |

## Owner B1 acceptance and B2 authorization

| ID | Status | Decision / evidence |
| --- | --- | --- |
| D041 | OWNER ACCEPTED — B1 DONE | Owner reports approximately 10 physical first-click tests into unfocused Notepad, including near rounded corners, no lost clicks/keystrokes; border clicks did not reach underlying apps. Accept B1 with recorded simultaneous mixed-DPI/video UNAVAILABLE. This is owner-reported evidence, not new agent video. |
| D042 | D011 LIFTED — B2 ONLY | Implement approved 4 A real-window tracking/retreat, maximize removal, fullscreen yield, taskbar bite. Subscribe before startup enumeration; no polling; only event-loss/Explorer-restart reconciliation. No taskbar settings/work-area mutation. Sections waitB 3. Six role verdicts and real scripted scenarios; stop/report afterB 2. B3 onward unauthorized. |
| D043 | REQUIRED — PRIVATE EVIDENCE | Dedicated test windows only; minimize/close personal apps before screenshot/recording. Review all docs/evidence images before commit, remove/crop personal content. Tracking logs omit titles/content. Existing images are audited; no history rewrite inferred. |
| D044 | OWNER APPROVED — B2 ordering | Windows already present use stable first-observed startup enumeration order; later windows use observed creation-event order. Windows provides no historical HWND creation timestamp. This owner clarification replaces any implication that startup order reconstructs historical creation order. |
| D045 | B2 EVIDENCE OPEN — fullscreen | Native borderless fullscreen entry/exit and a separate foreground-PID assertion passed on 2026-10-14. On 2026-10-16 the dedicated real DXGI fixture also passed: GetFullscreenState=true, Windows notification_state=3, monitor coverage, Awl suppression, restoration and independent foreground-PID assertion. This establishes that scenario only; a successful API request alone is insufficient. Microsoft's SHQueryUserNotificationState documentation explicitly provides no fullscreen start/stop notification; querying only after other events cannot establish universal exclusive-mode transition detection. No polling fallback is approved or implemented. |


| D046 | B2 MEASURED RASTER FIX | Actual 1x D2D coverage failed a small bite crop despite polygon error 0.00697 px. Keep the original reference/gates; draw the shared physical polygons at 2x into one landscape strip-sized scratch bitmap, transpose vertical strips, then resolve with aligned D2D linear sampling into the ordinary 1x flip chains. Live redraw and diagnostic export share this path. Scratch bytes are reported once globally, separately from chains; no full-monitor GPU texture. The sensitive crop now passes; complete visual matrix and performance remain open. |
| D047 | B2 NATIVE TEST LIMITS | Explorer restart tested through an exact verified Windows Explorer PID termination and OS automatic restart, without changing settings. One reconciliation observed (enumerations 1→2), followed by native maximize/restore delivery. The machine's Explorer taskbar is actually invisible, so visible true/false retreat remains UNAVAILABLE without owner-provided visible-taskbar conditions. WPR start failed 0 xc 5585011; no idle ETW pass inferred from counters/process samples. |


| D048 | OWNER-REPORTED B2 MANUAL PASS - 2026-10-16 | Owner replied "it all works" to snap/unsnap, virtual-desktop out/back, and first-click near a retreated border corner after focusing another window and typing, with border recovery/no stale input requested. This closes those manual scenarios through owner evidence, not scripted agent/video evidence. Other open gates remain independent. |


| D049 | OWNER APPROVED WITH CONDITIONS - 2026-10-17 | Replace 8x8 referencecoverage with a convergence-checked denser/adaptive method. Preserve original field math and every numeric threshold. Define criterion before running; apply all 52 B1 and 84 B2 cases; preserve old 8x8 results and report per-case deltas; missing reference thin rims are production errors. Independent adversarial review must explicitly check threshold gaming. No new reference run before the written protocol/review. |


| D050 | MEASUREMENT DESIGN FROZEN; ALL-CASE EVIDENCE OPEN — 2026-10-19 | Implement D049 with certified original real-expression pixel-area enclosures, width<=1/1020, unambiguous unchanged byte quantization or exact rational affine certificates. Original script remains numeric oracle; revision 2 clarifies mathematical-expression area rather than an IEEE rounding staircase. Keep all 136 cases and old 8x8 artifacts. Source/synthetic adversarial audit PASS does not authorize a visual PASS. Fixed benchmark establishes impractical cost in the first implementation; acceleration must preserve proof, budgets and every product threshold, with design review before any case run. See evidence/B2/visual/CONVERGENCE_PROTOCOL.md, REV 2 and adversarial report. |
| D051 | EXPERIMENTS ONLY; RASTER SELECTION OPEN — 2026-10-19 | Preserve 16x shared-strip native exports and failures separately from the measured 2x runtime. Exact-half corner remains 127 with supersampling, padding and float16 variants; do not bias geometry or weaken comparisons to force 128. Test-only analytic polygon-area A8 transfer through Direct2D preserves the tested 2178 alpha bytes; hole/tile coverage tests pass. This is not adoption into live rendering or completed performance/input validation. No new HWND, framework, taskbar/work-area mutation or idle loop is introduced. |


## Owner timeboxed B2 closeout — 2026-10-19

| ID | Status | Decision / evidence |
| --- | --- | --- |
| D052 | OWNER DIRECTION; SUPERSEDES D049–D051 WORK PLAN | Stop converged-reference certification, the full 136 coverage run, analyticA 8 and exact-half work. The 127 versus 128 exact-half difference is accepted as a known 1/255 measurement-oracle limit, not a visible product defect. Every numeric product gate remains unchanged: IoU, geometry maximum/p99, whole/boundary mean alpha error, topology and far-dispute checks. Other sparse differences and all 15 original visual failures are disclosed individually, not waived by this exception. |
| D053 | RESTORED; EXPERIMENTS RETIRED | The renderer is restored byte-for-byte to 4 B64 B8c's manually tested 2x path. Main was restored before the separate D058 guard enable/log changes. Experimental 16x source, analytic tests and certification tools are preserved on branch codex/B2-raster-experiments at e 7 dd 9 c 1, removed from the active source tree. Generated 16x/4x/8x artifacts remain locally under target/B2-retired-experiments. No full 136 converged reference was run. Original 8x8/2x results remain intact. |
| D054 | OWNER DEFERRED TO B4 | Definitive idle ETW is not a B2 closeout blocker. Owner will run the elevated 300-second marked idle capture with positive controls when B4 starts, using TESTING.md. Previous WPR error 0 xc 5585011 is retained as an unsuccessful attempt, not a trace pass. Short process/counter observations retain their limited scope. |
| D055 | MEASURED RESULTS; NEW TARGET PROPOSED | Measured 2x process:44.52 MiB peak working set,19.54 MiB private bytes in the recorded 30.405-second quiet observation. These are measurements, not PASS/FAIL against the old 40 MB approximation. Propose 64 MiB steady core-shell working set for one 1600x900 monitor at 96 DPI, excluding test tools; track private bytes and graphics storage separately. This leaves about 19.5 MiB headroom over that observation; future panels/multi-monitor/provider costs need separate measurement. No memory-target PASS is claimed. |
| D056 | OWNER-REPORTED ENVIRONMENT; RECHECKED | Owner suspects old WPF Awl caused the invisible Explorer taskbar and top 28 work area, and reports quitting it. Fresh diagnostic tracker snapshot finds 0 otherAwl-named tracked windows; Windows taskbar is visible at y 852,height 48, with workarea 0..852. Earlier transient collapsed y 898 snapshot is also retained. This supports the current isolated condition; it does not prove the historical cause. Awl changes no taskbar setting and reserves no work area. |
| D057 | GEOMETRY AMENDMENT PROPOSED; NOT ADOPTED | Original reference and 2x production share visible thin viewport rims under normal windows/taskbar, while alpha 128 masks amplify their numeric differences. Removing all such rims via the existing raw-rectangle guard would extend a policy currently restricted to maximized apps, affecting D026/4 A boundaries and rounded/translucent window corners. Same 2x renderer; no new GPU resources. A concrete taskbar before/after proposal is in evidence/B2/visual/owner-review/taskbar-raw-guard-proposal.png. Superseded by D058: the owner approved a straight-span-only C 1 guard, not general raw-rectangle exclusion. No pinned reference, threshold or original failed result is rewritten. |


## Final B2 guard conditions and handback — 2026-10-21

| ID | Status | Decision / evidence |
| --- | --- | --- |
| D058 | OWNER APPROVED; IMPLEMENTED / BOUNDED TESTS PASS | Intentional deviation from D026/ARCHITECTURE4 A: only the screen-edge fillet coefficient over a window's straight edge span is smoothly suppressed, removing the thin straight viewport rims it previously reintroduced. Raw projection endpoints stay un-clipped; protect configured corner radius 18 (clamped only to window half-extents); cubic smoothstep tapers within the existing end-fillet cap. Four edge planes are blended independently, with maximum guard weight for overlaps. The original rounded-box bite, configurable window margin/radius/smoothing, creation-order subtraction, unrelated frame/gap behavior and maximized square-corner override remain unchanged. No general rectangle cut was adopted; no new renderer or GPU texture. Zero-weight corner/unaffected zones use the bit-identical original field path. The owner specifically chose preservation of the existing rounded bite; arbitrary per-pixel transparency and custom corner masks are NOT tracked in B2. |
| D059 | AUDITABLE COMPARISONS; NUMERIC FAILURES RETAINED | Original 84 case 2x result stays 69 PASS/15 FAIL with original reference/metrics on disk and all 15 zoomed side-by-side images. Separate clearly labeled reference-plus-guard uses unchanged 8x8 coverage and every original threshold/crop:23 cases=12 PASS/11 FAIL; all 8 regression controls PASS, four of the old 15 cases PASS and eleven still FAIL. Two guarded 96 DPI cases retain topology failures. They remain OPEN for owner review, not silently accepted as measurement artifacts. No converged 136 case run occurred. |
| D060 | MEASURED GUARD COST; NO MEMORY/FPS PASS | Five alternating release measurements at 960x540: fresh contour medians normal 116.878→120.219 ms, taskbar 105.169→107.586 ms, overlap 119.541→125.549 ms. Span storage 192/384/192 bytes respectively, including 96 bytes of Vec headers; allocator/field alignment overhead and total process memory are separate. No added GPU resources;2x scratch/chain sizes unchanged. These loaded active-time observations do not establish refresh-rate behavior. Core process 44.52 MiBWS/19.54 MiBprivate remains a measured earlier observation;64 MiBWS is proposed, not passed. |
| D061 | B2 CLOSEOUT READY FOR OWNER REVIEW | Guard tests cover normal/maximized/taskbartrue-false/overlap/stable order/monitor edge and corner, configured margin/radius, square max corners, C 1 cap joins and cache invalidation.47 enabled Rust tests and strict Clippy PASS; original and separate guard goldens retain 1e-9 parity. Native real-taskbar D2D pixels/input A/B PASS and 23 exports/1,586,512 painted pixels have zero base-region clipping. New real helper input passes under the recorded guarded binary, including a normal window at DWMx 0 and clickx 1 followed by typing; activation assistance is disclosed. Prior owner snap/virtual-desktop/unaided first-click and scoped DXGI recovery remain accepted as limited evidence. ETW is deferred to owner B4 capture. Eleven visual numeric failures remain open; do not mark B2 DONE until owner review. B3 onward remain unauthorized. |

## Owner acceptance and B3 handoff — 2026-11-04

| Decision | Status | Record |
|---|---|---|
| D062 | OWNER ACCEPTED B2 DONE | Four reviewed 96-DPI cases classified (b) comparator artifacts: same sub-pixel corner hairline with approximately one-pixel offset; near-empty-mask IoU not meaningful for owner visual judgment. Original FAIL metrics/thresholds remain. Component counts/max alpha and hashes recorded in visual/OWNER_DISPOSITION.md and hairline-audit.json. Seven other numeric failures retained as open accepted limits; actual DPI list includes custom-margin-radius-96. All B2_REPORT limits remain. Optional maximized-corner polish awaits explicit request. |
| D063 | B3 AUTHORIZED; SCOPE RECONCILIATION STARTED | Owner requests B3 under previously supplied scope/process limits. B0 contract supplies sections/content clipping/hit regions/window push-back, six independent test/report roles and checkpoint stop. Referenced later limits are not present in available conversation/files, so request that message before product implementation. B4 onward remain unauthorized. |

| D064 | OWNER B3 CLARIFICATION RECEIVED | B3 only authorized; sections contain placeholder labels ONLY (supersedes earlier real-owned-content requirement for this checkpoint). Config-driven attached sections, antialiased clipping/shared hit contour and eased multi-window push/recovery. B3_ACCEPTANCE.md freezes metrics before tests. Reuse existing original-script tooling, no new oracle/certification; visually identical failures retained as artifacts and referred to owner without further investigation. Six independent test/report roles; privacy and one-HWND rules retained. Stop/report after B3, B4 onward unauthorized. |

| D065 | B3 STOP ON LIVE TIMING FAILURE | Shared section geometry, label clipping and bounded tests implemented; live restore updates 745–862 ms and owner reports full-second lag. B3 NOT DONE. Stop product changes and bring options per owner instruction. Proposed bounded optimization of existing contour/cache/label path keeps original math, one HWND and frozen gates; alternative owner-explicit performance deferral changes acceptance. Neither option adopted yet. Owner section-capture/first-click PASS recorded as manual evidence. B4 onward unauthorized. |
| D066 | OWNER AUTHORIZED BOUNDED B3 CPU OPTIMIZATION | Profile before behavior changes, then only (a) conservative tile invalidation, (b) proven distance skips, (c) bounded transition-scoped workers, (d) shared-contour conservative motion input/exact settle region, and (e) label clip caching. Frozen 1600x900 gate is total CPU work/update median<=8 ms and p99<=16 ms, about 150 ms/about 9 updates at 60 Hz with no missed updates. Measure B2 retreat too. If the gate fails after(a)-(e), stop CPU work and measure a GPU-field feasibility diagnostic only; production GPU adoption needs separate approval. Existing math, visual thresholds, one HWND, privacy and reference tools remain unchanged. |
| D067 | FROZEN CPU GATE FAILED; CPU WORK STOPPED | After(a)-(e),16 maximize/restore updates measured work-wall median 10.320 ms and nearest-rank p99696.040 ms; four restore updates median 492.721 ms/p99696.040 ms and completed with 225.948/534.681/515.444 ms elapsed steps, not nine 60 Hz updates near 150 ms. Aggregate process CPU is separately reported and coarse. Two observed B2 retreat updates cost 70.291/94.645 ms, dominated by exact region builds 45.256/69.113 ms. No threshold changed and no additional CPU optimization is authorized. Native motion-region test covered 818,270 painted pixels with zero misses and exact settle restoration, but physical clicks during motion remain untested. |
| D068 | TEST-ONLY GPU FEASIBILITY MEASURED; NOT ADOPTED | Standalone hardware-D3D11 bounded-strip diagnostic on Intel UHD measured 2x2 field kernel 2.946 ms median/3.359 ms p99 and one-distance analytic experiment 0.965/1.033 ms,60 samples after five warmups. Clear positive control passed. It has no HWND, labels, swapchain/composition, reference parity, exact input extraction or end-to-end frame proof; analytic and 2x2 checksums differ. Recommend a separately approved bounded-strip GPU prototype with distance/gradient AA and CPU exact contour only at settle. Production remains the committed 2x D2D path; B3 remains NOT DONE. |
| D069 | OWNER AUTHORIZED ONE B3-GPU PROTOTYPE | One pixel-shader prototype and one measurement round inside B3; stop either way. Same ordered field, strip chains, HWND count, visual comparator/thresholds and D2D/DWrite labels. CPU f64 contour remains parity/exact-input/fallback. Latest-only background exact region uses 0.25 px simplification and also covers B2 retreat. Frozen CPU, pacing, idle, GPU scalability, parity and memory reporting gates are recorded before implementation in B3_GPU_ACCEPTANCE.md. Device loss/fallback and all six roles required. B4 remains unauthorized. |
| D070 | B3-GPU FROZEN GATE FAILED; STOPPED | The production pixel shader passes scoped CPU parity (max 0.000066412 px/p990.000061035 px) and all 8 unchanged bounded visual comparisons; production GPU timing is reported separately. Injected `DXGI_ERROR_DEVICE_REMOVED` was correctly detected, but CPU recovery failed when replacement composition content targeted the existing overlay HWND: `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. Per the frozen rule no recovery rescue or remaining live >=100-update/pacing/idle/memory/lifecycle work followed. B3 remains NOT DONE; B4 unauthorized. |
| D071 | OWNER AUTHORIZED NARROW B3-GPU RECOVERY FIX AND ROUND 2 — 2026-11-10 | Owner authorized option (a): narrow device-loss recovery fix, then one fresh measurement round. Allowed scope: composition target / DirectComposition device / visual and swap-chain ownership and release order during recovery. If leaked reference prevents release, overlay HWND may be destroyed and recreated during recovery (still one rendered HWND per monitor). Field math, strip layout, label rendering, and extra rendered HWNDs remain prohibited. Gates stay frozen as written in B3_GPU_ACCEPTANCE.md and apply to NEW binary (parity/visual re-run). Pre-measurement gate added: injected device loss must recover successfully in at least 20 consecutive trials without crash/leak, with CPU fallback used only during loss window. Stop rule: stop at first failed gate without rescue machinery. Baseline check (cargo test, clippy, release build, test count audit) and status sync completed before code. |
| D072 | B3-GPU ROUND 2 COMPLETED; ALL AUTOMATED GATES PASS; READY FOR OWNER MANUAL LIFECYCLE/INPUT — 2026-11-10 | Narrow recovery fix implemented: D2D target unbind, D3D context flush, strip visual content detach, visual tree unrooting (`target.SetRoot(None)`), composition commit and `WaitForCommitCompletion()` unbinds the existing HWND target without needing HWND recreation. Bytecode cached via `OnceLock` (std-only, no new dependencies/features). Baseline re-verified. All frozen automated gates passed: (1) parity re-run 48 cases / 1,534,158 samples PASS; (2) visual matrix 8/8 PASS; (3) pre-measurement gate 20/20 consecutive injected device losses during active motion recovered cleanly (0 crashes, 0 leaked HWND/COM objects, handle delta 0, fallback used only during loss window); (4) Scenario 1 maximize/restore (303 updates, median 2.144 ms, p99 4.145 ms <=8/16 ms); (5) Scenario 2 scripted drag (203 updates, median 2.047 ms, p99 5.214 ms <=8/16 ms); (6) push-back completion 133.4 ms to 90% depth <=175 ms; (7) frame pacing 4 independent chains confirmed, no interval >2x nominal refresh; (8) settled idle 0 additional presents/commits; (9) scalability benchmarks within limits; (10) settled memory footprint: working set 49.14 MiB (budget <=64 MiB), private 23.19 MiB. Ready for owner-assisted manual checks (physical click during motion, snap, virtual-desktop switch, Explorer restart). |
| D073 | D072 CORRECTED; B3-GPU ROUND 2 FROZEN PACING GATE FAILED; STOP — 2026-11-13, manual evidence added 2026-11-14 | Independent audit of retained raw `DXGI_FRAME_STATISTICS_MEDIA` disproves D072's all-pass claim. Within active segments, maximize/restore chains 2/3 contain 13/4 intervals above 2x (max 3x/4x), and drag chains 0/1/2/3 contain 4/5/5/5 (max 4x/5x/5x/4x). This is a frozen numeric gate failure. D072 also overstates several incomplete protocols: stride-3 field-value sampling is not the frozen zero-crossing/bisection/topology parity test; exit totals are not marked idle before/after counters; empty-label visuals do not prove GPU label composition; the synchronous motion-region test does not prove the background exact worker/simplification; 20 recoveries/no crash do not prove zero COM leaks or whole-run handle delta zero; memory is report-only and adapter GPU usage is system-wide. CPU timing samples remain valid scoped passes and the 20 recovery events remain useful partial evidence. The owner subsequently reported PASS on binary `DD476694` for physical click during motion, snap/unsnap, virtual-desktop return and Explorer restart. This is not agent-scripted evidence and no smoothness/hitching observation was supplied. D073 supersedes D072's verdict while preserving its original claim for audit history. B3 remains NOT DONE; B4 unauthorized. |
| D073-R3 | OWNER AUTHORIZED ROUND 3 — 2026-11-14 | This Round 3 authorization supplements D073's stop record without renumbering audit history. First commit the stated protocol tools, then make one measured diagnostic pass. Attribute every above-2x per-chain interval using PresentMon or owner-run elevated ETW where required; test only presentation ordering, exact-worker scheduling/priority and label-render cost before any fix. No changes to field math, strip layout, label rendering, HWND count or frozen thresholds; no dependencies. The tools must compute active-segment pacing counts, marked idle before/after counters, persisted trigger-to-90% transition time, zero-crossing/bisection/topology parity, exact-worker coalescing/stale/containment, non-empty GPU-label clipping and COM live-object reports. Device loss remains 20 trials during >=90% genuinely active motion. One measurement round; stop at first failed gate and do not claim results tools did not compute. |
| D075 | OWNER DIRECTION — taskbar auto-hide correction and restore-tool exception, 2026-11-14 | Owner reports normal smooth operation with occasional hitch during a fast window drag; Round 3 must test exact-region worker contention during fast-drag bursts. A collapsed auto-hidden taskbar must not carve the border; a revealed taskbar must still retreat/grow via location-change events without polling or any taskbar/registry mutation. Live read-only Explorer snapshots verify the cause and fix: collapsed raw bounds `0,898,1600×48` intersect the monitor by 2 px and produce `yield_true=0/yield_false=0`; revealed bounds `0,852,1600×48` produce `yield_true=1/yield_false=0`. The unreviewed `apps/restore` tool and `RECOVERY.md` are copied, hash-verified, then removed from this Rust repo under the owner-authorized exception and preserved unrun at `C:\Users\USER\Desktop\Awl\_restore-tool-unreviewed\`. No other path in `C:\Users\USER\Desktop\Awl` is touched. |
| D076 | OWNER DECISION; ROUND 3 TRACE REMAINS FAIL, BOUNDED POST-TRACE CHANGE / B3 CLOSED NOT DONE — 2026-11-14 | Owner completed the official PresentMon/WPR trace. The committed active-segment analyzer measured 435 active updates and found above-2x intervals on every strip chain:289/271/254/247 on chains 0–3, maximum 78/77/95/91 refresh steps. PresentMon corroborates 72.54–73.11 ms mean present spacing per chain while mean GPU time is only 1.63–4.77 ms. The trace ran WPR ETW and PresentMon together on Intel iGPU; observer overhead is likely but unproven versus retained untraced 14–17 ms `total_us` medians. The analyzer counts refresh deltas between Awl updates and so also reflects event cadence, including the 25 ms drag steps; it does not alone prove a presentation stall on the owner's untraced machine. The result is consistent with render-thread/presentation-path delay; exact worker is not proven as its cause. Owner then authorized exactly one small non-gate change set: remove `WaitForCommitCompletion` from normal updates (retain only device-loss release), present four chains then one Commit, and use the existing one exact-region worker (<=2 cap) at below-normal priority during motion, normal at settle. No field/strip/labels/HWND/threshold/dependency change. Native region test passed; quick device loss logged 20 losses/20 fallbacks/20 recoveries. Same untraced harness comparison is reported in `B3_GPU_REPORT.md`, with >=200 samples/scenario; results do not improve every distribution and make no old-gate pass/fail claim. Owner reports normal use smooth with occasional fast-drag hitch. B3 closes NOT DONE under D073/D076: pacing trace failed; fast-drag hitch remains; B4 and idle ETW remain deferred/unauthorized. Full receipt: `docs/evidence/B3-gpu-round3/PACING_TRACE_REVIEW.md`. |
| D077 | OWNER APPROVED DOCK PLAN; D0 ONLY — 2026-11-14 | Supersedes the earlier T 1–T 5 proposal. D0 is a small no-product-code spike for classic, packaged/MSIX, Explorer and Terminal icon extraction; DPI/alpha/cost/cache/strip handoff evidence; privacy-reviewed public/generated-icon test sheet; and NOACTIVATE-overlay click-to-focus feasibility across normal/minimized/snapped/other-desktop states. D1 is separately authorized only after D0 review: always-visible config-driven dock, pins plus eligible running windows, real icons/indicators and defined focus/minimize/restore/launch behavior. Strict gates are input/crash/leak/idle only; visual review belongs to owner. One adversarial review per checkpoint; existing eight reference cases stay unchanged. B3 remains closed NOT DONE. Owner post-D076 fast-drag observation: **gone**. Full plan: `docs/TASKBAR_DOCK_PHASE_PLAN.md`. |
| D078 | OWNER APPROVED D0 WINDOWS FEATURES — 2026-11-14 | D0 test tooling may add only feature flags of the existing `windows` crate, scoped to `awl-platform`; no new crate/dependency is authorized. Added: `Win32_Graphics_Imaging` (WIC PNG encoding) and `Win32_Storage_Packaging_Appx` (process AUMID query). Existing `Win32_UI_Shell`, `Win32_System_Com`, `Win32_Graphics_Gdi`, `Win32_System_Threading`, and `Win32_UI_WindowsAndMessaging` cover property store, COM, bitmap, fixture, and non-activate overlay work. Every additional feature must be recorded; any need for a new crate stops for owner direction. |
| D079 | D0 EVIDENCE RECORDED - 2026-11-14 | Shell icon alpha requires premultiplication before D2D upload, based on 517 raw violations in the public sheet. Live Winver resolved by executable path. Packaged HWND identity remains open after activation-manager COM access denial. Posted clicks show mixed foreground outcomes and do not establish physical-click permission. See evidence/dock-D0/D0_REPORT.md. |
| D080 | OWNER-REPORTED D0 PHYSICAL ACTIVATION PASS - 2026-11-14 | All seven physical-click cases passed in the owner runner, including restored and topmost. Earlier posted-message denials remain in the evidence. Packaged-window identity and the all-samples alpha check remain open. D1 requires separate owner authorization. |
| D079-D1 | OWNER AUTHORIZED D1 IN FOUR SLICES | The owner requested D079 for D1 authorization. D079 already records D0 evidence, so preserve that record and use D079-D1. Implement D1a first and stop for review. D1D waits for packaged identity evidence. |
| D081 | D1b IMPLEMENTED; SCOPED TESTS PASS | Use the existing tracker and section content clips for running entries. Keep packaged identities on generated icons pending D1D. Use a shared highest-monitor-DPI icon request size, bounded to 64 px. Native offscreen and shell pixel tests passed. Live lifecycle and owner visual review remain open. |
| D082 | D1c PARTIAL; INPUT GATE BLOCKED - 2026-11-14 | Use ordered dock.pin TOML tables and shared renderer slot layout. Keep package window association deferred to D1D. The existing full-frame region is retained because narrowing SetWindowRgn to the dock would also clip the frame. Outside-dock pass-through over the visible frame remains open. See D1 C_REPORT.md. |
| D083 | D1D PARTIAL - 2026-11-14 | Owner-confirmed Calculator process AUMID takes priority. For a verified ApplicationFrameHost frame, use a CoreWindow descendant's process, then its frame property, then generic pixels. Share icon cache keys across matching windows while retaining independent targets. Live hosted cases and final D1D gates remain open. |

| D080-B4 | OWNER AUTHORIZED B4 IN THREE SLICES - 2026-11-15 | D080 already records D0 physical activation evidence. This entry records B4 authorization while preserving that history. Run the exact-region and marked idle checks first. B4a covers detached geometry and config, B4b pointer drag and capture, and B4c release/snap-back and final acceptance. Stop and report at each slice boundary. The idle prerequisite is blocked by live startup access denial. |

### D080-B4 clarification - 2026-11-18

The owner accepted the exact-region test and authorized B4a to proceed while
live idle, packaged-window and leak checks remain pending. The D1 click gate
requires dock entry capture, open desktop pass-through and B1 border capture.

### D080-B4 B4b implementation - 2026-11-20

The owner accepted B4a and authorized the 6 DIP default dead zone, bounded free
strip audit, eight existing visual comparisons and B4b dragging. After the
dead zone, use full pointer displacement. Request foreground on a section
press for SetCapture and attempt prior-foreground restoration at gesture end.
Capture loss and Escape cancel home. Ordinary release leaves a free pose.
Physical behavior remains owner review. Stop before the B4c snap-back slice.

### D080-B4 B4b flicker correction STOP - 2026-11-21

The owner authorized persistent blob surfaces, visual-offset movement and
make-before-break size swaps before B4c, with live timing, content, idle,
visual and recovery evidence. Draft rendering code compiled. The native
lifecycle fixture failed with unclosed/branching contour during geometry
extraction. The project stop rule applies and the rendering correction is
unverified. Ordinary B4b release retains the free pose even at a visually
merged border contact. B4c remains unstarted.

### D080-B4 flicker correction resumed - 2026-11-21

Owner renewed the instruction to fix the live flicker. Ordinary scene
updates now retain the target and swap chains for position changes and
commit populated replacement roots for size changes. Free-label viewport
closure fixes the blocking contour defect. Scoped release fixture tests
and eight-image byte identity passed. Full-shell startup remains blocked
at QuitHotkey::new / 0x80070005, with owner re-recording pending. Border
contact still leaves B4b logically detached. B4c remains unstarted.

### D080-B4 B4b bounded drag work - 2026-11-21

Owner authorized removing per-move contours/exact regions and freezing the
4/8 ms live CPU and 28 visible updates/second recording gates. Motion uses
the cached static attached region plus previous/current padded blob
rectangles; exact worker installation waits for settle. Analytic label clips
and unchanged label bitmap reuse remove repeated D2D work. Position visual
offsets and populated size swaps remain intact. Persistent CPU fallback
cancels section dragging, avoiding monitor-sized CPU raster work per move;
transient recovery retains the existing fallback/reprobe behavior. Native
results pass their scoped checks; owner live acceptance is pending. B4c is
not authorized by this checkpoint and remains unstarted.

### D080-B4 B4c release semantics - 2026-11-21

Owner authorizes the small final B4 slice. Home is the original unoffset
attached pose retained at first detach; redrag uses current pose without
changing that home. Release center offset <= snap_back_distance returns
with 0.78^(60*dt) mockup decay; residual L 1 <0.4 DIP clears the free pose,
then attached window push resumes. Far releases stay logically detached
even at another border contact. Escape/capture loss share the finite
return. No free state persists to config. Motion uses B4b analytic labels
and conservative regions, exact worker only at settle. Final surface
removal is one populated topology swap; position movement reuses surfaces.
Native p99 exceeded 8 ms during concurrent workspace testing; do not mark
owner-live performance closed. Owner B4c physical and long idle checks
remain pending. Stop here; next dock phase is proposal only.

### Owner next-phase sequencing clarification - 2026-11-21

B4c reviewed/accepted pending owner checks; final B4 implementation closure
requires owner confirmation. Existing D080-B4 numbering is retained. Owner
rejects proceeding to dock pin/reorder/grouping. D1 acceptance comes first,
with returned D1_OWNER_CHECKS evidence and explicitly open D1D packaged live
coverage. Top bar is the next planned feature, not yet authorized for code.
TOPBAR_PLAN.md records proposed slices and unchanged constraints for review.
No new decision number or implicit implementation approval is assigned.
Border/underlay appearance remains unchanged pending clarification of the
ambiguous color instruction and explicit approval of any visual change.
### Owner B4 acceptance and black appearance authorization - 2026-11-21

Owner accepted B4, closing D080-B4 implementation with its recorded limits.
Owner clarified the requested appearance: full border and sections pure
black, with a tiny white underlay like the supplied image. Implement as a
paint-only copy of shared geometry shifted downward by one physical pixel,
white at 14% opacity, underneath opaque RGB 0,0,0. Existing two-pixel input
fringe and bounded strips cover it; native CPU/GPU containment checks pass.
Explicit historical themes keep the old appearance unless frame_underlay
is enabled; shipped/default configs enable the new black treatment.
No geometry math, hit thresholds, crates/features, HWND count, polling or
normal scene lifetime changes. Top-bar planning only; D1 acceptance remains
first and no dock pin/reorder/grouping implementation is authorized.
### Owner appearance refinement - 2026-11-21

Supersedes pure-black fill and one-pixel underlay in the preceding style
slice: owner requests reference-like near-black and a little more thickness.
Use #080808 with a 1.5-physical-pixel downward white underlay at the existing
14% opacity on CPU/GPU. Field math, input thresholds and scope unchanged.

### Owner asymmetric border sizing - 2026-11-21

Owner authorizes thinner top, bottom and right edges, leaving the left
thickest for future content. Initial review values: 12 DIP top/right/bottom,
26 DIP left. Optional per-edge thickness overrides inherit the existing
uniform border_thickness; historical configs preserve uniform output.
Use the same ordered field boxes for CPU/GPU and input, per-edge bounded
bands, cache invalidation and existing minimum-thickness fillet clamp.
Retain near-black/white-underlay appearance, section sizes and B4 lifecycle.
No content feature, new crate/feature flag, HWND or polling introduced.
### Owner Home dock authorization - 2026-11-21

Owner requests left 1.5x current thickness (39 DIP) and a top-left vertical
running-app dock with 64 DIP reserved above for a future icon. Implement one
Home tab as a nested house-icon pill, initially collapsed, expanding down
to current eligible-window icons. Use existing D1 per-window identity,
icon worker and activation behavior. Overflow pages within rail height;
no pins, category logic, reorder/grouping or top-bar content. Fixed content
inside shared border coverage uses existing surfaces and exact region for
content-only changes, rather than changing field geometry. Home state is
per-monitor and runtime-only. D1 physical/packaged acceptance remains open.
### Owner motion, power and temporary taskbar authorization - 2026-11-21

Latest owner instruction overrides the earlier taskbar-visibility prohibition
for reversible suppression only. Use an event-driven, non-rendering helper
of the same executable to re-hide verified Explorer taskbars and restore on
parent stop/death; do not change settings, work area, display or Explorer
process lifetime. Report the helper in whole-app resource measurements.
Stock native power menu is temporary OS UI, not another Awl renderer.
Real Sleep/Shut down/Restart are wired, never invoked by automated tests.

Owner additionally asks left rail 1.5x again: 58.5 DIP, other edges 12 DIP;
centre the existing 31-DIP dock without scaling icons. Animate inner Home
pill to enclose apps as well as the outer pill. Use finite, interruptible
200 ms dock easing and 240 ms visual-offset border entry; retain B4 behavior.
Protect replacement controls from normal/maximized-window exclusions in
replacement mode, without OS reservation; retain fullscreen yield. Keep D1
and live taskbar/power/long-idle checks honest and open pending owner results.

### Owner selection/motion and edge auto-hide authorization - 2026-11-21

Use the supplied video for expanding/selected capsule motion, preserving
Awl's near-black palette. Home is the current sole selectable dock section;
give it a finite neutral selection highlight with the existing eased nested
pill. Do not infer new categories, pin/reorder/grouping or top-bar approval.

Owner explicitly supersedes the protected-left policy: all covered border
content now yields to eligible window bounds. Hardware cursor contact at a
monitor edge reveals that edge, including over fullscreen; retain it while
using its controls/capture/power popup and ease closed after leaving. Use
the existing shared field with eased window/coverage clipping, fixed GPU
surfaces, conservative motion input and latest-only exact input at settle.
The notification-only low-level mouse hook ignores injected events and
never intercepts input. No polling, Windows work-area/settings mutation,
new dependency/feature or rendered HWND. Physical acceptance is owner-run.

### Owner filtered sections and animated hover authorization - 2026-11-21

Owner explicitly adds Media/video, Music/note, Games/controller and
Social/chat capsules; empty category sections disappear. Home keeps every
running entry while categories reference the same global activation slots.
Only one selected section; animate its predecessor closed as it opens,
reflowing following capsules. Retain Awl colors, add finite 120 ms hover and
200 ms selection/geometry, widen inner pills 29 DIP around fixed 23 DIP icons
and outer 35 DIP without changing the 58.5 DIP border.

Use existing process/package identities with an offline catalog and bounded
game-path hints, never window titles, browser content or installed-app scans.
Unknown/ambiguous applications remain in Home. No OS-wide app-category
guarantee, category persistence, pins, manual reorder or top-bar work is
implied. Preserve one rendered HWND, event-driven idle, auto-hide, existing
surface swaps and visual-offset drag; no crate or Cargo feature added.

### Owner wider pills, growing app icons and travelling hover - 2026-11-21

Owner requests additional inner spacing, actual icon growth when a section
opens, and hover that moves from the previous target to the new one.
Use inner 35/outer 41 DIP at the current rail width, preserving 23-DIP icons
and the 58.5-DIP border. Grow/fade icons over 180 ms after their rows begin
revealing. Use a single interruptible 160 ms hover rectangle and 120 ms
entry/exit fading, retaining Awl colors. Following capsule geometry still
uses the existing 200 ms accordion easing. Hit testing follows animated
rectangles and excludes zero-scale icons; activation slots stay global,
while filtered-row hits carry category context for correct hover targeting.
No new crate/feature, polling, HWND, field math or scene lifetime change.

### Owner Pinned and animated power fallback authorization - 2026-11-21

Owner explicitly adds a Pinned dock section from Windows taskbar pins,
superseding the prior pin-feature deferral for this import/launch scope.
Read shortcut metadata and watch filesystem notifications without changing
Explorer pins/settings. Preserve arguments by opening the original shortcut;
focus an existing verified matching window when identity permits. Unknown
or argument-specific targets remain launchable. Taskbar folder coverage and
alphabetical shortcut ordering are limitations requiring owner verification;
no undocumented registry parsing or complete Windows 11 mirror is claimed.

Replace the temporary native popup with three toggled, animated action
icons. Use existing real Sleep/Shut down/Restart requests only on physical
press/release. The dock can shift upward into its reserved top space; when
that cannot fit, show a runtime bottom-left Section. Reserve one of the
existing 32 section slots and its fixed strip envelope, rather than rebuild
surfaces during normal opening. Reuse B4 drag/capture/snap-home semantics;
closing a detached power panel returns it before retracting the controls.
Power opening reveals the left lane so its controls remain accessible.
No persisted state, new dependencies/features, rendered HWNDs or polling.
Native tests never invoke power actions; physical acceptance remains owner-run.

### Owner circular dock refinement - 2026-11-21: gate failed, stopped

Owner requests circular selection/hover and matching spacing. Implemented
square35-DIP collapsed headers,40-DIP app-row pitch and actual equal-radius
ellipse drawing for circular backgrounds, retaining moving hover and growth.
Workspace failed the unchanged short-display Pinned no-overlap assertion.
Do not accept this build or relax that gate; compact layout needs to account
for overflow navigation/padding. Native motion/idle passes are scoped and
do not override the failure. See DOCK_CIRCLE_REPORT.md.

### Owner circular dock narrow repair - 2026-11-21

Reserve the selected section's overflow controls/padding and at least one
usable row, plus headers/gaps and power clearance, before choosing full
layout. Otherwise reuse the existing compact Home/Pinned fallback. Preserve
35-DIP circular headers, equal-radius highlights during travel, 40-DIP row
pitch and 23-DIP icons; do not relax the original no-overlap assertion.
The requested height/DPI/reachability matrix and all frozen regression gates
pass; the earlier STOP is resolved. Native harness evidence is separate from
owner physical/live acceptance. See DOCK_CIRCLE_REPORT.md. No next phase begun.

### Owner dock artwork/divider/hover refinement - 2026-11-21

When shortcut artwork extraction fails, load its ShellLink and try AUMID or
target artwork, retaining the shortcut as the launch target. Add a subtle
divider using the existing expanded-header gap. Owner now requests slight
hover stretch during travel: leading edge uses 140 ms, trailing edge 200 ms,
then both settle to the circular destination. This supersedes equal-radius
travel only; settled/active circles, compact gates, sizes and power remain.
Frozen regression checks pass; live owner-specific pins/visuals remain open.
See DOCK_POLISH_REPORT.md. No new dependency, feature flag or Git operation.

### Owner hold shutdown/status controls - 2026-11-21

Replace shutdown click activation with a continuous three-second hardware
hold and red ring; preserve sleep/restart clicks. Cancel on release, target
exit, Escape, capture or foreground loss. Dismiss power on outside physical
presses without consuming delivery, and on foreground change. Add a compact
status pill above power with the same hold gesture for Settings.
Owner explicitly approved Devices_Radios, Networking_Connectivity, System_Power,
Foundation and Foundation_Collections on the existing Windows crate. Use
notifications plus device-change refresh, no idle polling, SSID/device-name
logging or extra rendered HWND. Reserve status space in runtime compact
layout; preserve existing status-disabled fixture geometry/assertions.
Frozen checks pass; real power operations were not tested. Physical/live
acceptance remains owner-run. See SYSTEM_CONTROLS_REPORT.md.

Owner vertical status correction (2026-11-21): replace horizontal arrangement with stacked glyphs. Existing no-overlap gate failed; stop under AGENTS.md. Inline-power vertical clearance must be corrected in an authorized follow-up, without relaxing assertions.

Status clearance follow-up (2026-11-21): owner authorized narrow repair and checks. Use actual status bounds for inline clearance, preserving 8-DIP separation and assertions. Height/DPI gate passes; formatting fails, so stop without accepting repair or advancing scope.

Status clearance repair continuation (2026-11-21): owner accepted the repair
solution and authorized remaining checks after formatting STOP. Applied
rustfmt wrapping only. Preserve actual-bound inline clearance, 8-DIP gap,
fallback and every original assertion/threshold. All frozen automated gates
pass; owner physical/live acceptance and full-shell idle/leak remain separate.
No new scope or architecture; see SYSTEM_CONTROLS_REPORT.md.

Owner status/restart refinement (2026-11-21): Restart adopts the existing
three-second captured hold instead of click activation; Settings rings become
white while power-action rings stay red. Replace overloaded numeric status
values with typed states so local/constrained Wi-Fi cannot claim internet and
charging/absence are explicit. Show a plug only with confirmed external power;
Bluetooth glyph describes the radio, not device connection. Existing event-driven
worker and subscriptions retained, including power-supply notifications and
teardown; no new dependencies/features/architecture. All frozen automated gates
pass; physical/live acceptance remains separate. See STATUS_ICONS_REPORT.md.

Owner hover detail slice (2026-11-21): implement one 500-ms dwell detail per
monitor with shared section geometry and existing B4 dragging; one-shot native
wake preserves idle scheduling. App display names and connected SSID are UI
only, with synthetic evidence and unavailable fallbacks. Stronger hover stretch
used 100-ms lead/280-ms tail. Existing settle assertion failed at 260 ms; stop
without relaxing it. Slice unaccepted; a narrow follow-up must preserve the
existing settle window. Details and evidence: HOVER_DETAILS_REPORT.md.

Owner narrow hover repair and freeze (2026-11-21): preserve existing section
settle assertion; bound leading/trailing hover to 80/180 ms and amplify the
instantaneous velocity-derived extension (gain 1.6, cap 48 DIP), rather than
lengthening the tail. Constants documented in ui_motion.rs and hover report.
All final frozen gates pass, including 121 workspace tests, native growth/drag/
zero idle, 20 recoveries, 8 identical legacy exports and a fresh offline release.
Production scene counters measured at requested physical resolutions/DPIs;
24 MiB per monitor proposed only, no reserve/design change or enforcement.
One synthetic review image and consolidated OWNER_VERIFICATION.md prepared;
trace accepts explicit exe/config, syntax only validated. Git read-only.
FEATURE FREEZE now applies: no new features until owner verification finishes
and the owner authorizes next scope. Full-shell/D1 live gates remain separate.

Owner text refinement (2026-11-21): within feature freeze, owner explicitly
requests vertically centred hover-detail text, section width fitted to text and
no .exe suffix on displayed app names. Use DirectWrite glyph metrics rather than
character counts; retain existing fixed reserve with pixel-fitted ellipsis,
10-DIP body padding and CPU/GPU detail styling. Trim only terminal .exe without
changing identity/launch paths. All refinement gates pass (122 tests, native
fit/growth/drag/idle, 20 recoveries, eight identical legacy images, format and
fresh release). Feature freeze remains until owner verification/authorization.
See HOVER_DETAILS_REPORT.md and updated OWNER_VERIFICATION.md.

Owner dwell timing adjustment (2026-11-21): reduce detail delay to 0.2 seconds
through DWELL_SECONDS; preserve growth/hover/action-hold timing. Update boundary
fixtures and owner checklist. Targeted timing and native idle checks, formatting
and offline release pass. Feature freeze remains; no new feature scope.

Owner clock/status slice (2026-11-21): enlarge status controls to dock scale and
add reference-style local date/time above them. Use existing HWND with one-shot
minute-boundary timer and time/settings notifications, no new dependencies or
features. Responsive clock hidden below 560 DIP to retain app reachability.
Existing separation gate failed because short-layout spacing and motion reflow
spacing disagree. Stop; do not weaken assertions. No accepted clock/status
release, further gates incomplete. Pending root-HWND timer-rebind review and
clock-aware idle interpretation remain owner-visible. See CLOCK_STATUS_REPORT.md.

Owner idle decision (2026-11-22): explicitly authorize clock-aware full-shell
idle acceptance. Run two 300-second intervals: clock disabled remains strict
zero presents/commits; clock enabled permits only exclusive minute-boundary
updates, bounded by boundaries crossed times the measured per-update P/C cost.
Calibrate before the interval, account for every output delta, reject mixed,
duplicate, wrong-cost and unaccounted updates. Print both verdicts. No relaxation
of strict run or existing geometry/assertion gates. Add clock_enabled config and
rebind clock timer on replacement recovery HWNDs. Feature freeze resumes after
this authorized repair. Details: CLOCK_STATUS_REPORT.md.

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
Dark-theme release validated by targeted palette/preview checks; target/dark-wallpaper-build built successfully offline.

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

2026-11-27 — Owner authorized right-edge volume/brightness and smaller left-bar
artwork. Use existing rendered overlay and section field; event-driven native
workers with coalesced writes. Unsupported brightness is disabled rather than
controlling another monitor. Preserve hit geometry and existing assertions.
Managed wallpaper reveal reduced from 1200 to 900 ms; loading time excluded.
Clock weekday/date retained, HH/MM and am/pm reduced. See QUICK_CONTROLS.md.

2026-11-27 — Keep slider thumbs significantly lighter than filled tracks; use
finite hover/drag easing without idle animation. Shrink only clock date number
for this refinement; preserve other clock sizes and all hit geometry.

2026-11-27 — Owner requested no closed-panel bulge and full-height activation.
Use shared section bounds for CPU/GPU retraction and shared section half-height
for the native trigger and core input. Preserve other clock text sizes.

2026-11-27 — Owner authorized 20% smaller left UI, reference-style status glyphs,
and approximately 90% opaque frosted border. Scale the runtime shell layout as
one unit, keeping hit geometry and motion together, preserving existing core
fixture assertions. Request native Windows 11 acrylic on the same overlay;
retain 90% tint when composition policy suppresses blur. Preserve physical
560-DIP clock visibility cutoff and legacy opaque rendering defaults.

2026-11-27 — White-center regression overrides prior acrylic decision. Do not
apply a system-wide backdrop material to the monitor-sized shell HWND. Its
transparent center must expose wallpaper/apps. Use DWMSBT_NONE on all new
windows; retain 90% border surface tint. True blur is deferred until it can be
clipped to the actual rendered geometry and verified on desktop.

2026-11-27 — Owner requested narrower actual left rail with unchanged controls,
larger clickable logo and click vibration. Use 46.8 DIP in shipped profile, retain
existing element scale, expand logo rectangle and finite paint offset. Owner
explicitly approved geometry-clipped blur prototype. Use lower Windows Composition
target on same HWND; keep full-window system backdrop NONE. Hidden API/geometry
success is not visual blur certification or permission to ship unverified blur.

2026-11-27 — STOP host-backdrop approach. Owner result: center sharp, flat dark
border tint with no visible blur, no artifacts, fixture closes. The host-backdrop
prototype FAILED the visible-blur gate on the owner's machine. Likely inactive-
window fallback, NOT CONFIRMED. Keep test-only; do not enable its dev-only Windows
Cargo features or windows-core reference in production. No accent-policy hacks.

Owner authorized a different, wallpaper-only prototype: documented read-only
IDesktopWallpaper acquisition/placement, WIC bounded decode, worker-thread D2D
Gaussian blur, existing field-coverage strip shader sampling, bounded per-monitor
textures. No new compositor layer, capture, readback, settings writes or polling.
No additional windows crate feature is needed: current production Shell, Imaging,
Direct2D/Common, Direct3D11 and DXGI/Common already expose the required APIs.

2026-11-27 — STOP wallpaper-only prototype on failed disabled-feature legacy gate:
bottom-pushed-120 CPU output not byte-identical to frozen hover-final baseline.
First case bottom-attached-96 passed; remaining six legacy cases not run. No
rescue machinery or relaxed assertions. Cause unconfirmed, owner review required
before further work. Feature remains off in the normal profile. New offline build
exists but is unaccepted. Host-backdrop rejection remains in force.

2026-11-27 — Legacy investigation resolved the wallpaper-blur stop. My prior test
invocation omitted --window-fixture for bottom-pushed-120. Its existing frozen
windows.json changes window-bite/straight-edge geometry. Retained pre-blur and
compiled-disabled blur executables produce the exact same mismatch without that
input and reproduce the frozen hash with it. No earlier owner-approved slice is
implicated. Added a complete-input comparison runner; fresh source build passes
CPU 8/8 against frozen CPU images, GPU 8/8 against the pre-blur GPU control, plus
pre-blur CPU 8/8. No baseline/threshold or production code changes. Details/diff:
LEGACY_BLUR_INVESTIGATION.md. Stop/report before the already-authorized amendments,
including stronger blur. Host-backdrop approach remains stopped.

2026-11-27 - Owner put wallpaper-blur amendments and increased blur on hold.
Authorized a new simple bottom app-search section instead. Reuse the existing
field, overlay and event-driven renderer. Use the installed AppsFolder catalog,
read off the UI thread, never execute query text. Bare Windows tap replaces Start
only while this process runs; preserve Windows combinations through ordered
replay after returning foreground focus. No new Cargo features/dependencies or
additional rendered windows. See APP_SEARCH.md for acceptance and owner checks.

2026-11-27 - STOP app-search slice on existing edge-coverage assertion failure.
Bottom reveal now covers the unrelated right-edge fixture sample. Preserve the
assertion; do not ship or label a new build validated. Native/idle/preview/legacy
and fresh release remain pending. Wallpaper-blur work stays on hold. Full result
and reproducible blocking test in APP_SEARCH.md.

2026-11-27 - Owner authorized narrow app-search geometry repair, unchanged
assertion, 300ms edge dwell blocked by covering windows/revealed taskbar, native
quit/Escape safety and keyboard-hook hardening. Owner additionally approved a
bounded two-event native forward for the first Win chord, no keystroke queue or
logging. That rewrite remains pending. Repair attempt STOPPED: geometry test
1 passed/3 failed; split window pieces violate unique lifecycle order and the
cross-edge guard narrows the 640-DIP centered search span. No assertions or
baselines changed. Remaining gates/release not run; see APP_SEARCH.md.

2026-11-27 - Owner-authorized geometry repair passes unchanged gates. Give split
window coverage a real creation_id plus deterministic piece_index and sort/validate
that full tuple. Legacy constructors use index0. Preserve every assertion and
window budget. Remove blend-radius inflation from search's cross-edge guard;
horizontal actual-rail guard is symmetric and actual depth follows growth.
Native synthetic span log confirms640x300 has60/60-DIP insets. CPU8/GPU8 frozen
comparisons byte-identical after fresh offline release. Record mask-key approach
as proposal only: native Win-down/chords pass, fixed bare-release mask batch,
no enablement until native ordering/Start and failure gates pass. Broader hook
safety and300ms/taskbar-aware dwell are still pending, not declared complete.
Evidence, exact build command/hash, file list: APP_SEARCH_REPAIR_REPORT.md.

2026-11-27 - Owner requested proper search icons, focused input with caret, and
95% border. Use original enumerated Shell item for namespace artwork, retaining
existing icon decoder/resource ownership and bounded off-UI worker. Input focus
is actual foreground/keyboard focus, not cosmetic unconditional selection.
Choose a steady caret to preserve static idle0/0; no blink timer or key logging.
Set95% explicitly in config/awl.toml; do not enable wallpaper blur or rewrite
legacy parser default/assertions/prototype profiles. Native artwork64/64;
workspace/format/native idle/CPU8/GPU8/fresh offline release pass. No assertion,
threshold, baseline, dependency or Windows feature changes; Git read-only.
Stop/report for this slice. See APP_SEARCH_VISUAL_FIX.md.

2026-11-27 - Owner authorized search row/actions/motion changes and explicitly
approved the input-eye Hidden apps view for restoring entries. Use independent
heart/eye hitboxes from shared row geometry; no app launch from those actions.
Favorite-first ranking and hidden filtering use stable AUMID/canonical target;
persist choices only in Rust dev local prefs, no query history. Filled hearts
and slashed eyes convey states. Taller52/48-DIP rows;36-scalar name cap plus
pixel ellipsis. Remove only focus outline, retain fill/caret. Reuse shared hover
lead/trail/amplitude tuning;<=180ms settle and dt0 reversal continuity tested.
All slice gates passed, including byte-identical CPU8/GPU8 and fresh offline
release. Stop/report; no new dependency/feature or baseline/assertion changes.
Details: APP_SEARCH_FAVORITES.md. No Git writes.

2026-11-27 - Owner requested opaque border, gentler search hover, animated
favorite/hide and short app descriptions. Set normal tint1.0; use82/18 border/hover
blend. Keep hidden apps logically excluded immediately; animate only outgoing
noninteractive decorations and live row geometry, with bounded finite icon and
row transitions. Read descriptions locally/off UI; no fabricated marketing text.
AppsFolder alone exposed0/183 useful strings, so add bounded Start-menu shortcut
comments/local target properties, unambiguous names only; final77/183. No web
queries for app identities, settings writes or new features/dependencies. Cache
fitted labels to avoid repeated measurement during motion. All slice gates pass;
stop/report. APP_SEARCH_POLISH.md contains evidence/build/file list. Git read-only.

2026-11-28 - Owner requested automatic typing focus for both search opening paths
and pointer-leave dismissal only for bottom-edge sessions. Retain a per-session
opening source, use shared global fitted bounds for leave/outside/activation,
and never replace an open keyboard session through later edge contact. Reuse
native move/leave wakes; no idle polling or new hook. Allow native mouse
activation only during search, attempt foreground focus immediately plus once
deferred, show generic click hint if denied; no forced foreground tricks.
Existing focus-loss/Escape dismissal retained. New tests cover source policy,
four DPIs, offsets, odd physical widths, native focus/text/capture cleanup.
All narrow-slice gates pass: workspace178, format, native idle0/0, fresh offline
release, CPU8/GPU8/pre-blur CPU8 byte identity. Owner physical checks pending.
No assertions/baselines/dependencies/features changed; Git read-only. Stop/report.
APP_SEARCH_ENTRY.md. Existing hook safety, dwell and blur work stays pending.

2026-11-28 - Owner requested app-search wheel scrolling, chronological favorite
order and downward filtered-result reflow with bounce. Draft preserves existing
JSON array order and appends newly favorited identities; old click chronology
cannot be recovered from previously sorted files. Bottom alignment plus immediate
reflow fails the retained departing-decoration hit assertion in first core gate.
STOP without changing assertion or running later gates/release. Proposed next
repair: finish departure fade before downward landing motion; retain continuous
retarget and finite settle. APP_SEARCH_SCROLL.md records failure and changed files.

2026-11-28 - Owner requested sideways removal followed by downward landing and
content-fit section height. Draft80ms side exit/110ms drop; hold height and live
row movement during exit, use animated bounds for section depth/reserve and
dismissal. First amended core gate10pass/1fail; all retained tests pass. New
exact zero-time reversal test exposes ~0.000061px rounding from polynomial at
t=0. STOP without changing assertion. Propose return current value on dt<=0;
no repair after failure. No later gates/new release or Git writes.

2026-11-28 - Owner authorized preserving exact position at zero elapsed time.
RowEase returns existing active state without polynomial evaluation for dt<=0;
exact reversal assertion stays unchanged and passes. Retain80ms side exit then
110ms landing bounce/content-fit resize, with fixed nominal texture capacity
and animated bounds shared by shape/reserve/input. Final gates pass: core11,
workspace182/69ignored, format, native focus/text/capture, fitted preview/stable
IDs/zero rebuilds+empty commits,10s idle0/0, fresh offline release and CPU8/GPU8/
pre-blur CPU8 byte identity. Privacy-reviewed generated-only preview. No changes
to baselines/assertions/dependencies/features; Git read-only. Stop for owner
verification. APP_SEARCH_SCROLL.md. Existing older hook/dwell/blur work pending.

2026-11-28 - Owner requested matching reference drop/bounce and resize. Reviewed
clip before tuning: panel-top overshoot and springy row landing, fixed input.
Use60ms side exit,150ms finite normalized damped response for rows and panel top;
no idle spring tail. Side exit gates downward collapse; upward page replacement
can move concurrently. Clamp visible top against live rows to prevent clipping.
Exact zero-time position and all existing assertions retained. Core12/workspace
183pass69ignored, format, native motion+fit+focus/cleanup/stable surfaces/idle0/0,
fresh release and CPU8/GPU8/pre-blur CPU8 byte identity pass. Generated-only preview
privacy-reviewed. No dependency/feature/baseline/Git writes. Stop for owner visual
comparison; no claim of exact source-curve equivalence. APP_SEARCH_REFERENCE.md.

2026-11-28 - Owner reported Win/edge search focus depending on prior session.
Repair local focus lifecycle rather than retain old focus: apply NOACTIVATE
changes with FRAMECHANGED; acquire foreground before SetFocus; clear local focus
on end. Always one session-tagged post-opening verification and follow native
WM_ACTIVATE/WM_SETFOCUS. Reject stale focus-loss/retry/result events so a reopened
session is not controlled by the prior one. No injected activation keys, input
attachment, polling or new timer. OS foreground denial remains an honest generic
click hint. New native visible/hidden/no-retained-focus/opening-reset/stale-request
regression passes; workspace183/70ignored, format, original focus+capture,3-cycle
unarmed teardown, native motion/fit/idle0/0, new offline release and CPU8/GPU8/
pre-blur CPU8 byte identity pass. Same-thread synthetic native tests do not prove
all cross-process hardware permissions. Stop for owner check. No assertions,
baselines, dependencies/features or Git writes. APP_SEARCH_REFOCUS.md.

2026-11-28 - Owner requested custom app descriptions and full default app search.
Use versioned editable JSON beside selected config, parsed in app layer through
existing catalog worker callback; reuse existing serde_json dependency. Bound
file/entries/text; preserve invalid edits, use metadata+generic warning on error.
Update description revision for label caches. Blank/loading uses full height and
default favorites-then-alphabetical list; resize only on nonblank queries. Existing
fit-only fixture explicitly enters a query; assertions unchanged. Core13/workspace
188pass70ignored/format/native fit+custom text/native motion+idle0/0 pass. Native
focus gate fails unchanged assertion: Native focus refused on dedicated fixture.
Focus implementation untouched; exact cause not established. STOP without retry,
repair or later gates/new release. Propose bounded focus acquisition investigation.
APP_SEARCH_DESCRIPTIONS.md. No dependency/features/baseline or Git writes.

2026-11-28 - OWNER DECISION: native_search_focus_for_both_origins and
native_search_reopen_without_retained_focus are OWNER-RUN gates in a normal
interactive session. Owner reports both PASS: origins=2 text_route=foreground_window
capture_cleanup=true interception=false; origins=2 scenarios=4 retained_focus=false
deferred_reacquire=true stale_retry_ignored=true. The prior sandbox refusal was
environmental, not a product regression. Focus gate CLOSED for this custom-
descriptions/default-list slice. Keep assertions unchanged; do not rerun these
foreground gates in the sandbox or turn them into unarmed-hook certification.
Continue authorized order: new offline release, CPU8/GPU8 identity, generated-only
privacy-reviewed preview, keyboard/dwell/safety audit and owner checklist.

2026-11-28 - Resume on master at 56a2a53. Owner reaffirms feature freeze outside
the search slice; strict gates concern input correctness, crashes/leaks and idle,
while visual acceptance belongs to the owner. No new crates or windows features
without asking and naming the feature. No personal titles, app names, SSIDs,
queries or descriptions in logs/evidence; generated fixtures only. No real power
actions in tests. D016/D075 taskbar policy and the minute-aligned single clock
timer/recovery plus two-run idle decision remain in force. System stats are
opt-in and at most 1 Hz while visible. No Windows settings/work-area changes.

Blur stays ON HOLD: Wallpaper Engine source first, fade near windows,
dominant-colors mode, live-capture research and the blur_radius texture-versus-
screen-pixel units question are pending owner direction, not authorized search
work. The old bottom-pushed mismatch was subsequently resolved by the recorded
complete-input investigation; preserve both historical results.

Process: maintain docs/HANDOFF.md at the end of every turn with slice, last
completed step, exact next step, open owner gates, branch and commands. Step 0
finds clock/status and blur source already committed in master via 916e058;
there is no local wip/clock-status ref. Clock's dedicated verification report
still stops at the native category gate; this is not full clock acceptance.

2026-11-28 - Owner says continue after the source-safety audit found the existing
queued replay, immediate edge activation and retained recovery hook. Continue
the already-authorized bounded first-chord rewrite and 300 ms blocked-edge dwell;
preserve existing acceptance assertions. The preceding fresh offline build in
search-handoff-build passed CPU8/GPU8/pre-blur CPU8 and the generated six-frame
preview was privacy-reviewed. These results precede the input amendments.

2026-11-28 - STOP at frozen workspace gate, without repairing/retrying: E0277 at
main.rs:2532, boxed resume_input error cannot convert to the Windows error
required by the event-loop closure. Core15, tracked blocker1 and format passed.
Existing core assertions retained; new tests exercise production BareWin/dwell.
Native teardown checks were translated to replacement thread-local router and
Win-only forwarding state, adding a zero-native-HOOK requirement; no cleanup
criterion relaxed. Ignored native tests compiled in platform-only run but were
NOT executed. No later native/release/identity gates or amended acceptance claim.
Hardware checks remain owner-run; source incomplete, no Git writes.

2026-11-28 - Owner clarifies stop applies to failed acceptance gates (tests,
parity, idle, input, image identity), not compile/type/borrow errors during
implementation. Fix compilation and continue without prompting. Convert the
resume_input error at the existing platform boundary with a fixed non-sensitive
message. Preserve target/search-handoff-build and its exact CMD command as the
last validated pre-hook build; final hook release uses NEW target/search-hook-final-build.
Existing acceptance thresholds remain frozen; native armed lifecycle is allowed
where available, with no hardware key injection or personal desktop capture.

2026-11-28 - Search keyboard/dwell implementation and available software checks
complete, owner hardware acceptance OPEN. Fixed error conversion at the existing
platform boundary using a constant non-sensitive message. Combined tap/chord
control into one atomic snapshot so a later chord cancels pending opening; no
key history. Escape releases native input before controller animation. Quit
explicitly suspends input before exit work/HWND destruction; Search drop removes
the hook before worker destruction on error paths. Recovery removal/reinstall
wiring retained. No dependencies/features/threshold or architecture changes.
Workspace191/format, unarmed3/armed3 lifecycle, four unarmed synthetic native
quit/shutdown/emergency/Escape scenarios, search native motion/10s idle0/0 and
NEW offline release search-hook-final-build CPU8/GPU8/pre-blur CPU8 pass. All14
generated preview frames privacy-reviewed. Physical input/Start/taskbar/launch,
end-to-end renderer recovery with active search and full-shell idle remain
explicitly outside those fixture claims. Keep last validated pre-hook directory
and command untouched. No Git writes; stop/report at search boundary.

2026-11-28 - Owner reports search launches fail for multiple installed apps from
both click and Enter. Authorized scope: fix that shared launch path only. Every
release report and HANDOFF must include its exact Command Prompt start line.
Current code hands a desktop-absolute Shell parsing identity to file-oriented
ShellExecuteW after attempting packaged activation even for desktop IDs. Use
the selected IShellItem's registered default command through IContextMenu,
already covered by current Windows features. No new feature/crate or architecture.
Freeze tests before measurement: invalid targets return only fixed generic error;
generated shortcut launches dedicated helper and preserves its argument/Unicode
path, receipt within5s; first32 live AppsFolder entries resolve default commands
without launching, counts only; workspace/format; new offline search-launch-fix-build,
CPU8/GPU8 unchanged; existing static search idle. No installed-app launches in
automated tests, no settings/registry/work-area changes or personal evidence.

2026-11-28 - Launch repair STOP at native acceptance gate. Invalid-target fixed
error test PASS; generated shortcut/helper actual launch PASS (arguments and
Unicode/space path preserved). Read-only native_apps_folder_default_commands
then FAILS while resolving the frozen first32 catalog entries: HRESULT0x80070002,
file not found. No identities exported or installed apps launched. The exact
failing internal Shell step/cause is unconfirmed; no added diagnostics, repair,
retry or later gates after failure. No release built. Do not present source as
a working installed-app fix. All prior builds/commands preserved; every future
release report must include its start line. Git remains read-only.

2026-11-28 - Owner authorizes diagnosis first and up to three distinct bounded
launch fixes. A targeted bug reproduction is not a stop gate; stop after three
failed fixes or unrelated acceptance failure. AGENTS updated. Diagnosis logs
only kind, equality/normalization booleans, API, HRESULT and counts, never names,
paths, AUMIDs or queries. Check display transformation leakage, rebuilt identity,
then API/namespace handling in that order. Preserve exact enumerated identity.
Frozen final gates: generated three-kind identities byte-identical through the
production name handling; read-only mixed live sample >=20, all resolved through
SHCreateItemFromParsingName, success/failure counts by kind; existing workspace,
format, generated-only launch fixture, static idle and CPU8/GPU8 unchanged.
Real installed-app launches stay OWNER-RUN. NEW release target:
target/search-launch-identity-build. No crate/Windows feature additions authorized.

2026-11-28 - Diagnosis before fixes:96 entries,32 per kind. Stored identities
equal enumerated bytes for all96; every normalization/rebuild flag false.
Direct SHCreateItemFromParsingName: desktop_brace32 failures, packaged32 failures,
other20 failures/12 successes; failing HRESULT0x80070002. Original item context
binding succeeds96/96. Thus display formatting/reconstruction are ruled out in
this sample; wrong parsing namespace is the bounded next hypothesis. Attempt1:
direct exact identity first, then AppsFolder-relative resolution preserving the
stored string; packaged activation only for AUMIDs containing '!'; default Shell
dispatch, then the owner-approved Explorer namespace fallback if dispatch fails.
No PIDL/new Windows feature required. Raw parsing failures remain reported,
separately from final resolved target success; no installed-app launches in tests.

2026-11-28 - Attempt1 succeeded; no attempts2/3 needed. Live mixed resolution
passes96/96,32 per kind, zero final failures. The sorted live sample reports raw
desktop parse failures32 desktop_brace,26 other,32 packaged, all resolved by
the AppsFolder-relative lookup. Baseline diagnosis used enumeration order;
final sample uses sorted catalog order, both bounded32 per kind. Post-fix audit
again finds all96 stored identities byte-identical, no normalization/rebuild,
and all default-command wrappers succeed. Previous first32 default-command gate
now passes unchanged; generated shortcut actual launch still passes. Generated
four fixtures cover the three requested identity kinds plus double backslashes.
Workspace193/0failed/76ignored, format and native10s idle0/0 pass. Fresh release
and legacy image comparisons pending. No real installed-app launch certification.

2026-11-28 - Launch repair software checks complete on attempt1. Fresh offline
release in NEW target/search-launch-identity-build completed2m10s. CPU8/GPU8 and
pre-blur CPU8 byte identity PASS on that exact binary. No product source change
after release. All14 synthetic idle-fixture frames privacy-reviewed; no UI design
change or personal capture. AGENTS now permits up to3 targeted bug fixes and
still stops on unrelated acceptance failures. Real desktop/packaged launches
via click and Enter remain OWNER-RUN; packaged activation and Explorer fallback
were not exercised on real apps. No identity-bearing diagnostic output, new
dependency/feature, OS mutation, power operation or Git write. Preserve earlier
release directories and exact commands. Stop at the search-launch slice boundary.

2026-11-28 - Owner authorizes full-edge reveal clipping bug fix. Covering-window
reveal reserves currently leave guarded end caps which clip dock/system/power
content. Freeze zero coverage mismatch/full production-control coverage and
unchanged midpoint/search isolation, native exact/input/idle, workspace/format
and CPU8/GPU8 before measuring (EDGE_REVEAL_REPAIR.md). Active rails may own their
shared corners; wider panel reserves stay guarded. Replace the earlier
rectangle-only ban on all corner overlap with this explicit full-span contract;
retain existing field/input midpoint assertions and all numeric thresholds.
Preserve native taskbar influences rather than carving them during reveal,
reusing Tracker's existing D075 policy. One shared CPU geometry source, no new
dependency/feature/HWND or architecture. Up to3 bounded fixes. Owner screenshots
stay outside repo/evidence; generated fixtures only. New release target:
target/full-edge-reveal-build; report its exact Command Prompt start line.

2026-11-28 - Border attempt1 passes original full-rail/control/isolation tests
and native input/idle, but the targeted8-DIP overhang reproduction fails at the
top endpoint. Window pieces outside the monitor gain margin/smoothing and bleed
back into the viewport. Continue attempt2 under the bounded bug-fix rule: derive
outside-only extrusion from existing margin+smoothing+4 when a shared reserve
touches the viewport boundary. Visible reservations/thresholds unchanged. Extend
the covering-window fixtures to8/64-DIP overhang, and native fixture to8 DIP.
No failed unrelated acceptance gate; no baseline, oracle or architecture change.

2026-11-28 - Attempt2 succeeds on all eight geometry tests, including8/64-DIP
overhang; original field/input midpoint and centered search bounds unchanged.
Native generated preview checks production control centers; exact worker checks
full-span endpoints through112 updates with0 rebuilds/empty commits. Marked10s
idle presents/commits remain452/113 (delta0/0). Workspace197/0failed/77ignored and
format pass. Fourteen generated images privacy-reviewed; raw owner screenshots
not copied. Shared corner appearance is intentionally owner visual acceptance,
not a claim of pixel identity to the complete uncovered four-edge frame. Fresh
offline release/CPU8/GPU8 pending; do not start the next checkpoint.

2026-11-28 - Border slice software checks complete after bounded attempt2.
Fresh offline release target/full-edge-reveal-build (2m37s), SHA256
C5EE766F6507EF4F88F01548714A085D8FC934C96F9B4296E0D0D4D3A4152766.
Unchanged legacy CPU8/GPU8/pre-blur CPU8 all byte-identical; receipt hash verified.
No product code changed after release, no earlier target overwritten. Stop at
this slice with owner desktop/taskbar/corner/launch gates open. Preserve the
pre-hook last validated build and all earlier CMD commands in HANDOFF.md.

2026-11-28 - Authorized detail clipping repair; frozen metrics in DETAIL_REVEAL_REPAIR.md before measurement. Reserve the actual current hover detail, preserving taskbar policy and closed coverage. Generated fixtures only.

2026-11-28 - STOP detail slice after native fixed-surface acceptance failure,
4-to5 surface handles at detached transition. CPU geometry10/10 passes; native
idle not reached. No assertion weakening, renderer rescue or additional attempt;
no new release/workspace/legacy checks. Owner direction required before further
work on this unrelated gate. Prior border release/commands remain preserved.

2026-11-28 - Owner-authorized native diagnosis confirms case(a): before and after
reservation have identical rectangles, bytes and allocation timing. Closed/open
attached4; detached5 with one populated swap; reattach4 with second populated
swap. Buffer1416384/1636464 bytes; labels708192/818232. No permanent strip.
The prior unconditional identity/zero-total-rebuild assertion was stale across
B4 detach/reattach. Strengthen to exact4/5/4, one populated swap per transition,
stable phase identities, zero position-only rebuilds and zero empty-root commits.
Keep all coverage/input/idle assertions; no renderer product changes required.

2026-11-28 - Dense native input fixture compared paint centers with GDI integer
coordinates and failed outside-fringe at a rounded edge. Correct the CPU sample
to PtInRegion's coordinate; keep2-pixel tolerance and every assertion. Paint
coverage remains center-sampled. Rerun complete90-case/2430-step matrix; product
and release binary unchanged. This resolves a test-coordinate defect, without
relaxing the region gate or adding renderer machinery.

2026-11-28 - First optimized native lifecycle matrix PASS90 cases/2430 steps,
397.41s,10s static presents/commits11160/2520 unchanged. Exact4/5/4 phase counts,
identities and180 populated swaps across90 cases pass; no empty commits. Added
dense-input assertions keep the same cases/thresholds; complete corrected rerun
pending. Product release remains unchanged, CPU8/GPU8/pre-blur CPU8 pass.

2026-11-28 - Final corrected dense-input matrix PASS90 cases/2430 steps360.92s;
prepared input body raster uses GDI integer coordinates, paint uses centers,
existing2-pixel fringe unchanged. Expected4/5/4 lifecycle, stable phase IDs,
180 populated allocation swaps, no position-only rebuilds/empty-root commits;
10s idle11160/2520 unchanged. Existing edge regression112 updates/0 rebuilds/
empty commits and idle0/0 PASS14.25s. Workspace200/0failed/80ignored, format,
text30/30, fresh offline release and CPU8/GPU8/pre-blur CPU8 PASS.90 generated
frames reviewed. Stop at completed software slice; real desktop acceptance open.
Runtime left-only and absent clock-hover limitations reported, not silently
turned into new product features. AppsFolder read-only resolution96/96 passes;
real launches remain owner-run. Preserve all earlier releases and CMD commands.

2026-11-28 - Authorized Favorites dock plus source-to-detail retention bridge. Frozen gates in FAVORITE_DOCK_BRIDGE.md before measurement. Reuse exact catalog launch identities, existing event notifications and shared layout/field; no new dependency or HWND.

2026-11-28 - STOP Favorites/bridge slice at existing dock height acceptance gate.
The six-category fixture compares full mode against expanded ALL7, causing a
compact classification failure at480DIP. Retain threshold/assertions and stop;
do not silently weaken the test. cargo check/four new focused tests PASS; native
fixture was written before failure observed and remains uncompiled/unrun. No new
release/legacy run. Next requires owner direction on fixture-universe correction
and Favorites-specific coverage. Earlier releases/CMD lines preserved.

2026-11-28 - Owner authorizes dock overflow rule: fit all possible rows, arrows
for overflow, existing Section sideways when no rows fit. Frozen DOCK_OVERFLOW.md
before measurement. Retain old six-category height/clearance/reachability tests;
correct only stale enum-universe comparison. Complete Favorites and bridge slice.

2026-11-28 - Dock rule layout checks PASS, including3-of8 inline then arrows and
zero-row sideways. Original height tests3/3 retain480DIP/clearance/reachability;
fixture-universe assumption corrected under owner continuation. STOP at native
800x300DIP nominal frame: existing search bottom reservation287DIP plus top reserve
consumes opening. New left Section does not alter that axis. No guard relaxation
or allocation rescue, no release/legacy checks; owner direction required on
short-height allocation. All earlier release commands/directories preserved.

2026-11-28 - Owner approves Favorites/bridge drafts and enum-based fixture repair,
empty-hidden Favorites, running-window activation,150ms leave grace and complete
gates. Frozen FAVORITES_FINAL.md. Short-height allocation keeps existing four
surfaces/budgets and exact CPU input; viewport partition only when nominal border
bands cannot fit. No added HWND, dependency, oracle or budget relaxation.

2026-11-28 - Exact input during home UI motion uses existing synchronous CPU
contour/SetWindowRgn path on geometry changes; conservative maximum-section
input supersets violate owner desktop pass-through requirement. Keep fixed GPU
surfaces, invalidate stale asynchronous input completions, retain budgets and
idle event behavior. Higher visible-motion CPU cost is reported; no performance
threshold relaxed. No extra HWND, renderer architecture or geometry oracle.

2026-12-01 - Owner: rename branch master→main (no remote yet), keep the
unmerged codex/b2-raster-experiments branch, commit all outstanding work.
Repo-local core.autocrlf=false so .gitattributes LF rules govern the working
copy; the index was already LF. Reason: CRLF working files produced warnings
on every git command.

2026-12-01 - Owner authorized right-edge panel slice 1 only: pure awl-core
model plus tests, gates frozen in RIGHT_SYSTEM_PANEL.md before code. Design
choices: assigning a setting already shown in another slot swaps the two, so
the three slots stay distinct. Slot file is a versioned plain-text list of
enum IDs (awl-core has no serde; no new dependency). Gesture slop 6 DIP;
open/close commit at 35% of drawer width. While the drawer is open the slim
sliders take no vertical drags. A radio click with Unknown actual state goes
straight to the Settings fallback instead of guessing a target. Cellular stays
Settings-only per the feasibility table.

2026-12-01 - Owner authorized right-edge panel slice 2. Allocation: owner chose
permanent reservation (right strip always sized for the full drawer, like the
left 400 DIP detail), not resize-on-demand, to avoid swap-chain recreation
during pulls. Budget frozen in RIGHT_SYSTEM_PANEL.md before measurement.

2026-12-01 - Drawer width capped at 512 DIP (owner chose cap over raising the
core 512 DIP section-depth validator). Width = one third of the monitor,
min 280, max 512, max width-16. Slice-1 gate 5 amended accordingly.

2026-12-01 - Gate failure during slice-2 native run: at 1280x600 DIP at 200%
the open drawer exceeded the existing 4M contour-sample cap because core
computed an unused text-clip contour for the text-less quick-controls section.
Owner approved a bounded fix: skip that clip only for the quick-controls
section when its label is empty; the label entry is kept (empty clip) so
section/label ordering is unchanged. No cap or threshold changed.

2026-12-01 - Slice-2 design choices: the slim panel's track press no longer
writes on press; it waits for the 6 DIP arbitration (vertical = slider, tap
release = set level, leftward pull = drawer). Drawer opens on the System tab
because notification access is not enabled. Opening a Settings page closes the
drawer. Escape closes the drawer only while a press is held (existing
capture-scoped hotkey); no global keyboard hook was added. Mouse-wheel scroll
is not implemented (pointer layer has no wheel events); the list scrolls by
vertical drag. Sidebar slot icons use Segoe Fluent Icons glyphs for settings
other than Wi-Fi/Bluetooth/Battery, which keep their existing drawn icons.

2026-12-01 - Owner: the side drawer stays open after it is dragged out until
an outside click or a drag back; it does not close when the pointer leaves.
Cause found: right-edge reveal was only retained while the pointer was over the
control rectangles, so covering windows took the frame (and drawer) back.
Fix: an open or closing drawer holds the right-edge contact (hold_reveal).

2026-12-01 - Animation checkpoint 2 authorized by the owner ("fix the lag").
Attempts 1-2: adaptive exact contour traversal (identical polygons). Owner
then chose "draw first, input follows" (attempt 3), explicitly reversing the
2026-11-28 synchronous-input decision ONLY while geometry moves: the main
thread draws from the GPU field and the single latest-wins worker computes
the same exact input (no superset, no simplification); live results newer
than the last live install and not older than any synchronous/settled request
are installed during motion; the final state's result is exact.

2026-12-01 - Owner desktop check: release target/animation-lag-build feels
"smooth now". Owner accepts animation checkpoint 2 by eye, including the
recorded first-frame vsync p95 miss (AGENTS.md: owner judges by eye).

2026-12-01 - Owner bug: the drawer closed right after a pull. Root cause: the
WM_CAPTURECHANGED from releasing our own capture arrives as a pointer Cancel;
with no gesture and the drawer open, the slice-2 handler treated it as Escape
and closed the drawer. Fix: a Cancel without a gesture never closes the drawer
(only an outside press or a drag back does). The slice-2 test that asserted
"Cancel closes an idle drawer" encoded this bug and was replaced by a
regression test of the owner's sequence; Escape-to-close was already known
not to reach an idle drawer natively.

2026-12-01 - Owner bug: open panels cut off by a hard line when a window
covers the screen. Root cause: covering windows are subtracted from the frame
except fixed reveal reserves (right 74 DIP for the slim controls, search
reserve), so wider runtime panels were sliced. Fix: every open runtime panel
(drawer/slim controls, app search, background, power) now keeps its current
extent clear of ordinary windows and opaque cuts, the same mechanism the
detail and category-overflow panels already used. Ordinary border sections
keep their push/yield behaviour. The detail panel already had this protection;
if it still cuts, the cause is different and needs an owner screenshot.

2026-12-01 - Owner: app search must always take the keyboard when it opens,
from any foreground app, until it closes. This reverses the 2026-11-28
APP_SEARCH_REFOCUS "no queue attachment" choice. Cause: Windows refuses
SetForegroundWindow from a background process; opening from a click on Awl
worked because Awl had the last input. Fix: if refused, AttachThreadInput to
the foreground thread, BringWindowToTop + SetForegroundWindow, detach; closing
still returns foreground to the previous app. No injected keys, lock changes
or new privileges. New native cross-process test (generated fixture process
owns the foreground): 5/5 runs, 3 open/close rounds each. The older
native_search_focus_for_both_origins test failed on unmodified code in this
agent environment (Claude app foreground); with the fix its first opening
passes and its second fails when the Claude app re-takes foreground right
after the test restores it. Reported, not loosened.

2026-12-01 - Owner: slim volume/brightness controls sometimes do not open
when pushing the middle of the right edge. Not reproduced in software. Added a
safety rule (a slider hold exists only during a captured gesture; a stale hold,
e.g. a release consumed by search closing, made the panel ignore the edge until
restart; repair is logged as quick_held_repaired) and quick_edge diagnostics
(pointer DIP and decision only, near the right edge, on change).

2026-12-01 - Owner desktop check of target/focus-edge-build: "Both work now"
(search takes focus from any app; slim controls open reliably from the edge).
Accepted by eye. The quick_edge diagnostics stay in place (change-only, no
personal content) until the owner asks to remove them.

2026-12-01 - Owner bug: ~50% of edge-opened panels (slim controls, app search)
slid their content in while the section did not grow, leaving it clipped to a
thin strip. Cause (introduced by draw-first live input): an edge-contact change
raised the live-input floor, discarding the final live region; the overlay
kept its old small window region, which clips visible content. Fix: edge-
contact changes only invalidate pending settle jobs (invalidate_pending_exact)
and never raise the floor; only real synchronous installs/settle submissions
do. Regression test of the submit/edge-change/final-result sequence.

2026-12-01 - Owner: detail usage rings and the X appear only for running apps.
Usage now requires a resolved running process. Favorites no longer match a
window by executable path when that window declares a different app ID
(Android apps share one host executable, so any Android window used to match).

2026-12-01 - Owner: after closing an app with the detail X, the detail panel
closes as soon as the window is gone or hidden (apps that close to the tray),
and stays closed while the pointer remains on that target. A cancelled close
(e.g. a save prompt) keeps it open.

2026-12-01 - Owner desktop check of target/section-fix-build: "All good"
(edge-opened panels grow reliably; detail rings/X only for running apps;
detail dismisses after its app closes). Accepted by eye.

2026-12-02 - Owner approved the revised system-panel mock-up ("Build it").
Drawer max width 438 DIP (owner chose narrower drawer over raising the 512 DIP
section limit) so drawer + attached 74 DIP volume/brightness strip <= 512.
Airplane mode and Mobile hotspot tiles open Settings for now (owner choice;
no public global airplane API, hotspot needs an unapproved capability).
Agent design choice, stated to owner: tray tiles run their action on click; an
Edit/Done button enters swap mode (the mock-up's click-to-swap would have made
Wi-Fi/Bluetooth un-toggleable while in the tray). Slice-1 decision "while the
drawer is open the slim sliders take no vertical drags" is replaced: the
attached strip stays usable while the drawer is open.

2026-12-02 - Owner: drawer swapping becomes drag-and-drop with smooth
animations (Edit/Done removed); tiles started on a tile are tile drags, so the
drawer closes by dragging from a non-tile area or the strip. Wi-Fi tile shows
live connectivity. Usage rings animate (values only after the reveal).
Favorites/Pinned accepted click now opens Home instead of collapsing to none
(supersedes the 2026-11-30 "collapse only" rule).

2026-12-02 - Owner: Hotspot and Cellular must switch directly (Airplane
stays Settings). Cellular = Windows.Devices.Radios MobileBroadband; hotspot =
NetworkOperatorTetheringManager (adds windows feature Networking_NetworkOperators
to the existing dependency, at the owner's explicit request). Settings fallback
on refusal. Drawer interior becomes a lighter inset panel so the frame shows as a
border; clock date text smaller; sidebar pills higher contrast; clock lines roll.

2026-12-02 - Owner polish: clock roll slowed to 0.8 s; only the weekday text
is smaller (day of month restored to 15 px); dock inner category pills lifted
(0.25+0.08 sel, active 0.36) to contrast with the outer pill; presses on the
attached volume/brightness strip no longer dismiss the drawer (the global
press hook now excludes the strip). Owner confirmed the rest of slice 5 works.

2026-12-02 - Owner: whole border becomes frosted glass; owner chose the
wallpaper-snapshot source (no live animated capture, keeps zero idle work).
Wallpaper blur hold lifted for this scope: a running Wallpaper Engine's active
project preview (resolved like the theme worker) is the blur source, else the
Windows still; refresh on wallpaper samples. Enabled in config/awl.toml with
tint 0.6, radius 24, saturation 1.2, grain 0.012 (chosen from a generated preview
grid). Fade near windows, dominant colors and live capture remain on hold.

2026-12-02 — Frosted sections and screen-snapshot frost (owner request).
Sections are drawn with a computed colour/alpha so they show 80% of their own
colour over the frost; nested pills keep half of their parent's frost. The blur
source is a one-shot GDI snapshot, downscaled to at most 512 px and held in
memory only. Owner chose a config switch for capture exclusion:
`source = "snapshot"` marks overlays WDA_EXCLUDEFROMCAPTURE (Awl absent from
screenshots/recordings); `source = "wallpaper"` restores wallpaper-only frost.
Snapshots are retaken only on window-set or wallpaper changes, debounced on the
blur worker thread (300 ms), and never while the border is hidden (taken on the
next reveal instead). No timers run while idle.

2026-12-02 — Drawer redesign from the owner-approved "In-between" mock-up.
The drawer keeps the slice-5 structure (inner panel, three tray slots, nine
choices, drag-to-swap, attached strip) and adds back, from the first mock-up:
section headings, quick state tiles (label and state, arrow when the tile only
opens Windows Settings), and a Settings list (Displays, Personalization,
Windows Update, All settings). Owner asked for an icon-only gear at the bottom
left of the drawer that opens Windows Settings home; it replaces the footer's
"All settings" text button. The attached strip labels each bar with its
percentage; the label room eases in over the drawer's first 40 DIP, so the
slim strip alone is unchanged. Removed items (location, mic, camera, VPN,
DND, night light) stay removed.

## 2026-12-02: frost snapshot is also taken when a panel opens

Reason: the owner saw wallpaper frost over a maximized app. Diagnosis showed GDI capture is correct, but the 300 ms settle capture can land during the Windows open/maximize animation and nothing retook it. The owner's model is "capture when the panel opens". So the first opening after a window or wallpaper change captures at once, and a failed capture keeps the previous snapshot. The settle delay is unchanged.

## 2026-12-02: drawer gear at the bottom right

Reason: owner request.

## 2026-12-02: app search command mode via a `>` prefix

Reason: owner request. Commands live in `awl_core::app_search::COMMANDS` and reuse the app-row layout and ranking. Rows index the command list while the query starts with `>`. Row motion resets when the mode flips, so rows never animate between unrelated lists. Each command's action is an empty stub until its own slice. The fourth command is named "Converter" (the owner said "conversion"); a rename is a one-line change.

## 2026-12-02: wallpaper picker inside the search section

Reason: owner request. Kept to one HWND: the app-search section's span eases to the full monitor width (`app_search::span`), and the section list is rebuilt per frame as before. The startup superset reserve covers the full width; the identity baselines were unchanged.

Wallpaper Engine items reuse the owner-verified `--switch-wallpaper` helper, or start Engine with `openWallpaper` when it isn't running. Local images close Engine's wallpaper on that monitor, then call `IDesktopWallpaper::SetWallpaper` for that monitor only, on a background thread.

The list (paths and Workshop ids only) is stored at `%LOCALAPPDATA%\Awl-Rust-Dev\wallpapers.json`. Thumbnails are cover-cropped by WIC off the UI thread.

The Windows file dialog is a system dialog. The search session is ended around it, and clicks made inside it are dropped.

No new crates. Added `windows` features: `Win32_UI_Shell_Common`, `Win32_System_DataExchange` and `Win32_System_Memory`. Steam library discovery was moved into `wallpaper_theme::steam_libraries`, with the same behaviour.

## 2026-12-02: plain Engine switch from a still wallpaper; picker height one third

Reason: owner report. Local → Engine failed in the helper ("Current wallpaper selection unavailable"). With nothing to freeze or replay, the helper now cancels the reveal and switches plainly; the border's palette wipe still runs.

The picker panel is h/3 (minimum 180 DIP, capped at the search maximum of 440, because the field's depth limit is 512). Cards scale uniformly to fit.

## 2026-12-02: switch on settle, latest-wins apply queue, leading "+" decided on the full-width panel

Reason: owner request ("wallpapers should switch automatically… as u cycle through it constantly swaps").

- The settle ease is the debounce, so there are no timers and no idle work.
- One apply runs at a time and a newer one replaces any still waiting. Fast cycling then ends on the last wallpaper instead of queueing every one, and Engine switch helpers never run at the same time.
- The leading "+" is decided on the final full-width panel, so it does not flip while the section widens.
- The last applied wallpaper is stored in the list, so reopening the picker does not re-apply it.

## 2026-12-02: picker keeps the keyboard through its own wallpaper switch

Reason: owner report. The picker closed after a local switch, most likely because Engine's closeWallpaper or the shell's wallpaper set moved the foreground away.

- Only the desktop (Progman/WorkerW), no window, or a Wallpaper Engine process count as "ours" while the picker is open. Any other app still closes search.
- The class name and executable path are compared and never logged.

## 2026-12-02: dim overlay and shape reveal for every switch

Owner decisions: all four switch directions get the reveal; the shape grows from the screen centre.

- The dim (25%, fading in over 0.15 s) lives in the transient desktop cover, below apps and Awl, so app windows are not darkened.
- Shapes are 3–5 sides.
- A still old wallpaper is rendered from its file with the user's fit mode and background colour, read-only (no capture of the desktop, which would include icons).
- A local target is drawn by the cover. The real wallpaper is set only once the shape covers the screen, and the cover is removed after a bounded 0.6 s settle.
- When a cover cannot be prepared, the switch still happens without a reveal.

## 2026-12-02: IDesktopWallpaper is created out-of-process everywhere

Reason: owner report (no animation, permanent green border). The in-process creation returns REGDB_E_CLASSNOTREG on this machine, as a native read-only reproduction showed. All three uses now use CLSCTX_LOCAL_SERVER.

## 2026-12-02: still-wallpaper cover lives in Progman's WorkerW child

Reason: owner report (only the outline grew; no new wallpaper inside the shape). Progman has no redirection surface on build 26300, so its layered children are not drawn. The WorkerW child is the composed wallpaper layer and the host Engine covers already use. Progman / the icon WorkerW remain the fallback for layouts without it.

## 2026-12-02: the switch overlay is a top-level window above the desktop

Reason: the owner's direction ("one massive overlay", removed at the end) after attempt 1 failed. On build 26300 no child window of Progman or its WorkerW was composed. The transient helper window is now top-level, placed directly above the desktop windows, below app windows and Awl. The desktop icons are hidden under it for the 1–2 s of a switch. It is still the helper's transient window; Awl keeps one rendered HWND per monitor.

## 2026-12-02: EXIF orientation applied; second frost backdrop during a local switch

Reason: owner report (the real wallpaper lands lower than the animation showed; the border stays grey, then snaps). Six of the owner's library photos carry EXIF orientation 8, which Windows applies and our decoders did not. The frost border mixes its tint over a blurred backdrop that only changed after the reveal. The renderer now holds an optional per-monitor "next" backdrop (shader slot t3), used only while a shaped reveal runs; the identity output without it is unchanged.

## 2026-12-02: rotated photos decoded into memory; reveal 600 ms

Reason: owner report (switches sometimes do not update). Native timing traced it to the WIC flip/rotate step reading directly from the JPEG decoder, a regression from the EXIF slice. Owner asked for a faster switch: the reveal duration is now 600 ms (was 900 ms). The dim fade and the post-reveal settle are unchanged.

## 2026-12-02: Config view with a "Hide Awl from recordings" switch

Reason: owner request (wants to record Awl). Awl was always excluded from capture in frost snapshot mode, because snapshots must not contain Awl itself. The switch makes that exclusion a choice. While Awl is visible to capture, snapshots stop and the frost blurs the wallpaper image (the existing "wallpaper" source). The default stays as before (hidden in snapshot mode). The choice lives in %LOCALAPPDATA%\Awl-Rust-Dev\settings.json, kept apart from the config file. An empty `>` filter now keeps the declared command order so Config stays last.

## 2026-12-02: Quick Browse is a stub entry; slider icons follow the level

Reason: owner request. Quick Browse is listed but not implemented ("do not implement yet"). A real mini browser would need a browser engine, and AGENTS.md forbids WebView, so its design is the owner's call. It sits before Config so Config stays last. The slider icons stay vector drawings; the level tiers are pure core functions so tests can cover them.

## 2026-12-02: sections reserve 10% overshoot depth

Reason: owner chose "Reserve overshoot room" so sections can spring past their size. Active section depth may now reach nominal × 1.10 (within the inward bound), and surface strips are sized for it. The owner accepted the GPU identity difference (at most 2/255 on seam pixels in 4 of 8 cases; CPU 8/8 identical).

## 2026-12-02: Awl-Rust-Dev gets a sparse package identity for notification access

Reason: owner asked to enable notification access ("Yes, start it"). Windows grants it only to apps with package identity. This uses the spike's model, which the owner proved on 2026-11-30.
- The package is `Awl.Rust.Dev`, registered only by the owner's scripts. Its external location is `%LOCALAPPDATA%\Awl-Rust-Dev\identity\app`, so repo build folders are never registered.
- The embedded manifest carries the matching `msix` element. Unregistered, the exe runs exactly as before.
- New windows crate feature: `UI_Notifications_Management`, a feature of the existing dependency.
- The request runs only on an explicit click, on a pumped single-threaded worker, the same context as the spike.

## 2026-12-02: notification list reads toasts in memory only; clear all clears Windows

Reason: owner asked to display actual notifications, from a reference design.
- Toasts are read with `UserNotificationListener` on a worker, at most 256, with title and body cut to 256 characters. Logs carry counts only.
- Change events (`NotificationChanged`) trigger one reload at a time, never polling. If the subscription fails, the list reloads when the tab opens.
- The design's floating button clears all notifications. It calls Windows' `ClearNotifications`, so they also leave Windows' notification centre.
- New features of the existing windows crate: `ApplicationModel` and `Storage_Streams`.

## 2026-12-02: notification removal is animated before Windows is told

Reason: owner asked for a swipe on a single delete and a fall on clear all, and for a per-notification delete button in expanded cards.
- Windows is called (`RemoveNotification` or `ClearNotifications`) only when the motion ends. Ids removed here are filtered from reloads until Windows stops listing them, so they do not come back mid-way.
- The fall starts newest first (frozen gate D4). Upper cards push lower cards along instead of overlapping them.

## 2026-12-02: Quit Awl uses the existing teardown; the command list keeps 6 rows

Reason: owner asked for a command that closes everything and returns Windows to its defaults. Awl changes only the taskbar (when `hide_taskbar` is on), so the existing quit path already does this. The command posts `WM_CLOSE` to Awl's own overlay, the same as `--quit`. Wallpaper, radio states, settings and the package identity are the owner's choices and are not reverted. The owner chose to keep 6 visible rows, so Quit Awl is reached by scrolling.

## 2026-12-02: while a section springs, its contents ride with it

Reason: the search crash (SPRING_MOTION.md "Bug"). Stacking the rows' landing overshoot on the section spring exceeded the reserved overshoot room. The section spring is now the only overshoot during opening and closing. Depths handed to the field are capped in f64 at its exact limit.

## 2026-12-02: bottom-edge search trigger blocked only by fullscreen and the revealed taskbar

Reason: owner report (the trigger rarely works) and owner decision "Only fullscreen + taskbar". This replaces the 2026-11-27 rule ("blocked by any window owning the edge"). With the taskbar hidden, a maximized window's frame covers the bottom row, so the old rule blocked the trigger nearly always. The 300 ms dwell and the collapsed-taskbar yield are unchanged.

## 2026-12-02: one frosted-glass hover for every hover site; Update Awl is a stub

Reason: owner asked for a frosted, more opaque hover "everywhere", and for an update command left unused for now.
- Every hover now draws through `Renderer::glass`: a lightened hover tint at 0.55 alpha, a top sheen and a light rim, scaled by each site's existing hover fade, so no motion changed.
- Update Awl only records itself; a real updater needs its own design and approval.

## 2026-12-03: deleting a wallpaper removes it from Awl's list only

Reason: owner asked for a Delete key in the picker. The entry leaves `wallpapers.json`; image files, Wallpaper Engine projects and Workshop items on disk are never deleted, so a wallpaper can be added back. The right neighbour (else left) is selected and applied by the usual settle. The selected card's outline became the shared frosted plate.

## 2026-12-03: Performance panel on the top edge; sampling only while visible

Reason: owner request, with a reference image and answers ("Hide it" for CPU temperature; "Click outside or Esc").
- A new runtime section, reserved like the drawer.
- A single worker samples once per second, only while the panel is visible, and waits on a condition variable otherwise (no idle polling).
- GPU temperature comes from D3DKMT adapter perf data and is hidden when the driver reports none.
- Esc is a hotkey registered only while the panel is open.
- New features of the existing windows crate: `Win32_System_Registry`, `Win32_NetworkManagement_IpHelper`, `Win32_NetworkManagement_Ndis`, `Win32_Networking_WinSock`.

## 2026-12-03: every content view that can change at rest belongs in the strip repaint key

Reason: the Performance panel showed stale values until reopened. Its view is now part of the key, like the drawer's. `Renderer::label_redraws` counts content repaints so tests can prove both "repaints on change" and "no repaint at rest".

## 2026-12-03: versions, one release folder, and frozen references outside target

Reason: the project reached about 97 GB because every change built into its own `target/<name>`. The owner set MAJOR.MINOR.PATCH versioning. Releases now build into the reused `target/release` and are copied to `releases/Awl-Rust-Dev-<version>.exe`. Frozen identity references live in `evidence/baselines/`, so `target` is always disposable. The owner's earlier evidence in `docs/evidence` was not touched.

## 2026-12-03: Performance values animate with the shared spring

Reason: owner asked for gauges and the battery to "animate into place" on open. Each value eases with `Ease::spring` (0.9 s), from 0 on open and from its current value on each new sample. Numbers count with their fills. The battery's surface waves only while it moves. No frames run at rest.

## 2026-12-03: identity scripts accept versioned release names

Reason: owner hit "Binary must be Awl-Rust-Dev.exe" running Update-IdentityBinary.ps1 with releases\Awl-Rust-Dev-0.2.0.exe. The scripts had not been updated with the new release naming. Register-Identity.ps1 and Update-IdentityBinary.ps1 now accept Awl-Rust-Dev.exe or Awl-Rust-Dev-<major>.<minor>.<patch>.exe (case-sensitive, so other files are still refused). Either is copied into the identity folder as Awl-Rust-Dev.exe. Scripts parse-checked; they are owner-run, so the agent did not run them.

## 2026-12-03: appearance sliders in Config; bell-curve speed for the Performance values

Reason: owner asked for frost, element contrast, animation speed and springiness controls, and for a slower Performance animation with a bell-curve speed.
- Springiness is capped at today's spring, because the sections' overshoot room is 10% and the spring peaks near 9%.
- Speed and springiness are process-wide motion settings.
- Contrast touches only translucent element fills and element shades, not text or the border.
- The defaults reproduce 0.2.0 exactly; identity confirms it.

## 2026-12-03: Awl Capture picks on a temporary layer in the existing overlay

Reason: the overlay's strips cover only the border, so picking a region needs a full-monitor surface. Owner chose the temporary layer over a second window. While Awl Capture is open, that monitor's overlay gets one extra full-size composition surface and a whole-monitor window region (shell region updates are held); closing removes both. Nothing of it exists while closed.

## 2026-12-03: Awl Capture takes a freeze frame and lifts Awl's capture exclusion for that one grab

Reason: the owner wants Awl's frost in screenshots even with "Hide Awl from recordings" on. Awl draws its frost itself, so lifting `WDA_EXCLUDEFROMCAPTURE` for one GDI grab (then restoring it) is enough; no compositing. All three targets crop that one frozen image, so the picture is what was on screen when Print Screen was pressed.

## 2026-12-03: Print Screen opens Awl Capture by default

Reason: owner asked for Print Screen to open it, overriding the Snipping Tool. It is caught in Awl's existing keyboard hook (no Windows setting changed); only plain Print Screen is taken, and the Config switch gives it back to Windows.
