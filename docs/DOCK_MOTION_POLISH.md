# Wider pills, growing icons and travelling hover

Frozen before measurement (2026-11-21): widen inner section capsules from
29 to 35 DIP (outer container 41 DIP where the rail permits), keeping app
icons 23 DIP and the border 58.5 DIP. Icons grow from zero to their normal
size as their rows are revealed; rapid close/reopen reverses continuously.
Use one hover highlight whose rectangle glides between the previous and
current targets over 160 ms, with 120 ms entry/exit fading. Preserve Awl's
palette, category filtering, click mapping and finite idle scheduling.

Gates: unit checks for icon growth, travelling hover position/reversal and
settle, plus existing section tests; native category motion with unchanged
surfaces, no rebuilds/blank-content commits and marked 10-second idle;
existing 20 renderer recoveries; eight legacy raw images byte-identical;
format and offline release build. Physical feel remains owner acceptance.
No new crate/feature, polling, HWND or scene lifetime changes. No Git.

## Implementation

The inner capsule is 35 DIP wide and outer container 41 DIP, constrained
when a custom rail is narrower. Full-size icons remain 23 DIP, leaving
6 DIP per side in the normal rail. Vector category glyph size and colors
remain unchanged.

Each visible app row has an interruptible 180 ms growth value. Growth starts
when the expanding capsule reaches the row, rather than finishing while
the row is still hidden. Size and opacity grow together, reverse on close,
and stop exactly at the endpoint. Rows still clip to their current capsule.

The hover rectangle eases its four bounds from the current displayed shape
to the new header/app/navigation/power target over 160 ms. Moving again
retargets its current position. Entering/leaving fades over 120 ms. The
marker paints beneath icons with the same neutral palette. It is clipped
to capsule surfaces while travelling between them. Category-aware app hits
avoid targeting a closing Home row when hovering its filtered-view copy.

All animation uses existing finite motion scheduling and existing fixed
surfaces. No CPU contour extraction is added to the content-only path.
The previous release binaries and running processes are left alone.

## Evidence

- Synthetic native category fixture: 194 updates, unchanged surface IDs,
  zero rebuilds and zero empty-content commits (`target/polish-native.log`).
- Marked 10-second native idle: presents 780->780, commits 195->195.
- Existing renderer recovery: 20/20 (`target/polish-recovery.log`). This
  remains fixture evidence, not full-shell leak or physical-input acceptance.
- `target/polish-preview.png` was inspected: generated placeholders only;
  widened spacing, partial icon growth and travelling hover are visible.
- Unit coverage includes zero/partial/full growth, hover travel between
  targets, continuous reversal and exact settle, plus existing section tests.
- All 108 workspace tests passed (`target/polish-workspace.log`).
- All eight retained legacy raw images are byte-identical on this release
  (`target/polish-legacy-eight/receipt.json`); no baseline images changed.
- Offline release build and format check passed. The new executable is
  `target/polish-build/release/Awl-Rust-Dev.exe`.

## Owner run

Close the previous Rust shell with Ctrl+Alt+Shift+Q, then run from the repo:

```powershell
.\target\polish-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/polish-owner.log
```

Check spacing around real icons; open/close and quickly reverse sections;
move between adjacent and distant headers/apps to check the travelling
hover. Check category app clicks, auto-hide and a quiet settled interval.
Live feel, physical interaction and full-shell idle remain owner-run.

## Files changed

- `apps/awl/src/main.rs`
- `crates/core/src/home_dock.rs`
- `crates/core/src/ui_motion.rs`
- `crates/core/tests/dock_sections.rs`
- `crates/core/tests/dock_motion_polish.rs`
- `crates/platform/tests/dock_sections.rs`
- `crates/render/src/home.rs`
- `docs/PROGRESS.md`
- `docs/DECISIONS.md`
- `docs/DOCK_MOTION_POLISH.md`

Suggested commit: `Widen dock pills and animate icon growth and travelling hover`.
