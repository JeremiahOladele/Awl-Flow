# Dock selection and covered-edge reveal

Frozen before measurement (2026-11-21): preserve Awl's near-black palette,
58.5-DIP left rail and fixed dock scale. Home selection receives an eased
neutral highlight; only the currently selected section may expand (Home is
the sole available section). Finite, interruptible pill/reveal motion.

Remove the protected-left exception. Covered border content hides on all
four edges. Physical cursor contact at a monitor edge reveals that edge;
keep it revealed while the pointer uses its border/controls, and hide again
after leaving. Capture and the power menu keep reveal alive. No cursor
polling, extra rendered HWND, dependency or Cargo feature. Ignore injected
mouse-hook events. Ordinary desktop motion must not cause rendering work.

GPU reveal uses the existing field and fixed surfaces, conservative input
while moving, latest-only exact input at settle, no per-frame contour
extraction or position-only scene rebuild. Existing make-before-break
swaps and device-loss lifetime paths stay intact.

Verification gates: state/geometry tests for all edges, negative monitor
coordinates, pointer retention/leave and interruption; workspace tests;
native field/paint/input and zero rebuild/empty-content checks; marked
10-second native idle counters; existing 20 renderer recovery trials;
eight legacy image exports byte-identical; format and release build.
Physical edge pressure, real dock interaction, smoothness and full-shell
idle remain owner checks. Native fixture evidence cannot close those gates.

The supplied 72x480 reference clip was inspected locally: selected inner
capsules grow to enclose their contents, with the following capsules moving
smoothly. Its blue/cyan colors are deliberately not used. Awl keeps the
existing neutral palette with Home selection easing from gray 0.15 to 0.22.
Home remains the sole section; no speculative category/pin/grouping work.

Coverage uses eligible tracked window bounds (normal and maximized), with
the previous protected-left exception removed. Contact at the exact physical
edge reveals that edge over windows, including fullscreen. Moving inward
within the edge/control depth plus 10 DIP retains reveal; leaving the lane
eases back over 200 ms. Corners may reveal two adjacent edges. Capture holds
the current reveal target. Detached blobs away from the edge are still
clipped when covered; edge contact reveals the attached border/controls.

The low-level hardware mouse hook never consumes input, ignores injected
events and wakes the UI only when the per-monitor edge state changes.
No hidden one-pixel input HWND or sensor region steals desktop clicks.
Covered pixels pass through once exact input settles. Transitions install
the existing shared-field motion superset once; GPU field coverage clips
paint, and the latest-only worker restores exact input at settle. Edges
reveal through eased coverage geometry without surface recreation. The
existing visual-offset drag and make-before-break paths are unchanged.

## Results

- Offline workspace: 102 tests passed (`target/autohide-workspace.log`).
- Native edge fixture: all four edges opened/closed; exact worker regions
  included the revealed samples, excluded other covered edges and passed
  the open desktop through. 112 updates, unchanged surface IDs, zero scene
  rebuilds and zero empty-content commits (`target/autohide-native.log`).
- Marked native 10-second quiet interval: presents 452 -> 452, commits
  113 -> 113. This measures the fixture, not the full live shell/hook.
- Existing native Home fixture: idle presents 52 -> 52, commits 13 -> 13;
  20/20 injected renderer loss/fallback/recovery trials passed
  (`target/autohide-recovery.log`). This does not certify whole-shell leaks.
- Synthetic contact sheet `target/autohide-fixtures/review.png` was visually
  inspected: hidden coverage and top/bottom/left reveal; no personal data.
- All eight retained legacy raw images are byte-identical on the final
  release (`target/autohide-legacy-eight/receipt.json`). No baseline changes.
- Final affected app tests, offline release build and format check passed.
  `target/release/Awl-Rust-Dev.exe` contains this implementation.

Physical hardware hook delivery, edge use on adjacent/mixed-DPI monitors,
fullscreen applications, dock focus/minimize/restore and smoothness are
owner checks. The sandbox's previously confirmed QuitHotkey access denial
prevents full-shell acceptance here; no full shell or real power operation
was started. D1 packaged/live/leak/long-idle acceptance remains open.

## Owner run

Close the previous Rust dev shell with Ctrl+Alt+Shift+Q, then from the repo:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/autohide-owner.log
```

Cover each edge with a normal/maximized test window; covered portions should
hide. Push the physical mouse to that exact screen edge; it should reveal
smoothly and remain usable while entering its controls. Move away to hide.
Check Home expansion/neutral selection, app activation/minimize/restore,
capture and Escape, both sides of monitor seams, and fullscreen reveal.
Leave the power menu cancelled during this UI check. Exit with the same
hotkey. Do not run a second dev instance on top of the previous one.

## Files changed

- `apps/awl/src/main.rs`
- `apps/awl/src/shell_geometry.rs`
- `apps/awl/src/auto_hide_tests.rs`
- `crates/core/src/auto_hide.rs`
- `crates/core/src/home_dock.rs`
- `crates/core/src/ui_motion.rs`
- `crates/core/src/lib.rs`
- `crates/platform/src/edge_reveal.rs`
- `crates/platform/src/lib.rs`
- `crates/render/src/home.rs`
- `docs/AUTOHIDE_REPORT.md`
- `docs/PROGRESS.md`
- `docs/DECISIONS.md`

Generated fixtures/reference copies/logs remain under target; no evidence
baseline images were edited. Git was not run. Suggested commit message:
`Animate Home selection and reveal covered border edges on cursor contact`.
