# B2 owner closeout: original 2x visual failures

Current owner disposition (2026-11-04): **B2 DONE with accepted limits**. Four reviewed 96-DPI cases are (b) comparator artifacts; seven other numeric results remain open. Original FAIL metrics and thresholds are unchanged. [Classification and hairline counts](OWNER_DISPOSITION.md). Earlier review wording below is historical.

Status: OPEN for owner visual review. This is a triage of the preserved original 8x8 reference versus the committed, manually validated 2x renderer. It does not rerender the reference or replace any result. All 15 remain recorded FAIL. No convergence, new supersampling, or analytic A8 work was run for this report.

## Numeric contract retained

Global and each existing crop: IoU >= 0.995; mean alpha error <= 2/255; boundary mean alpha error <= 16/255; geometric max <= 0.5 physical pixels, p99 <= 0.25; disputes farther than one pixel = 0; thresholded topology identical. Alpha values below are byte units out of 255. The owner accepted exact-half 127 versus 128 as a measurement limitation, without changing any product threshold. This report does not extend that acceptance to larger differences.

All 15 pass geometric max/p99, mean/boundary alpha, and far-dispute limits globally. Failures are crop IoU, four global IoUs, and four thresholded topology comparisons. The thresholded topology is the alpha >= 128 mask, not proof that a translucent contour is absent.

## Triage interpretation

- (a) Product-side candidate: native edge coverage differs from the mathematical contour by several alpha units. This can produce a faint one-pixel edge change and must remain visible in owner crops. No broad geometric displacement or missing opaque region is established by these failures. Visibility at normal scale remains for image review.
- (b) Measurement-dominated candidate: the old 8x8 reference aliases a sub-half-coverage rim to alpha 128; the native renderer preserves a translucent rim below 128. A binary mask then turns a faint alpha difference into zero IoU or changed topology. This is not evidence that no rim exists.
- Mixed means both effects occur in the same case. Existing historical dense/area diagnostic values below are cited only as previously recorded evidence, not a newly certified replacement oracle.

## All 15 cases

### custom-margin-radius-96

Provisional classification: (a) Product-side coverage candidate; mixed with reference sampling. Sparse edge pixels, not a missing border segment.

Failed metrics (none suppressed): crop `window-0-top-left` IoU 0.994535519126 < 0.995 at [264,0,72,72].

Geometry: max 0.00475900938px, p99 0.00188522485px. Global alpha MAE 0.00265817901/255; boundary alpha MAE 0.259510358/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (273,20): 112 / 128; area 118.63693.
- (692,24): 120 / 128; area 122.14138.
- (932,42): 131 / 123; area 131.01284.
- (927,506): 143 / 124; area 133.85447.
- (926,507): 143 / 124; area 133.85448.

Source: [metrics](raster2x-final/custom-margin-radius-96/metrics.json), [reference](raster2x-final/custom-margin-radius-96/reference-8x8.png), [production](raster2x-final/custom-margin-radius-96/native.png).

### overlap-reversed-creation-120

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-2-top-left` IoU 0.977011494253 < 0.995 at [405,0,90,90].

Geometry: max 0.00621446675px, p99 0.00145965801px. Global alpha MAE 0.00778641975/255; boundary alpha MAE 0.68/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (453,0): 128 / 119; area 116.16943.
- (442,1): 124 / 128; area 122.60805.
- (351,30): 120 / 128; area 118.72898.
- (343,32): 128 / 123; area 122.51953.
- (1155,636): 131 / 119; area 131.78033.

Source: [metrics](raster2x-final/overlap-reversed-creation-120/metrics.json), [reference](raster2x-final/overlap-reversed-creation-120/reference-8x8.png), [production](raster2x-final/overlap-reversed-creation-120/native.png).

### overlap-reversed-creation-144

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-0-top-left` IoU 0.925 < 0.995 at [576,0,108,108].

Geometry: max 0.00499658578px, p99 0.00127162692px. Global alpha MAE 0.00570216049/255; boundary alpha MAE 0.825595829/255; far disputes 0. Disputed mask pixels 16.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (613,0): 128 / 123; area 119.40674.
- (614,0): 128 / 119; area 116.79199.
- (435,9): 116 / 131; area 119.99452.
- (434,10): 120 / 131; area 121.75009.

Source: [metrics](raster2x-final/overlap-reversed-creation-144/metrics.json), [reference](raster2x-final/overlap-reversed-creation-144/reference-8x8.png), [production](raster2x-final/overlap-reversed-creation-144/native.png).

### overlap-reversed-creation-192

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-0-top-left` IoU 0.983606557377 < 0.995 at [768,0,144,144].

Geometry: max 0.00405277023px, p99 0.00105214672px. Global alpha MAE 0.00380883488/255; boundary alpha MAE 0.733469539/255; far disputes 0. Disputed mask pixels 15.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (828,0): 128 / 119; area 118.28613.
- (1465,22): 131 / 123; area 127.91439.
- (566,45): 112 / 128; area 119.94503.
- (558,50): 124 / 128; area 126.67049.
- (1854,1013): 143 / 120; area 130.70885.

Source: [metrics](raster2x-final/overlap-reversed-creation-192/metrics.json), [reference](raster2x-final/overlap-reversed-creation-192/reference-8x8.png), [production](raster2x-final/overlap-reversed-creation-192/native.png).

### overlap-stable-order-120

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-2-top-left` IoU 0.977011494253 < 0.995 at [405,0,90,90].

Geometry: max 0.00621446675px, p99 0.00145965801px. Global alpha MAE 0.00778641975/255; boundary alpha MAE 0.68/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (453,0): 128 / 119; area 116.16943.
- (442,1): 124 / 128; area 122.60805.
- (351,30): 120 / 128; area 118.72898.
- (343,32): 128 / 123; area 122.51953.
- (1155,636): 131 / 119; area 131.78033.

Source: [metrics](raster2x-final/overlap-stable-order-120/metrics.json), [reference](raster2x-final/overlap-stable-order-120/reference-8x8.png), [production](raster2x-final/overlap-stable-order-120/native.png).

### overlap-stable-order-144

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-0-top-left` IoU 0.925 < 0.995 at [576,0,108,108].

Geometry: max 0.00499658578px, p99 0.00127162692px. Global alpha MAE 0.00570216049/255; boundary alpha MAE 0.825595829/255; far disputes 0. Disputed mask pixels 16.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (613,0): 128 / 123; area 119.40674.
- (614,0): 128 / 119; area 116.79199.
- (435,9): 116 / 131; area 119.99452.
- (434,10): 120 / 131; area 121.75009.

Source: [metrics](raster2x-final/overlap-stable-order-144/metrics.json), [reference](raster2x-final/overlap-stable-order-144/reference-8x8.png), [production](raster2x-final/overlap-stable-order-144/native.png).

### overlap-stable-order-192

Provisional classification: Mixed (a)/(b): local sparse coverage bias plus 8x8 half-mask aliasing; stable and reversed variants retain matching topology.

Failed metrics (none suppressed): crop `window-0-top-left` IoU 0.983606557377 < 0.995 at [768,0,144,144].

Geometry: max 0.00405277023px, p99 0.00105214672px. Global alpha MAE 0.00380883488/255; boundary alpha MAE 0.733469539/255; far disputes 0. Disputed mask pixels 15.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (828,0): 128 / 119; area 118.28613.
- (1465,22): 131 / 123; area 127.91439.
- (566,45): 112 / 128; area 119.94503.
- (558,50): 124 / 128; area 126.67049.
- (1854,1013): 143 / 120; area 130.70885.

Source: [metrics](raster2x-final/overlap-stable-order-192/metrics.json), [reference](raster2x-final/overlap-stable-order-192/reference-8x8.png), [production](raster2x-final/overlap-stable-order-192/native.png).

### taskbar-bottom-96

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): global IoU 0.979531756609 < 0.995; crop `bottom-right` IoU 0.828250401284 < 0.995 at [888,468,72,72]; crop `bottom-left` IoU 0.831730769231 < 0.995 at [0,468,72,72]; crop `window-0-top-left` IoU 0.947932618683 < 0.995 at [0,464,72,72]; crop `window-0-top-right` IoU 0.946319018405 < 0.995 at [888,464,72,72]; crop `window-0-bottom-right` IoU 0.828250401284 < 0.995 at [888,468,72,72]; crop `window-0-bottom-left` IoU 0.831730769231 < 0.995 at [0,468,72,72]; topology native {'foreground_components_8connected': 3, 'interior_holes_4connected': 0} versus reference {'foreground_components_8connected': 1, 'interior_holes_4connected': 1}.

Geometry: max 0.153673814px, p99 0.00185006838px. Global alpha MAE 0.0347125772/255; boundary alpha MAE 3.7026749/255; far disputes 0. Disputed mask pixels 1029.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (932,42): 131 / 123; area 131.01284.
- (25,478): 120 / 128; area 119.63412.
- (957,494): 128 / 119; area 125.75757.
- (959,502): 128 / 123; area 127.48808.

Source: [metrics](raster2x-final/taskbar-bottom-96/metrics.json), [reference](raster2x-final/taskbar-bottom-96/reference-8x8.png), [production](raster2x-final/taskbar-bottom-96/native.png).

### two-half-monitor-windows-96

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): global IoU 0.00541271989175 < 0.995; crop `top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `bottom-right` IoU 0.020979020979 < 0.995 at [888,468,72,72]; crop `bottom-right` boundary alpha MAE 16.301369863/255 > 16/255; crop `bottom-left` IoU 0.027972027972 < 0.995 at [0,468,72,72]; crop `window-0-top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `window-0-top-right` IoU 0 < 0.995 at [444,0,72,72]; crop `window-0-bottom-right` IoU 0 < 0.995 at [444,468,72,72]; crop `window-0-bottom-left` IoU 0.027972027972 < 0.995 at [0,468,72,72]; crop `window-1-top-left` IoU 0 < 0.995 at [444,0,72,72]; crop `window-1-top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `window-1-bottom-right` IoU 0.020979020979 < 0.995 at [888,468,72,72]; crop `window-1-bottom-right` boundary alpha MAE 16.301369863/255 > 16/255; crop `window-1-bottom-left` IoU 0 < 0.995 at [444,468,72,72]; topology native {'foreground_components_8connected': 4, 'interior_holes_4connected': 0} versus reference {'foreground_components_8connected': 2, 'interior_holes_4connected': 0}.

Geometry: max 0.153673814px, p99 0.000616472697px. Global alpha MAE 0.0745852623/255; boundary alpha MAE 12.8540559/255; far disputes 0. Disputed mask pixels 2940.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (3,0): 128 / 119; area 116.91650.
- (956,0): 128 / 123; area 116.91650.
- (959,3): 128 / 115; area 116.91650.
- (959,4): 128 / 111; area 114.79980.

Source: [metrics](raster2x-final/two-half-monitor-windows-96/metrics.json), [reference](raster2x-final/two-half-monitor-windows-96/reference-8x8.png), [production](raster2x-final/two-half-monitor-windows-96/native.png).

### two-half-monitor-windows-120

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): crop `window-0-top-right` IoU 0.973684210526 < 0.995 at [555,0,90,90]; crop `window-0-bottom-right` IoU 0.947368421053 < 0.995 at [555,585,90,90]; crop `window-1-top-left` IoU 0.973684210526 < 0.995 at [555,0,90,90]; crop `window-1-bottom-left` IoU 0.947368421053 < 0.995 at [555,585,90,90].

Geometry: max 0.00187343352px, p99 0.000976083163px. Global alpha MAE 0.0706493827/255; boundary alpha MAE 7.67928073/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (592,0): 128 / 123; area 119.78027.
- (592,674): 128 / 115; area 119.78027.
- (608,674): 128 / 119; area 126.25537.
- (607,0): 128 / 123; area 119.78027.

Source: [metrics](raster2x-final/two-half-monitor-windows-120/metrics.json), [reference](raster2x-final/two-half-monitor-windows-120/reference-8x8.png), [production](raster2x-final/two-half-monitor-windows-120/native.png).

### two-half-monitor-windows-144

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): crop `window-0-top-right` IoU 0.979591836735 < 0.995 at [666,0,108,108]; crop `window-0-bottom-right` IoU 0.959183673469 < 0.995 at [666,702,108,108]; crop `window-1-top-left` IoU 0.979591836735 < 0.995 at [666,0,108,108]; crop `window-1-bottom-left` IoU 0.959183673469 < 0.995 at [666,702,108,108].

Geometry: max 0.00158767173px, p99 0.000595953423px. Global alpha MAE 0.0458659122/255; boundary alpha MAE 5.97075893/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (714,0): 128 / 119; area 116.54297.
- (725,0): 128 / 123; area 116.54297.
- (714,809): 128 / 111; area 116.54297.
- (713,809): 128 / 123; area 124.36265.

Source: [metrics](raster2x-final/two-half-monitor-windows-144/metrics.json), [reference](raster2x-final/two-half-monitor-windows-144/reference-8x8.png), [production](raster2x-final/two-half-monitor-windows-144/native.png).

### workarea-normal-bounds-96

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): global IoU 0.920195306089 < 0.995; crop `top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `bottom-right` IoU 0.983288409704 < 0.995 at [888,468,72,72]; crop `bottom-left` IoU 0.984366576819 < 0.995 at [0,468,72,72]; crop `window-0-top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `window-0-top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `window-0-bottom-right` IoU 0.97772119669 < 0.995 at [888,464,72,72]; crop `window-0-bottom-left` IoU 0.978994271165 < 0.995 at [0,464,72,72]; topology native {'foreground_components_8connected': 3, 'interior_holes_4connected': 0} versus reference {'foreground_components_8connected': 1, 'interior_holes_4connected': 1}.

Geometry: max 0.153673814px, p99 0.000999857618px. Global alpha MAE 0.0426832562/255; boundary alpha MAE 5.59893725/255; far disputes 0. Disputed mask pixels 1945.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (3,0): 128 / 119; area 116.91650.
- (956,0): 128 / 123; area 116.91650.
- (959,3): 128 / 115; area 116.91650.
- (959,4): 128 / 111; area 114.79980.

Source: [metrics](raster2x-final/workarea-normal-bounds-96/metrics.json), [reference](raster2x-final/workarea-normal-bounds-96/reference-8x8.png), [production](raster2x-final/workarea-normal-bounds-96/native.png).

### workarea-plus-taskbar-96

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): global IoU 0.00541271989175 < 0.995; crop `top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `bottom-right` IoU 0.0243902439024 < 0.995 at [888,468,72,72]; crop `bottom-left` IoU 0.0325203252033 < 0.995 at [0,468,72,72]; crop `window-0-top-left` IoU 0.034965034965 < 0.995 at [0,0,72,72]; crop `window-0-top-right` IoU 0.027972027972 < 0.995 at [888,0,72,72]; crop `window-0-bottom-right` IoU 0 < 0.995 at [888,464,72,72]; crop `window-0-bottom-left` IoU 0 < 0.995 at [0,464,72,72]; crop `window-1-top-left` IoU 0 < 0.995 at [0,464,72,72]; crop `window-1-top-right` IoU 0 < 0.995 at [888,464,72,72]; crop `window-1-bottom-right` IoU 0.0243902439024 < 0.995 at [888,468,72,72]; crop `window-1-bottom-left` IoU 0.0325203252033 < 0.995 at [0,468,72,72]; topology native {'foreground_components_8connected': 4, 'interior_holes_4connected': 0} versus reference {'foreground_components_8connected': 2, 'interior_holes_4connected': 0}.

Geometry: max 0.153673814px, p99 0.000616472697px. Global alpha MAE 0.0745852623/255; boundary alpha MAE 12.8540559/255; far disputes 0. Disputed mask pixels 2940.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (3,0): 128 / 119; area 116.91650.
- (956,0): 128 / 123; area 116.91650.
- (959,3): 128 / 115; area 116.91650.
- (959,4): 128 / 111; area 114.79980.

Source: [metrics](raster2x-final/workarea-plus-taskbar-96/metrics.json), [reference](raster2x-final/workarea-plus-taskbar-96/reference-8x8.png), [production](raster2x-final/workarea-plus-taskbar-96/native.png).

### workarea-plus-taskbar-120

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): crop `bottom-right` IoU 0.975757575758 < 0.995 at [1110,585,90,90]; crop `bottom-left` IoU 0.987878787879 < 0.995 at [0,585,90,90]; crop `window-0-bottom-right` IoU 0.947368421053 < 0.995 at [1110,580,90,90]; crop `window-0-bottom-left` IoU 0.973684210526 < 0.995 at [0,580,90,90]; crop `window-1-top-left` IoU 0.973684210526 < 0.995 at [0,580,90,90]; crop `window-1-top-right` IoU 0.947368421053 < 0.995 at [1110,580,90,90]; crop `window-1-bottom-right` IoU 0.975757575758 < 0.995 at [1110,585,90,90]; crop `window-1-bottom-left` IoU 0.987878787879 < 0.995 at [0,585,90,90].

Geometry: max 0.00187343352px, p99 0.000976083163px. Global alpha MAE 0.0706358025/255; boundary alpha MAE 7.67780462/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (1199,616): 128 / 123; area 126.25537.
- (1199,617): 128 / 119; area 119.78027.
- (1199,632): 128 / 115; area 119.78027.
- (0,617): 128 / 123; area 119.78027.

Source: [metrics](raster2x-final/workarea-plus-taskbar-120/metrics.json), [reference](raster2x-final/workarea-plus-taskbar-120/reference-8x8.png), [production](raster2x-final/workarea-plus-taskbar-120/native.png).

### workarea-plus-taskbar-144

Provisional classification: (b) Measurement-dominated thin-rim/mask failure, with (a) residual native coverage bias still visible for owner judgment. No missing opaque region demonstrated.

Failed metrics (none suppressed): crop `bottom-right` IoU 0.980487804878 < 0.995 at [1332,702,108,108]; crop `bottom-left` IoU 0.990243902439 < 0.995 at [0,702,108,108]; crop `window-0-bottom-right` IoU 0.959183673469 < 0.995 at [1332,696,108,108]; crop `window-0-bottom-left` IoU 0.979591836735 < 0.995 at [0,696,108,108]; crop `window-1-top-left` IoU 0.979591836735 < 0.995 at [0,696,108,108]; crop `window-1-top-right` IoU 0.959183673469 < 0.995 at [1332,696,108,108]; crop `window-1-bottom-right` IoU 0.980487804878 < 0.995 at [1332,702,108,108]; crop `window-1-bottom-left` IoU 0.990243902439 < 0.995 at [0,702,108,108].

Geometry: max 0.00158767173px, p99 0.000595953423px. Global alpha MAE 0.0458667695/255; boundary alpha MAE 5.97087054/255; far disputes 0. Disputed mask pixels 6.

Historical suspect pixels (x,y): reference8 / production2x; polygon clipped-area alpha (diagnostic only).

- (1439,743): 128 / 119; area 124.36265.
- (1439,744): 128 / 115; area 116.54297.
- (1439,755): 128 / 111; area 116.54297.
- (0,744): 128 / 119; area 116.54297.

Source: [metrics](raster2x-final/workarea-plus-taskbar-144/metrics.json), [reference](raster2x-final/workarea-plus-taskbar-144/reference-8x8.png), [production](raster2x-final/workarea-plus-taskbar-144/native.png).

## Scoped role verdicts

Visual: OPEN. Original matrix is 69 PASS / 15 FAIL. Owner crops must show preserved reference and production alpha over the same opaque background, with nearest-neighbor zoom and coordinates. At least one failed crop per case is required; multiple disjoint failed regions must remain discoverable through the original evidence links. A threshold-mask illustration alone would exaggerate the thin-rim discrepancy and is insufficient.

Adversarial review of this triage: OPEN, no blanket PASS. No thresholds were changed and no result was relabeled PASS. The 127/128 owner measurement exception cannot justify ignoring native131 versus area119.99 at overlap144 (435,9), or sparse custom-margin under/overcoverage. Conversely, a topology mismatch in an alpha128 binary mask cannot alone establish a visible gap in a still-translucent contour. Owner judgment on the supplied images is required.

No production code or runtime behavior was changed by this report.

## Image inspection: 2026-10-19

All 15 `owner-review/*.png` were opened with the image viewer and inspected, including every displayed crop. Privacy verdict: **PASS for these 15 generated review images only**. They contain generated solid geometry, reference/production labels, and numeric metrics; no desktop, app content, account, chat, personal name, or personal paths. All 15 image SHA-256 values match `owner-review/manifest.json` after inspection. This does not certify future runtime screenshots.

The image inspection sharpens the provisional triage above:

| Cases | Visible finding | Classification after images |
|---|---|---|
| custom-margin-radius-96 | Smooth bite silhouettes match closely; a few antialiased edge pixels differ. No broad gap or misplaced outline is visible in the supplied zoom. | Sparse raster/measurement difference, still numerically FAIL. Owner judgment needed on significance. |
| overlap-stable-order and overlap-reversed-creation at 120, 144, 192 DPI (6 cases) | Both columns show the same thin line along the viewport top above/inside the contributing windows. The line fades differently, with production sometimes extending farther faintly. The overlap variants do not visibly show a different overall bite shape. | Shared visible thin-rim product behavior **plus** sparse raster/measurement differences. Do not classify the entire failure as an artifact. |
| taskbar-bottom-96 | Both columns show a thin continuous viewport-bottom line beneath the taskbar bite, plus vertical edge rims. The large binary topology difference is not a missing native contour: the line exists visibly in both. | Shared visible unwanted rim candidate; alpha128 threshold makes the mismatch look much larger numerically. Product-policy fix should remove paint/input inside the opaque taskbar rectangle without altering the smooth bite outside it. |
| two-half-monitor-windows at 96, 120, 144 DPI (3 cases) | Both columns retain viewport edge lines even though windows span the monitor; top/bottom lines remain visible near the shared edge samples. At 96 DPI binary-mask IoU almost vanishes although translucent lines clearly remain in production. | Shared visible rim product behavior; binary topology/IoU amplification is a measurement artifact, not a reason to retain the unwanted rims. |
| workarea-normal-bounds-96 | Both columns show top/side viewport rims inside the window; the intended lower frame/bite remains broadly matched. | Shared visible rim product behavior plus sparse raster differences. |
| workarea-plus-taskbar at 96, 120, 144 DPI (3 cases) | Both columns show continuous viewport-bottom/side lines, while most of each crop is correctly empty. | Shared visible rim product behavior plus mask/sampling amplification. |

The important distinction is **cross-image difference versus desired product behavior**: two matching reference/production rims can still violate border retreat. A product-policy correction that excludes the interiors of eligible opaque window/taskbar rectangles addresses that visible behavior, whereas improving the renderer or certifying a new oracle is unnecessary for this bounded fix. This is a proposed diagnosis, not certification of a fix; root owns any production change and its tests.

Visual role verdict after image review: **OPEN for shared-rim product correction and owner review**, with the original 15 failures preserved. Privacy for the 15 crops: **PASS**. Adversarial scope: no threshold changes or discarded failures; the original field's shared rim defect must not be relabeled a measurement artifact.

## Bounded final guard review: 2026-10-21

Scope: all 15 new `guard-owner-review` composites were opened individually, all corrected original review composites were rechecked through contact sheets, and the corrected 192-DPI original overlap pair was opened at full image detail. The wider original composites now include the entire right column; their reference/native source pixels and metrics remain unchanged. All 1,352 generated PNGs in `reference-plus-guard` were reviewed across 14 contact sheets. The two dedicated `input/guard` fixture JPEGs were opened individually. SHA-256 inventory: [oct21-guard-image-inventory.json](../privacy/oct21-guard-image-inventory.json), 1,385 current files, final rehash zero changes. **Privacy PASS for this inventory**. No personal app content was observed; GUI pictures contain only the dedicated native fixture and test text.

The labeled old-production → guarded-production rows visibly show continuous straight viewport rims removed from the middle of the covered spans. The guarded shape fades toward the protected corner zones; no raw-rectangle clipping of the smooth bite is visible in the inspected crops. The intended rounded bite silhouettes remain. Short faint corner caps and local antialiased differences remain visible in the guard/reference columns. Those protected corner caps are retained by the owner-approved bounded policy, not suppressed to manufacture an empty-window or IoU result. In two-window and workarea/taskbar cases, projected endpoints retain these caps even when their thresholded mask is numerically unstable. This is a limited visual conclusion from the supplied views, not a universal topology or all-configurations certification.

Separate guard comparison: **23 complete = 12 PASS / 11 FAIL**. All 8 controls PASS; among the original 15 failing identities, four overlap144/192 cases now PASS against the labeled reference-plus-guard and **11 still FAIL**. Original 15 FAIL results remain intact. The guard [review table](guard-owner-review/README.md) lists every retained original/new failed crop and global gate without threshold changes. Remaining failures: custom-margin-radius96; both overlap120 orders; taskbar-bottom96; two-half-monitor-windows96/120/144; workarea-normal-bounds96; workarea-plus-taskbar96/120/144. These numeric failures are **OPEN for owner review**, not accepted by the visual reviewer as a blanket measurement exception. In particular, protected corner alpha-mask IoU/topology remains a failed measurement even when the corresponding translucent cap looks similar in both columns.

Visual verdict: **PASS for the bounded straight-edge rim-removal objective and visible preservation of smooth corner zones in the inspected evidence; OPEN for the 11 unchanged-threshold comparison failures**. Privacy verdict: **PASS for the 1,385-file current inventory**. No renderer replacement, convergence certification, A8 work, numeric tolerance change, or production edit was performed by this review.
