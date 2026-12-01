# Usage details slice — 2026-11-29

Frozen before implementation/measurement. Filled category glyphs retain the existing
layout/hit geometry. Awl logo hover and application hover details gain read-only
CPU/RAM/GPU rings below the name. Status details stay unchanged. No resource controls.

CPU is owning-process CPU time / elapsed time / logical CPU capacity. RAM is working
set MiB and percentage of physical RAM. GPU is the busiest reported process engine;
unsupported counters, inaccessible/exited processes and warm-up show N/A. The owning
process is measured, not an inferred executable-name group or complete child tree.
Sampling requests occur at most once per second while a usage panel is visible;
closed panels disarm their timer and worker waits. No identity/query logging.

Acceptance gates: workspace tests and format pass; numeric normalization, unavailable
states and target lifetime tests pass; expanded details remain within viewport and
use the shared field/input coverage; native preview and attached/detached lifecycle
retain four/five/four surfaces, zero empty-root commits and position-only rebuilds;
ten seconds closed idle adds zero presents/commits; CPU8/GPU8 legacy identity passes.
Review only generated previews. New offline release directory; preserve all previous
releases. Physical owner verification remains required for real process attribution,
hover/click/focus, monitor DPI and GPU provider availability. No threshold changes.


## Final results — 2026-11-29

Automatic software slice COMPLETE; physical owner acceptance OPEN.
Workspace215 passed/0 failed/85 ignored; format/diff PASS. Native usage UI18 cases,
342 frames: three panel sources, maximized/normal covering windows,96/120/144DPI;
four/five/four surfaces, exactly two populated swaps per case, stable surface IDs
between swaps, zero position-only rebuilds and zero empty-root commits. Closed10s
idle delta0 presents/0 commits. Input tested against the shared field with the
existing2px fringe allowance. Viewport geometry336 cases: seven heights, four DPIs,
four source types, three anchors. All nine generated full frames and detail crops
reviewed; no personal content. Current title/reading binding is fixed at dwell-open,
so dock reordering cannot sample a different process beneath an old title.

Native sampler tests cover own-process RAM/CPU warm-up, birth mismatch, unavailable
GPU, bounded retarget coalescing and closed-worker sleep. Final rate hardening has workspace
test coverage; title binding compiled with the final workspace and was reviewed.
The broad native UI matrix exercises current geometry/paint. Real application/host/child-process
attribution and GPU-provider behavior remain owner-run. This is owning-process
usage, not an aggregated application tree. No installed apps were launched.

Final fresh offline release SHA256: 1DA951E4A588B1ACE2C5C3D3FFEBBADDD798D7F7EBF46962A72C71AE01535C1F.
CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL, unchanged baselines, receipt hash matches.
Evidence: target/usage-workspace-delivery.log; usage-format-delivery.log;
usage-diff-delivery.log; usage-release-delivery.log; usage-native-reviewed.log;
usage-legacy-delivery.log; target/usage-rings-legacy-delivery/receipt.json.
Earlier interim logs/receipts are superseded. The debug native run was cancelled
for speed without an assertion failure; both release-mode matrices passed18/342.

AppsFolder repair unchanged: prior96/96 mixed-kind resolution, generated helper
launch/matching PASS. Not re-run in this display slice; real installed launches
and physical activation remain owner-run. Metrics lookup never launches an item.

Command Prompt (close prior Rust Awl using Ctrl+Alt+Shift+Q):

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\process-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/process-usage-rings-owner.log
~~~

## Reproduction commands

Run from the repository root. The release target was NEW for the initial build;
verification rebuilds belong to this same candidate, before delivery. Close any
process using this candidate before rebuilding. Prior release targets are retained.

~~~cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl-platform --lib usage::tests -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev hover_detail::tests -- --nocapture
cargo build --offline --release -p awl --target-dir target/process-usage-rings-build
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/process-usage-rings-build auto_hide_tests::usage_details_coverage_lifecycle_and_idle -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/process-usage-rings-build/release/Awl-Rust-Dev.exe -Output target/usage-rings-legacy-delivery
~~~

Native generated review: target/usage-details-review; nine full frames plus
usage-panel-review.png. All use synthetic labels and deterministic numeric values;
the separate native sampler test queries only the test process. Warm-up displays
N/A. The native fixture asserts the title is actually populated. Source/coverage
uses the shared CPU field, four stable attached surfaces, one populated detach
swap to five and one populated reattach swap to four. Input uses the existing
2-physical-pixel contour-fringe allowance; no thresholds were changed.

Implementation references: [process memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo),
[language-neutral PDH counters](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw),
[wildcard PDH arrays](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhgetformattedcounterarrayw).
No adapter-wide VRAM figure is represented as selected-process GPU utilization.

## Files changed in this slice

- apps/awl/src/auto_hide_tests.rs
- apps/awl/src/dock.rs
- apps/awl/src/hover_detail.rs
- apps/awl/src/main.rs
- crates/core/src/home_dock.rs
- crates/core/src/lib.rs
- crates/core/src/usage.rs (new)
- crates/platform/src/lib.rs
- crates/platform/src/usage.rs (new)
- crates/render/src/home.rs
- crates/render/src/lib.rs
- docs/DECISIONS.md
- docs/HANDOFF.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/USAGE_DETAILS.md (new)

Earlier dirty files remain preserved. No Cargo dependency/feature changes in this
slice; the pre-existing Cargo.lock change is retained. Git remains read-only.
Suggested commit: feat: add filled dock icons and live process usage details
