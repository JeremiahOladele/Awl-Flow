# B3 visual role

Date: 2026-11-04. **PASS for bounded native label clipping; OPEN original-script visual comparisons.** Read `docs/B3_ACCEPTANCE.md` before test execution. The initial inspection/plan below is retained; actual native test results and scope follow in the evidence section.

The existing renderer constructs a Direct2D path from `FrameGeometry.polygons`, fills it in the shared bounded 2× scratch bitmap, and resolves it into bounded strip swap chains. `export_frame` uses that same raster path for offscreen BGRA. Preserve this route for evidence; a separate illustrative renderer would not prove native behavior.

Labels need an antialiased geometric mask for the section contribution intersected with the final frame. An axis-aligned text layout rectangle or a rectangular scissor alone cannot prove clipping at rounded/concave boundaries. A Direct2D layer geometry mask or an intersection path derived from the shared field can supply that mask. Labels should be drawn before the existing coverage resolve. Tests must include deliberately oversized text and compare label-enabled and label-disabled native exports, identifying changed pixels against the actual section/final clip and its recorded coverage fringe. No invented product content is permitted; labels are explicitly authorized for B3 only.

Reuse the pinned original-script VM and current coverage/geometry comparator. Important scope adaptation: the B2 comparator's `emptyInteriorBand` optimization explicitly assumes **no sections**. Its border-only empty-interior bound is invalid once sections extend inward. Before using it for B3, include section depth/blend support in a conservative bound or disable only that shortcut for the bounded B3 fixtures. Keep all accepted numeric limits and original field math unchanged. This is a fixture-scope correction, not permission to introduce a new oracle or certification machinery.

Planned evidence: attached/pushed/restored default sample sections, all four edges through a left-edge case, overlapping eligible windows, section corner/concave join crops, oversized label clipping at 96 and 120 DPI. Use existing comparison metrics and topology result; inspect each failing crop once. Visually identical failure: report and retain as a comparator artifact for owner judgment, then stop investigating it. No threshold tuning, convergence run, or hairline polish.

No offscreen or live tests have run for this role. No images were created or committed. Every future image requires privacy review before commit. Product implementation and final API are pending; this report will be updated only with actual results.

## Native label evidence — 2026-11-04

**PASS for bounded native clipping; original-script visual regression still NOT TESTED.** Explicit ignored native test `oversized_labels_are_clipped_and_native_region_covers_section_paint` passed 16 cases (all four edges × 96/120 DPI × nominal90/active30 depths). Every case visibly rasterized more than100 changed label pixels; zero changed pixels escaped either the section clip or final contour by more than the unchanged two-physical-pixel coverage allowance. All painted pixels were inside the shared native input region. [Raw log](../label-input-native.txt).

The separate final-field-hole test passed at96/120DPI:3,036/4,959 checked hole-interior pixels respectively had zero native alpha and no native input membership. This distinguishes the final-field intersection from the section-only mask; no new comparison oracle was built. [Raw log](../label-final-hole-native.txt). Tests are in `crates/platform/tests/b3_labels_input.rs`; native BGRA files remain under target/b3-label-input.

[Reviewed native label crop sheet](../visual/label-clip-review.png) displays no-label/oversized-label crops at both DPIs/depths. I viewed the full sheet: text ends at the rounded section edge, including partial letters where the oversized content crosses it. This is intended clipping. Privacy PASS: only generated fixture geometry and authorized placeholder text; image SHA recorded in `visual/label-image-review.json`. No desktop capture.

Source concern reported to root: the D2D layer geometricMask uses a ManuallyDrop COM field and requires explicit release after PopLayer to avoid per-frame leaks. Font size is currently18 physical units while bounds scale by DPI; label text therefore changes relative DIP size between96 and120. This is an observed DPI consistency issue, not a numeric gate retune. Final source follow-up belongs to root.
