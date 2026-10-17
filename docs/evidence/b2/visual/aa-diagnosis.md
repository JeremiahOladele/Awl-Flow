# B2 Direct2D antialias diagnosis and offscreen supersampling probe

Status: **a raster fix candidate is measured; the shipping visual gate remains open**. No acceptance threshold was waived. No product code or UI was changed by this role. All images/readbacks are generated shape fixtures, with no personal application capture.

## Locate the error

The refined 0.5-physical-pixel contour version still fails the top-bite DPI96 left crop: IoU **0.9903381643**, six disputed silhouette pixels, versus the required **0.995**. Geometric contour maximum is only **0.0069654028 px**. Refining the contour did not resolve the raster mismatch.

`tools/b2-diagnose-aa.js` independently clips the actual exported production polygons to each disputed unit pixel and computes exact polygon area. Each inspected pixel has one contributing polygon, so overlapping shapes/holes are not being summed ambiguously. F32-quantized polygon areas are effectively identical. Representative observations:

| Pixel | Exact polygon alpha /255 | Original field 256×256 samples /255 | Actual D2D alpha /255 |
| --- | ---: | ---: | ---: |
| (300,0) | 112.96715 | 112.95937 | 128 |
| (288,8) | 109.19702 | 108.86215 | 128 |
| (286,14) | 112.46910 | 112.53914 | 128 |
| (283,22) | 113.55408 | 114.81926 | 143 |
| (282,23) | 113.55408 | 114.81926 | 128 |
| (278,25) | 119.63412 | 119.86588 | 128 |

The entire native alpha histogram contains only **17 values**, `round(n*255/16)` for n=0…16. This is observed four-bit coverage quantization in this rendering path; no unsupported assertion about undocumented GPU internals is needed. The large discrepancy appears at the **path rasterization/AA stage**, rather than the field, polygon location or F32 conversion. Exact polygon coverage is close to the dense reference while actual D2D coverage is materially higher at these pixels. The evidence does not identify the precise internal D2D tessellator/coverage algorithm.

Raw diagnostics are retained under `refined-top-bite-96/polygon-aa-diagnostic.json` and `alpha-histogram.txt`. Additional contour refinement alone is therefore an inefficient response. Insetting geometry to game a binary threshold or loosening the crop gate is not recommended.

## Measured fix candidate

`tools/b2-probe-supersample.js` sequentially launches the existing native offscreen export at 1×, 2× and 4× physical dimensions/DPI while preserving the same 960×540-DIP field/config. It then averages the actual premultiplied BGRA values with an exact arithmetic box filter, rounding once. This CPU downsample is test instrumentation, not an implemented production renderer.

Frozen executable: `target/b2-aa-probe/Awl-Rust-Dev.exe`, SHA-256 **c022a77b48244c6dd813b3bf4108b599db788502a05a3cc10284b9a7578e9ba5**. Exact commands and original native readbacks/logs are under `aa-probe/{1x,2x,4x}`; all factors use the same executable. One worker was used.

| Factor | Left crop IoU | Disputed pixels | Left alpha MAE /255 | Right crop IoU | Both raster crops pass unchanged gates |
| --- | ---: | ---: | ---: | ---: | --- |
| 1× | 0.9903381643 | 6 | 0.0991512346 | 0.9951456311 | NO |
| 2× | 0.9967585089 | 2 | 0.0534336420 | 0.9983739837 | YES |
| 4× | 1.0 | 0 | 0.0281635802 | 1.0 | YES |

These are the two original failing/sensitive window-end crop raster gates only, not an 84-case visual verdict. The high-DPI CLI also recomputes denser contours; that is an explicit confound. Exact area diagnostics above establish that the dominant initial discrepancy is rasterization, but the final production change must be tested with its actual polygon sampling and GPU resolve.

**Concrete production candidate:** retain physical-resolution shared contours/input, render those same contours into a **2× bounded premultiplied D2D intermediate** with a corresponding transform, then resolve to the ordinary DXGI chain with exact aligned 2×2 coverage averaging. A correctly aligned D2D linear bitmap sample at the center of each source 2×2 block is a candidate GPU implementation. Clear the output and intermediate consistently, preserve premultiplied alpha, and avoid color/gamma changes to alpha. Confirm actual GPU output against the unchanged reference suite. If the complete matrix needs 4×, measure that option rather than assuming it is affordable.

Do not simulate this fix in production by multiplying monitor DPI/recomputing geometry: observed contour cost rises from **137,448 μs** at 1× to **620,699 μs** at 2× and **1,277,146 μs** at 4× for these static exports. Those costs are not animation timing evidence. Reusing the same production contours while scaling only the drawing intermediate avoids that particular additional field/contour work; its real rendering cost remains to be measured.

## Memory implications and remaining gate

The measured diagnostic double-buffer pixel-byte estimates are **1,120,000** at 1×, **4,480,000** at 2× and **17,920,000** at 4×. These are bounded-strip pixel bytes, not process working set or total GPU residency. A production design retaining ordinary 1× double-buffer chains plus a single 2× intermediate per strip would add **2,240,000 bytes** (about 2.14 MiB) of intermediate pixel storage for this geometry; 4× intermediates would add **8,960,000 bytes** (about 8.54 MiB). A reusable intermediate sized to the largest strip may reduce that further. Driver overhead, CPU copies and caches are additional and must be measured against the 10–40 MiB process target.

The test's full-frame `.bgra` files are offscreen evidence files, not evidence that production allocates full-monitor GPU textures. A production implementation must preserve bounded strip/panel resources, event-driven updates, shared input geometry and no idle work. After a real render change, rerun all 84 native generated-shape cases, including opaque/full-monitor exclusions and every DPI, then inspect actual previews/crops and measure runtime memory/update costs. Until then the existing crop failure remains retained and the complete visual role is **IN PROGRESS**.
