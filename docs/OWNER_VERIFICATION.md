# Owner verification — frozen hover-details build

Build: `target/hover-delay-build/release/Awl-Rust-Dev.exe`.
Feature freeze: no new features until the owner completes this pass and decides
next scope. Fill PASS / FAIL / NOT RUN and a short note in the result column.
Automated fixture results do not fill these owner-result cells.

Run from the repo in a normal PowerShell. Close only the prior Rust dev instance
with Ctrl+Alt+Shift+Q. Do not close the separate WPF Awl by mistake.

```powershell
.\target\hover-delay-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/hover-delay-owner.log
```

Use dedicated empty fixture windows for input/window tests. No personal data in
screenshots, logs or shared traces. Normal checks need no administrator access.
The current config's existing taskbar guard may temporarily hide the Explorer
bar while Awl runs; exit Rust Awl to compare the real taskbar. Do not change
Windows display, taskbar settings or work area for this pass.

| Step | Short action and expected result | Elevated PowerShell? | Result / notes |
| --- | --- | --- | --- |
| 1 | Start the exact build above. Check border, status stack and circular headers on each monitor. Quit hotkey exits only Rust Awl. Relaunch. | No | NOT RUN |
| 2 | Open two empty test windows. Expand Home. Click an inactive entry: correct window focuses. | No | NOT RUN |
| 3 | Click its active entry: it minimizes. Click again: it restores and focuses. Check a restored and a topmost fixture with a physical mouse. Record PASS/FAIL/FLASH separately. | No | NOT RUN |
| 4 | Collapse/reopen Home; rapidly reverse it while expanding. Rows clip cleanly, remain clickable, and no blank flash appears. | No | NOT RUN |
| 5 | Open categories, including a long/paged list and an empty category if available. Entries filter correctly, page arrows reach all apps, rapid switches settle cleanly. | No | NOT RUN |
| 6 | Exit Rust Awl and note your real Windows taskbar pins/order without changing them. Relaunch; compare Pinned names/artwork and note missing, extra or reordered pins. Modern/policy pin coverage is not certified. | No | NOT RUN |
| 7 | Launch a harmless stopped pin. Check Pinned remains separate from running Home/category views and opens the intended app/shortcut arguments. | No | NOT RUN |
| 8 | Move between adjacent and distant circular targets in both directions. Confirm stronger stretch, smooth reversal and circular settled highlight, without lingering animation. | No | NOT RUN |
| 9 | Hover an app for less than 0.2 s, then leave: no detail opens. Hover for at least 0.2 s: its name section grows out of the border aligned with that row. | No | NOT RUN |
| 10 | Move from the icon into its detail; it stays open. Leave an attached detail: it retracts. Hover another app: dwell restarts and text/anchor changes correctly. Long text may be ellipsized. | No | NOT RUN |
| 11 | Hover Wi-Fi/Bluetooth/battery for 0.2 s. Check real network name when Windows permits it, connectivity warning, radio status and battery percentage/charging. Unavailable data must not claim a connected/charged state. | No | NOT RUN |
| 12 | Drag the detail away; release, re-drag, then bring it near home and release. Test Escape during dragging. Check text follows its field and no invisible stale hit area remains. One detached detail per monitor persists until another dwell replaces it. | No | NOT RUN |
| 13 | Open/close Power; click outside and change foreground. It dismisses and outside input reaches the other window. Check inline/fallback layout without changing display settings. | No | NOT RUN |
| 14 | Test only short or cancelled holds on Shutdown and Restart (release well before 3 s; also move off/Escape). Rings are red; no action should fire. **Do not complete Shutdown/Restart holds during this checklist. Save all work before any separate power-operation test.** | No | NOT RUN |
| 15 | Hold a status control for 3 s. White ring completes and the matching Settings page opens. Short clicks/off-target/release cancel. Test one control at a time. | No | NOT RUN |
| 16 | **Optional Sleep test only: SAVE ALL WORK FIRST.** Close sensitive activity, click Sleep once, then wake/sign in and confirm Awl recovers. Do not use Shutdown/Restart as substitutes. | No | NOT RUN |
| 17 | B4: drag existing configured sections or the fallback power section when available. Check dead zone, far drop, re-drag, near-home snap and Escape/capture-loss return, with text/content clipped to the field. | No | NOT RUN |
| 18 | D1 click-through: with an empty fixture behind the shell, click dock entries, open interior desktop beside the dock, and painted border separately. Entries capture; interior passes through; painted B1 border captures by design. | No | NOT RUN |
| 19 | D1 window lifecycle: move/resize/maximize/restore/minimize/close/snap dedicated windows, including two windows of the same app and another virtual desktop. No stale entries; only intended current-desktop window activates. See D1_OWNER_CHECKS.md. | No | NOT RUN |
| 20 | D1 packaged identity: test a direct packaged window, then an actual hosted ApplicationFrameWindow with hidden/minimized CoreWindow child if available; check artwork and restore after minimizing. Two packaged HWNDs keep independent actions. Calculator being direct does not prove hosted behavior. Record NOT AVAILABLE if no verified hosted fixture exists. | No | NOT RUN |
| 21 | D1 elevation boundary: keep Awl normal; use only a dedicated harmless elevated fixture. Check physical focus/minimize/restore, note denied focus/FLASH without weakening gates. | Yes, only to create elevated fixture; Awl stays normal | NOT RUN |
| 22 | Repeat fixture open/close and minimize/restore bursts, quit/relaunch Rust Awl, and note stale windows, crashes or increasing handle/resource use. This observation does not by itself close the D1 leak gate. | No | NOT RUN |
| 23 | Close personal apps and Rust Awl. Run the isolated idle trace command below in elevated PowerShell; follow its physical drag prompt, then leave input untouched. It checks a marked 300-s idle interval and graceful exit counters. | **Yes** | NOT RUN |
| 24 | Review trace/log locally. Record present/commit deltas (must be zero), check ETW for work at rest, and note remaining D1 idle/leak limitations. Review metadata before sharing ETL. | Trace capture yes; log review no | NOT RUN |

Idle trace for this exact build and Home configuration (choose a new output
folder each time; do not run another Rust Awl alongside it):

```powershell
.\tools\run-idle-trace.ps1 -RunDirectory target/owner-hover-delay-idle-01 -ExecutablePath target/hover-delay-build/release/Awl-Rust-Dev.exe -ConfigPath config/awl.toml
```

The script refuses existing/unknown WPR sessions rather than cancelling them.
It runs 30 s of owner dragging, 20 s settling, then 300 s of quiet capture.
WPR includes process/path/activity metadata; close personal apps first and
review the ETL before sharing. The script requires elevation and starts/stops
only its owned Rust dev PID. It was syntax-checked here, not executed elevated.

Owner decision after pass: ____________________  Date: ____________________
Blocking failures / approved next scope: __________________________________




Pending, unaccepted clock/status refinement would add the stacked local weekday/date/time
above dock-sized status controls (35-DIP rows, 41-DIP pill width). The clock is
hidden below 560-DIP logical height so Home/Pinned pages remain usable. Test
minute rollover and the local am/pm/date when the clock is visible. Status holds
and 0.2-second details retain their previous behavior.

The existing 300-second idle trace still requires zero total present/commit
changes; that criterion has NOT been changed. A visible live clock intentionally
updates each minute and will be counted by that script. Keep steps 23-24 marked
NOT RUN / clock-aware owner decision pending for this build; do not interpret
these intentional updates as a passed zero-update trace. Static native ten-second
fixture idle results remain separate. No elevated WPR trace was run here.


Clock/status slice STOP: the larger-control separation gate failed. No validated
clock build is available. Commands above retain the last validated hover-delay
build. The preceding clock-specific notes apply only to the pending refinement,
not that validated executable. See CLOCK_STATUS_REPORT.md.

## Clock repair inspection build - 2026-11-22 (UNVALIDATED)
This supersedes the earlier pending idle-policy note: the owner approved two
300-second runs, clock disabled with strict zero deltas, then enabled with ONLY
measured minute-boundary output. Native measured cost is 4 presents / 1 commit;
the trace calibrates its own actual scene before measuring. Neither elevated
trace has been executed here. The validated build at the top remains unchanged.
Inspection command (normal PowerShell, repository directory):
```powershell
.\target\clock-repair-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/clock-repair-owner.log
```
| Step | Additional inspection | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 25 | Check local weekday/date/time and am/pm; leave visible over a minute and confirm update at the minute boundary. | No | NOT RUN |
| 26 | On an available monitor below 560 logical DIP, confirm clock hidden; do not change display settings for this check. | No | NOT RUN |
| 27 | Run both clock-aware idle traces using the command below after closing personal apps and the inspection instance. | Yes | NOT RUN |
```powershell
.\tools\run-idle-trace.ps1 -RunDirectory target/owner-clock-repair-idle-01 -ExecutablePath target/clock-repair-build/release/Awl-Rust-Dev.exe -ConfigPath config/awl.toml
```
STOP: native category fixture failed at crates/platform/tests/dock_sections.rs:80.
This release cannot be labelled validated. Remaining frozen gates were stopped;
see CLOCK_STATUS_REPORT.md. Feature freeze remains.

## Edge reveal / background-app inspection - 2026-11-27
Build: target/background-apps-build/release/Awl-Rust-Dev.exe.
```powershell
.\target\background-apps-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-apps-owner.log
```
Close the previous Rust instance using Ctrl+Alt+Shift+Q before starting.
| Step | Action / expected result | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 28 | With a test window covering the border, approach within 1 pixel without touching: no reveal. Touch the physical edge: reveal promptly. | No | NOT RUN |
| 29 | Repeat each edge and corner, including another monitor if present. Move out of the rail/control area: retract without needing a second push. | No | NOT RUN |
| 30 | Move onto a revealed section, then leave it. Section remains reachable while hovered, but an open menu alone does not pin reveal. Repeat during animation and after window movement. | No | NOT RUN |
| 31 | Click the arrow above the clock: list grows upward and arrow turns down; click again: retracts and arrow turns up. Below the clock cutoff, arrow sits above status controls. | No | NOT RUN |
| 32 | Open with many background apps: grid remains in the border; use both page arrows to reach all entries. Hover an icon to identify its name and PID. | No | NOT RUN |
| 33 | Click a known background app. It receives a foreground/open request; apps without a UI may not show a window. Close/reopen disclosure to refresh the snapshot. | No | NOT RUN |
| 34 | Use only a disposable background test app: release before two seconds to open; hold two seconds to stop. Move off the icon or press Escape before completion: termination cancels. A completed hold must not also launch it. | No | NOT RUN |
| 35 | Open/close Power and background apps alternately; check mutual dismissal, outside-click dismissal, and keyboard foreground changes. Exit and check the Rust process terminates cleanly. | No | NOT RUN |
These additions do not certify the earlier outstanding full frozen gate set.

## Arrow click / circular system hover inspection build
Use target/background-hover-build/release/Awl-Rust-Dev.exe. Normal capture release
now preserves the disclosure, and restored foreground does not immediately
dismiss it. Verify two successive arrow clicks open then close the list; move
across the arrow and Wi-Fi/Bluetooth/battery to check circular gray highlights.
Physical owner result: NOT RUN.
```powershell
.\target\background-hover-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-hover-owner.log
```
Close the previous Rust instance with Ctrl+Alt+Shift+Q first.

## Compact background-program build
Build: target/background-compact-build/release/Awl-Rust-Dev.exe.
Close the old Rust instance first (Ctrl+Alt+Shift+Q).
```powershell
.\target\background-compact-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-compact-owner.log
```
Verify one icon per executable even when it has multiple tasks. Hover entries:
name belongs to an attached section above the grid, without a per-icon overlay.
On a disposable program only, confirm a red ring and termination of its grouped
tasks after two seconds; releasing early still opens it. Result: NOT RUN.

## Stable background header build
Close the prior Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\background-steady-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-steady-owner.log
```
Verify one icon per executable name across paths; distinct executable names
remain distinct even when their icons look alike. Move between icons and gaps:
header remains visible and only name changes; no .exe suffix. Divider separates
name from icons. Icons have circular hover highlights; two-second close ring
stays red. Owner result: NOT RUN. No administrator access required.

## Flat background panel inspection
Close old Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\background-flat-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-flat-owner.log
```
Inline list: hover an icon for 0.2 seconds; its ordinary detail opens beside its
row and retracts after leaving. No fixed inline header or divider. Grid: persistent
name remains above icons without divider. Inspect its right edge with a full and
partial last row; it should be flat apart from intended rounded outer corners.
Owner result: NOT RUN. No elevated PowerShell needed.

## Wallpaper theme / Awl icon inspection
Close the preceding Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\wallpaper-theme-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/wallpaper-theme-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 36 | Original Awl mark appears above app bar; executable shows original app icon. Compact layouts keep dock usable. | No | NOT RUN |
| 37 | Border/pills/hover colors reflect wallpaper while text stays legible. Red hold/power indicators remain red. | No | NOT RUN |
| 38 | With different wallpapers on existing monitors, inspect each monitor's palette. Source/ten colors are recorded as wallpaper_palette lines. | No | NOT RUN |
| 39 | Switch wallpaper in Windows or Wallpaper Engine/Lively normally, and check theme refresh. No wallpaper playback or display setting change is required for other checks. | No | NOT RUN |
| 40 | Live wallpaper: inspect logged source. GPU-only hosts may use Wallpaper Engine preview or Windows fallback. These live-renderer paths were not verified here. | No | NOT RUN |
| 41 | Set wallpaper=false under [theme] and restart to check configured color fallback; restore true afterward if desired. | No | NOT RUN |
Live palettes refresh on wallpaper/settings notifications, not each video frame.

## Wallpaper Engine switch / triple-click refresh build
Close the previous Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\wallpaper-refresh-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/wallpaper-refresh-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 42 | Start while Wallpaper Engine runs. Log should show wallpaper-engine-active-project rather than the unrelated cached Windows image. | No | NOT RUN |
| 43 | Switch between visibly green and blue wallpapers in Engine. Colors refresh after its active config is written. | No | NOT RUN |
| 44 | Open categories, Power/background lists and a detail; detach a disposable section. Triple-click the Awl mark. Sections return to default, details/holds cancel, fresh ten-color request logs as awl_refresh. | No | NOT RUN |
| 45 | One/two clicks do not refresh. Delayed clicks or clicking another control reset the sequence. Three quick completed logo clicks refresh once. | No | NOT RUN |
No physical owner interaction has been certified by the native fixture tests.

## Dark wallpaper palette build
Close old Rust instance using Ctrl+Alt+Shift+Q and run:
```powershell
.\target\dark-wallpaper-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/dark-wallpaper-owner.log
```
Check the green/pink and blue wallpapers: border selects darkest palette color;
control backgrounds remain slightly lighter, with readable text and red action
indicators. Wallpaper switching and logo triple-click refresh stay available.
Owner appearance result: NOT RUN. Normal PowerShell suffices.

## Clock/filter/perimeter-wipe build (2026-11-27)
Close the old Rust instance using Ctrl+Alt+Shift+Q. Normal PowerShell:
```powershell
.\target\theme-swipe-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/theme-swipe-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 46 | Clock day/hour/minute digits are slightly smaller and remain aligned. | No | NOT RUN |
| 47 | Open background apps: Node, WhatsApp, Cross Device Services, Defender Session Helper and WebView2/Message View 2 are absent; regular apps remain grouped. | No | NOT RUN |
| 48 | Switch green/blue wallpapers: new palette starts bottom-center, spreads both ways around the frame, pills and controls, and meets at top-center in about 0.9 seconds. | No | NOT RUN |
| 49 | Switch twice rapidly: current wipe finishes, latest palette follows; hover/click input and dragging stay usable. Leave idle afterward and confirm no continuing wipe. | No | NOT RUN |

## Soft wallpaper wipe build (2026-11-27)
Close previous Rust instance with Ctrl+Alt+Shift+Q, then run in normal PowerShell:
```powershell
.\target\soft-wipe-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/soft-wipe-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 50 | Switch between contrasting wallpapers. Colors blend gradually across the traveling front on border, pills and highlights; no hard color seam or transparency flash. | No | NOT RUN |
| 51 | After about 0.9 seconds the exact new palette settles, with no continuing animation. | No | NOT RUN |

## Wallpaper switching backend (picker deferred)
Use docs/WALLPAPER_SWITCHING.md for the new build and explicit test command.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 52 | Start the new Awl build; call --switch-wallpaper with an installed project path. Wallpaper Engine is already running. | No | NOT RUN |
| 53 | Old wallpaper stays visible until the new live wallpaper grows from a rounded center shape; apps/icons remain above it and clickable. | No | NOT RUN |
| 54 | Border, pills and controls adopt new colors only where the growing shape reaches them; transition layer disappears afterward. | No | NOT RUN |
| 55 | Try a scene, web and video wallpaper separately. Record capture-unavailable or timing problems; initial capture failure must leave the wallpaper unchanged. | No | NOT RUN |
| 56 | Invalid path, absent Wallpaper Engine, concurrent request and readiness timeout leave no stuck cover. Timeout after an accepted load may leave the new wallpaper selected. | No | NOT RUN |
| 57 | With multiple displays, target --monitor 0 then another index; only that monitor switches. Leave idle and check no continuing transition updates. | No | NOT RUN |

## Wallpaper capture repair build
Use the Command Prompt commands in docs/WALLPAPER_SWITCHING.md (new directory:
target/wallpaper-capture-fix-build). The original project.json path was valid.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 58 | Retry the supplied project. Preparation reports GPU or GDI capture; snapshot fills the entire display rather than 128x128. | No; Command Prompt works | NOT RUN |
| 59 | On failure, record the new detailed log. No wallpaper is changed if initial capture fails. | No | NOT RUN |
| 60 | Check loading timing on scene/web/video wallpapers; there is no renderer-ready callback, so slow load behavior remains to verify. | No | NOT RUN |

## Exact-first / replay fallback build
Current build and Command Prompt commands: docs/WALLPAPER_SWITCHING.md,
target/wallpaper-replay-build. Exact live-frame preservation is preferred;
owner permits animation restart when exact capture is unavailable.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 61 | Retry switching. Log shows exact_live_frame when direct capture works; otherwise animation_restart, replay captured and replay_closed=true before the desktop switch. | No | NOT RUN |
| 62 | Fallback does not show the preview GIF or a visible popup over apps; it closes the temporary replay after preparation. | No | NOT RUN |
| 63 | A scene/video may show a different animation pose or replay audio briefly. Confirm acceptable fallback behavior; rounded reveal and Awl palette still follow the same shape. | No | NOT RUN |
| 64 | Failed replay leaves the original desktop wallpaper selected and no temporary popup/taskbar icon; helper exit destroys its owner-bound popup. | No | NOT RUN |

## Reveal visibility / performance repair
Current Command Prompt commands: docs/WALLPAPER_SWITCHING.md,
target/wallpaper-reveal-smooth-build. Start from a visibly different wallpaper.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 65 | New log shows wallpaper_cover visible=true front=true before reveal. The old image remains until the growing shape reveals the new wallpaper. | No | NOT RUN |
| 66 | Border stays visible during replay preparation and reveal; it follows the shape palette and resumes normal auto-hide afterward. | No | NOT RUN |
| 67 | Check smoothness and record frames/max_frame_us. CPU raster benchmark alone is not a desktop frame-rate pass. | No | NOT RUN |

## Right-edge controls and smaller left-bar artwork — 2026-11-27
Current validated build: target/quick-controls-build/release/Awl-Rust-Dev.exe.
Command Prompt launch and validation details: docs/QUICK_CONTROLS.md.

| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 68 | Left-bar icons, clock hour/minute digits and am/pm are smaller; weekday and date retain their sizes. | No | NOT RUN |
| 69 | Press the physical center-right edge: volume/brightness expand; leaving closes; unrelated right-edge positions do not open it. | No | NOT RUN |
| 70 | Drag volume: sound follows the knob, its icon becomes a plain number while held and returns on release. Restore your preferred level. | No | NOT RUN |
| 71 | Drag brightness on supported displays; check the intended display changes and restore your preferred level. Unsupported control is disabled. | No | NOT RUN |
| 72 | Test captured drag beyond the panel, multiple monitors and display scaling; release always ends the hold. | No | NOT RUN |
| 73 | Switch to a contrasting wallpaper: reveal animation is now 900 ms after preparation, with border retained. | No | NOT RUN |

Automatic validation: 159 workspace tests passed, 56 ignored; native read-only
volume probe and synthetic control rendering passed; brightness read was denied
in the sandbox. Device writes and real desktop interactions remain owner checks.

2026-11-27 owner follow-up: current quick-controls-build now uses the whole
visible panel-height edge span, instead of center +/-28 DIP. Verify the closed
right border is flat before and after opening, and test both ends of that span.
Clock date number alone is now 15 DIP. These checks need no elevation.

Current build refinement — compact glass (2026-11-27), same quick-controls-build
launch command. No elevation needed: check the left pills/icons/text are about
20% smaller and every visible center responds to clicks/hover. Check Wi-Fi,
Bluetooth and upright battery states. Check 90% translucent border over both
wallpaper and a dedicated test window: blur may be suppressed by Windows.
Check no backdrop covers the screen center or sticks after auto-hide/dragging,
and repeat after device recovery. Owner results: NOT RUN.
Compact glass current build path supersedes the earlier path: target/compact-glass-build/release/Awl-Rust-Dev.exe (CMD launch in QUICK_CONTROLS.md). Existing running executable was locked. Tests 162 passed, format and synthetic native exports passed; actual blur needs owner check.

WHITE-CENTER REPAIR — current build target/glass-center-fix-build (2026-11-27).
Previous compact-glass-build failed the owner's desktop check: white center.
Close it before starting the repair; CMD command in QUICK_CONTROLS.md. Check:
1. Wallpaper visible inside border immediately after startup.
2. A normal application is visible and clickable through the shell center.
3. Auto-hide/reveal and device recovery do not reintroduce white coverage.
No elevation needed. Results: NOT RUN. True blur disabled; 90% tint retained.

2026-11-27 — Current narrow-left-build (CMD launch in QUICK_CONTROLS.md): verify
left border is 20% narrower with controls unchanged in size, centered on rail.
Logo is larger, clickable across its painted bounds and briefly shakes per click;
triple-click still refreshes. No elevation needed; result NOT RUN.
Masked blur is a separate approved test-only prototype. See MASKED_BLUR_PROPOSAL.md
for the generated checker visual command. It must show a sharp center and blurred
border before product integration. Current owner build still uses 90% tint only.

2026-11-27 — Host-backdrop owner test FAILED visible blur (sharp center, flat tint,
no artifacts, closes). STOPPED permanently for this slice; inactive-window
fallback is an unconfirmed hypothesis. Do not enable its dev-only dependencies.

Wallpaper-only prototype is also STOPPED pending owner review of a failed legacy
byte-identity gate (bottom-pushed-120). Do not treat its new release as validated.
Normal config/awl.toml still disables wallpaper blur. Inspection-only profile,
run command, generated preview grid and baseline/current images are documented in
WALLPAPER_BLUR_PROTOTYPE.md. Real wallpaper placement/refresh/appearance remains
NOT RUN by owner. No additional owner action is required until the gate failure
has been reviewed; no implementation work continued beyond the stop.
