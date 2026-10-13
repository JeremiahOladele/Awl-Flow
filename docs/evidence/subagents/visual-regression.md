# Independent visual-regression review

Date: 2026-10-12. Scope: B0 documentation and future test design only.

**B0 plan review: PASS with the reference differences below explicitly recorded. Runtime validation: NOT STARTED.** This report does not approve B1–B4, prove an executable renders correctly, or contain captured native output. No test implementation or product code was written for B0.

## Reference inspected

Read the owner's pasted request and the complete script in `C:/Users/jerem/Downloads/Awl border mockup.html`. The script is the behavioral/math reference; its fake Notepad, browser input handling and perpetual `requestAnimationFrame` loop are not native-shell evidence or an authorized runtime design.

The reference samples a 960 × 540 DIP scene on a 480 × 270 canvas, using pixel centers `(2x+1, 2y+1)`, alpha `clamp(0.5-field/2, 0, 1)*245`, then bilinear upscale. It draws labels afterward without a content clip. Its rounded window box uses radius 18, border boxes radius 14, section boxes radius 20; `S.cor=28` is a smooth-union parameter, not a measured circular inner-corner radius. Union order matters and must be preserved in golden math. These facts must accompany comparisons; they must not silently become native blur, opacity, unclipped-content or idle-wakeup requirements.

## Future deterministic matrix

Before B1, pin the approved HTML hash, fixture inputs, seed, reference extraction version, render backend and tolerances in the evidence manifest. Golden/reference code must execute the extracted reference math rather than duplicate production math. Use real offscreen production Rust rendering; a separate hand-painted renderer is insufficient.

Base scene: 960 × 540 DIPs, default owner values, color `[24,37,45]`. Render at 100%, 125%, 150% and 200%, plus one fractional-origin geometry case. Add a 1600 × 900 physical-pixel viewport at both 100% and 125%, whose DIP extents differ, to catch percent-anchor and physical/DIP mistakes. Synthetic offscreen DPI tests do not replace simultaneous mixed-monitor OS evidence.

| Checkpoint | Fixtures and frozen moments |
| --- | --- |
| B1 | Full loop; one gap on each edge; three reference gaps `(25,6),(58,6),(88,6)`; gap centered at perimeter zero and each corner; overlapping gaps; no gap; thickness/radius/fillet minima, default and accepted maxima; cap active when fillet exceeds thickness minus one. |
| B2 | Same fixtures with window rectangles at center, approaching each edge, overlapping each corner, touching margin, maximized and leaving; multiple overlapping real-window geometry snapshots. Capture before/at/after first carve and regrowth. |
| B3 | Three reference sections at their global perimeter ranges; attached, pushed to intermediate and zero depth, recovering, narrow allowed anchors and maximum allowed depth. Include high-contrast content crossing every convex/concave boundary to expose a missing clip. |
| B4 | Detached offsets just inside/at/outside blend support; pinch-off immediately before/after topology change; detached blob approaching border and another section; release just inside/at/outside snap distance; snap-back at normalized 0/25/50/75/100% progress. Record both settled and transition snapshots at matched simulation times. |

Reproduce one-axis and diagonal motion; keep reference time/state explicit. Never compare a moving screenshot to a settled golden or convert a real-window action into a fake-window screenshot and call it native evidence. Only fixtures within documented validated input ranges are parity requirements; invalid inputs belong to the adversarial rejection tests.

## Two comparison tracks

1. **Behavior/reference reproduction:** save the mockup's actual half-resolution RGBA output before labels and its browser-composited screenshot. A test renderer that uses exactly its sample lattice, alpha formula and resampling should match reference raw alpha within one 8-bit level; require zero sign disagreements at samples at least 0.02 DIP away from the zero level. This verifies the fixture/golden machinery and field parity; it is not the production sharpness gate.
2. **Production geometry and visual quality:** derive an independent high-resolution reference from the extracted field using 8 × 8 physical-pixel subsampling and the documented native opacity/material. Compare the production D2D mask to this reference, separately from text. Fix opaque/interior coverage and AA conventions before generating baselines. Exact pixel equality to the blurred half-resolution mockup is intentionally not a production requirement.

Proposed production acceptance thresholds, frozen before the first implementation measurement: bidirectional zero-contour distance maximum 0.5 physical pixel and 99th percentile 0.25 pixel; binary-mask intersection-over-union at least 0.995; no opaque/interior mask disagreements farther than one physical pixel from the reference boundary; mean alpha absolute error at most 2/255 over the affected surface, and at most 16/255 within the one-pixel boundary band. Report every metric per fixture and per crop, including worst case; no averaging away a lost neck or corner. Extremely small shapes can make IoU unstable: report absolute disputed pixel count and contour distances alongside IoU and obtain owner acceptance for any exception rather than silently lower a threshold.

Capture lossless PNG alpha/masks and native RGBA images, full difference heatmaps and nearest-neighbor 8× crops of: all four inner corners; both ends of each gap; each bite; section joins; merge necks; both sides of pinch-off; surface/strip joins. Crops must include their coordinates and physical/DIP scale. Retain source PNGs; JPEG compression is unsuitable for these numerical comparisons.

Clipping gate: zero visible content coverage outside its documented section clip, allowing at most the chosen one-physical-pixel AA clip fringe. Surface bounds must include at least the documented AA/contour expansion; detect any abruptly truncated gradient at strip/panel edges. Shared boundaries must have no unaccounted transparent seam or double-opacity seam. Flag isolated contour spikes, alternating staircase runs, missing narrow bridges, unexpected islands/holes and label overflow even if aggregate metrics pass. Compare topology/connected components immediately around pinch-off against the field reference, distinguishing an intended topology change from aliasing.

## Evidence and outcome reporting

Each future run must retain fixture TOML/serialized state, reference hash, executable commit/hash, render adapter/backend, pixel dimensions, DPI, opacity/AA convention, simulation timestamp, measured metrics and generated artifact paths. Save failed images too. Require this role's explicit PASS for the applicable checkpoint only after actual artifacts exist and all thresholds pass, or list exact failures for owner acceptance. B1–B4 visual status currently **NOT STARTED**.

## Conflicts/ambiguities to resolve before implementation

- Owner percentages in the three examples are global perimeter coordinates; an edge-relative mode needs explicit schema and conversion. The script clips a section to its starting edge and does not wrap section anchors across corners. Document allowed section anchors and invalid/corner-crossing behavior; gaps do wrap.
- The reference has a radius-18 inflated window box and smoothed inner corners, while the owner exposes radius-related configuration. Specify these semantics in the canonical geometry plan so golden differences are deliberate and reviewed.
- `docs/BORDER_SYSTEM.md` describes square-root fillets, 60% drag follow, maximized-only carve, full-monitor swap chains and different defaults. Those claims conflict with the new owner direction; the main documentation must explicitly supersede them before code. This report does not modify that file.
- A native bounded D2D/region design has not been measured here. Render recommendation remains provisional until B4 measurements; offscreen images alone cannot prove cross-process click-through, temporal smoothness, zero idle presents or low memory.

## B1 status — root follow-up, 2026-10-13

The visual subagent implemented the independent comparison tools and found actual corner antialiasing loss. Subsequent work hit the agent usage limit. Root corrected viewport occupancy and measured actual exported zero contours separately from alpha50 pixel averaging; thresholds were not relaxed. Root's52native comparisons PASS, final executable byte-equivalence PASS; independent final visual inspection remains OPEN. This append is root-authored and does not invent a subagent final verdict. [Measured visual evidence](../b1/visual/README.md).

## Independent final static review completed

A fresh visual role pass by b1_geometry reviewed the final static artifacts and comparison method, verified all52case metrics and104actual output hashes, and inspected7representative images. **PASS for static B1 visual scope.** [Independent final report](../b1/visual/final-visual-review.md). Initial visual-agent usage limit and root fixes remain recorded; this new review does not certify pointer activation, motion or ETW.
