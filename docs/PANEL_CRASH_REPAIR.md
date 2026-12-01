# Search and controls crash repair — 2026-11-29

Targeted reproduction: both owner logs terminate with unclosed/branching contour
(E_FAIL) when opening search or quick controls. This is the authorized bug-fix
starting point, not an unrelated acceptance failure. At most three bounded fixes.

Frozen acceptance before measurement: reproduce using synthetic runtime sections
at1600x900/96DPI, then cover opening/closing search and controls at96/120/144 DPI
and representative fractional growth. Contours close; shared CPU geometry/input
stays valid; no skipped invalid frame or larger invisible input fallback. Preserve
existing topology/vertex/cell/texture limits, numerical tolerances and assertions.
Workspace/format pass; native open/close cycles, four attached surfaces, stable IDs,
zero empty-root commits/rebuilds and10s closed idle0/0; CPU8/GPU8 legacy identity.
Fresh offline release in a NEW directory. Previous releases preserved. No taskbar
or display changes, no installed app launches, no key/query/app identity logs.


## Diagnosis and bounded repair

Attempt1 succeeded; no second/third fix used. Both supplied owner logs (compact and
Favorites releases) end with the same E_FAIL. Owner runtime extent1600x900/96DPI.
A minimal synthetic256x256 half-open search reproduces unclosed/branching contour
before repair (`target/panel-contour-repro.log`). No installed catalog involved.

Search and quick-controls reveal offsets move attached section bounds partly
outside the monitor. Label rectangles were cropped to the monitor while contour
extraction still sampled the original off-monitor label shape, leaving an open
loop at the cropped sampling boundary. Apply the existing free-section clipping
domain and endpoint clamp when an attached section extends outside the monitor.
Do not suppress the error, skip frames, expand input or change geometry tolerances.

Old native rendering fixtures did not build CPU/input contours during partial
opening. New native fixture does: full seven runtime sections at the owner extent,
search/controls independently at96/120/144DPI and12 opening/closing fractions.
The initial incorrectly qualified native filter matched0tests; it is not evidence.
The final fully qualified command below ran the regression and all72cases.

## Final acceptance

Software repair COMPLETE; physical owner input/desktop acceptance OPEN.
Core36 cases pass (both panels, six fractions, three DPIs), all label contour
vertices within the monitor. Workspace216 passed/0failed/86ignored; format/diff PASS.
Native72 states PASS: exact CPU/native input witnesses with unchanged2px fringe,
four stable surfaces, zero rebuilds/populated swaps/empty-root commits,10s closed
idle0presents/0commits. Native runtime62.57seconds. Eight generated full frames
reviewed: search/controls partial/open/closed states, no personal content.
No real device volume/brightness writes, installed app launches or OS key injection.
Physical Win-key tap, Escape/typing restoration, chords and real sliders remain
owner-run. Search/hook/control APIs unchanged; compact rings retained.

Fresh offline release SHA256: E6C5179096D4DBC0F72A9C770060B290A426972C8A21CD271B199D0D48467BC4.
CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL; unchanged baselines, matching receipt at
`target/panel-crash-legacy/receipt.json`. Logs: target/panel-contour-{repro,attempt1,
fixed}.log; target/panel-crash-{workspace,format,diff,release,native,legacy}.log.
Reviewed previews: target/panel-crash-review/panel-crash-review.png and eight PNGs.
All prior release directories and run commands preserved.

## Exact commands

Run from repository root. The new release directory was absent on initial build.

~~~cmd
cargo test --offline -p awl-core --test panel_contours -- --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/panel-contour-repair-build
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/panel-contour-repair-build auto_hide_tests::panel_open_contour_regression -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/panel-contour-repair-build/release/Awl-Rust-Dev.exe -Output target/panel-crash-legacy
~~~

Close prior Rust Awl using Ctrl+Alt+Shift+Q. Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\panel-contour-repair-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-contour-repair-owner.log
~~~

## Files changed in this slice

- crates/core/src/lib.rs
- crates/core/tests/panel_contours.rs (new)
- apps/awl/src/auto_hide_tests.rs
- docs/PANEL_CRASH_REPAIR.md (new)
- docs/HANDOFF.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Git read-only; earlier dirty files preserved. Suggested commit:
`fix: clip off-screen panel contours during reveal`
