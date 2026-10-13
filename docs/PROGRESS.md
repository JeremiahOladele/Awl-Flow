# Awl progress

Updated: 2026-10-13. Owner accepted **B1 DONE** after approximately10physical first-click trials into unfocused Notepad, including rounded corners, with no lost clicks/keystrokes; border clicks did not reach underlying apps. Owner accepts recorded mixed-DPI/video limits. **B2 only authorized and IN PROGRESS**; stop/report after B2. B3 onward unauthorized.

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
| Build health | DONE for current snapshot | 18 meaningful workspace tests, Clippy warnings denied, release build, fmt check. Additional explicit native artifact test PASS. Build success is not checkpoint acceptance. |
| Static resources / startup counters | IN PROGRESS | Earlier binary: 60.83 s resource sample, observed CPU delta 0, peak WS29.07 MiB/private10.87 MiB; stable handles. Final startup/exit counters 4 presents/1 commit. No ETW/wake/GPU proof. Final region build ~260 ms; no refresh-rate motion claim. |
| Simultaneous mixed DPI / negative-origin transfer | NOT STARTED | **UNAVAILABLE** on one monitor. Current B1 runtime reports 1600×900/DPI96; offscreen DPI matrix and historical sequential 125% are separate. |
| Video / idle ETW / motion A/B / topology / WPE / blur | NOT STARTED | No new successful video/ETW; future B4/carried gates. Optional blur remains optional. |
| Taskbar retreat / work-area / fullscreen | NOT STARTED | B2 unauthorized. `yield_to_taskbar=true` parsed, behavior deferred; no taskbar settings changed, no work-area reservation. |
| B2 | IN PROGRESS | Owner authorized event-driven tracking/retreat/fullscreen/taskbar and scripted scenarios; six roles required. No multiple rendered HWNDs; WPF Awl untouched. |
| B3 onward | NOT STARTED | Unauthorized. |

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
