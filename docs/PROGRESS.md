# Awl progress

Updated: 2026-10-12. Phase 1 authorized in checkpoints; 1a now IN PROGRESS. Phases 2 onward remain unauthorized.

| Piece | Status | Evidence / remaining work |
| --- | --- | --- |
| Architecture document preparation | DONE | ARCHITECTURE.md covers all requested topics, with primary-source links, explicit unresolved feasibility and phase gates. Documentation validation recorded below. This status means the document was written, not that the architecture works or is approved. |
| Architecture review / roadmap phase 0 | DONE | User confirmed revised documentation and lifted D011 for Phase 1 only, with checkpoint stops. |
| Frame architecture revision | DONE | ARCHITECTURE.md section 4A compares click-through and both motion paths, sparse textures, work area/fullscreen; revised material/WPE/provider scope and phase gates recorded. Documentation done only; no prototype measurements exist. |
| Decisions and progress records | DONE | DECISIONS.md distinguishes user requirements, proposals and unresolved research; this file records actual implementation status. |
| Native feasibility / workspace (phase 1) | IN PROGRESS | 1a authorized and starting; full gate remains unmet. |
| 1a — workspace/frame/input/mixed DPI | IN PROGRESS | Implementation and actual runtime/manual evidence pending. Cross-process click-through failure stops before 1b. |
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

Primary research uses Microsoft and Wallpaper Engine documentation linked beside claims. Local verification checks required topic coverage, local links, Markdown fences, Git whitespace errors and absence of feature code. There is no application screenshot or test result to attach, since this task intentionally creates no application. A build cannot be checked until phase 1 creates a Cargo workspace; build health is currently NOT APPLICABLE, not passing.

Verification run on 2026-10-12: all three files were nonempty; Markdown fences were balanced; all nine requested topic checks passed; the local decision evidence link resolved; `rg --files` listed only these three Markdown files; `git diff --cached --check` passed with no whitespace errors. Git was initialized in the previously empty workspace for the documentation commit.

Revision inputs on 2026-10-12: read design/DESIGN_BRIEF.md and inspected all six reference images. They are user-supplied inspiration, not Awl runtime evidence. Revision verification passed: all three docs nonempty, local links resolved, fences balanced, all 18 revision-topic checks present, `git diff --check` without whitespace errors, and no Rust/Cargo files. Search confirmed the superseded mandatory-blur/compositor-only/universal-adaptation gates were removed. Design files remain user-owned inputs; this revision commit stages only the three docs.

For future DONE entries, attach meaningful tests plus screenshots/video for visible behavior and traces for performance/compositor claims. Identify commit, OS/build, GPU, monitor setup, configuration and limitations. Compilation alone never passes a feature gate.
