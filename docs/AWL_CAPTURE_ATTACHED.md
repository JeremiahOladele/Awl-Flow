# 0.5.0: Awl Capture attached to the border, in-panel playback, topdash bump — 2026-12-03

Owner request (2026-12-03): "eliminate the little bump on the topdash when closed. attach the capture tool to the border. the live report during recording, attach to the border at the top right. i should be able to preview recordings within the review panel directly, instead of opening external application. also attach that review panel to the border. since they are attached to the border, it gets in the way of expanding the performance topdash. so if the topdash were to be opened, move it with the topdash. attached to it."

Owner decisions (2026-12-03, asked before building):
- The capture bar, the review panel and the recording report become real sections of the border (the same blended distance field as the topdash), not boxes drawn on the temporary layer. Drawing and input come from the one geometry.
- After a screenshot or recording the desktop comes back live; the review panel stays on the border until Done, its close button or Esc.
- Recordings play inside the review panel with Windows' own Media Foundation player (picture and sound, play/pause, seek bar, time). No new dependency.

## Design (written before any measurement)

The bump:
- Cause: a closed section (depth 0) still adds a small fillet to the border's smooth union. Search, the drawer and quick controls already pull back past the blend when closed; the topdash (Performance) did not. Fix: the topdash pulls back the same way, in proportion to how open it is. Nothing else in the field changes.

One capture section:
- One runtime section `__awl_capture` is always reserved on every monitor (like the topdash). Closed, it has depth 0 and is pulled back past the blend, so the border is unchanged.
- While Awl Capture shows something, the section takes a shape given by the capture model and is placed in the field as a positioned section: a rectangle from above the screen down to the panel's bottom, with the section corner radius. It joins the top border with the field's own blend (fillets), so it is part of the border.
  - Picking: the bar (as before: labels, icons or two rows; Screenshot/Record; quality; mic). It slides out of the border.
  - Recording: the report (pill) hangs from the top border at the top right, inside the right border and clear of the corner. Collapsed it is a small tab with the red dot; expanded it shows the title, time · size, Pause and Stop.
  - Review: the review panel hangs from the top border, centred, as before, with its preview, actions and (for videos) the player controls.
- The frost, tint and edge come from the shader like every section. The capture renderer only draws buttons, texts, the preview image and the player controls into the strips' label surfaces, from the same layout that hit-tests the pointer.
- The temporary full-screen layer stays only while picking. It holds the frozen screen, the dimming, the region box or window outline, the hint and the quality list, and now sits under the border's strips, so the live border and the bar section draw over it.

Riding with the topdash:
- When the topdash is open (or opening) and the capture section's span overlaps the topdash's span (widened by the blend radius), the capture section hangs from the bottom of the topdash instead of the top border: all its parts move down by the topdash's current depth, frame by frame, and come back up as it closes. A section that does not overlap stays where it is.
- The review panel keeps fitting on screen: when it rides, its preview shrinks so the panel stays above the bottom border.

Input:
- Picking: as before, the whole monitor belongs to Awl Capture.
- Recording and review: only the capture section's visible box (from the border's inner edge or the topdash's bottom down) belongs to Awl Capture. The top border above it still opens the topdash. A click elsewhere is not taken and does not close the review (the desktop is live).
- Esc closes the review (not while recording), as before.

In-panel playback:
- For a recording, the preview shows the first frame with a play sign. A click on the preview or on the play button plays it in place; a click again pauses. Under the preview: play/pause, a seek bar (click or drag to seek) and "0:12 / 0:42".
- The player is Media Foundation's Media Engine on its own D3D11 device, writing frames into a small composition surface laid over the preview (rounded corners), inside the monitor's overlay. It exists only while a recording's review is open; it is shut down when the review closes. Sound plays on the default output. The "opens in your video player" path is removed.
- While playing, the main loop runs at the video's pace (the video moves); paused or closed, nothing ticks. The time text and seek bar update at most 4 times a second.

Not changed: screenshots, recording itself (formats, quality, mic, Awl in the recording), the Config switch, Print Screen routing.

Known in advance:
- The report (pill) is still in the recording (Awl is lifted into it).
- The bar's quality list and the hint float under the bar on the picking layer (they are not sections).

## Acceptance gates (frozen before measuring)

A1. Bump (pure): with the topdash closed (depth 0), the border field sampled over the whole top band (every 2 DIP across, from the top edge to 120 DIP down) is equal to the field without the topdash section (difference ≤ 1e-9) at 1920×1080 and 1280×800 DIP. The same holds for the closed capture section. With the topdash fully open the field is unchanged from before this fix at its open depth (difference ≤ 1e-9).
A2. Shapes (pure; scales 1, 1.25, 1.5, 2; monitors 800×600, 1920×1080, 2560×1440):
  - every phase's section (bar in both modes and all three layouts, review for a screenshot and for a video, pill collapsed and expanded) contains all its buttons, texts and the preview, starts above the screen, and ends below the top border;
  - all of it lies inside the monitor and inside the left, right and bottom borders;
  - the pill's section lies in the right half, ends at least 24 DIP left of the right border, and starts below nothing but the top border;
  - the review panel with the topdash fully open still ends above the bottom border.
A3. Riding (pure): with the topdash at depth D and an overlapping span, every part of the section (shape, buttons, texts, preview) moves down by exactly D (within 0.01 px); with no overlap it does not move; D = 0 gives the unridden layout exactly.
A4. Attachment (pure, the real field): with the capture section placed, the field is inside (filled) at the centre of every button and of the preview, and at every point on the vertical line through the section's centre from the screen's top edge to 4 DIP above the section's bottom (no gap to the border). With the topdash open and riding, the same holds through the topdash and the section together.
A5. Input = drawing (pure): picking owns every point; recording and review own exactly the section's visible box; the top-border strip above the review does not belong to the review (the topdash trigger works there); a press outside the review does not close it; Done, the close button and Esc close it.
A6. Playback model (pure): play/pause toggles from the preview and the button; a press or drag on the seek bar asks for the time under the pointer (clamped to 0..duration); the time text reads "0:12 / 0:42"; the player controls lie inside the review section without overlaps.
A7. Player (native, generated MP4 in a temporary folder, sound muted, no device settings touched): the file opens; its duration is within 0.1 s of the written length; playing advances the position; pausing holds it within 0.1 s; seeking to the middle lands within 0.5 s; a transferred frame shows the written grey levels within 12 in its top and bottom halves; at the end it reports ended and stops; after shutdown no frames are delivered.
A8. Previews (native, synthetic only; reviewed by eye): the field with the capture section from the production shader plus its drawn contents: bar (labels, icons, two rows), Record bar, quality list, review (screenshot), review (video, paused), pill collapsed and expanded at the top right, and the review riding under an open topdash; plus the closed topdash before and after the bump fix.
A9. Idle and unchanged: the closed capture section and closed topdash leave the field as A1 says; nothing ticks when Awl Capture is closed or a video is paused; workspace tests pass; fmt clean; app-search native 2/2; drawer native idle 0/0; Performance native tests; capture grab native; recorder R6 and R7; identity CPU 8/8 and GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8.
A10. Release 0.5.0 per VERSIONING.md.

Owner-run checks (to be listed in HANDOFF.md):
1. The closed topdash: the top border is straight, no bump.
2. Print Screen: the bar grows out of the top border (one shape); picking, Screenshot and Record work as in 0.4.0.
3. After a screenshot: the desktop is live; the review panel hangs from the top border; Copy, Save as… and Done work; Esc closes it.
4. Recording: the report hangs from the top border at the top right; click it for time, size, Pause and Stop; Print Screen stops.
5. After a recording: play it in the panel (picture and sound), pause, seek; nothing opens outside Awl.
6. With the review open, click the top border to open the topdash: the review moves down with it, attached, and comes back up when the topdash closes. The same for the report on a narrow screen.

## Result (2026-12-03)

- A1: closed topdash and closed capture section vs no sections: max difference 0 (1920×1080 and 1280×800). Open topdash vs the untouched section: 0. Preview: before the fix the closed topdash thickened the border by about 5 px across its span with sloped ends (the bump); after, the border is straight.
- A2: pass at scales 1, 1.25, 1.5, 2 on 800×600, 1920×1080, 2560×1440; bar tiers seen: labels, icons, two rows, three rows.
- A3: exact (≤ 0.01 px) in 26 cases. 22 cases are listed, not asserted: there the panel cannot ride by the full depth and stay above the bottom border, so the review's preview shrinks or the ride is capped (review: 800×600 at all scales; 1920×1080 at 1.25, 1.5, 2; 2560×1440 at 1.5, 2. Pill: 800×600 at 1.5 and 2). On 800×600 at 150 % the riding review keeps only a thin preview strip (seen in the preview); owner to judge.
- A4, A5, A6: pass (22 capture model tests).
- A7: pass 5/5 runs: duration 3.000 s (written 3.000); first frame greys 200/40 (written 200/40); playing reaches 0.50 s; paused holds exactly; seek to 1.5 s lands at 1.500; ended and stopped at 3.00 s; no frames after the end; shutdown clean. Found and fixed on the way: a stream tick that returned S_FALSE ("no frame yet") was taken as a frame and drew black over the poster; only S_OK now transfers. The test ticks the player as the app's loop does (Media Engine in frame-server mode advances with the ticks; the app ticks only while playing).
- A8: 36 previews in target/capture-previews (1600×900 @1, 1280×800 @1.25, 800×600 @1.5), reviewed by eye: the bar, Record bar, quality list, screenshot review, video review (play disc, seek bar, "0:12 / 0:42"), report collapsed and expanded at the top right, and the review hanging under the open topdash are each one shape with the border (fillets, no gap). Known in the previews: the topdash shows no contents there (not drawn by this export); on 800×600 the region's size tag can sit under the two-row bar (as in 0.4.0).
- A9: workspace 360 passed, 0 failed, 118 ignored; fmt clean; clippy 137 warnings (138 before this change; none new). App-search native 2/2; drawer native 116 cases, idle 0/0 (run with --release: in a debug build the test's own fixture `app.len() as u8 * 23` overflows, the same without this change); Performance export and repaint native pass; capture grab native pass; recorder R6 and R7 pass. Identity CPU 8/8; GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8.
- A10: releases/Awl-Rust-Dev-0.5.0.exe, SHA-256 CAA2A298171871CD62B346C8B7EFC7F81B1D7CB54EE29DBA5ECACAD5E854F3EA.

Changed 0.4.0 assertions (owner decision, marked "0.5.0 (owner)"): the pill is at the top right; a press outside the review does not close it; Play plays in the panel.

Not tested: real sound output (A7 is muted); playback of a real long recording; the live overlay on the owner's monitors (region, topdash riding by click, the report on a narrow screen); multi-monitor; the drawer gate in a debug build (pre-existing fixture overflow).

## 0.5.1 bug fix (2026-12-03)

Owner report on 0.5.0: Print Screen dimmed the screen but the bar never showed (only the hint); a drawn region could not be taken; Esc "crashed" Awl.

Causes (each reproduced by a failing test first):
- Z-order: DirectComposition's `AddVisual(visual, insertAbove, NULL)` puts the visual at the bottom when insertAbove is TRUE and at the top when FALSE (Microsoft's documentation: "above no sibling"). 0.5.0 had them reversed: the opaque picking layer went on top of the border's strips and hid the bar (so there was no Capture button), and the player's video went under the review panel. The A8 previews composited in code, so they could not see it. New native test `picking_layer_sits_under_the_border_strips` (dedicated topmost test window, composed pixels): before, the border pixel was the dimmed layer (128,0,0); after, the border (8,8,8) with the layer (128,0,0) in the middle.
- Esc: the Esc hotkey id equalled the quit hotkey id (both 0x4157), and the message loop treats that id as "quit": Esc ended Awl cleanly (no panic; the log ends with the normal exit lines). It existed since the Performance panel (commit 78e438d), so Esc on the open Performance panel quit Awl too. New test `escape_hotkey_does_not_quit_the_message_loop` (posted Esc hotkey, then a wake, through the real loop): failed before, passes after. Esc now has its own id 0x415B.

Fix attempts: 1 (both fixed by the first attempt).
Not tested natively: the video's place above the review strips (same documented rule, the A7 player test runs without a window).
Gates after the fix: workspace 361 passed, 0 failed, 119 ignored; fmt clean; clippy 137; z-order native pass; A7 pass; A8 36 previews; app-search 2/2; Performance native pass; capture grab pass; R6, R7 pass; drawer 116 cases idle 0/0 (--release); identity CPU 8/8, GPU byte-identical to spring-gpu 8/8. Release releases/Awl-Rust-Dev-0.5.1.exe, SHA-256 A438FAE7B10B616C49F3CA5E2481451B37927328022A453B02D8CC488B446912.
