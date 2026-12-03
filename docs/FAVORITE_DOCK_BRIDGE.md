# Favorites dock and hover bridge - frozen gates, 2026-11-28

Current status,2026-11-29: draft/STOP below superseded by completed software checks
in FAVORITES_FINAL.md and current HANDOFF.md. Owner desktop acceptance open.
Owner's later empty-hidden Favorites requirement supersedes empty-visible draft.

Scope: Favorites between Home and Pin, sourced from app-search favorites; pointer
retention from the hovered app/status item onto its detail. Existing running and
pinned activation behavior stays intact. No new dependency/HWND/renderer machinery.

Frozen gates before measurement:
- Runtime category order Home,Favorites,Pin (other running categories keep their
  relative order before Favorites). Favorites visible when empty, ordered as saved
  by search; hidden/unavailable entries excluded. Add/remove/hide/catalog refresh
  synchronize via existing events, no polling or new preference storage.
- Global favorite slots/icons/names/click targets stay aligned; use original App
  identity and existing AppsFolder launch function. Generated tests only; no real
  app launches or personal names/paths/queries in logs. Existing Home excludes
  favorite duplicates; pinned/running slots remain unchanged.
- Pointer path from actual animated source rectangle through rail/body connection
  and into detail retains the shown app/status. Retarget another item normally;
  leave source/bridge/body closes. Detached details retain body only. Verify CPU
  field and native input along generated paths at96/120/144DPI, with cover and
  without. Bridge is a retention hitbox from existing painted geometry; no extra
  full-window input rectangle or HWND. Category-app hover preserves its source.
- Workspace/format and existing CPU8/GPU8/pre-blur CPU8 identity unchanged. Native
  generated Favorites/bridge preview, exact input and10s static idle delta0/0;
  four attached surfaces,0 rebuilds/empty commits. Privacy-review exported frames.
- Fresh offline release NEW target/favorite-dock-bridge-build; preserve earlier
  releases and exact CMD start lines. Owner real launches/hover/taskbar remain open.
No new oracle, threshold relaxation or unrelated work. Stop on unrelated gate
failure; targeted bridge bug may use at most three bounded fixes.

## STOP - existing height acceptance gate, 2026-11-28

Draft implementation: Favorites consumes event-driven snapshots of saved search
favorites, reuses exact App identities/icons/launch dispatch, filters hidden
entries, and appends stable global slots after existing dock entries. Running
Home excludes these copied favorite rows. Runtime Favorites remains discoverable
when empty, before Pin; unrelated running categories keep their relative order.
Existing catalog revision and successful preference-save events mark snapshots
dirty, including removal/hide/catalog refresh; failed saves retain prior state.
No alternate preference file, background polling or installed-app launch.

Detail bridge uses the shown source's actual animated Layout::rect_for bounds
and current section coverage. Painted CPU field must contain the pointer before
retention is allowed. The old rail+2-DIP dead strip is removed. Category-app hits
keep their category identity so Favorites details retain the correct source and
name. Another eligible source retargets; outside source/bridge/body closes;
detached details keep only their own body. No new input plane/HWND.

cargo check --offline --workspace PASS. Four new focused tests PASS:
search favorite order/hide/save failure; global slot/icon/name identity mapping;
category order/empty state/Home filtering; source bridge and category/status
retention/leave/detached behavior. Logs favorite-dock-bridge-{check,workspace}.log.

Workspace FAILED existing dock_height_matrix at line153. Its fixed categories()
contains six original categories and excludes Favorites, while its full-mode
comparison uses Category::ALL.len(), now7. At480DIP the six fixture tabs are
therefore incorrectly classed compact (true vs expectedfalse). The h<480
threshold, clearance, hit and reachability assertions were not changed.
This is a stale fixture-universe assumption exposed by the new enum member;
it has not been changed or waived. Stop under AGENTS acceptance-gate rule.

A generated native Favorites/bridge preview/input/idle fixture was written
while the workspace run was pending, before its failure was observed. It has
NOT compiled or run. Native input/preview, full suite, final format check,
release and CPU8/GPU8 gates are NOT completed for this draft. No new release;
previous detail-reveal-final-build and all earlier directories remain untouched.
No owner screenshot/data exported. No Git writes.

Next proposed step (not performed): update the original height fixture's full
category count to its own six-category input while retaining the480DIP rule and
all existing assertions; add Favorites-specific height/reachability coverage,
then finish the frozen native/workspace/release gates. Owner direction required
before changing the failed gate. Do not treat compilation or four unit tests as
acceptance. Suggested eventual commit after gates:
Add search Favorites dock category and bridge hover detail retention.
