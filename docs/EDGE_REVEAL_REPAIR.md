# Full edge reveal repair - frozen acceptance, 2026-11-28

Owner reports revealed border ends and left dock/status/power clipping only
with a covering window. Scope: repair shared reveal geometry; no unrelated UI,
search-launch, blur, architecture, dependency, HWND or Windows setting changes.
Owner screenshots are diagnostic references only; never copy them to evidence.

Source finding: reveal reservations stop at adjacent rail + blend +4 DIP guards.
Remaining window caps expand by window margin/smoothing and clip end controls.
Attempt1 will give the active rail its full long-axis extent, while keeping wide
panel reservations inset and retaining native taskbar influences under D075.

Frozen gates before measurement:

- CPU f64 reference: each fully revealed rail has exactly the uncovered border's
  inside/outside coverage for its full length, under a generated covering window,
  at96/120/144/192 DPI and640x300,960x540,1600x900,1920x1080 DIP. Zero mismatches.
- At full left reveal, actual production logo/app/header/status/clock/power
  bounds retain every sample the uncovered field paints; zero clipped samples.
- Existing edge midpoint isolation and centered search-span assertions remain
  unchanged. The rectangle-only assumption excluding all shared corners is
  replaced BEFORE measurement by exact full-rail corner ownership; wider panels
  remain guarded and unopened edge interiors remain hidden. This changes corner
  expectations to match owner full-span behavior, not a numeric threshold.
- Closed/no-reveal coverage unchanged; D075 collapsed/revealed and yield policy
  preserved, including a revealed taskbar during adjacent rail reveal.
- Existing native fixed-surface/exact-region/10s static idle gate:0 rebuilds,
  0 empty commits,0 idle presents/commits; add full-span endpoint/controls checks.
  Synthetic generated layout only; privacy-review all exported images.
- Workspace/format; fresh offline release in NEW target/full-edge-reveal-build;
  corrected existing CPU8/GPU8 legacy byte identity; exact CMD start line.

Up to3 distinct bounded targeted fix attempts under AGENTS. A failing target
reproduction starts the repair; unrelated acceptance failure stops immediately.
Do not relax gates/baselines or add new certification/oracles. Real desktop
reveal/hover/click/actual auto-hidden taskbar behavior remains owner verification.

Coverage completion before release: the same zero-mismatch covering-window
contract also needs off-screen window pieces, which acquire margin/smoothing in
the existing field. Add8/64-DIP overhang fixtures before measuring that case;
all original metrics/assertions remain unchanged. Viewport reservations stay
the shared source. If needed, extend window subtraction only at viewport exits
by the existing margin+smoothing+4 bound so off-screen pieces cannot bleed back.

## Repair evidence

Attempt1 restored the rail ends, but a targeted 8-DIP off-screen overhang
reproduction still failed. Attempt2 extends only window-subtraction cuts leaving
the viewport by window_margin + window_smoothing + 4 DIP, preventing off-screen
window pieces from bleeding back. Visible reservations remain the shared drawing
and input geometry. Native taskbar influences retain Tracker's D075/yield policy.
No third attempt was needed.

Eight geometry tests PASS. The full-length protocol samples each along-edge
physical pixel center at three rail depths (half physical pixel, half band,
band minus half physical pixel), all four edges, four DPIs and four DIP sizes
listed above: zero coverage mismatches. This is not exhaustive 2D pixel equality.
Production home_layout logo, app/header, clock, status and power rectangles use
3x3 samples each; overhang fixtures cover 8/64 DIP at four DPIs and all edges.
Closed coverage, midpoint isolation, centered search and taskbar policy pass.

Native generated fixture PASS: 112 updates, 0 surface rebuilds, 0 empty commits;
marked 10-second static idle presents/commits stay 452/113 (delta 0/0).
Original midpoint/center assertions plus full-span endpoint input checks pass.
Generated 1600x900 production-layout preview checks control input centers and
exports five frames; nine existing motion frames were refreshed. All fourteen
images were privacy-reviewed; owner screenshots were not copied into evidence.
Shared corners intentionally follow the active rail; their appearance needs
owner review. No full-frame identity to the uncovered four-edge scene is claimed.

Workspace: 197 passed, 0 failed, 77 ignored. Format and git diff --check PASS.
Fresh offline release in NEW target/full-edge-reveal-build completed in 2m37s.
One existing unused reach function warning remains. SHA256:
C5EE766F6507EF4F88F01548714A085D8FC934C96F9B4296E0D0D4D3A4152766.
No product code changed after release. Legacy image identity PASS: CPU8/8, GPU8/8, pre-blur CPU8/8, unchanged baselines.
Receipt target/full-edge-reveal-legacy/receipt.json has eight passing cases and
its binary hash matches this release. Earlier release directories and commands
are preserved.

## Exact commands

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::covered_edges_ease_on_fixed_surfaces_and_settle_exactly -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::full_edge_production_controls_preview -- --ignored --exact --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/full-edge-reveal-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/full-edge-reveal-build/release/Awl-Rust-Dev.exe -Output target/full-edge-reveal-legacy
```

Logs: target/full-edge-reveal-{attempt2,native-final,preview-final,workspace,
format,release,legacy}.log. Generated review:
target/full-edge-reveal-review/{full-edge-sheet,left-control-comparison,motion-sheet}.png.
These fixture checks do not certify real desktop tracking, foreground behavior,
actual taskbar interaction, real launches or full-shell ETW/leaks.

Close the previous Rust Awl with Ctrl+Alt+Shift+Q, then use Command Prompt:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\full-edge-reveal-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/full-edge-reveal-owner.log
```
