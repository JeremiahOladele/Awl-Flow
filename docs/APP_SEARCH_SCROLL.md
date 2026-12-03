# Search scrolling, favorite order and fitted results (2026-11-28)

## Authorized repair and current validation

Owner permitted preserving exact position when no animation time elapsed.
RowEase now returns its current active state for dt<=0 without recalculating
the polynomial. The exact-equality reversal assertion remains unchanged and
passes. Historical STOP reports below are retained as superseded records.

Current behavior:

- Wheel scrolling advances three rows per detent, accumulates partial deltas,
  clamps at both ends and keeps keyboard selection in the visible page.
- Favorites sort first in the order favorited, persisted in the existing JSON
  array. Removing/re-adding a favorite places it last among favorites. Existing
  saved arrays keep their recorded order; original chronology from older sorted
  files cannot be recovered. No search history is stored.
- Removed rows slide out to the right and fade over80ms. They stop being hit/
  launch targets immediately. Surviving rows and the section top stay put during
  this departure, then move to their new positions over110ms with a small finite
  landing bounce on rows. The section top eases without overshoot.
- Fewer results shorten the section, anchored above the fixed search field.
  Zero results retain a compact empty-state area. Many results use the fitted
  maximum page size and scroll. Clear/backspace/Hidden apps changes reset the
  scroll position; keyboard navigation keeps its selection visible.
- Current animated bounds drive drawing, section depth/reserve and pointer-leave/
  outside-click retention. The maximum nominal surface remains reserved so
  resizing does not recreate textures. Previous Win-vs-edge dismissal stays.

Tuning lives in crates/core/src/app_search.rs: ROW_EXIT_SECONDS0.08,
ROW_DROP_SECONDS0.11; RowEase uses a finite ease-out-back curve (coefficient1.1).
Combined exit/drop budget190ms; zero-time retarget preserves exact position.

| Gate | Result | Evidence |
| --- | --- | --- |
| First repaired core gate | PASS11/11, every old/new assertion unchanged | target/search-fit-core-repair.log |
| Format | PASS | target/search-fit-format.log |
| Offline workspace | PASS182,69 ignored, zero failures | target/search-fit-workspace.log |
| Favorite persistence/refavorite and failure rollback | PASS | Workspace tests |
| Native fitted-section fixture | PASS: stable IDs, zero rebuilds/empty commits, six generated frames | target/search-fit-native-review.log |
| Existing native motion/10s idle | PASS: stable IDs, zero rebuilds/empty commits; presents/commits delta0/0 from204/51 | target/search-fit-native-idle.log |
| Native focus/text/capture cleanup | PASS for both common opening paths | target/search-fit-focus.log |
| New offline release | PASS: new target/search-fit-build;2m06s | target/search-fit-release.log |
| CPU8/GPU8 legacy identity | PASS8/8 CPU and8/8 GPU byte-identical;8 pre-blur CPU controls also identical | target/search-fit-legacy/receipt.json; target/search-fit-legacy.log |

Privacy-reviewed preview: target/search-fit-review/review-sheet.png. Only generated
app names, square artwork and a synthetic gradient background appear. SHA256:
`4C5BBAFC9F908F22A8BD5550C0E86DB5A4273B682E8130D6C3D45FE12D970339`.
The existing idle fixture excludes live clock/status; it is not a full-shell
ETW trace. Physical wheel/Win/edge and real app launch remain owner checks.
Older hook hardening/taskbar-aware dwell/blur amendments remain pending.

## Reproduce current slice

```powershell
cargo test --offline -p awl-core --lib app_search::tests
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_side_exit_fit_preview -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-fit-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-fit-build/release/Awl-Rust-Dev.exe -Output target/search-fit-legacy
```

Release SHA256:
`614A29B4AEBB4475E71751FADAC56075198826791D5A077D9CEAFE5908CB6B14`.
Release emits the existing unused shell_geometry::reach warning.
The legacy receipt contains all eight passing cases and this exact binary hash.
All gates for this authorized slice passed. Stop for owner verification; physical
wheel/edge/Win and real app launch remain NOT RUN by owner.

Close prior Rust Awl with Ctrl+Alt+Shift+Q, then launch from **Command Prompt**:

```cmd
start "" ".\target\search-fit-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-fit-owner.log
```

## Current slice files

- apps/awl/src/app_search.rs
- apps/awl/src/search_preferences.rs
- apps/awl/src/app_search_tests.rs
- apps/awl/src/main.rs
- crates/core/src/app_search.rs
- crates/platform/src/app_search.rs
- crates/platform/src/lib.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_SCROLL.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

This list covers the combined unfinished scroll/order slice and authorized repair,
not all earlier changes in the working tree. No dependencies, Windows crate
features, baselines or thresholds changed; no Git writes.
Suggested commit: `Scroll search in favorite order with side exits and fitted reflow`.

---
## Historical STOP records

## Side-exit/content-fit amendment

Owner authorized rapid sideways removal, then downward landing bounce, plus a
shorter section when fewer results remain. Draft:80ms side exit; hold surviving
geometry/section height during departure; then110ms finite drop/resize. Removed
decorations are noninteractive immediately. Section remains bottom-anchored;
production depth/reserve uses animated view, outside-click/edge-leave retention
uses its current size. Scroll/favorite-order changes remain included.

Acceptance appended to APP_SEARCH.md before measurement. First amended gate:

```powershell
cargo test --offline -p awl-core --lib app_search::tests
```

**10 passed, 1 failed**; target/search-fit-core.log. All eight pre-existing tests
pass, including the prior ghost-hit assertion. New sequencing/resize and wheel
tests pass. The new `side_exit_query_reversal_is_continuous_at_zero_dt` exact
equality assertion fails: actual545.0468 vs expected545.0469, approximately
0.000061px internally. Back-ease polynomial evaluation at t=0 causes rounding
despite no elapsed time. Proposed fix: preserve exact current value for dt<=0,
without evaluating the polynomial. Keep the assertion unchanged. STOP; no fix
implemented after this gate failure, per repository rule.

Full workspace/platform compilation, format gate, preference test, native motion/
idle, previews, legacy comparisons and new release NOT RUN for this amendment.
No new runnable build; previous validated search-entry-build remains unchanged.
Additional changed file: apps/awl/src/main.rs (animated section depth/reserves).
No assertion/baseline changes or Git writes. File list below plus main.rs applies.

---
## Prior STOP report (superseded cause)

Owner requested wheel scrolling, favorite order by time favorited, and downward
filter reflow with a little landing bounce. Acceptance is in APP_SEARCH.md,
recorded before measurements.

Working changes, not validated for release:

- Native WM_MOUSEWHEEL routes coordinates/delta to open search; bounded row
  scrolling retains partial wheel deltas and keeps keyboard selection visible.
- Favorite identities retain insertion order in the existing JSON array;
  unfavorite removes the identity, refavorite appends it. Older files preserve
  their recorded array order; their original click chronology was not stored
  and cannot be recovered.
- Short result sets align above the search field. Row geometry uses finite
  180 ms ease-out-back motion for a small landing overshoot.

## First gate failed; stopped

Command:

```powershell
cargo test --offline -p awl-core --lib app_search::tests
```

Result: 7 passed, 1 failed. Evidence: target/search-scroll-core.log.
Existing assertion, unchanged:
`icon_transitions_are_continuous_and_hidden_ghosts_are_not_targets`,
crates/core/src/app_search.rs:724: expected None, actual Some(0).

Cause: bottom alignment moves the surviving row down into the departing row's
position while the departing row is still fading. The retained assertion checks
that the departing decoration's center is not a live hit target; it now hits the
surviving row. The existing test must remain unchanged.

Proposed narrow repair: stage downward reflow until departing decorations finish
their finite fade; then drop the survivors with the landing bounce. Retarget
continuously if the query changes again. Add tests for this staging plus wheel
bounds/partial deltas, keyboard visibility and favorite persistence/refavorite
order. No repair implemented after the failed gate.

Formatting was applied, but the format gate, full workspace, native animation,
idle, legacy comparisons and fresh release were NOT run after this STOP.
Production compilation of the new platform/controller code is unverified.
No new release/run command is provided. The prior validated build remains
target/search-entry-build/release/Awl-Rust-Dev.exe.

## Changed files for this unfinished slice

- apps/awl/src/app_search.rs
- apps/awl/src/search_preferences.rs
- crates/core/src/app_search.rs
- crates/platform/src/app_search.rs
- crates/platform/src/lib.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_SCROLL.md
- docs/PROGRESS.md
- docs/DECISIONS.md

No baseline or assertion changes; no Git writes. Suggested commit after repair
and successful gates: `Scroll app search and preserve favorite order with downward reflow`.
