# Dock overflow rule - frozen acceptance, 2026-11-28

Current status,2026-11-29: earlier draft/STOP below superseded by completed software
checks in FAVORITES_FINAL.md and current HANDOFF.md. Owner desktop acceptance open.
Frozen history retained; owner-approved continuation resolved allocation/fixture.

Owner continuation: expandable categories use every row that fits clear of other
controls, arrows only when entries remain; with zero vertical rows, open sideways
as an existing border Section. Applies to Home/Favorites/Pin and other categories.
Finish the existing Favorites/source-bridge slice too. No extra HWND/dependency.

Frozen before measurement: original six-category height matrix retains its480DIP
compact-mode threshold and all clearance/hit/reachability checks. Its full-mode
count uses the actual fixture category universe, not an expanded enum. Add
100/125/150% DPI, real layout heights300/360/480/600/900DIP, Favorites8 and40 apps,
Home/Pin/Favorites selected, status/clock and power states. No overlapping item/
header/status/clock/power hit rectangles; every entry reachable by paging; arrows
only if overflow; if zero rows vertically, at least one sideways cell and all
sideways content inside viewport. Closed selection has no residual panel input.
Use all available vertical rows after necessary arrows/padding, not a fixed cap.

Sideways panel is one existing left-edge Section slot, inside the existing
400DIP attached reserve. Source geometry generates icons, arrows, field and input;
keep the last six runtime section indices unchanged. Four native attached
surfaces, stable IDs, zero rebuilds/empty commits and static10s idle0/0.
Native generated preview/exact input with cover and without,3DPIs; source bridge
crossing retains details and leaving closes. Refresh/review generated images.
Workspace/format, unchanged CPU8/GPU8/pre-blur CPU8 identity, fresh offline release
NEW target/dock-overflow-favorites-build, exact CMD start line. Earlier builds
untouched. Real pointer/launch/taskbar checks remain owner-run. No new oracle or
threshold relaxation; stop on unrelated gate failure.

## Implementation and gate result - STOP

Implementation fits vertical rows without reserving arrows when all entries fit;
reserves arrows only on overflow. Selected nonempty categories with zero rows
use a viewport-clamped sideways grid, still paging overflow. Side cells avoid
rail headers/status/clock/power and open power actions. One existing left Section
slot is inserted before the six existing runtime sections, preserving their
indices. Its geometry derives from the same current Tab.panel used for drawing,
hit tests and window carving, inside the existing400DIP left reserve. No HWND,
renderer, dependency, alternate preference store or new oracle was introduced.

Original dock_height_matrix PASS3/3 with all480DIP/clearance/reachability checks
retained; only the fixture's category-universe comparison was corrected. New
layout test PASS: eight Favorites at420 layoutDIP show3 plus arrows; zero-row
case opens sideways. Matrix100/125/150 percent,300/360/480/600/900DIP actual
home_layout,8/40 entries per Home/Favorites/Pin, power closed/open: all apps
reachable by paging, no item/control overlaps, all hit targets and panel bounds
inside viewport. Logs target/dock-overflow-{check,height,layout}.log.

Native gate FAIL before panel/input checks at800x300DIP,96DPI:
FrameGeometry::from_field rejects the full nominal allocation with
"bounded border bands consume opening". The existing app-search nominal bottom
section is252DIP at this height, plus22 corner radius,10 blend padding and3:
287DIP bottom reserve. Together with the existing top reserve it exceeds300.
The new left overflow Section does not change that top/bottom allocation.
Source guard remains unchanged. Failure: target/dock-overflow-native.log,
apps/awl/src/favorite_dock_tests.rs around506 (allocation creation).

STOP under AGENTS for an unrelated native allocation acceptance failure. Do not
remove the guard, shrink its threshold, omit search, weaken the native fixture,
or invent another allocation mechanism to rescue this run. The short-height
allocation issue needs owner-authorized scope/decision. No native bridge rerun,
new full workspace/format-check, release or CPU8/GPU8 certification after this
failure. Native test source compiles; product and generated fixture compile.
No new exports from the failing native gate; no installed apps launched or
personal data captured. Existing release directories/CMD commands untouched.

Proposed next step, not performed: diagnose/repair the short-height nominal
allocation using the existing four-strip design, preserving CPU geometry and all
budget/coverage/image gates; then rerun native sideways+bridge, workspace/format,
fresh release and unchanged legacy identity. The new overflow behavior is not
certified ready for an owner release merely by its layout tests.
