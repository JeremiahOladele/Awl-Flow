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

Frame settings are detach_distance (default 6 DIP), snap_back_distance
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

## B4a follow-ups - 2026-11-20

The default detach dead zone is 6 DIP and validation checks that default.
The additional free strip uses one blend radius and a 3 physical pixel contour
guard. The attached-only path still emits the original four strips.

For a 640 x 480, 96 DPI fixture with a top section of depth 70 and a
100 x 70 free blob fully inside the opening, the strip accounting is:

| State | Rectangle x,y,width,height | Bytes at 8 bytes/pixel |
| --- | --- | ---: |
| Both | 0,0,640,103 | 527360 |
| Both | 0,430,640,50 | 256000 |
| Both | 0,103,50,327 | 130800 |
| Both | 590,103,50,327 | 130800 |
| Detached only | 227,202,186,156 | 232128 |

Attached total is 1,044,960 bytes. Detached total is 1,277,088 bytes.
The fully interior position maximizes the additional rectangle for this
blob, monitor and blend size. Pixel payload excludes labels, metadata and
driver allocations. The attached rectangles and their total are identical
before and after the strip change.

All eight existing CPU comparisons passed with their original thresholds.
Each fresh native BGRA export was byte-identical to its retained counterpart
in docs/evidence/b3/visual/matrix. The seven attached geometry tests and three
integration geometry checks passed, as did the four dock configuration tests.
The comparison receipt is target/b4b-attached-cpu-visual/run.json, with binary
SHA-256 bdb8b917952efe6a598404758643a28694452fbb9b25d7d3f4f4de1d049f3ee0.
Native previews were reviewed and contain generated fixture shapes only.
