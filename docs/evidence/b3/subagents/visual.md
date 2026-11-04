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

Source follow-up: root resolved the ManuallyDrop mask COM reference by releasing it after PushLayer takes its reference, and later scaled label font size by DPI. The native logs above predate the font-size change; do not infer a fresh typography test from those logs.

## Existing-script bounded visual comparison

Eight selected cases completed **8 PASS / 0 FAIL** using the unchanged established comparator thresholds: all four edges, attached96 and pushed120. `tools/b3-compare.js` adapts fixture/reference imports, disables the invalid B2 border-only empty-interior shortcut, and adds section-corner crops. `b3-reference-adapter.js` calls the existing original-script `configureSections`, `frame`, and `fld`; it implements no replacement field math. Native export uses empty labels to separate field comparison from the native label clipping tests. Root reviewed/committed the16 full native/reference source images in commit d8c3bb3; this role did not independently inspect those images. No failed crops required artifact classification in this bounded matrix. Source/binary identity and results: `visual/matrix/run.json`.

## Post-font-fix rerun

Root reran the explicit native test after scaling font size to physical `18 * dpi / 96`. All16 all-edge x96/120DPI x nominal/pushed cases and both final-field-hole checks pass with zero region/clip escapes beyond the unchanged2px allowance. Raw log: [label-input-native-after-font.txt](../visual/label-input-native-after-font.txt). A source test separately verifies the physical font size converts back to exactly18DIP at96/120/144/192. This closes the earlier font-size consistency issue; no new screenshot or comparator was introduced.
