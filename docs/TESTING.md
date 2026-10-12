# B-series evidence reproduction (Windows)

Date: 2026-10-12. B0 is docs/test-plan preparation only; no new commands below have been run against a B-series executable. Current Cargo/source/tools are absent. Historical 1a remains accepted; old 1b–1d/reservation testing is superseded. B1–B4 stop separately for owner review. Never mark DONE from compile or reference mockup output.

## Environment and responsibility

Agent environment previously ran native Rust/window probes and real @oai/sky SendInput/UIA screenshots on Windows 11 build 26200, Intel UHD Graphics, one 1600×900 monitor at 100%/125%. Tool availability must be rechecked for each run; current source absence prevents new builds. Agents can prepare documentation, future golden/properties/fuzz tests, offscreen reference/Rust comparisons, actual native screenshot/input evidence where helper permits, and external measurements/traces if permissions/tools allow. All B-series runtime evidence is NOT STARTED.

Owner must supply a second physical monitor for simultaneous mixed DPI/negative-origin/transfer tests (currently UNAVAILABLE), physical unaided-first-click evidence because helper input activates targets, and video if Snipping Tool remains untargetable. User changes display scale; agent does not alter settings. GPU/ETW evidence requiring elevation or unsupported tools must be owner-produced if agent cannot collect it. Use dedicated test fixtures rather than personal documents.

Browser local-file opening was rejected by tool security policy; complete HTML script read, exact copy/hash pinned. Reference browser interaction/video is BLOCKED for the agent, not passing. Owner can open the file normally and attach reference captures. Fake Notepad/labels in the HTML are not native evidence.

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

## Independent reference/geometry/visual tests (planned)

[Role index](evidence/subagents/README.md) specifies responsibilities/outcomes. Future geometry agent creates tools/gen-golden.js extracting pinned script's own math into stubbed DOM; preserve untouched 960×540 oracle. Fixtures: full ring/one/three/corner gap, bites, attached/pushed/detached sections. Native generalizations use separate cases, not edited reference output mislabeled original. Rust scalar tolerance .001 DIP, .01 for approved large cases; contour target .25 physical pixel. Properties: closure, wrapping/complement, fixed straight thickness, capped fillets, continuity, holes/islands/finite topology and bounded geometry.

Visual role uses production offscreen Rust renderer, lossless PNG/masks, independent supersampled reference and native geometry; half-resolution matching separate from HiDPI crispness. Proposed thresholds: max contour distance .5 physical pixel, p99 .25; IoU>=.995; interior disagreement zero outside 1px boundary; mean alpha error<=2/255 overall and16/255 within 1px edge. Freeze before implementation; small-shape exceptions need owner review. Save 8x nearest-neighbor crops fillets/corners/bites/necks/pinch/seams/clips and diff heatmaps. Mockup labels unclipped; production must clip.

Adversarial fuzzing is future test code: malformed/unknown/duplicate fields, NaN/infinity/negative/zero/huge input, overlap/seam gaps, crossing sections, dimensions/radii exceeding bounds, budgets, winding/saddles/tiny necks, region failure/ownership, hidden timers and unsupported progress claims. Record seed/corpus/minimized crash using actual production parser, never surrogate.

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

This sleep is EXTERNAL test tooling, never Awl polling/animation. Record cadence/overhead/PID lifetime, weighted CPU actual intervals and peaks/WS/private. Target<=.1% normalized idleCPU and10–40 MiB memory unmeasured. Report helper costs separately.

Task Manager Details: add PID/GPU engine/dedicated/shared GPU memory columns; capture settled/peak views exact dev PID. WPA GPU tables attribute engine duration; GPU activity separate from memory. Allocation manifest width*height*4*buffer_count per chain plus targets/caches/field/contours/GDI, cross-check device memory. Do not attribute DWM/Wallpaper Engine/recorder work to Awl.

## Definitive zero-present idle ETW/WPA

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
