# Wallpaper switching backend

No picker/menu is added. The future picker calls
`apps/awl/src/wallpaper_switch.rs::request(installed_path, monitor_index)`.
Workshop links must first resolve to installed project/media files.



## Reveal visibility / smoothness repair

The cover is now raised above replacement wallpaper children on each necessary
update and reattached/recreated if Wallpaper Engine changes the desktop host.
No-op ordering calls are skipped to avoid a flood of native reorder events.
The helper logs wallpaper_cover visible=... front=... before starting the reveal;
it aborts instead of claiming success if that check fails.

Awl's preparation hold starts before replay/capture and keeps all border edges
revealed through the managed transition, then returns to normal auto-hide. The
crash-expiry preparation bound is now 20 seconds (previously six), to cover capture
and replay warm-up. Normal error paths still cancel immediately.

The cover mask uses conservative scanline spans and computes the exact distance
only near the rounded edge. A regression verifies byte-identical output to the
original per-pixel mask. At 1600x900, the synthetic release benchmark measured
median 4,260 us / maximum 20,523 us across 30 frames. This excludes the OS layered
window upload and is not a certified owner frame-rate measurement.

GPU control labels now cache old/new textures and blend them in the same pixel
shader as the border. Progress updates do not rebuild those labels. CPU fallback
retains the clipped drawing path. The active GPU transition temporarily adds one
label texture per strip; settled reserves are unchanged. Scene byte accounting
includes these active planes and the normal scene update releases them at settle.
Native hidden-scene tests verify texture reuse and old-plane release.

For the owner test, begin from a visibly different wallpaper before requesting
Anime Sea. Switching Sea to itself can hide the visual difference even if a mask
runs correctly. The actual Wallpaper Engine composition/order is still an owner
check; child-order and synthetic render tests alone do not certify what appeared
on the desktop.
## Exact frame first, restart fallback

Owner decision: preserve the exact current live frame whenever capturable; if
that is unavailable, allow an animation restart. The backend tries the existing
wallpaper-only GPU/GDI capture first. On failure it resolves the CURRENT wallpaper
from Wallpaper Engine config and opens a uniquely named, offscreen playInWindow
copy. It captures that rendered copy (not preview.gif), then closes the temporary
window before dispatching the actual desktop switch to the requested target.
The log reports continuity=exact_live_frame or continuity=animation_restart.

The desktop's old wallpaper is not deliberately restarted. The fallback starts
a temporary copy; its captured pose/time can differ from the original live frame.
Animated/video/audio content can restart in that copy, and audio may be audible
briefly during preparation. Additional rendering is transient. The picker remains
deferred. Application-type wallpapers are not replayed.

Replay setup/frames have bounded waits. Cleanup commands target only the unique
replay window name, never a monitor or all wallpapers. Its top-level window is
bound to a hidden helper owner after capture, so native owner teardown removes it during final cleanup. A forced crash during the earlier warm-up can still leave an offscreen replay window; the unique name is logged for cleanup.
The synthetic native lifetime test passed. No desktop/app capture fallback is used.
If replay is absent, black or still uncapturable, the backend aborts without
sending the desktop switch command; it does not substitute a preview thumbnail.
Actual Wallpaper Engine popup capture remains to be tested in the owner session;
this environment previously denied the Windows capture API. Offscreen rendering,
focus behavior and project-specific audio/load timing remain owner checks.
## Current replay fallback build

These commands are for **Command Prompt (cmd.exe)**, matching the owner's terminal.
Close the old Rust Awl with Ctrl+Alt+Shift+Q. Wallpaper Engine must already run.
```bat
start "" ".\target\wallpaper-reveal-smooth-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/wallpaper-reveal-smooth-owner.log
```
Then request the installed wallpaper supplied by the owner:
```bat
start "" /wait ".\target\wallpaper-reveal-smooth-build\release\Awl-Rust-Dev.exe" --switch-wallpaper "C:\Program Files (x86)\Steam\steamapps\workshop\content\431960\3554319148\project.json" --monitor 0 --log target/wallpaper-switch-owner.log
echo Exit code: %ERRORLEVEL%
type target\wallpaper-switch-owner.log
```
A successful preparation logs capture=windows-graphics-capture or capture=gdi.
Errors now distinguish no wallpaper-owned window, incomplete monitor coverage,
GPU capture API errors, and GDI without rendered pixels. Initial capture failure
happens before any Wallpaper Engine switch command.

## Behavior

The helper preserves a full-resolution old wallpaper frame in a transient,
click-through desktop child below apps/Awl. It loads the requested wallpaper via
Wallpaper Engine's openWallpaper command. After selected-project confirmation,
a matching render-window check and at least 500 ms loading time, it reveals the
new live wallpaper from center in a random rounded triangle, square, pentagon
or hexagon over 1.2 seconds. Awl follows the same shape, native clock and soft
edge. The old wallpaper stays frozen while the new wallpaper remains live.
One explicit switch runs at a time. No automatic interception of selections in
Wallpaper Engine's own browser; those retain the perimeter color wipe.

There is no public renderer-ready callback in this backend. Config/window checks
plus loading delay are a heuristic: unusually slow scene loading needs owner
verification. The earlier readiness probe depended on GDI pixels and would
incorrectly time out for a GPU wallpaper even after successful GPU initial capture.

## Capture implementation and limits

Windows Graphics Capture is preferred, with a bounded one-frame session and D3D11
readback. It targets a verified wallpaper-owned render window. If that HWND cannot
be captured directly, it may capture its WorkerW/Progman host only when every
visible descendant belongs to an allowed wallpaper process. A host with Explorer
icons, app windows or an Awl transition cover is rejected. There is no monitor or
composed-desktop capture fallback. GDI remains a fallback; its destination size is
now the requested width/height rather than the old hardcoded 128x128 thumbnail.

Captures stay in RAM, with a 16,777,216-pixel source/output limit and finite timeouts.
The transient cover keeps two full BGRA frames: roughly 15.8 MiB at 1920x1080 or
63.3 MiB at 3840x2160, plus compositor storage. GPU capture temporarily adds its
frame-pool/readback textures; those are closed before cover animation starts.
No idle capture polling, registry changes, injection, or wallpaper/desktop files.
Some desktop host layouts or access restrictions may still prevent capture.

Failure before dispatch leaves the wallpaper unchanged. Timeout after Wallpaper
Engine accepted a load can leave the new wallpaper selected; the temporary cover
is removed, Awl cancels/restores its transition and requests a palette resample.
Helper exit/crash destroys its native windows; an in-process preparation hold
expires after six seconds.

## Validation

Receipts: target/capture-fix-{check,gdi-tests,gpu-tests,native-manifest,workspace,
release}.log. Native synthetic GDI regression checks pixels beyond 128x128.
GPU readback checks crop offsets and padded row pitch using a synthetic texture.
Window-capture tests target only an own synthetic window; no desktop or wallpaper
pixels are saved. Access/capability denial in a sandbox is not an owner capture pass.
Native layered-child fixtures still require Awl's Windows-aware manifest, as
recorded in prior reveal-native-manifest receipts.

API references:
- https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow
- https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.direct3d11captureframepool

## Owner request 2026-12-02 — dim overlay, centre shape for every switch; gates frozen before code

Owner request:
- When a new wallpaper is picked, the whole screen gets a mostly transparent dark overlay, not just the border.
- A rounded triangle, square or pentagon starts at the exact centre and grows until it covers the screen. The new wallpaper shows inside it.
- The same overlay decides when each part of the border changes colour.

Owner decisions (2026-12-02):
- All four switch directions get it: local → local, Engine → local, local → Engine and Engine → Engine.
- The helper draws local images itself during the animation and sets the real Windows wallpaper underneath once the shape covers the screen.
- The shape grows from the screen centre (unchanged).

Design:
- **Dim.** The frozen old frame is shown darkened by DIM = 0.25. The darkening fades in over 0.15 s as soon as the cover appears, during preparation. Inside the shape the new wallpaper is shown undimmed. The dim lives in the transient desktop cover, below apps and Awl.
- **Shapes.** Shapes are rounded triangles, squares and pentagons only (3–5 sides; hexagons are dropped). The centre, the 0.9 s timeline, the border following the shape (shared timeline and mask) and the soft edge are unchanged.
- **Old frame.**
  - Engine showing: the existing exact capture or replay.
  - Still Windows wallpaper: rendered at full resolution from the current wallpaper file with the user's fit mode and background colour, all six positions. These are read-only, as already done for the frost blur.
- **Target.**
  - Engine target: live under the cover (existing).
  - Local target (`--switch-wallpaper <image> --local`): decoded with the same fit mode and drawn inside the shape by the cover. Once the cover shows the full new image, the Windows wallpaper is set, then Engine's wallpaper on that monitor is closed (if any). After a bounded settle of 0.6 s the cover is removed.
- **Cover host.** For a still wallpaper the cover is a child of the window that holds the desktop icons, placed just below them. A missing Engine window no longer aborts a reveal that has already started.
- **Fallbacks.** If a cover cannot be prepared, the switch happens without a reveal, as before:
  - local target: set the Windows wallpaper, then close Engine's;
  - Engine target: a plain switch.
- **Border palette.** While Engine runs but has no wallpaper on a monitor, the palette now comes from the Windows wallpaper instead of "source-unavailable". So the border can match local wallpapers, and the shape's colours are not undone afterwards.
- **Picker backend.** The picker's local switch runs the helper. If the helper fails, it falls back to the direct set.

Gates (all must PASS):
1. Shapes: from_seed produces only 3–5 sides, and all three occur. Coverage stays monotonic and full at the end (existing test, now 3–5).
2. Dim: dim(0) = 0, dim(≥0.15 s) = DIM, monotonic in between.
3. Cover raster (synthetic buffers):
   - With dim 0 and no new image, the output is byte-identical to before (existing test unchanged).
   - With dim, pixels outside the shape are old × (1 − DIM), opaque.
   - With a new image, pixels deep inside the shape equal the new image exactly. At progress 1 the frame equals the new image. Edge pixels lie between dimmed-old and new.
   - Without a new image, the inside is transparent (a hole).
4. Still frame: a pure layout test for Fill, Fit, Stretch, Center, Tile and Span. It checks the background colour outside the image, the image corners and the crop on synthetic images. Transparent pixels composite over the background.
5. Plan: an exact frame or an Engine selection keeps Reveal or Replay. A still frame gives Still. Nothing available gives Plain.
6. Palette source: Engine running with a selection on the monitor → Engine; running without one → Windows wallpaper.
7. Native synthetic preview: four cover frames (dimmed start, 0.3, 0.7, end) from synthetic gradients, reviewed by eye. Raster timing at 1600×900 with dim and a new image is reported (not gated).
8. Unchanged gates:
   - workspace tests and fmt;
   - app-search native 2/2;
   - identity CPU 8/8 and GPU 8/8;
   - a fresh release.

Owner-run: all four switch directions from the picker. The screen dims, the shape grows from the centre with the new wallpaper inside, the border recolours as the shape reaches it, and there is no jump at the end.

### Result: 2026-12-02

1. Shapes: PASS.
   - `seeds_give_only_triangles_squares_and_pentagons` (512 seeds; all three occur).
   - `all_shapes_grow_monotonically_and_cover_every_corner`, now over 3–5 sides.
2. Dim: PASS. `dim_fades_in_to_the_overlay_strength`.
3. Cover raster: PASS.
   - `scanline_raster_is_byte_identical_to_the_full_distance_mask` is unchanged (dim 0, no new image).
   - `dimmed_old_and_still_new_frames_blend_through_the_shape`: dimmed old outside, the exact new image inside, edges in between, each pixel only moving towards the new image, the new image at the end, and a hole without one.
4. Still frame: PASS. `visible_part_matches_every_position` covers Fill, Fit, Stretch, Center and Span; `frames_paint_background_image_and_tiles` covers the background, transparency over the background, and tiles with a negative origin.
5. Plan: PASS. `continuity_plan_uses_the_still_wallpaper_before_a_plain_switch`.
6. Palette source: PASS. `palette_comes_from_the_windows_wallpaper_when_engine_shows_nothing`.
7. Native synthetic preview: PASS.
   - Six frames in target/overlay-review were reviewed by eye: before, dimmed, 0.3, 0.7, end, and the Engine hole at 0.5. Generated gradients only.
   - Raster timing at 1600×900 with a new image: median 4,810 µs, max 18,808 µs over 30 frames (reported, not gated).
8. Unchanged gates: PASS.
   - Workspace 295 passed, 0 failed, 103 ignored; fmt is clean.
   - App-search native 2/2.
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Changed an existing test: the manifest-only native test `synthetic_cover_fades_hole_and_releases_window` now expects the dimmed old frame at progress 0. This is the intended behaviour change; the test was not run here because it needs the production manifest.

Not tested (owner-run):
- Real switches in all four directions.
- Whether the cover shows above a still wallpaper on this Windows build (it is hosted with the desktop icons).
- That the end of a local switch has no visible jump. The 0.6 s settle is a bounded guess at the shell's own wallpaper fade.

Memory: a local switch keeps a third full frame (the new image) while it runs, about 8 MiB more at 1920×1080 or 33 MiB more at 3840×2160.

Release: target/overlay-reveal-release/release/Awl-Rust-Dev.exe, SHA-256 2AE72E99E231298A00FE48F4C23255F50CF962914109F6CE777A350644BFF70C.

## Bug 2026-12-02: no animation, permanent green border; gates frozen before code

Owner report:
- The new switch animation never plays, and switching takes about 1.5 s.
- The border has a permanent green tint, even on an almost white wallpaper.

Evidence:
- Every helper log since the overlay release reads `wallpaper_frame unavailable=Class not registered (0x80040154) fallback=plain_switch` (local=true).
- The main log shows the same palette after every switch, `source=windows-wallpaper` with `main [29, 74, 67]` (a green), whatever was picked.

Diagnosis: two readers create the Windows wallpaper service in-process only (CLSCTX_INPROC_SERVER), but it is registered out-of-process; setting a wallpaper already uses CLSCTX_LOCAL_SERVER.
- `wallpaper_still::current` fails, so the helper can never render the old still wallpaper and always switches plainly. No animation plays.
- `wallpaper::desktop_path` fails, so the palette falls back to the legacy SPI_GETDESKWALLPAPER path. Per-monitor wallpapers set by the picker do not update it, so the palette always comes from the same old (green) image.

Fix (attempt 1 for both bugs): create the service with CLSCTX_LOCAL_SERVER in both readers (the same as the setter).

Lag (part of the same request):
- Before the fix, the 1.5 s was the plain path: a synchronous shell set plus Engine's close command, with nothing on screen until both finished.
- With the reveal working, the screen responds once the cover appears. The helper also decodes the old and new frames in parallel, and logs `ms=` timings for prepare, reveal start and completion so the owner's run shows where time goes.

Gates (all must PASS):
1. Reproduction (written first, fails before the fix; native, read-only, prints no paths or pixels):
   - `wallpaper_still::current(primary monitor)` succeeds.
   - `wallpaper::static_path(primary monitor, no fallback)` finds a file.
2. All gates of the overlay slice still pass.
3. Unchanged gates:
   - workspace tests and fmt;
   - app-search native 2/2;
   - identity CPU 8/8 and GPU 8/8;
   - a fresh release.

Owner-run:
- The animation plays when switching between local wallpapers.
- The border colours follow the actual wallpaper (white → light, not green).
- The helper logs `continuity=windows-still-wallpaper` with `ms=` timings.

### Bug result: 2026-12-02

1. The reproduction `windows_wallpaper_service_is_readable` (native, read-only, nothing printed) failed before the fix with `HRESULT(0x80040154)` and passes after it.
2. The overlay-slice tests still pass.
3. Unchanged gates:
   - Workspace 295 passed, 0 failed, 104 ignored; fmt is clean.
   - App-search native 2/2.
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Fix attempts used: 1 for both bugs (one root cause). Lag work: the new image decodes on its own thread, and the dim starts while it finishes; logs carry `cover_shown`, `prepared`, `reveal_start` and `complete` with `ms=`.

Side effect: the frost blur's still-wallpaper reader uses the same function, so it now reads the per-monitor wallpaper instead of failing. The identity fixtures are unchanged.

Not tested (owner-run): the real animation, border colours and timing.

Release: target/overlay-fix-release/release/Awl-Rust-Dev.exe, SHA-256 E45D92A521500EE18A68D19AB0D9C489E0D66B9134F63A8A6B30DE1BF35E38F2.

## Bug slice: cover invisible over a still wallpaper — 2026-12-02 (gates frozen before measuring)

Owner report: the border follows the growing shape, but the screen shows no dim and no new wallpaper inside the shape; the wallpaper changes all at once at the end.

Evidence (read-only):
- The helper log says the cover was shown, `visible=true front=true`, with about 75 frames drawn and `continuity=windows-still-wallpaper`. So the cover exists but is not composed on screen.
- Desktop tree on this build (26300): Progman (ex `0x200080`, WS_EX_NOREDIRECTIONBITMAP) holds SHELLDLL_DefView (full screen, layered) and, below it, a visible full-screen WorkerW. The still cover was a Progman child placed just below DefView.
- Wallpaper Engine windows live in that WorkerW, and the Engine-hosted cover (a child of that WorkerW, at the top) is the path that has been seen working.

Hypothesis: Progman has no redirection surface, so a layered child of Progman is never composed. Fix: host a still cover in Progman's visible WorkerW child, at the top of its children (still below the icons, which belong to DefView). Keep Progman / the icon host only as the fallback when no such WorkerW exists (older layouts).

Gates (all must PASS):
1. Reproduction (written first, must fail before the fix; native, read-only, prints only class names and booleans):
   - on a desktop where Progman has a visible WorkerW child, the still-cover host is that WorkerW;
   - the host is not a window with WS_EX_NOREDIRECTIONBITMAP.
2. Unit tests of the overlay and the earlier bug slice still pass.
3. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU 8/8; a fresh release.

Owner-run: the dim and the new wallpaper show inside the growing shape for local → local and Engine → local; the icons stay above the cover.

### Cover host result: 2026-12-02

1. Reproduction `wallpaper_switch::tests::still_cover_host_is_the_composed_wallpaper_layer` (native, read-only, ignored):
   - before the fix it FAILED: `progman_layer=true host=Progman no_redirection=true`;
   - after the fix it PASSES: `progman_layer=true host=WorkerW no_redirection=false`.
2. Overlay and earlier bug-slice unit tests pass.
3. Unchanged gates: workspace 295 passed, 0 failed, 105 ignored; fmt is clean; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Fix attempts used: 1 of 3. Still covers are now children of Progman's visible WorkerW child, at the top of its children; the icons (DefView) stay above. Older layouts keep the previous host.

Not tested (owner-run): that the dim and new wallpaper are actually visible inside the shape. The host test shows the cover now sits in the layer where Engine covers were seen; it does not prove composition on screen.

Release: target/overlay-host-release/release/Awl-Rust-Dev.exe, SHA-256 8BBA69CCE144F9A10FF2DD9A20B2DADB251AC191B74F634BBEBF38D4ACB85A3D.

## Bug slice attempt 2: one top-level overlay above the desktop — 2026-12-02 (gates frozen before measuring)

Owner report after attempt 1: same issue. The owner's run used the new build (overlay-host-release, started 15:06). Its helper logs at 15:07 again say `visible=true front=true` with 67–75 frames drawn, so attempt 1 failed. On this build, no child window inside the desktop host is composed on screen.

Owner direction: one full-screen overlay image, edited live (dim, new wallpaper inside the shape), removed at the end to reveal the real wallpaper underneath.

Fix (attempt 2 of 3): the helper's cover becomes a top-level layered window covering the monitor, placed directly above the desktop windows (Progman / WorkerW) and below every application window. It is not a child of any desktop window. It is still transient and owned by the helper process, as before. Awl's own overlay HWND and app windows stay above it. Consequence: the desktop icons are under the cover for the length of the switch (about 1–2 s).

Gates (all must PASS):
1. Reproduction (written first, must fail before the fix; native, synthetic gradient only, prints only class names and booleans): a still cover on the primary monitor is a top-level window (its parent is the desktop window), visible, and the first visible top-level window below it is Progman or a WorkerW.
2. Attempt-1 host test and the overlay unit tests still pass.
3. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU 8/8; a fresh release.

Owner-run: the dim and the new wallpaper fill the growing shape (local → local, Engine → local, and towards Engine); app windows are not covered; nothing is left behind afterwards.

### Attempt 2 result: 2026-12-02

1. Reproduction `still_cover_is_a_top_level_layer_just_above_the_desktop` (native, synthetic gradient, ignored):
   - before the fix it FAILED: the cover could not be created in the test process (a layered desktop child);
   - after the fix it PASSES: `top_level=true visible=true below=Progman`.
2. The attempt-1 host test passes (`host=WorkerW`). The overlay unit tests pass. The manifest-only `synthetic_cover_fades_hole_and_releases_window` now runs and passes in the test process too.
3. Unchanged gates: workspace 295 passed, 0 failed, 105 ignored; fmt is clean; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Removed test: `native_cover_stays_above_a_replacement_wallpaper_child` checked the cover's order among the desktop host's children. The cover is no longer a child, so the test no longer applies. Its purpose (the cover stays above a new wallpaper window) is now covered by `above_desktop`, re-checked on every frame.

Fix attempts used: 2 of 3. Not tested (owner-run): that the overlay is visible on screen during a real switch, and that it never covers app windows.

Release: target/overlay-layer-release/release/Awl-Rust-Dev.exe, SHA-256 906C8A0C23DBF52E14CAE293701A1C421B3AC085CE48818D3F5CC17BDBBED10A.

## Bug slice: shifted reveal image and grey border during a local switch — 2026-12-02 (gates frozen before measuring)

Owner report (attempt-2 build; the overlay now shows):
1. When the animation ends, the real wallpaper appears lower than the image the animation showed.
2. White → black: during the reveal the border only turns slightly grey, then snaps dark when the animation ends.

Evidence (read-only):
- No display scaling: 96 DPI, 1600×900 both DPI-aware and unaware. Not a DPI problem.
- 6 of the 11 local library images are JPEGs with EXIF orientation 8 (rotate 90°), stored as portrait 736×(1308–1693). Windows shows them rotated. `wallpaper_still::frame` and `decode` read the raw pixels and ignore EXIF orientation, so the overlay (and the frost blur) draws those images sideways and zoomed.
- Awl's log shows the helper's target palette is applied at reveal start. The border is frosted glass: its tint is mixed over the blurred wallpaper backdrop. During the reveal that backdrop is still the old (white) wallpaper, and it changes only after the real wallpaper is set. So a dark tint over a white blur reads grey, and then it snaps.

Fixes:
- A (orientation): apply the EXIF orientation (values 2–8) in `frame` and `decode` before any fit-mode geometry, so the overlay, the blur and Windows agree.
- B (backdrop): when a local switch starts, Awl blurs the target image as a second frost backdrop for that monitor. The border shader mixes old → new backdrop with the same shape coverage it already uses for the tint. When the reveal ends, the new backdrop becomes the current one until the normal refresh replaces it.

Gates (all must PASS):
1. Reproduction A (native, a generated JPEG with EXIF orientation 8, written to target/; no personal images): `frame` with Stretch puts the image's right half at the top; `decode` reports the rotated size. Must fail before the fix.
2. Reproduction B (native GPU, generated textures only): with an old white backdrop, a new black backdrop and the shape wipe at progress 1, a border pixel with no tint is dark (every channel < 60). At progress 0 it stays light (every channel > 190). Must fail before the fix.
3. Without a second backdrop, the identity gates stay byte-identical: CPU 8/8, GPU 8/8, pre-blur CPU 8/8.
4. Unchanged gates: workspace tests and fmt; app-search native 2/2; a fresh release.

At most three attempts per bug. Not addressed in this slice: smoothness (frame times are reported, not gated); picker thumbnails of EXIF-rotated images.

Owner-run: switching to a rotated photo shows no jump at the end; white → black darkens the border progressively with the shape, with no snap.

### Result: shifted image and grey border — 2026-12-02

1. Reproduction A `wallpaper_still::tests::exif_orientation_is_applied_like_windows` (native, generated JPEG):
   - before the fix it FAILED: top and bottom had the same colour, so the image was not rotated;
   - after the fix it PASSES: `top=[254, 0, 0] bottom=[0, 0, 254]` (BGR), and `decode` reports 32×64.
   - Pure mapping test `exif_orientations_match_the_tiff_definitions` covers all 8 values.
2. Reproduction B `wallpaper_blur_tests::reveal_shape_switches_the_frost_backdrop` (native GPU, generated textures):
   - before the fix (no-op stub) it FAILED: `after=[255, 255, 255, 255]`;
   - after the fix it PASSES: `before=[255, 255, 255, 255] after=[0, 0, 0, 255]`.
3. Identity: CPU 8/8, GPU 8/8, pre-blur CPU 8/8, no baseline changes.
4. Unchanged gates: workspace 296 passed, 0 failed, 107 ignored; fmt is clean; app-search native 2/2; attempt-2 overlay tests 2/2.

Fix attempts used: 1 for each bug.

Implementation:
- A: `frame` and `decode` turn and flip the image by its EXIF orientation (rotation then flip, as two WIC steps) before any fit-mode geometry.
- B: Awl remembers the local image a switch helper was started for. At reveal start the blur worker blurs it (current fit mode). The border shader mixes old → new backdrop by the shape coverage. At the end the target becomes the current backdrop, so nothing snaps back. Engine targets are unchanged (no second backdrop).

Not tested (owner-run): real switches, including the rotated photos. Smoothness was not changed: the owner's attempt-2 logs show 67–75 frames per 900 ms with a slowest frame of 15–23 ms.

Release: target/overlay-frost-release/release/Awl-Rust-Dev.exe, SHA-256 FA94AF4BBA6AD1FC74FF0839D70B6CD1A0AAEC64852FC5BEF714B72C5D41DC4D.

## Bug slice: switches that seem not to apply; faster switch — 2026-12-02 (gates frozen before measuring)

Owner report: the design works, but sometimes a switch does not update and has to be repeated. The owner also asks for a faster switch.

Evidence (read-only):
- Helper logs since the overlay-frost build: most switches show the cover within about 0.6 s. Several wait 4–16 s before `cover_shown`, or 5–24 s between `cover_shown` and `prepared`. Nothing is lost (the queue runs one switch at a time, latest wins), but the switch looks dead and the owner retries.
- Native read-only timing (`wallpaper_service_timing`): the wallpaper service answers in about 2 ms, but `wallpaper_still::frame` of the current (EXIF-rotated) wallpaper takes 12–16 s. Cause: the WIC flip/rotate step added in the previous slice sits directly on the JPEG decoder, which decodes the image again for each strip of rotated pixels. Regression introduced by the previous slice.

Fix: when the orientation is not 1, decode the frame once into memory, then rotate and flip it in memory.

Speed (owner request; a design change, not a bug fix): the reveal duration goes from 900 ms to 600 ms. The dim fade (0.15 s) and the post-reveal settle are unchanged.

Gates (all must PASS):
1. Reproduction (written first, must fail before the fix; native, generated 3000×2000 JPEGs only): `frame` of the orientation-8 copy at 1600×900 Fill takes at most 2× the time of the orientation-1 copy plus 200 ms.
2. Orientation reproduction A and the mapping test still pass.
3. The reveal event carries `duration_ms` 600 (unit test).
4. Unchanged gates: workspace tests and fmt; reproduction B; attempt-2 overlay tests; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8; a fresh release.

Owner-run: repeated quick switches, including the rotated photos, each start animating within about a second; the reveal is visibly quicker.

### Result: missed switches and faster switch — 2026-12-02

1. Reproduction `rotated_frame_is_not_much_slower_than_unrotated` (native, generated 3000×2000 JPEGs):
   - before the fix it FAILED: `plain_ms=52.9 rotated_ms=12589.0`;
   - after the fix it PASSES: `plain_ms=39.5 rotated_ms=77.2`.
   - Read-only timing of the owner's current (rotated) wallpaper: `frame` went from 12–16 s to 62–93 ms. The service call stays about 2 ms.
2. Orientation reproduction A and the mapping test pass.
3. `reveal_runs_for_600_ms` passes; the helper's event and log use `DURATION_MS`.
4. Unchanged gates: workspace 297 passed, 0 failed, 109 ignored; fmt is clean; reproduction B passes; attempt-2 overlay tests 2/2; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Fix attempts used: 1. Not tested (owner-run): real repeated switching, and the feel of the 600 ms reveal.

Release: target/switch-speed-release/release/Awl-Rust-Dev.exe, SHA-256 DC5F8057303057D781F54682DA0D5F5C24C2CDAA0053322227572C628F235832.
