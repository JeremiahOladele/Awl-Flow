# Independent window-tracking review

Date: 2026-10-12. Scope: B0 future verification plan only. Source: the owner's pasted direction and mockup script reviewed for this task.

**B0 plan review: PASS with unresolved semantics listed below. Runtime tests: NOT STARTED.** No hook, window-control script or product code was implemented. No Explorer restart, virtual-desktop switch or destructive live action was performed. This report does not establish B2/B3/B4 completion.

## Observable state and filters

At startup enumerate top-level windows once, then maintain relevant state from shell notifications and out-of-context `SetWinEventHook` events for location, show/hide, destruction, minimize start/end and relevant foreground/state changes. Snapshot actual visible window bounds using `DWMWA_EXTENDED_FRAME_BOUNDS`; retain physical screen coordinates, map to each monitor's DIP geometry once, and handle negative monitor origins. Do not replace DWM bounds with title-bar/client bounds or hardcoded shadow margins. Record query failures and the documented fallback/retry policy; no recurring recovery poll.

Filter before invalidating geometry: Awl's own process/HWNDs, invisible/minimized/cloaked windows, tool windows, desktop/shell hosts and non-window/non-top-level events. Explicitly handle app child/accessibility events without mistakenly carving their rectangles. Distinguish regular Explorer application windows, which can be relevant, from Explorer desktop and native taskbar hosts, which are excluded. Verify selected policies for popups/owned windows rather than broadly excluding every Explorer HWND or every non-main app window. Subscribe once per hook class, coalesce duplicate events and compare normalized snapshots; a duplicate event with unchanged relevant geometry must not trigger drawing.

Callbacks should queue work safely to the blocking UI message loop, retaining no unsafe borrowed window state. A destroyed HWND or failed query must remove its prior carve and push contribution. Tag snapshots/events to prevent recycled HWND values or stale queued events from resurrecting destroyed windows. Record registration failures instead of reporting complete tracking after a partial hook install.

## Repeatable future scenario matrix

Use actual Notepad and Explorer application windows with fixture text/files, a clean Awl development instance and unchanged native taskbar settings. Capture foreground HWND, physical DWM bounds, filter decision, received event IDs, coalesced state changes and corresponding geometry/present timestamps. Maintain separate controller-action and observer-event logs so a test cannot pass solely by updating geometry directly from the script's target coordinates.

| Scenario | Actions and expected observations |
| --- | --- |
| Move | Move slowly/quickly toward and along all four edges and across every corner; stop inside/outside the margin. Carve follows actual DWM bounds continuously, recovers fully and settles without further presents. |
| Resize | Resize all sides/corners, including small/large bounds and rapid reversals; repeat while a section overlaps the edge projection. Border bite and push depth use current geometry without stale trailing shapes. |
| Maximize/restore | Maximize from several locations and restore repeatedly; capture intermediate and settled states. Border under the maximized window disappears, returns on restore, and attached sections follow the approved margin/depth policy. Test maximize on monitors with taskbar/work-area differences without changing Windows settings. |
| Minimize/restore | Minimize during motion and during a push transition; verify its contributions disappear and restore from actual bounds. Repeat through taskbar, title button and controller window APIs. |
| Close/destroy | Close a relevant window during transition; its carve/push contributions vanish. Reopen a new instance and test HWND reuse. No stale state survives destruction or a failed DWM query. |
| Snap | Snap left/right/top, keyboard and mouse where available; change snap layouts and unsnap. Verify actual frame bounds including fractional DPI edges rather than guessed half-screen rectangles. |
| Multiple windows | Overlap two/three regular windows at the same edge, then move/minimize/close them in different orders. Test relevant windows on different monitors; changing one monitor must not redraw unrelated settled monitors. |
| Virtual desktop | Switch between desktops containing different relevant windows, including a transition in progress. DWM-cloaked/off-desktop windows cease contributing; returning restores only relevant current windows. No periodic enumeration. Record unavailable virtual-desktop automation honestly and use a documented operator-assisted sequence if required. |
| Explorer restart | In a separate controlled runtime session, record Explorer/taskbar settings and other Explorer windows, then use the documented restart procedure and restore Explorer. Hook/filter state survives shell HWND replacement without hooks multiplying or desktop/taskbar becoming carve sources. This is not authorized as a B0 live experiment. |
| Topology/DPI | Move windows across mixed-DPI monitors, disconnect/reconnect and change scale while windows are relevant. Repeat single-monitor sequential DPI as partial evidence when hardware limits apply; actual simultaneous transfer remains UNAVAILABLE until available. |
| Irrelevant notifications | Move/show/hide Awl windows, tooltips/tool windows, child windows and filtered shell hosts; inject no fake product state. No geometry rebuild/present occurs solely because an excluded or unchanged window emits an event. |

## Measurement and pass conditions

Correlate event receipt, snapshot query, geometry publication and first displayed frame with high-resolution timestamps and video/trace where possible. Report p50/p95/max latency and missed refreshes against measured refresh rate. Proposed settled-update gate: relevant final geometry appears within two refresh periods of processing its final relevant event, except intentional documented section easing; any exception must retain its trace and obtain owner acceptance. During motion, disclose coalesced/dropped events and compare latest actual bounds against the rendered carve; do not silently label a sparse stepped result continuous.

For sections, report target/actual depth versus timestamps. Detached or actively dragged sections retain their chosen position/depth, while attached sections ease to the clearance target and recover. Verify simultaneous window removal and transition cancellation. Push target from several windows must follow the documented deterministic aggregation, not event-arrival order.

After each action settles, mark a minimum 30-second idle trace; distinguish the tracked app's activity from Awl. Require zero Awl presents, zero recurring geometry/region rebuilds and no recurring timer/poll callbacks in the idle interval. CPU/GPU/memory are measured by the performance role. Document unrelated external window changes rather than attributing those presents to an idle failure or concealing them.

For leak checks, run at least 100 create/move/minimize/restore/destroy cycles, record active relevant-window entries and hook registrations before/after, then exit Awl. Relevant state returns to baseline; hook registrations do not grow; owned hooks are unregistered on normal exit and failed/partial initialization. Record process handle count trends, registration/unregistration instrumentation and trace evidence; stable memory alone does not prove hook cleanup. Never infer a PASS from compilation or from a static screenshot.

## Semantics requiring explicit documentation

- The owner specifies any qualifying app window, not just foreground or maximized windows. State whether fully occluded qualifying windows still contribute; the default literal interpretation is yes until a deliberate occlusion policy is approved. Background windows can otherwise carve unexpectedly, so test this explicitly.
- Smooth subtraction is order-sensitive. Freeze a deterministic window ordering or an explicitly defined aggregate distance field; permutation tests must verify the intended policy. For push clearance, define the most restrictive applicable window result rather than last event wins.
- `DWMWA_EXTENDED_FRAME_BOUNDS` for a maximized window commonly follows usable desktop/work-area bounds. Document the relationship to unchanged Explorer taskbar and the owner's “under it” requirement; do not enlarge bounds to the whole monitor merely to hide an inconvenient strip.
- The mockup has one fake window and cannot establish native shell-hook coverage, desktop switching, Explorer recovery or ordering semantics. Browser demonstrations remain reference behavior only.

## Required retained evidence

Save controller/observer logs, test steps and interruptions, executable/commit hashes, OS build, monitor layout/DPI/refresh, hook/filter policy version, DWM bounds snapshots, synchronized video/screenshots, traces, per-scenario metrics and raw failure evidence under a dated runtime run directory. B2 tracking and B3 push require this role's actual PASS or an explicit owner-accepted issue list; B4 adds transition/drag interaction checks. All runtime scenario statuses currently remain **NOT STARTED**.

## B2 independent source/automated audit, 2026-10-14

**Automated/source PASS; real tracking gate OPEN.** Fresh production runs: 11 independent tracking tests PASS, full workspace 36 PASS/two intentionally ignored, strict workspace/all-target Clippy PASS. Verified subscribe-before-enumeration, queued startup reconciliation, bounded lifecycle queue, pending-destroy HWND-reuse repair, stable approved first-observed order, taskbar exception, cloak/current-desktop queries, conservative influence culling, explicit reconciliations, RAII hook/region cleanup and blocking idle loop. [Detailed audit, hashes, outputs and limits](../b2/tracking/FINAL_AUDIT.md).

Open: actual virtual-desktop, Explorer-restart, snap and exclusive-fullscreen delivery require real evidence or owner-accepted unavailable results. Microsoft documents no fullscreen-transition notification from SHQueryUserNotificationState; callback-time querying cannot universally detect a display-mode-only transition with unchanged HWND/foreground/bounds. Borderless F11 evidence is separate. Current-desktop COM activation capability fallback needs honest logging/disclosure. No personal UI or OS mutation was performed by this role; no ETW/native-input/foreground PASS is inferred from tests.

## B2 actual October 16 tracking follow-up

Source/automated scope remains PASS; actual native-fixture exclusive-state yield/restore now has actual QUNS3 and foregroundPID4448 confirmation. Explorer PID11912→14060 restart is followed by one reconciliation/enum1→2, then native maximize/restore events gen14–19 with enum2 stable. That scoped real restart/delivery scenario passes; repeated endurance, snap and Windows virtual-desktop delivery remain open. Work-area top28→0 across shell restart is observed with cause unestablished; no unchanged-work-area claim. The real taskbar remains invisible under both policy queries, so visible-taskbar A/B remains unavailable from this machine state. [Detailed limits](../b2/tracking/FINAL_AUDIT.md).

October 16 owner manual result: direct owner reply “it all works” covers the requested snap/unsnap, virtual-desktop out/back and unaided near-retreated-corner first-click/typing/recovery checks. Record owner-reported PASS, not agent automation. Fresh native base-region coverage passes all 84 exports with 9,690,941 drawn alpha pixels and zero clipped cases; this precedes maximized opaque exclusion, whose real input scenario is separate. Actual measured restart plus post-restart event delivery and these manual observations satisfy the corresponding scoped scenarios; universal exclusive notification delivery and repeated endurance remain limited as stated above.
