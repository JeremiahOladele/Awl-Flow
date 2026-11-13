# B3-GPU performance-idle and window-tracking review

Date: 2026-11-04. Independent pre-implementation review. **Verdict: OPEN pending the one authorized prototype and one measurement round.** This role changed no product source, started no UI, captured no screenshot and ran no benchmark. The frozen owner gates are not reinterpreted here.

## Existing-path findings

- `message_loop_motion` blocks in `GetMessageW` at rest and calls `DwmFlush` only while its callback returns active. That remains a suitable no-idle-pacing base, but the prototype needs an explicit pacing-call counter; source inspection is not the zero-present measurement.
- Live rendering currently calls `Present1(1,...)` once for every strip, then `Commit`/`WaitForCommitCompletion`. Its aggregate counters do not distinguish chains, so they cannot pass the new per-chain interval gate.
- Existing `work` timing is a wall-time proxy with measured presentation waits subtracted. Existing process CPU uses `GetProcessTimes`, is quantized in about15.625ms increments and includes all scoped workers. It cannot be reused as the frozen render-thread CPU statistic without a separately delimited render-thread code interval.
- No PresentMon executable was found on PATH or in the local filesystem search. `TESTING.md` already specifies the official PresentMon capture procedure. If it is still absent at measurement time, use supported per-chain DXGI media frame statistics; do not silently combine four strip chains or infer smoothness from application timestamps.
- Renderer errors currently propagate out of the message loop and terminate Awl. There is no device-lost recovery/fallback state machine. Required loss HRESULTs include `DXGI_ERROR_DEVICE_REMOVED`, `DXGI_ERROR_DEVICE_RESET`, `DXGI_ERROR_DEVICE_HUNG` and `D2DERR_RECREATE_TARGET`; record `GetDeviceRemovedReason` where applicable.
- B2 window movement has `EVENT_SYSTEM_MOVESIZESTART/END` and location hooks, but the tracker does not expose a gesture-active state to rendering. Consequently its present path installs an exact region synchronously on each location update. B3-GPU must extend existing lifecycle state rather than infer motion from a timer.

## Required measurement implementation

### Live update CPU gate

Use QPC around only the UI/render-thread parameter preparation and GPU draw submission, ending before compositor/present waits. Exclude background contour/region work by construction. Also record render-thread cycle count or `GetThreadTimes` as a supplemental counter, identifying its resolution; never substitute process CPU for the gate. Emit monitor, transition, generation, chain set and event source with every row.

Use the dedicated native fixture and real hook delivery:

1. Add a test-only command to maximize/restore the real fixture repeatedly. Repeat complete cycles until the log contains at least100 accepted push-back updates after warm-up; do not count commands that produced no Awl update.
2. Add a deterministic fixture controller that performs real `SetWindowPos` steps across the border and waits for an acknowledgement between steps. It is external test orchestration, not production polling or fake geometry. Retain hook events/coalescing and collect at least100 accepted retreat updates after warm-up.
3. Report nearest-rank median/p99, n and maximum for each path separately. Frozen pass limits remain median<=8ms and p99<=16ms. Any failure ends the prototype measurement round.

### Per-chain frame pacing

Give every composition swap chain a stable `(monitor, edge/strip, chain-id)` identity. Preferred evidence is official PresentMon grouped by process and swap-chain. If unavailable, query `IDXGISwapChainMedia::GetFrameStatisticsMedia` for each composition chain and record present count plus QPC sync time; first prove the API succeeds on every active chain. Unsupported/missing statistics are an evidence gap, not a pass.

For each contiguous transition and each chain independently, remove only the first sample, use actual display refresh as the nominal period, retain all stalls, and report n/max, count above1.5x, and count above2x. Frozen result requires no interval above2x. Never concatenate the four sequential strip presents. Record transition begin, first visible GPU frame and final target frame; about150ms completion is measured from those markers, not the easing equation.

### GPU/scalability timing

Use D3D11 disjoint/timestamp queries around the production pixel-shader strip draw, with a bounded query ring. Read an older completed slot without a retry/sleep loop; flush remaining queries once at measurement shutdown. Report invalid/disjoint samples rather than dropping them silently. Measure the same shader/parameter cases separately at bounded strip allocations for1600x900,2560x1440 and3840x2160. Report per-frame and per-chain GPU median/p99/max plus strip dimensions/bytes. These are scalability checks; offscreen larger strips do not claim a real monitor/DPI test.

### Idle and resources

After all work settles, take before/after snapshots across a marked quiet interval of renderer presents, commits, DwmFlush/pacing calls, pending region generations and worker count. Frozen idle result requires zero deltas and no transition worker alive. This is prototype evidence only; the owner-deferred300-second ETW remains a separate B4 item.

Report working set and private bytes for the exact PID, swap-chain/shader/constant-buffer allocation manifest, scratch and region storage, and adapter video-memory usage where the API supports attribution. No memory PASS/FAIL target exists.

## Background exact-region design review

Use one **transition-scoped**, event-driven worker per process (or a bounded equivalent), never one worker per location event. The UI submits immutable CPU f64 field/contour requests with monotonically increasing `(monitor,generation,device-epoch)` keys. A single pending slot replaces an older unstarted request; if a build is in flight, only the latest successor is retained. Completion posts a private window message; no polling. The worker exits after the settled generation is delivered/cancelled, so no region thread remains at idle.

Simplify each closed contour before GDI construction at the predeclared0.25physical-pixel maximum perpendicular deviation. Preserve winding, closure and non-self-intersection, and reject simplification if topology changes. The native settled test must compare the simplified exact region against production paint and the unsimplified region: no painted shape pixel may be lost, including the documented AA fringe. `SetWindowRgn` remains on the UI thread and installs only a completion whose full key matches current state; stale handles are destroyed. Region construction time is reported separately and excluded from the render-thread gate.

Use the existing conservative nominal shared contour throughout both section motion and B2 `MOVESIZESTART`/location motion. On `MOVESIZEEND`, maximize/restore settle, interruption/reversal, event-loss reconciliation, virtual-desktop refresh, fullscreen exit or Explorer restart, submit the newest exact request. Keep conservative input until that exact generation arrives; fullscreen still installs empty input immediately. The UI must not block waiting for the worker. A completion must not activate/focus any application.

Tests required before live claims: stale-generation discard, coalescing to latest, reversal, shutdown/cancel, worker panic/error fallback, monitor/device epoch invalidation, fullscreen empty/recovery, taskbar true/false, no painted-pixel loss at settle, and zero worker/pacing activity after settle. A physical click during motion remains owner-assisted/open.

## Device/shader fallback

Pixel-shader creation/feature failure must select the existing CPU-f64 contour plus2x D2D renderer before any live scene is exposed. Device-loss handling must invalidate every scene, shader query and pending `(device-epoch)` region result; retain/install conservative input, recreate the D3D/D2D/DComposition renderer, then either recreate the pixel shader or use the CPU renderer. Reapply current visuals/regions without activation or a startup re-enumeration.

A deterministic test hook may inject each loss HRESULT at draw/present/commit boundaries and a shader-creation failure; it must exercise the same recovery dispatcher as a real HRESULT. Label that as simulated device loss. A real `GetDeviceRemovedReason` path still requires source coverage and honest runtime reporting; do not claim physical device removal if Windows provides no safe deterministic trigger.

## Lifecycle risks / stop conditions

- A background completion after desktop switch, monitor topology change, fullscreen transition or device recreation can install stale input unless generation and epoch both match.
- Sequential sync-interval1 presents may itself produce >2x per-chain gaps; do not hide this through aggregate frame timestamps.
- Hook coalescing can make command count differ from rendered-update count; only actual Awl update rows count toward each100-update minimum.
- A transition worker that waits indefinitely after settle violates idle even with zero presents.
- If PresentMon/DXGI statistics,100 accepted updates, device-loss recovery, exact settled input or any frozen timing gate fails, stop and report. Do not add a second rescue mechanism within this timebox.

## Final prototype audit — 2026-11-05

The one authorized prototype reached the device-loss test and stopped. Release binary SHA-256 `FFFF4B17152DFA79CE514EA1B0732C7F6EBF18C6736762182D2D7BC44BDA58F8` started on the real1600x900/96-DPI monitor in GPU mode. The injected first live-update error was correctly classified as `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005`). Recovery then created a new DirectComposition target while the old scene/target was still alive and failed with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED` (`0x88980800`). The process exited. [Raw log](../runtime/device-loss.log).

**Performance-idle verdict: FAIL / STOP.** Device-loss recovery is a frozen architecture gate, not an optional robustness test. Detection passed; the required CPU fallback/rebuilt scene did not. No rescue edit is permitted in this measurement round.

**Window-tracking verdict: OPEN / UNMEASURED.** Source now records `EVENT_SYSTEM_MOVESIZESTART/END` in a bounded active-move set and routes changed GPU states through conservative input plus the latest-slot worker. However the failed recovery stopped execution before the >=100 scripted drag updates, settle behavior, snap, virtual-desktop switch or Explorer-restart matrix. No live tracking PASS is inferred from source or older B2 evidence.

### Evidence completed before the stop

- Eight GPU-exported original-script visual cases have `pass=true` at the unchanged comparator thresholds. Export logs identify `gpu_export=true`, and the saved run receipts/actual release binary share SHA-256 `FFFF4B...58F8`; one top-attached case has metrics/export identity but is absent from the three split run-receipt files. This is bounded visual evidence only.
- The pixel-shader scalability figures reported by root are observations, not live product gates:1600x9003.394486/4.318899ms,2560x14405.468228/6.745306ms and3840x21608.219717/10.460708ms median/p99, with a covered control0.635247/1.662160ms. No raw benchmark stdout receipt was found under `docs/evidence/b3-gpu`; only the summarized values are currently retained in `B3_GPU_REPORT.md`.
- Injected shader-unavailable fallback selects the CPU renderer before scene attachment. That scoped startup fallback does not mitigate the failed post-attachment device-removal path.

### Frozen gates explicitly not measured

- maximize/restore render-thread work: **NOT RUN** (required n>=100, median<=8ms, p99<=16ms);
- scripted border drag render-thread work: **NOT RUN** (same gate/n);
- per-chain frame intervals/counts above1.5x/none above2x: **NOT RUN**;
- <=175ms first90% push-back completion: **NOT RUN**;
- marked settled-idle present/commit/pacing deltas: **NOT RUN**;
- process working set/private bytes and process-attributed GPU residency: **NOT RUN**;
- B2 retreat live cost after background-region integration: **NOT RUN**;
- snap/desktop/Explorer lifecycle and physical click during motion: **NOT RUN**.

The application added per-chain `GetFrameStatisticsMedia` capture and GPU timestamp fields, but presence of instrumentation is not evidence for any unexecuted gate. The existing `wall_cpu_work_ns` interval also includes conservative-region installation and is accompanied by process-wide coarse CPU, so its compliance with the narrower render-thread field/parameter/draw interval would have required validation before percentile use.

### Threshold-gaming and CPU/GPU divergence audit

The unchanged eight-case visual comparator shows no threshold change. However the claimed CPU/GPU parity **does not execute the frozen parity protocol**:

- `b3_gpu_parity.rs` compares absolute CPU/GPU field-value differences on a three-physical-pixel stride grid. It does not locate CPU/GPU zero crossings on the frozen0.25px grid with bisection, so its reported “max difference px” is not the frozen maximum zero-crossing displacement.
- It does not calculate bidirectional crossing displacement or topology/component/hole equality. It lacks the frozen taskbar-yield true/false pair, reversed creation-order case, explicit full-cover topology case and exact guard-endpoint/crop-anchor sampling.
- Sign checks beyond0.25px are useful but cannot substitute for the omitted crossing/topology gates. No persisted raw parity stdout receipt was found under `docs/evidence/b3-gpu`; the summarized48-case numbers alone are not reproducible evidence.

Therefore the independent disposition for the frozen CPU/GPU parity gate is **NOT MEASURED AS SPECIFIED**, not PASS. Calling the sampled field-value result a zero-crossing parity PASS would be threshold/protocol substitution, even though its observed f32/f64 deltas are numerically small.

Two additional divergence/input concerns remain unproved:

1. Exact-region simplification checks each ring's orientation, self-intersection and original-vertex distance, but does not check cross-ring component/hole topology or painted-pixel containment before accepting the simplified set. The retained818,270-pixel native motion test predates this worker/simplification path and does not exercise it. Production exact-settle ownership/coalescing is therefore OPEN.
2. `psMain` returns for opaque/full-cover exclusion before evaluating `ddx/ddy`. Quad derivatives at an exclusion boundary can be undefined/divergent, and the eight visual fixtures contain ordinary window bites but no opaque fixture. The distance-only parity shader has no derivative coverage. Opaque/maximized derivative-AA parity is OPEN.

GPU label textures are exercised by the live/export implementation, but the eight visual fixtures deliberately use empty labels; the prior16-label/final-hole tests exercise the CPU2x path unless explicitly rerun with GPU composition. GPU label clipping is therefore not independently passed by those older logs.

### Final role disposition

| Role | Verdict | Reason |
|---|---|---|
| Performance-idle | **FAIL / STOP** | Device-loss recovery failed; all frozen live CPU/pacing/idle/memory gates were not run. GPU scaling is an observation only. |
| Window tracking | **OPEN** | Move-size state exists in source, but >=100 drag and lifecycle/settle scenarios were stopped before execution. |
| Adversarial concern | **FAIL parity claim / OPEN input divergence** | The parity test substitutes field-value error for the predeclared zero-crossing/topology protocol; simplified exact regions and opaque-boundary derivative coverage lack required evidence. No numeric threshold itself was edited. |

This audit supports the stop decision. It does not authorize a recovery fix, another measurement round or B4 work.
