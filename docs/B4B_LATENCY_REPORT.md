# B4b drag latency correction

## Frozen owner gates - 2026-11-21

- Live shell at 1600 x 900 on the owner's machine: per-move CPU work
  median <= 4 ms and p99 <= 8 ms.
- Continuous physical drag recording at 30 fps: at least 28 distinct visible
  updates per second, with zero blank frames.
- Settled idle: zero additional presents and commits.
- Device recovery: twenty consecutive injected trials pass.
- Eight retained image outputs remain byte-identical.

CPU work uses the repository's existing elapsed-work metric excluding
explicit swap-chain Present wait. It includes event/field preparation and
CPU submission, and conservatively includes other blocking or scheduling.
The summary also reports elapsed wall time, including presentation wait.
The live owner log and physical recording decide the CPU and visible-update
gates. Native fixture results are scoped measurements.

## Owner evidence

The owner accepted the flicker correction: border present in 694 of 694
recorded frames, compared with 118 absent in the earlier 325-frame run.
The new recording shows only about two to three visible updates per second.
This checkpoint removes pixel-sized CPU work during section dragging.
B4c remains pending.

## Implementation

Dragging constructs bounded shader/strip metadata with `motion_frame`; it
never extracts a contour or submits an exact-region job per move. The
startup nominal attached region remains cached. Blob allocation rectangles
already include blend radius plus the antialias fringe. MotionRegion adds
128 DIP padding and retains the previous and next envelopes when replacing
the region. It reuses the installed region until a blob comes within 16 DIP
of an envelope edge (or exclusions change). This keeps drawing unclipped
while capture supplies pointer input over the open desktop.

GPU labels use analytic rounded-section clips; shader coverage still uses
the shared field. Label textures are cached by band, DPI, outer bounds and
intersecting analytic label metadata. Unchanged label surfaces are not
cleared or redrawn. At settle the existing latest-only worker returns both
the exact frame and simplified region; stale/moving completions are rejected.
No contour polygons are copied on the move path. Exact CPU label contours
remain available for the CPU fallback at settle.

Fixed allocations, visual offsets, populated make-before-break root swaps,
and shutdown/device-loss release waits remain intact. A persistent GPU
fallback cancels a new section drag cleanly rather than doing monitor-sized
CPU raster work per move. Transient recovery still uses the existing CPU
fallback and then reprobes GPU. No dependencies or features were added.

## Release native fixture results

`target/b4-latency-native.log`, 1600 x 900, 240 updates, no tracing:

| Measurement | Result |
| --- | ---: |
| CPU median / p99 / maximum | 2,070 / 4,257 / 5,085 us |
| Wall median / p99 (includes Present waits) | 32,021 / 36,304 us |
| Region reinstalls | 14 |
| Position strip rebuilds / empty-root commits | 0 / 0 |
| Per-move contour extractions | 0 |
| Preparation total / mean | 2,702 / 11.3 us |
| Region total / mean across all moves | 19,487 / 81.2 us |
| Render submission total / mean excluding Present waits | 516,099 / 2,150.4 us |
| Ten-second idle presents before / after | 1,210 / 1,210 |
| Ten-second idle commits before / after | 242 / 242 |
| Moving renderer injected loss trials | 20 / 20 recovered |

The fixture also verifies stable surface identities on position changes,
a populated size swap, exact settled blob inclusion/open-desktop exclusion,
and no sampled field calls while preparing motion metadata at both
640 x 480 and 1600 x 900. Empty-root counters are structural evidence,
not a count of screen-recording blank frames.

Remaining per-move CPU work depends on section/window/strip/glyph counts:
input state, window influence and section metadata, bounded shader constants,
rectangle containment, label metadata comparison, occasional GDI region
copy/rectangle unions, D2D analytic label commands when changed, GPU draw
and composition submission. No move path walks monitor pixels or contours.
GPU rasterization and explicit Present waits still depend on GPU workload;
the wall timings are reported rather than hidden by the CPU metric.

## Owner run

Close the old Rust dev shell with Ctrl+Alt+Shift+Q, then from normal
non-admin PowerShell in the repository:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/b3-sections.toml --log target/b4b-drag-latency.log
```

Drag continuously, release, then send the log (one summary per drag):

```powershell
Get-Content .\target\b4b-drag-latency.log | Select-String 'drag_summary|exact_region'
```

`cpu_*_us` excludes explicit Present waits; `wall_*_us` includes them.
`strip_rebuilds` can include the initial transition from attached-only to
one free surface; `position_rebuilds` must stay zero thereafter. The log is
flushed at gesture end, not on each move. Capture loss and Escape end and
report the gesture too. Full-shell execution remains unavailable in this
sandbox because QuitHotkey::new returns 0x80070005.

The live owner CPU gate, >=28 distinct updates/second, zero new recording
blank frames and full-shell idle/recovery remain pending owner evidence.
The earlier owner 694/694 flicker evidence is accepted. B4c is unstarted;
visually touching the border still leaves the released blob logically free.
## Final build and retained outputs

Offline workspace tests: 84 passed; platform-specific ignored tests stay
explicit. The two release native lifecycle tests passed separately.
Offline release build and formatting check passed. All eight fresh CPU
BGRA exports are byte-identical to their retained B3 outputs. These are
synthetic empty-label fixtures; no desktop capture or personal content.
Receipt: target/b4-latency-attached/receipt.json.
Release executable SHA-256: a2d0bba990f6c9c5a3332df6852267a7037ed4d4887f5a623eb0e9338436e93a.

Changed files for this latency checkpoint:
- apps/awl/src/main.rs
- apps/awl/src/drag_summary.rs (new)
- crates/core/src/lib.rs
- crates/core/tests/b4_free_geometry.rs
- crates/platform/src/lib.rs
- crates/platform/src/motion.rs (new)
- crates/platform/tests/b4_scene_lifecycle.rs
- crates/render/src/lib.rs
- docs/B4B_LATENCY_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md

Git was not run. Suggested commit: D080-B4: bound drag CPU work and defer exact regions until settle.
