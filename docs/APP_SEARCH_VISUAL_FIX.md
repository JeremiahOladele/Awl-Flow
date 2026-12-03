# App-search icons, focus and border opacity — 2026-11-27

Owner scope: proper app artwork, selected/focused search bar with typing cursor,
and 95% opacity for the full border. No keyboard-hook replacement or blur-design
work in this slice. No new dependency, Cargo feature, HWND, baseline or assertion.
Acceptance was recorded before measurement in APP_SEARCH.md.

## Changes

AppsFolder entries now request artwork from their original IShellItem image
factory, retaining the namespace's app identity. Previously the catalog reparsed
only the abstract launch identifier, frequently yielding the generic outline.
Fallbacks are packaged AppsFolder identity, existing target extraction, then the
generic icon only when Shell artwork is unavailable. Reuse existing bounded 32 px
bitmap decoding, alpha conversion, HBITMAP deletion and off-UI catalog worker.
No app names/artwork are written to logs or exported by the native smoke test.

The search view now receives actual overlay keyboard/foreground focus. The input
uses the selected theme color and a visible outline when focused, with readable
text/search glyph and a steady insertion caret. Text scrolls horizontally within
its clip to keep the caret visible on long queries. The empty placeholder has a
caret at the input start. Closing/unfocused views hide it. A steady caret avoids
an idle blink timer/presents; query contents never enter diagnostics.

The normal `config/awl.toml` explicitly sets
`theme.wallpaper_blur.tint_opacity=0.95`, which the existing renderer applies to
the entire border/section field and recovery renderers. This does not enable
wallpaper blur. Other explicit experimental profiles and the legacy parser
fallback remain untouched; no frozen color/opacity assertion was rewritten.

## Verification

| Gate | Result | Evidence under target/ |
| --- | --- | --- |
| Offline workspace | PASS: 171 passed, 0 failed, 66 ignored | app-search-visual-workspace.log |
| Format | PASS | app-search-visual-format.log |
| Native Shell artwork | PASS: 64/64 inspected items yielded original-item artwork; no names/images exported | app-search-visual-icons.log |
| Native synthetic growth/close | PASS stable IDs, 0 rebuilds, 0 empty commits | app-search-visual-native.log |
| Marked 10 s static idle | PASS presents56→56, commits14→14 | app-search-visual-native.log |
| Synthetic privacy review | PASS generated names, icons and background only; focused empty/typed field/caret visible | app-search-visual-review/growth-12.png, filtered.png |
| CPU 8/GPU 8 frozen comparisons | PASS: 8/8 CPU and 8/8 GPU byte-identical; extra pre-blur CPU 8/8 | app-search-visual-legacy/receipt.json |
| Fresh offline release, NEW target directory | PASS: target/app-search-visual-build | app-search-visual-release.log |

The native artwork check verifies actual Shell extraction without publishing
installed-app identities; the rendered previews intentionally use generated
artwork. Real owner app coverage/focus appearance remains an owner check.
The idle fixture excludes live clock/status updates and is not a new full-shell
ETW result. Existing pending keyboard hardening and 300 ms/taskbar dwell remain
pending; mask-key proposal has not been enabled.

## Commands

Run from the repo in CMD:

```cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl-platform --lib app_catalog::tests::apps_folder_original_item_artwork -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/app-search-visual-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/app-search-visual-build/release/Awl-Rust-Dev.exe -Output target/app-search-visual-legacy
```

## Files changed in this slice

`config/awl.toml`, `crates/platform/src/dock.rs`,
`crates/platform/src/app_catalog.rs`, `crates/platform/src/app_search.rs`,
`crates/core/src/app_search.rs`, `crates/render/src/app_search.rs`,
`apps/awl/src/app_search.rs`, `apps/awl/src/main.rs`,
`apps/awl/src/app_search_tests.rs`, `docs/APP_SEARCH.md`,
`docs/APP_SEARCH_VISUAL_FIX.md`, `docs/OWNER_VERIFICATION.md`,
`docs/PROGRESS.md`, `docs/DECISIONS.md`.

Git is read-only. Suggested commit:
`Fix search app artwork and focused input; set border opacity to 95 percent`.

Primary API reference:
https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitemimagefactory-getimage

## Run the new build

Close the previous Rust instance with Ctrl+Alt+Shift+Q. In Command Prompt:

```cmd
start "" ".\target\app-search-visual-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/app-search-visual-owner.log
```

Release SHA256:
`316ADEA43DACD00DEFC2034A7520764E734B911C202722B12BB07BA407200C64`.
Frozen comparison receipt records the same binary hash and all eight case hashes.
Preview: `target/app-search-visual-review/filtered.png` (privacy-reviewed).
Preview SHA256:
`F2759D9A5E23DBEC67CB5B4AFE78961989728640A544099F9AB1363B374095F7`.

All gates listed for this visual slice passed. Stop/report; physical owner
appearance/real app coverage is not marked verified by automated fixtures.