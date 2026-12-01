# Detail panel clipping repair - 2026-11-28

CURRENT RESULT: software gates PASS; owner desktop acceptance OPEN. Expected B4
4/5/4 lifecycle, no extra attached strip. Final90-case/2430-step dense-input run
PASS360.92s;10s idle11160/2520 unchanged. Workspace200/0failed/80ignored, format,
30 text BGRA comparisons, fresh offline release and CPU8/GPU8/pre-blur CPU8 PASS.
AppsFolder resolution96/96 PASS; installed launches remain owner-run.
Current CMD start line and exact commands: HANDOFF.md. Original frozen protocol,
historical STOP and owner-authorized continuation are retained below.


Authorized slice: hover detail (including battery/system status) clipped by a
covering window. Owner attachment is diagnostic only, never repository evidence.
Finding: rail reservations ignore the active detail position/size. The left wide
reservation stops short of the bottom; the hover body is then cut by remaining
window margin/smoothing and opaque coverage. Use actual current section bounds,
including fitted depth/growth and detached pose, for drawing and input together.

Frozen gates before measuring: compare covered vs uncovered CPU f64 detail body
at physical pixel centers in its bounding rectangle, zero inside/outside mismatch;
96/120/144/192 DPI, top/middle/bottom clamped positions, 0.25/0.5/1 growth,
8/64-DIP covering-window overhang, attached and detached poses. Closed detail
must leave coverage byte-for-byte structurally unchanged. Keep taskbar influences
unchanged. Native generated battery detail: exact input, fixed surfaces, zero
rebuilds/empty commits and 10s static idle delta0/0; refresh/review generated
preview. Existing geometry/workspace/format gates and CPU8/GPU8/pre-blur CPU8
identity stay unchanged. Fresh offline release in NEW target/detail-reveal-build,
exact CMD start line. No dependencies/architecture/settings changes. Up to three
bounded target fixes; stop on unrelated gate failure. Real hover/taskbar/focus
and corner appearance remain owner-run. Do not start another checkpoint.

## Historical STOP - superseded by owner-authorized diagnosis

Attempt1 adds a reservation from the actual current detail section bounds,
fitted growth depth or free pose. The same padded bounds carve ordinary window
influences and opaque masks; native taskbar influences are retained unchanged.
Runtime protection runs after detail growth/drag updates, before signatures and
final field/input construction. No new dependency/architecture/settings change.

Target reproduction failed before repair. After repair: all10 shell geometry
tests PASS, including physical-pixel detail body coverage across the frozen
matrix, closed no-op coverage and unchanged taskbar influences. Compile errors
in fixture API calls were corrected before measuring; they were not gate failures.
Logs: target/detail-reveal-{reproduction,attempt1,geometry}.log.

Native test FAIL: target/detail-reveal-native.log, assertion at
apps/awl/src/auto_hide_tests.rs:419. Surface handles changed from4 to5 after the
attached preview/input checks, on transition to the detached fixture. This fails
the frozen fixed-surface gate. Stop: no assertion/threshold change, no renderer
repair or extra fix attempt. This gate is separate from targeted window clipping.
Native static idle was NOT reached. Two attached synthetic exports exist in
target/detail-reveal-review; they are not reviewed visual acceptance evidence.
No owner attachment was copied into the repository.

No new workspace/format-check run, release or legacy identity certification after
this failure. cargo fmt was applied; git diff --check passed. No new release
binary/run command is claimed. Prior full-edge-reveal-build remains untouched.
Owner desktop/taskbar/real launch and previous hardware gates remain open.

Reproduce the blocked native gate:

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::covered_detail_growth_preview_and_idle -- --ignored --exact --nocapture
```

Next step requires owner direction on the failed fixed-surface gate, without
changing its assertion or undertaking renderer changes in this authorized slice.

## Owner-authorized continuation - 2026-11-28

Diagnose old/new native rectangles and allocation bytes at closed, attached-open,
detached and reattached states before changing lifecycle assertions. Before means
the same generated field with detail protection disabled, matching the earlier
release path; after enables the reservation. No baseline binary is overwritten.
If allocation timing is identical, assert B4's4/5/4 surfaces, exactly one populated
swap per detach/reattach, stable identities within phases, zero position-only
rebuilds and zero empty commits. The earlier global identity assertion is then
stale and is replaced with stronger phase-specific invariants, per owner request.
Expanded coverage: left/top/bottom section geometry;100/125/150 percent DPI;
maximized and normal overlapping cover, growing/retracting/detached/closed.
Compare actual and uncovered CPU field inside detail support; restrict input to
rail plus panel (allow existing blend/antialias fringe), no residual close hole.
Runtime hover details currently attach LEFT only; clock has no Hit variant or
hover detail, and no runtime top/bottom hover attachment exists. Do not claim
those owner flows tested or invent controls; exercise top/bottom section fixtures
and explicitly report this implementation limitation. Existing app/status hover
paths and glyph fitting will be exercised using generated data only.

Text gate before measurement: full-open attached/detached generated text at
96/120/144 DPI, compare every BGRA byte inside actual shader text bounds against
uncovered export. Zero differences. Growth intentionally clips text while its
body retracts; require no additional covering-window clipping via whole-body
field equality at every simulated step. Native matrix has90 cases/2430 steps,
left detail anchors at top/middle/bottom, generated app/battery/Wi-Fi/Bluetooth
and clock-like text. Clock-like text tests rendering only, not an absent trigger.
Detached position moves follow the same near-top/middle/bottom locations.

## Native before/after allocation diagnosis

Generated640x480 at96DPI, same renderer/field pipeline and fixed attached reserve;
before disables only protect_detail, after enables it. These are fixture values,
not a capture of the owner's desktop. BEFORE and AFTER are identical:

| Moment | Surface rectangles (x,y,width,height) | Swap buffers | Label textures | Total bytes | Populated swaps |
| --- | --- | ---: | ---: | ---: | ---: |
| Attached/closed | (0,0,640,36); (0,444,640,36); (0,36,285,408); (604,36,36,408) | 1,416,384 | 708,192 | 2,124,576 | 0 |
| Detail open/attached | Same four strips | 1,416,384 | 708,192 | 2,124,576 | 0 |
| Detached | Same four plus (115,335,210,131) | 1,636,464 | 818,232 | 2,454,696 | 1 |
| Reattached | Original four | 1,416,384 | 708,192 | 2,124,576 | 2 |

The fifth surface is expected B4 allocation, at the same moment as before, not
an early/permanent reservation strip. Cost330120 bytes incl double-buffered swap
pixels (8 bytes/pixel) and one label texture (4 bytes/pixel); transient old-label
textures are renderer-accounted separately. Diagnosis compares native rectangle,
buffer, label, rebuild and swap records before/after exactly. Receipt:
target/detail-reveal-surface-diagnosis.log. No renderer product code changed.
Earlier STOP is historical, superseded by the owner's explicit continuation.

The expanded native matrix asserts four surfaces during attached growth/close;
exactly one populated swap to five on detach and one back to four on reattach;
identities stable at every other step, including12 position-only detached moves;
zero empty-root commits. scene_rebuilds legitimately increments at the two
allocation transitions, and nowhere else. Initial test fixture eager unsigned
subtraction was corrected to lazy pose creation before the complete run; this
was a test-code defect, not a product gate failure or threshold adjustment.

## AppsFolder launch repair state

Repair is present unchanged. Stored identities remain unmodified; raw parse is
tried first, then AppsFolder qualification. Packaged AUMIDs use activation first,
then Shell default-command dispatch, Explorer namespace fallback on failure;
never execute typed queries. Refreshed mixed live resolution succeeds96/96:
32 packaged,32 desktop brace,32 other; zero final failures, no installed launches.
Raw desktop failures32/32/26 remain reported distinctly. Receipt:
target/detail-reveal-appsfolder.log. Earlier generated helper actual launch and
byte-identity tests passed. Real installed desktop/packaged click/Enter launches
are still owner-run and unreported; resolution does not certify those launches.

Input strengthening: retain the original explicit positive-body/region witnesses
at full attached/detached states. Expand the existing2-physical-pixel contour
fringe rule from9 witnesses to every body pixel at every simulated step; no
fringe threshold change. Rerun the same90 cases/2430 steps after this addition.
Fringe pixels retain existing antialias tolerance; no exact GDI-vs-field claim
inside that fringe or exhaustive full-desktop region equality is made.

Dense input fixture correction: the initial extra outside-fringe assertion
compared PtInRegion integer points against paint pixel centers (+0.5), failing
near a rounded contour. Keep the same2-pixel fringe and all assertions, but sample
the CPU field at the actual GDI integer coordinate for input. Paint comparisons
remain at pixel centers. Receipt of the mismatched-coordinate failure:
target/detail-reveal-native-raster-final.log. Corrected complete rerun uses
native-input-final.log; no renderer/product code or numeric threshold change.

## Final completed checks and limits

- Final strengthened native matrix PASS:90 cases,2430 steps,360.92s. At each
  simulated30Hz step, whole detail body paint samples match the uncovered CPU
  reference at physical pixel centers. Prepared native input is checked at every
  body integer pixel outside the existing2-physical-pixel contour fringe, plus
  original explicit positive-body witnesses and9 interior witnesses. The fringe
  tolerance is unchanged; no full-desktop/polygon pixel identity is claimed.
- Matrix:96/120/144DPI, generated maximized and normal overlapping window bounds,
  five text fixtures, anchors near top/middle/bottom of LEFT rail; six growth
  steps,12 detached position-only moves, reattach, six retracting steps and
  settled close. No physical pointer or external installed window is driven.
- Exactly4 surfaces while attached; one populated swap to5 on detach, stable
  identities and0 position-only rebuilds, one populated swap back to4. Across90
  cases,180 expected allocation swaps/rebuilds;0 empty-root commits. Closing
  opaque masks equal initial masks structurally; sampled field returns exactly
  to initial coverage. Static10s presents/commits11160/2520 unchanged.
- Existing native edge regression PASS:112 updates,0 rebuilds,0 empty commits,
  static10s presents/commits452/113 unchanged. Log detail-reveal-edge-regression.log.
- Native glyph gate PASS30 comparisons at three DPIs, attached/detached;0 differing
  BGRA bytes within actual shader text bounds. Fitting includes a generated
  Unicode/parentheses application label and intentional ellipsis. During growth
  text retracts with its body; no additional window-induced body clipping.
- Workspace200 passed,0failed,80ignored; format and diff check PASS. Logs
  target/detail-reveal-{workspace-complete,format-complete,text,native-input-final}.log.
- Fresh offline release NEW target/detail-reveal-final-build,3m44s, SHA256
  328B6FECC45467B522AED32E0B9AAE36B23369E76FBA825CA1BD6641543ABBF1.
  CPU8/GPU8/pre-blur CPU8 byte identity PASS; receipt binary hash matches.
  No product code changed after release; only test assertions/comment strengthened.
- 90 generated frames reviewed in text-review/review-dpi-{96,120,144}.png and
  final-review/review-step-{6,18,26}.png under target/detail-reveal-*.
  No owner screenshot used as repository evidence. No Git writes or commits.

Runtime details attach LEFT only. Top/bottom-adjacent anchors and detached poses
are tested; top/bottom attachment is not an implemented runtime flow. Clock has
no hover-detail action; clock-like fixture covers renderer/fitting only. App and
status hover triggers/dwell/retraction have unit coverage. Actual native pointer
hover/focus/tracking, auto-hidden taskbar/corner appearance, monitor changes and
real installed launches remain owner verification, not automated acceptance.
No new oracle, renderer machinery, dependency, baseline or numeric threshold.

Exact CMD release start (close previous Rust Awl with Ctrl+Alt+Shift+Q):

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\detail-reveal-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-reveal-final-owner.log
```
