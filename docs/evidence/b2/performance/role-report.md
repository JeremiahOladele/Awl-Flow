# Independent B2 performance-idle review

2026-10-14. Status: PASS for near-zero CPU / memory observation in the scoped sample; OPEN for ETW zero-present/no-wake verification and dynamic latency gate.

Exact process: PID 2868, `target/b2-live-final/Awl-Rust-Dev.exe`, SHA-256 C022A77B48244C6DD813B3BF4108B599DB788502A05A3CC10284B9A7578E9BA5. External process-accounting sampler gathered 31 observations over 30.632928 seconds after root announced no GUI activity. CSV and JSON summary are adjacent. Sampler polling is external test measurement, not product polling.

- CPU time increased by 0.015625 seconds: 0.006376% normalized across 8 logical processors (0.051007% of one core). Process accounting has finite resolution; this is not exact zero work.
- Peak private bytes: 15.375 MiB. Peak working set: 38.227 MiB. Handles 281 to 283; threads 4 to 5. A 30-second sample does not establish absence of leaks.
- Runtime log length grew from 22,223 to 22,953 bytes with stale-HWND `window_query_unavailable` event records. Other agent offscreen AA tests were running and created/destroyed windows. The sample is foreground-idle with external event noise, not a perfectly quiet desktop.
- The last render-generation record remains generation 1, 8 presents / 2 commits / 1 enumeration after the known fullscreen restore. No additional generation/present/commit record appeared during this sample. These are application counters, not an ETW/GPU trace.

Source review: product uses blocking `GetMessageW`; hook callbacks enqueue identities and post a message; no timer or sleep-driven update loop found in inspected platform/tracking/main sources. Main returns immediately when no pending events and skips unchanged signatures/geometry. Fullscreen yield hides the overlay without presenting and restores after the state transition. This supports the event-driven design but does not replace actual trace evidence.

Dynamic candidate geometry/region event updates have observed totals around 66–120 ms; do not claim a 60 Hz continuous response or B4 motion gate from these measurements. GPU utilization, ETW wakeups/presents, long-run memory stability, exclusive-fullscreen transitions and multiple simultaneous monitors are unverified here.

## Independent October 16 follow-up

**OPEN for the current candidate's measured idle/resource and dynamic gates.** The earlier 30.63-second observation belongs only to the recorded C022A77B candidate; it cannot certify the later 2x raster-resolve build. That renderer retains one bounded 2x strip scratch bitmap, transposes vertical strips into landscape storage, and reuses its maximum dimensions. `raster_scratch_bytes()` explicitly reports width × height × 4; this allocation is additional to the four double-buffered swap-chain surfaces. Startup `buffers=1920000` is swap-chain pixel storage only, not total graphics allocation, process RAM or resident GPU memory. The scratch must remain included in any new resource report.

Current actual `../runtime/oct16-live.log` has much higher event-update durations than the earlier candidate: generation 1 total 1,369,112 μs, generation 2 317,950 μs, generation 3 589,594 μs, and generation 5 386,120 μs. Other generations include lower fully occluded/unchanged work; none may be substituted for the entire changing-geometry workload. These are observed CPU/group durations under the actual concurrent test environment, not an isolated benchmark or present-interval distribution. They do not support refresh-rate tracking. Root has been notified of this regression.

`../runtime/tests-raster2x.txt` contains 36 enabled workspace tests passed, zero failed, two explicitly ignored; strict all-target Clippy in `clippy-raster2x.txt` passes. Compilation and tests do not resolve performance. The actual exclusive fixture now has a separate scoped input verdict; the documented absence of guaranteed SHQueryUserNotificationState notifications remains. ETW/GPU attribution and a fresh quiet resource sample remain OPEN until their raw evidence is supplied and checked.

### Current-candidate quiet sample and failed ETW attempt, October 16

Exact candidate PID 16708, SHA-256 3FAE6C79B8E64069ECB754251BDF5B98CA82009C2506B798A128E6CB85204FD7. `oct16-quiet-summary.json` and `oct16-quiet-16708.csv` record 30.4047174 seconds, CPU delta 0.046875 seconds across eight logical processors: 0.0192713% normalized (0.154170% of one core). This supports low CPU during the short externally sampled interval, not exact zero work or absence of periodic wakes. Peak working set 46,682,112 bytes = 44.5195 MiB, above the approximate 40 MiB upper target; private bytes 20,492,288 = 19.54297 MiB. Report the working-set miss rather than label the memory budget PASS. This finite sample is not a leak test or total GPU memory measurement.

`oct16-counter-before.txt` and `oct16-counter-after.txt` contain the same last generation 19, 80 presents, 20 commits and two enumerations. This corroborates stopped application submissions for the sampled interval only. Later live-log generations belong to resumed activity and are outside that saved interval; the evolving full log cannot replace these boundary snapshots.

WPR attempt `oct16-wpr-start.txt` failed to enable the system-performance profiling policy, error 0xc5585011. `oct16-wpr-status-after.txt` explicitly says WPR is not recording. **No ETL was captured; zero-present ETW/wake proof is UNAVAILABLE from this attempt, requiring owner capture with sufficient tracing rights.** A failed start and unchanged app counters must not be presented as a successful trace. No GPU attribution or 300-second definitive idle result follows.


## Owner timeboxed closeout — 2026-10-21 (supersedes earlier pending-gate status)

See ../../../B2_REPORT.md and ../CLOSEOUT_ROLE_AUDIT.md for current scoped outcomes. Owner deferred definitive300-second marked ETW/positive controls to B4.44.52MiBWS/19.54MiBprivate are measured observations, neither PASS nor FAIL against the former40MB estimate; proposed64MiBcoreWS is not passed. Exclusive recovery and owner snap/desktop/first-click results remain scoped, not universal.

Current2xrenderer is unchanged. The straight-span-only guard adds no GPUtexture; five alternating contour medians add3.3411/2.4168/6.0072ms for normal/taskbar/overlap, with192/384/192bytes spanstorage. Actual taskbar GPU/input A/B passes; all23guardexports cover1,586,512painted pixels without base-region clipping. New real computer-use maximize/normalDWMx0/clickx1/typing passes under both taskbar settings; helper activation limitation remains. No personal WPFapp/settings/workarea changes. Guard visual results remain12PASS/11FAIL, with acceptance OPEN; no performance, input or build PASS overrides those failures.
