# Circular dock highlights

Frozen before measurement (2026-11-21): collapsed section buttons are35-DIP
circles; app rows use40-DIP pitch around unchanged23-DIP icons. Hover and
active-app backgrounds are actual equal-radius circles, including during
travel. Expanded section containers remain vertical capsules. Keep colors,
growth/travel easing, power behavior, field math and surface lifetime.

Gates: shared circle geometry checks, updated layout/spacing tests, native
paint/surface/idle checks, eight unchanged legacy images, format and release.
No Git, new crate/feature, HWND, polling or real power action in tests.

## Verification: STOP at layout gate failure

Circular header/highlight changes are implemented, but this slice is not
accepted. The workspace run failed `pinned_is_separate_from_running_views_and_uses_global_slots`
at `crates/core/tests/pinned_power.rs:23`: `tiny.outer[3] < tiny.power[1]`.
At 300 DIP height, four 35-DIP headers fit the current collapsed-header
check, but the selected Pinned overflow navigation adds enough height to
overlap the power-button area. The compact-layout decision does not yet
reserve that navigation/padding space. Do not relax the assertion.

Other evidence already completed concurrently: native category motion
(230 updates) and power motion (216 updates) passed with zero rebuilds or
empty-content commits, and their marked idle counters stayed unchanged.
The separate release build succeeded under target/circle-build/release,
but is not a fully validated handoff. Eight legacy exports have not been
rerun for this slice. No real power actions or Git commands were executed.

Stopped under AGENTS.md: "If a gate fails: stop and report. Do not add
machinery to rescue it." Proposed narrow follow-up is to reserve overflow
navigation/padding when deciding whether all category headers fit, retaining
the new circular geometry and the existing no-overlap assertion.

Files changed: crates/core/src/home_dock.rs, crates/core/src/ui_motion.rs,
crates/core/tests/dock_sections.rs, crates/core/tests/pinned_power.rs,
crates/core/tests/dock_circles.rs, crates/render/src/home.rs,
crates/platform/tests/dock_sections.rs, apps/awl/src/pinned_power_tests.rs,
docs/DOCK_CIRCLE_REPORT.md, docs/PROGRESS.md and docs/DECISIONS.md.
Suggested eventual commit: Make dock highlights circular and adjust spacing.

## Owner-authorized narrow repair: frozen verification

Owner explicitly authorizes correcting the compact fit decision. Keep the
original no-overlap assertion and all circular geometry, spacing, easing,
colors, power behavior, field math and surface lifetime unchanged.
Fit must reserve selected overflow navigation/padding and power clearance,
and at least one row for a nonempty selected section so paging can progress.
Use the existing Home/Pinned compact arrangement if that cannot fit; hidden
running categories remain accessible through Home. No new product features.

Before measuring: test heights300/360/480/600/768/900/1080 DIP, Pinned expanded,
a long category expanded and collapsed, with power closed/open and multiple
DPIs. Check on-screen visible rectangles, power/action separation and all
entries reachable via paging/Home fallback. Report actual full/compact modes.
Rerun workspace, native category/power motion and marked10-second idle,
20 renderer recoveries, eight byte-identical legacy images, format and
offline release to fresh target/circle-fit-build. Produce one privacy-reviewed
synthetic nine-panel review image at300/600/900 DIP: collapsed, expanded and
compact arrangements. At600/900 the compact arrangement is an illustrative
Home/Pinned-only fixture if natural layout is full; do not mislabel it as
an actual compact trigger.

## Narrow repair results - 2026-11-21

The earlier STOP is resolved by the owner-authorized fit correction. The fit
budget now includes headers/gaps, a usable selected row, overflow controls,
padding and power clearance. Insufficient height takes the existing compact
Home/Pinned fallback. The original pinned_power.rs assertion is unchanged.
Hashes confirm the circular renderer, motion/easing, field, surface lifetime,
drag and power implementation files are unchanged by this repair.

| Display height (DIP) | Pinned expanded | Long section expanded | Collapsed |
| --- | --- | --- | --- |
| 300 | Compact | Compact | Compact |
| 360 | Compact | Compact | Compact |
| 480 | Full | Full | Full |
| 600 | Full | Full | Full |
| 768 | Full | Full | Full |
| 900 | Full | Full | Full |
| 1080 | Full | Full | Full |

These modes use the six-section, 104-entry fixture. The matrix passes at
1/1.25/1.5/2 DPI scale, with power closed/open: visible rectangles stay on
screen, avoid power/actions and every entry is reachable by real layout
hit targets and paging/Home fallback. Four-category 300/360-DIP cases also
verify paging retains a usable row.

Verification: 114 workspace tests passed, zero failed. Native category motion
passed 230 updates and power motion 216, both with zero scene rebuilds and
empty-content commits. Marked 10-second idle counters: category 924/231 to
924/231, power 868/217 to 868/217, Home 52/13 to 52/13 (presents/commits).
Renderer recovery passed 20/20 trials. All eight legacy BGRA exports are
byte-identical. Formatting and fresh offline release build passed.
These are native harness results; no full live-shell/physical acceptance
or real power action is claimed.

Evidence logs: target/circle-fit-{workspace,native-category,native-power,
recovery,review,build}.log; target/circle-fit-legacy-eight/receipt.json.
Review image: target/circle-fit-review/review.png. Privacy reviewed: generated
icons only, no desktop capture/personal data. At 600/900 DIP its third column
illustrates the compact arrangement; natural six-section layout remains full.

Run from the repository in normal PowerShell, after quitting the previous
Rust dev instance with Ctrl+Alt+Shift+Q:

```powershell
.\target\circle-fit-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/circle-fit-owner.log
```

Repair files: crates/core/src/home_dock.rs,
crates/core/tests/dock_height_matrix.rs,
crates/platform/tests/dock_circle_review.rs,
crates/platform/tests/dock_sections.rs (formatting only),
docs/DOCK_CIRCLE_REPORT.md, docs/PROGRESS.md, docs/DECISIONS.md.
Suggested commit: Fix compact dock height accounting without changing circular highlights.
No Git commands were run. Stopped; no new features started.
