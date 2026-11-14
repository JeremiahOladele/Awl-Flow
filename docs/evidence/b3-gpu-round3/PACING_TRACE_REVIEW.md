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

## Measurement limits and diagnosis bounded by the collected data

This failing run had WPR ETW tracing and PresentMon active simultaneously on
an Intel integrated GPU. Retained untraced Round 2 logs have `total_us`
medians around 14–17 ms, versus 28.959 ms in this trace. Observer overhead is
therefore likely, but unproven: the data cannot separate tracing overhead from
an on-machine pacing problem.

The active-segment DXGI analyzer counts refresh-counter deltas between Awl
updates. Consequently it reflects event/update cadence too (the scripted drag
posts moves every 25 ms), not just presentation cadence. The values are a
valid result of the frozen traced protocol, but do not by themselves prove a
presentation stall on the owner's untraced desktop.

The data are consistent with render-thread / presentation-path delay rather
than GPU saturation:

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

The owner later authorized one bounded corrective change set, measured without
WPR or PresentMon and explicitly not interpreted against this frozen pacing
gate. Its results are retained in `untraced-comparison.json` and summarized in
the B3 closeout report.
