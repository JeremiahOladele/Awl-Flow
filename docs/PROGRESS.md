# Awl progress

Updated: 2026-10-12. B0 documentation preparation complete, owner review PENDING. B1–B4 NOT STARTED and require confirmation; phases 2 onward unauthorized. Historical 1a stays DONE under owner-accepted partial evidence. The old unstarted 1b–1d plan is superseded.

## Current B0 record

| Piece | Status | Evidence / boundary |
| --- | --- | --- |
| B0 documentation preparation | DONE | ARCHITECTURE/DECISIONS/TESTING revised for owner request; pinned complete script read, six independent plan reports, documentation checks below. DONE means documents prepared, not implementation or review approval |
| B0 owner confirmation | NOT STARTED | Stop here for review; no feature/test generator code authorized before confirmation |
| B1 border/gaps/config/input | NOT STARTED | Golden generator, Rust parity/properties and new-boundary runtime evidence do not exist |
| B2 real windows/tracking | NOT STARTED | No new hooks/retreat/maximize/fullscreen/Explorer recovery evidence |
| B3 sections/content/push | NOT STARTED | No native section content/clipping/depth evidence |
| B4 detach/motion/idle comparison | NOT STARTED | No new frame/contour/region/GPU/memory measurements or idle ETW; B recommendation is unmeasured |
| Whole Phase 1 | IN PROGRESS | Historical 1a accepted; B1–B4 and carried required topology/fullscreen/WPE research remain. Optional acrylic does not block |
| Mixed-DPI/negative-coordinate monitor | NOT STARTED | UNAVAILABLE on one 1600×900 monitor; sequential 100%/125% evidence retained, not mixed-DPI |
| Browser inspection of new reference | NOT STARTED | BLOCKED: browser tool disallowed local file URL. Complete source read; no visual interaction/screenshot claimed |
| Native video / unaided first-click | NOT STARTED | Current helper video path unavailable in 1a; target activation prevents isolated unaided first-click proof. Owner physical input/video required unless verified capability changes |
| Optional reservation/helper experiment | NOT STARTED | Deferred future mode; no default appbars or work-area changes |
| Explorer taskbar design | NOT STARTED | OPEN policy; no settings changes. B2 reachability/conflict evidence required |
| Topology/resume / Wallpaper Engine notification / optional blur | NOT STARTED | Carried compatibility/research items; no new result |
| Phases 2–11, declarative packages/providers/updates | NOT STARTED | Earlier architecture retains scope/gates; unauthorized. Native plugins still deferred |

Current workspace limitation: Cargo.toml, crates/apps/config/build files and old measurement scripts were already deleted when B0 began. Their deletions are preserved and excluded from this docs commit. No current binary, tests, Clippy, build or native run is claimed; current build validation NOT APPLICABLE (source absent). The inherited PROGRESS prefix claiming a new restart implements sections/carves/tests was unsupported and is replaced by this record. BORDER_SYSTEM remains unmodified as competing input, explicitly superseded by owner semantics. Historical 1a evidence below remains valid for its tested commits.

Reference: design/awl-border-mockup.html copied from owner's Downloads attachment with matching SHA-256907BF05A720165BB1FBAAB2B9415A43778599AA91662B857337F6B0B38781A24. Complete script inspected; browser opening rejected by tool security policy. No feature code/test scripts written in B0.

Independent agents: three child agents, each writing a separate report for two roles sequentially. Geometry and adversarial share one agent, visual and tracking another, input and performance another; role passes are separate, but six separate agent identities are NOT claimed. Agents wrote plans/reviews only, no product code. [Role index](evidence/subagents/README.md). B0 plan PASS/with issues never waives future runtime gates; adversarial observed issues and semantic proposals remain listed for owner review.

## B0 documentation verification

[Actual documentation check record](evidence/subagents/b0-documentation-verification.md). Checks recorded after edits: exact reference-copy hash; all four requested documents and six role reports exist/nonempty; local Markdown links checked; balanced Markdown fences; decision/checkpoint/role coverage checked; git diff --check. No Cargo/build success or runtime measurements are implied. Final commit identifies the reviewed documentation snapshot. STOP for owner review.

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
