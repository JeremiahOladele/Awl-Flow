# B3-GPU frozen prototype protocol

2026-11-04. Written before B3-GPU product implementation or measurement. The owner authorizes one bounded pixel-shader prototype and one measurement round inside B3. If any frozen gate fails, stop and report; do not add rescue machinery. B4 remains unauthorized.

## Architecture frozen before implementation

- One overlay HWND per monitor and the existing four bounded flip-model strip chains. No compute production path, extra rendered HWND, full-monitor texture, new reference oracle or new certification framework.
- A D3D11 pixel shader evaluates the same ordered field: ordered border boxes, ordered window subtraction, legacy/section unions in configuration order, straight-edge fillet guard, screen fillet, opaque/full-cover exclusion. Physical pixel centers convert to monitor-local DIPs before evaluation.
- Antialiasing is `coverage = saturate(0.5 - d / max(length(float2(ddx(d), ddy(d))), 1e-4))`. The derivative magnitude corrects the blended field when it is not an exact signed-distance function. Degenerate gradients fail transparent rather than fabricate coverage.
- D2D/DirectWrite renders label glyphs into bounded per-strip textures. The final pixel shader multiplies label coverage by both its own-section mask and the same final field coverage, so no stale CPU clip is used during motion. CPU f64 contours remain the exact-settle input source, parity oracle and CPU-D2D fallback.
- Shader HLSL is embedded and compiled once at startup through Windows' system `D3DCompile`; no third-party DLL is shipped. Prototype tradeoff: simple source/feature fallback and auditable HLSL, at the cost of startup compiler availability and compile latency. Compilation/feature failure selects the unchanged CPU2x D2D path. A device-removed/reset/hung render error recreates the graphics device in CPU mode and rebuilds scenes; an injected removal test must exercise that recovery.
- Exact regions are built on one background worker blocked on a condition variable, with latest-request coalescing and a posted UI wake on completion—no polling or idle pacing. Motion first installs the existing conservative shared-contour region. A latest matching exact result is installed only at settle. B2 window retreat uses the same path.
- Closed polygons are simplified at a frozen maximum perpendicular error of **0.25 physical px**. Ring validity/topology and painted-pixel containment are checked; any invalid or coverage-losing simplification falls back to the unsimplified polygon. The existing2px physical input halo is unchanged.

## Frozen CPU/GPU parity gate

This is an implementation parity check against the existing CPU f64 field, not a new visual oracle. Sample identical physical coordinates and locate zero crossings on the same0.25-physical-pixel grid with bisection. Fixtures cover all four edges;96/120/144/192DPI; attached/mid-depth/zero-depth sections; ordered overlapping windows; rounded bites; gaps/corner wrapping/short fillets; straight-edge guard; visible-taskbar yield true/false; opaque/maximized/full-cover exclusions; and legacy geometry.

- maximum CPU/GPU zero-crossing displacement: **<=0.25 physical px**;
- nearest-rank p99 displacement: **<=0.10 physical px**;
- identical sign whenever the CPU point is farther than0.25physical px from zero;
- identical foreground-component and hole topology.

The production shader must be the shader tested. No fixture-specific formula, tolerance change or exclusion after results.

## Frozen live gates

Machine/display:1600x900 at the current DPI/refresh, release build, dedicated fixture only. Percentiles use nearest rank and retain every measured active update.

1. Render-thread CPU work, measured from field-parameter preparation through label/pixel draw submission, excluding measured Present/commit wait and the background contour/region worker:
   - at least100 live updates on repeated fixture maximize/restore push-back;
   - at least100 live updates of a scripted title drag across the border;
   - each set independently: median<=8ms and p99<=16ms.
2. Per-chain frame pacing from PresentMon when available, otherwise DXGI frame statistics with the limitation explicit. Never concatenate the four chains. For each active transition: no interval above2x the nominal refresh period; record the count above1.5x. The first update reaching90% of the target depth must occur no later than175ms after the triggering event (the nominal60Hz result is150ms).
3. Settled idle: application counters show zero additional presents/commits and no transition pacing over the marked observation. This is bounded counter/source evidence, not the owner-deferred300-second B4 ETW trace.
4. GPU timestamps, separately reported for bounded strip allocations at1600x900,2560x1440 and3840x2160. Report median/p99, strip dimensions, label work inclusion and positive control; these are scalability observations, not substitutes for live frame pacing.
5. Existing bounded original-script visual comparisons only, all frozen thresholds unchanged. Identical-looking failures are disclosed as comparator artifacts and not investigated further.
6. Report working set, private bytes, chain/label texture bytes and measured/shared GPU memory. No new memory PASS target.

## Required stop report

Report every gate, maximum CPU/GPU difference, device-loss/fallback result, exact-region coalescing/settle coverage, B2 retreat cost, six role verdicts and all limitations. Snap/virtual-desktop/Explorer-restart and owner physical clicks during motion remain open. Privacy rules apply to every capture. Stop after this one prototype/measurement round whether it passes or fails.
