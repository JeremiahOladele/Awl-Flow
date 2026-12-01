# Compact usage details — 2026-11-29

Frozen before implementation/measurement. Authorized visual-only change: reduce
ring diameter from50 to28 DIP, labels from10 to8 DIP, title from14 to11 DIP;
reduce usage panel from300x140 to236x94 DIP. Keep all readings, unavailable states,
process attribution, cadence and interactions. Status panels retain their size.

Acceptance: workspace and format pass; existing geometry height/DPI assertions
unchanged; existing native usage coverage/input/4-5-4 surface/zero empty commits/
zero position-only rebuild/10s closed-idle assertions unchanged. Review generated
previews for full title, values and labels. CPU8/GPU8/pre-blur CPU8 identity passes.
Fresh offline release in a new target directory; prior releases and commands
preserved. Physical readability and real-app/provider checks remain owner-run.


## Final results

Software slice COMPLETE; owner readability/desktop checks OPEN. Workspace215/0fail/
85ignored, format and diff PASS. Existing geometry336 cases (seven heights/four
DPIs/four source types/three anchors) pass. Native18 cases/342 frames PASS at96/120/
144DPI: all original input/coverage assertions,4/5/4 surfaces, exactly two populated
swaps/case, stable identities between swaps, zero empty commits/position rebuilds
and10s closed-idle0/0. No assertions or tolerances weakened. Nine generated full
frames and detail crops reviewed: titles, percentages, labels, RAM units and N/A
fit in attached/detached panels. No personal content. Native test215.03seconds.

Offline fresh release SHA256: 6C5ACDB15D241DCD638C0E1FC76A7F431EB22E972F7978498A386250B44BA577.
CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL, unchanged baselines; matching receipt at
`target/compact-usage-legacy/receipt.json`. Logs:
`target/compact-usage-{workspace,format,diff,release,native,legacy}.log`.
Generated review sheets: `target/compact-usage-details-review/compact-panel-review.png`
and `compact-full-review.png`. Physical readability and real app/GPU readings remain
owner-run. No sampler/launch changes or installed app launches in this slice.

Command Prompt (close prior Rust Awl using Ctrl+Alt+Shift+Q):

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\compact-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/compact-usage-rings-owner.log
~~~

## Commands and changed files

Run from repository root. The target directory was absent before the initial build.

~~~cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/compact-usage-rings-build
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/compact-usage-rings-build auto_hide_tests::usage_details_coverage_lifecycle_and_idle -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/compact-usage-rings-build/release/Awl-Rust-Dev.exe -Output target/compact-usage-legacy
~~~

Existing native fixture assertions retained; only its export directory changes to
`target/compact-usage-details-review`, preserving the previous large-panel previews.
CPU and GPU text caches use the actual compact title size, so normal status text
keeps its existing size. Exactly100% is displayed without a decimal to fit the
smaller ring; underlying readings retain their precision. Sampling is unchanged.

Changed in this slice:

- crates/core/src/usage.rs
- crates/render/src/home.rs
- crates/render/src/lib.rs
- apps/awl/src/auto_hide_tests.rs (export directory only)
- docs/COMPACT_USAGE_DETAILS.md (new)
- docs/HANDOFF.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Git read-only; earlier dirty files preserved. Suggested commit:
`style: compact process usage rings and detail panels`
