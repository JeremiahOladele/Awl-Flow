# 0.4.0: Awl Capture (screenshots, recording and review page) — 2026-12-03

Owner request: a full snipping tool and screen recorder that keeps Awl's frosted look, opened by Print Screen, with a review page afterwards. Mockup accepted ("pretty much right"), plus the live-size report and the review page. Owner: "Yes, screenshots first". Owner decision (2026-12-03): while picking, Awl uses a **temporary full-screen layer in its existing window** (no second window).

Recording, the recording pill, the live size and the microphone were a second step; on 2026-12-03 the owner asked for it at once and for both to ship together as 0.4.0 (see "Step 2: recording" below).

## Design

Opening:
- Print Screen (alone, no Ctrl, Alt, Shift or Win) opens Awl Capture on the monitor under the pointer, when the new Config switch "Print Screen opens Awl Capture" is on. The default is on, as the owner asked for Print Screen to open it. Off: the key passes to Windows as before.
- The key is caught in Awl's existing low-level keyboard hook (the one search already uses). No Windows setting changes.
- On opening, Awl grabs that monitor once at full resolution: the frozen screen. Awl's own border and panels are in it, with their blur, even when "Hide Awl from recordings" is on: Awl lifts its exclusion just for that one grab, then restores it. This works because Awl draws its frost itself.

The temporary layer (owner decision):
- While Awl Capture is open, that monitor's overlay shows one extra full-monitor surface on top of its strips, and its window region is the whole monitor. It shows the frozen screen, dimmed, with the picking UI. Closing removes the surface and restores the normal region. Nothing about it exists while Awl Capture is closed.

Picking (as the mockup, screenshot part only):
- A bar hangs from the top border, centred: Full screen, Window, Region, then Capture and close. Region is the default. A hint line below says what to do.
- Region: drag on the screen to draw a box; its size in pixels shows above it. Drag a corner to resize, drag inside to move, drag outside to draw a new one. Capture takes it. Capture is disabled until the box is at least 8×8 pixels.
- Window: the window under the pointer (from the list read at opening: visible top-level windows on this monitor, not Awl's, not cloaked) is outlined; a click takes it.
- Full screen: the whole monitor is outlined; Capture takes it.
- What is taken is the frozen screen, cropped. Window takes the window's visible frame bounds, cropped to the monitor.
- Esc or the close button closes Awl Capture.

Review page (as the mockup):
- After a capture, the bar is replaced by the review page hanging from the top border: "Screenshot", its size in pixels and on disk, a preview (the image fitted, aspect kept), Copy, Save as…, Send to Compressor and Converter, Done, and where it was saved.
- The screenshot is saved automatically as PNG in the Windows Screenshots folder (Pictures › Screenshots) as "Awl Screenshot YYYY-MM-DD HHMMSS.png" (a number added if the name exists).
- Copy puts the image on the clipboard. Save as… opens the Windows save dialog (on a worker thread) and copies the PNG there. Compressor and Converter are stubs: the page says they come later.
- Done, Esc or a click outside the page closes Awl Capture.

Motion: the bar and the review page slide down from the border with Awl's spring and follow the animation-speed and springiness settings. The layer redraws only on input or while something moves.

Privacy: logs hold outcomes and counts only: never file names, paths, window titles or pixels. Tests use synthetic images and dedicated test windows; nothing is written to the owner's Pictures folder or clipboard by automated tests.

Config:
- The Config view gains the switch row "Print Screen opens Awl Capture" (saved as `print_screen_capture` in settings.json, default on). The view now has seven rows under the title. To fit within the panel's 440 DIP limit, Config rows use a 44 DIP pitch (40 DIP rows) instead of 52/48, and the title a 30 DIP band. (Corrected before any measurement: 46/42 with a full-pitch title does not fit 440.) The new switch is the second row, so the sliders move down one: the 0.3.0 Config tests C5 and C6 are updated for the added row (row count and focus numbers), with their checks unchanged.

## Acceptance gates (frozen before measuring)

K1. Core model (pure, scales 1, 1.25, 1.5, 2; monitors 800×600, 1920×1080, 2560×1440):
  - the bar, its buttons and the hint sit inside the monitor, below the top border, centred, without overlaps;
  - the review page, preview, buttons and text sit inside the monitor without overlaps; the preview keeps the image's aspect within 1 pixel and fits its box;
  - region drag: new box, corner resize (each corner), move (clamped to the monitor), normalised when dragged backwards, clamped to the monitor; Capture enabled only at ≥ 8×8 pixels;
  - window pick: the topmost listed window under the point wins; none when the point is on no window;
  - transitions: Esc and close close from picking and review; Done and a click outside the page close the review; a click in the bar never draws a region.
K2. Settings: `print_screen_capture` round-trips, is on when missing, and a non-boolean is an error that leaves the file untouched.
K3. Config view: seven rows (two switches, four sliders, the title) fit inside the section and above the input without overlaps at the four scales on 800×600; the switch and sliders sit inside their rows.
K4. Print Screen routing (pure): plain Print Screen down opens capture and its down and up are blocked when on; with a modifier held, or when off, it passes; other keys are unaffected.
K5. Platform (native, dedicated test windows, temporary folder only):
  - the full-resolution grab of a rectangle holding a test window shows that window;
  - an excluded test window is absent from a plain grab and present in a grab that lifts the exclusion, and the exclusion is restored afterwards;
  - PNG save then WIC load gives back the exact pixels and size; a second save with the same name adds a number;
  - the clipboard image (DIB) is built correctly (header and bottom-up rows), checked without touching the real clipboard.
K6. Native previews (synthetic frozen screen, reviewed by eye): picking with Region (a box and its size), Window (one outlined), Full screen, and the review page.
K7. Idle and unchanged: while Awl Capture is closed nothing of it runs (no layer, no timers, no extra redraws); workspace tests and fmt; app-search native 2/2; drawer native with idle 0/0; identity CPU 8/8 and GPU identical to `evidence/baselines/spring-gpu`.
K8. Release 0.4.0 per VERSIONING.md.

Owner-run:
1. Print Screen opens Awl Capture (and the Windows Snipping Tool does not open). Turning the switch off gives Print Screen back to Windows.
2. Region, Window and Full screen each give the right picture; Awl's frosted border shows in it, also with "Hide Awl from recordings" on.
3. The review page: Copy pastes into another app; Save as… saves a copy; the file is in Pictures › Screenshots.
4. Esc, close, Done and a click outside all close it, and Awl works normally afterwards (hover, panels, search).

## Result — 2026-12-03

All frozen gates pass.
- K1: `awl_core::capture` tests (8): bar and review layouts at 4 scales on 3 monitor sizes, region drag (new, each corner, move, backwards, clamps, 8×8 minimum), window pick, transitions.
- K2: `settings::capture_tests::print_screen_switch_round_trips_defaults_on_and_rejects_bad_values`.
- K3: `config_view_seven_rows_fit_without_overlap` (4 scales, 800×600). C5 and C6 from 0.3.0 updated for the added row only (row count; focus numbers +1); their checks are unchanged. New: `config_print_screen_switch_flips_and_reports_once`.
- K4: Print Screen routing tests in `awl_core::capture`.
- K5: native `grab_shows_windows_and_lifts_exclusion_once`: plain 1.000, excluded 0.000, lifted 1.000, exclusion restored. PNG round trip exact, unique names, DIB layout: pass (temporary folder; real clipboard untouched).
- K6: `capture_layer_review_exports` wrote 12 previews (1600×900 at 1.0, 1280×800 at 1.25; synthetic only), reviewed by eye: Region box with size tag, Window outline, Full screen, sliding bar, review page, "Copied" note. They look as designed.
- K7: workspace 346 passed, 0 failed; fmt clean; app-search native 2/2; drawer native (116 cases, idle 0/0); Performance repaint and export native tests pass. Identity CPU 8/8; GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8.
- K8: release 0.4.0 below.

Found outside the gates: `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` (ignored native test) fails with a light-grey pixel at (20,20). It fails the same way on the committed 0.3.0 code (checked in a temporary worktree), so it predates this slice. Not investigated.

Implementation notes:
- Memory while Awl Capture is open: the frozen screen plus the layer's two swap-chain buffers, about 3× one frame (≈ 25 MB at 1920×1080, ≈ 100 MB at 3840×2160). All of it is released on close. This is more than the "about 15 MB" said earlier.
- The PNG is encoded and saved on the main thread when Capture is pressed (a short pause on very large screens). Save as… runs on its own thread.
- The bar offers Screenshot only; Record comes in a later step.

Not tested automatically: Print Screen on the real desktop (and the Snipping Tool not opening), the layer over the real desktop, edge triggers while the layer is up, a scene rebuild while it is open, Copy into a real app.

Release 0.4.0: releases/Awl-Rust-Dev-0.4.0.exe, SHA-256 C5282A4BA9F3EE0EAD9650785D5014B2F5309F11ECAC1A33CB2502F1CB2EABD9.

## Step 2: recording — design (2026-12-03, written before any measurement)

Owner: "yes, continue with step 2" and "put both screenshot and record as 0.4.0, not separately". So 0.4.0 is rebuilt with recording and `releases/Awl-Rust-Dev-0.4.0.exe` is replaced (owner decision; recorded in DECISIONS.md).

The bar:
- It starts with a Screenshot / Record switch. Both modes use the same targets (Full screen, Window, Region) and the same picking.
- In Record mode the bar adds a quality button ("1080p ▾") and a microphone button (on or off), and the primary button reads Record.
- The quality list holds the standard heights 144p, 240p, 360p, 480p, 720p, 1080p, 1440p and 2160p up to the monitor's height, plus the monitor's own height when it is not one of them. The default is 1080p, or the monitor's height when that is smaller. Quality and microphone are saved in settings.json (`capture_quality`, `capture_microphone`; microphone default on).
- The bar shows labels when they fit, icons when they do not, and two rows when even icons do not fit.

Recording:
- Record (Full screen or Region) or a click on a window (Window) starts recording that area of the monitor. Window records the window's area as it was when clicked; if the window moves, the area stays.
- The video is MP4 (H.264; AAC sound from the default microphone when the mic button is on), saved while recording to Videos › Screen Recordings as "Awl Recording YYYY-MM-DD HHMMSS.mp4".
- Output size: the area at the chosen height with its aspect kept (never enlarged; even sizes; at most 4096 wide). Up to 30 frames a second, written only when the screen changes (variable frame rate).
- Built from Windows only: Windows Graphics Capture, Media Foundation and WASAPI, all features of the existing `windows` crate. No new dependency.
- Awl in the recording: when "Hide Awl from recordings" is on, frost snapshots stop and Awl's capture exclusion is lifted for the whole recording (the order Config's switch already uses), then restored when recording stops. While recording, the frost holds still, and Awl is also visible to other capture apps.
- If the microphone cannot be opened, recording goes on without sound and the review page says so.

The recording pill (top-left, inside the border):
- A second small temporary surface in the same overlay. Its area is added to the window region while recording, so it takes clicks. Everything else on the monitor works as usual.
- For the first 3 s it shows "Recording started" and the time and size so far ("0:02 · 0.3 MB"). Then it collapses to a round icon with a red dot.
- A click on the icon expands it: "Recording" or "Paused", the time and size, Pause or Resume, and Stop. It collapses 3 s after the pointer leaves it, or at once on a click on its body.
- The pill is in the recording (Awl is visible). The time and size update twice a second only while it is expanded. Collapsed, nothing ticks.
- Stop, or Print Screen again, ends the recording.

The review page after recording:
- The same page as for screenshots, titled "Recording": "W × H · MP4 · 0:42 · 12 MB · saved in Videos › Screen Recordings".
- The preview shows the first frame with a play sign; a click on it opens the video in the default player.
- Copy puts the file on the clipboard (for pasting into a folder, chat or mail). Save as… copies the MP4. Compressor and Converter are stubs, as for screenshots.

Privacy: as step 1. Logs hold outcomes, sizes and durations only. Tests never open the microphone: sound is tested with a generated tone. Tests record only a dedicated test window into a temporary folder.

## Step 2 acceptance gates (frozen before measuring)

R1. Core bar and picking (pure; scales 1, 1.25, 1.5, 2; monitors 800×600, 1920×1080, 2560×1440; both modes):
  - the bar, every button and the hint sit inside the monitor below the top border without overlaps, in whichever of labels, icons or two rows applies;
  - the open quality list sits inside the monitor below the bar without overlaps, with one row per quality;
  - the mode switch keeps the target and region; Record is enabled exactly when Capture would be; Record (Full screen or Region) and a click on a window (Window) start recording that area; the mic button flips; picking a quality closes the list; a click outside the open list closes it without drawing a region.
R2. Quality (pure): the list is ascending without duplicates, ends at the monitor height, and holds only standard heights below it. Default as above. Output size: even, never larger than the area, height equal to the quality when the area is taller, width at most 4096, aspect within 2 pixels.
R3. Pill (pure):
  - expanded and collapsed shapes sit inside the monitor, inside the top-left corner of the border, without overlaps;
  - it collapses 3 s after the start; a click expands it; it collapses 3 s after the pointer leaves; Pause and Resume flip; Stop stops;
  - it asks for ticks only while expanded; texts read "0:07 · 2.1 MB", and "1:02:03" past an hour.
R4. Frame conversion (pure): BGRA to NV12 at the output size. Solid colours give BT.709 limited-range Y, U and V within 1; the top of the image stays on top; downscaling averages the covered pixels.
R5. Settings: `capture_quality` and `capture_microphone` round-trip, defaults when missing, and a wrong type is an error that leaves the file untouched.
R6. Encoder (native, temporary folder, generated frames and tone):
  - the MP4 decodes back at the asked size;
  - its duration is within 0.1 s of the written time;
  - grey levels in its top and bottom halves come back within 10;
  - an audio stream is present (rate and channels as written) exactly when sound was written;
  - the file on disk grows while writing, before the end (the live size).
R7. Recording (native, dedicated test windows, temporary folder, no microphone):
  - recording a region over a test window that changes colour halfway gives a video whose early frames show the first colour and late frames the second (within 16);
  - a test window excluded from capture is in the recording when it is in the lift list, and is excluded again after stop;
  - Pause leaves the paused time out of the duration (within 0.3 s);
  - stopping ends every recording thread.
R8. Native previews (synthetic, reviewed by eye): Record-mode bar with labels, the open quality list, the icon and two-row bars, the pill (starting, collapsed, expanded, paused), and the recording review page.
R9. Idle and unchanged: no recording object, thread or surface exists unless recording; the step-1 gates K1 to K7 still pass (including drawer idle 0/0 and identity CPU 8/8, GPU identical to `evidence/baselines/spring-gpu`).
R10. Release 0.4.0 rebuilt per VERSIONING.md (same version, owner decision).

Owner-run (step 2):
5. Print Screen, then Record: Full screen, Window and Region each record the right area; the video plays; the file is in Videos › Screen Recordings.
6. The pill: "Recording started" for 3 s, then the icon; a click shows the time and size growing; Pause and Resume; Stop, or Print Screen, ends it.
7. Mic on: your voice is in the video; Mic off: no sound. Each quality gives the expected size.
8. Awl's frosted border is in the recording, also with "Hide Awl from recordings" on, and afterwards Awl is hidden from other recorders again.
9. The review page after recording: the preview opens the video; Copy, then paste into a folder; Save as… saves a copy.

## Step 2 result — 2026-12-03

All frozen step-2 gates pass.
- R1–R4: `awl_core::capture` tests `r1_bars_fit_in_every_tier_and_mode`, `r1_record_picking_mode_mic_quality_and_start`, `r2_quality_list_default_and_output_size`, `r3_pill_shapes_collapse_expand_pause_stop_and_ticks`, `r3_recording_review_meta_and_play`, `r4_nv12_colours_orientation_and_averaging` (14 core capture tests in all). Step-1 tests changed only where the API grew (the bar has 7 buttons; `Shot` has a `video` field); their checks are unchanged. One R3 failure during development (the expanded pill crossed the top-left quarter on 800×600 at 2×) was fixed by making the pill narrower on narrow screens; the check was not changed.
- R5: `capture_quality_and_microphone_round_trip_default_and_reject_bad_values`.
- R6 (native): with sound and without, the MP4 decodes at the asked size, 90 frames; grey 205.0 on top and 42.4 below (written 205 and 42); audio stream present only when sound was written; file size on disk while writing 115 KB → 355 KB before the end (400 KB final).
- R7 (native, test windows only): duration 1614 ms for 1.6 s of unpaused time (a pause was excluded); early frames 48, late frames 208 (written 48 and 208); the excluded test window was in the recording and excluded again after stop; recording threads 0 before and 0 after. The first run measured 2795 ms because the clock started before the encoder was ready (fix attempt 1 of 3: start the clock just before capture starts); after that it passed.
- R8: 39 previews (1600×900 at 1.0, 1280×800 at 1.25, 800×600 at 1.5; synthetic only), reviewed by eye: Record bar with labels, icons and two rows, the quality list, the pill starting, collapsed, expanded and paused, and the recording review page. The quality list was widened (it cut off "900p (screen)") before the final previews.
- R9: no recorder, thread or pill surface exists unless recording (R7 thread counts; pill layer created on start and closed on stop). Workspace 355 passed, 0 failed, 117 ignored; fmt clean. App-search native 2/2; drawer native 116 cases, idle 0/0; Performance repaint and export native tests pass; capture grab native passes. Identity CPU 8/8; GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8.
- R10: release 0.4.0 rebuilt below.

Known limits:
- The pill is in the recording, and the frost holds still while recording.
- While recording, Awl is visible to other capture apps too (the exclusion is lifted for the whole recording).
- Window recording keeps the window's area from the moment of the click.
- Sound is the microphone only, not system sound.
- If an overlay is rebuilt during a recording, it re-applies its capture exclusion (rare; Awl may then vanish from the rest of that recording).

Not tested automatically: the real microphone, recording the real desktop, Print Screen stopping a real recording, playing in the default player, Copy file into Explorer, the pill on the real desktop.

Release 0.4.0 (replaces the step-1 build): releases/Awl-Rust-Dev-0.4.0.exe, SHA-256 2D3815F0D5B39B0FF643E1DD229C87891ED2FCF570FE7D52D4C9762732308E52.
