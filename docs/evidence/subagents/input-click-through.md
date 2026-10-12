# Independent input / click-through review

Role: input/click-through. Date: 2026-10-12. Scope: **B0 documentation review and future test protocol only**. B0 plan review: **PASS WITH OPEN ISSUES** listed below. B1–B4 runtime input checks: **NOT STARTED**. No product code, test harness, native input run or new screenshot was produced for this review. Approval of this plan does not establish that a new border implementation works.

## Reviewed evidence and limitations

Read the owner's pasted direction, [TESTING.md](../../TESTING.md), and the [100%](../phase1a/gui-100pct/README.md), [125%](../phase1a/gui-125pct/README.md) and [initial native](../phase1a/README.md) reports. The accepted 1a evidence belongs to the earlier simple frame. It cannot establish input correctness for new gaps, window bites, section unions or moving regions.

The computer-use skill uses OS SendInput/UIA against real applications. Its target input methods activate the selected window first. Consequently those actions establish delivery to a real application beneath the overlay, but **do not test an unaided first click into an unfocused application**. At 125%, first typing and drag attempts lacked the expected visible result; retry succeeded. The cause remains unresolved, and these attempts must remain in the new report rather than being discarded.

Awl's tool overlay was excluded from the helper's selectable-window inventory in 1a. A launch warning or absence from that inventory is not a renderer failure, nor proof that Awl captured a click. Runtime PID/class diagnostics, screenshots and observed application changes are separate evidence. A native point-query diagnostic alone is insufficient proof of delivered input.

Available hardware has one 1600×900 physical monitor. Sequential 100% and user-selected 125% runs are supported; simultaneous mixed-DPI transfer, a negative-coordinate monitor and touch remain **UNAVAILABLE** until the hardware exists. User changes display scale; the agent must not change it. Helper captures/coordinates at 125% can be DPI-adjusted, so record helper window origin and capture dimensions alongside physical monitor bounds and actual overlay DPI. Do not use a screenshot pixel as an unconverted physical input coordinate.

## Common setup and records

1. Test only a separately named native development binary, by exact path, recorded PID, hash and build commit. Use its dedicated data/log directory. Never stop or sample the owner's unrelated WPF Awl process. Do not change Explorer taskbar settings or work-area reservation.
2. Open real Notepad with a dedicated disposable text fixture containing numbered lines and unique action markers; open Explorer on a dedicated fixture folder containing a known file and child folder. Preserve unrelated documents and navigation state. Record baseline application bounds and foreground/focus state. Use fresh UIA selection/state before each action, and inspect fresh UIA/screenshot state immediately afterward. One action precedes its observation.
3. Record active TOML, runtime geometry revision, monitor origin, scale/DPI, app PID/HWND, foreground HWND, physical test point and helper coordinate mapping. A future diagnostic may expose the actual field, installed region membership and geometry revision, but that diagnostic is **not implemented by this B0 review**.
4. For each case retain timestamp, expected owner, observed state, input type, geometry/region revision, screenshot or video time and result. Distinguish PASS, FAIL, NOT STARTED and UNAVAILABLE. Preserve initial failures and retries. Any helper rejection or concurrent-user-input warning is an invalid attempt requiring fresh observation, not evidence against or for the product.
5. Use ordinary mouse input, double-click, drag, wheel and keyboard typing through the real app UI. UIA actions such as programmatically setting text are not substitutes for physical input delivery. Check `WindowFromPoint`/region ownership only as corroboration, alongside visible native application effects.

## Boundary sampling

For each fixed configuration identify straight border segments, all four inner corners, both ends of each gap, and any corner-crossing gap. For curved points use the actual current production distance field/contour and installed region, with physical-pixel coordinates: sample clearly inside (at least 3 physical pixels beyond the documented antialiasing fringe), clearly outside, and at approximately 1- and 2-pixel offsets on each side. Retain threshold/fringe definitions and measured membership rather than assume the mockup's low-resolution alpha threshold is the native region threshold.

The declared region must cover the visible frame and sections plus its documented **1–2 physical pixel** antialiasing allowance; test points farther outside must reach an eligible native app beneath. Capture current visual and region revisions together so apparent drift is not attributed to different moments. Gap openings and detached-blob separation openings are click-through, including where they cross a screen corner. Merge necks that remain part of the field capture input; a pinched-off empty space does not.

Input-capture proof requires a meaningful target beneath the point and an observed contrasting result. No visible change in an app that is not beneath the point does not prove capture. In B2 and later, app-window retreat can remove precisely the band that overlapped an app; assert the **current carved geometry**, not a pre-retreat band. If no eligible app lies beneath a still-solid band point, report that particular capture case as unexercised and use a separate valid fixture arrangement. Do not disable window retreat merely to make the test appear to pass.

## Checkpoint protocol

| Checkpoint | Required native scenarios | Pass evidence |
| --- | --- | --- |
| B1 | Full loop; one gap; three gaps; corner-crossing gap; configured thickness/radius on all edges. Notepad click/type, word double-click, multi-line drag selection, wheel down/up, title-bar drag; Explorer click/focus and actual folder double-click. Repeat near curved inner corners and gap fillets/endpoints. | Unique text appears, correct word/lines selected, numbered first-visible line changes, real window origin changes and real folder opens at expected click-through points. Field/region capture assertions at occupied frame points corroborated with actual input effects or non-effects against a known underlying target. |
| B2 | Real Notepad/Explorer move and resize toward each edge, maximize, restore and move away; click/type while the carve moves and after it settles. | Input reaches the real app wherever the border has retreated; restored band recaptures occupied frame points without a stale region. Log/video aligns app bounds, geometry updates and successful input. A maximized app remains usable at the formerly occupied border. |
| B3 | Attached sections at top, bottom and right, plus a configured left section; inside section, rounded convex corner, concave join, neighboring opening. Move a real app into/out of an overlapping along-edge range to push/restore depth. | Section capture/drag initiation is observed; neighboring opening passes through. Input membership follows shrinking/restoring section shape; clipped content is not clickable beyond its clip. Do not claim provider content works before real content exists. |
| B4 | Drag attached section away through neck formation/pinch-off, move detached section near border to merge, release inside/outside snap threshold, snap back and drag again. Test interior, neck and exposed gap during and after movement. | Drag follows a captured gesture even while pointer crosses click-through space; release/cancel ends capture. The detached blob and merged neck capture only their current field footprint, separation gap passes through, and no old attached or detached region blocks apps after movement. |

For B2–B4, inject actions at documented stages of a real transition and after settling, using capture/video plus runtime timestamps to identify the stage. A still taken afterward does not prove behavior during motion. Include release, cancellation and application focus checks after each section drag; an unreleased capture is a failure even if the final shape looks correct.

## Mandatory first-click case

1. Prepare a real Notepad editor visible inside the opening and a second real app as foreground. Record Notepad as unfocused immediately before the trial. Ensure the point remains outside the actual Awl region and fringe.
2. The owner clicks Notepad once with the physical mouse, without a helper activation or UIA focus action. Capture the foreground transition, caret placement and video/action timestamp. Then type a unique marker physically and verify it appears in the expected fixture/caret position.
3. Repeat the initial unfocused state for Explorer navigation/address control, ordinary Notepad text and near a curved opening/gap boundary. Repeat at 100% and 125% with actual logged DPI. Keep every failed first attempt visible in the report. A retry is a separate result, not replacement evidence.
4. If the available automation API gains a documented no-activation physical-input operation, it may run this sequence only after its behavior is verified and recorded. Do not invent an API or silently substitute target-activating automation. With the currently reviewed helper the unaided case requires **owner-produced input evidence**; until attached it is **UNAVAILABLE through this helper**, not PASS.

## Open issues and stopping rule

- Automation cannot currently isolate unaided first-click activation; owner physical-input evidence is required for that case. Acceptance of 1a partial evidence does not automatically waive this newly explicit B1–B4 requirement.
- Video was unavailable through the helper in the accepted 1a pass. Owner video, or a later verified supported capture path, is needed for claims about moving boundaries. Do not infer those claims from static screenshots.
- A future test must establish native physical-coordinate conversion and contour/region revision correlation, including the 125% capture scaling distinction. No new coordinate implementation is claimed here.
- User acceptance is required for remaining unavailable cases before a checkpoint is DONE. This role supplies a future protocol; no runtime gate has passed.

On any cross-process obstruction, stale region, swallowed expected click or geometry/input mismatch: retain evidence, stop checkpoint progression and bring options to the owner. Do not switch to multiple rendered HWNDs without approval. End tests with the documented native development-instance quit path, confirm underlying applications still operate, restore only fixture state, and record cleanup.
