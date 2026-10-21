# B-series evidence reproduction (Windows)

Updated: 2026-10-21. B1 accepted DONE; B2 alone authorized and IN PROGRESS. B3 onward remain unauthorized. Actual agent evidence includes Node original-script goldens, Rust tests, native D2D offscreen comparisons, real dedicated-app input, borderless and DXGI fullscreen recovery, and scoped external CPU/memory sampling. Owner-reported B1 first-click acceptance is separate from agent input evidence. No native video, simultaneous mixed-monitor transfer or successful idle ETW capture is claimed. [Current progress and exact binary identity](PROGRESS.md).

## Exact B1 reproduction

Run from `C:\Users\jerem\Desktop\Awl-Rust` in PowerShell 7 with Rust MSVC, Windows SDK and Node installed. No browser or downloaded reference renderer is needed.

```powershell
$awlNode = 'C:/Users/jerem/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node.exe'
& $awlNode tools/gen-golden.js
cargo test --workspace -- --nocapture
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release
./tools/Run-B1-Visual.ps1 -NodePath $awlNode -OutputRoot docs/evidence/b1/visual/verified
cargo test -p awl-platform --test region_coverage --release -- --ignored --nocapture
./tools/Verify-B1-Render.ps1
```

The generator executes the pinned HTML script's math in a Node VM with stubbed DOM/canvas and inert requestAnimationFrame. 13 scalar/interval/fillet fixtures produce 174,460 original-script samples and full-resolution reference coverage PNGs. Labels/fake windows/half-resolution canvas upsampling are not native evidence. Rust tests use the production parser/field; native short intervals deliberately retained rather than silently dropped like reference spans<2 DIP.

Visual runner creates genuine D2D bitmap readbacks using the production path, 13 fixtures × four offscreen DPIs (96/120/144/192). Save identity.json, metrics, native/reference/diff/crops and compressed shared contours. Zero contour distance uses the exported shared path and original-script quarter-physical-pixel bisection grid; coverage alpha50 diagnostic is distinct from geometric zero. Thresholds: max0.5px, p99 0.25px, IoU>=0.995, alpha mean<=2/255 whole image and16/255 boundary band, zero disputes farther than1px, crop/topology checks. CPU exported coordinates precede D2D f32 conversion; maximum quantization at these dimensions is below0.000125px. Actual pixels separately validate the rasterization.

The explicit ignored-by-default region test requires all 52 native raw BGRA/contour files. It calls the **production** GDI region builder and tests every alpha>0 pixel. Standard `cargo test` alone does not run it. Raw artifacts are ignored in Git but reproducible with the runner; compressed contours and lossless images are committed. Verify-B1-Render re-exports current binary into target/ and checks byte-for-byte identity with measured artifacts; fail on any difference. The frozen verified matrix predates the final input-region repair; exact equivalence establishes unchanged final drawing.

## Owner physical input cases still required

Use the separate dev executable and dedicated fixture. Do not change taskbar settings or run the WPF Awl as a test target.

```powershell
./target/release/Awl-Rust-Dev.exe --config docs/evidence/b1/input/four-edge-gaps.toml --log docs/evidence/b1/input/owner-gaps.log
# In a separate terminal after testing:
./target/release/Awl-Rust-Dev.exe --quit
```

Record binary SHA256, actual startup monitor/DPI and original video/actions. Open the dedicated b1-input.txt in real Notepad, maximize it, then:

1. Verify click/caret/type, double-click selection, drag-selection, wheel and focus through the opening, left/top/right/bottom gaps and both ends of each gap. Repeat the corner-wrap config. Save text only in the fixture.
2. **First click into an unfocused window:** activate another real app, physically click Notepad through the opening without helper activation, then type a unique marker. Repeat10 trials at center and near boundary. Record whether that first click placed the caret and focused the window, not only whether a later key appeared.
3. **Occupied frame/fillets and fringe:** with a real editable app underneath, physically click band, occupied rounded gap ends and the documented <=2physical-pixel input fringe. Confirm no underlying selection/caret/text change; quit Awl and collect captured_native_border_clicks from the log. Click clearly beyond fringe and confirm delivery. A helper refusal is not injected capture proof.
4. Repeat on the final corrected binary. The earlier candidate's successful injected actions remain evidence for that candidate; final native geometry probes and pixel coverage do not replace actual pointer behavior.

The computer-use skill activates its targets and rejects coordinates covered by a different HWND. Agent can therefore produce activation-assisted opening actions/screenshots and native region probes, but cannot certify unaided first-click or occupied-overlay injection through that API. The final repeat was interrupted when Notepad and the dev process closed; no final pointer PASS claimed. No video tool successfully recorded the native frame. Owner must produce physical-input/video evidence. Current one-monitor simultaneous mixed DPI/negative-origin transfer is **UNAVAILABLE**; offscreen 125/150/200% exports are not monitor tests. Agent never changes the user's display scale.

## Baseline and identity (after checkpoint authorization)

Use unelevated Windows 11 22621+ with Explorer running. Leave taskbar settings unchanged. Development executable must be Awl-Rust-Dev.exe, own classes/IPC/quit identity, LOCALAPPDATA/Awl-Rust-Dev state. Never kill an existing WPF Awl by process name. Future dev shutdown/diagnostic flags are not implemented; record actual supported invocation once B1 exists.

From repository root in PowerShell:

~~~powershell
$awlRoot = (Get-Location).Path
$awlRun = Join-Path $awlRoot ('evidence\' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $awlRun -Force | Out-Null
git rev-parse HEAD | Set-Content (Join-Path $awlRun 'commit.txt')
git diff | Set-Content (Join-Path $awlRun 'working-diff.patch')
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber | Format-List | Out-File (Join-Path $awlRun 'os.txt')
Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion | Format-List | Out-File (Join-Path $awlRun 'gpu.txt')
~~~

After source exists, save rustc -Vv, cargo test --workspace, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --all -- --check and cargo build --release output, checking exit codes. Hash actual Awl-Rust-Dev.exe, attach PDB/effective TOML/runtime log. Reject evidence if identity/config differ between captures.

Record Settings > System > Display arrangement, primary display, resolution, scale, HDR and Advanced display refresh for every monitor. Record native taskbar state, rcMonitor/rcWork and taskbar rectangles before/after Awl; default rcWork must stay unchanged (D014/D016). No helper appbar/auto-hide experiments in these checkpoints. Capture Wallpaper Engine state/version separately.

## Video and native input

1. Open only dedicated Notepad text/Explorer fixture folder. Include enough lines for scroll and a word for double-click selection. Record PIDs/paths and bounds. Keep personal documents untouched. Start Awl using checkpoint's documented invocation/config; save native field/region generations and DPI metadata.
2. Owner video path: open Snipping Tool, select Record (or Win+Shift+R), select whole monitor, Start; stop/save MP4. Include cursor/overlay/underlying windows. For simultaneous monitors/high refresh use OBS Display Capture, combined desktop dimensions, no rescaling, FPS equal to monitor refresh if supported, cursor enabled, hardware encoder; MKV then File > Remux to MP4. Save recorder version/settings. Capture video separately from definitive idle trace. Footage at30Hz cannot certify 144 Hz timing.
3. For each actual boundary compute test points from production field snapshot, with pixels mapped to monitor-local DIPs; never guess geometry from an old screenshot. Use interior/exterior samples at least 3 physical pixels from contour, then separate 1–2px fringe samples. Helper 125% captures are DPI adjusted, not physical1600×900; save mapping and re-observe after every input.
4. In Notepad opening: click/type unique marker, double-click word, drag-select lines, wheel down/up, title drag. Explorer: double-click real folder, click/type address. On band, inner corner, both gap ends/fillets and sections verify no underlying action; section drag later verifies Awl capture. Where no app lies underneath, absence of text change does NOT prove border capture: record native hit target/foreground plus observable action from actual window beneath.
5. Unaided first-click: owner activates a different real app first, physically clicks Notepad through opening WITHOUT activation assistance, types marker and shows foreground/caret/text. Repeat 10 trials at opening/near boundary, preserve failures. Current sky activation-assisted clicks do not pass. Future no-activation API must be documented/independently verified before automated PASS.
6. Repeat during/after moving bites and push/detach (video required for moving boundary), all four edges/corners. Repeat sequential 100%/125% using unchanged binary/config, actual DPI 96/120 verified. Simultaneous different scales/monitor transfer stay UNAVAILABLE until hardware exists. Touch unavailable unless hardware present.
7. Record action, target PID, monitor/DPI, field/input generation, coordinates, expected capture/pass-through, observed result and video timestamp. Save original captures/failed attempts. On ANY unexpected cross-process obstruction stop; bring options before further feature work, no multiple rendered HWNDs.

## Checkpoint scenario matrix

| Checkpoint | Scenario progression | Required evidence |
| --- | --- | --- |
| B1 | Full loop; each edge gap; three gaps 25/58/88 width6; seam/every corner gap; overlapping/touching/100%-width gaps; thickness/radius/fillet cap; owner-reviewed legacy migration staging | Golden/property outputs, fixed renders/crops/metrics and boundary input, no missing gap/extra thickness |
| B2 | Move Notepad toward/along every edge; resize across margin; maximize/restore/minimize/show/close; Win+arrow snap; two overlapping windows; virtual desktop switch; Explorer restart | Real bounds/events/redraw counters with video; eligibility; no stale bites; full covered-border removal; native taskbar/Start/tray reachable or explicit failure |
| B3 | Each section attached, content crossing curved edges, window approaches overlapping/nonoverlapping along-edge ranges, depth to zero/recovery, multiwindow minimum clearance, detached/drag exemption | Native clipped real content, region probes/input, push timecurve at actual refresh, no placeholder provider data |
| B4 | Drag one-axis/diagonal through finite neck pinch; release below/equal/above snap distance; detached reapproach; cancel/capture loss; snap interrupted | Original near/at/after pinch crops, clip/input generations/video; finite return/idle settle; A/B measurements |

Explorer restart is a later controlled B2 test, not B0. Owner saves Explorer-dependent work, uses Task Manager > Windows Explorer > Restart, verifies taskbar reappears. Do not terminate WPF Awl. Owner creates/switches test virtual desktop/returns; attach state/events. Automation follows computer-use confirmations/restrictions; unavailable scenarios cannot be simulated and called native PASS.

Test relevant windows plus tool/invisible/cloaked/minimized cases; duplicate/irrelevant events must cause no presents/contour/region work. After destroy/reused HWND/shutdown/restart, hooks/handles/state return to baseline. Fullscreen yields only covered monitors; maximize is distinct bite case. Negative-coordinate/multi-monitor cases stay hardware-gated.

## Independent reference/geometry/visual protocol (B1 implemented subset above)

[Role index](evidence/subagents/README.md) specifies responsibilities/outcomes. Future geometry agent creates tools/gen-golden.js extracting pinned script's own math into stubbed DOM; preserve untouched 960×540 oracle. Fixtures: full ring/one/three/corner gap, bites, attached/pushed/detached sections. Native generalizations use separate cases, not edited reference output mislabeled original. Rust scalar tolerance .001 DIP, .01 for approved large cases; contour target .25 physical pixel. Properties: closure, wrapping/complement, fixed straight thickness, capped fillets, continuity, holes/islands/finite topology and bounded geometry.

Visual role uses production offscreen Rust renderer, lossless PNG/masks, independent supersampled reference and native geometry; half-resolution matching separate from HiDPI crispness. Proposed thresholds: max contour distance .5 physical pixel, p99 .25; IoU>=.995; interior disagreement zero outside 1px boundary; mean alpha error<=2/255 overall and16/255 within 1px edge. Freeze before implementation; small-shape exceptions need owner review. Save 8x nearest-neighbor crops fillets/corners/bites/necks/pinch/seams/clips and diff heatmaps. Mockup labels unclipped; production must clip.

B1 actual parser fuzzing is recorded above; later checkpoint adversarial scenarios include: malformed/unknown/duplicate fields, NaN/infinity/negative/zero/huge input, overlap/seam gaps, crossing sections, dimensions/radii exceeding bounds, budgets, winding/saddles/tiny necks, region failure/ownership, hidden timers and unsupported progress claims. Record seed/corpus/minimized crash using actual production parser, never surrogate.

## B4 intervals, contour/region cost and resources

A = bounded physical-resolution coverage; B = marching-squares D2D path/same polygon region; C optional GPU. Identical fixture/state/easing/duration/DPI/refresh, 3 repetitions of 20 active trials per approach, covering motion/reversal/interrupt. Warm 60s; mark each contiguous interval with explicit trial/frame/generation ID. Record surface count/dirty bounds/material.

Future instrumentation contract (NOT IMPLEMENTED): QPC/frequency; transition start/end; monitor/frame/generation ID; contour extraction, coverage generation, region assembly and SetWindowRgn start/end; present chain/commit; tile dimensions/resource lifetime; eligibility/change counts. Record full region install even when extraction tiled. Save geometry for input/render mismatch reproduction.

Install official [PresentMon](https://github.com/GameTechDev/PresentMon/releases); save version/help. Set $awlPresentMon to console exe; $awlTestPid from Get-Process Awl-Rust-Dev with exact path/starttime and matching log. Admin only if needed; do not stop other sessions. For versions supporting these options:

~~~powershell
& $awlPresentMon --help | Set-Content (Join-Path $awlRun 'presentmon-help.txt')
& $awlPresentMon --process_id $awlTestPid --output_file (Join-Path $awlRun 'motion.csv') --qpc_time_ms --timed 120 --terminate_after_timed
~~~

Retain dropped frames; never exclude_dropped. Join QPC to marked active intervals; group PID/swapchain and logical monitor frame independently. Do not concatenate strip presents into display frames or include idle gaps. Save per-trial CSV. [PresentMon metrics](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md) distinguish presents/display.

Analysis: for each group remove only first interval (no preceding active sample), sort remaining intervals. p50/p95/p99 element ceil(q*n)-1 (nearest rank), report n/max. Nominal=1000/refreshHz; count >1.5× as missed-refresh candidates, correlate display/video/ETW, retain stalls. Compositor-only movement needs DesktopComposition display events/generation timestamps; absent rows do not prove smoothness. Report refresh/VRR and display intervals. Region/contour costs=(endQPC-startQPC)/frequency, same percentiles; max/vertices/affected area and assembly vs install separately. No analysis script exists currently; deleted tools are not advertised as available.

External CPU/memory sampling, separate from definitive idle wake trace:

~~~powershell
$awlLogicalCores = (Get-CimInstance Win32_ComputerSystem).NumberOfLogicalProcessors
$awlSamples = @()
$awlPrev = Get-Process -Id $awlTestPid
$awlPrevCpu = $awlPrev.TotalProcessorTime.TotalSeconds
$awlPrevTime = [Diagnostics.Stopwatch]::GetTimestamp()
for ($awlSampleIndex=0; $awlSampleIndex -lt 60; $awlSampleIndex++) {
    Start-Sleep -Seconds 1
    $awlNow = Get-Process -Id $awlTestPid -ErrorAction Stop
    $awlNowTime = [Diagnostics.Stopwatch]::GetTimestamp()
    $awlElapsed = ($awlNowTime-$awlPrevTime)/[Diagnostics.Stopwatch]::Frequency
    $awlNowCpu = $awlNow.TotalProcessorTime.TotalSeconds
    $awlSamples += [pscustomobject]@{
        Timestamp=(Get-Date).ToString('o')
        PID=$awlTestPid
        CpuPercent=100*($awlNowCpu-$awlPrevCpu)/($awlElapsed*$awlLogicalCores)
        WorkingSetBytes=$awlNow.WorkingSet64
        PrivateBytes=$awlNow.PrivateMemorySize64
    }
    $awlPrevTime=$awlNowTime
    $awlPrevCpu=$awlNowCpu
}
$awlSamples | Export-Csv (Join-Path $awlRun 'cpu-memory.csv') -NoTypeInformation
~~~

This sleep is EXTERNAL test tooling, never Awl polling/animation. Record cadence/overhead/PID lifetime, weighted CPU actual intervals and peaks/WS/private. Target<=.1% normalized idleCPU. Memory: report measured working set/private separately; owner closeout proposes64MiB steady core-shell working set, with no memory-target PASS (D055). Report helper costs separately.

Task Manager Details: add PID/GPU engine/dedicated/shared GPU memory columns; capture settled/peak views exact dev PID. WPA GPU tables attribute engine duration; GPU activity separate from memory. Allocation manifest width*height*4*buffer_count per chain plus targets/caches/field/contours/GDI, cross-check device memory. Do not attribute DWM/Wallpaper Engine/recorder work to Awl.

## Definitive zero-present idle ETW/WPA — deferred to B4

Owner closeout direction: the owner will perform this elevated300-second marked idle capture with positive controls when B4 starts. It is not a B2 closeout requirement. The failed B2 WPR attempt remains unsuccessful evidence; application counters alone are not an ETW PASS.

Windows Performance Toolkit/WPR/WPA; elevated if required. wpr -status first; do not cancel other sessions. Save wpr -profiles/help/version/settings. Start trace BEFORE Awl for startup positive control. Names existed previously; if absent use WPR UI CPU Usage+GPU Activity+Desktop Composition verbose, save profile/settings and matching providers.

~~~powershell
wpr -start CPU -start GPU -start DesktopComposition -filemode
wpr -marker AWL_STARTUP_BEGIN
~~~

Launch actual dev binary, record PID/starttime/config. Warm 60seconds externally. Settle transitions; stop helper input, clocks/visualizer/semantic updates, video and sampling. Mark:

~~~powershell
wpr -marker AWL_IDLE_BEGIN
~~~

Leave desktop unchanged 300 seconds, then:

~~~powershell
wpr -marker AWL_IDLE_END
wpr -marker AWL_ACTIVE_CONTROL_BEGIN
~~~

Perform one authorized real transition (or config-triggered redraw in B1 where no sections exist); verify visible/captured presents. Save:

~~~powershell
wpr -marker AWL_ACTIVE_CONTROL_END
wpr -status collectors -details | Out-File (Join-Path $awlRun 'trace-status.txt')
wpr -stop (Join-Path $awlRun 'idle.etl') 'Awl dev 300s marked idle and active controls'
~~~

[WPR commands](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/wpr-command-line-options). Keep ETL/providers/PID lifetime/startup/active controls and event-loss counts. Loss/missing markers/providers/PID/controls invalidates zero-present inference. Empty CSV alone is not proof. Elevation unavailable means owner capture, not PASS.

WPA: Generic Events finds markers; select exactly IDLE_BEGIN..IDLE_END. CPU Usage(Sampled)+CPU Usage(Precise) filter PID/group thread/stack; export CSV/screenshots with interval/PID. Load release PDB/Microsoft symbols. Require blocked waits/no recurrent pacing/polling wakes, not just low sampledCPU. GPU/desktop-composition/DXGI Present events: save provider/table/filter; zero Awl Presents/commits unchanged idle, corroborate counters; startup/active controls captured. DWM may present other apps. Report loss. Relevant OS changes invalidate unchanged-idle: record/rerun, do not delete rows.

## Carried Phase 1 cases and acceptance

Topology/resume: physical connect/disconnect, resolution/scale notifications, lock/unlock/sleep/resume; per-monitor HWND/resources/config/cleanup, no stale input. Multi-monitor UNAVAILABLE. Wallpaper Engine: timestamp scene/video/web/property/playlist/pause/per-monitor changes against WM_SETTINGCHANGE/observed OS messages; WPE/OS versions, negative findings accepted. No universal event requirement/polling. Optional rectangular-panel acrylic uses moving high-contrast content/video; failure does not block solid frame.

Attach commit/diff/binary hash/path/PID/PDB/config, role reports/logs, reference/fixtures, real captures/action times, motion/statistics, contour/region costs, resources and ETL/WPA. Relevant role PASS or owner acceptance of listed issues required for DONE. Limitations stay UNAVAILABLE/BLOCKED. Stop each checkpoint; B0 ends at documentation review.


## B2 native and offscreen reproduction

Keep personal windows minimized; use only the dedicated fixture below for captures. Review every saved image before committing. Do not change taskbar settings or work-area reservation. Record the current display scale, actual monitor/work rectangles and executable hashes; the logs identify only PIDs/handles/bounds, not personal titles.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p awl
cargo build --release -p awl-render --example b2_window_fixture
Get-FileHash target/release/Awl-Rust-Dev.exe
Get-FileHash target/release/examples/b2_window_fixture.exe
& target/release/Awl-Rust-Dev.exe --log docs/evidence/b2/runtime/owner-live.log
```

Start the second process from another terminal (or directly by its executable). It is a real Win32/DXGI test program, separate from Awl and the owner's WPF application:

```powershell
& target/release/examples/b2_window_fixture.exe docs/evidence/b2/runtime/owner-fixture.log
```

1. Move/resize the fixture into each screen edge. Confirm a rounded bite follows its actual rectangle and grows back afterward. Maximize/restore/minimize/restore/close with native buttons. After maximize, click the editable field near its left edge and type a unique marker. Retain actual captures and timestamped actions; a helper-assisted foreground activation is not an isolated first-click test.
2. Press F11 in the fixture for borderless fullscreen, then F11 again to restore. Press F10 for actual DXGI fullscreen, then F10 again to restore. Require fixture logs to show GetFullscreenState=true, monitor coverage and notification_state=3 before calling the exclusive scenario established. Require Awl fullscreen_yield, restored generation, and a still-running fixture afterward. API success alone is insufficient. This tests these particular transitions, not universal fullscreen notification delivery.
3. Immediately after restoration, without activating another window, use the actual fixture PID printed in its log for the read-only foreground assertion below. Do not reuse an old PID. Terminal commands here are owner-operated or normal CLI tool calls, never typed through computer-use UI automation.

```powershell
$env:AWL_EXPECT_FOREGROUND_PID = '<actual fixture PID>'
cargo test -p awl-platform --test tracking_adversarial real_foreground_pid_matches_owner_scenario -- --ignored --nocapture
cargo test -p awl-platform --test tracking_adversarial native_taskbar_policy_snapshot -- --ignored --nocapture
```

The taskbar snapshot is one explicit read-only diagnostic enumeration, separate from the shell's startup/reconciliation counter. It reports actual visibility, bounds, true/false eligibility and monitor work areas. An invisible taskbar cannot demonstrate a visible retreat; retain that limit rather than changing settings to manufacture a pass. For a visible taskbar, run separate schema2 configs with yield_to_taskbar=true and false, preserving every other setting; capture its actual rectangle and the changed bite, then compare work-area snapshots before/after. Close each dev overlay via its own --quit before the next run.

Owner/manual cases: snap the fixture with Windows' native snap UI; switch to another virtual desktop and return; restart Windows Explorer through Task Manager. Record exact times, visual recovery and foreground behavior. The computer-use skill forbids Windows-key shortcuts, and Task Manager may be above the helper's integrity level. When these prevent agent execution, owner results stay explicitly owner-reported. Explorer restart must produce exactly one reconciliation enumeration for the restart and resume event tracking; ordinary actions must retain the initial count. Keep event-loss reconciliation distinct.

For offscreen visual tests, freeze the release executable and record its hash. These generated rectangles are numerical fixtures, not live-window tracking evidence. All paths use the same production draw_band code; the reference executes the pinned HTML math with stubbed DOM, without a browser. Keep all failed results and unchanged crop/global thresholds.

```powershell
& $awlNode tools/b2-gen-golden.js
& $awlNode tools/b2-compare-tiled.js --fixtures docs/evidence/b2/visual/configs
& $awlNode tools/b2-run-tiled.js --exe target/b2-raster2x/Awl-Rust-Dev.exe --out docs/evidence/b2/visual/raster2x-final --workers 2 --compare-only true
```

Use compare-only only when every native BGRA/contour export already exists and identity.json matches the frozen binary/reference. Otherwise omit --compare-only true for a fresh export batch. The 2x raster scratch is a single landscape strip bitmap with vertical transpose; logs report shared_strip_scratch_bytes once globally, separately from swap-chain buffer bytes. Neither count is total GPU residency or process memory. Re-run quiet CPU/memory sampling without active visual comparisons, and use the marked ETW procedure above for a zero-present idle claim. A process sample or unchanged application counters alone do not prove ETW coverage.


## Owner timeboxed B2 guard reproduction

No further convergence/A8/exact-half work is part of B2. Original failures remain in evidence/b2/visual/raster2x-final and all15original crops are indexed in visual/owner-review. The separately labeled guard results/images are reference-plus-guard and guard-owner-review. All original numeric thresholds, crop definitions and8x8sampling remain unchanged. The bounded new run is23cases, not a136case certification.

Run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`. Explicit hardware/native cases: `cargo test -p awl-platform --test taskbar_native_bite -- --ignored --nocapture` requires the real bottom taskbar revealed and D3D11; it performs no settings mutation or desktop capture. It isolates the actual taskbar snapshot, runs both eligibility policies through production contours/D2D/native regions and asserts central straight-rim absence. `cargo test -p awl-platform --test tracking_adversarial native_taskbar_policy_snapshot -- --ignored --nocapture` logs taskbar geometry/eligibility/work area and only other Awl-named tracked processes; it does not log personal window titles. Close old WPF Awl first.

Run the active cost comparison explicitly with `cargo test -p awl-core --release --test b2_guard_cost -- --ignored --nocapture`; it is external test work, not an idle loop. Five old/new alternating iterations report raw and median scalar/contour times plus span storage. Never interpret this as a display-refresh result or total process/GPU memory.

For a fresh bounded visual run, build release and freeze a separate copy of Awl-Rust-Dev.exe. Run Node `tools/b2-closeout-guard-run.js --exe ABSOLUTE_FROZEN_EXE --out NEW_OUTPUT_DIRECTORY`. It refuses an existing output directory, preserves all original15failed metrics and runs those15plus8controls with the separate guard adapter. Review every failed metric/image; its remaining11FAILs are not waived by source parity or the accepted127/128 measurement limit. No image-generation model or browser is used.

Native input uses the computer-use skill and only dedicated test windows. Recorded guarded fixture actions include maximize/restore, real title dragging to DWMx0, near-edge clicks and visible typed markers under both taskbar policies. Helper activation does not establish unaided first-click delivery; the owner's prior explicit manual results remain separately identified. Definitive idle ETW remains deferred to owner B4 capture above. B3 is not authorized.
