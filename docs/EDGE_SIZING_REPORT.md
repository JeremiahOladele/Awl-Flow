# Left-weighted border sizing

Owner requests thinner top/bottom/right edges, retaining the left as the
thickest edge before adding any new content. First visual pass: top/right/
bottom 12 DIP, left 26 DIP. Near-black and 1.5px white underlay retained.
Frozen before verification: shared CPU/GPU box widths match these values;
legacy uniform configs/fixtures unchanged; exact paint/input containment;
no changes to union order or blend formulas, B4 drag/surface lifecycle,
HWND count, polling or dependencies. Existing fillet clamp applies to the
minimum edge width. Preview synthetic shapes only, privacy-reviewed.
No top-bar or left-side element implementation in this slice.

## Implementation

Optional frame keys: border_top_thickness, border_right_thickness,
border_bottom_thickness and border_left_thickness. Missing keys inherit
border_thickness. The two shipped configs retain border_thickness=26 and
set top/right/bottom overrides to 12. Old uniform configs remain uniform;
no historical fixture configs or baseline images are rewritten.

BorderSpec carries optional clockwise widths; BorderField uses them when
constructing the same ordered border boxes. GPU snapshots receive those
exact boxes, and CPU contours/input regions consume the same field. Band
allocations account for each edge; contour cache keys include all widths.
The existing end-fillet cap uses the minimum width (11 DIP cap for these
12 DIP narrow edges), keeping configured radii/blend coefficients and union
order intact. No separate GPU geometry formula or screen-sized mask added.
Existing section depths, anchors, B4 drag behavior, colors and shadow remain.

## Scoped evidence

Two config/geometry tests passed: default shipped widths, legacy fallback,
flat-edge sample boundaries at 12/26 DIP, and invalid per-edge values.
Native test passed (1.86 seconds): two DPI values, bare/content cases,
CPU/GPU output, eight combinations; no painted pixels lost outside the
existing simplified exact region. GPU ordered box bounds match CPU widths.
Logs: target/edge-sizing-unit.log and target/edge-sizing-native.log.

Preview: target/edge-sizing-fixtures/preview.png, synthetic geometry and
fixture captions only, privacy-reviewed. Shows bare sizing and a single
existing-size top section. No live desktop/personal window capture.
Full-shell physical appearance review is owner-run; sandbox startup remains
blocked at QuitHotkey::new/0x80070005. No new live performance, idle or
recovery acceptance is inferred from the geometry/native fixture tests.

Files changed:
- crates/core/src/lib.rs
- crates/config/src/lib.rs
- config/awl.toml
- config/b3-sections.toml
- crates/core/tests/parity.rs (explicit uniform-spec initializers)
- crates/core/tests/b2_geometry.rs (explicit uniform-spec initializer)
- crates/config/tests/edge_thickness.rs (new)
- crates/platform/tests/edge_sizing.rs (new)
- docs/EDGE_SIZING_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md

Git was not run. Suggested commit: Support per-edge border widths with a wider left rail.
## Final verification

91 workspace tests passed; offline release build and formatting passed.
All eight retained uniform-theme CPU BGRA outputs are byte-identical.
Receipt: target/edge-sizing-legacy-eight/receipt.json.
The shipped three-section config also exported successfully through the GPU
path at 960x540. No historical image baseline was changed.
Release executable SHA-256: e0064ed8a892e17576c19c0f587c200bb97059898a7e8864083965bcac4b0979.

Run the rebuilt dev shell after closing the previous Rust instance:

    .\target\release\Awl-Rust-Dev.exe --config config/b3-sections.toml
