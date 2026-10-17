# B2 independent tracking design review

Date: 2026-10-13. B2 is authorized; this is design/API research and a test plan, not runtime PASS. Production edits belong to the root. Tracking scenarios, adversarial implementation tests, real GUI input and ETW remain NOT STARTED until actual implementation and evidence exist. No UI, window or OS setting was changed by this reviewer.

## Hook and queue design

Register the shell message HWND and out-of-context WinEvent hooks on the pumping UI thread before the one-time EnumWindows enumeration. WINEVENT_SKIPOWNPROCESS avoids own-HWND feedback. Callback filters object notifications to OBJID_WINDOW/CHILDID_SELF and minimal identifiers; do not issue cross-process queries, render, enumerate, write unbounded logs or hold a state borrow through callback reentrancy. Use narrow subscriptions for create/destroy/show/hide/state/location/cloak/uncloak, foreground/minimize/movesize, plus desktop-switch observations. Save and unhook every successful hook if later registration fails or during normal shutdown. [Microsoft hook delivery and reentrancy contract](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook).

Queue bounded event records and one outstanding WM_APP wake. Keep lifecycle destroy/create ordering separate from replaceable per-HWND location notifications. Drain a bounded batch, requery current eligibility/bounds, compare with the prior snapshot and dirty only changed influence areas. If callback appends while draining, ensure it either observes the existing pending wake or schedules the next one; a lost wake must not strand geometry. An overflow counter/flag must trigger one explicit reconciliation enumeration, not a periodic scan. Clear the overflow flag only when the reconciliation and buffered events have been processed. Startup enumeration likewise reconciles the subscription-time queue before showing the first coherent frame.

Maintain HWND, PID, TID, process creation FILETIME when accessible, and a local lifecycle generation. Do not treat a numeric HWND alone as a durable identity. Destroy events are lifecycle records; do not query destroyed objects. Before deleting/replacing a cached record, distinguish a queued old lifetime from a currently reused handle. A subsequent create increments its local generation. Recheck current PID/TID/process identity around bounds acquisition; a failed query is unavailable, not a fabricated rectangle. Same-process/same-thread HWND reuse cannot be perfectly reconstructed if lifecycle events are lost; clear affected generation assumptions during logged reconciliation. [Process identity time query](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes).

There is no documented historical window creation timestamp in these APIs. Existing startup windows require a disclosed deterministic first-observed ordering, preserved until destruction; later windows can use event-discovery order. EnumWindows ordering must not be described as recovered chronological creation history. Stable subtraction order survives visibility/minimize/cloak changes for the same lifetime and must not be reassigned by foreground changes. [Startup enumeration](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows).

## Eligibility and special state

Require a visible, nonminimized top-level application, not an Awl window, desktop/shell surface or tool window. Exclude nonzero DWM cloak state and non-current virtual desktop state where that query is available. Read nonempty DWM extended frame bounds in screen coordinates and convert once into each monitor's local DIP space. Retain rejected-known records or another event-driven discovery route so uncloaking/restoring can reintroduce them without polling. Extend influence tests by the approved bite margin/smoothing support; old and new influence bounds both dirty the geometry. [DWM bounds and cloak values](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute).

Shell_TrayWnd and Shell_SecondaryTrayWnd are explicit taskbar exceptions evaluated before generic shell/tool exclusion, controlled by yield_to_taskbar. Test the default true bite and false absence independently; do not change auto-hide, visibility, edge or work area settings. If DWM rejects a taskbar query, log that unavailable case; a deliberate actual GetWindowRect exception would need explicit documentation rather than masquerading as DWM bounds. TaskbarCreated/observed shell creation/destruction is an explicit reconciliation trigger. RegisterShellHookWindow is a documented API but Microsoft cautions its future availability; it cannot replace the WinEvent pipeline. [Shell hook registration](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registershellhookwindow).

Fullscreen yield must distinguish monitor-covering eligible foreground coverage from mere maximization. Maximize uses real work-area bounds, which may leave the native taskbar strip. Use physical monitor bounds and a documented tolerance for fullscreen classification; suppress only covered monitor overlays, cancel pending visual work and empty input there. Restore on notifications without activation or repeated idle presents. All eligible rectangles still contribute in stable order; foreground controls fullscreen policy, not subtraction history.

## Virtual desktop limitation

EVENT_SYSTEM_DESKTOPSWITCH documents active Win32 desktop switching; it is not proof of Windows 11 virtual-desktop switch delivery. Cloak/uncloak/foreground notifications are plausible event-driven triggers to refresh known windows, but actual desktop-switch reliability must be measured. Public IVirtualDesktopManager exposes queries and moves and does not provide a documented subscription interface. Do not adopt undocumented private COM notifications or a polling timer to conceal missing coverage. A query failure or unsupported real scenario remains an explicit issue/UNAVAILABLE. [Event constants](https://learn.microsoft.com/en-us/windows/win32/winauto/event-constants), [public virtual desktop manager](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager), [current desktop query](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ivirtualdesktopmanager-iswindowoncurrentvirtualdesktop).

## Repeatable evidence matrix

Production pure-state tests will target subscribe/enumerate/reconcile races, reordered lifecycle notifications, reused HWND/PID identities, location coalescing, queue overflow/wake loss, rejected-to-eligible transitions, stable subtraction ordering, old/new dirty support and fullscreen classification. They need the root's actual public API; no alternate test-only implementation will be accepted as production proof.

Real scenario evidence must include observed app/PID/HWND identity, physical/DIP bounds, eligibility reasons, hook event timestamps/counts, changed snapshots, frame/region generations, dirty bands, presents and shutdown unhook result. The independent input role may exercise test applications; this reviewer will not change personal windows or collect screenshots of them.

| Scenario | Required actual evidence | Current status |
|---|---|---|
| Move and resize at all four edges | Real app location events and consistent bite/input shape, actual cadence | NOT STARTED |
| Maximize and restore | Work-area rectangle versus full monitor, no border input beneath app, recovery | NOT STARTED |
| Minimize, restore, close | Eligibility removal/re-entry/destruction with no stale record or region | NOT STARTED |
| Snap and overlapping apps | Real snap geometry and stable order through overlap/foreground changes | NOT STARTED |
| Hidden/cloaked/tool/Awl/desktop filtering | Actual queries plus production pure-state attack fixtures | NOT STARTED |
| Fullscreen | Real foreground monitor coverage, yield and restore without activation | NOT STARTED |
| Taskbar true/false | Actual native taskbar bounds/retreat/reachability and unchanged settings | NOT STARTED |
| Virtual desktop switch | Actual notification delivery, current-desktop/cloak reconciliation; owner action if tool cannot legally perform it | NOT STARTED |
| Explorer restart | Actual restart recovery, stale handles removed, taskbar rediscovered; owner action if unavailable to role | NOT STARTED |
| Idle | Marked trace/counters and no enumeration, tick, geometry or presents while unchanged | NOT STARTED |

Scripted or pure-state replay is unit evidence only; it must never replace the required real snap, desktop or Explorer scenarios. Win-key automation is not permitted by the computer-use skill. Unexecuted scenarios are UNAVAILABLE/NOT STARTED with a reason, not PASS.

D2D/DirectComposition submission and SetWindowRgn are separate OS APIs, so a single CPU generation is not proof of an atomic compositor/input commit. Measure transition mismatch windows and conservatively avoid blocking newly cleared application pixels; any stronger coherence claim needs actual evidence. The no-polling requirement permits only finite, relevant-event-triggered presentation pacing, with no idle enumeration or permanent timer.

## Local binding inspection

The installed windows 0.62.2 source provides SetWinEventHook/UnhookWinEvent in Win32_UI_Accessibility, DwmGetWindowAttribute in Win32_Graphics_Dwm, and event constants plus shell registration in WindowsAndMessaging. These features are not all present in the inspected B1 platform Cargo feature list and need the root's production change. This is binding inspection, not implementation or build validation.
