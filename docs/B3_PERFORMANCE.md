# B3 frozen performance gate and profiling plan

2026-11-04. Recorded before profiling/optimization. Owner authorizes existing shared-contour CPU optimizations only, in this order: (a) tile-bounded invalidation including section blend/fillet influence, (b) proven distance-bound inside/outside skips, (c) bounded transition-scoped parallel workers with no idle threads/polling, (d) conservative input superset during motion and exact region at settle with no lost shape clicks, (e) cached label clip geometry.

At 1600×900 on this machine, **total CPU work per animation update (contour + region + draw submission): median <= 8 ms, p99 <= 16 ms**. Visual response about150ms/about9updates at60Hz, no missed updates. These numbers are frozen. Report work wall-time separately from compositor/vsync waits; do not substitute analytic easing tests for live response. Retain original visual/scalar thresholds and field math. Measure B2 window-retreat crossing the border using the same code as well.

Before changing performance behavior, instrument and report field evaluation, contour extraction, polygon assembly, D2D geometry creation, native region build and draw submission. Attribute instrument overhead explicitly; retain a noninstrumented baseline. Capture no personal images. Same dedicated maximize/restore push-back path; steady idle must not pace or present.

After (a)–(e), if median exceeds8ms or p99 exceeds16ms, STOP CPU optimization. Report a GPU-field rendering recommendation and measured feasibility on this GPU within existing bounded strip chains, analytic AA from distance, CPU exact input contour at settle. No production GPU path without separate owner approval. A feasibility test is diagnostic only, not adoption or B3 acceptance.

Remaining gates: real B3 snap/desktop/Explorer restart lifecycle matrix, motion input superset correctness, DIP font consistency, six honest role reports. No B4 implementation, new oracle/certification, relaxed thresholds, extra rendered HWND or taskbar/work-area changes.

## Instrumentation-only baseline (before optimization)

Executable SHA256 D384B221A17B113B77B72C1595A5FE52B68A7F0442BF1D6DAA0CB71C2958E121. Actual dedicated fixture maximize/restore,1600x900. Two restore updates (small sample, not median/p99 certification):

| Component | First update ms | Second update ms |
|---|---:|---:|
| Timed field closure evaluation |973.730|1776.229|
| Extraction excluding evaluation and assembly |309.487|583.131|
| Polygon loop assembly |10.588|21.007|
| D2D frame path construction |0.856|0.842|
| Native exact region build |83.761|137.384|
| Draw submission residual |5.065|8.857|
| Measured Present/commit wait (excluded from CPU work proxy) |14.745|11.493|

Raw timing in evidence/b3/performance/before-optimization-profile.log. Field closure includes monitor/tile clipping and both final and label field evaluations; extraction residual includes timer overhead and allocation/cell traversal. D2D label path creation belongs to draw residual here; frame path is separate. Remaining contour setup/cache/cloning costs are in contour_total_us residual. Sampling timers execute millions of times (2,959,272 and3,648,330calls), perturbing CPU/cache behavior: do not subtract these components from the earlier715ms uninstrumented result as if measured simultaneously. Wall-clock exclusive work is a conservative CPU-work proxy, not scheduler CPU accounting. Final gate runs must disable detailed instrumentation and disclose all compositor waits separately. Previous uninstrumented restore790.541/861.690/745.240ms total remains intact.

Reported table to owner before changing performance behavior; now begin (a).

## Results after authorized steps (a)-(e)

All five steps were implemented without changing the field equations, thresholds, HWND count or idle loop:

1. tile keys omit sections only outside a conservative `section_count * merge_blend + fillet_cap + 3px` influence;
2. a documented Lipschitz bound skips 32-sample row blocks proven uniform, and disables itself for discontinuous opaque overrides;
3. dirty tiles use at most four scoped workers which terminate after the build;
4. section motion installs a cached shared-contour nominal-depth superset before drawing, subtracts opaque exclusions, and restores the exact region at settle;
5. label contour and DWrite format objects use bounded caches.

Independent invariant tests compare cached/fresh geometry for transitive section chains and orders, enabled/disabled distance skips, all samples in4,157 qualifying row blocks, and nominal/current field containment. Native region coverage checked818,270 painted pixels across four edges and seven depth/reversal states: zero misses, then exact membership restoration at settle. This proves installed region coverage for generated paint; it is not a physical click-injection result. During motion the conservative region intentionally intercepts some transparent pixels, so exact click-through is claimed only after settle.

### Frozen CPU gate: FAIL

Actual1600x900 dedicated-fixture maximize/restore run, no detailed per-sample instrumentation. Work wall time subtracts measured Present/commit waits and is the gate proxy. Aggregate process CPU is also shown separately; Windows reports it in coarse15.625ms quanta and it can exceed wall time because scoped workers accumulate concurrently.

| Sample set | Count | Work-wall median | Work-wall p99 | Aggregate-process-CPU median | Aggregate-process-CPU p99 |
|---|---:|---:|---:|---:|---:|
| Combined maximize + restore |16|**10.320ms**|**696.040ms**|15.625ms|1,015.625ms|
| Restore only |4|**492.721ms**|**696.040ms**|804.688ms|1,015.625ms|

The four restore work-wall updates were202.409,506.275,479.167 and696.040ms. Motion `dt` samples after the initial event were225.948,534.681 and515.444ms; recovery used four updates, not the requested roughly nine60Hz updates, and did not complete near150ms. Thus median, p99, response-duration and no-missed-update conditions all fail. The 16-sample p99 is a failure witness, not long-duration p99 certification. [Raw log](evidence/b3/performance/after-a-e-live.log) and [parsed work rows](evidence/b3/performance/after-a-e-work.json).

CPU optimization stopped at the predeclared boundary. No further analytic contour, raster, or production GPU change was made.

### B2 retreat on the same path

Two observed real window-crossing updates with no sections rebuilt three tiles each. They cost70.291ms and94.645ms work wall; aggregate process CPU93.750ms and109.375ms. Exact native region build dominated at45.256ms and69.113ms; contour extraction cost17.870ms and16.021ms. This small two-event observation is not a median/p99 certification. [Raw log](evidence/b3/performance/b2-retreat-live.log).

### GPU feasibility only

The owner-required post-failure diagnostic is summarized in [gpu-feasibility.md](evidence/b3/gpu-feasibility.md). The actual Intel UHD kernel measured2.946/3.359ms GPU median/p99 for2x2 field coverage and0.965/1.033ms for the one-distance analytic experiment. It omits production labels, presentation/composition, reference parity and exact input integration. Production GPU adoption remains unauthorized.
