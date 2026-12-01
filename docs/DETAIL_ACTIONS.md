# Dock selection and staged detail actions — 2026-11-29

Frozen acceptance before implementation/measurement: successful selections in Pinned/Favorites collapse that category; failed selections and other categories preserve their state/order. Application icon dwell shows name only (44 DIP), actual detail-body entry expands to the existing compact 94 DIP usage layout through finite 180 ms motion. Source/retention bridge alone cannot expand it. Retarget resets expansion; existing 200 ms dwell and 150 ms close grace stay unchanged. Sampling is enabled only for expanded/expanding visible details. Normal close uses a saved window lifecycle, validates it again, and posts WM_CLOSE; no process termination, no close for missing/stale windows or Awl logo. Red X has shared CPU geometry for paint/hit, consumes its own click, and does not start a drag.

Required gates: focused behavior/geometry tests, unchanged height matrix assertions, workspace tests, format, native panel/input/lifecycle/idle regression, B4 4/5/4 invariants, and existing CPU8/GPU8 legacy byte identity. Review synthetic previews. Real application interaction/unsaved prompts remain owner-run. No new dependencies or architecture; previous releases untouched. Existing geometry-changing animation cost remains open; adaptive contour proposal is outside this checkpoint.

## Verification results — completed 2026-11-30

- Final workspace:222 passed,0 failed,90 ignored; target/detail-actions-workspace-final.log. Existing height-matrix and bridge assertions remain intact.
- Format and Git whitespace check PASS; target/detail-actions-{format,diff}.log.
- Staged native detail:48 states at96/120/144 DPI, maximized and normal covering-window fixtures, exact panel/close input, four stable attached surfaces, zero scene rebuilds/populated swaps/empty commits. target/detail-actions-staged.log.
- Dedicated window normal-close PASS: mismatched birth rejected, valid WM_CLOSE exits normally, destroyed identity rejected. target/detail-actions-close-final.log. Initial fixture startup race corrected by waiting for a visible validated window; assertions unchanged.
- Reviewed generated target/detail-actions-review/review.png: full name and red X fit the name-only bar; compact three-ring expanded view is legible and unclipped. No personal content.
- Offline candidate binary built from final source. SHA256369914903A4CD425F819B8015A722204595BB954E4C9F4C3BE877083382D4C0D. Earlier pre-hook and animation release hashes rechecked unchanged.

- Expanded usage native lifecycle PASS:18 cases,342 frames at96/120/144 DPI; four attached/five detached/four reattached surfaces, identities stable between the two populated swaps, zero position-only rebuilds/empty commits,10 s closed idle presents/commits0/0. target/detail-actions-usage.log.
- Search/controls regression PASS:72 states, four stable surfaces, zero rebuilds/empty commits and10 s closed idle0/0. target/detail-actions-panels.log.
- Short viewport B4 PASS:three DPI cases,4/5/4 surfaces, exactly two populated swaps per case, zero position rebuilds/empty-root commits. target/detail-actions-b4.log.
- Legacy byte identity PASS:CPU8/8,GPU8/8,pre-blurCPU8/8, baseline unchanged; target/detail-actions-legacy.log and target/detail-actions-legacy/receipt.json. Receipt SHA matches final binary.

No unresolved automated gate. No full60Hz claim; prior animation performance limitation stays open. Real mouse travel, real application launch/focus/close and unsaved-work prompts remain owner-run as listed in OWNER_VERIFICATION.md. The AppsFolder live resolution evidence is the prior96/96 check, not a new installed-app launch in this slice. Favorites continues to use that unchanged catalog launch path.

## New release — Command Prompt

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Earlier release directories, commands and the pre-hook last validated build remain intact. No product source changed after the final build.

## Exact verification commands

```powershell
cargo test --offline --workspace
cargo fmt --all -- --check
git diff --check
cargo build --offline -p awl-platform --example dock_d0_fixture
$env:AWL_CLOSE_FIXTURE = Join-Path (Get-Location) 'target/debug/examples/dock_d0_fixture.exe'
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/dock-detail-actions-build auto_hide_tests::detail_close_lifecycle_native -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/dock-detail-actions-build auto_hide_tests::staged_detail_actions_native -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/dock-detail-actions-build auto_hide_tests::usage_details_coverage_lifecycle_and_idle -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/dock-detail-actions-build auto_hide_tests::panel_open_contour_regression -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/dock-detail-actions-build favorite_dock_tests::short_viewport_b4_surface_lifecycle -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/dock-detail-actions-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/dock-detail-actions-build/release/Awl-Rust-Dev.exe -Output target/detail-actions-legacy
```

## Files changed in this checkpoint

- apps/awl/src/auto_hide_tests.rs
- apps/awl/src/dock.rs
- apps/awl/src/hover_detail.rs
- apps/awl/src/main.rs
- crates/core/src/home_dock.rs
- crates/core/src/lib.rs
- crates/core/src/usage.rs
- crates/platform/src/dock.rs
- crates/render/src/home.rs
- crates/render/src/lib.rs
- docs/DETAIL_ACTIONS.md
- docs/DECISIONS.md
- docs/HANDOFF.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md

The worktree also contains earlier checkpoints and pre-existing changes. Git remains read-only.
Suggested commit: `Collapse quick-access categories and stage application detail actions`.
