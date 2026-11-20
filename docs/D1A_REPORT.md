# D1a dock section

## Frozen acceptance checks

- The schema accepts one optional dock on the bottom or left test edge and
  rejects unknown fields, invalid edges, ranges, depths and radii.
- At 960 by 540 DIPs, both edge fixtures paint and hit the dock extension
  through the existing section geometry. A point outside the section and
  border stays outside the shared contour.
- A simulated revealed Explorer taskbar intersecting the dock's span reduces
  its depth through the existing section push target. Removing its influence
  restores the configured depth. Existing Explorer filtering handles collapsed
  taskbars and the global frame yield setting upstream.
- The existing workspace tests must pass. Live Explorer reveal, physical input
  and appearance are recorded separately from synthetic geometry evidence.

The dock uses the existing frame yield setting and section motion. A section
can retreat to zero depth when the available clearance is zero. Placeholder
entries are a fixed section label passed through the existing content clip.

## Results

The bundled config enables one bottom dock at 35–65% of the edge, 76 DIPs
deep with 20 DIP corners. Schema 2 accepts an optional single [dock] table
with edge, from_pct, to_pct, depth and corner_radius. The frame's existing
yield_to_taskbar setting controls Explorer influence. Older configs without
the table still load. The dock uses the existing frame section list and its
reserved id is "dock" when configured.

- Strict schema test and bottom/left shared contour tests passed at 960 by 540
  DIPs. Both retreated from 76 to 0 DIPs with simulated intersecting taskbar
  bounds and returned to 76 DIPs after removal.
- Native offscreen exports via Awl-Rust-Dev at 96 DPI had alpha 255 at the
  dock extension sample and 0 at the outside sample on each edge.
- All enabled workspace tests passed, including existing synthetic collapsed
  versus revealed taskbar policy tests. The eight visual comparisons were
  left unchanged and were not rerun.
- Live Explorer reveal/retract and physical input on the dock were not
  exercised. Appearance awaits owner review. D1b was not started.
