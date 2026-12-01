# Favorites and retention bridge completion - frozen gates, 2026-11-28

CURRENT RESULT (2026-11-29): all available software gates PASS; owner physical
desktop acceptance remains OPEN. Current CMD command, exact test commands and
full changed-file list are in HANDOFF.md. Frozen pre-measurement record retained.

Owner-approved continuation supersedes earlier stops and empty-visible draft.
Fixtures derive category universe from Category::ALL, including Favorites.
Keep bounds/clearance/clock/status/hit/paging/reachability assertions. Old fixed
480DIP compact expectation is replaced by mode reporting per owner (threshold
may move). Expected sampled modes before measurement: no status stack compact
300/360, full480+; with clock/status compact300/360/480/600, full768+. Test every
requested height300/360/480/600/768/900/1080 and scales1/1.25/1.5/2, populated,
empty-hidden and expanded Favorites, Pinned expanded, power open/closed.

Favorites: same heart painter as search, saved order, hidden/unavailable excluded,
empty/missing/malformed/over1MiB preferences hidden; existing4096 preference limit
and a bounded128 dock entries. Successful preference/catalog events synchronize;
failed saves retain old choices. Running favorites use lifecycle-validated live
window activation (focus/minimize/restore), others existing exact catalog launch.
Derived executable identity is read-only matching metadata, never launch data;
no stored target mutation, query execution, favorite names/paths in logs.

Hover:200ms existing open dwell;150ms leave grace, then existing180ms retraction.
Straight/diagonal source-to-body paths, multiple speeds, left/top/bottom-adjacent
placements and100/125/150 percent. New source retargets through dwell immediately,
old body cannot keep that target alive. Bridge is retention-only: no click/drag
routing, native region mutation or extra HWND; desktop outside painted field and
adjacent icons retain existing input. Prepared native region/body coverage across
motion/covering-window reveal and B4 invariants4/5/4 with one populated swap each
way, stable position-only identities, zero empty-root commits and idle10s0/0.
Native tests simulate dedicated generated windows/fields; real pointer/focus/
AppsFolder launches remain owner-run. No new runtime top/bottom attachment UI.

Resolve short-height nominal allocation using the existing four surfaces: if
opposing border-band reserves consume the opening, four nonoverlapping horizontal
bands partition the same viewport. CPU f64 field, contours, exact input and
64MiB buffer/contour/vertex budgets unchanged. No fifth attached surface or
full-window input plane. At800x300, double swap buffers1920000 bytes; base labels
960000 bytes. Legacy ordinary-band cases must remain CPU8/GPU8/pre-blur CPU8
identical. Existing architecture/renderer retained; no dependency/settings change.

Workspace/format; generated/native frame privacy review; mixed-kind boolean-only
AppsFolder resolution>=20 without launches; identify whether Favorites uses the
same targets/launch API. Fresh offline release NEW target/favorites-final-build,
exact CMD start line; preserve every prior release. Stop only on unresolved gates.

Input audit finding/fix before final gates: the runtime previously installed an
all-potential-section motion superset until settle. That can intercept unrelated
desktop pixels. Home-enabled overlays now reuse FrameGeometry::from_field plus
apply_region_excluding on each geometry update and invalidate stale worker
completions; no expanded input superset during hover/category/edge motion. GPU
composition surfaces remain fixed. No idle work; visible-motion CPU contour cost
may be higher (not a60FPS certification). Native tests use this same CPU region
path/existing exact-worker implementation and existing contour-fringe tolerance.

Grace fixture maintenance: old tests expecting immediate close now consume the
150ms deadline before asserting the same settled-zero result. No close-result
assertion was removed. Runtime deadline expiry explicitly marks geometry dirty
so a grace wake starts retraction even with a stationary outside pointer.

2026-11-29 reporting clarification before runtime matrix measurement: expand the
existing home_layout test to all enum categories, four DPIs and all seven requested
heights; report actual80%-scaled/background-reserved runtime compact modes as well
as the core fixture modes. Retain bounds, overlap, hit and complete-reachability
checks. Home's expected slots include every running category except copied
Favorites/Pin entries, matching its existing behavior. This changes test coverage
only; release product sources/hash and all native/legacy checks remain unchanged.

## Final acceptance results - 2026-11-29

| Check | Result | Receipt under target/ |
| --- | --- | --- |
| Enum height fixture |4 passed; seven heights/four DPIs, Favorites empty/populated/expanded, Pinned, power, stack | favorites-final-height.log |
| Actual runtime layout | All enum categories, seven heights/four DPIs,8/40 entries, power states; no overlap/clipping, all entries reachable | favorites-final-runtime-height.log |
| Hover trace/grace/retarget |7 passed; straight/diagonal,40/120/400/1000ms paths, three placements/scales;150ms leave grace | favorites-final-hover.log |
| Native sideways |18 cases,6 exports,4 stable surfaces,0 rebuilds/empty commits;10s idle156/39 unchanged | favorites-final-sideways-native.log |
| Native app/status bridge |30 cases,2430 path points,10 exports;10s idle252/63 unchanged | favorites-final-bridge-native.log |
| Native left/top/bottom placements |108 motion frames,2268 path points, with/without cover,3DPIs;4 stable surfaces; desktop witness excluded | favorites-final-placements-native.log |
| Full lifecycle/dense input |90 cases/2430 steps;4/5/4, one populated swap each way, stable phase identities,0 position-only rebuilds/empty commits;10s idle11160/2520 unchanged | favorites-final-lifecycle-native.log |
| Short-viewport B4 |3DPIs,4/5/4,2 populated swaps/case,0 position-only rebuilds/empty-root commits | favorites-final-short-b4-native.log |
| Text pixels |30 comparisons,0 differing BGRA bytes in text bounds | favorites-final-text-native.log |
| Edge regression |112 updates,0 rebuilds/empty commits;10s idle452/113 unchanged | favorites-final-edge-native.log |
| Workspace/format/diff |209 passed,0failed,84ignored; format/diff PASS | favorites-final-workspace-verified.log;favorites-final-format-verified.log |
| Generated helper |Executable matching and actual shortcut/helper launch PASS, Unicode/arguments preserved; no installed app activation | favorites-final-helper-launch.log |
| Mixed live AppsFolder |96/96,32 per kind,zero failures,no installed launches/identity modification | favorites-final-appsfolder.log |
| Legacy identity |CPU8/GPU8/pre-blur CPU8 byte-identical, unchanged baselines, receipt hash matches binary | favorites-final-legacy.log;favorites-final-legacy/receipt.json |

## Measured compact heights

| Supplied height DIP | Actual80%-scaled runtime/background reserve | Core fixture, no status | Core fixture, clock/status |
| --- | --- | --- | --- |
|300,360 | compact | compact | compact |
|480,600 | full headers | full headers | compact |
|768,900,1080 | full headers | full headers | full headers |

Same sampled modes for Favorites populated or empty-hidden. Tested96/120/144/192
DPI. Full headers means populated headers fit, not every app row: paging or
sideways expansion still applies. All original bounds/clearance/clock/status/hit/
paging/reachability assertions retained; category universe derives from the enum.

## Behavior verified and practical limits

Same filled heart painter as search; saved order, hidden/unavailable excluded.
Empty/missing/malformed/over1MiB preferences hide Favorites. Persisted count4096,
dock count128 bounded; first128 visible saved favorites shown, extras remain in
search. Generated files test malformed/limit cases; owner preferences untouched.

Favorite clicks match a lifecycle-validated window by AUMID or read-only executable
metadata and call existing dock::activate (focus/minimize/restore). Without a
match, exact App identity goes to app_catalog::launch. Matching paths are never
executed or used to rebuild the target. Metadata uses Microsoft's documented
[System.Link.TargetParsingPath](https://learn.microsoft.com/en-us/windows/win32/properties/props-system-link-targetparsingpath)
and existing Shell-link reader. Generated shortcut matching is tested. Actual
installed-app foreground behavior remains owner-run.

Bridge retains current source/body geometry but adds no input rectangle. Source
and adjacent icon clicks route first; the rail corridor is not a detail drag
target. Different icon starts200ms dwell and retracts the old panel. Leaving waits
150ms then existing180ms retraction; reentry cancels grace. One-shot deadline wakes
start closing with a stationary pointer; no periodic hover refresh or idle polling.
Runtime entry points remain left-rail. Generic top/bottom Section fixtures test
geometry/retention, not a new placement setting. Clock-like text tests rendering,
not a new clock-hover action.

Exact CPU input now updates with home geometry instead of installing an invisible
maximum-section motion superset. Native tests use existing contour/antialias
fringe tolerance; no exhaustive desktop pixel identity claim or new oracle.
Visible-motion CPU contour cost may rise; no60FPS/ETW/leak certification. Native
edge test reports3319.01s wall time during the continued session; only asserted
coverage/surface/idle-counter results are claimed, not throughput.

Short-height nominal allocation keeps four existing surfaces, partitioned across
the viewport only when opposing reserves cannot leave an opening. Render buffers
may span the viewport; exact input does not. At800x300/96DPI:1920000 swap-buffer
bytes+960000 base label bytes=2880000 bytes.64MiB buffer/contour/vertex budgets stay
unchanged. Detached free surface is temporary; ownership masking prevents double
composition. No extra HWND/dependency, Windows setting or work-area reservation.

## AppsFolder launch coverage

Prior repair retained: exact target, raw parse then AppsFolder qualification,
packaged activation where appropriate, Shell default command then Explorer
fallback. No typed-query execution. Read-only sample resolved32 desktop-brace,
32 packaged,32 other. Raw desktop failures remain separately reported (32 packaged,
32 desktop-brace,26 other). Favorites shares immutable App identities and launch
API: the sample covers shared resolution, not every saved favorite, actual
click/Enter launch or foreground activation. Those remain owner-run. No favorite
names, target paths, AUMIDs or queries exported.

## Release and privacy evidence

Fresh target/favorites-final-build, SHA256:
A629326F905E82A37716D055F4CA12A7AFD1A41CDD580A6CE856EA8CEC177D15.
Offline build3m39s; final source verification/rebuild3m10s. No product changes
after final build; later edits extended test coverage/reporting only.
Earlier directories/commands preserved.106 generated frames reviewed:

- target/dock-overflow-review/review.png (6)
- target/favorite-dock-bridge-review/review-{apps,status}.png (10)
- target/detail-reveal-final-review/review-step-{6,18,26}.png (30)
- target/detail-reveal-text-review/review-dpi-{96,120,144}.png (60)

No owner screenshot copied into repository evidence. Git read-only, no commits.
Exact commands and complete changed-file list: HANDOFF.md. Suggested commit:
Add Favorites dock, safe overflow, and retained hover details.

Close prior Rust Awl with Ctrl+Alt+Shift+Q; Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\favorites-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/favorites-final-owner.log
~~~
