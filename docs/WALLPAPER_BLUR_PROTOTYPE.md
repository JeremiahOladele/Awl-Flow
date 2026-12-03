> Legacy-gate correction, 2026-11-27: the original mismatch came from an omitted
> frozen windows.json input in the comparison invocation. The authorized bounded
> investigation now passes all 8 CPU and 8 GPU comparisons with complete inputs,
> including a fresh compiled-disabled build. Baselines/thresholds unchanged.
> See LEGACY_BLUR_INVESTIGATION.md. Historical stop results below are preserved.
> Owner's source/fade/mode/stronger-blur amendments are still a separate next stage.
# Wallpaper-only blur prototype — frozen acceptance

2026-11-27. Host-backdrop approach stopped after owner-visible blur failure.
No new Windows crate features. Existing production: Win32_UI_Shell,
Win32_Graphics_Imaging, Win32_Graphics_Direct2D, Win32_Graphics_Direct2D_Common,
Win32_Graphics_Direct3D11, Win32_Graphics_Dxgi and Common, COM and Foundation.

Read only IDesktopWallpaper per monitor: GetWallpaper, GetPosition,
GetMonitorRECT and GetBackgroundColor. Refresh on wallpaper settings messages,
surface open, and manual refresh, no polling. WIC decode/downscale on worker;
Gaussian blur via documented D2D effect on worker, never on render thread.
Bound stored blurred RGBA texture to <=1 MiB per monitor; no CPU image readback.
Existing strip field shader samples the texture with desktop-correct placement
(fill, fit, stretch, tile, center, span), then saturation/grain/tint. No capture,
new compositor or other-window contents. Default tint 90%; feature optional.

Gates (unchangeable):
- Feature off: eight legacy outputs byte-identical.
- Static idle: zero presents/commits.
- Memory: report actual blurred texture allocation at 1920x1080 and 3840x2160,
  100/125/150% DPI, including relevant buffers and worker peak if measurable.
- One accepted wallpaper completion causes one redraw; blur off render thread.
- Device-loss: 20/20 recoveries recreate texture.
- Generated gradient/pattern fixture only; privacy-review every evidence image.
- Synthetic previews at tint 90/70/50/30%, multiple radii.
- Workspace tests, format; fresh offline release in NEW target directory and run
  command. Git read-only: changed files and suggested commit, stop/report.

Limits: video/Wallpaper Engine use underlying Windows still image, not animation.
Slideshow depends on settings-change notification. Transparent/unsupported/odd
images fall back to current tint. Solid-color wallpaper uses background color.

## Result: STOPPED at legacy gate — not accepted

The wallpaper-only prototype was implemented with no new Windows crate features
or dependencies. Former host-backdrop Composition features and windows-core remain
dev-only. Default config/awl.toml leaves wallpaper blur disabled. The separate
config/wallpaper-blur-prototype.toml opts in, with 90% tint unchanged.

The new code reads Windows' still-wallpaper descriptor per monitor, decodes with
WIC, places it once in a bounded monitor-sized GPU target, and applies the native
D2D Gaussian effect on an event-driven worker. It shares the finished D3D11 texture
with the UI device using documented shared-resource/keyed-mutex APIs. The existing
field shader samples normalized monitor UVs, adds saturation/static grain and
composites tint. This adds no HWND or composition layer. Image preparation has no
GPU readback; diagnostic synthetic exports use the existing export readback only.

Refresh: settings-change notification, opening shell surfaces, and triple-click
manual refresh. Source path/metadata/placement signatures suppress unchanged work;
latest-generation publication rejects superseded results. Manual refresh and
renderer recovery force worker recreation. There is no polling loop. Moving a
section only changes existing field coverage; no added blur or contour extraction.

| Gate | Result |
| --- | --- |
| Workspace | PASS: 165 passed, 63 ignored |
| Format | PASS |
| Generated WIC/GPU preparation and import | PASS; preparation on worker; center alpha 0 |
| Placement/fallback | PASS: center, tile, stretch, fit, fill, span; generated letterbox samples; transparent bundled image rejected |
| Accepted texture change | PASS: 1 redraw, 4 strip presents, 1 commit, 0 scene rebuilds |
| Marked static native idle | PASS: 10 seconds, 0 presents, 0 commits |
| Injected device loss | PASS: 20/20, fresh renderer and worker texture each time |
| Synthetic previews | PASS: 16 generated-pattern exports, privacy-reviewed |
| Legacy disabled feature | FAIL: bottom-pushed-120; stopped after first mismatch |
| Fresh offline release | BUILT in NEW target/wallpaper-still-blur-build; NOT accepted due legacy failure |

The marked idle result is a dedicated static native scene, with no clock or other
live shell sources. It is not a 300-second full-shell trace. Recovery testing uses
the existing injected-device-loss mechanism, not physical GPU removal. Real monitor
refresh delivery and owner desktop appearance are not certified by these fixtures.

### Failed comparison (no workaround or threshold change)

Baseline: target/hover-final-legacy-eight/bottom-pushed-120.bgra.
Actual: target/wallpaper-blur-legacy-eight/bottom-pushed-120.bgra.
Both are 1200x675 BGRA, 3,240,000 bytes. Feature off; CPU export.
Baseline SHA256: 5465F144C4CC8610EA5D1F01C0CBAE4B9AC8344CD6C803DF143CB8E6D4DA4BDF
Actual SHA256: 206DEE49B70FBB9C98A1CABBE823811F89CD16BDCE2A060B214078C0D53EFF51

bottom-attached-96 passed byte identity; bottom-pushed-120 failed. Six remaining
legacy cases were NOT RUN. An additional before/after disabled-GPU comparison
passed bottom-attached-96; the other seven GPU comparisons were NOT RUN. Cause is
unconfirmed; no additional diagnosis/reruns or implementation fixes followed the
failed gate. Do not infer that this slice introduced the mismatch without an
owner-authorized investigation. The PNG baseline/current pair was converted for
owner inspection only, privacy-reviewed, and does not override the failed gate.

Receipt: target/wallpaper-blur-legacy-eight/receipt.json.
Images: target/wallpaper-blur-legacy-eight/{baseline,actual}-bottom-pushed-120.png.

### Texture memory

Values are actual resource dimensions and BGRA8 texel payload, per monitor. The UI
opens the same shared allocation; no duplicate uploaded image or CPU copy is kept.

| Physical resolution | DPI | Stored texture | Stored GPU bytes | Retained CPU bytes | Extra import-copy bytes |
| --- | --- | --- | --- | --- | --- |
| 1920x1080 | 100% / 96 | 512x288 | 589,824 | 0 | 0 |
| 1920x1080 | 125% / 120 | 512x288 | 589,824 | 0 | 0 |
| 1920x1080 | 150% / 144 | 512x288 | 589,824 | 0 | 0 |
| 3840x2160 | 100% / 96 | 512x288 | 589,824 | 0 | 0 |
| 3840x2160 | 125% / 120 | 512x288 | 589,824 | 0 | 0 |
| 3840x2160 | 150% / 144 | 512x288 | 589,824 | 0 | 0 |

Steady payload is 576 KiB (0.5625 MiB) per 16:9 monitor; any aspect ratio is capped
at 512x512 / 1,048,576 bytes. Preparation also uses a bounded decoded CPU image,
a source GPU bitmap and a composed GPU intermediate. In the 16:9 fixture each is
589,824 bytes; source+compose+new-output known GPU payload is 1,769,472 bytes.
Replacing an old image temporarily adds its 589,824 bytes (known GPU payload
2,359,296 bytes). For other source aspect ratios the source CPU/GPU buffer can
reach 1 MiB. D2D Gaussian scratch, decoder-internal allocations, driver residency
padding and device/shader objects are not measured by this texel-payload table.
The <=1 MiB cap applies to the stored wallpaper texture, not total process memory.
No new swap chains or label textures are allocated for wallpaper blur.

Final native timings (D2D preparation only; excludes WIC/initial device creation):
radius 0/8/20/40: 33,134 / 22,948 / 15,757 / 18,617 us. Warm accepted replacement:
1,899 us on worker, followed by one redraw. Runtime worker_ms logs include source
acquisition/decode/initialization as well. These are fixture timings, not desktop
latency guarantees.

### Preview/configuration

Preview: target/wallpaper-blur-preview.png. Generated gradient/checker BMP only;
rows are tint 90/70/50/30%, columns are Gaussian sigma 0/8/20/40 DIP. The sharp
checker visible through the center was composited for the preview, not captured.
Config is [theme.wallpaper_blur]: enabled, tint_opacity, blur_radius (Gaussian sigma
in DIP), saturation, grain. The latter is static so it creates no animation work.
Changing config requires restart; default tint stays 90%.

Limits: this samples the underlying Windows still, including when Wallpaper
Engine/video is displaying something else. It does not blur live video, other
windows or the composed screen. Slideshow updates depend on settings-change
notification; surface/manual refresh also rechecks the descriptor. Transparent,
animated/multiframe, unsupported and out-of-limit files fall back to current tint.
Solid-color backgrounds use GetBackgroundColor. Physical monitor-edge blur is
clamped. WIC downscaling limits source detail by design.

### Unaccepted prototype build (inspection command only)

Close a running Awl with Ctrl+Alt+Shift+Q before owner inspection. This build has
NOT passed the legacy gate and is not a validated replacement.

```bat
start "" ".\target\wallpaper-still-blur-build\release\Awl-Rust-Dev.exe" --config config/wallpaper-blur-prototype.toml --log target/wallpaper-blur-owner.log
```

Exact build command:
```bat
cargo build --offline --release --target-dir target/wallpaper-still-blur-build
```
Native gate command:
```bat
cargo test --offline -p awl wallpaper_blur_frozen_gates -- --ignored --nocapture
```

Receipts: target/wallpaper-blur-{workspace,format,placement,native-final,release}.log,
target/wallpaper-blur-memory.csv, target/wallpaper-blur-legacy-eight/receipt.json.
Fresh offline release completed in 3m21s. No code changes followed that build.

### Files changed in this slice

- apps/awl/src/main.rs
- apps/awl/src/wallpaper_blur.rs
- apps/awl/src/wallpaper_blur_tests.rs
- crates/core/src/lib.rs
- crates/core/src/wallpaper_blur.rs
- crates/platform/src/lib.rs
- crates/platform/src/wallpaper_still.rs
- crates/render/src/lib.rs
- crates/render/src/gpu.rs
- crates/render/src/wallpaper_blur.rs
- crates/config/src/lib.rs
- crates/config/tests/wallpaper_blur.rs
- config/wallpaper-blur-prototype.toml
- docs/DECISIONS.md
- docs/PROGRESS.md
- docs/MASKED_BLUR_PROPOSAL.md
- docs/OWNER_VERIFICATION.md
- docs/WALLPAPER_BLUR_PROTOTYPE.md

No Cargo feature/dependency changes in this slice. Git read-only; no Git writes.
Suggested commit: WIP: prototype bounded wallpaper blur; record failed legacy gate.

Primary API references:
https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-idesktopwallpaper
https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/ne-shobjidl_core-desktop_wallpaper_position
https://learn.microsoft.com/en-us/windows/win32/direct2d/gaussian-blur


## Frosted border — owner request 2026-12-02, gates frozen before code or measurement

The owner asked for the whole border to look like frosted privacy glass, and chose the **wallpaper snapshot** source over live animated capture. The blur hold is lifted for this scope only. Fade near windows, the dominant-colors mode and live capture stay on hold.

Changes:
1. Blur source per monitor. While Wallpaper Engine is running, use its active project's preview image, resolved exactly as the theme worker does from its `config.json`. Otherwise use the existing Windows still wallpaper. Undecodable or missing sources fall back to the current tint.
2. Refresh only on events: the existing triggers plus each theme-worker wallpaper sample (Wallpaper Engine config change). No polling.
3. `config/awl.toml` enables blur with frosted defaults: tint 0.6, radius 24, saturation 1.2, grain 0.012.

Gates (all must PASS):
1. Source selection is unit-tested: a Wallpaper Engine preview is used when available, the Windows still otherwise. The fingerprint changes when the preview path or file changes, and unchanged sources do no work.
2. Unchanged prototype gates: feature off, the 8 legacy CPU/GPU outputs are byte-identical; static idle is 0/0; blur runs off the render thread; one completion causes one redraw. Generated fixtures only; previews are privacy-reviewed.
3. Existing gates: workspace and fmt, drawer native and regressions, fresh offline release.

Known limit, stated up front: over an app window (a revealed edge on a maximized window), the frost shows the blurred wallpaper, not the window behind it. True through-window glass would need live screen capture, which was not chosen.

### Frosted border result — 2026-12-02: all gates PASS

1. Source selection is unit-tested: a Wallpaper Engine preview is preferred over the Windows still, and fingerprints differ per preview.
2. Frozen blur gates pass: static idle 0/0, 20/20 device-loss recoveries, placement, and blur off the render thread. With the feature off, the 8 legacy CPU/GPU outputs plus pre-blur CPU 8 are byte-identical.
3. Workspace 255/0/100, fmt clean; drawer native 88 and panel 72 pass.

Frost preview grid on a generated pattern was reviewed: tint 45/60/75% at radius 20/40, and 60% was chosen. Defaults in config/awl.toml: enabled, tint 0.6, radius 24, saturation 1.2, grain 0.012.

Not tested: the owner's real Wallpaper Engine preview through the blur (privacy: tests never read personal wallpapers); owner-run.

Known limit: over an app window the frost shows blurred wallpaper, not the window.

Release: target/frost-build/release/Awl-Rust-Dev.exe, SHA-256 D05FF49CA9FF230826C8F89B7F90F84497D439EE78E3BF5660B58ADEE1A31657.

## Frosted sections and screen-snapshot frost — owner request 2026-12-02, gates frozen before code or measurement

Owner request:
- The sections inside the border (the dock pill, category pills, power circles, search box, drawer inner panel) also get the frost, at a higher tint, so they are less frosted than the border.
- The frost source becomes a real screen snapshot. It is taken once and retaken only when windows change (open, close, move, minimize, focus) or the wallpaper changes. It never refreshes on its own, and it is not retaken while the border is hidden.
- The owner chose a config switch for the capture trade-off. In `source = "snapshot"` mode the overlays are excluded from screen capture, so Awl does not appear in screenshots or recordings. `source = "wallpaper"` restores the previous wallpaper-only frost and leaves Awl visible in captures.

Design:
1. Section frost: a pure core function picks a fill colour and alpha so that, over the frosted border, a section shows `section_tint` of its own colour and `1 - section_tint` of the blurred backdrop. Nested pills use a higher tint over their parent. It applies only when a frost texture is present; otherwise fills are opaque, as before. Config: `section_tint_opacity` (default 1.0 = off; awl.toml 0.8).
2. Snapshot: a one-shot GDI capture of the monitor, downscaled to at most 512 px. It is kept in memory only and is never saved or logged, then blurred by the existing BlurMaker. The overlays get WDA_EXCLUDEFROMCAPTURE only in snapshot mode. If capture fails, the frost falls back to the wallpaper source.
3. Triggers: a per-monitor planner keyed on the tracked windows' handles, bounds and visibility on that monitor, plus the foreground window.
   - A change while the border is visible queues a capture 300 ms after the last change. The debounce lives on the worker thread, and no timer runs while idle.
   - A change while the border is hidden (fullscreen yield) only marks it dirty. The capture happens at once when the border is next shown.
   - A wallpaper change marks it dirty the same way.
   - No capture happens without one of these events. Unrelated redraws (hover, drawer, clock) never capture.

Gates (all must PASS):
1. Unit: the section-frost composite equals `tint*colour + (1-tint)*backdrop` for several backdrops, within 1e-4 when unclamped. At tint 1, the colour is opaque and unchanged.
2. Unit: the planner captures once at startup when visible and never for an unchanged key. It captures again after a key change while visible, with the settle delay. While hidden it captures nothing, then exactly once at once when shown. Invalidation behaves the same way.
3. Unit: the worker in snapshot mode reuses the cached capture for plain requests (zero captures). It captures only for snapshot requests and coalesces a burst of requests into one capture after the settle delay. A failed capture falls back to the wallpaper source. Tested with a fake capture function.
4. Native: a dedicated test window marked exclude-from-capture is absent from a snapshot of its own rectangle, and present when not excluded. The snapshot covers only the test window's rectangle, and its pixels are never written to disk.
5. Config: `source` accepts only "snapshot" or "wallpaper". `section_tint_opacity` is validated to [0, 1].
6. Unchanged: with the feature off, the 8 legacy CPU/GPU outputs plus pre-blur CPU 8 are byte-identical. Static idle is 0/0. The workspace tests and fmt pass, and so do the drawer native and panel regressions. The release is a fresh offline build.

Not tested by automation: what the owner's real screen looks like through the frost (privacy); the owner checks by eye.

### Frosted sections and screen-snapshot frost result: 2026-12-02, all gates PASS

1. Section frost composite: the unit test passes. For five colour/tint cases and five backdrops each, the composite equals `tint*colour + (1-tint)*backdrop` within 1e-4. With no frost, the fill is opaque and unchanged.
2. Planner: the unit tests pass (2). It captures once at startup when visible and never for an unchanged key (100 repeats). A change while visible gives one Settle capture (300 ms). Changes while hidden give no capture, then exactly one Now capture on reveal. Hide and show with no change gives none. Wallpaper invalidation behaves the same way.
3. Worker cache and queue: the unit test with a fake capture passes. It made 0 captures for 50 plain passes. A burst of 10 requests captured once, at the last request + 300 ms, and was taken once. A failed capture falls back to the wallpaper source. While idle, nothing is queued to wake for.
4. Native exclusion: included green=1.000; excluded green=0.000 and magenta=1.000; included again after the flag was cleared. Dedicated test windows only; the snapshot was only their 180x120 rectangle, held in memory and never written.
5. Config: the `source` and `section_tint_opacity` validation test passes.
6. Unchanged gates:
   - Feature off: CPU 8/8, GPU 8/8 and pre-blur CPU 8/8 are byte-identical.
   - The frozen blur gates pass (static idle 0/0, recoveries, placement).
   - Workspace: 260 passed, 0 failed, 101 ignored; fmt is clean.
   - Drawer native: 2/2 pass.

Defaults in config/awl.toml: `section_tint_opacity = 0.8` and `source = "snapshot"`.

Not tested by automation:
- How the owner's real screen looks through the frost (privacy).
- The capture count and timing of the live app over a real session. Each capture is logged as a `frost_snapshot monitor=N capture=Settle|Now` line in the owner log. The pixels are never logged.

Known limits:
- In snapshot mode Awl is absent from screenshots and recordings. Set `source = "wallpaper"` to show it again.
- The power button backing is now frosted too, so during the power menu's opening slide the action circles show faintly under it.

Release: target/snapshot-frost-build/release/Awl-Rust-Dev.exe, SHA-256 7A8A17529AF6BB7F0226C00190B2EF99C238F782C6EF07E55BC60BC5D7E1D442.

## Snapshot on reveal and a stale-frost repair — owner report 2026-12-02, gates frozen before code

Owner report: inside a fullscreen app, revealing the left dock, side panel or app search shows the frost blurred from the wallpaper, not from the app.

Diagnosis (native, test windows only):
- GDI capture includes GPU flip-model windows (magenta=1.000).
- It also includes windows under a full-monitor, topmost, excluded overlay (magenta=1.000).
- The owner log shows snapshots firing and textures being applied.

So the snapshot is stale, not wrong. The window-change capture fires 300 ms after the last change, which can land during the Windows open or maximize animation, or before the app has painted, so it catches mostly wallpaper. Nothing retakes it afterwards, and opening a panel never captures. The owner's model is "the snapshot is taken when the panel opens".

Repair:
1. A window change also marks the snapshot unseen. The first panel or section opening after it captures at once:
   - an edge reveal starting;
   - the drawer, the slim strip or app search opening.
   A settle capture does not clear the unseen mark. A reveal with no window change since the last reveal capture does nothing.
2. A capture failure keeps the previous snapshot; only a monitor never captured falls back to the wallpaper. Failures are logged as error text, never pixels. This supersedes the earlier gate "a failed capture falls back to the wallpaper source".
3. The settle delay stays at 300 ms (no threshold change).

Gates (all must PASS):
1. Planner unit tests:
   - After a change and its settle capture, the first reveal captures Now exactly once. A second reveal does not.
   - A reveal with no change does not capture. A startup capture leaves nothing unseen.
   - Wallpaper invalidation marks it unseen.
   - The existing planner tests still pass, unchanged.
2. Worker unit test: a failed capture keeps the previous snapshot (same serial), and the failure is reported. A monitor that was never captured still falls back.
3. Unchanged: workspace and fmt; drawer native 2/2; identity CPU 8/8 and GPU 8/8; fresh release.

### Snapshot on reveal result: 2026-12-02, all gates PASS

1. Planner: new test `first_panel_opening_after_a_change_captures_once` passes. It covers:
   - the first reveal after a change and its settle capture captures Now once, and a second reveal does not;
   - a reveal with no change does nothing, and the startup capture leaves nothing unseen;
   - wallpaper invalidation is unseen too.
   The two existing planner tests pass unchanged.
2. Worker: `snapshot_worker_reuses_coalesces_and_falls_back` now asserts that a failed capture keeps the previous snapshot (same serial) and reports `monitor=0 capture failed`, and that a never-captured monitor still falls back. It passes. Failures are logged as `frost_snapshot keep=previous error=...`.
3. Unchanged gates:
   - Workspace 264 passed, 0 failed, 102 ignored; fmt is clean.
   - Drawer native 2/2.
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.
   - Fresh release built.

Wiring: per monitor, the frame loop tracks whether a panel or section is opening (edge reveal visible, drawer progress > 0, app search visible, strip growth > 0). On the rising edge it calls `reveal()` and logs `frost_snapshot ... reason=reveal`.

Not tested: the real fullscreen-app case (owner-run). The first frame of an opening still shows the old frost until the capture and blur finish (one worker pass).

Release: target/reveal-frost-release/release/Awl-Rust-Dev.exe, SHA-256 237559D94EEE8EDE1393460F9D3F26D3F4EF1D2DD12929D98AD6075E3E05A5F3.
