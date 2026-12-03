# B1 independent final visual evidence review

**PASS for the static B1 visual regression scope.** Review performed 2026-10-13 after root commit `fd09f6d`, without product/source edits, desktop input or another native launch. This role independently inspected the existing final evidence, rehashed its native outputs and viewed representative actual D2D readbacks. It does not certify first-click activation, motion, real-window tracking or ETW idle behavior.

## Evidence checks

`verified/summary.json` contains **52 passing cases**: thirteen fixtures at DPI **96, 120, 144 and 192**. All 52 individual `metrics.json` records report passing global, crop and topology checks. The matrix covers a full loop, single/three/overlapping gaps, each corner and origin wrapping, the additional right-edge middle gap, fillet cap, hard union, wide border and the empty full-perimeter gap.

`verified/final-binary-equivalence.json` contains 52 `Identical: true` entries and records a passing rerun from the final binary. Independently recomputed SHA-256 for all **104** existing `native.bgra` / `native.contours.json` files matched those entries, with no mismatches. The current executable hash also matches the record: `1ee2c39f4b75cc6ea0535edbb5d317704d514ab4207fe6f99807b891541aa14f`. This independently verifies the files and recorded final-binary identity; the fresh export runs themselves were performed by root, not repeated by this reviewer.

Observed matrix extremes:

| Statistic | Observed | Retained gate |
| --- | ---: | ---: |
| Geometric contour maximum | 0.3535523772 physical px | ≤0.5 px |
| Geometric contour p99, worst case | 0.0099569883 physical px | ≤0.25 px |
| Minimum silhouette IoU | 0.9997527812 | ≥0.995 |
| Maximum global alpha MAE | 0.0100829475 /255 | ≤2 /255 |
| Maximum boundary alpha MAE | 0.9748228273 /255 | ≤16 /255 |
| Disputed silhouette pixels farther than 1 px | 0 across matrix | 0 |

The maximum geometric error occurs at the hard-union 125% corner, a short subpixel diagonal at the sharp inner corner. Its p99 is about `1.43e-6` px, and the inspected magnified crop shows the intended sharp corner. The maximum is below the retained gate; it is not hidden by substituting the smaller p99. Full-gap outputs are empty, with zero contour error/alpha MAE and matching empty topology.

## Method and provenance review

Inspected `tools/compare-visual.js` and `tools/reference-renderer.js`. The reference executes the original HTML script's own scalar math in Node with inert DOM/RAF and a source hash pin: `907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24`. Sections are removed and the simulated window is placed far outside the monitor for B1. The opaque visual oracle uses 8×8 physical-pixel supersampling of the original field sign, excluding labels and the browser's half-resolution bilinear scaling / alpha-245 ramp. It is a geometry coverage reference, not a claimed browser screenshot.

The final geometric measure compares actual production polygon segments against original-script zero contours extracted independently on a **0.25 physical-pixel grid** with field bisection. It samples endpoint/midpoint distances in both directions; viewport and strip-clip edges are excluded as artificial shared clipping boundaries. The separate `alpha50_vs_pixel_sampled_field` diagnostic remains recorded and is correctly distinguished from geometric zero-contour distance. For example, hard-union DPI120's alpha-50 diagnostic maximum is about **0.7099 px**, while actual geometric maximum is **0.3536 px**; conflating these would give an incorrect geometric finding.

Global and local crop gates retain the declared contour maximum/p99, IoU, alpha and far-dispute thresholds. All corner and positive-width gap-end crops participate in acceptance. The test also compares eight-connected foreground component count and four-connected interior-hole count, preventing a global average from accepting a missing island/hole. The empty-interior optimization still compares actual native readback there, so unexpected native coverage cannot simply be skipped. These are finite sampled metrics and connected-component checks, not a formal continuous Hausdorff bound or exhaustive proof over all possible configs.

## Images actually inspected

- `verified/full-120/native-checker-preview.png`: continuous perimeter, even straight thickness and rounded inner corners; no visible strip seam.
- `verified/three-gaps-96/native-checker-preview.png`: distinct configured gaps and short smooth end transitions on different edges.
- `verified/one-gap-192/gap-0-start-native-8x.png`: actual antialiased round end transition, no clipped fringe or unexpected thickened straight band.
- `verified/top-right-corner-120/gap-0-end-native-8x.png`: corner-wrapping gap end with smooth transition and preserved AA.
- `verified/fillet-cap-96/top-left-native-8x.png`: thin-border rounded inner transition without a visible seam or broken edge.
- `verified/hard-union-120/top-left-native-8x.png`: sharp inner corner and the small fractional-pixel AA corner treatment noted above.
- `verified/full-gap-120/native-checker-preview.png`: checkerboard alone, confirming no leftover rendered border.

Nearest-neighbor 8× enlargement intentionally exposes pixel blocks; the observed narrow blended AA fringe is expected. No staircase/clipped-AA defect beyond the retained subpixel tolerances was found in these representative images. The other cases were reviewed through their metrics and hashes rather than a claim that every PNG was visually opened.

No blocking static visual defect was identified. Live mixed-DPI transfer, first-click activation, B2 retreat, B3/B4 sections/motion and zero-idle ETW are outside this review and retain their own honest statuses.
