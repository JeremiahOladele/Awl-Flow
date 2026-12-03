# B3-GPU Round 2 adversarial audit

Date: 2026-11-13
Scope: evidence/protocol audit only; no product code changed.

## Verdict

**FAIL / STOP.** D072 and `B3_GPU_REPORT.md` overstate Round 2 as “all automated gates pass.” At least one frozen numeric gate fails in the retained raw evidence, and several other frozen gates were not measured by their predeclared protocol. The current evidence supports a successful narrow recovery experiment and good sampled CPU timings, but it does not support closing B3-GPU.

## Gate audit

| Frozen item | Independent disposition | Evidence/reason |
|---|---|---|
| CPU/GPU parity | **NOT MEASURED AS SPECIFIED** | `b3_gpu_parity.rs` compares CPU/GPU signed-distance values on a stride-3 sample grid. It does not locate zero crossings on the frozen 0.25-physical-pixel grid with bisection, compare component/hole topology, or supply the complete frozen fixture matrix. The reported `0.0000664 px` is a field-value delta, not maximum zero-crossing displacement. No Round 2 raw parity receipt exists in `docs/evidence/b3-gpu-round2`. This is useful sampled parity evidence, not a frozen-gate PASS. |
| Unchanged visual comparator | **SCOPED RESULT PRESENT; ROUND-2 PROVENANCE INCOMPLETE** | Eight matrix export logs were refreshed and reported passing, but Round 2 contains no comparator receipt tied to binary SHA `DD476694...07BA`. The eight cases use empty labels, so they cannot substantiate the report's GPU-label clipping claim. |
| Exact-region worker/input | **OPEN / INSUFFICIENT** | Live logs show latest exact regions eventually installed (13 maximize/restore, 1 drag), but existing `b3_motion_input.rs` exercises synchronous `Region::for_frame` plus CPU `export_frame`, not `ExactRegionWorker`, 0.25 px simplified output, latest-only coalescing, stale completion rejection, or painted-pixel containment after simplification. Source inspection cannot replace those frozen checks. |
| GPU labels | **OPEN** | Existing label/input tests render through CPU `export_frame`; the eight GPU visual fixtures have empty labels. Thus D2D/DWrite label texture composition and final shader masking are implemented but not independently evidenced by the cited tests. |
| Device-loss pre-gate | **PARTIAL, NOT THE CLAIMED PASS** | Raw log has 20 simulated losses and 20 GPU recoveries with no crash. It does not establish zero COM leaks: there is no live-object/leak diagnostic. Per-trial handle deltas begin `+3,+3,-3`, then stabilize; first `handles_before=267`, final `handles_after=271`, so “handle delta = 0” is not true for the whole recorded run. Only 2 of 40 `section_motion` records are active; the harness uses discrete `SetWindowPos` calls without a move-size lifecycle, so “20 trials during active motion” is unsupported. CPU fallback is logged, but only as an intermediate recovery step. |
| Live render-thread CPU | **PASS for retained sampled metric** | Raw `work` records support 303 maximize/restore and 203 drag updates and the reported medians/p99 values under 8/16 ms. This does not cure another failed gate. |
| Frame pacing | **FAIL** | Recomputing independent-chain `PresentRefreshCount` deltas only within `section_motion active=true` segments (excluding zero/unavailable initial statistics) finds intervals above 2 refresh periods: maximize/restore chains 2/3 have 13/4 such intervals (max 3×/4×); scripted drag chains 0/1/2/3 have 4/5/5/5 (max 4×/5×). Counts above 1.5× are respectively `261,261,261,247` and `30,29,29,27`. This directly contradicts “no interval >2x.” The runner never calculates these counts. |
| Settled idle | **NOT MEASURED AS SPECIFIED** | The runner sleeps one second, then prints only final `exit presents/commits` totals. It takes no before/after counter snapshots across a marked quiet interval and records no pacing-call or pending-worker delta. Blocking `GetMessageW` source structure is supportive, not the frozen counter measurement. |
| Transition time | **NOT RELIABLY EVIDENCED** | The runner's accumulator/parser is not persisted and its hard-coded test checks first-section depth `>=135`, while the report describes 90% of a pushed 126 px depth (`113.5`). The claimed 133.4 ms cannot be reproduced from a retained summary or a clearly defined trigger-to-threshold extraction. |
| GPU scalability | **MEASURED OBSERVATION** | Reported timings are observations, not a PASS limit. Positive-control and per-size median/p99 provenance are outside the Round 2 raw folder; wording should remain measured, not “within limits.” |
| Memory | **MEASURED ONLY / ATTRIBUTION LIMITED** | Frozen acceptance explicitly says no new memory PASS target. Calling 49.14 MiB a PASS against 64 MiB is improper. Working/private values appear only in report prose/runner console (not retained raw output). Logged ~18 MiB GPU usage is explicitly `adapter_scope=system_wide_not_process`, so it is not Awl-attributed GPU memory. The bounded texture counter (7,393,464 bytes) is process allocation accounting and should be described separately. |
| B2 retreat after worker integration | **PARTIAL / REPORTING INCOMPLETE** | The scripted window movement supplies live render-thread costs, and its settle exact build logs `contour_us=160447`, `build_us=172592`, `install_us=269`; the required B2 retreat cost is not explicitly reported with background work separated from render-thread work. |

## Threshold-gaming and divergence verdict

No frozen numeric threshold was visibly edited. However, declaring the stride-3 field-value test a frozen zero-crossing/topology parity PASS is a protocol substitution. Declaring idle from exit totals/source inspection, GPU labels from empty-label visuals, and leak freedom from process handle snapshots similarly exceeds the evidence. CPU/GPU divergence remains open at exclusion/derivative boundaries because the frozen crossing/topology matrix was not run.

Under the frozen stop rule, the retained frame-pacing failure alone requires **STOP and report**. The missing parity/idle/exact-region protocols independently prevent an “all automated gates pass” conclusion.
