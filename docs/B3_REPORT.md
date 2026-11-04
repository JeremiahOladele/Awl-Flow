# B3 report — bounded optimization stopped at frozen CPU gate

2026-11-04. **B3 is IN PROGRESS / NOT DONE.** B2 remains owner-accepted DONE. B4 onward is unauthorized. The complete owner-authorized CPU sequence(a)-(e) was implemented and measured; the frozen8ms median/16ms p99 gate failed, so CPU optimization stopped. The required GPU check is a standalone feasibility diagnostic only. No production GPU path was adopted.

The candidate retains one rendered HWND per monitor, the original ordered field math, the committed2x D2D renderer, the existing reference/comparator and every frozen numeric threshold. It adds strict schema2 sections with placeholder labels, shared draw/input contours, window push-back, transition-only pacing, conservative shared-contour input during section motion, exact input at settle, and 18-DIP labels. No product content, drag/detach, taskbar setting/work-area change, hot reload, new oracle or multiple rendered HWND was introduced.

## Profile-before-change record

The instrumentation-only executable was measured before performance behavior changed. Per-sample timers ran millions of times and heavily perturbed cache/timing, so these two restore rows are attribution evidence—not a replacement baseline or percentile result.

| Component | Restore1 | Restore2 |
|---|---:|---:|
| Field closure evaluation |973.730ms|1,776.229ms|
| Extraction excluding field/assembly |309.487ms|583.131ms|
| Polygon loop assembly |10.588ms|21.007ms|
| D2D frame path |0.856ms|0.842ms|
| Exact native region build |83.761ms|137.384ms|
| Draw submission residual |5.065ms|8.857ms|
| Present/commit wait, excluded |14.745ms|11.493ms|

The previously recorded uninstrumented restore baseline remains790.541/861.690/745.240ms total. Full method and raw log: [B3_PERFORMANCE.md](B3_PERFORMANCE.md).

## Implemented bounded sequence

- Conservative tile influence keys account for all possible transitive section blends plus fillet/extraction padding; unchanged tiles are reused.
- Row blocks are skipped only when a documented Lipschitz distance bound proves one sign. Opaque discontinuities disable the optimization.
- Dirty tiles use at most four scoped workers. Threads terminate when each contour build completes; no idle pool or polling exists.
- During section motion, a cached nominal-depth shared contour is installed before paint and opaque exclusions are subtracted. The exact current shared region is restored on the settle update. Transparent pixels inside the superset can be intercepted during motion by design; exact click-through is claimed only at settle.
- Label clip paths and text formats are cached with bounded32-entry caches. Label size scales physically to remain18DIP.

Independent optimization tests pass cached/fresh transitive section chains, forward/reverse order, merge40/128/512, distance-skip enabled/disabled geometry,133,024 direct samples in4,157 bounded row blocks, and350,208 nominal/current containment samples. Native motion-region testing covered818,270 alpha-positive pixels across all four edges and seven depth/reversal states with zero misses, followed by exact region-membership restoration. This is installed-region evidence, not OS click injection.

The font rerun passes16 all-edge x96/120DPI x nominal/pushed native label cases plus the96/120 final-field-hole checks. A separate source test verifies18DIP at96/120/144/192. The existing eight bounded original-script visual comparisons remain8PASS with unchanged thresholds; no new all-case visual certification was built or run.

## Frozen performance gate

Same1600x900 dedicated-fixture maximize/restore path, release build, detailed per-sample profiler disabled. Work wall time subtracts measured Present/commit waits. Aggregate process CPU is separately retained because Windows reports it in coarse15.625ms quanta and scoped workers can accumulate more CPU than wall time.

| Set | N | Work median | Work p99 | Frozen requirement | Result |
|---|---:|---:|---:|---|---|
| Maximize + restore |16|10.320ms|696.040ms|<=8ms / <=16ms|**FAIL**|
| Restore only |4|492.721ms|696.040ms|<=8ms / <=16ms|**FAIL**|

Restore updates were202.409/506.275/479.167/696.040ms work wall. Elapsed motion steps after the initial event were225.948/534.681/515.444ms, so recovery completed in four updates rather than about nine60Hz updates and was not about150ms. The no-missed-update condition is therefore not met. The16-event sample establishes failure; it is not a long-run p99 certification.

The same code path observed two B2 window-retreat crossings at70.291ms and94.645ms work wall. Exact region building dominated at45.256ms and69.113ms; contour work was17.870ms and16.021ms. Two events are reported as observations, not percentile proof.

## GPU feasibility recommendation

After—and only after—the CPU failure, the standalone D3D11 diagnostic ran on the actual Intel UHD adapter over four bounded strips. Five warm-ups and60 measurements per mode:

| Mode | GPU median | GPU p99 | CPU submit + top-strip readback median/p99 |
|---|---:|---:|---:|
| Clear positive control |0.223ms|0.281ms|0.783/1.036ms|
| Original field subset,2x2 samples |2.946ms|3.359ms|3.549/6.117ms|
| One-distance analytic clamp |0.965ms|1.033ms|1.506/4.427ms|

The active checksums differ. The experiment has no HWND, D2D/DWrite labels, swapchain/DirectComposition, original-reference parity, real hooks, exact input contour extraction or end-to-end frame timing. It does not pass the frozen B3 product gate.

Recommendation, requiring separate owner approval: prototype the unchanged ordered field in a pixel/compute shader within the existing bounded strip chains; derive analytic antialiasing from distance with an explicit gradient correction; keep the conservative CPU shared-contour region during motion and build the exact CPU contour only at settle. Adoption would require frozen visual parity, real input recovery, end-to-end flip-chain timing and resource measurements. [Diagnostic report](evidence/b3/gpu-feasibility.md).

## Six role verdicts

| Role | Verdict | Evidence / open issue |
|---|---|---|
| Geometry | **PASS bounded invariants** | Existing original-script parity44,550samples plus optimization cache/skip/superset invariants pass. This does not pass live timing. [Report](evidence/b3/subagents/geometry.md). |
| Visual | **PASS bounded; OPEN architecture** | Eight existing-script cases pass unchanged gates; native label/clip rerun passes after18-DIP fix. GPU diagnostic has no visual parity, so GPU product rendering remains open. [Report](evidence/b3/subagents/visual.md). |
| Input | **PASS generated-region coverage; OPEN physical motion input** |818,270 painted-pixel checks, zero misses, exact settle restoration. Earlier owner section/first-click test predates conservative-motion input. No physical click-during-motion PASS. [Report](evidence/b3/subagents/input.md). |
| Window tracking | **PASS bounded existing behavior; lifecycle OPEN** | Event-driven tracking/push path remains. B3 snap, virtual-desktop switch and Explorer restart were not repeated after this candidate. [Report](evidence/b3/subagents/window-tracking.md). |
| Performance-idle | **FAIL frozen active gate; idle trace deferred** |10.320ms combined median and696.040ms p99; restore median492.721ms. CPU work stopped. No idle worker/polling added; definitive300s ETW remains owner B4. |
| Adversarial | **PASS bounded math/source review; checkpoint OPEN** | Conservative influence/transitive blend, Lipschitz skip disabling, bounded-worker lifetime and exact-settle conditions reviewed/tested. GPU diagnostic limitations explicit; no threshold gaming or new oracle. Performance failure prevents B3 acceptance. [Review](evidence/b3/subagents/performance-optimization-review.md). |

## Remaining open gates

- frozen CPU/product motion performance;
- owner approval and full parity/input/end-to-end proof for any GPU architecture;
- physical click delivery while the conservative region is active;
- B3 snap/virtual-desktop/Explorer-restart lifecycle matrix;
- definitive idle ETW (owner-deferred to B4).

Source tests and strict Clippy are rerun at closeout. The dev overlay and dedicated fixture are closed. No desktop screenshot was captured during profiling/optimization; retained new evidence is text/generated geometry only. **Stop here for owner review; do not start B4.**
