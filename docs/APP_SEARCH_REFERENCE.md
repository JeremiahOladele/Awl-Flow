# Reference search motion - 2026-11-28

Owner requested the drop/bounce and resizing shown in the uploaded video.
Reviewed the42-frame30fps clip (724x582); observed springy row landing and a
panel top that overshoots then settles, with its input anchored at the bottom.
This is a visual motion match, not a claim of identical source animation curves.
No reference app identities, artwork or wallpaper are copied into fixtures.

Changes in crates/core/src/app_search.rs:

- ROW_EXIT_SECONDS0.06; ROW_DROP_SECONDS0.15. Side exit precedes downward collapse;
  upward page replacement can move concurrently to avoid a wheel-scroll pause.
- Finite normalized damped response: damping6 and angular frequency10 over the
  normalized150ms interval. A visible first overshoot and smaller rebound end
  at the exact target. Both rows and section top use this response.
- Keep the exact dt<=0 position guard. No unbounded spring tail, idle timer or
  polling. Guard the animated section top so its overshoot cannot clip live rows.
- Existing content-fit depth/reserve/input sharing, favorite order, scrolling,
  source-specific dismissal and opaque styling remain in place.

Acceptance recorded in APP_SEARCH.md before measurements. Every existing
assertion, threshold and baseline remains unchanged.

| Gate | Result | Evidence |
| --- | --- | --- |
| Core search tests | PASS12/12 | target/search-reference-core.log |
| Format | PASS | target/search-reference-format.log |
| Workspace | PASS183,69 ignored, zero failures | target/search-reference-workspace.log |
| Native fit/side-exit | PASS: stable IDs, zero rebuilds/empty commits;6 generated frames | target/search-reference-native-review.log |
| Native motion/10s idle | PASS: stable IDs, zero rebuilds/empty commits, presents/commits delta0/0 from204/51 | target/search-reference-native-idle.log |
| Native focus/cleanup | PASS:2 common opening paths, foreground text route, capture cleanup | target/search-reference-focus.log |
| Fresh offline release | PASS: new target/search-reference-build,2m03s | target/search-reference-release.log |
| CPU8/GPU8 legacy comparisons | PASS8/8 CPU and8/8 GPU byte-identical; pre-blur CPU8/8 controls identical | target/search-reference-legacy/receipt.json |

Preview: target/search-reference-review/review-sheet.png, reviewed for privacy:
generated names, square icons and a generated gradient only. The reference clip
was used for internal motion review; it is not included in deliverable evidence.
Preview SHA256:
`252071D4377CB69778B7AF5CBAB20BFB23B240E1FEB74A650B5721DCDCD878B7`.

## Reproduce

```powershell
cargo test --offline -p awl-core --lib app_search::tests
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_side_exit_fit_preview -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-reference-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-reference-build/release/Awl-Rust-Dev.exe -Output target/search-reference-legacy
```

Release SHA256:
`741E3A2F0DD8FAC8A60534F8D61C7B21948E5FFDCB390A896D2E8D454CA9173A`.
Existing release warning: unused shell_geometry::reach.
Receipt contains all eight passing cases and the exact release hash above.
All gates for this slice passed; stop for owner visual verification.

Close prior Rust Awl with Ctrl+Alt+Shift+Q, then launch in **Command Prompt**:

```cmd
start "" ".\target\search-reference-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-reference-owner.log
```

No hardware Win/wheel/edge interaction or real launch certified by these fixtures.
Static native idle excludes live clock/status and is not a full-shell ETW trace.
Owner visual comparison remains required. Older hook/dwell/blur work stays pending.

## Files changed for this slice

- crates/core/src/app_search.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_REFERENCE.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Earlier slices also remain in the working tree. No Git writes, dependencies or
Windows crate features added. Suggested commit:
`Match search landing and resize to reference motion`.
