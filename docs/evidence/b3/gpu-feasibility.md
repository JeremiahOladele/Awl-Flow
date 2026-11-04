# Test-only GPU feasibility diagnostic

Status: **MEASURED DIAGNOSTIC COMPLETE; production adoption NOT AUTHORIZED.** This is not a B3 PASS.

`crates/render/examples/b3_gpu_feasibility.rs` is a standalone diagnostic. It creates no HWND and is not linked into the product. The only manifest change is a dev-dependency feature for the Windows shader compiler. Root confirmed that the CPU 8ms median /16ms p99 gate failed after the authorized CPU optimizations before execution was permitted.

It requests the actual hardware D3D11 adapter (no WARP fallback) and reports its identity. Four disjoint bounded textures cover strips in a1600×900 coordinate space:1600×200 top,1600×140 bottom,60×560 left and180×560 right. Their output payload is2,713,600bytes; top-strip staging payload is1,280,000bytes, plus208constant-buffer bytes. These are resource payload calculations, not a measurement of total GPU/driver/process memory. No full-monitor GPU texture is allocated.

The compute shader translates the original `sd`, polynomial `smin`/`smax` formulas to f32. Inputs are a four-piece26DIP border, three synthetic diagnostic window rectangles of real-window sizes, and three attached section boxes with changing depths. These are test inputs, not observed windows. None covers a screen edge, so straight-edge guard weight is zero for this subset; arbitrary window/order/topology/opaque policies are not established. Two coverage modes are measured: four2×2inside samples per pixel, and one-distance-value analytic clamp(.5−d,0,1). The latter is a first-order width assumption; the blended field is not an exact signed-distance function. Neither mode is claimed to match the production f64 contour and Direct2D coverage resolve.

Controls/method: clear-shader control followed by both active coverage modes; five warm-up iterations and60measured iterations per mode, four strip dispatches per iteration. GPU disjoint/timestamp queries surround the dispatch stream and parameter updates; they exclude the subsequent staging copy/readback. A blocking Map on the queued top-strip staging copy is the completion fence before reading query data. No sleep, timer or polling retry loop. Invalid/disjoint/zero timestamps abort rather than fabricate results. CPU wall times include submit and top-strip readback and are therefore a different measurement. GPU elapsed timestamps can include command-stream/CPU submission gaps, not only isolated shader ALU time. The clear readback must be all zero and active readback must contain both painted and unpainted pixels.

Limits: no DirectWrite labels, Direct2D clipping, DXGI flip-chain presentation, DirectComposition, shared native input-region extraction, per-monitor DPI adaptation, production hook integration or end-to-end frame timing. No original-reference parity or visual regression result is claimed. A fast kernel would justify further architectural investigation only; it would not demonstrate that GPU rendering can satisfy the current shared drawing/input geometry contract. No new reference oracle or certification machinery is introduced.

## Measured result

Release diagnostic on the actual `Intel(R) UHD Graphics`, feature level `0xb000`, at the fixed 1600x900 diagnostic viewport. Five warm-ups and 60 measured iterations per row; nearest-rank p99. Persisted raw output: [gpu-feasibility.txt](performance/gpu-feasibility.txt).

| Mode | GPU median | GPU p99 | CPU submit + top-strip readback median | CPU p99 | Positive-control/readback result |
|---|---:|---:|---:|---:|---|
| Clear control |0.223ms|0.281ms|0.783ms|1.036ms|zero nonzero-alpha pixels, checksum0|
| Original field, 2x2 inside samples |2.946ms|3.359ms|3.549ms|6.117ms|123,622 nonzero-alpha pixels, checksum31,428,050|
| Original field, one-distance analytic clamp |0.965ms|1.033ms|1.506ms|4.427ms|123,758 nonzero-alpha pixels, checksum31,450,656|

The two active checksums differ, so the analytic shortcut is not visually/parity interchangeable with the 2x2 diagnostic. Neither was compared with the established reference or production D2D output. The CPU figures deliberately include a blocking top-strip staging readback that a production renderer would not normally perform, but exclude the missing production work listed above.

## Recommendation requiring owner approval

If B3 continues, prototype GPU field evaluation only inside the existing bounded strip chains: translate the unchanged ordered field to a shader, derive antialiasing from the distance value with a documented gradient correction rather than assuming an exact SDF, and keep the conservative shared-contour input region during motion. Build the exact CPU contour/input region only at settle. The prototype must prove original-reference visual parity at the frozen thresholds, exact native input recovery, real flip-chain/DirectComposition end-to-end timing and resource cost before it can replace production drawing. This diagnostic supports investigating that architecture; it does not authorize or establish it.
