# Awl progress

Updated: 2026-11-14. **B2 DONE by owner acceptance with documented limits. B3 CLOSED NOT DONE under D073/D076; D0 dock spike is IN PROGRESS.** The frozen Round 3 WPR + PresentMon trace has 435 active updates and 289/271/254/247 above-2x chain intervals. WPR/PresentMon observer overhead on this Intel iGPU is likely but unproven; the analyzer's refresh-counter deltas also reflect event cadence, so the result does not alone prove a presentation stall untraced. D076's bounded no-wait/single-commit/lower-priority-worker change was compared untraced without a new pacing-gate claim and did not improve every distribution. Owner observation after D076: normal use smooth and the fast-drag hitch is gone. [Trace and closeout](B3_GPU_REPORT.md). B4 remains deferred and unauthorized.

### D075 auto-hide taskbar correction — 2026-11-14

**DONE as a separate bug fix; B3 remains IN PROGRESS.** The real auto-hidden Explorer taskbar reports an off-screen raw rectangle (`0,898,1600×48`) while only 2px intersects the monitor. Treating raw height as visible caused the full-width bottom bite after margin expansion. Production now excludes a taskbar whose monitor-visible thin dimension is <=8px; it continues to react through existing location-change events only. The pure test covers hidden/revealed and `yield_to_taskbar=true/false`; live read-only snapshots show collapsed final bites `true=0/false=0`, then revealed (`0,852,1600×48`) final bites `true=1/false=0`. No taskbar setting, registry, polling, work-area, or display change was made. Commits `c4807d4` and `1498c7c`.



## Current B2 closeout — 2026-10-21

**B2 DONE — owner accepted four comparator artifacts and the remaining numeric limits.** [Disposition and hairline counts](evidence/b2/visual/OWNER_DISPOSITION.md). B3 implementation started; not validated as complete. [Final report](B2_REPORT.md).

- DONE implementation/scoped verification: hooks before startup enumeration; stable lifecycle order; real retreat/max removal/fullscreen yield; taskbar switch without settings/work-area mutation. Existing owner snap/desktop/first-click and real exclusive fixture recovery are accepted only within recorded scopes.
- DONE bounded guard correction: C1suppression of only the straight-span screen-fillet contribution. Existing rounded bite/radius18/configurable margin, overlap subtraction order and maximized square policy remain. No new renderer or ordinary raw-rectangle cuts; arbitrary transparency/custom masks are not tracked. This explicitly documented D058deviation supersedes the unadopted D057rectangle proposal.
- Renderer remains byte-identical to committed4b64b8c2x. Experiments preserved on codex/b2-raster-experiments/e7dd9c1 and removed from active source. Convergence/A8/exact-half work STOPPED by owner; no full136converged run.
- Original visual result stays69/84PASS,15FAIL, with [all15original crops](evidence/b2/visual/owner-review/README.md). Separate [reference-plus-guard review](evidence/b2/visual/guard-owner-review/README.md):23cases,12PASS/11FAIL, all8controlsPASS. Four affected old cases nowPASS; eleven remain numericFAIL, including two96DPI topology failures. They are OPEN for review; no product threshold changed or failure hidden.
- PASS current tests:47enabled Rust tests, strict all-targetClippy, original+separate6237sample guard parity,6geometry/4adversarialguard tests. Actual real-taskbar GPU/input A/B PASS (revealed y852,height48; truealpha0/regionfalse vs falsealpha255/regiontrue).23native matrices/1,586,512painted pixels:zero base-region AA clipping.
- PASS scoped new computer-use input: maximize/restore; real DWMx0 move; clickx1atstraightedge and typedmarker, under both taskbar policies. Focus is helper-assisted; unaided owner results remain separate. Dedicated fixture and devoverlaycleanlyclosed. Current tracker audit:0otherAwl-named windows. Taskbar/workareacollapsed/revealed states retained; no historical WPFcause falsely proven.
- MEASURED guard contour overhead normal+3.3411ms/taskbar+2.4168ms/overlap+6.0072ms in5alternating release medians; spanstorage192/384/192bytes incl96header. No new GPUtexture. No refresh-rate claim. Core44.52MiBWS/19.54MiBprivate are measured observations; proposed64MiBWS, no memory-targetPASS. Definitive300sidleETWwithpositivecontrols deferred to owner B4capture.
- Sixroles: geometryPASSscoped; visualPASSrim/cornerbehavior/OPEN11metrics; inputPASSobserved/LIMITEDunaided scope; trackingPASSrecorded/LIMITEDuniversalexclusive; performanceMEASURED/ETWDEFERRED; adversarialPASSnogaming/acceptanceOPEN. [Audit](evidence/b2/CLOSEOUT_ROLE_AUDIT.md). Privacyreviewed allnewimages; no personal chats/accounts committed.

The remaining chronology below is historical evidence and may describe gates later deferred or superseded by the owner. B2 is not marked DONE before owner acceptance of its explicitly open results.


## Accepted B1 record

| Piece | Status | Real evidence / limitation |
| --- | --- | --- |
| Restore accepted 1a before changes | DONE | Exact source commit `33934b0436a27dbce06a8f1605cf7342152867db`; clean source comparison, original 3 tests and release build before edits. [Restoration record](evidence/b1/restoration/README.md); archive/restoration commit `eccc121`. |
| History and competing document | DONE | Reachable history/reflog and unreachable snapshots inspected; earlier 1a logging variants, no recovered competing border implementation. Discarded uncommitted work cannot be disproved. [BORDER_SYSTEM archive](archive/BORDER_SYSTEM.md) is superseded/unverified. |
| Node reference and Rust parity/properties | DONE | Original pinned HTML script executes with stub DOM/inert RAF, no browser. 13 cases / 174,460 numeric samples; production field tolerance 1e-9 DIP; original coverage PNGs. [Generator](../tools/gen-golden.js), [tests](evidence/b1/tests.txt). Native intentionally retains intervals shorter than 2 DIP that the reference omits. |
| Full loop, gaps, fillets, four edges/corner wraps | DONE by owner acceptance | Actual D2D export matrix 52/52 PASS at offscreen DPI96/120/144/192; shared contours, capped fillets and config-driven geometry. Input acceptance still incomplete. [Matrix](evidence/b1/visual/verified/summary.json). |
| Schema 2 / accepted 1a migration | DONE for static B1 subset | Strict production parser and 12 adversarial tests, including 2048 deterministic ASCII mutations/truncated prefixes, legacy 1 DIP, precise legacy section depth. Source file never rewritten. Actual sections/hot reload await later scope. |
| Native boundary coverage | DONE for artifact matrix | Production GDI region covers all **7,971,794** actual D2D painted pixels across 52 cases. Earlier rounding failures preserved; direct shared-contour halo fixes thin wedges, bounded to 2 physical pixels. [Explicit native test](evidence/b1/region-coverage-final.txt). This does not prove physical capture or first-click activation. |
| Real app input | DONE by owner acceptance | Earlier distinct binary: Notepad click/type, double-click, drag, wheel, four edge gaps, corner-wrap menu and Explorer navigation observed and independently reviewed. [Input report](evidence/b1/input/README.md). Final corrected build passed 8,387 native probes, but repeat pointer session ended when Notepad/dev process closed; no final pointer action falsely claimed. |
| Unaided first click / occupied-band and fringe capture | DONE by owner acceptance | Owner reports ~10physical first clicks including rounded corners, no lost clicks/keys, border clicks blocked. Helper activates target and refuses occupied overlay pixels before injection. Activation-assisted first click is explicitly partial evidence. |
| Build health | DONE for historical B1 snapshot | 18 meaningful workspace tests, Clippy warnings denied, release build, fmt check. Additional explicit native artifact test PASS. Build success is not checkpoint acceptance. |
| Static resources / startup counters | IN PROGRESS | Earlier binary: 60.83 s resource sample, observed CPU delta 0, peak WS29.07 MiB/private10.87 MiB; stable handles. Final startup/exit counters 4 presents/1 commit. No ETW/wake/GPU proof. Final region build ~260 ms; no refresh-rate motion claim. |
| Simultaneous mixed DPI / negative-origin transfer | NOT STARTED | **UNAVAILABLE** on one monitor. Current B1 runtime reports 1600×900/DPI96; offscreen DPI matrix and historical sequential 125% are separate. |
| Video / idle ETW / motion A/B / topology / WPE / blur | NOT STARTED | No new successful video/ETW; future B4/carried gates. Optional blur remains optional. |
| Taskbar retreat / work-area / fullscreen | IN PROGRESS — owner closeout review | Implemented/tested in B2 with scoped fullscreen and real taskbar A/B evidence. No settings/reservation mutation. See current B2 closeout below. |
| B2 | IN PROGRESS | Owner authorized event-driven tracking/retreat/fullscreen/taskbar and scripted scenarios; six roles required. No multiple rendered HWNDs; WPF Awl untouched. |
| B3 | IN PROGRESS | Scope reconciliation only; referenced later limits requested. See B3_SCOPE.md. |
| B4 onward | NOT STARTED | Unauthorized. |

## B1 five-role report

| Role | Outcome | Scope / open issues |
| --- | --- | --- |
| Geometry | PASS for independent original 12-case review | Agent generated original oracle and 5 tests. Root added right-edge fixture, clipping-zero regression and legacy depth regression; current tests pass, distinguish root follow-ups from initial independent pass. [Role report](evidence/subagents/geometry-parity.md). |
| Visual | PASS for static B1 scope | Initial role found corner defect and hit usage limit; root repaired it. A fresh independent final visual pass verified all52cases/104output hashes and inspected7representative images, with no blocking defect. [Final review](evidence/b1/visual/final-visual-review.md). |
| Input | PASS for observed earlier actions WITH OPEN ISSUES | Owner physical first-click/border-capture report resolves B1 acceptance; earlier agent limitations retained. [Role report](evidence/subagents/input-click-through.md). |
| Performance-idle | PASS only early static sample; OPEN definitive idle/motion | No ETW/GPU/wake/motion result; final region startup cost separately logged. [Role report](evidence/subagents/performance-idle.md). |
| Adversarial | PASS for final source / automated-test scope | Independent final follow-up reran 12 config / 6 geometry and the 52-case native coverage test, verified source identities and reviewed late contour-halo / viewport / migration fixes. Physical input and ETW excluded. [Role report](evidence/subagents/adversarial-reviewer.md). |

## Evidence identity and preservation

Final dev binary SHA-256: `1EE2C39F4B75CC6EA0535EDBB5D317704D514AB4207FE6F99807B891541AA14F`. [Final render equivalence](evidence/b1/visual/verified/final-binary-equivalence.json) shows all 52 BGRA files and contour exports exactly match the frozen matrix binary. Platform region changes do not silently relabel older live pointer/resource evidence as final. Final native logs/counters: [repeat session](evidence/b1/input/final-build/gaps-live.log). Separate state/log folders and executable identity remain intact.

52-case worst geometric distance 0.353553 physical pixel (limit0.5), worst p99 0.009957 (limit0.25), minimum IoU0.9997528 (limit0.995), maximum whole-image mean alpha error0.010083/255 (limit2/255). All crop/topology checks also pass. These are actual native offscreen outputs, not screenshots of a mock UI and not a motion/video gate.

Pinned reference SHA-256 `907BF05A720165BB1FBAAB2B9415A43778599AA91662B857337F6B0B38781A24`. Failed/candidate artifacts remain locally available; ignored raw BGRA/plain contour JSON can be regenerated. Verified PNGs/metrics/compressed contours and meaningful test logs are retained in Git. Reproduction and owner manual cases: [TESTING](TESTING.md). **B1 is DONE by owner acceptance.** Earlier partial records remain truthful historical evidence; owner physical tests resolve acceptance without inventing new agent screenshots or traces.

## Historical 1a and prior documentation record

The following dated records describe the original native spike only. Their startup counters/geometry probes are not B-series performance evidence. User accepted partial 100%/125% evidence, including retries and unavailable simultaneous mixed-DPI/video. New geometry must earn new evidence.

## Documentation verification

Original documentation-only verification: primary research uses Microsoft and Wallpaper Engine documentation linked beside claims. Checks covered required topics, local links, fences, whitespace and absence of feature code. No application screenshot/test existed at that stage; build health then was NOT APPLICABLE. Current Phase 1 build/runtime evidence is recorded separately below.

Verification run on 2026-10-12: all three files were nonempty; Markdown fences were balanced; all nine requested topic checks passed; the local decision evidence link resolved; `rg --files` listed only these three Markdown files; `git diff --cached --check` passed with no whitespace errors. Git was initialized in the previously empty workspace for the documentation commit.

Revision inputs on 2026-10-12: read design/DESIGN_BRIEF.md and inspected all six reference images. They are user-supplied inspiration, not Awl runtime evidence. Revision verification passed: all three docs nonempty, local links resolved, fences balanced, all 18 revision-topic checks present, `git diff --check` without whitespace errors, and no Rust/Cargo files. Search confirmed the superseded mandatory-blur/compositor-only/universal-adaptation gates were removed. Design files remain user-owned inputs; this revision commit stages only the three docs.

For future DONE entries, attach meaningful tests plus screenshots/video for visible behavior and traces for performance/compositor claims. Identify commit, OS/build, GPU, monitor setup, configuration and limitations. Compilation alone never passes a feature gate.

## Checkpoint 1a local report — 2026-10-12

Evidence: [local run record](evidence/phase1a/README.md). Source and evidence are committed together; its executable SHA-256 and config identify the tested build. Raw logs are retained alongside this record; larger user captures belong under ignored `evidence/` and are attached separately.

- Implemented: Cargo workspace (five actual crates); PMv2 manifest; one borderless region-shaped HWND per enumerated monitor; solid rounded continuous frame using shared pixel geometry for GDI/D2D; four strip-sized premultiplied BGRA flip-sequential chains under a single DirectComposition root. Frame edge/color/thickness/radius come from the actual initial TOML subset. No fake controls/data or future crate stubs.
- Build evidence: `cargo test --workspace` passed 3 meaningful geometry tests (DPI scaling, strip bounds/disjoint allocation, invalid inset rejection); `cargo clippy --workspace --all-targets -- -D warnings`, release build and format checks passed. PE imports contain only Windows system DLLs; embedded manifest was extracted and confirms PerMonitorV2/asInvoker.
- Runtime environment: Windows 11 Pro build 26200, Intel UHD Graphics, one 1600×900 monitor at DPI 96. All four bar-edge configs completed native startup diagnostics successfully. GDI region excluded the hole; `WindowFromPoint` returned the distinct ChatGPT PID 828 beneath it, while frame points resolved to Awl. This establishes native cross-process target selection at sampled points, **not physical input success**.
- Persistent smoke run: normal blocking loop ran and graceful `--quit` returned exit 0; present/commit counters remained 4/1 from startup to shutdown. Pixel buffer estimate 1,230,336 bytes (about 1.17 MiB). External 5.14-second startup sampler: peak working set 25.68 MiB, private bytes 9.57 MiB, normalized CPU 0.228%. This includes initialization, is not a settled idle trace, and does not pass CPU/RAM or checkpoint 1d gates.
- At the original report, visible frame/input evidence was pending. The statement that native desktop control was unavailable was incorrect and is corrected by the subsequent computer-use pass below. Simultaneous mixed-DPI and negative-coordinate testing are now UNAVAILABLE on this one-monitor hardware, with partial evidence explicitly accepted by the user.
- Boundaries: Explorer settings/registration unchanged; no reservation helpers, fullscreen handling, morph panels, topology reload, Wallpaper Engine adapter, tray or acrylic implemented. No ETW idle result or motion measurement claimed. Topology/scale changes require restarting this 1a spike until 1d. Our test PID 728 exited; two pre-existing Awl processes from the user's separate `Desktop\Awl\dist` application were left untouched. Filter evidence by PID/executable path to avoid name collisions. **Stopped at 1a; 1b has not started.**

## Checkpoint 1a computer-use pass — 100% — 2026-10-12

Evidence: [100% input report](evidence/phase1a/gui-100pct/README.md), original screenshots, timestamped action metadata and actual runtime log. Tested monitor: 1600×900, DPI 96; spike PID 16088. User authorized the computer-use skill and accepted partial evidence because there is no second monitor.

- PASS: pointer click places a caret in real Notepad; typed `AWL_FOCUS_100_PERCENT` appears in the dedicated test file; double-click selects `selection`; drag selects multiple real lines; wheel moves first visible text from line 001 to line 017 and back; title drag changes window origin from (17,37) to (157,168). File menu opens at screen (21,49), near the upper inner curve. Actual screenshot shows solid continuous frame over maximized Notepad, including curved desktop opening.
- PASS: real Explorer opens the dedicated `navigation-test` folder on double-click, displays its existing file, and pointer click focuses its address editor. Underlying apps have distinct processes from Awl. These are native OS input injections through the skill; Awl implements no event forwarding/replay. Helper target activation means unaided click-driven foreground switching is not isolated.
- UNAVAILABLE: simultaneous mixed-DPI, monitor transfer, negative-coordinate monitor, touch hardware. Sequential 120% pass is PENDING until the user changes scale; it will not be labeled mixed DPI.
- UNAVAILABLE: live video through Snipping Tool/helper; recorder selection produced `foreground window did not report a process id`, then no targetable recorder on recovery. Screenshots are actual captures, not synthetic video. Full edge/corner/hardware coverage is not claimed.
- Logging improvement: default diagnostic log moved to `%LOCALAPPDATA%\Awl\logs\phase1a.log`; explicit log parent folders are created. This avoids working-directory-dependent log location. The helper's launch warning is caused by the overlay not exposing a selectable tool window; it is not itself proof of application startup failure. No renderer/input behavior changed for this pass.
- Build remains green: release build, 3 geometry tests, Clippy with warnings denied and format check passed after the log change. Native startup and shutdown counters remain 4 presents/1 commit; no idle ETW gate is claimed.
- Cleanup: saved/closed only the dedicated test document, left original Notepad tabs unmodified, restored Explorer's original `target/release` folder, closed the recorder opened for testing and stopped Awl using its hotkey. No display/taskbar settings changed. **Stop for the user's 120% scale change; 1b onward remain NOT STARTED.**

## Checkpoint 1a sequential pass — 125% — 2026-10-12

User selected 125% instead of planned 120%, then instructed continuation after an interrupted turn. Evidence: [125% report](evidence/phase1a/gui-125pct/README.md), original captures/actions and shutdown log. Runtime confirms DPI 120 and actual 10/40/30-pixel frame/bar/radius on the same 1600×900 monitor. Binary SHA-256 matches the 100% pass exactly; no code was changed for this repeat.

- Verified: real Notepad click/caret; typed marker on line 002 after refocus/retry; double-click selection; multi-line drag selection on an interior-point retry; wheel line 001 -> 026 -> 001 after settling; title-bar movement; actual scaled frame over maximized app; inner-curve File-menu click. Real Explorer opens the fixture folder and its address editor receives pointer focus.
- The first typing and drag attempts did not visibly achieve their intended results; their captures are retained and not labeled PASS. Earlier setup was interrupted by helper guard messages, a minimized/closed Notepad window and a non-target dialog-button rejection. No root cause or Awl defect is inferred from that alone. Later successful observed actions establish the limited pass, not perfect first-attempt reliability.
- Hardware gaps remain UNAVAILABLE: simultaneous mixed DPI/monitor transfer, negative-coordinate monitor and touch. Video is unavailable through this helper; actual screenshots are partial evidence. Helper activation assists focus, so unaided click-driven foreground switching is not separately proven. These accepted limitations do not waive product multi-monitor support.
- No new performance gate: 1,534,400-byte pixel-buffer estimate, counters 4/1 startup-to-shutdown; no idle ETW, GPU timing or full process-memory certification. Work-area/fullscreen/motion/topology/WPE/acrylic remain for 1b–1d. Maximized title/tab/menu overlap with the frame is expected in this unreserved spike and remains a 1b concern.
- Cleanup: saved and closed only the dedicated fixture; restored Explorer's observed `C:\Program Files (x86)\Windows Kits\10` folder; Awl exited via its hotkey. No agent change to display/taskbar settings. **1a recorded DONE under the user's partial-evidence adjustment; stopped for checkpoint review. 1b onward are NOT STARTED; phases 2 onward remain unauthorized.**

## B2 authorized work

Event-driven shell hooks and SetWinEventHook subscribe before startup enumeration, eligible-window stable lifecycle order, smooth border retreat/maximize removal, fullscreen rendering/input yield, defaulttrue taskbar rectangle bite without settings/work-area changes. Sections remain out of scope. B2 six roles: geometry, visual, input, window-tracking, performance-idle, adversarial. Required real move/resize/maximize/restore/minimize/close/snap/virtual-desktop/Explorer-restart scenarios must retain honest availability/evidence.

Privacy requirement: before native screenshots/recording, dedicated test windows only; minimize personal apps. Review every evidence image, remove/crop personal content before commits. No personal window titles/content in tracking logs. Existing evidence privacy review is in progress. B2 DONE requires working behavior and evidence, not compilation.

## B2 runtime interruption — 2026-10-13

Owner stopped Computer Use with the physical Escape key. No further computer-use input/capture performed. Root requested graceful shutdown of only the Awl-Rust-Dev overlay using its exact native class/quit command. B2 remains IN PROGRESS, not DONE; B3 onward unauthorized.

Implemented working candidate: shell/WinEvent subscriptions before startup enumeration, bounded event queue/lifecycle cache, eligibility/current-desktop query, stable first-observed order approved by owner, window bites, maximized opaque exclusion, taskbar bounds retreat, fullscreen candidate detection, redraw of retained bounded strip chains. No polling/taskbar settings/work-area changes. First live candidate had ~0.5–0.6s updates; root added cached contour tiles and bulk GDI region assembly. New candidate startup logged ~25ms contours/~2.3ms region construction, but this is not completed movement/input/performance evidence and background comparison load differs.

32 workspace tests passed on an earlier B2 source snapshot plus a separate cached-vs-fresh lifecycle regression passed; current candidate release build succeeded. Final all-checks/native pointer validation still pending. Initial frozen84-case offscreen batch was stopped to release CPU for runtime checks; all84 exports and partial comparison results are retained, not a complete visual PASS. Six-role geometry and initial pure tracking tests exist; remaining independent role passes interrupted by agent usage limits. No B2 screenshots committed; existing evidence privacy audit removed8flagged images.

A maximized ChatGPT window was still eligible in the latest native snapshot despite earlier privacy-ready reply; it carved its covered area as required. This must be minimized by the owner for useful isolated retreat/grow-back tests; root cannot automate Codex itself. Move/resize/maximize/restore/minimize/close/snap/virtual-desktop/Explorer-restart/fullscreen tests remain incomplete. Stop here following the computer-use interruption, preserve code/evidence for continuation.


## B2 resumed validation — 2026-10-14 — IN PROGRESS

B2 alone remains authorized. No sections/B3 work started. Owner ordering clarification recorded in D044: stable first-observed startup order, then observed creation-event order.

- Automated evidence: current workspace run passes 36 tests (native-only probes ignored unless explicitly executed); strict all-target Clippy passes. Pure tests cover original-script parity, cached/fresh contours, eligibility, ordered lifecycle reuse, event overflow and conservative influence culling. These do not replace native scenarios.
- Native input evidence: dedicated Notepad move, real native Size resize, maximize/restore, minimize/recovery and maximized-edge typing; fresh-profile blank Edge F11 entry/exit and close. Failed mouse-resize and snap attempts remain failures/unestablished in actions.json. Earlier accepted B1 owner first-click result is not newly relabeled B2 first-click evidence.
- Latest native overlay PID2868 used frozen SHA256 C022A77B48244C6DD813B3BF4108B599DB788502A05A3CC10284B9A7578E9BA5. Dedicated native fixture PID28940 F11 entry generated fullscreen_yield and exit generated generation1 (8 presents/2 commits, enumeration1). Separate read-only foreground probe after exit passed expected PID28940 with no intervening helper activation: [raw probe](evidence/b2/runtime/foreground-after-f11.txt). This is scenario-specific focus evidence, not universal exclusive-game support.
- Test-harness correction: first native fixture F11 dropped WS_VISIBLE and became hidden. That attempt is invalid for product fullscreen certification. Corrected fixture preserves visibility. Previous exclusive attempt only logged a successful DXGI state request before both processes exited; recovery was not established and owner clarification remains pending.
- Quiet external sample: PID2868 over30.633s used0.015625CPU seconds (0.006376% normalized across8 logical CPUs), peak private15.375MiB/working set38.227MiB. Background transient HWND events appended logs; no new generation was observed during sampling. This is not ETW/GPU timing, a no-wake claim, or a dynamic-refresh pass. [Performance report](evidence/b2/performance/role-report.md).
- Visual issue diagnosed rather than waived: original 1x D2D output failed a72px window-corner crop IoU gate although actual polygon error was0.00697px. Exact polygon area and dense original-script sampling agreed; actual raster had only17alpha levels. Root added shared bounded2x raster/linear resolve for attach, redraw and export, with vertical strips transposed into landscape scratch to avoid full-monitor storage. Actual production-path top-bite96 now passes global and all crop gates (left/right window crop IoU0.998377/0.998374). Full matrix and new live renderer run remain pending. All thresholds unchanged; prior failed artifacts retained. [Measured diagnosis](evidence/b2/visual/aa-diagnosis.md).
- Independent roles: geometry scalar tests PASS; visual full gate OPEN; input observed subset PASS/full gate OPEN; window-tracking pure/source PASS/real scenario gate OPEN; performance scoped CPU/memory evidence only, full gate OPEN; adversarial repairs PASS with documented API/scenario limits. See role reports under evidence/b2 and evidence/subagents.
- Privacy: independent review passed13dedicated Notepad/blank Edge images;8previous personal captures remain deleted. New native fixture image contains only dedicated test content and needs final independent review before staging. No personal titles/content enter tracking logs.
- Pending owner-assisted scenarios: snap and virtual-desktop switch (computer-use skill forbids Windows-key shortcuts); Explorer restart (Task Manager is at higher integrity than the helper). Requests remain pending; no result inferred. Exclusive-fullscreen recovery, taskbar true/false native comparison, final raster matrix/current-binary input checks and final evidence review remain OPEN. B2 is not DONE.

## B2 resumed native checks - 2026-10-16 - IN PROGRESS

Current native executable: frozen target/b2-raster2x/Awl-Rust-Dev.exe SHA256 `3FAE6C79B8E64069ECB754251BDF5B98CA82009C2506B798A128E6CB85204FD7`, overlay PID16708, fixture PID4448, one1600x900 DPI96 monitor. Swap-chain estimate1,920,000bytes plus shared raster scratch1,280,000bytes; neither is total process/GPU residency.

- PASS scoped: real DXGI F10 request and GetFullscreenState=true, monitor coverage and QUNS_RUNNING_D3D_FULL_SCREEN=3; Awl logged fullscreen_yield; F10 exit restored the editable fixture and triggered new geometry/presents. Independent foreground probe passed actualPID4448 after exit. [Fixture log](evidence/b2/runtime/oct16-fixture.log), [foreground probe](evidence/b2/runtime/oct16-exclusive-focus.txt). Universal mode-only transition delivery remains unproven.
- PASS scoped: current renderer maximized-edge pointer click and typed B2_OCT16_EDGE_INPUT_PASS marker; native restore succeeded. Helper-assisted activation does not isolate unaided B2 first-click.
- PASS scoped: authorized exact Windows Explorer PID11912 was terminated through process management; OS restarted it asPID14060. Exactly one reconcile=explorer-restart appeared; enumeration1 became2. Native maximize/restore afterward produced generations with enumeration2; fixture survived. [Runtime log](evidence/b2/runtime/oct16-live.log) and before/after process records retained. Work area changed from y28 to y0 across Explorer restart; do not claim unchanged work area across that OS event. Awl made no reservation/work-area-setting call.
- Taskbar limit: actual Explorer taskbar was invisible before/after restart; both policies reject it. Eligibility-switch tests pass; visible bite A/B is UNAVAILABLE in this desktop state. No taskbar setting changed.
- Snap UNVERIFIED: title drag positioned fixture at screenleft0. Helper twice refused snap destination(0,340) because it resolved to Awl, including a refreshed-activation retry. No snap delivered. Boundary fringe may be relevant; cause unproven. Manual snap, virtual-desktop and unaided first-click results pending.
- Current-build quiet observation with visual workers paused:30.405s, CPU0.046875s across8logical CPUs (about0.01927% normalized), peak working set46,682,112bytes (44.52MiB), private20,492,288bytes (19.54MiB). Counters remained80presents/20commits/generation19/enumerations2. Working set exceeds approximate40MiB target; no memory-target PASS. [Raw sample](evidence/b2/performance/oct16-quiet-16708.csv).
- ETW attempted with GeneralProfile/GPU/DesktopComposition. WPR refused0xc5585011 (failed policy enable); subsequent status confirmed not recording. No idle ETW/zero-present ETW PASS. Elevated owner capture pending per TESTING.md.
- Latest36automated tests and strict Clippy passed after fixture corrections and ignored taskbar probe. Visual matrix IN PROGRESS. Test-only oracle optimization passed704,214bit-exact checks. Overbroad tile-seam exclusion repaired using aggregate polygon occupancy and six focused tests; previous partial metrics must be recomputed under the corrected comparator.

Role reports distinguish scoped evidence from open gates. B2 remains IN PROGRESS; B3 onward unauthorized. Privacy review precedes staging new images.


### Owner manual B2 input report - 2026-10-16

Owner answered "it all works" to the combined requested cases: native fixture snap/unsnap, switch to another virtual desktop and back, and first-click into the fixture near a retreated border corner after focusing another window and typing. Record these as owner-reported PASS for border recovery, first-click delivery and no stale input; no agent-generated video or scripted execution is inferred. This resolves the pending manual input scenarios above. Agent snap injection remained blocked and is retained as that tool limitation. Final automated visual/region results and performance limits remain separate; B2 is still IN PROGRESS.


## B2 completed visual batch - 2026-10-17 - IN PROGRESS

Frozen2x candidate3FAE6C79... completed the corrected84-case comparator:69PASS,15FAIL. All84 exports still pass painted-pixel native region coverage. Failed visual cases include custom-margin-radius96, overlap variants120/144/192 and thin border remnants in taskbar/two-half/work-area fixtures; several96DPI cases also fail topology. No gate was weakened or failing result relabeled. Complete metrics, binary identity and strict receipts are retained in evidence/b2/visual/raster2x-final. Root and an independent visual role are diagnosing the actual raster/reference discrepancies before a new candidate. Manual input/Explorer/fullscreen results remain scoped passes for the measured2x binary; they do not override visual failures. B2 is not DONE.


Owner authorized a converged coverage reference on2026-10-17 with unchanged math/thresholds, all136cases, preserved old8x8results/deltas, no missing-rim tolerance and an explicit adversarial threshold-gaming audit. Protocol is being specified before any new coverage run. Existing69/84PASS and15FAIL remain the recorded2x result. This approval is not B2 acceptance or B3 authorization.


## B2 reference certification and native coverage experiments — 2026-10-19 — IN PROGRESS

No B3 work is authorized or started. No new desktop screenshots or recordings were taken in this continuation. The committed 2x matrix remains 69 PASS / 15 FAIL; none of those results was replaced.

- Reference protocol revisions 1 and 2 were frozen before any converged case comparison. Coverage must be enclosed to width <=1/1020 pixel area and quantize unambiguously, or have an exact area certificate. Exact mathematical half coverage rounds to128. Field math, original source hash, all136 cases, crops, thresholds and resource caps remain fixed. Original8x8 evidence remains on disk.
- Scoped reference source/synthetic adversarial review PASS:20 regressions and29,000 independent scalar enclosures across136 configurations,384 affine certificates, maximum affine parity error5.684e-14. This is not a completed visual matrix or missing-rim PASS. Five higher-level runner/provenance/support tests also pass. The runner rejects incomplete cases and emits no final converged PNG for them.
- Fixed predeclared benchmark: quarter-circle24,463 expression evaluations/~545ms; original125% straight half2evaluations/~11.9ms; original smooth corner125,753evaluations/~34.27s for ONE pixel. Initial acceleration reduces that corner to71,111evaluations, but loaded wall times vary and remain impractical. Further certified area-envelope design is under review before any full136 reference run. No failed pixel gets an increased budget or relaxed criterion.
- Native16x experimental export completed ALL136 cases into a separate directory; this is export completeness only. No converged comparison PASS is claimed. Original2x,4x,8x and16x probes are preserved, with frozen binary identities and unchanged contours. Native supersampling approaches the area oracle but still fails the explicit exact-half triangle-origin test:127 rather than128. Adding guard padding or using float16 at the first raster stage did not fix it; these unsuccessful variants were reverted and their failure evidence retained.
- Separate test-only analytic contour-area/A8 experiment passes actual offscreen Direct2D readback for2,178 alpha bytes, including exact half128, plus primitive/sub-grid-area and hole/tile-join tests. It is not wired to live attach/redraw/export. It does not change the original field, input contours, HWND count or idle policy. Full-contour cost, generality, bounded live storage and all-case native visual/input checks remain unverified.
- Workspace tests and strict all-target Clippy passed before the latest additional analytic scanline test. Explicit hardware supersampling test FAIL is recorded separately; ignored does not mean PASS. Final tests for the latest test-only additions are pending. Performance/ETW, visible-taskbar conditions, final native candidate and full role completion remain open as previously recorded.

B2 remains IN PROGRESS. The owner-reported manual input passes remain valid for the measured2x binary; no untested renderer inherits them automatically.


Further same-day checks: current optimized reference/runner regression suite25/25PASS. The initial independent audit's9 source files are preserved byte-for-byte with SHA verification under visual/convergence-v2-audited-sources, so later implementation changes cannot rewrite its provenance. The real top-bite96 analytic prototype processed22rings/12,536vertices into66,002positive pixels in54.6646ms in one release observation; no refresh-rate performance PASS is inferred. Release prototype suite4/4PASS includes holes, shared tile edges, sub-byte area and actual D2D A8 readback. Revision3 first-order area-envelope design is a draft, not implemented or accepted; required independent review is pending after the reviewing agents reached their usage limit. No full136 converged matrix was launched.


Baseline provenance repeat: with production render source temporarily restored to committed2x (plus the test module only), the same analytic suite4/4PASS and real-contour conversion took35.3211ms in a separate loaded observation. The direct2x raster's exact-half triangle-origin alpha was120 (expected128); the16x experiment improved it to127 but did not resolve it. Baseline source was restored to the working16x experimental source afterward. Both raw results are retained in runtime/analytic-a8-baseline2x-probe.txt and runtime/native-coverage-baseline2x-test.txt. These native failures remain failures, regardless of the passing pure/unit suite.


Final scoped checks for this test/protocol piece:26/26Node regressions PASS, including refusal to overwrite preserved benchmark output; strict all-target Clippy PASS after all analytic test additions. The first benchmark-preservation regression exposed a duplicate declaration in the launcher, which was corrected and retested; its failed output is retained separately. The test/protocol commit adds no evidence images and does not promote the16x experimental live renderer. Production coverage remains an open B2 defect.

## B3 implementation — 2026-11-04 (IN PROGRESS)

Owner supplied missing limits. Labels ONLY supersede earlier real-content restriction. Acceptance protocol frozen before tests in B3_ACCEPTANCE.md. Independent geometry reports seven tests PASS and original-script parity over44,550samples; parser and tracking tests report bounded PASS. Labels, antialiased section/final-field clip, stable nominal surfaces and transition-only DwmFlush pacing are being integrated, not claimed DONE. Runtime motion/input/privacy-reviewed images and role final verdicts remain outstanding. B4 onward unauthorized.

### B3 stopped on timing failure — 2026-11-04

**IN PROGRESS / NOT DONE.** 65enabled workspace tests and strict Clippy PASS; independent scalar parity7tests and8original-script visual comparisons PASS. Native16label cases and final-hole checks PASS. Owner reports section capture and first-click typing work but shrink/recovery take full seconds. Live restore790.541/861.690/745.240ms per update confirms timing FAIL. No product optimization after discovery; stopped per owner push-back rule, options in B3_REPORT.md. B4 onward unauthorized. Dev shell/fixture closed gracefully. No threshold changes, new oracle, hairline polish or product content.

### B3 bounded optimization result — 2026-11-04

**IN PROGRESS / NOT DONE.** Owner authorized existing-path steps(a)-(e) with frozen8ms median/16ms p99 and roughly150ms/~9-update motion gate. Instrumentation was reported before behavior changes. Tile invalidation, distance-bound skips, scoped workers, conservative motion region/exact settle and bounded label caches were implemented and invariant-tested. Font size is now18DIP at96/120/144/192; the rerun native matrix passes all16 edge/DPI/depth cases plus the final-hole check.

The live CPU gate failed: combined16-update work-wall median10.320ms/p99696.040ms; restore-only median492.721ms/p99696.040ms, four updates rather than roughly nine at60Hz. CPU optimization stopped. Two B2 retreat events on the same path cost70.291/94.645ms. Native conservative-region coverage passes818,270 painted pixels with zero misses and exact settle restoration; no physical motion-click PASS is inferred. Test-only Intel UHD bounded-strip kernel feasibility measured2.946/3.359ms GPU median/p99 for2x2 coverage and0.965/1.033ms for one-distance analytic coverage, with explicit missing end-to-end/parity/input scope. Production GPU rendering is not adopted or authorized.

Still OPEN: frozen performance gate, physical clicks during conservative motion, B3 snap/virtual-desktop/Explorer-restart lifecycle matrix, end-to-end GPU architecture approval/proof if pursued, and definitive idle ETW deferred to owner B4. Full details: [B3 report](B3_REPORT.md) and [performance record](B3_PERFORMANCE.md).

### B3-GPU bounded prototype stop — 2026-11-05

**IN PROGRESS / NOT DONE.** The authorized single pixel-shader prototype passes the scoped CPU/GPU field sample gate (48cases/1,534,158samples; max0.000066412physicalpx, p990.000061035px, zero sign failures) and8/8 existing original-script comparisons with unchanged thresholds. Production shader+D2D label GPU observations are3.394/4.319ms median/p99 at1600x900 strips,5.468/6.745ms at2560x1440 and8.220/10.461ms at3840x2160. Native conservative-region and label/final-clip tests pass their bounded scopes; strict all-target Clippy and enabled tests pass.

The frozen device-loss gate **FAILED**. Injected `DXGI_ERROR_DEVICE_REMOVED` was detected and selected CPU recovery, but replacement DirectComposition content on the existing overlay HWND failed with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED`. The process exited and the dedicated fixture closed. Per the owner rule, no rescue change or further live measurement followed. >=100-update maximize/restore and drag CPU gates, per-chain pacing,150ms completion, marked idle, final process/GPU memory, snap/desktop/Explorer matrix and physical motion click are **NOT RUN**. Complete scope and evidence: [B3_GPU_REPORT.md](B3_GPU_REPORT.md). B4 remains unauthorized.

### B3-GPU Round 2 audited stop — measured 2026-11-10, audited 2026-11-13

**IN PROGRESS / NOT DONE.** Narrow device-loss recovery fix completed under D071: D2D target unbind, D3D context flush, strip visual content detach, visual tree unrooting (`target.SetRoot(None)`), composition commit and `WaitForCommitCompletion()` completely unbinds the existing HWND target without needing HWND recreation. Bytecode cached via `OnceLock` (std-only, no new dependencies/features).

The Round 2 binary is preserved at `target/b3-gpu-round2/Awl-Rust-Dev-DD476694.exe`, SHA-256 `DD476694CCB7D1A6B7339C7285F90D469572AC7AECA9DD60C6AC032A83AC07BA`. The initial 2026-11-10 summary overstated the result. The 2026-11-13 audit gives this disposition:

1. **Frame pacing FAIL / STOP**: during active maximize/restore, chains 2/3 have 13/4 intervals above 2x (max 3x/4x). During active scripted drag, chains 0/1/2/3 have 4/5/5/5 intervals above 2x (max 4x/5x/5x/4x). The runner did not calculate these per-chain deltas.
2. **Render-thread CPU samples PASS within their scope**: maximize/restore 303 updates, median 2.144ms and p99 4.145ms; drag 203 updates, median 2.047ms and p99 5.214ms.
3. **Recovery PARTIAL**: the retained log has 20 losses, CPU fallbacks and GPU recoveries with no crash. It does not prove zero COM leaks; whole-run handles are 267 to 271, and only 2/40 recorded section-motion samples were active.
4. **Parity NOT MEASURED AS FROZEN**: the test compares stride-3 field values. It does not locate zero crossings on the 0.25px grid with bisection or compare component/hole topology. The small sampled field delta remains useful evidence, not a frozen-gate PASS.
5. **Visual LIMITED**: eight cases were reported within unchanged thresholds, but Round 2 lacks a comparator receipt tied to this binary and the fixtures have empty labels.
6. **Idle NOT MEASURED AS FROZEN**: only final exit totals were retained, not before/after counters across a marked quiet interval.
7. **Input/exact region and labels OPEN**: existing tests do not exercise the background worker's simplified/coalesced settled region or GPU label composition as claimed. The drag settle exact-region build was 172.592ms off the render thread and install 0.269ms; this remains a reported B2-path observation.
8. **Memory MEASURED ONLY**: 49.14 MiB working set, 23.19 MiB private, ~7.39 MiB bounded texture accounting. The ~18 MiB log value is adapter-wide, not Awl-attributed, and the frozen protocol defined no new memory target.

Per the frozen rule, no rescue work followed. The owner subsequently reported PASS for physical click during motion, snap/unsnap, virtual-desktop return and Explorer restart on binary `DD476694`; that evidence is owner-reported only, not agent-scripted, and no push-back smoothness/hitching observation was supplied. Full corrected report: [B3_GPU_REPORT.md](B3_GPU_REPORT.md); independent evidence audit: [adversarial-audit.md](evidence/b3-gpu-round2/adversarial-audit.md). **B3 remains NOT DONE; B4 remains unauthorized.**

Separate current-source verification on 2026-11-13 passed 64 enabled workspace tests (10 native/hardware tests ignored by the default command), strict all-target Clippy, formatting, whitespace and release build. The fresh build hash `68688FCE90813290C4F3F8CB454EFFC39F7D6070C921F60617736FD07E035B66` is not the measured Round 2 binary and inherits none of its runtime evidence.
 
## D0 test tooling - 2026-11-14

D0 remains open. The public WIC sheet alpha audit reported 517 raw violations and zero after correction. Live Winver identity resolved by executable path. Calculator AppsFolder lookup succeeded, but activation-manager COM creation returned 0x80070005. In the posted-click overlay run, normal and minimized targets gained foreground. Restored and topmost targets were denied and emitted shell flash notifications. The owner subsequently reported PASS for all seven physical-click cases (normal, minimized, restored, topmost, snapped, elevated and virtual desktop). Packaged-window identity and the all-samples alpha check remain open. See [D0 report](evidence/dock-d0/D0_REPORT.md).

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

## D1d packaged identity - 2026-11-14

Owner confirmed direct Calculator process AUMID and Winver executable identity.
The worker now resolves hosted CoreWindow process AUMIDs with frame property
and generic fallbacks. Scoped unit tests and workspace build check passed.
Live hosted cases and final D1d gates remain open. See [D1d report](D1D_REPORT.md).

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
