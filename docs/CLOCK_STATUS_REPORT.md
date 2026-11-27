# Larger system controls and stacked clock — 2026-11-21

Frozen before measurement: match normal dock circles at 35 DIP, pill outer width
41 DIP and glyph footprint ~23 DIP. Above the status pill, show local weekday,
day of month, divider, two-digit 12-hour hour/minute and am/pm in the reference
stack. Update at minute boundaries and time/settings changes, no per-second
work, no new dependencies/features/HWNDs. Clock hidden below 560-DIP height to
retain usable Home/Pinned pages; status controls remain available. Dense layout
below 360 DIP only reduces empty padding/gaps/navigation height, not circles.

Gates: updated 35-DIP sizing assertion (owner requested sizing change), preserve
all separation/containment/reachability assertions at 300/360/480/600/768/900/1080
DIP and four DPIs, clock separation including power-open; 12-hour midnight/noon,
weekday/date formatting, next-minute scheduling; workspace and format; native
category/status and power motion/idle, native clock teardown, 20 recoveries,
eight legacy byte comparisons, synthetic privacy-reviewed reference preview,
fresh offline release. Idle deltas zero between minute changes; minute changes
are intentional content updates. No real power actions, Git writes or design
reserve changes. Feature freeze remains outside this owner-authorized slice.

The live clock intentionally changes content once per minute. Existing native
static-scene 10-second idle gates remain zero-delta gates. The full-shell
300-second trace script's strict zero-counter criterion is unchanged and will
see real minute updates; its clock-aware interpretation requires owner review.
Do not claim that legacy full-shell idle gate passes or weaken it here.

## STOP — enlarged-control layout gate failed

2026-11-21: workspace failed at
crates/core/tests/dock_height_matrix.rs:206 in
status_pill_reserves_space_and_all_entries_remain_reachable. The unchanged
status-versus-dock/power separation assertion failed. The 28->35-DIP row-size
expectation is the owner-authorized size change; no separation, containment,
reachability or motion threshold was relaxed.

Code inspection identifies a mismatch: Groups::layout uses dense start/gap
padding 0/3 DIP below 360 DIP to fit larger controls, while DockMotion still
reflows with hardcoded 4/8 DIP. This expands the settled dock beyond its fitted
budget. Stop under AGENTS.md; no repair or extra certification added after the
failed gate. A narrow follow-up must make motion consume the same spacing as
its target layout, then rerun all frozen gates without weakening assertions.

Preflight cargo check and formatting passed before the final clock-visibility
guard edit. Core reference clock formatting/midnight/noon test passed in the
workspace run; existing non-status height/DPI and compact-fit tests passed.
Workspace did not finish. Native category/power/clock/recovery, synthetic review
and eight-image comparisons were NOT run after this STOP.

The concurrent release also failed to resolve CLOCK_MIN_HEIGHT from awl_core;
the current core source defines that constant, but no final consistent-source
rebuild was run after STOP. No validated clock/status executable is available.
Logs: target/clock-status-{preflight,workspace,release}.log.

Pending timer lifecycle review: if device recovery replaces the timer-owner
HWND, the new clock timer must be rebound; this path is not yet implemented or
certified. Existing five-minute full-shell idle acceptance likewise remains
unchanged/open for intentional clock minute updates.

Product source is reviewable but slice UNACCEPTED. OWNER_VERIFICATION.md points
back to the last validated hover-delay build. No real power operations, elevated
traces, desktop captures, Git writes, dependency/feature additions or Windows
settings changes occurred. Feature freeze continues outside this authorized slice.

Changed files: apps/awl/src/{main,hover_review_tests}.rs,
crates/core/src/{home_dock,system_status,ui_motion}.rs,
crates/core/tests/dock_height_matrix.rs,
crates/platform/src/{lib,clock}.rs (clock.rs new),
crates/render/src/{home,lib}.rs,
docs/{CLOCK_STATUS_REPORT,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.

## Owner-authorized repair and idle decision — frozen 2026-11-22

Scope: shared spacing source and exact fitted-layout/settled-animation geometry
at seven heights, four DPIs, expanded/collapsed/power-open; preserve every existing
separation/assertion. Add clock_enabled config (default true; false suppresses
clock and its timer). Rebind timer for replacement recovery HWNDs. Native injected
loss/replacement must receive the next REAL minute update; existing time/settings
messages resample and rearm, including timezone/DST notification paths, without
changing OS clock/zone. Measure production-renderer minute-update P/C cost and
repeat it after recovery. No assumed numeric cost until measured.

OWNER DECISION: full-shell idle acceptance has two 300-s runs. Clock disabled:
strict zero presents/commits. Clock enabled: calibrate one exclusive minute update
before the idle interval; P/C deltas <= actual minute boundaries crossed times
that measured P/C cost. All output deltas must equal the sum of exclusive minute
records in the interval; mixed/non-minute/unaccounted output fails. Per-update
cost must match calibration; duplicate/out-of-window minute records fail. Strict
run remains unchanged. Script prints BOTH verdicts and does not hide a failure.

All prior frozen gates remain: workspace, format, native category/status/power
motion and zero-delta static ten-second idle, clock teardown/recovery/scheduling,
20 renderer recoveries, eight byte-identical legacy images, synthetic clock
preview at 600/900/1080 DIP, fresh offline release in NEW target/clock-repair-build.
Budget/renderer architecture/Windows settings unchanged. Full elevated WPR runs
are owner-run if sandbox elevation is unavailable; never claim them executed.
Feature freeze resumes after this slice. Git is read-only.

## Clock repair retry - 2026-11-22: STOP, unaccepted
Access restored and saved receipts recovered: workspace tests passed, format
passed, fresh offline release succeeded in target/clock-repair-build. Native
injected-loss/replacement-HWND test passed at the next real minute; measured
minute update cost: 4 presents / 1 commit. Time/settings notification resampling
passed; Windows time/zone settings were not changed.
The next frozen native category gate FAILED at
crates/platform/tests/dock_sections.rs:80 (state.act category-selection assertion).
Receipt: target/clock-repair-category.log. Stopped under the standing gate rule;
no assertions or thresholds relaxed. Remaining native power/status/teardown,
20 recoveries, eight legacy comparisons and synthetic previews NOT RUN for this
repair. Elevated two-run 300-second traces NOT RUN. Build is inspectable, not
validated; feature freeze remains. No Git writes.
The idle script also rejects recovery during the interval/counter receipt;
that final script edit has not been revalidated after the STOP.
Current-slice files: crates/core/src/home_dock.rs, crates/core/src/ui_motion.rs,
crates/core/tests/clock_spacing.rs, crates/config/src/lib.rs,
crates/config/tests/home_dock.rs, config/awl.toml, crates/platform/src/clock.rs,
apps/awl/src/main.rs, apps/awl/src/hover_review_tests.rs,
tools/run-idle-trace.ps1, docs/CLOCK_STATUS_REPORT.md, docs/DECISIONS.md,
docs/PROGRESS.md, docs/OWNER_VERIFICATION.md.
Suggested commit (after acceptance): Share dock layout spacing and preserve clock scheduling across recovery.
