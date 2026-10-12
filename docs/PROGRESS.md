# Awl progress

Updated: 2026-10-12. Phase 1 authorized in checkpoints; 1a now IN PROGRESS. Phases 2 onward remain unauthorized.

| Piece | Status | Evidence / remaining work |
| --- | --- | --- |
| Architecture document preparation | DONE | ARCHITECTURE.md covers all requested topics, with primary-source links, explicit unresolved feasibility and phase gates. Documentation validation recorded below. This status means the document was written, not that the architecture works or is approved. |
| Architecture review / roadmap phase 0 | DONE | User confirmed revised documentation and lifted D011 for Phase 1 only, with checkpoint stops. |
| Frame architecture revision | DONE | ARCHITECTURE.md section 4A compares click-through and both motion paths, sparse textures, work area/fullscreen; revised material/WPE/provider scope and phase gates recorded. Documentation done only; no prototype measurements exist. |
| Decisions and progress records | DONE | DECISIONS.md distinguishes user requirements, proposals and unresolved research; this file records actual implementation status. |
| Native feasibility / workspace (phase 1) | IN PROGRESS | 1a authorized and starting; full gate remains unmet. |
| 1a — workspace/frame/input/mixed DPI | IN PROGRESS | Working native spike and local single-monitor region evidence recorded below. Physical click/double-click/drag/scroll/focus video and real mixed-DPI hardware test are PENDING; not DONE. No multiple rendered HWND fallback adopted. |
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
- Pending user evidence: actual visible frame/curve video, physical click/double-click/drag/scroll/focus on real apps, two attached monitors at different DPI, and negative-coordinate monitor placement. The enabled UI tools cannot control the native desktop; local hardware exposes only one 100% monitor. No screenshot/video is fabricated. Follow TESTING.md's 1a sequence and attach results before 1a can be marked DONE.
- Boundaries: Explorer settings/registration unchanged; no reservation helpers, fullscreen handling, morph panels, topology reload, Wallpaper Engine adapter, tray or acrylic implemented. No ETW idle result or motion measurement claimed. Topology/scale changes require restarting this 1a spike until 1d. Our test PID 728 exited; two pre-existing Awl processes from the user's separate `Desktop\Awl\dist` application were left untouched. Filter evidence by PID/executable path to avoid name collisions. **Stopped at 1a; 1b has not started.**
