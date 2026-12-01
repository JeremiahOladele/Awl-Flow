# Custom descriptions and default list - 2026-11-28

Current owner follow-up: launch identity repair passes on attempt1. Stored
identities remain byte-identical; all96 mixed live targets resolve through
SHCreateItemFromParsingName, with failed direct lookups qualified in AppsFolder.
NEW search-launch-identity-build passes workspace193/format/static idle0/0 and
CPU8/GPU8. Generated helper launch passes; real installed-app launches remain
owner-run. Current CMD start line and next step: HANDOFF.md. Earlier validation
results below retain their original software-only scope.

Latest continuation: keyboard/dwell amendments now compile and pass workspace191,
format, unarmed/armed hook lifecycle, synthetic quit/shutdown/Escape, native
motion/10s idle0/0 and CPU8/GPU8 identity on NEW search-hook-final-build. Fourteen
generated frames privacy-reviewed. Ready for owner hardware verification, not
full desktop acceptance. APP_SEARCH.md and HANDOFF.md have current commands and
scope; historical results below refer to earlier builds. Pre-hook
search-handoff-build remains untouched as the last validated pre-hook build.

Owner closed the native focus gate on2026-11-28: both tests PASS in a normal
interactive session. The prior sandbox failure was environmental. Remaining
acceptance now resumes with a fresh release; assertions remain unchanged.

## Edit descriptions

Database: config/app-descriptions.json beside the selected awl.toml. The normal
launch uses C:\Users\jerem\Desktop\Awl-Rust\config\app-descriptions.json. This is
a local versioned JSON database, using the existing JSON dependency. Shipped empty.
Example complete file:

```json
{
  "version": 1,
  "descriptions": {
    "Discord": "Voice and text conversations with friends.",
    "Your Application Name": "Your own short description."
  }
}
```

Use full application names without .exe; matching ignores case and surrounding
whitespace. Custom text overrides Windows metadata and fills missing subtitles.
An empty string suppresses a subtitle. Delete an entry to restore metadata.
Plain text only; no execution/markup interpretation.

Save valid UTF-8 JSON, then close/reopen search. The existing catalog worker
reloads at startup and every opening; the current list remains while it refreshes.
Changed descriptions update catalog revisions and label caches. No watcher,
idle polling, new dependency or service. No --config means config/app-descriptions.json
relative to working directory; otherwise the file is beside the chosen config.

Limits:1MiB,4096 entries,512-byte normalized names,200 Unicode scalar characters
per normalized subtitle. Description whitespace collapses to spaces. Malformed/
oversized files retain metadata and show a generic warning; Awl never overwrites
owner edits or exports their contents. Missing database means metadata only.
Unknown app names may be entered before installation.

## Opening behavior

Blank/whitespace search uses full fitted height: favorites in saved order, then
remaining visible apps alphabetically. Default list starts at the top; hidden
apps stay excluded. Only nonblank queries fit the section to their results with
existing reflow/bounce. Clear/reopen restores full size and order. On the first
startup scan the full-size Loading applications placeholder may briefly appear;
no fabricated entries or additional installed-app persistence cache was added.

Acceptance recorded before measurement in APP_SEARCH.md. Fit-only fixtures now
explicitly enter a query for the new query-only policy; assertions unchanged.

| Gate | Result | Evidence |
| --- | --- | --- |
| Core search | PASS13/13 | target/search-database-core.log |
| Format | PASS | target/search-database-format.log |
| Workspace | PASS188,70 ignored, zero failures | target/search-database-workspace.log |
| Native custom subtitle/default-to-filtered fixture | PASS: stable IDs, zero rebuilds/empty commits,6 generated exports | target/search-database-native-review.log |
| Native motion/10s idle | PASS: stable IDs, zero rebuilds/empty commits, presents/commits delta0/0 from204/51 | target/search-database-idle.log |
| Native original focus | OWNER-RUN PASS2026-11-28, origins=2 text_route=foreground_window capture_cleanup=true interception=false | Owner report; OWNER_VERIFICATION.md |
| Native reopen regression | OWNER-RUN PASS2026-11-28, origins=2 scenarios=4 retained_focus=false deferred_reacquire=true stale_retry_ignored=true | Owner report; OWNER_VERIFICATION.md |
| Fresh offline release | PASS: NEW target/search-descriptions-owner-build,2m11s | target/search-descriptions-owner-release.log |
| CPU8/GPU8 legacy identity | NOT RUN after STOP | No new receipt |

Historical sandbox failure: app_search::tests::native_search_focus_for_both_origins
at crates/platform/src/app_search.rs:517 could not acquire foreground/local focus.
Owner identified this as environmental and supplied both normal-interactive PASS
results on2026-11-28. Focus is now an OWNER-RUN gate, CLOSED for this slice; no
further sandbox focus investigation is required. Assertions remain unchanged.

Native evidence uses generated names/icons and synthetic descriptions, never the
owner database. Idle excludes live clock/status and is not full-shell ETW. Real
input/launch and owner-authored descriptions remain owner checks. Older hook/dwell/
blur amendments remain pending. No baseline/threshold/feature changes or Git writes.

## Reproduce

```powershell
cargo test --offline -p awl-core --lib app_search::tests
cargo fmt --all -- --check
cargo test --offline --workspace
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_side_exit_fit_preview -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
# The following two are OWNER-RUN only; owner PASS recorded2026-11-28.
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::native_search_reopen_without_retained_focus -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-descriptions-owner-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-descriptions-owner-build/release/Awl-Rust-Dev.exe -Output target/search-descriptions-owner-legacy
```

Release SHA256:
`7B429EA3881B9BE0C1E9A2FF16B1EB6D6593141CF40B94C6650D0428E15AA712`.
Existing release warning: unused shell_geometry::reach.

Close prior Rust Awl with Ctrl+Alt+Shift+Q, then use **Command Prompt**:

```cmd
start "" ".\target\search-descriptions-owner-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-descriptions-owner.log
```

## Files changed

- config/app-descriptions.json
- apps/awl/src/search_descriptions.rs
- apps/awl/src/app_search.rs
- apps/awl/src/app_search_tests.rs
- apps/awl/src/main.rs
- crates/platform/src/app_catalog.rs
- crates/core/src/app_search.rs
- docs/APP_SEARCH.md
- docs/APP_SEARCH_DESCRIPTIONS.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Earlier slices remain in the working tree. Suggested commit:
`Add custom app descriptions and restore the full default search list`.
