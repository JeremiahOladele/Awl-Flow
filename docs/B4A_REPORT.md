# B4a detached geometry

## Frozen checks

- A free section has independent center and dimensions. Its field uses the
  existing rounded box and smooth union. Near sections merge and far sections
  have a transparent gap.
- Attached depth changes affect only attached sections. The free section
  uses the same bounds for the field, labels and contour coverage.
- Strict frame settings accept finite nonnegative detach distance, snap-back
  distance and merge blend. Existing workspace tests must pass.

## Implementation

The geometry API replaces an attached section operand at its original union
position with an independently sized, monitor-local rounded box. Attached
depth updates leave that free box in place. Free boxes use the existing blend,
contours, label clips, shader section parameters and opaque/fullscreen yield.
The opening gets bounded, nonoverlapping strips where free geometry can
contribute. The four existing edge strips still cover attached-only frames.

Frame settings are detach_distance (default 0 DIP), snap_back_distance
(90 DIP), and merge_blend_radius (40 DIP). Detach and snap-back distances are
for the upcoming interaction slices. There is no pointer gesture in B4a and
the shell starts with its regular attached sections.

## Verification

Enabled workspace tests and the all-target compile check passed. The separate
config test rerun passed with the detach settings test included. Tests cover
a merged gap, disconnected geometry, unchanged free size under attached
depth changes, shared label and shader bounds, and disjoint render strips.
PowerShell parsing and Rust formatting passed. Live input, idle counters
and the existing visual comparisons were not run for this slice.
