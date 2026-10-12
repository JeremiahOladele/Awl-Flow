# Phase 1 evidence reproduction (Windows)

Use Windows 11 22621+, native x64 hardware, Explorer running. Run Awl unelevated; only tracing tools may need Administrator. Each checkpoint stops for review. Do not mark DONE from compile, geometry probes or a single screenshot.

## Evidence ownership and environment

This agent has a local Windows shell, Rust 1.96.0, cached `windows` 0.62.2, MSVC, Windows build 26200, Intel UHD Graphics, WPR 10.0.26100 and WPA available. It can build/run the actual executable, enumerate real attached monitor/DPI data, inspect native HWND/region/present diagnostics, run meaningful geometry tests and attempt captures supported by installed tools/permissions. These capabilities are not evidence until the run is attached in PROGRESS.md.

Correction after reading/initializing the computer-use skill: native interactive automation **is available** through `@oai/sky` in node_repl. It can inject OS input into real apps and capture screenshots. The earlier claim of unavailable native control was incorrect. The helper activates targets before input, so this verifies input delivery and editor/field focus but does not isolate unaided foreground switching from a mouse click. It cannot fabricate a second monitor or replace physical mixed-DPI testing with math tests. Trace elevation/tool limits are recorded, never called passing; GPU/idle/motion evidence remains pending for its checkpoint.

User accepted partial evidence on one 1600×900 monitor. Simultaneous mixed-DPI/negative-coordinate-monitor testing is **UNAVAILABLE** on this hardware. Actual completed runs are 100% (DPI 96) and user-selected **125% (DPI 120)**, replacing the originally planned 120%. Restart Awl at each user-selected scale and record actual DPI. These are sequential single-monitor scale runs, not mixed-DPI monitor-transfer evidence. Do not change display settings on the user's behalf. The helper emits DPI-adjusted captures at 125%; never infer native monitor resolution from their dimensions.

In the 100% run, Snipping Tool's selection overlay was not targetable: `get_window_state` returned `foreground window did not report a process id`, and reselection found no recorder target. Video is **UNAVAILABLE through this helper for that pass**; original screenshot/action evidence is retained. The user can produce video manually using the sequence below. Wallpaper Engine availability is verified separately in 1d.

## Reproducible run folder and baseline

From PowerShell at repository root (adjust the path to your checkout):

```powershell
$awlRoot = (Get-Location).Path
$awlRun = Join-Path $awlRoot ('evidence\' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $awlRun -Force | Out-Null
git rev-parse HEAD | Set-Content (Join-Path $awlRun 'commit.txt')
git diff | Set-Content (Join-Path $awlRun 'working-diff.patch')
rustc -Vv | Set-Content (Join-Path $awlRun 'rust.txt')
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber | Format-List | Out-File (Join-Path $awlRun 'os.txt')
Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion | Format-List | Out-File (Join-Path $awlRun 'gpu.txt')
cargo test --workspace 2>&1 | Tee-Object (Join-Path $awlRun 'tests.txt')
cargo build --release 2>&1 | Tee-Object (Join-Path $awlRun 'build.txt')
Get-FileHash .\target\release\Awl.exe | Format-List | Out-File (Join-Path $awlRun 'binary-hash.txt')
```

Attach active config, Awl's diagnostic log and release PDB. Record Settings > System > Display: arrangement, primary monitor, pixel resolution, scale, HDR and Advanced display refresh rate per monitor. Use two physical monitors at 100% and 150% (or record actual different scales); include a monitor left of primary for negative coordinates. Do not change desktop scale just to claim simultaneous mixed DPI. Note native taskbar preference and Wallpaper Engine state. Tests using `--diagnose` report system/region data, not manual input success.

## 1a: real click-through and video

1. Close any previous **Awl-Rust spike** instance using `--quit`; leave unrelated apps untouched. Open Explorer and Notepad normally, containing a real folder and enough text to scroll. Position windows so their controls/title bars lie inside the frame opening on each monitor, near all four inner corners and edges. Keep Explorer taskbar reachable. Launch `target\release\Awl.exe --config config\awl.toml --log evidence\YOUR-RUN\runtime.log`; use an existing run folder. With no `--config`, the executable uses its embedded copy of the same baseline. The default log is now `%LOCALAPPDATA%\Awl\logs\phase1a.log`, independent of launcher working directory; explicit log parent folders are created. Only frame/theme subset is implemented now; no hot reload. Use the same config and binary for all trials.
2. Record the entire display, including frame and underlying apps. Use Windows Snipping Tool video for a selected monitor area (Win+Shift+R, select entire monitor, Start; stop and save MP4). Repeat each monitor. For simultaneous multi-monitor/higher-rate capture, use OBS Display Capture with cursor enabled; set canvas/output to combined desktop size and FPS to monitor rate if supported, disable rescaling, use hardware encoder, record MKV then File > Remux to MP4. Record capture tool version/settings. Video encoding is test tooling, not part of Awl.
3. On each monitor: click Notepad and type a unique line (proves focus); double-click a word and show selection; drag-select several lines; wheel-scroll down/up; drag the real title bar; click Explorer navigation/address field and type a path; double-click a real folder and show it opens. Repeat near curved hole boundaries and with overlapping apps. Move the pointer visibly to each target. Frame clicks should stay with Awl, not reach the underlying app.
4. Move the real app between 100%/150% monitors and repeat. Awl's per-monitor frame remains at DIP-scaled thickness and corners. Test touch if hardware exists; otherwise record unavailable. Save `1a-monitor-1.mp4`, `1a-monitor-2.mp4`, and a result sheet with action/monitor/pass/fail/time-in-video. Capture stills showing frame/curve continuity. Snipping Tool footage is functional evidence, not a 144-Hz timing measurement.
5. Exit Awl using Ctrl+Alt+Shift+Q, or `target\release\Awl.exe --quit` from another terminal (requests WM_CLOSE on Awl's exact overlay class), then show Explorer still works. If overlay blocks interaction, use this shortcut/command or Task Manager > Awl > End task. Awl makes no shell registration/taskbar changes in 1a. On any input obstruction stop; do not continue to 1b or use multiple rendered HWNDs.

## 1b: reservation/taskbar/fullscreen (not implemented in 1a)

Capture baseline and after-start work rectangles, helper HWND count/bounds and native taskbar state using that checkpoint's diagnostics. Maximize real apps on each monitor; verify edges stop at the persistent frame and temporary panels do not resize the work area. Open native Start/tray, reveal an already auto-hidden taskbar, and test every same-edge collision. Exit Awl and compare work rectangles with baseline. Test helper hide/remove, Explorer restart, monitor disconnect, and crash cleanup separately; record limitations.

Default is preserve native preference. Optional auto-hide trial must record the original setting, enable it through Settings > Personalization > Taskbar > Taskbar behaviors, verify edge reveal and maximization, then restore the original setting through that same UI. App-managed auto-hide is not testable until the journal/restore command exists. Test an actual borderless fullscreen video/app and an exclusive fullscreen app where available: Awl yields only covered monitors, cancels motion, restores without focus theft. Maximized is not fullscreen.

## 1c: frame intervals and resource measurements (future checkpoint)

Install the official [PresentMon console release](https://github.com/GameTechDev/PresentMon/releases), store its version/help in evidence, and use the console executable path as `$awlPresentMon`. Run as Administrator if ETW permissions require. Use the same panel geometry, spring parameters, display mode and 20 open/close/reversal trials for A then B, repeated three times. Future checkpoint supplies the actual A/B trigger; do not claim a command exists now.

```powershell
& $awlPresentMon --help | Set-Content (Join-Path $awlRun 'presentmon-help.txt')
& $awlPresentMon --process_id $awlTestPid --output_file (Join-Path $awlRun 'motion-B.csv') --qpc_time_ms --timed 60 --terminate_after_timed
```

Analyze each swap chain separately; never concatenate strip presents as if they were sequential monitor frames. For B calculate p50/p95/p99 from present intervals **within active transitions**, excluding idle gaps and first frame. For A static content may produce no presents during compositor motion: use DesktopComposition ETW/WPA display events and video, plus Awl's future transition/region/commit timestamps. Absence of PresentMon rows does not measure compositor smoothness. The later motion checkpoint must provide region-update durations and grouped frame IDs. Count intervals >1.5× nominal refresh period as missed-refresh candidates and inspect trace/video; report dropped frames rather than filter them away. [PresentMon console metrics](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md)

After 1c provides transition timestamps, export each contiguous active-transition interval to a separate CSV with its header; do not concatenate intervals across pauses. Then run `tools\Summarize-Presents.ps1 -CsvPath PATH-TO-TRANSITION.csv -RefreshHz 60 -OutputPath PATH-TO-STATS.json` for each. This script preserves per-chain grouping and uses nearest-rank percentiles. For compositor/display intervals use WPA export with the same boundaries; the script cannot infer those from static presents.

Measure process CPU as total processor-time delta divided by wall seconds and logical processor count; report percent. Use start/end `Get-Process Awl` snapshots for CPU, PrivateMemorySize64 and WorkingSet64; also collect 1-Hz samples externally for peaks during motion. Record sample cadence/overhead; this external sampler is not an Awl polling loop. Task Manager Details can display dedicated/shared GPU memory and GPU engine per PID; save stills at rest and peak motion. WPA GPU activity provides process-attributed engine duration; report memory snapshots separately from GPU time. Do not attribute Wallpaper Engine/DWM/OBS work to Awl or hide costs of future Awl children.

Use `Get-Process Awl | Select-Object Id,ProcessName,Path` and the PID in the startup log to set `$awlTestPid` to the tested Awl-Rust executable, then `tools\Measure-Awl.ps1 -AwlProcessId $awlTestPid -Seconds 60 -OutputPath PATH-TO-CPU-MEMORY.csv`. Existing unrelated programs can also be named Awl.exe; never combine their rows. Output includes samples plus `.summary.json` with normalized CPU and memory peaks. Use a separate run without sampler/video for the definitive idle wake trace. No GPU figures are invented when unavailable.

## 1d: idle WPR/ETW and WPA (future checkpoint)

Install Windows Performance Toolkit from Windows ADK if WPA is missing. In elevated PowerShell run `wpr -status` first; do not cancel someone else's trace. Run `wpr -profiles` and save output. The following names exist on the agent's WPR; if absent on your version, use WPR UI CPU Usage + GPU Activity + Desktop Composition at verbose detail and save the selected profile/settings. No video recording during the idle run.

```powershell
wpr -start CPU -start GPU -start DesktopComposition -filemode
wpr -marker 'AWL_WARMUP_BEGIN'
```

After 60 seconds untouched, mark `AWL_IDLE_BEGIN`, leave desktop unchanged for 300 seconds, mark `AWL_IDLE_END`, then save:

```powershell
wpr -marker 'AWL_IDLE_BEGIN'
# Wait 300 seconds without interacting; use an external stopwatch.
wpr -marker 'AWL_IDLE_END'
wpr -status collectors -details | Out-File (Join-Path $awlRun 'trace-status.txt')
wpr -stop (Join-Path $awlRun 'idle.etl') 'Awl unchanged 300 second idle'
```

Warmup/markers are explicit boundaries; do not include startup in idle statistics. Retain ETL and status/lost-event information. An empty present trace without confirmed providers, process lifetime and startup presents is invalid. WPR commands and profiles are documented by [Microsoft](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/wpr-command-line-options).

Open ETL in WPA, add Generic Events to find marker timestamps; select exactly the interval between idle markers. Add CPU Usage (Sampled) and CPU Usage (Precise), filter by recorded Awl PID, group by thread/stack. Load release PDB and Microsoft symbols if available. Show blocking message waits, scheduling/wake intervals, total CPU and absence of recurrent animation/polling stacks. Export table CSV and screenshots with time range/PID visible. Sampled CPU alone cannot prove no wakes. [Microsoft: CPU analysis](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/cpu-analysis)

Add GPU/desktop-composition events and inspect process-attributed DXGI Present start events and DComposition commits. Providers/table names vary with WPT; save the exact table/filter. Require zero Awl Present calls in the marked interval, corroborated by Awl cumulative present counters before/after, while proving startup calls were captured. DWM may still present Wallpaper Engine/other apps. Record any unrelated event invalidation; rerun a truly unchanged interval rather than delete inconvenient events. Run separate active-transition and visualizer traces. WPR overhead is part of trace context, not steady app RAM.

In 1d also video/log physical unplug/replug, scale/resolution changes and resume; Wallpaper Engine scene/video/web/property/playlist/pause changes with timestamped notification log; optional rectangular-panel acrylic test with moving high-contrast background. Record negative WPE findings or blur failure without blocking the solid-frame gate.

## Attachment checklist

Attach run folder with commit/diff, binary hash/config, logs/PDB, test/build output, hardware/display metadata, manual result sheet/video, motion CSV/statistics and ETL/WPA exports appropriate to the checkpoint. Mark absent evidence PENDING or UNAVAILABLE with reason. Checkpoint 1a does not require 1c/1d measurements and cannot claim them. Recording screen content/ETL may include personal app data; choose test windows you are comfortable attaching.
