# Spring motion — 2026-12-02

Owner request: "add a little more bounce & springiness to basically all animations. sections opening, resizing. menus expanding etc."

## Design

- `ui_motion::Ease` gets an opt-in spring curve, `Ease::spring(value, duration)`. The plain cubic ease-out stays the default.
- Curve: `f(t) = 1 − (1 − t)·e^(−5t)·cos(7t)`. It starts at 0, ends exactly at 1, overshoots once by about 9% at t ≈ 0.34, and dips about 0.3% at t ≈ 0.77. Durations are unchanged, so every animation still settles at the same time and then stops (no idle work).
- No undershoot below zero: when both ends are ≥ 0 (sizes, growth, positions on screen), the value is clamped at 0. A section closing to 0 does not go negative.
- A spring is active until its duration ends, even if it passes the target value mid-flight.
- Where it applies (open, resize, expand, slide):
  - section growth: app search (growth and the picker widening), quick controls, system drawer (growth and tab slide), background apps, hover detail, the startup opening;
  - dock motion: dock shift, category heights, row growth, power and panel opening, and the action, status and clock rectangles;
  - drawer tile glides after drag-to-swap.
- Where it does not apply: opacity, hover highlights and their stretch, selection and lit colours, usage rings, the clock roll, auto-hide edges, app-search row entry and exit (own curve, own gates), the wallpaper picker carousel, the wallpaper reveal, and window-push depth.

## Acceptance gates (frozen before measuring)

1. Curve unit test: f(0) = 0 and f(1) = 1. The maximum over [0, 1] is between 1.05 and 1.12. The value never goes below 0. A spring Ease from 0 to 1 settles exactly at its duration and reports active until then, even at a sample where it equals the target. A spring closing from 1 to 0 never goes below 0. A plain Ease is unchanged (cubic values at t = 0.25, 0.5 and 0.75).
2. Every existing workspace test passes. The only allowed change is to an assertion that an in-flight value of a motion that now springs lies strictly between its start and its target. Such an assertion may move to the spring envelope: past the start, and at most 12% of the travel beyond the target. Each one changed is listed in the result. No other assertion or threshold changes. If anything else fails, stop and report.
3. Native synthetic motion preview: a contact sheet of the app-search section opening at 6 points in time, reviewed by eye; generated content only.
4. Unchanged gates: fmt; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8 (the settled frames are unchanged); a fresh release.

Owner-run: open and close search, the drawer, the dock categories and the quick controls, and judge the feel. The overshoot strength is one constant if it needs tuning.

## Result: STOPPED at gate 3 — 2026-12-02

- Gate 1: pass (`spring_overshoots_once_settles_on_time_and_never_goes_negative`).
- Gate 2: pass after the allowed envelope updates. Workspace 303 passed, 0 failed, 110 ignored; fmt clean. Assertions moved to the spring envelope:
  1. `hover_detail::tests::panel_clamps_grows_and_shared_drag_snaps_home`: growth in (0, 1.12].
  2. `system_panel::tests::dragged_tiles_glide_from_old_places_and_settle_exactly`: tab slide in [-0.12, 1).
  3. `ui_motion::tests::dock_height_animates_and_keeps_closing_items_until_clipped`: bottom ≤ 285 + 12% of travel. The old bound of 264 was a hard-coded in-flight check; the settled bottom is 285.
  4. `dock_motion_polish::icons_grow_when_revealed_and_hover_travels_continuously`: some item scale in (0, 1.12].
  5. `pinned_power::power_fits_pushes_or_falls_back_without_collapsing_apps`: power progress in (0, 1.12].
- Gate 3: FAIL. `app_search_native_growth_idle_preview` panics with "invalid active section depths". `BorderField::with_section_depths` rejects any depth above the section's nominal depth. The app's frame path (main.rs) uses the same call, so a section overshooting its nominal depth would make its frame fail. Sections cannot overshoot without changing that geometry rule. That changes the input region and surface sizing, which is the owner's call.
- Not run: identity and release. Nothing committed; the work stays uncommitted in the working tree.

Owner options:
A. Overshoot only inside sections: the dock heights, power menu, drawer tiles, quick-control knobs and row growth spring, while section depths keep the plain ease. No geometry change.
B. Sections overshoot too: reserve about 9% extra nominal depth per section so the overshoot fits. This changes the geometry contract, the input region and the surface size, and needs approval.

## Option B: overshoot room (owner approved, 2026-12-02)

Owner decision: "Reserve overshoot room". Sections may overshoot.

Design:
- New `awl_core::OVERSHOOT_ROOM = 0.10`. Each section keeps its nominal depth for its shape progress. It also gets a reach of nominal × 1.10, limited by the same inward bound as before (`depth < inward − thickness`).
- `with_section_depths` accepts depths up to nominal × 1.10. A depth above the section's reach (only possible next to that inward bound) is held at the reach. Anything above nominal × 1.10, negative or non-finite is still an error.
- Surface strips (`band_depths`) are sized from the reach. Surfaces and the input region grow by up to 10% of section depth. They stay fixed while depths change, so nothing is reallocated per frame.
- Sources that clamped growth at 1 now clamp at 1 + `OVERSHOOT_ROOM`: the app-search depth ratio and the drawer depth.

Gates (frozen before measuring; option A's gates 1–4 still apply, with these additions):
B1. Geometry: a depth of nominal × 1.10 is accepted and nominal × 1.10 + 0.01 is an error. The audit test `active_depth_input_cannot_exceed_nominal_or_contain_nonfinite_values` moves its 60.01 case to 66.01; this is the approved contract change. Strips and buffer sizes stay identical for every active depth from 0 to the reach (`active_depth_changes_keep_nominal_surface_rectangles_and_buffer_sizes_stable`, extended with a 66 case).
B2. Tests that assert exact strip or surface extents may update only by the reserved room. Each one is listed. Anything else that fails means stop and report.
B3. Native growth preview: section frames at 6 points in time; the overshooting frames draw a section deeper than its rest depth, with no clipping at the surface edge. Reviewed by eye.
B4. Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8. If identity changes only because the strips grew, report it and stop; the owner judges by eye.

## Option B result: STOPPED at B4 (owner judges by eye) — 2026-12-02

- B1: pass. 66 is accepted and 66.01 is an error; strips and buffers stay identical from 0 to 66 (audit tests extended as frozen).
- B2: pass. No strip or surface extent test needed a change. Workspace 303 passed, 0 failed, 110 ignored; fmt clean. Option A's five envelope updates still apply.
- B3: pass. In the growth preview the section rises above its resting top in frames 3–5 and settles by frame 8, with no clipping. App-search native 2/2.
- B4: identity case 1 (`top-attached-96`): CPU byte-identical to the frozen baseline; GPU NOT byte-identical to the pre-blur GPU.
  - Difference: 8 pixels of 518,400 differ, each by at most 2/255, all in one antialiased band at y 486–489.
  - Cause: the strips grew. The GPU bounded buffer went from 2,035,040 to 2,138,240 bytes (the top section's strip now reserves 165 instead of 150), so strip seams moved. The CPU field is unchanged.
  - The script stops at the first failure, so the other 7 identity cases were not run.
- Release built, not committed: target/spring-release/release/Awl-Rust-Dev.exe, SHA-256 CB770C4703DF187A2E7E7570C15834B401560A0E2C80BE0D815DA5D05FDCBE4E.

## Owner decision and full identity report — 2026-12-02

Owner: "Accept and commit" (accepts the GPU edge difference caused by the larger strips).

All 8 identity cases, run report-only (a scratch copy of tools/run-wallpaper-blur-legacy.ps1 that records a mismatch instead of stopping; that copy's final "PASS" line is an unconditional summary and was ignored):
- CPU vs frozen baseline: 8/8 byte-identical.
- GPU vs pre-blur GPU: 4/8 byte-identical (right-pushed-120, bottom-pushed-120, left-attached-96, left-pushed-120).
- GPU differences, all at most 2/255 on antialiased seam pixels:
  - top-attached-96: 8 pixels, max 2
  - top-pushed-120: 2 pixels, max 1
  - right-attached-96: 87 pixels, max 2
  - bottom-attached-96: 148 pixels, max 2

Committed with the release target/spring-release (SHA-256 CB770C4703DF187A2E7E7570C15834B401560A0E2C80BE0D815DA5D05FDCBE4E). Owner feel check still open.

## Bug: random exit when opening app search — 2026-12-02

Owner report: "Crash happening sometimes when i open app search. randomly."

Evidence:
- Windows recorded no application crash for Awl.
- The owner log `target/notification-motion-owner.log` ends with `FAILED invalid active section depths`, one frame after search began opening (search depth 361 of 440). The frame loop returns that error, so Awl exits.

Reproduction (written first; it failed):
- Test: `app_search::open_depth_tests::opening_search_depth_is_always_accepted_by_the_field`.
- It opens search exactly as the app does (spring growth, row motion, the `depth_ratio` clamp), twice per case, at regular frame rates and at 400 seeded irregular frame sequences of 4–120 ms (stalls like a blur or snapshot completing mid-open).
- It failed with depth 484.0000104904175 (ratio 1.1, first frame 67 ms).

Causes, both confirmed:
1. The list's top edge and its rows run their own overshooting "landing" curve. During the section's spring they were retargeted every frame, so their overshoot stacked on the spring's; the section top also stretches to cover its first row. With irregular frames the ratio exceeded the 10% room and hit the clamp.
2. The clamp is in f32. f32 1.1 is 1.10000002, above the field's f64 limit (nominal × 1.1), so a ratio at the clamp gave a depth the field rejects.

Fix attempt 1:
- `section_depth` caps the depth in f64 at exactly the field's limit; main and the test use the same function.
- While the section's growth is active, the list top follows the section exactly (`RowMotion::snap_top`).
- Result: no depth rejected, but the ratio still reached the clamp, because the rows' landing still stretched the top.

Fix attempt 2: `snap_top` also lets the rows ride with the section while it springs. Their own landing motion still runs when the list changes (typing, scrolling, hide/favourite). Result: the reproduction passes; worst ratio 1.0873, which is the spring's own peak.

Gates: workspace 317 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. The opening frames were reviewed by eye: rows stay inside the panel throughout. Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases.

Release: target/search-crash-release/release/Awl-Rust-Dev.exe, SHA-256 11AF3BF55656C6FA8193578F91F585B95F44B58A4AA8546C2E345B4F87AFF41C.
