# Top bar phase proposal

Status: PLAN ONLY, awaiting owner review. Date: 2026-11-21.
No implementation authorization, new decision number, dependency or feature
flag is implied by this document. D080-B4 numbering remains unchanged.

Owner update 2026-11-21: B4 accepted. A separately authorized left-rail Home
app dock is implemented before top-bar work; see HOME_DOCK_REPORT.md. Left
width is now 58.5 DIP with the other edges 12 DIP. This does not authorize
top-bar implementation or close remaining D1 owner checks.

## Sequence and current acceptance

| Item | Status / next evidence |
| --- | --- |
| B4c implementation | Accepted and implementation closed by explicit owner confirmation; retain recorded evidence limitations. |
| B4 known issues | Persistent-GPU-unavailable drag cancel; fixture p99 about 15 ms overlapped other work, with owner live log deciding performance; 300-second idle trace pending owner run. |
| D1 physical acceptance | Await completed D1_OWNER_CHECKS.md: focus, active-click minimize, minimized-click restore, stopped-pin launch, desktop beside dock, rapid fixture open/close. |
| D1d packaged-window live coverage | OPEN: minimized/hidden or absent CoreWindow, two packaged windows of one app, real frame property-store fallback. Unit tests and direct Calculator evidence do not close these cases. |
| D1 idle / crash / leak evidence | Reconcile actual owner logs and results before declaring acceptance; do not infer completion from B4 renderer fixtures. |
| Top bar | Planning now; implementation follows D1 acceptance and separate owner approval of this plan. |

Record returned D1 results against existing reports, investigate any failures
within the authorized acceptance scope, and report remaining gaps. If D1d
live cases remain open when the owner accepts the rest of D1, retain them as
explicit limitations; an owner decision must establish whether they block
top-bar implementation. Do not silently waive or mark them passed.

Dock pin/unpin UI, reordering and multiple-window grouping are not the next
phase and will not be started under this plan.

## Proposed first content and behavior

The proposed smallest useful top bar is a frame-owned top-edge section with
static configurable text and an optional local date/minute clock. These are
proposed contents, not approved product requirements. Owner review must
settle content, placement, dimensions, font and which monitors show it before
code begins. Avoid inventing active-window titles, app menus or placeholder
status icons. A real provider or action is a separately reviewed addition.

Use the current section geometry, smooth union, push-back and B4 drag/release
semantics. Keep the configured home anchor separate from transient free
poses. Preserve canonical union order. Define the top-bar section's position
relative to any existing top section before adding it; no automatic overlap
or silent replacement of existing content. Layout must clip safely at narrow
widths and mixed DPI; overflow must not spill into the open desktop.

Proposed default: the bar uses ordinary existing section drag behavior;
static text and the clock have no click action. The visible bar/border follows
B1 capture behavior, and the open desktop passes through. Any later button
must have an explicit action, focus policy and hit target approved in its
slice. No new popup or activation/focus behavior is implied.

## Delivery slices, each stopped for review

| Slice | Proposed scope | Evidence before review |
| --- | --- | --- |
| T0: agree layout | Confirm content, monitor placement, section anchor, sizing, typography, clock format and interaction policy; document strict config proposal and required existing APIs. | Owner-approved layout/content and frozen checks; no new visual implementation. |
| T1: static top bar | Implement approved static content in the existing overlay, using existing field/section/label paths; config validation and bounded layout only. | Unit layout/config cases; physical clicks and desktop pass-through; eight retained comparisons; idle and surface lifecycle regression evidence. |
| T2: optional clock | If approved, add local date/minute display with a single next-display-change deadline and system time/time-zone/session notifications. | Boundary/time-change/resume tests, hidden-clock cancellation, semantic update counters and quiet idle measured separately. |
| T3: acceptance | Reconcile owner visual/input results; run existing crash/leak, recovery and idle checks; one adversarial review and short known-issues report. | Owner acceptance and explicit remaining limitations; stop before adding any providers/actions. |

Do not add audio/network/power providers, tray replacement, notifications,
Start menu, app menus, popouts, persistence UI or dock changes opportunistically.
They need their own scope and evidence. Do not create scaffolding crates for
future components. Ask before any new crate or enabling a feature flag, naming
it and its purpose. Review existing source/API availability when a slice is
authorized; this plan does not assert that new OS capabilities are available.

## Rendering, input and scheduling constraints

- One rendered HWND per monitor, retaining the existing DirectComposition root
  and bounded surfaces. Position-only drag updates reuse surfaces; changed
  surface sets use populated make-before-break swaps.
- Shared field geometry remains the source for paint and input. Analytic label
  clips and cached conservative regions apply during motion; latest-only
  worker exact contours/regions install at settle. No per-frame CPU contours.
- No polling, heartbeat or permanent animation callback. Clock deadlines are
  semantic events, never an animation driver. Disable deadlines when the clock
  is hidden/disabled; recompute correctly after resume/time-zone/time changes.
- Suppress rendering when visible output did not change. A visible minute
  change may intentionally present once per affected surface/update; it must
  not restart continuous motion or extract geometry for unchanged shape.
- Preserve the separately approved temporary taskbar visibility guard; no additional Explorer, registry, work-area, display or shell-registration changes.
  Do not touch WPF Awl. No personal titles/content in logs or evidence.

## Proposed gates to freeze before implementation measurements

Reuse existing harnesses and the eight retained fixtures; no new certification
framework. Freeze detailed content/layout cases at T0, before measuring T1.

1. Owner visual acceptance and real-mouse input: bar/entries capture their
   approved targets, open desktop passes through, B1 border behavior unchanged,
   B4 drag/capture/release semantics retained at the top edge.
2. Geometry/label layout at supported DPI, narrow width, negative monitor origins,
   fullscreen yield and multiple monitors. Attached-only output and the eight
   existing visual comparisons remain byte-identical unless owner explicitly
   approves an intentional visual baseline change.
3. Retain B4 live drag CPU gates at 1600x900: median <=4 ms, p99 <=8 ms;
   report summary, zero position-only strip rebuilds and no blank frames.
   Do not substitute the contended B4c fixture for owner live acceptance.
4. After settle, with semantic content disabled/frozen: zero presents and
   commits across a marked before/after quiet interval and owner 300-second
   trace. With clock enabled, report scheduled minute changes separately;
   never label expected semantic redraws an idle-zero pass.
5. Twenty consecutive injected device-loss trials during genuine motion,
   plus crash/leak checks using existing counters and dedicated fixtures.
   Report renderer-fixture and full-shell evidence separately.
6. Owner approves live appearance; review generated images for privacy before
   retaining/sharing them. Missing evidence stays OPEN.

## Appearance decision resolved before top bar

Owner confirmed B4 accepted and explicitly authorized the entire border and
section system in pure black with a tiny white underlay matching the example.
The latest owner refinement uses near-black #080808 and a 1.5-physical-pixel downward white
underlay at 14% opacity; the original field, thresholds and input fringe stay
unchanged. See BLACK_THEME_REPORT.md for evidence. This is not top-bar
implementation authorization. Preserve that treatment in any future top bar.
## Review outcome needed

Approve or revise the initial top-bar contents/layout and slice order;
then explicitly authorize the first implementation
slice after D1 acceptance. Until then: documentation only.
