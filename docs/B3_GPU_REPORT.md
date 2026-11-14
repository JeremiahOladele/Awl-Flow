# B3-GPU Report — Round 2 and Round 3 Stop Report

## Round 3 elevated pacing trace — 2026-11-14

**FAIL / STOP.** The owner completed an elevated trace with official
PresentMon 2.6.0. The committed active-segment analyzer records 435 active
updates and fails all four composition chains: chains 0–3 have respectively
289/271/254/247 active intervals above the frozen 2x limit, with maxima of
78/77/95/91 refresh steps. PresentMon independently records mean present
spacing of 72.54–73.11 ms per chain (maxima 1,260.59–2,297.38 ms), while GPU
time is comparatively low (means 1.63–4.77 ms). This is consistent with
render-thread/presentation-path delay; exact-region work is expensive at
settle but is not established as the cause of the repeated active-motion
failure. The run used WPR ETW and PresentMon simultaneously on an Intel iGPU;
observer overhead is likely but unproven. The analyzer measures refresh deltas
between Awl updates and therefore also reflects event cadence, including the
25ms scripted-drag cadence; it does not by itself prove a presentation stall
on the owner's untraced machine. Full receipt and limits:
[Round 3 pacing-trace review](evidence/b3-gpu-round3/PACING_TRACE_REVIEW.md).

Round 3's other requested protocol tools/results are not claimed complete:
the failed first frozen gate stopped the authorized measurement round. The
later bounded D076 closeout below records B3 as **CLOSED NOT DONE**; B4
remains unauthorized.

## D076 bounded post-trace change and B3 closeout — 2026-11-14

The owner authorized one small change set, explicitly **not a new pacing
measurement round** and with no new frozen gates. It removes
`WaitForCommitCompletion` from normal attach/redraw updates (it remains in
device-loss release), presents all four chains before one `Commit`, and keeps
the existing one-thread exact-region worker below normal priority during
section/window motion. The worker is already capped at one thread (within the
owner's maximum of two), retains latest-only coalescing, and returns to normal
priority for exact settled regions. Field math, strip layout, labels, HWND
count, dependencies, and all frozen thresholds are unchanged.

Required regressions: the native motion-region test passed (one ignored
hardware test, 0 misses), and a quick device-loss run logged 20 losses, 20 CPU
fallbacks, and 20 recoveries. This is a quick recovery check, not a renewed
claim that all losses occurred under >=90% active motion.

The same live harness was run without WPR or PresentMon. It is a comparison of
Awl's own distributions only; it makes no pass/fail statement about the old
traced pacing gate. All samples are at least 200 per scenario.

| Scenario | Run | `total_us` n / p50 / p99 / max (ms) | `work` n / p50 / p99 / max (ms) |
| --- | --- | --- | --- |
| Maximize/restore | retained pre-change | 303 / 16.560 / 19.070 / 22.920 | 303 / 2.140 / 4.140 / 5.050 |
| Maximize/restore | post-change | 1,002 / 15.510 / 35.060 / 200.120 | 1,002 / 3.330 / 6.220 / 9.030 |
| Scripted drag | retained pre-change | 203 / 14.250 / 27.380 / 48.140 | 203 / 2.050 / 5.210 / 13.860 |
| Scripted drag | post-change | 208 / 19.150 / 40.140 / 43.810 | 208 / 3.310 / 4.960 / 6.320 |

The comparison does not show an across-the-board improvement: maximize/restore
median `total_us` is slightly lower but its tail is worse, and drag median and
p99 `total_us` are worse. The owner is the visual judge of the occasional
fast-drag hitch.

**B3 is closed NOT DONE under D073/D076.** Known issues: the frozen pacing
gate failed under WPR + PresentMon tracing; the owner observes an occasional
fast-window-drag hitch despite normal use looking smooth; B4 is deferred and
unauthorized; the 300-second idle ETW capture remains deferred to B4. No B4
implementation was started.

Date: 2026-11-10; independently audited 2026-11-13. **B3 remains IN PROGRESS / NOT DONE. Round 2 failed the frozen frame-pacing gate, so the pending manual checks were not started.**
Under decision [D071](DECISIONS.md), the owner authorized option (a): a narrow device-loss recovery fix, then one fresh measurement round on the new binary. B4 onward remains strictly unauthorized.

The measured release candidate is `target/release/Awl-Rust-Dev.exe` SHA-256 `DD476694CCB7D1A6B7339C7285F90D469572AC7AECA9DD60C6AC032A83AC07BA` on one 1600x900, 96-DPI monitor (Windows 11 Pro build 26200, Intel UHD Graphics).

---

## 1. Audited Round 2 result

The initial 2026-11-10 summary incorrectly said that all automated gates passed. The 2026-11-13 audit recomputed independent per-chain refresh deltas from the retained raw logs and found intervals above the frozen 2x limit. Round 2 therefore **FAILS and STOPS**. No threshold was changed and no rescue work was performed. The original raw logs and initially reported values remain on disk; the full independent review is [adversarial-audit.md](evidence/b3-gpu-round2/adversarial-audit.md).

| Gate | Requirement | Round 2 Result | Verdict |
|---|---|---|:---:|
| **CPU/GPU Field Parity** | 48 cases, zero crossings on a 0.25px grid with bisection, topology, max <= 0.25px, p99 <= 0.10px | 1,534,158 stride-3 field-value samples: max value delta 0.0000664px, p99 0.0000610px, 0 sampled sign errors; no zero-crossing displacement/topology measurement | **NOT MEASURED AS SPECIFIED** |
| **Visual Comparison Matrix** | 8 unchanged reference cases (attached 96, pushed 120, 4 edges) | 8/8 reported within thresholds; Round 2 lacks a comparator receipt tied to the measured binary, and fixtures have empty labels | **SCOPED RESULT / PROVENANCE LIMITED** |
| **Injected Device-Loss (Motion)** | >= 20 consecutive trials, 0 crashes, 0 leaked HWND/COM objects, CPU fallback only during loss | 20 losses/recoveries and no crash; whole-run handles 267 -> 271, no COM live-object receipt, and only 2/40 section-motion samples were active | **PARTIAL** |
| **Live Scenario 1 (Maximize/Restore)** | >= 100 live updates, CPU work median <= 8ms, p99 <= 16ms | 303 updates: median 2.144ms, p99 4.145ms, max 5.054ms | **PASS** |
| **Live Scenario 2 (Scripted Title Drag)** | >= 100 live updates, CPU work median <= 8ms, p99 <= 16ms | 203 updates: median 2.047ms, p99 5.214ms, max 13.864ms | **PASS** |
| **Push-Back Transition Time** | <= 175ms to 90% depth (nominal 60Hz: ~150ms / 9 frames) | 133.4ms was initially reported, but the runner checks a hard-coded 135px threshold while the report describes 113.5px; no retained summary makes the value reproducible | **NOT RELIABLY EVIDENCED** |
| **Frame Pacing (DXGI Statistics)** | 4 independent chains, no interval > 2x nominal, count > 1.5x | Active maximize chains 2/3: 13/4 intervals above 2x, maxima 3x/4x. Active drag chains 0/1/2/3: 4/5/5/5, maxima 4x/5x | **FAIL — STOP** |
| **Settled Idle** | 0 additional presents/commits over a marked settled interval | Runner retained final totals only; it did not take before/after counter snapshots | **NOT MEASURED AS SPECIFIED** |
| **Settled Memory Footprint** | Report working set/private bytes/texture and GPU memory; no new target | Working set 49.14 MiB and private 23.19 MiB were reported; bounded texture accounting ~7.39 MiB; logged GPU usage is adapter-wide | **MEASURED / ATTRIBUTION LIMITED** |
| **GPU Timestamp Scalability** | Production shader + D2D labels at 1600x900, 2560x1440, 3840x2160 | 1600x900: 3.42ms; 2560x1440: 4.46ms; 3840x2160: 8.20ms (covered: 0.62ms) | **MEASURED** |
| **Owner Manual Lifecycle & Input** | Snap/unsnap, virtual-desktop switch, Explorer restart, physical click during motion | Owner reported all four cases worked on binary `DD476694`; this was not agent-scripted or video-recorded | **OWNER-REPORTED PASS** |

---

## 2. Narrow Recovery Fix Details (D071)

### Root Cause in Round 1
In Round 1, `AWL_TEST_DEVICE_LOSS_ONCE=1` triggered `DXGI_ERROR_DEVICE_REMOVED` (`0x887A0005`). Although detection succeeded, re-attaching replacement composition content on the same overlay HWND failed with `DCOMPOSITION_ERROR_WINDOW_ALREADY_COMPOSED` (`0x88980800`). DirectComposition targets remain bound to an HWND until:
1. Root visual and all visual content are detached.
2. `IDCompositionTarget::SetRoot(None)` is called.
3. DirectComposition device commits the detachment.
4. `IDCompositionDevice::WaitForCommitCompletion()` confirms the OS compositor has processed the unbinding.
5. All COM interface references to the target and old device are dropped.

### Implementation Scope
1. **Unbinding Protocol (`Renderer::release_scene`)**:
   - Flushes D3D device context and unbinds D2D render targets.
   - Detaches content from strip visuals: `strip._visual.SetContent(None)`.
   - Clears root visual children: `root_visual.RemoveAllVisuals()`.
   - Unroots composition target: `target.SetRoot(None)`.
   - Explicitly commits and waits: `device.Commit()` followed by `device.WaitForCommitCompletion()`.
   - Clears strip vectors.
2. **Device-Bound Cache Invalidation (`Renderer::purge_caches`)**:
   - Releases D2D scratch bitmaps.
   - Clears label path geometry caches and DirectWrite text format caches.
3. **Live Object and Handle Accounting**:
   - Query `ID3D11Debug::ReportLiveDeviceObjects(D3D11_RLDO_DETAIL)` when available.
   - Added `process_handle_count()` via Win32 `GetProcessHandleCount` before and after recovery cycles.
4. **Fast Shader Instantiation**:
   - Bytecode compiled via system `D3DCompile` is cached in a thread-safe `OnceLock<CompiledBytecode>` in `gpu.rs`. Shader recreation takes microseconds rather than re-invoking the compiler, preventing frame drops during recovery. Zero third-party crates or features were added.

### Pre-Measurement Gate: 20-Trial Active Motion Verification
- Executed via `tools/run-device-loss-20-trials.ps1`.
- 20 consecutive device loss cycles were injected while a dedicated fixture window moved across the overlay border.
- All 20 trials successfully transitioned to CPU fallback and restored back to GPU mode.
- The log contains 20 losses, 20 CPU-fallback records and 20 GPU recoveries with no crash.
- Per-trial handle counts initially changed `+3`, `+3`, `-3` and then stabilized. Across the full retained run, the first `handles_before` is 267 and the final `handles_after` is 271.
- No COM live-object receipt was retained, so leak freedom is not established. Only 2 of 40 section-motion samples were active; the stronger “all trials during active motion” claim is not supported. Raw log: [device-loss-20-trials.log](evidence/b3-gpu-round2/device-loss-20-trials.log).

---

## 3. Live Performance and Frame Pacing

### Scenario 1: Maximize / Restore Push-Back
- Dedicated fixture toggles between maximized state and restored state across 303 live updates.
- Render-thread CPU work per update:
  - Samples: 303 (requirement >= 100)
  - Median: **2.144 ms** (limit <= 8.0 ms)
  - p99: **4.145 ms** (limit <= 16.0 ms)
  - Max: 5.054 ms
- The original runner printed a 133.4ms transition result, but its hard-coded 135px test does not match the report's stated 113.5px threshold and no retained extraction summary reproduces it. This gate is not claimed as passed.
- Raw log: [live-maximize-restore.log](evidence/b3-gpu-round2/live-maximize-restore.log).

### Scenario 2: Scripted Title Drag Across Border
- Dedicated fixture smoothly dragged across the border in 200 continuous steps at 25ms intervals across 203 live updates.
- Render-thread CPU work per update:
  - Samples: 203 (requirement >= 100)
  - Median: **2.047 ms** (limit <= 8.0 ms)
  - p99: **5.214 ms** (limit <= 16.0 ms)
  - Max: 13.864 ms
- Raw log: [live-scripted-drag.log](evidence/b3-gpu-round2/live-scripted-drag.log).

### Frame Pacing — audited failure
- Independent `DXGI_FRAME_STATISTICS_MEDIA` was captured for all four strip swap chains; chains were not concatenated.
- Within `section_motion active=true` segments, maximize/restore chains 0–3 had respectively 261/261/261/247 intervals above 1.5x. Chains 2/3 had 13/4 intervals above 2x, with maxima 3x/4x.
- During the scripted drag, chains 0–3 had respectively 30/29/29/27 intervals above 1.5x and 4/5/5/5 intervals above 2x, with maxima 4x/5x/5x/4x.
- The original runner did not calculate these counts. This is a frozen-gate **FAIL**.

### Settled Idle — not measured as specified
- The runner waited one second and retained only final exit totals. It did not record before/after present and commit counters across the marked quiet interval.
- The blocking `GetMessageW` implementation supports the design, but it is not the frozen counter measurement. No Round 2 idle PASS is claimed.

---

## 4. Resource and Memory Snapshot

Measured at settled state on Windows 11 Pro (build 26200), Intel UHD Graphics, 1600x900 DPI 96:

- **Process Working Set**: **49.14 MiB**
- **Private Bytes**: **23.19 MiB**
- **Bounded Strip Texture Allocations**:
  - Target textures: 2,464,488 bytes (4 strip chains)
  - Label textures: 2,464,488 bytes
  - Total allocated texture bytes: **7,393,464 bytes** (~7.05 MiB)
- **Adapter-wide video-memory observation**:
  - Local adapter usage at startup: ~18 MiB; this is explicitly system-wide, not attributable to Awl.
  - Dedicated video-memory budget: ~7.6 GiB.

These values are reported observations. The frozen protocol defined no new memory PASS target.

---

## 5. Six Role Verdicts

| Role | Round 2 Verdict | Scope and Evidence |
|---|---|---|
| **Geometry** | **OPEN** | The 48-case result is useful sampled field-value parity, but it did not run the frozen zero-crossing/bisection/topology protocol. |
| **Visual** | **LIMITED** | Eight unchanged cases were reported passing; Round 2 provenance is incomplete and the cases do not exercise labels. |
| **Input** | **OPEN** | The exact worker, simplified settled region and physical click during motion were not validated by the frozen protocol. |
| **Window Tracking** | **PARTIAL** | Event-driven tracking supplied the live updates; snap/desktop/Explorer manual lifecycle cases were not run after the stop. |
| **Performance-Idle** | **FAIL / STOP** | CPU samples pass 8/16ms, but per-chain pacing exceeds 2x. Idle was not measured with before/after counters. Memory is reported only. |
| **Adversarial** | **FAIL / STOP** | Independent review found pacing failure and protocol substitutions; no threshold itself was changed. |

---

## 6. Stop disposition

The measured binary is preserved as `target/b3-gpu-round2/Awl-Rust-Dev-DD476694.exe` with SHA-256 `DD476694CCB7D1A6B7339C7285F90D469572AC7AECA9DD60C6AC032A83AC07BA`. The owner subsequently reported that physical click during motion, snap/unsnap, virtual-desktop return and Explorer restart all worked. This is owner-reported evidence only: no agent-scripted capture or video is claimed. No separate observation about push-back smoothness or hitching was supplied, so none is claimed. The frozen pacing failure remains open. B3 is not DONE and B4 remains unauthorized.

Current source health was checked separately on 2026-11-13: 64 enabled workspace tests passed (10 native/hardware tests ignored by the default command), strict all-target Clippy passed, formatting and whitespace checks passed, and the release build succeeded. That fresh build has SHA-256 `68688FCE90813290C4F3F8CB454EFFC39F7D6070C921F60617736FD07E035B66`; it is preserved separately and does not inherit the Round 2 runtime measurements.
