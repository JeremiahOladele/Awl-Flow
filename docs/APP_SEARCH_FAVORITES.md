# Search favorites, hidden apps and hover motion — 2026-11-27

Owner scope: remove the input's focus outline; animate selection travel with
stretch; taller entries; limited names ending in ellipsis; right-edge favorite
and visibility controls; favorites first; hidden apps excluded from normal
search. Owner approved a separate Hidden apps view for restoring entries.
Acceptance was recorded in APP_SEARCH.md before measurement.

## Behavior

- Input retains its focused color and steady caret, with no focus outline.
- Rows use 52-DIP pitch and 48-DIP height (previously 44/40). Artwork remains
  vertically centered. Names use at most 36 Unicode scalar characters before
  `...`, with additional pixel-fit ellipsis to protect the action controls.
- Heart toggles favorite state; a filled heart marks a favorite. Matching
  favorites sort ahead of other results, retaining normal query ranking inside
  each group. Favorites do not change Windows taskbar pins.
- Eye hides an app immediately from normal results, including exact-name
  searches. The eye in the input opens a clearly labeled Hidden apps view.
  Its slashed-eye entries restore apps. Hidden entries cannot be launched;
  action buttons are separate from the launch hit region.
- Explicit favorite/hidden identities persist in
  `%LOCALAPPDATA%\Awl-Rust-Dev\search-preferences.json`. AUMID is preferred;
  otherwise use the canonical launch target. No query/history is persisted or
  logged. This is separate from WPF Awl and Explorer settings. Save uses a temp
  file and replacement; a failed save rolls back the attempted change. Corrupt
  existing preferences are not silently overwritten.
- Hidden-view mode resets to normal on opening search. To restore an entry,
  open the input eye, click its slashed eye, then use the input eye to return.
- Highlight travel uses a leading/trailing edge ease and amplitude stretch.
  Timing/amplitude live in `crates/core/src/ui_motion.rs`:
  `HOVER_LEAD_SECONDS=0.08`, `HOVER_TRAIL_SECONDS=0.18`,
  `HOVER_STRETCH_GAIN=1.6`, `HOVER_STRETCH_CAP_DIP=48`.
  `crates/core/src/app_search.rs` owns row size and name limit. Retargeting at
  dt=0 is continuous; a stable target settles within 180 ms, then schedules no
  further frames. No polling or idle save work.

## Verification

| Gate | Result | Evidence under target/ |
| --- | --- | --- |
| Offline workspace | PASS: 175 passed, 0 failed, 66 ignored | search-favorites-workspace.log |
| Format | PASS | search-favorites-format.log |
| Favorite/hide/restore/save failure | PASS: synthetic identities only | workspace log; search-actions-fixture/ |
| Persistence replacement | PASS: second save/reload and no leftover temp | workspace log; search-preference-fixture/ |
| Ranking, Unicode truncation, action geometry | PASS, four DPIs | workspace log |
| Hover stretch/reversal/settle | PASS: adjacent height >1.35×48 DIP, dt=0 reversal continuous, settled at180ms | workspace log |
| Native growth/hover/close | PASS: stable IDs, 0 rebuilds, 0 empty commits | search-favorites-native.log |
| Marked10s static idle | PASS: presents108→108, commits27→27 | search-favorites-native.log |
| Synthetic preview/privacy review | PASS: generated names/artwork/background only | search-favorites-review/review-sheet.png |
| CPU8/GPU8 legacy identity | PASS: CPU8/8, GPU8/8 byte-identical; extra pre-blur CPU8/8 | search-favorites-legacy/receipt.json |
| Fresh offline release, NEW target directory | PASS: target/search-favorites-build | search-favorites-release.log |

Preview SHA256:
`A03EDB8E47373F0C8DAE960C1982F895CF1DE9DCE4755A2B17BEDF3FF10D05D5`.
The native idle fixture excludes live clock/status updates. Actual owner mouse
interaction and installed-app preference retention remain owner checks. No
personal favorites, hidden identities or queries are in shared evidence.

## Reproduce

From the repository in Command Prompt:

```cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-favorites-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-favorites-build/release/Awl-Rust-Dev.exe -Output target/search-favorites-legacy
```

No assertion, threshold, baseline, dependency or Windows feature was changed.
Border opacity stays at 95%. Keyboard-hook replacement and taskbar-aware edge
dwell remain outside this slice; the earlier pending safety work is not certified.

## Files changed in this slice

`crates/core/src/app_search.rs`, `crates/render/src/app_search.rs`,
`apps/awl/src/app_search.rs`, `apps/awl/src/search_preferences.rs` (new),
`apps/awl/src/main.rs`, `apps/awl/src/app_search_tests.rs`,
`docs/APP_SEARCH.md`, `docs/APP_SEARCH_FAVORITES.md` (new),
`docs/OWNER_VERIFICATION.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md`.

Git is read-only. Suggested commit:
`Add search favorites, hidden-app controls and elastic selection motion`.

## Run the current build

Close the previous Rust instance with Ctrl+Alt+Shift+Q first. In CMD:

```cmd
start "" ".\target\search-favorites-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-favorites-owner.log
```

Release SHA256:
`917FCBC85F7B1CC83678A425006FE4DCB90BCACAF48DB6AAA3B92CF392B0874F`.
The legacy receipt records this same hash and all eight input/control hashes.
All gates for this authorized slice passed. Stop/report for owner verification.