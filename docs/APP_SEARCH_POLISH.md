# Opaque border, softer hover, animated controls and app subtitles

2026-11-27. Owner scope: restore full border opacity, soften search selection,
animate favorite/hide controls and obtain short descriptions where possible.
Acceptance was recorded in APP_SEARCH.md before measurement. No dependency,
Windows feature, baseline, assertion or architecture change.

## Behavior

- Normal `config/awl.toml` now sets border tint opacity to 1.0 (100%). The center
  remains transparent; this does not enable backdrop/wallpaper blur.
- Highlight color is 82% section border color plus 18% theme hover color, rather
  than the previous stronger overlay. Existing elastic hover timing is retained.
- Hearts interpolate outline-to-fill, with a smooth 180 ms click pulse. Eye
  visibility state interpolates over 160 ms, with a closing/opening gesture and
  growing strike. The input's Hidden apps eye also animates its mode state.
- Hiding/restoring immediately removes the entry from logical search/launch
  targets, while its decorative row cross-fades out over 140 ms. Remaining rows
  move into place over 160 ms. Outgoing decorations paint behind active rows and
  never accept input. Favorites reorder using the same row motion. Reversal is
  continuous and all animation terminates; no idle timer or polling.
- Useful descriptions render under a raised title, clipped with ellipsis.
  Entries without a useful description retain a centered title. Name truncation,
  favorites/hidden persistence and separate action hit regions remain intact.

## What descriptions can be retrieved?

Local metadata provides partial coverage, not a guaranteed marketing tagline.
First read documented Shell `System.Comment` / `System.FileDescription`. The
AppsFolder-only native check found **0/183** useful non-duplicate descriptions.
Then add the bounded local Start-menu shortcut fallback: registered shortcut
comments, or resolved local target Shell descriptions. Match unambiguous
shortcut names; do not guess between duplicates.

The final native check found **77/183** indexed apps with useful subtitles.
The remaining apps stay single-line; no generic or invented descriptions fill
the gap. Exact reference-site wording may require a separately curated catalog,
which is not added here. No installed-app names or descriptions were exported
by the native coverage test, and no per-app internet requests are made.

All metadata work stays on the existing catalog worker. Shortcut discovery caps
visited entries at 4096 and depth at 8, skips symlinks and UNC paths, and never
launches, installs or edits apps/shortcuts/Windows settings. Descriptions are
whitespace-normalized, capped at 200 Unicode scalar characters, and omitted when
empty, duplicate or unresolved resource references. Metadata joins catalog
revision hashing so refreshed descriptions repaint. Rendering caches up to 256
fitted name/subtitle strings, avoiding repeated measurements during animation.

## Verification

| Gate | Result | Evidence under target/ |
| --- | --- | --- |
| Offline workspace | PASS: 177 passed, 0 failed, 67 ignored | search-polish-workspace.log |
| Format | PASS | search-polish-format.log |
| Description cleanup | PASS: bounds, whitespace, duplicate/resource suppression | workspace log |
| Native metadata coverage | PASS: 77/183 subtitles, no names/text exported | search-polish-descriptions.log |
| Reversible icon animation / departing row exclusion | PASS: intermediate states, continuous reversal, finite retirement, no ghost hit target | workspace log |
| Native growth/hover/favorite/hide/close | PASS: stable IDs, zero rebuilds/empty commits | search-polish-native.log |
| Marked 10-second static idle | PASS: presents204→204, commits51→51 | search-polish-native.log |
| Synthetic privacy/visual review | PASS: generated names, descriptions, artwork and background | search-polish-review/review-sheet.png |
| CPU8/GPU8 legacy comparisons | PASS: 8/8 CPU and 8/8 GPU byte-identical, plus8/8 pre-blur CPU | search-polish-legacy/receipt.json |
| Fresh offline release in NEW directory | PASS: target/search-polish-build | search-polish-release.log |

Synthetic subtitle text demonstrates layout; it is not a claim about the
descriptions installed apps supply. Coverage is measured independently above.
Preview SHA256:
`C99245AAD79CC786C70090809627FFBD82E9F5EDF3536569471AF2524FF814ED`.
The native idle fixture excludes live clock/status updates; it is not a new
full-shell ETW result. Owner appearance/input checks remain open.

## Reproduce

From the repository in CMD:

```cmd
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl-platform --lib app_catalog::tests::native_description_coverage -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-polish-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-polish-build/release/Awl-Rust-Dev.exe -Output target/search-polish-legacy
```

Keyboard-hook replacement, taskbar-aware dwell and earlier blur amendments remain
pending/outside this slice. No power actions, Windows settings changes or Git
writes were performed.

## Files changed

`config/awl.toml`, `crates/core/src/app_search.rs`,
`crates/platform/src/app_catalog.rs`, `crates/render/src/lib.rs`,
`crates/render/src/app_search.rs`, `apps/awl/src/app_search.rs`,
`apps/awl/src/app_search_tests.rs`, `docs/APP_SEARCH.md`,
`docs/APP_SEARCH_POLISH.md` (new), `docs/OWNER_VERIFICATION.md`,
`docs/PROGRESS.md`, `docs/DECISIONS.md`.

Suggested commit:
`Polish search controls and subtitles; restore opaque border`.

## Primary API references

- https://learn.microsoft.com/en-us/windows/win32/properties/props-system-filedescription
- https://learn.microsoft.com/en-us/windows/win32/properties/props-system-comment
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishelllinkw-getdescription

## Run the current build

Close only the prior Rust instance with Ctrl+Alt+Shift+Q first. In CMD:

```cmd
start "" ".\target\search-polish-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-polish-owner.log
```

Release SHA256:
`9662D8C16614490815541684BC4E27E87EAE9D404A53633294BCE52DAC3B9F70`.
The legacy receipt records the same executable hash and all eight input/control
hashes. All gates for this authorized slice passed. Stop/report for owner review.