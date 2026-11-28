# Search focus and opening source - 2026-11-28

Both opening paths request foreground keyboard focus immediately. The opening
source is retained for that session only.

| Opening source | Typing on open | Pointer leaves section | Other dismissal |
| --- | --- | --- | --- |
| Bare Windows-key tap | Automatic focus request | Remains open | Win toggle, outside click, Escape, existing focus-loss dismissal |
| Bottom-edge contact | Automatic focus request | Closes | Win toggle, outside click, Escape, existing focus-loss dismissal |

Bottom contact cannot replace an existing session, including a keyboard session
on another monitor. The full fitted section footprint is shared by pointer-leave
and outside-click checks in global physical coordinates. Retaining that footprint
during expansion prevents the initial edge contact from cancelling the reveal.
Activation uses the same horizontal bounds, rounded inward to physical pixels;
tests include odd-width 1365-pixel monitors and fractional DPI scaling.

Pointer checks run on existing native move/leave/edge-wake events. No new polling,
timer, mouse hook, dependencies, Windows crate features or architecture changes.
Native mouse activation is allowed only while that overlay owns search input;
ordinary overlays retain their no-activate behavior. Closing releases owned
pointer capture and restores the prior window when appropriate.

Text reaches the focused overlay through WM_KEYDOWN/WM_CHAR, not the low-level
hook. If Windows refuses foreground focus, there is one deferred UI-thread
attempt; there is no retry loop or forced input attachment. A generic
"Click search to type" hint remains if focus cannot be acquired. Clicking the
search field retries normal activation. Existing keyboard-hook hardening,
mask-key proposal, taskbar-aware 300 ms dwell and wallpaper-blur amendments remain
pending and are not certified by this slice.

## Validation

Acceptance was recorded in APP_SEARCH.md before measurements. Existing assertions,
thresholds and legacy baselines were preserved.

| Check | Result | Evidence |
| --- | --- | --- |
| Offline workspace tests | PASS: 178 passed, 68 ignored, zero failures | target/search-entry-workspace.log |
| Format | PASS | target/search-entry-format.log |
| Source policy and bounds | PASS: 96/120/144/192 DPI, monitor offsets, small/large and odd physical dimensions | Core workspace tests |
| Native focus/text/teardown | PASS: common native focus path twice, real foreground/focus assertions, synthetic WM_CHAR delivery, capture cleanup | target/search-entry-focus.log |
| Native growth/motion | PASS: stable surface IDs, zero rebuilds, zero empty commits, 14 synthetic exports | target/search-entry-native.log |
| Marked 10-second native idle | PASS: presents delta 0, commits delta 0 (before 204/51) | target/search-entry-native.log |
| Fresh offline release | PASS: new target/search-entry-build directory | target/search-entry-release.log |
| CPU/GPU legacy comparisons | PASS: CPU 8/8 and GPU 8/8 byte-identical; pre-blur CPU 8/8 controls also identical | target/search-entry-legacy/receipt.json; target/search-entry-legacy.log |

Native focus testing uses an unarmed keyboard interceptor and generated input;
it does not simulate physical Win-key or bottom-edge contact. Owner checks below
remain required. The idle fixture excludes live clock/status updates and is not
a full-shell ETW trace. No real app names, typed queries or personal images were
added to evidence. Visual rendering is unchanged in this slice; the existing
synthetic search-polish preview remains applicable.

The legacy receipt contains eight passing cases and the exact release hash
below. CPU output matches the frozen baseline; GPU output matches the retained
pre-blur GPU control. No baselines were changed. All gates for this narrow slice
passed; stop for owner verification.

## Reproduce

```powershell
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-entry-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-entry-build/release/Awl-Rust-Dev.exe -Output target/search-entry-legacy
```

Release SHA256:
`78ABF7FF9DABF4FA8650CD6136020B0245306B8FBEBEE23ABE675F8D53D8236F`.
One existing unused `shell_geometry::reach` warning remains in release.

Close the prior Rust Awl with Ctrl+Alt+Shift+Q, then run in **Command Prompt**:

```cmd
start "" ".\target\search-entry-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-entry-owner.log
```

## Files changed for this slice

- crates/core/src/app_search.rs
- apps/awl/src/app_search.rs
- crates/platform/src/app_search.rs
- crates/platform/src/lib.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_ENTRY.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

The working tree also contains earlier slices; this list describes this slice
only. Git remains read-only. Suggested commit:
`Focus search on open and retain sessions by opening source`.
