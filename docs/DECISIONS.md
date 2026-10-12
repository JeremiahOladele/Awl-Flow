# Awl decisions

Date: 2026-10-12. Revised architecture confirmed; Phase 1 only authorized with checkpoint stops. Decisions do not imply tested functionality.

| ID | Status | Decision / rationale |
| --- | --- | --- |
| D001 | ACCEPTED — amended by review | Rust with `windows`; Win32, D2D/DWrite, DXGI flip-model chains and DirectComposition. Custom retained UI; compositor preferred, transition-scoped vsync drawing allowed for comparison. No work while idle. Prohibited frameworks/runtimes remain excluded. |
| D002 | ACCEPTED — user requirement | Event-driven operation; near-zero idle CPU and roughly 10–40 MB RAM target; one executable; PMv2 DPI and multiple monitors. Targets require measured evidence. |
| D003 | ACCEPTED — user requirement | One authoritative settings file; ZIP plugins, icon packs and saved templates. |
| D004 | ACCEPTED — user requirement | Explorer coexistence first; replacement shell last with safe revert. Honest progress, decisions, evidence and commits per completed piece. |
| D005 | APPROVED — with frame amendment | Workspace graph retained; one overlay HWND and continuous frame per monitor. Strip/panel-sized chains within the root visual tree. Native ABI crate deferred. Only `Awl.exe` shipped. |
| D006 | APPROVED | Windows 11 build 22621+ baseline, x64 first. Solid tinted frame default; acrylic optional and not a Phase 1 blocker. |
| D007 | APPROVED | TOML schema v1, strict validation, transactional hot reload and package pins; add frame/bar-edge and spring settings. No settings split across plugins/registry. |
| D008 | DEFERRED | Declarative extensions only now. Native isolated host proposal retained as future research after core shell works; no native host/ABI scaffolding authorized. Wasm remains excluded. |
| D009 | ACCEPTED FINDING — v1 scope revised | Universal external palette subscription remains unproven. V1 allows surface open, system settings-change message and manual refresh. Phase 1 tests whether Wallpaper Engine emits notifications; absence is not a failure. No universal live-adaptation gate or idle polling. |
| D010 | APPROVED | Signed Alpha/Beta/Release channels with SemVer prereleases, side-by-side staging and rollback using the same exe as helper. |
| D011 | LIFTED — Phase 1 only | User confirmed revision and authorized 1a. Stop/report after each checkpoint 1a/1b/1c/1d. Phases 2 onward remain unauthorized; failed continuous-frame click-through stops work before 1b. |
| D012 | REQUIRED BY REVIEW | Config-generated continuous frame with concave panel joins, selectable bar edge, shared palette/radii, work-area insets and fullscreen yield; design brief is authority. |
| D013 | REQUIRED COMPARISON — selection pending evidence | Prototype compositor rounded clips/corner fillers and transition-scoped vsync D2D outline redraw in Phase 1. Final recommendation uses measured frame timing, CPU/GPU, memory and input alignment. Sustained per-frame drawing only for visible visualizer with audio playing. |
| D014 | FEASIBILITY CANDIDATE | Region-driven click-through preferred; compare layered styles and multiple HWNDs. No assumption that DComposition alpha or HTTRANSPARENT passes cross-process input. Test nonrendering appbar helpers for four-edge reservation; multiple rendered HWNDs need architecture review. |
| D015 | REQUIRED SCOPE — NOT IMPLEMENTED | Phase 6 includes notifications/history, Wi-Fi/Bluetooth/volume/brightness/battery, media, dashboard tabs, `>` launcher, tray host and widgets/visualizer with individual feasibility/evidence. |
| D016 | PROPOSED DEFAULT — test in 1b | Preserve Explorer taskbar visibility/auto-hide preference, respect its reservation and keep it clickable. Supported auto-hide is optional opt-in with saved state, verification and independent Settings restore. No native taskbar mutation in 1a; no kill/hide/private registry approach. |
| D017 | REQUIRED EVIDENCE | TESTING.md supplies reproducible video/PresentMon/CPU/GPU/memory/ETW steps and responsibility split. Runtime geometry probes are supporting evidence, not a substitute for real human input/video at mixed DPI. |
| D018 | IMPLEMENTED CANDIDATE — 1a gate still open | Solid path uses WS_POPUP with TOOLWINDOW/NOACTIVATE/TOPMOST/NOREDIRECTIONBITMAP, one shaped overlay per monitor. Shared integer rounded-hole polygon feeds SetWindowRgn and D2D; four disjoint strip chains. Local probes pass on one DPI-96 monitor; physical input/mixed-DPI evidence pending. No multiple rendered HWNDs. |
| D019 | CHECKPOINT SCOPE | Create only working crates in 1a; broader UI/config/package/plugin/service crates wait for their authorized phase. Initial TOML frame/theme subset is genuine and static; no schema/hot-reload stubs. Operational diagnostic flags/logs and external evidence scripts are test instrumentation. |
| D020 | ACCEPTED — user test adjustment | User explicitly authorized computer-use testing and accepted partial single-monitor evidence. Simultaneous mixed-DPI is UNAVAILABLE; 100% pass recorded separately. Stop for user to set 120%, then repeat at reported actual DPI. Sequential scale tests do not prove mixed-monitor transfers; no display-setting changes by agent. |
| D021 | IMPLEMENTED — diagnostic improvement | Default log at LOCALAPPDATA/Awl/logs/phase1a.log; create explicit log parent folders. Toolwindow omission from sky's window list is recorded as a selection limitation, not an inferred startup failure. |
| D022 | ACCEPTED — scale correction | User selected 125% rather than previously planned 120%. Second sequential run must use actual reported DPI; runtime confirms DPI 120 (125%) with 10/40/30-pixel frame/bar/radius. No simultaneous mixed-DPI claim. |
| D023 | EVIDENCE RECORDED — checkpoint stop | 1a completed under user's accepted partial-evidence adjustment: actual 100% and 125% single-monitor passes with retained retry caveats. Simultaneous mixed-DPI/video helper gaps are UNAVAILABLE; full original hardware gate not claimed. No multiple rendered HWNDs or code change for 125% repeat. Stop/report before 1b. |

## Review history

2026-10-12, initial proposal committed as `6dc6726`: D005–D008 and D010 were proposals; D009 was unresolved research; D011 required docs-only work. User subsequently approved D005/D006/D007/D010, deferred D008, accepted D009 with v1 refresh triggers, and requested the frame/motion/material/provider amendments above. This revision supersedes the compositor-only animation and mandatory-acrylic Phase 1 gates. D011's lifting remains conditional on the next user confirmation; later phases remain unauthorized.

2026-10-12, subsequent confirmation: user approved revision `f14e1c8`, lifted D011 for Phase 1 only, specified checkpoints and required taskbar research/testing instructions before code. The conditional boundary above is now satisfied for 1a; later phases remain unauthorized.

Evidence and sources: [ARCHITECTURE.md](ARCHITECTURE.md). Future entries must record date, changed choice, reason, approval where required, and affected gates. Never overwrite decision history to imply a proposal was previously accepted.
