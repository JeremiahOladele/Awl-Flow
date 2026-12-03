# Checkpoint 1a local evidence

Date: 2026-10-12. Original native-probe report status: **IN PROGRESS**. Its introducing commit contains that tested source; this original run had no GUI-input/video evidence. Subsequent [100%](gui-100pct/README.md) and [125%](gui-125pct/README.md) passes complete the user's accepted partial 1a scope; simultaneous mixed DPI/video remain UNAVAILABLE.

Build: release x64 MSVC, Rust 1.96.0, `windows` 0.62.2, static CRT. Binary `target/release/Awl.exe`, 507,904 bytes. SHA-256: `9283558557A2E3D5BD0FEB99BA64515A1912AD2EC62DF90E6CD9FE62FA628E4C`. PDB is retained at `target/release/Awl.pdb` locally. The binary itself is a local build artifact, not committed.

| Evidence | Actual result / limit |
| --- | --- |
| [tests.txt](tests.txt), [clippy.txt](clippy.txt), [build.txt](build.txt) | 3 geometry tests pass, no-warning Clippy pass, release build pass. Not sufficient for checkpoint completion |
| [dependencies.txt](dependencies.txt), [embedded.manifest](embedded.manifest) | Windows-only system DLL imports; embedded PerMonitorV2/asInvoker. No app runtime/managed dependency in imports |
| [os.txt](os.txt), [gpu.txt](gpu.txt) | Windows 11 Pro build 26200; Intel UHD Graphics driver 31.0.101.2140 |
| [top.log](top.log), [left.log](left.log), [bottom.log](bottom.log), [right.log](right.log) | Real GPU/COM startup and native region/WindowFromPoint checks pass for each bar edge. Single physical session monitor 1600×900 at 96 DPI; cross-process target beneath hole is PID 828 (ChatGPT). This is target selection, not injected or human input |
| [live.log](live.log) | Persistent blocking loop starts and own-class graceful quit exits 0. Startup and exit counters both 4 presents/1 commit; no ETW capture or idle-gate claim |
| [smoke-cpu-memory.csv](smoke-cpu-memory.csv), [summary](smoke-cpu-memory.csv.summary.json) | Actual external PID-728 sample over 5.14 seconds includes startup: 0.228% normalized CPU, peak 25.68 MiB working set / 9.57 MiB private bytes. Not a 60-second-warmed/300-second idle result |

The four configurations change only `frame.bar_edge` in [the baseline config](../../../config/awl.toml). All share thickness 8 DIPs, bar thickness 32 DIPs, radius 24 DIPs and solid `#18252D`. Pixel buffer storage for this frame is 1,230,336 bytes, excluding driver/DWM overhead. No full-monitor app texture is created.

At this original report, visual/input evidence was PENDING. **Subsequent correction:** native computer-use is available through the bundled skill; the 100% and user-selected 125% runs now contain actual screenshots/input results. User accepted partial evidence: simultaneous mixed-DPI/negative-coordinate monitor tests are UNAVAILABLE on this hardware. Video through the helper remains UNAVAILABLE. Windows taskbar/reservation/fullscreen (1b), motion (1c), idle/topology/WPE/blur (1d) remain NOT STARTED. Follow [TESTING.md](../../TESTING.md).

Two pre-existing processes also named Awl.exe run from a different user application path; local smoke sampling and diagnostics used only the spike PID. They were not changed/stopped. Test processes from this checkout have all exited. Stats helper syntax was parsed; Measure-Awl.ps1 was executed on the actual spike. Summarize-Presents.ps1 has no real PresentMon input yet and is not claimed as motion evidence.
