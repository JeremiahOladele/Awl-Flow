# Round 3 pacing-trace review — 2026-11-14

## Scope and provenance

Owner ran `tools/run-pacing-trace.ps1` elevated with the official
PresentMon 2.6.0 console binary. The retained run is
`pacing-trace-valid`; it contains the unmodified `presentmon.csv`, Awl log,
and WPR ETL. Dedicated fixture only; no screenshots were created.

The run contains 456 Awl updates, of which 435 log `section_motion
active=true`, and 1,811 PresentMon records across the four composition swap
chains. This review does not claim a passing idle, transition-time,
label-cost, parity, exact-worker, or device-loss result: the first frozen
gate below failed, so Round 3 stops here.

## Frozen pacing gate: FAIL / STOP

The 96-DPI display refresh period is approximately 16.67 ms; the frozen
limits are no interval above 33.34 ms (2x), and a count above 25 ms (1.5x),
per chain during active motion.

The committed active-segment DXGI analyzer writes
`pacing-summary.json`. It reports the following counts from
`DXGI_FRAME_STATISTICS_MEDIA`; all four chains fail.

| Chain | Active sampled intervals | >1.5x | >2x | Maximum refresh steps |
| --- | ---: | ---: | ---: | ---: |
| 0 | 294 | 294 | 289 | 78 |
| 1 | 273 | 273 | 271 | 77 |
| 2 | 259 | 259 | 254 | 95 |
| 3 | 248 | 248 | 247 | 91 |

Independent PresentMon timing corroborates the failure across the complete
capture. Its per-chain mean `MsBetweenPresents` is 72.54–73.11 ms, maxima are
1,260.59–2,297.38 ms, and 441–447 intervals per chain exceed 33.34 ms. The
full capture includes the prescribed final quiet period, so these PresentMon
counts are corroboration rather than a replacement for the active-segment
DXGI gate.

## Diagnosis bounded by the collected data

The measured primary cause is render-thread / presentation-path delay, not
GPU saturation:

- Awl's 456 update `total_us` values have median 28.959 ms, p95 42.768 ms,
  p99 48.869 ms, and maximum 63.342 ms. 449/456 exceed 16 ms.
- Render-path logs record `draw_submission_ns` around 8–20 ms and synchronous
  present/commit waiting as high as 18.27 ms in the inspected active updates.
  The current code presents each of four chains then calls
  `IDCompositionDevice::WaitForCommitCompletion` each update.
- PresentMon GPU time is much lower: chain means 1.63–4.77 ms and maxima
  26.84–33.41 ms. This does not support GPU busy as the primary explanation
  for the repeated 70+ ms intervals.
- Only two exact-region jobs completed: one after motion had settled at
  generation 3 (372.613 ms contour + 408.677 ms build) and one at final
  settle (252.133 ms + 276.033 ms). They are expensive and remain a risk for
  the owner's occasional fast-drag hitch, but this capture does not establish
  them as the cause of the continuous active-motion pacing failure.
- `d2d_path_ns=0` in the captured GPU path, so this run does not isolate a
  separate D2D label cost. The existing non-empty-label protocol was not
  completed before the failed gate.
- The ETW file was captured successfully but was not processed into a WPA
  scheduling/compositor attribution receipt. Therefore no DWM/compositor or
  OS scheduling contribution is claimed beyond the direct timing evidence.

No presentation-order, worker-priority, label-rendering, field, strip-layout,
or renderer change was made after this result. Such a change would require a
new owner direction because the frozen gate failed and the authorized one
measurement round is exhausted.
