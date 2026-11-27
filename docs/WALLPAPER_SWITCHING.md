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
