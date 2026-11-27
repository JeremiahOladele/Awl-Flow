# Black border and white underlay

Owner authorization 2026-11-21: B4 accepted; apply pure black to the whole
border/section system and a tiny white underlay before top-bar work.

Frozen checks before measurement: opaque fill RGB exactly 0,0,0; one physical
pixel downward white underlay at 14% opacity; CPU and GPU output includes
underlay; all painted pixels fit the existing exact region/strip fringe;
field geometry and input thresholds unchanged. Old explicit-theme fixtures
retain their appearance unless underlay is enabled; eight retained outputs
must remain byte-identical. No new HWNDs, scene rebuild paths, polling,
crates or features. Native lifecycle/idle/recovery tests remain regressions,
not owner live acceptance. Preview only generated fixture content, reviewed
before sharing. Top bar and dock feature implementation remain unstarted.

## Implementation and evidence

Shipped config/awl.toml, config/b3-sections.toml and the default Theme use
#000000, with frame_underlay enabled. Explicit older theme tables default
the new optional boolean to false, preserving legacy fixtures/custom themes.
No appearance settings are hot-reloaded; restart the Rust dev shell.

GPU color rendering composites a white copy of the shared distance-field
coverage shifted down one physical pixel beneath the opaque black fill.
CPU rendering draws the same translated contour beneath the original path.
Labels and dock icons remain readable and unshifted. GPU distance exports
and the geometry function are unchanged. Renderer construction, CPU fallback
and GPU recovery all retain the selected underlay setting.

One-pixel displacement plus antialiasing fits the existing two-pixel fringe;
no extra surface/visual/HWND, region construction, contour extraction, CPU
per-pixel work during dragging or animation schedule was added. The GPU
performs an additional paint-field evaluation; live appearance and motion
still require owner review. B4 surface reuse/populated swap code is unchanged.

Verification:
- Offline workspace tests: 89 passed; offline release build and formatting pass.
- New explicit native test: 32 combinations (four edges, 96/120 DPI,
  attached/free, CPU/GPU). Every painted pixel is contained by the existing
  simplified exact region; opaque interiors are RGB 0,0,0; nonzero white
  underlay and premultiplied-alpha bounds verified. Log:
  target/black-theme-native.log. Native test passed in 4.77 seconds.
- All eight legacy raw BGRA exports byte-identical with their retained
  explicit old-theme configs. No retained images or baselines changed.
  Receipt: target/black-theme-legacy-eight/receipt.json.
- Synthetic preview target/black-theme-fixtures/preview.png reviewed:
  generated attached/free shapes on a neutral background with fixture labels
  only; no desktop capture, personal windows, titles or content.
- Full-shell startup remains sandbox-blocked at QuitHotkey::new/0x80070005.
  No new live timing, 300-second idle or device-loss result is claimed for
  this style slice. B4 acceptance is the owner's explicit confirmation;
  earlier caveats and D1 acceptance gaps remain recorded separately.

Release executable SHA-256: 4607059d2d2fec8036dd7fe975126d26adb51b5bd1386418e91f3a6fabe1296b.

Run after closing the previous Rust dev instance with Ctrl+Alt+Shift+Q:

    .\target\release\Awl-Rust-Dev.exe --config config/b3-sections.toml --log target/black-theme-owner.log

Files changed:
- config/awl.toml
- config/b3-sections.toml
- crates/config/src/lib.rs
- crates/render/src/gpu.rs
- crates/render/src/lib.rs
- apps/awl/src/main.rs
- crates/platform/tests/black_theme.rs (new)
- docs/BLACK_THEME_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md
- docs/TOPBAR_PLAN.md

Git was not run. Suggested commit: Use pure-black frame with subtle white underlay.
## Owner appearance refinement - 2026-11-21

Frozen before checking: use reference-like near-black #080808 (8,8,8),
increase downward underlay displacement to 1.5 physical pixels, retain 14%
white opacity. Existing input-region and geometry thresholds stay unchanged;
rerun the 32 native paint/containment combinations, then rebuild release.

Refinement verification: all 32 native combinations passed (3.99 seconds),
including #080808 opaque interiors and zero lost painted pixels with the
thicker shadow. Offline release rebuild passed. Synthetic near-black-preview.png
was privacy-reviewed: generated fixture shapes/text only. Existing eight
legacy comparisons and workspace tests were not repeated for this small
constant-only refinement; prior slice results remain historical evidence.
Changed: config/awl.toml, config/b3-sections.toml, crates/config/src/lib.rs,
crates/render/src/lib.rs, crates/render/src/gpu.rs,
crates/platform/tests/black_theme.rs, docs/BLACK_THEME_REPORT.md,
docs/PROGRESS.md, docs/DECISIONS.md, docs/TOPBAR_PLAN.md.
Suggested commit: Match reference near-black and thicken white underlay.
Git was not run.
