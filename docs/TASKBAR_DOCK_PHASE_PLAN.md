# Taskbar / dock phase plan — review draft

Status: **PROPOSED ONLY. No implementation is authorized by this plan.**

## Purpose

Build the user-facing taskbar/dock capability on the existing single overlay
HWND per monitor, without changing Explorer settings, reserving work area, or
turning Awl into the Windows shell. Explorer coexistence remains the default.

## Boundaries carried forward

- One rendered overlay HWND per monitor; no separate dock window.
- The CPU f64 field stays the shared drawing/input geometry source.
- Existing taskbar handling remains read-only: an auto-hidden collapsed
  Explorer taskbar does not bite, and a revealed taskbar does.
- No polling while idle. Window/taskbar state comes from existing shell and
  WinEvent notifications, with the approved reconciliation constraints.
- Do not mutate taskbar settings, the registry, display settings, or work area.
- B3's traced pacing failure and occasional owner-observed fast-drag hitch are
  known constraints; this plan does not waive them.

## Proposed sequence and verification gates

### T1 — Dock geometry and configuration

Add schema-controlled dock sections to the current border configuration:
edge, along-edge range, depth, corner/fillet values, visibility policy, and
the existing `yield_to_taskbar` interaction. Validate bounds and reject
corner-crossing sections. Reuse B3 attached-section geometry and one shared
drawing/hit contour.

Gate: deterministic geometry/property tests cover all four edges, wrapping,
mixed DPI conversion, taskbar revealed/collapsed policy, and no change to the
existing B2/B3 visual reference cases.

### T2 — Minimal dock interaction surface

Implement only the dock's retained layout, hit regions, focus/navigation, and
placeholder identifiers—not app launching, window management, tray hosting,
or product providers. Clicks inside the dock are captured; every other pixel
passes through based on the same geometry.

Gate: dedicated-fixture input tests verify click, first-click into an
unfocused app beside the dock, drag/scroll pass-through, and no stale input.
Owner manual check is required for physical click during visible motion.

### T3 — Event-driven task association

Use the existing shell hooks/WinEvent tracking to associate eligible windows
with dock entries and update state only on relevant lifecycle/location/focus
events. Define exclusions explicitly (Awl itself, hidden/cloaked/tool windows,
fullscreen-yield state, and Explorer's taskbar policy).

Gate: scripted lifecycle matrix: create, move, resize, maximize, restore,
minimize, close, snap, virtual desktop return, Explorer restart, and
auto-hidden versus revealed taskbar. Log no personal titles or content.

### T4 — Visual and performance integration

Render dock icon/label placeholders through the existing bounded strip chains
and shared clips. Before adding animation, define fixed acceptance metrics and
measure on the actual monitor. Treat the B3 traced pacing failure as an open
constraint; do not imply it has passed.

Gate: original visual comparator remains unchanged, labels are non-empty and
clipped, one-HWND/strip-memory accounting is retained, and an owner-reviewed
live smoothness check uses only dedicated fixtures.

### T5 — Product providers (separate authorization)

Only after T1–T4 review, propose individual providers: task items, tray host,
notifications, media controls, launcher, and system popouts. Each requires a
separate feasibility/privacy/security review. No native plugin runtime is
implied.

Gate: owner approval of each provider's scope, data boundary, failure mode,
and evidence plan before code.

## Open owner decisions before authorization

1. Whether the first dock release is a bottom-edge-only design or all-edge.
2. Whether the dock is always visible, reveal-on-hover, or config-selectable.
3. The desired first provider: placeholders only, task items, or launcher.
4. Whether performance remediation must precede T1 visual motion.

No phase above begins until the owner authorizes it.
