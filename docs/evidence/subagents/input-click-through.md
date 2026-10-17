# Independent B1 input / click-through review

Date: 2026-10-13 (Africa/Lagos). Role: input. Verdict: **PASS for observed opening/gap actions, WITH OPEN ISSUES. Overall input gate remains IN PROGRESS.**

Root operated the computer-use skill; this independent reviewer read [raw actions](../b1/input/actions.json), three native runtime logs and original screenshots for selection, drag, scrolling, gap markers, title drag, Explorer navigation and corner-wrap menu. No concurrent UI automation or product-code edits were performed by this role.

The [B1 input report](../b1/input/README.md) records provenance and each result. Observed PASS covers real Notepad caret/type, word double-click, multiline drag, wheel both ways, inner-corner menu, left/bottom gap typing, right gap scrollbar, top gap title drag, Explorer folder double-click/breadcrumb navigation and origin-wrapped-gap menu. These were actual applications rather than mock UI.

Corrections retained: action 07 moved first-visible line 017 to 009, **not** document start despite raw note; Explorer titles in actions 24/25 are stale relative to screenshots, so actual visible breadcrumbs/contents establish navigation. UIA address focus is not separately claimed as pointer editor focus.

Native startup grids report 8366, 8387 and 8362 membership samples, zero mismatches and a 2 physical pixel fringe. These corroborate region geometry, not delivered capture clicks. Helper rejected (10,450) before injection and blocked a covered maximize button; completed full/gaps runs have empty capture logs. Actual occupied-border/end-fillet/fringe capture is **OPEN**.

First click from Explorer foreground is explicitly **helper assisted** because helper activates its target. `AWL_FIRST_CLICK_ASSISTED` does not prove unaided activation. Owner promised manual result remains **PENDING**; historical 1a partial acceptance does not waive it.

Startup logs state one 1600×900 monitor at **DPI96**. Occasional 1280×720 helper captures are not certified 125% evidence. Simultaneous mixed-DPI transfer is **UNAVAILABLE**. No video, moving-boundary test or idle ETW evidence was produced by this role.

Before overall B1 DONE: complete unaided first-click and delivered occupied-border/fillet/fringe cases, or obtain explicit owner acceptance of each limitation. Stop on demonstrated cross-process obstruction or geometry/input mismatch and bring options before further scope. Multiple rendered HWNDs remain unauthorized.

## B2 independent input follow-up, 2026-10-16

**PASS for observed scenarios, WITH OPEN ISSUES; overall B2 remains IN PROGRESS.** The owner separately accepted B1 as DONE after the manual unaided first-click test passed about ten times, including near rounded corners, with border clicks blocked. That acceptance supersedes this report's historical B1 pending status without inventing agent evidence.

Fresh review of the dedicated native-fixture screenshots 15–17 and actual October 16 logs supports one native DXGI exclusive-state yield/restore scenario and retained foreground PID 4448, plus maximized-edge pointer/type delivery. All three images pass privacy review. Helper activation means the latter is not a fresh unaided first-click test. The earlier F11-restored image has a blank fill; only the later exclusive-restored image shows the edit control recovered. An invisible native taskbar snapshot is not visible-taskbar yield-true/yield-false acceptance. [Full scoped findings and remaining gates](../b2/input/role-report.md).

October 16 post-restart and privacy follow-up: actual native maximize/restore after the measured Explorer restart produces gen14–19 with enum2 retained, and image18 is dedicated fixture only, privacyPASS. This closes that scoped post-restart delivery observation. Work-area top changes28→0 across restart, cause unestablished; do not assert unchanged work area or attribute cause without evidence. Actual snap delivery and virtual-desktop switching remain pending. [Current evidence](../b2/input/role-report.md).

October 16 owner manual follow-up: owner replied “it all works” to the combined specific manual snap/unsnap, virtual-desktop out/back, and unfocused near-retreated-corner first-click/typing/border-recovery checks. Owner-reported PASS; not an agent-scripted sequence or independently captured video. Fresh actual native coverage passes 84 cases, 9,690,941 drawn alpha pixels, zero clipped cases, for the base region before separate maximized exclusions; actual maximized-edge input separately covers that policy. These results supersede the manual-pending notes above without changing the record of helper-refused snap attempts. Overall B2 remains IN PROGRESS for final evidence and unresolved limits.
