# 0.6.0: Awl Runner in the Notifications tab, report in the corner, move cursor — 2026-12-03

Owner request (2026-12-03, after confirming 0.5.1 works):
- "have the live progress thing be actually connected to the top … so connected to the border on the top & right. can be repositioned like other draggable sections."
- "have the cursor switch to the move cursor icon when opted to click and drag capture box."
- "in the notifications tab, if there are no current notifications, I want the ability for the user to be able to play [a runner game] … If a notification should come up while they're playing, instead it should basically show up as a small dot at the top. And when they stop playing or close the page, it goes back to regular notifications."

Owner decisions (2026-12-03, asked before building):
- The report sits in the top-right corner, joined to the top and the right border; it can be dragged away like other sections.
- The game is original (not a copy of Chrome's dinosaur game): an Awl mascot, rocks and drifting shapes. Name on screen: "Awl Runner".
- Keys: Space, Up and Down belong to the game only while its screen is open in the open drawer's Notifications tab; closing it hands them back at once. Clicking the game also jumps.

## Design (written before any measurement)

Report (recording pill):
- Home: the pill's right end touches the right border's inner edge and its top the top border's inner edge (or the topdash it rides under). Its section runs from above the screen to the pill's bottom and from the pill's left end past the right screen edge, so the field joins it to both borders (one corner shape).
- Drag: press on the pill (not on Pause or Stop) and move more than 6 DIP: the pill follows the pointer as a free section (not joined to the borders), kept inside the screen and inside the borders. Released within 48 DIP of home, it glides home (the same decay as other sections). A press without a move is a click, as before (expand or collapse). While dragging, the pill keeps the pointer.

Move cursor:
- While picking a region, the pointer is the move cursor (four arrows) over the region's inside (away from its corner grips) and while the region is being moved; everywhere else it is the normal arrow. The overlay answers WM_SETCURSOR with the chosen cursor; nothing else changes.

Awl Runner (core model `awl_core::runner`, DIP, fixed 1/120 s steps):
- Idle scene (only when the feed is Empty: no notifications): the mascot standing on a ground line with a rock and a cloud, "All up to date!" and "Click to play". Static: nothing ticks.
- Click the scene: the game screen (close button top-left, score top-right "00000", "AWL RUNNER", "Space to start · Down to duck", the mascot on the ground at the bottom). Space, Up or a click starts the run.
- Running: the ground scrolls; the mascot jumps (Space, Up or a click), holding Down ducks (in the air it falls faster). Obstacles: rocks of several sizes on the ground and, once the score passes 300, drifting shapes at three heights (low: jump; middle: duck or jump; high: run under). Speed rises from 330 to 780 DIP/s. Score = distance / 10, five digits, best score kept while Awl runs. Gaps between obstacles are never shorter than what a jump needs at the current speed.
- Hit: "Game over", the score and best, "Space to play again". Nothing ticks while over.
- Close (X), closing the drawer or switching tab ends the game screen: back to the idle scene or, if notifications came in, to the list.
- A notification arriving while the game screen is open: the game keeps going and a small dot shows at the top (beside the Notifications tab). Leaving the game shows the list.
- The game is drawn into the drawer's existing surface, from the same layout the pointer hits. Frames run only while a run is going.

Keys:
- The existing low-level keyboard hook gets one more gate: while armed (game screen open in the open drawer), Space, Up and Down (not injected, no modifier) go to the game and are not passed on; every other key passes. Disarmed, nothing is taken.

## Acceptance gates (frozen before measuring)

G1. Corner (pure; scales 1, 1.25, 1.5, 2; monitors 800×600, 1920×1080, 2560×1440; collapsed and expanded): the home section starts above the screen and ends past the right screen edge; the pill's contents lie inside the monitor, left of the right border and below the top border; the real field is inside on the line from the pill's centre to the right screen edge and on the line from its centre to the top screen edge (no gap).
G2. Report drag (pure): a press and a move past 6 DIP moves the pill, its contents and its section by exactly the pointer's move (within 0.01 px) while inside the allowed area, and clamps at its edges; a press without a move expands or collapses as before; Pause and Stop still act on press; a release within 48 DIP of home returns to home within 1 s of frames; while dragging, every move belongs to the pill.
G3. Cursor (pure): Move exactly over the region's inside outside the 12-DIP corner grips, and while moving it; Arrow on corners, outside the region, on the bar, with the Window or Full screen target, and with the quality list open.
G4. Runner (pure): a jump's top is within 2 DIP of v²/2g; ducking lowers the hitbox top; a scripted run hits a placed rock without a jump and clears it with one; a middle drifter is cleared by ducking; speed rises to the cap and stops there; score = distance/10; restart resets everything but the best; every generated gap (10 000 obstacles, 3 seeds) is at least the jump's ground time × speed + the obstacle width; the outcome of a 30 s scripted run is the same at 30, 60 and 144 frames per second (positions within 1 DIP).
G5. Notifications (pure): the idle scene and game exist only when the feed is Empty; a notification arriving while the game screen is open sets the dot and keeps the game; X, closing the drawer or switching tab leaves the game (then the list shows if there are notifications); a click on the idle scene opens the game screen; a click on X closes it; a click elsewhere on the game screen starts or jumps.
G6. Keys (pure routing): armed, Space/Up/Down (down and up) go to the game and are blocked; with Ctrl, Alt or Shift held, injected, or any other key: passed; disarmed: everything passes. Armed exactly while the game screen is open in the open drawer's Notifications tab.
G7. Previews (native, synthetic, reviewed by eye): idle scene; game screen; running with rocks; ducking under a drifter; game over; the notification dot; the report at the corner collapsed, expanded and dragged away; the move cursor rule is not visual (G3).
G8. Idle and unchanged: nothing ticks while the scene is idle, the game screen waits, or the game is over; workspace tests pass; fmt clean; capture A1–A7 native and pure; app-search native 2/2; drawer native idle 0/0; Performance native; identity CPU 8/8 and GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8.
G9. Release 0.6.0 per VERSIONING.md.

Owner-run checks (to be listed in HANDOFF.md):
1. Recording: the report sits in the top-right corner, joined to the top and right border; drag it away and back (it snaps home near the corner); click still expands; Pause and Stop work.
2. Print Screen, Region: over the drawn box the pointer is the move cursor; on corners and outside it is the arrow.
3. With no notifications, the Notifications tab shows the idle scene; click it, play with Space/Up/Down and clicks; Esc-free: X closes; other apps get Space again after closing.
4. A notification arriving while playing shows a dot; closing the game shows it in the list.

## Result (2026-12-03)

All gates G1–G9 pass. Thresholds unchanged.
- G1 `g1_report_sits_in_the_corner_joined_to_both_borders`: 4 scales × 3 monitors × collapsed/expanded, real field inside on both lines. PASS.
- G2 `g2_report_drags_clamps_and_snaps_home`: exact move, clamp, click toggles, Pause/Stop on press, snap home within 1 s, pointer owned while pressed. PASS.
- G3 `g3_move_cursor_over_the_region_inside`. PASS.
- G4 runner 7 tests: jump top within 2 DIP of v²/2g, duck, rock hit/clear, middle drifter ducked, speed cap, score, restart, gap census (10 000 obstacles × 3 seeds), same outcome at 30/60/144 fps (scripted run ends Over at score 68 in all three). PASS.
- G5 `g5_runner_only_without_notifications_dot_and_leaving`. PASS.
- G6 `key_route` routing test. PASS.
- G7 previews, reviewed by eye: target/system-drawer/drawer-runner-{idle,ready,running,duck,over,dot}-step-7.bgra (added as variants of the drawer native test, which now runs 128 cases, was 116) and target/capture-previews/pill-{collapsed,expanded,dragged}-*.png (39 previews, was 36). The mascot, rocks, the drifter over the ducking mascot, the game-over screen and the dot read correctly; the report forms one corner shape with the top and right borders, and floats free when dragged.
- G8: workspace 372 passed, 0 failed (release); fmt clean; capture z-order, A7 player (61 frames), A8 previews, app-search native 2/2, Performance native, grab, R6/R7, drawer native (`--release`) idle 0/0, rebuilds 0; identity CPU 8/8 and GPU byte-identical to `evidence/baselines/spring-gpu` 8/8.
- G9: releases/Awl-Rust-Dev-0.6.0.exe, SHA-256 CAF4C68D5FD500671B57FCC2247296A39EDEDE20854D4D3BB6F45167D713074C.

First-run failures fixed while building (code being written, not gate failures): the jump top was 125.9 against 129.3 (semi-implicit Euler; now exact integration per step); the rock tests met a freshly spawned rock (helper runs until the first obstacle is behind the mascot); the gap census needed a wide field; an empty field let the first rock come at once (now a run counter). The G2 test first assumed a press reports no change, but the hover change counts; the assertion was corrected to the model's behaviour.

Changed 0.5.0 assertions (owner request, not a relaxed threshold): R3 clicks on the pill now send a press and a release (a click is press+release since dragging exists); A2's "pill clear of the corner by 24 DIP" is gone because the pill now belongs in the corner. The A8 expanded preview now sends the release too.

Not tested (owner checks): the move cursor on a real screen; Space/Up/Down through the real keyboard hook while playing (routing is tested pure); dragging the real report with a mouse; how the game feels at speed. Clippy reports 153 warnings with `--all-targets` (not a gate; two new: a collapsible `if` in capture.rs and items after the test module in platform app_search.rs).
