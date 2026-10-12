# Awl progress

Updated: 2026-10-12. Phase 1 authorized in checkpoints; 1a now IN PROGRESS. Phases 2 onward remain unauthorized.

| Piece | Status | Evidence / remaining work |
| --- | --- | --- |
| Architecture document preparation | DONE | ARCHITECTURE.md covers all requested topics, with primary-source links, explicit unresolved feasibility and phase gates. Documentation validation recorded below. This status means the document was written, not that the architecture works or is approved. |
| Architecture review / roadmap phase 0 | DONE | User confirmed revised documentation and lifted D011 for Phase 1 only, with checkpoint stops. |
| Frame architecture revision | DONE | ARCHITECTURE.md section 4A compares click-through and both motion paths, sparse textures, work area/fullscreen; revised material/WPE/provider scope and phase gates recorded. Documentation done only; no prototype measurements exist. |
| Decisions and progress records | DONE | DECISIONS.md distinguishes user requirements, proposals and unresolved research; this file records actual implementation status. |
| Native feasibility / workspace (phase 1) | IN PROGRESS | 1a recorded under accepted partial-evidence adjustment; 1b–1d have not started, full Phase 1 gate remains unmet. |
| 1a — workspace/frame/input/mixed DPI | DONE | Accepted partial scope: actual single-monitor 100% and 125% screenshot/input passes; native probes, tests/build and self-contained executable evidence. Simultaneous mixed DPI/video through helper UNAVAILABLE, not passing. All caveats below remain open for later hardware validation. No multiple rendered HWND fallback adopted. |
| 1a — 125% sequential pass | DONE | [125% report](evidence/phase1a/gui-125pct/README.md). Same binary as 100%; actual DPI 120, frame/bar/radius 10/40/30 pixels. Click/verified typing, double-click, drag, scroll, window movement, Explorer and visible frame recorded. Initial unverified attempts/retries retained; not an error-free-first-attempt claim. |
| 1a — 100% computer-use input pass | DONE | Actual Notepad/Explorer OS-input tests and screenshots pass; [report](evidence/phase1a/gui-100pct/README.md). Partial evidence accepted by user. Video and simultaneous mixed DPI UNAVAILABLE; 120% sequential run pending. This is not completion of the full original gate. |
| 1b — reservation/taskbar/fullscreen | NOT STARTED | Taskbar default researched: preserve preference, optional supported auto-hide with restore. Helper/negotiation/fullscreen tests pending. |
| 1c — motion comparison | NOT STARTED | Both prototypes and measurements pending. |
| 1d — idle/topology/WPE/blur | NOT STARTED | No idle trace/topology/WPE result. Acrylic optional. |
| Evidence reproduction guide | DONE | TESTING.md records exact capture steps/tool prerequisites and local versus user responsibilities. Presence of the guide does not establish passing runtime evidence. |
| UI foundation (phase 2) | NOT STARTED | No implementation/evidence. |
| Config and packages (phase 3) | NOT STARTED | No implementation/evidence. |
| Taskbar (phase 4) | NOT STARTED | No implementation/evidence. |
| Start Menu (phase 5) | NOT STARTED | No implementation/evidence. |
| Providers/drawer/launcher/tray (phase 6) | NOT STARTED | Section 9A lists notifications/history, Wi-Fi/Bluetooth/volume/brightness/battery, media, dashboard tabs, `>` command mode, tray host and widgets/visualizer. System notifications, tray, live stats and hardware support unresolved; no implementation/evidence. |
| Wallpaper adaptation (phase 7) | NOT STARTED | V1 refresh on surface open/settings-change/manual action accepted; universal push integration not required. Phase 1 notification test has not run. |
| Declarative extensions (phase 8) | NOT STARTED | Declarative packages only; no implementation/evidence. |
| Native executable plugins (future, deferred) | NOT STARTED | D008 deferred until core shell works and separate review; no host or sandbox implemented. |
| Updates and channels (phase 9) | NOT STARTED | No release/build/update infrastructure. |
| Performance/compatibility (phase 10) | NOT STARTED | CPU/RAM targets unmeasured. |
| Replacement shell (phase 11) | NOT STARTED | No shell registration changes. |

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
