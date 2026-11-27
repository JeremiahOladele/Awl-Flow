# D080-B4 B4c release and closure report

Frozen before measurement, 2026-11-21:
- Release center offset <= configured snap_back_distance returns home;
  farther releases stay logically free, including border contact away from home.
- Return uses mockup 0.78 decay per 60 Hz frame, rescaled by elapsed time;
  L1 residual < 0.4 DIP clears the free pose and re-enables window push.
- Escape/capture loss use the same finite return; redrag uses current pose.
- No per-frame contours; conservative motion region, latest exact at settle.
- Position-only updates: zero strip rebuilds. Settled idle: zero presents/commits.
- CPU gate unchanged: owner live 1600x900 median <=4 ms, p99 <=8 ms.
- Twenty renderer device-loss trials and eight retained byte-identical images.
- Owner physical mouse check is live acceptance; sandbox QuitHotkey::new
  remains blocked (0x80070005). No numeric owner drag summary supplied.

Owner accepts B4b smoothness by eye and border present in every new recorded
frame. Residual recording roughness is recorder lag, excluded by owner.

## Behavior and implementation

`SectionDrag` retains each section's unoffset attached pose (at its retained
attached depth) when first detached. This remains the home when re-dragging
a dropped blob, rather than treating the dropped pose as a new home. The
blob retains its size during the return. Window push stays suspended until
the free pose clears; then the existing attached depth/push easing resumes.
Home testing is Euclidean center offset in DIPs, inclusive at the threshold.
A far drop never reattaches merely because the smooth union touches a border.
No detached state is written to configuration.

The finite return uses `0.78^(60*dt)` and clears at the mockup's 0.4 DIP L1
residual. It covers 90% in approximately 154 ms, rather than forcing a 150 ms
hard cutoff. Captured drag, cancel, and re-drag share this state machine.
The UI schedules motion only while return or existing section easing remains.
Returning frames use the B4b motion metadata and region envelopes; no contour
jobs are submitted until settle. The final free-to-attached transition uses
one populated five-to-four strip swap. Position-only return updates retain
all surfaces. Renderer offset/swap code is unchanged in this slice.

Drag summaries use the existing B4b CPU metric and include the gesture's
return frames through logical settle. Numeric owner logs were not supplied;
the supplied placeholder is not evidence. Release and return-settled events
are logged without titles or window content.

## Native evidence

`target/b4c-native.log`: three release native tests passed.
- 1600x900, 240 updates: CPU median 1,466 us, p99 15,149 us, max 18,080 us.
  Wall median 32,363 us, p99 39,521 us. Region reinstalls 14; position
  rebuilds 0; empty-root commits 0; per-update contour extractions 0.
- This timing run overlapped workspace test execution; it is not isolated.
  The p99 exceeds 8 ms. Retained honestly, with no rerun to replace it.
  The owner-live unchanged CPU gate remains OPEN, not passed by this fixture.
- Twenty consecutive injected renderer device-loss trials recovered with
  changing fixture geometry. This is renderer scope, not a physical shell run.
- Existing ten-second fixture idle: presents 1210 -> 1210, commits 242 -> 242.
- New return fixture: 22 return updates, zero position rebuilds/contours,
  one populated topology swap on logical attach; ten-second settled presents
  114 -> 114, commits 23 -> 23. Exact worker region installed at settle.
- Five new release state tests passed: near/threshold home, far and
  border-contact release, cancel, detached/returning re-drag, frame-time
  invariance. Existing dead-zone/drag state test remains passing.

## Owner checks

Close the previous Rust dev instance with Ctrl+Alt+Shift+Q, then in normal
PowerShell at the repository root:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/b3-sections.toml --log target/b4c-owner.log
```

Use real mouse input to check: near-home release eases and reattaches; far
release stays free even against another border location; re-drag a dropped
blob home; Escape and capture loss ease home. Move a dedicated test window
against a returned section and a far-dropped blob: only the attached section
should yield. Restart confirms detached state is discarded. Send the log:

```powershell
Get-Content .\target\b4c-owner.log | Select-String 'drag_summary|section_release|section_return_settled|exact_region'
```

For the 300-second trace, close the Rust dev instance and personal apps.
In elevated PowerShell, after building the release binary, use a new directory:

```powershell
.\tools\run-idle-trace.ps1 -RunDirectory C:\Users\jerem\Desktop\Awl-Rust\target\b4c-idle-owner-01
```

The script checks elevation, refuses active/unknown WPR sessions, requires
READY after a personal-app warning, starts only the Rust dev binary, allows
30 seconds of section dragging and 20 seconds to settle, marks a 300-second
quiet interval, and prints before/after counter deltas. It stops its WPR
capture and requests shutdown only of the PID it started. Exit counters
cross-check the final snapshot. No taskbar/display/registry changes. It does
not launch or terminate WPF Awl. WPR profiles match run-pacing-trace.ps1.
PowerShell parser validation passed; elevated execution is owner-run.

## Adversarial review and B4 closure status

One manual adversarial pass checked queued capture-loss after release,
interruption of return by a fresh press, original home retention on re-drag,
final surface removal without an empty root, worker generation/motion
rejection, and trace cleanup scoped to the owned PID/session. Capture-denial
now propagates return activity so a detached blob cannot become stuck in an
unscheduled return. No architecture, dependency, feature or field math changes.

B4 implementation is at its final authorized slice; acceptance is pending:
- Owner physical B4c release/cancel/re-drag and logical window-push check.
- Owner live CPU summary (numeric B4b summary also absent); native p99 above
  the target is a limitation, not evidence of unchanged latency.
- Owner 300-second idle trace and full-shell recovery/leak acceptance.
- Persistent GPU-unavailable fallback still cannot offer the normal bounded
  GPU drag path; device-loss CPU fallback is an exceptional recovery path.
- Earlier D1 hosted/minimized packaged-window and physical dock gates remain
  outside this B4 implementation closure and are not silently marked done.

Proposed next feature phase, after owner acceptance: complete remaining D1
physical/packaged-app checks, then a small dock interaction phase: pin/unpin
and reorder affordances with explicit persistence, followed by running-window
grouping/selection for multiple windows. Preserve B1 click capture and desktop
pass-through, one rendered HWND per monitor, event-driven idle and current
render math. Agree scope and gates before implementation. No next phase started.

## Final verification and files

Offline workspace tests: 89 passed (including five new state tests); native
lifecycle tests: 3 passed separately. Offline release build, Rust formatting
and PowerShell parser checks passed. Elevated script and physical mouse
execution remain owner-run. Eight fresh retained B3 CPU fixture exports are
byte-identical (synthetic shapes, no desktop/personal image capture).
Receipt: target/b4c-attached/receipt.json.
Release Awl-Rust-Dev.exe SHA-256: 207a6ef082dddc0196fa57d7b8ad4c96efc82f79be04670b9019310273ce4863.

Files changed:
- apps/awl/src/main.rs
- crates/core/src/drag.rs
- crates/core/tests/b4_release.rs (new)
- crates/platform/tests/b4_scene_lifecycle.rs
- tools/run-idle-trace.ps1 (new)
- docs/B4C_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md

Git was not run. Suggested commit: D080-B4: ease released sections home and reattach at settle.
