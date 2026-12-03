# Bottom-edge search trigger: only fullscreen and the taskbar block — 2026-12-02

Owner report: "Pressing your cursor against the bottom center of the screen to reveal the start menu is not reliable. Rarely ever works."

Diagnosis:
- The 300 ms bottom-edge dwell was "blocked by any window owning the edge or revealed Explorer taskbar" (owner decision 2026-11-27, `Tracker::search_edge_blocked`).
- With the taskbar hidden the work area is the full monitor, so a maximized window's visible frame covers the bottom pixel row. The owner usually has one open, so the trigger was blocked nearly always.

Owner decision (2026-12-02): "Only fullscreen + taskbar". This replaces the 2026-11-27 rule.

## Design

- `search_edge_blocked(monitor, point)` blocks only when a revealed (not collapsed) Explorer taskbar contains the point. The collapsed thin taskbar still yields, as before (D075).
- The edge also stays blocked while the monitor's foreground app is fullscreen (`Tracker::fullscreen`: a borderless window covering the monitor, or a D3D fullscreen app). `observe_edge` checks this, together with the taskbar rule.
- Ordinary and maximized app windows no longer block. The 300 ms dwell, the trigger span, the epoch suppression and the single opening are unchanged.

## Acceptance gates (frozen before measuring)

E1. Reproduction (must fail before the fix): a maximized app window covering the whole monitor does not block the bottom-centre trigger point. A normal window touching the bottom edge does not block it either.
E2. Unchanged: a revealed taskbar at the point blocks; a collapsed thin taskbar does not; minimized and cloaked windows never block.
E3. The existing assertions that "covering windows block" are replaced by E1, as the owner decided. No other test changes.
E4. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU identical to the accepted spring release; a fresh release.

Owner-run:
1. With a maximized app open, rest the pointer on the bottom centre: search opens after about 0.3 s.
2. In a fullscreen game or video it does not open.
3. With the Explorer taskbar revealed, the taskbar wins.

## Result — 2026-12-02

All gates pass.
- E1: `maximized_and_normal_windows_do_not_block_the_bottom_trigger` was written first and failed ("maximized"). It passes after the fix (fix attempt 1).
- E2: `collapsed_taskbar_yields_revealed_and_covering_windows_block` still checks that a revealed taskbar blocks, a collapsed thin one yields, and minimized and cloaked windows never block.
- E3: that test's "covering app window blocks" assertions were removed, as the owner decided; nothing else changed.
- Fullscreen: `observe_edge` now also requires that the monitor is not fullscreen (`Tracker::fullscreen`). That depends on the live foreground window, so it is owner-run.
- E4: workspace 318 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases.

Release: target/search-edge-release/release/Awl-Rust-Dev.exe, SHA-256 940F10EA389091F7386B08D2A57AAE43A5FDD40CCEF13F9A8ED98BE85FA2EF21.
