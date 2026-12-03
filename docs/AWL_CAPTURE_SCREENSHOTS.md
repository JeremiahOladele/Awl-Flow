# 0.4.0: Awl Capture, step 1 (screenshots and review page) — 2026-12-03

Owner request: a full snipping tool and screen recorder that keeps Awl's frosted look, opened by Print Screen, with a review page afterwards. Mockup accepted ("pretty much right"), plus the live-size report and the review page. Owner: "Yes, screenshots first". Owner decision (2026-12-03): while picking, Awl uses a **temporary full-screen layer in its existing window** (no second window).

Recording, the recording pill, the live size and the microphone are later steps and are not in this slice.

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
