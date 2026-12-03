# B4b dragging

## Frozen checks

The 6 DIP configurable dead zone preserves plain clicks. After crossing,
the section offset equals the full pointer displacement from the press.
Free geometry keeps its union position, rounded box and blend. Capture loss
and Escape cancel home. Button release leaves the blob at its current pose.
Movement uses a conservative input union and release installs the latest
exact worker region. Native capture tests require physical mouse input.

## Implementation and pending owner checks

The UI consumes hardware-origin mouse events and uses SetCapture on the
existing monitor overlay. A section press explicitly requests
foreground and keyboard focus for full mouse capture outside the region.
When the gesture ends it attempts to restore the previous foreground window,
provided the overlay still owns foreground. A temporary Escape hotkey handles
cancellation within the dead zone. Foreground/capture failure cancels.
WM_CAPTURECHANGED and WM_CANCELMODE clear the drag and return it home.

The current and previous shared contours form the conservative input region.
After release the worker installs its latest 0.25 px simplified region.
Scene strips are recreated on the same HWND when the free bounds change.
This uses the existing scene-release path and its composition wait, so live
cost remains to be measured. A free section ignores window depth updates.
Stationary gestures wait for input rather than scheduling animation frames.

Physical capture over the open desktop, Escape, capture theft, settled
hit testing, device loss and idle counter deltas are unverified on this
sandbox token. No posted or synthetic input is claimed as physical evidence.

Run a normal dev shell and use a physical mouse to record:

| Check | Result / notes |
| --- | --- |
| Plain click or movement up to 6 DIP leaves the section attached | |
| Cross dead zone and compare pointer/section displacement | |
| Drag into the open desktop and release | |
| Click the settled blob, drag it again and release | |
| Drag back near the border and inspect neck/pinch-off | |
| Escape within dead zone and during a drag returns home | |
| Let another app take capture, then confirm section returns home | |
| Attached section retreats from windows while free blob stays put | |
| Run run-idle-check.ps1 after settling, report both counter deltas | |

## Scoped verification

Enabled workspace tests, all-target compilation, formatting and the dev build
passed. The state test covers idle, a press inside the dead zone, full
displacement after crossing it, release at a detached pose, re-dragging that
pose and cancellation home. The existing near/far field tests check the
connected neck and detached gap. Pointer offsets are applied directly.

The actual exact-region worker covered all 38,850 CPU-painted pixels and
38,821 GPU-painted pixels in a dedicated free-blob fixture, with zero misses.
The body center is in the region and a point in the gap is outside. These
offscreen tests verify geometry and region containment, not physical input.

For detached idle, run tools/run-idle-check.ps1 -SettleSeconds 30, drag and
release during its initial settling period, then leave the desktop untouched
for its marked 10-second interval. Send the two counter deltas and physical
results above. A normal dev run with config/b3-sections.toml provides the
three labeled sections from the behavior reference.

Windows documents foreground restrictions for capture. The foreground
request on a section press is an implementation choice to meet desktop
capture, with an attempt to restore prior foreground at gesture end.
[SetCapture documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setcapture)

## Changed files and handoff

Added:
- crates/core/src/drag.rs
- crates/platform/src/pointer.rs
- docs/B4B_REPORT.md

Updated:
- apps/awl/src/main.rs
- crates/core/src/lib.rs
- crates/core/tests/b4_free_geometry.rs
- crates/config/src/lib.rs
- crates/config/tests/d1a_dock.rs
- crates/platform/src/lib.rs
- crates/platform/tests/b3_exact_worker.rs
- docs/B4A_REPORT.md
- docs/PROGRESS.md
- docs/DECISIONS.md

The eight existing B4a follow-up comparisons passed. All eight exports were
byte-identical to the retained images. The final dev binary is
target/debug/Awl-Rust-Dev.exe. Physical capture, cancellation and settled idle
remain pending owner observation. The source unit checks and native region
coverage results above establish their stated scopes.

Suggested commit: Add B4b section dragging and preserve attached geometry parity.

The final sequential workspace test run passed, including doctests. The native
blob test also verified a section hit at every painted blob pixel, using the
existing 2 physical pixel input fringe.
