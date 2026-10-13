# Independent B1 input / click-through review

Date: 2026-10-13 (Africa/Lagos). Role: input. Verdict: **PASS for observed opening/gap actions, WITH OPEN ISSUES. Overall input gate remains IN PROGRESS.**

Root operated the computer-use skill; this independent reviewer read [raw actions](../b1/input/actions.json), three native runtime logs and original screenshots for selection, drag, scrolling, gap markers, title drag, Explorer navigation and corner-wrap menu. No concurrent UI automation or product-code edits were performed by this role.

The [B1 input report](../b1/input/README.md) records provenance and each result. Observed PASS covers real Notepad caret/type, word double-click, multiline drag, wheel both ways, inner-corner menu, left/bottom gap typing, right gap scrollbar, top gap title drag, Explorer folder double-click/breadcrumb navigation and origin-wrapped-gap menu. These were actual applications rather than mock UI.

Corrections retained: action 07 moved first-visible line 017 to 009, **not** document start despite raw note; Explorer titles in actions 24/25 are stale relative to screenshots, so actual visible breadcrumbs/contents establish navigation. UIA address focus is not separately claimed as pointer editor focus.

Native startup grids report 8366, 8387 and 8362 membership samples, zero mismatches and a 2 physical pixel fringe. These corroborate region geometry, not delivered capture clicks. Helper rejected (10,450) before injection and blocked a covered maximize button; completed full/gaps runs have empty capture logs. Actual occupied-border/end-fillet/fringe capture is **OPEN**.

First click from Explorer foreground is explicitly **helper assisted** because helper activates its target. `AWL_FIRST_CLICK_ASSISTED` does not prove unaided activation. Owner promised manual result remains **PENDING**; historical 1a partial acceptance does not waive it.

Startup logs state one 1600×900 monitor at **DPI96**. Occasional 1280×720 helper captures are not certified 125% evidence. Simultaneous mixed-DPI transfer is **UNAVAILABLE**. No video, moving-boundary test or idle ETW evidence was produced by this role.

Before overall B1 DONE: complete unaided first-click and delivered occupied-border/fillet/fringe cases, or obtain explicit owner acceptance of each limitation. Stop on demonstrated cross-process obstruction or geometry/input mismatch and bring options before further scope. Multiple rendered HWNDs remain unauthorized.
