# Search reopening focus repair - 2026-11-28

Owner reports Win/edge opening sometimes requires clicking the search field and
appears to depend on the previous session having focus. Both paths share the
same native acquisition routine. Acceptance is in APP_SEARCH.md before tests.

## Changes

- Each session explicitly applies the activatable style with FRAMECHANGED,
  shows the search overlay, requests foreground activation, and sets keyboard
  focus only when that overlay is actually foreground.
- Closing clears Awl's local keyboard focus as well as owned pointer capture,
  restores NOACTIVATE and conditionally returns foreground to the previous app.
- Every opening gets one queued, session-tagged verification after its UI
  callback, including when immediate focus initially succeeded. There is no
  timer, polling or retry loop.
- Follow WM_ACTIVATE/WM_SETFOCUS so actual native activation acquires focus and
  wakes the controller to clear a stale click-to-type hint/update the caret.
- Focus-loss notifications and verification results carry a session generation.
  Old events cannot affect a reopened search on the same HWND. A transient loss
  while verification is pending does not close the just-opening session; a real
  settled focus loss still dismisses it.

The prior implementation set local focus even if foreground activation failed,
left local focus behind on close, and verified only initial failure. Its
WM_KILLFOCUS event was untagged. These are code findings; the owner's exact
cross-process foreground-denial scenario was not reproduced through hardware.

Windows can deny foreground activation. This repair does not bypass that policy:
no injected activation keys, queue attachment, foreground-lock changes, helper
processes or new privileges. Failure remains a generic click-to-type hint.
Text still arrives through the foreground overlay's WM_KEYDOWN/WM_CHAR route,
not through hook-based text capture. No query/typed-character diagnostics added.

## Validation

| Gate | Result | Evidence |
| --- | --- | --- |
| New native reopen regression | PASS:2 common origins,4 scenarios/8 openings, no retained focus, deferred reacquire and stale-request rejection | target/search-refocus-native.log |
| Format | PASS | target/search-refocus-format.log |
| Offline workspace | PASS183,70 ignored, zero failures | target/search-refocus-workspace.log |
| Original native focus/text/capture | PASS | target/search-refocus-original-focus.log |
| Native hook teardown | PASS3 cycles, unarmed, clean teardown | target/search-refocus-teardown.log |
| Native fitted motion | PASS: stable IDs, zero rebuilds/empty commits | target/search-refocus-motion.log |
| Native motion/10s idle | PASS: stable IDs, zero rebuilds/empty commits, presents/commits delta0/0 from204/51 | target/search-refocus-idle.log |
| New offline release | PASS: new target/search-refocus-build,2m10s | target/search-refocus-release.log |
| CPU8/GPU8 legacy identity | PASS8/8 CPU and8/8 GPU byte-identical; pre-blur CPU8/8 controls also identical | target/search-refocus-legacy/receipt.json |

The regression uses dedicated generated windows on the same UI thread, an
unarmed interceptor and synthetic window-message text. It starts with a peer
window focused, clears focus during opening, covers visible/hidden overlays,
reopens without retained focus and injects an obsolete verification message.
It does not prove foreground permission from every other process or simulate
physical Win/edge input. Owner checks remain required. Static native idle excludes
clock/status and is not a new full-shell trace. All existing assertions retained.
Rendering is unchanged; generated motion preview from APP_SEARCH_REFERENCE.md
remains applicable. Older hook/dwell/blur amendments remain pending.

## Reproduce

```powershell
cargo test --offline -p awl-platform --lib app_search::tests::native_search_reopen_without_retained_focus -- --ignored --exact --nocapture
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_unarmed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_side_exit_fit_preview -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-refocus-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-refocus-build/release/Awl-Rust-Dev.exe -Output target/search-refocus-legacy
```

Release SHA256:
`5832D19DAEA57F67B09FC659D4FA092B66CDD67AA3426AA3B61C9002D082271F`.
Existing warning: unused shell_geometry::reach.
Legacy receipt contains eight passing cases and the same release hash. All
authorized gates passed. Stop for physical owner verification across apps.

Close prior Rust Awl with Ctrl+Alt+Shift+Q. Launch in **Command Prompt**:

```cmd
start "" ".\target\search-refocus-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-refocus-owner.log
```

## Files changed for this slice

- crates/platform/src/app_search.rs
- apps/awl/src/app_search.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_REFOCUS.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Working tree also contains prior slices. No dependencies/Windows crate features
added, no baselines/thresholds changed and no Git writes. Suggested commit:
`Reacquire search focus per session and reject stale focus events`.

## API references

- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowlongptrw
- https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-activate
