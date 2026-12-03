# App-search geometry repair — 2026-11-27

This report supersedes the two geometry STOP results in APP_SEARCH.md. Scope is
the owner's narrow ordering/span repair, the existing automated acceptance
sequence, and a separate mask-key proposal. Wallpaper-blur amendments remain on
hold. Keyboard replacement is not implemented by this repair.

## Repair

Window coverage keeps its real `creation_id`. Every deterministic subtraction
piece receives `piece_index`; the core sorts and validates the full tuple
`(creation_id, piece_index)`. Existing windows and fixture inputs set index zero.
Duplicate complete keys are still rejected. Window budget and field math remain
unchanged. Existing test constructors gained only `piece_index: 0`; no assertions
or thresholds were changed. The original edge-separation assertion is intact.

At 640x300, the old left guard was46.8+40+4=90.8 DIP, while the right was
12+40+4=56. Clipping nominal span[60,580] against them produced[90.8,580].
Search now excludes actual neighboring rails, with the same horizontal guard on
both ends, rather than padding the rails by their merge radius. Its vertical
reservation follows actual animated section depth. The synthetic span log shows:

| Monitor DIP | Search span DIP | Left/right inset DIP | Growth values |
| --- | --- | --- | --- |
| 640x300 | 60–580 | 60 / 60 | .25 / .5 / 1 |
| 960x540 | 220–740 | 220 / 220 | .25 / .5 / 1 |
| 1920x1080 | 700–1220 | 700 / 700 | .25 / .5 / 1 |

The unchanged matrix exercises every ordered edge pair with search closed,
half-open and open, at640x300/960x540/1920x1080/3840x2160 DIP and DPI96/120/144/192.
The original960x540 right-edge sample(955,270) is protected when only bottom
reveal is open. Geometry logs contain only synthetic dimensions, never queries.

## Verification

| Gate | Result | Evidence under target/ |
| --- | --- | --- |
| shell_geometry::tests, unchanged assertions | PASS 4/4 | app-search-repair2-geometry.log |
| Offline workspace tests | PASS 171 passed, 0 failed, 65 ignored | app-search-repair2-workspace.log |
| Format check | PASS | app-search-repair2-format.log |
| Native unarmed hook install/drop | PASS 3 cycles | app-search-repair2-hook.log |
| Native synthetic search growth/close | PASS stable surface IDs, zero rebuilds, zero empty commits | app-search-repair2-native.log |
| Marked static native idle, 10 seconds | PASS presents56→56, commits14→14 | app-search-repair2-native.log |
| Synthetic visual/privacy review | PASS four frames, generated names/artwork/background only | app-search-review/review-sheet.png |
| CPU eight frozen images | PASS 8/8 byte-identical | app-search-repair2-legacy/receipt.json |
| GPU eight pre-blur control comparisons | PASS 8/8 byte-identical | app-search-repair2-legacy/receipt.json |
| Fresh offline release, new target directory | PASS offline, new target/app-search-repair2-build | app-search-repair2-release.log |

The native idle fixture has no live clock/status inputs. It establishes static
search-panel idle behavior, not a new full-shell ETW/clock-aware idle result.
Ignored native tests outside this slice were not silently counted as passes.
Physical Start suppression, shortcuts, focus and real app launching are owner
checks, not certified by the unarmed hook test.

![Generated search growth and filtering](../target/app-search-review/review-sheet.png)

Preview SHA256:772D8CEEDAA31FB936DCCC53A1CFB5E213EB9B9D4A845C5D6C603DD8A806B59F.

## Reproduction

From the repository in CMD:

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests -- --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_unarmed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/app-search-repair2-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/app-search-repair2-build/release/Awl-Rust-Dev.exe -Output target/app-search-repair2-legacy
```

The release directory did not exist before this build. For another fresh build,
choose another new target directory rather than reusing it.

## Inspection build run command

Close only the previous Rust Awl instance with Ctrl+Alt+Shift+Q first. From the
repository in **Command Prompt**:

```cmd
start "" ".\target\app-search-repair2-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/app-search-repair2-owner.log
```

Executable SHA256:
`3909A16141E48A438CC3CC16339E1260EA7623B7541621A4240E989C8B9FCC67`.
CPU/GPU receipt contains this same hash and all eight input/config/control hashes.
Extra pre-blur CPU control:8/8 byte-identical. No baselines changed.

## Separate proposal and remaining limits

See APP_SEARCH_MASK_KEY_PROPOSAL.md. Win-down and real chords would pass natively;
one chord boolean classifies a bare tap. A fixed mask/Win-up batch is proposed
only for bare release, with injected input ignored for classification. This
requires a native ordering/Start-suppression prototype, especially for failed or
partial insertion and elevated targets. It is not an API-guaranteed Start override.

The existing replay hook is retained in this build; its mutex/queued key replay
has NOT been converted to the owner's hardened design. The previously requested
300ms/taskbar-aware edge dwell and expanded quit/Escape/recovery/panic safety
checks also remain pending. Current edge contact still opens immediately. This
is a geometry/render inspection build, not acceptance of those pending behaviors.
No claim is made that the original broader keyboard-safety slice is complete.

## Files changed by this repair

Product: `apps/awl/src/shell_geometry.rs`, `apps/awl/src/main.rs`,
`crates/core/src/lib.rs`, `crates/platform/src/tracking.rs`.

Constructor updates only (all assertions unchanged):
`apps/awl/src/auto_hide_tests.rs`, `crates/config/tests/d1a_dock.rs`,
`crates/core/tests/b2_cache.rs`, `b2_geometry.rs`, `b2_guard.rs`,
`b2_guard_adversarial.rs`, `b2_guard_cost.rs`, `b3_geometry.rs`,
`b3_optimization.rs`, `crates/platform/tests/b3_labels_input.rs`,
`crates/render/tests/b3_gpu_parity.rs`,
`crates/render/examples/b3_gpu_pixel_benchmark.rs`.

Docs: `docs/APP_SEARCH.md`, `docs/APP_SEARCH_REPAIR_REPORT.md`,
`docs/APP_SEARCH_MASK_KEY_PROPOSAL.md`, `docs/OWNER_VERIFICATION.md`,
`docs/PROGRESS.md`, `docs/DECISIONS.md`.

Existing app-search, blur, assets and Cargo.lock changes are pre-existing work;
see the full app-search file list in APP_SEARCH.md. No Cargo manifest, dependency,
Windows crate feature, baseline or Git metadata was changed in this repair.

Suggested commit: `Fix app-search reveal ordering and centered reservation`.
