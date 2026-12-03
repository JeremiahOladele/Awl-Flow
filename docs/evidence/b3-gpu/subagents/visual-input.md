# B3-GPU visual and input role review

2026-11-04. Independent design review only; no product code, threshold, reference tool, screenshot, or desktop input was changed by this role. **Verdict: OPEN pending implementation and measured evidence.** The design can preserve one HWND and the existing strip chains, but the GPU field and asynchronous input paths must satisfy the invariants below before either role can pass.

## Visual path review

The current renderer draws the CPU contour and DirectWrite labels together into a bounded2x D2D scratch bitmap, then resolves into each existing flip-model strip. Replacing only the frame fill with a pixel shader while leaving labels clipped by the current CPU `SectionLabel.clip` would not meet the new contract during motion: the label clip would be stale until the background CPU contour completes, and the GPU and CPU coverage edges could differ.

Recommended bounded prototype composition:

1. Keep the existing per-strip flip chains, DirectComposition visuals, one monitor overlay HWND, and CPU f64 contour/fallback.
2. Render placeholder labels with D2D/DirectWrite into bounded transparent label resources. The final pixel-shader pass computes the ordered field and multiplies both frame and label contribution by the same final field coverage. A label must also be masked by its own section operand, preserving the current “section contribution AND final field” rule. A small per-section label texture/atlas plus section index is acceptable; a full-monitor label texture is not.
3. Use derivative-corrected physical-pixel coverage in the pixel shader, e.g. `saturate(0.5 - d / max(length(float2(ddx(d), ddy(d))), epsilon))`, with the exact chosen epsilon and coordinate units documented before comparison. The polynomial blend is not an exact SDF, so the uncorrected diagnostic `saturate(.5-d)` is insufficient.
4. Preserve ordered operands and guard/taskbar policies exactly. f32 shader parameters must be produced from the same validated config/window order as the f64 field. Do not reorder smooth unions or substitute rectangles for rounded fields.
5. The offscreen GPU export must feed the existing `tools/b3-visual-run.js` / `tools/b3-compare.js` path unchanged. CPU contours remain the comparator's production geometry input; no shader-specific tolerance or oracle is permitted. Retain every failed metric and inspect each failed crop only once per owner policy.

Bounded visual checks required:

- Re-run the existing eight B3 cases: all four edges, attached96DPI and pushed120DPI, with the unchanged IoU/alpha/geometric/topology limits.
- Add no new comparator. Exercise the already-covered section corners, window-bite corners, viewport corners, short guard taper, taskbar true/false, overlapping windows/order and opaque/maximized exclusion through existing fixtures where available.
- Repeat the native oversized-label matrix and final-field-hole check against GPU-composited output. Require zero label ink beyond its own section and final field outside the existing documented2px coverage fringe.
- Compare device-loss fallback output through the same existing cases. A fallback activation is not a visual PASS unless it produces the established CPU2x output and retains D2D/DWrite labels.

## Asynchronous exact input region review

`SetWindowRgn` must remain on the overlay/UI thread; the worker may build and own an `HRGN`, then post an event/message carrying a generation-tagged result. A safe latest-only design is:

- On every changed B3 section or B2 window-retreat state, install the existing conservative shared-contour region before presenting the changed GPU frame. Subtract opaque/maximized rectangles and suppress the monitor entirely in fullscreen exactly as today.
- Submit an immutable CPU f64 field/geometry request with `(monitor, generation)`. Use one bounded latest-value slot: replace any queued-but-not-started request, never grow a queue. A blocking worker or transition-scoped worker may build without polling; completion wakes the UI with `PostMessage` or the existing event mechanism.
- Apply an exact result only if its generation equals the latest request and the monitor is not fullscreen/device-reset. Drop stale handles by RAII. If a newer event arrives after an exact install, reinstall the conservative region before drawing that newer frame.
- Continue the conservative region after visual motion settles until the latest exact result is installed. “Settle” input correctness is the exact-install completion, not merely the final GPU present.
- Use the proposed **0.25 physical-pixel** closed-ring simplification tolerance before integer GDI conversion. Define it as maximum perpendicular displacement from the original physical contour. Validate closure, orientation/alternate-fill topology, no new self-intersection and no removed component/hole; fall back to the unsimplified ring on any failed validation. Preserve the existing <=2physical-pixel contour halo after simplification. This makes0.25px a performance policy, not a relaxed visual/input threshold.
- The worker must stop and release results during shutdown/device rebuild. No wait/poll loop may run when idle.

The B2 path currently calls exact `Region::for_frame` synchronously for every retreat event. The prototype must route B2 through the same conservative-first/latest-exact worker. The conservative B2 region must be derived from shared frame geometry, not a broad full-monitor rectangle, and taskbar/opaque/fullscreen exclusions must match current policy.

## Predeclared input tests

1. **Simplification invariant:** for normal/pushed sections, window bites, short fillets, overlap variants and taskbar true/false, every simplified ring has measured maximum segment distance <=0.25physical px, same component/hole count and no self-intersections. Cases that cannot prove this must log unsimplified fallback.
2. **Latest-generation coalescing:** deterministically stall request A, enqueue B then C, release A, and verify A/B are never installed; C alone wakes the UI and becomes exact. Repeat across shutdown, fullscreen entry and device rebuild. No queue exceeds one pending request.
3. **Paint ownership at exact settle:** export actual GPU output, install the returned native region, and test every nonzero-alpha shape pixel against `PtInRegion`; require zero misses across four edges, intermediate/reversal states, windows/fillets/taskbar and 96/120DPI. Then compare installed membership against the exact CPU region outside the existing fringe. This reuses native coverage methods, not a new oracle.
4. **Conservative transition:** prove every GPU-painted shape pixel is owned before each present for B3 push/recovery and B2 retreat. Explicitly count transparent pixels captured during motion; do not describe the superset as exact click-through.
5. **Settle input lifecycle:** after the final generation installs, click shape edge/corner/concave join and first-click an unfocused underlying fixture immediately outside it; require no lost shape click and no stale capture. Helper activation limitations and owner manual evidence remain separate.
6. **Failure/fallback:** force the renderer's documented device-loss hook while work is queued. Stale GPU-era regions must not install; CPU fallback frame and matching exact CPU region must recover without stealing focus.

## Role disposition

- **Visual: OPEN.** A pixel shader is compatible with the existing comparator only if GPU-composited labels use the same shader field mask and the unchanged eight-case run passes or reports retained artifacts exactly as directed.
- **Input: OPEN.** The latest-only worker/0.25px simplification design is feasible, but no implementation yet proves native ownership, B2 coalescing, exact settle, device-loss cancellation, or real motion clicks.

The frozen CPU/frame/GPU/memory gates and PresentMon/DXGI measurements belong to the performance role. Snap, virtual-desktop switch and Explorer restart remain the window-tracking role. No B3-GPU completion is inferred from this review.

## Final implementation/evidence audit — 2026-11-05

This follow-up inspected the implemented pixel shader, GPU export matrix, f64/GPU console result, asynchronous region source, existing native input/label results and the forced device-loss log. No product code, threshold, fixture, screenshot or input action was changed by this role. The owner stop rule applies because device-loss recovery failed.

### Visual evidence

The existing comparator was reused without threshold changes. All eight production pixel-shader exports report `raster_scale=1 gpu_export=true`, cover all four edges at attached96DPI and pushed120DPI, and pass:

- **8/8 PASS**, topology PASS in every case and zero disputes farther than one pixel;
- minimum IoU `0.9999653889` (limit `0.995`);
- maximum whole-image alpha MAE `0.0058901` (limit `2`);
- maximum boundary alpha MAE `0.4993197` (limit `16`);
- maximum contour distance `0.0196014px` (limit `0.5px`);
- maximum case p99 contour distance `0.0017006px` (limit `0.25px`).

No comparator artifact or failed crop exists in this bounded matrix. The result is scoped to the eight label-empty fixtures under [visual/matrix](../visual/matrix); it does not certify live pacing, fallback rendering or nonempty GPU labels.

Console-only parity evidence supplied by root (no raw evidence file was persisted): `48` cases / `1,534,158` samples, reported maximum f64/GPU field-value difference `0.000066412` physical px, p99 `0.000061035`, `1,527,558` far-from-zero sign checks and zero sign failures. Those values are far below the frozen `0.25px`/`0.10px` numeric limits. However, the implemented test samples every third strip pixel and compares signed field values; it does **not** implement the frozen0.25px zero-crossing+bisection grid or explicit component/hole topology comparison, and it does not visibly enumerate the taskbar true/false and legacy fixtures. Treat this as strong sampled field-parity evidence, not full completion of the written parity protocol.

The shader preserves ordered boxes/windows/sections, uses the frozen derivative correction, and composes a D2D/DirectWrite label surface through final-field coverage. D2D applies the label's rounded own-section mask first. The existing explicit native label tests still pass all16 edge/DPI/depth cases with `region_misses=0`, `label_escape_beyond_2px=0` and `final_escape_beyond_2px=0`; final-hole checks pass at96DPI (`3,036`) and120DPI (`4,959`) checked pixels with zero escapes. These tests call the established CPU export path, while the eight GPU comparisons use empty labels. Therefore GPU nonempty-label clipping is source-reviewed but **not independently raster-verified**.

### Input and exact-region evidence

The implementation has the required event-driven shape: one condition-variable worker, a single replaceable pending request, f64 contour construction,0.25px simplification with orientation/simple-ring/error checks and unsimplified fallback, generation-tagged completions, `PostMessage` wake and UI-thread `SetWindowRgn`. An in-flight result is discarded when a newer request is pending; the UI also discards any completion whose generation is no longer current or while section/window motion remains active. GPU B3 and B2 window-retreat updates both install the conservative region and submit the latest f64 request. There is no polling loop.

The existing native motion test reports `818,270` conservative-region painted-pixel checks, zero misses and exact settle membership restored across four edges/seven depth-reversal states. That test uses `Region::for_frame` / synchronous exact installation, not the new simplified background-worker result. There is no deterministic A/B/C worker-coalescing test, no recorded wake/queue bound result and no native painted-pixel containment run against `Region::for_frame_simplified`. Consequently latest-only wake/coalescing is **PASS by bounded source review only**, while simplified exact-settle containment remains OPEN. The completion channel itself is unbounded, although generation checks prevent stale installation; no stress result bounds accumulated completed messages.

Physical clicks during conservative motion and immediately after the new worker's exact settle remain owner-assisted/OPEN. The earlier owner first-click result predates B3-GPU and cannot certify this path. Snap, virtual-desktop and Explorer-restart behavior also remains open under the tracking role.

### Forced device-loss failure and final verdict

The simulated `DXGI_ERROR_DEVICE_REMOVED` reached the intended recovery dispatcher and logged `action=recreate_cpu_fallback`, but CPU scene recreation then failed with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED (0x88980800)`. Source order creates replacement composition targets for the existing HWNDs before dropping the old GPU `FrameScene` targets, matching the observed error. No `device_recovery` success row, fallback visual, exact fallback region or focus-preservation result followed.

- **Visual verdict: bounded GPU field rendering PASS for the eight unchanged label-empty comparator cases; GPU label and fallback visual evidence OPEN.**
- **Input verdict: conservative coverage PASS only for the earlier synchronous native test; worker source/coalescing review PASS bounded, but simplified exact-settle containment and physical motion/settle clicks OPEN. Device-loss/fallback input recovery FAIL.**
- **Overall B3-GPU verdict: FAIL / STOP.** Device-loss recovery is a frozen architecture gate. Do not infer completion from the successful visual matrix or sampled parity result, and do not add rescue machinery in this prototype timebox.
