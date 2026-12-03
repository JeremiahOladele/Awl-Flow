# Motion, power menu and temporary taskbar suppression

Owner explicitly authorizes eased physical motion for pill/border opening,
a red bottom-left power button with temporary Sleep/Shut down/Restart popup,
and temporary suppression of Explorer taskbars while Awl runs. This latest
instruction supersedes the earlier no-taskbar-mutation rule for visibility
only: no registry, work-area, display or Explorer-process changes.

Frozen before measuring: finite eased motion with interruption support,
no instant pill height jumps; startup border visual offsets, fixed surfaces,
zero content-only scene rebuilds, no per-frame contour extraction; power
button/menu routing and real actions wired but NEVER invoked in tests;
temporary taskbar visibility guard restores on normal exit/owner death,
event-driven reveal/restart handling, no idle polling. Native UI/menu is OS
owned; still one Awl composition overlay per monitor. No crates or Cargo
features added. Tests use synthetic content, never personal screenshots.
Legacy eight exports unchanged with original disabled-feature configs.
Full-shell physical power/taskbar behavior is owner-run; scoped evidence
must not be presented as live acceptance.

## Final requested layout

Owner follow-up increases only the left rail from 39 to 58.5 DIP (1.5x).
Top/right/bottom remain 12 DIP. Dock width stays 31 DIP; the Home button,
app icons and power glyph keep their prior scale and are centred in the
wider rail. The inner Home pill now extends down around the apps as well
as the outer pill. Its header remains a separate hit target, so clicking
an app does not toggle Home. Padding encloses the final icon without clipping;
overflow capacity reserves the bottom power-button area. The active app uses
a brighter background to remain distinct from the expanded inner pill.

## Motion and rendering

Pill height uses an interruptible 200 ms cubic ease-out, rescaled by frame
time. Reversing midway starts from the visible height. Closing retains the
old item layout while the pill clips it progressively; inner and outer
bottoms move together. Runtime app-count changes retarget the same motion.

On normal shell startup, the four fixed border visuals slide from outside
the monitor into their target positions over 240 ms. This changes visual
offsets and commits, not field geometry or surfaces. Controls wait until
entry settles. Diagnostic/export modes retain a fully open frame. B4
pointer following, existing push easing, logical detach/home release and
fullscreen safety yielding are retained. There is no permanent animation
callback: the existing transition-only message loop blocks after settle.

Home UI animation is content-only: exact input regions stay installed and
new per-frame contour jobs are suppressed. Labels/content use current
animated layout for hit testing and paint. Field geometry/cached regions,
fixed drag surfaces and populated scene swaps remain the existing system.

## Power control

A red vector power glyph sits at bottom-left. A physical press/release opens
Windows' temporary native menu with Sleep, Shut down and Restart. Windows
creates its own transient stock menu window; no second Awl composition
renderer/overlay is added. Menu animation follows Windows' settings. A menu
waits for any current Awl transition to finish, avoiding a paused animation
jump during the modal native menu. Cancel/Escape performs no power action.

Selecting an item requests the real operation. Shutdown/restart use the
absolute system shutdown.exe with /s or /r and /t 0, without /f; Windows
handles unsaved-app prompts. Sleep calls the system SetSuspendState API
without hibernation/force/wake-disable flags, temporarily enabling and then
restoring SeShutdownPrivilege. System API signatures were checked against
the installed Windows bindings; no new crate or Cargo feature was enabled.
Failures are logged and shown as a standard native error dialog. Actual
power requests were NEVER called during automated validation.

## Taskbar replacement lifetime

Shipped configs enable hide_taskbar=true. After successful shell startup,
a non-rendering guard mode of the same executable hides Explorer-owned
Shell_TrayWnd/Shell_SecondaryTrayWnd windows. It verifies both class and the
owning executable against SystemRoot/explorer.exe; it never hides a window
based solely on its title/class. WinEvent create/show callbacks re-hide
revealed or recreated taskbars, including secondary monitor bars. It does
not terminate Explorer, alter registry/auto-hide settings, change display
settings, or change Windows work areas.

The guard uses a blocking owner-process/stop-event wait and message loop,
not polling. The parent logs its PID. This adds one non-rendering helper
process (and its blocking waiter thread), which must be included in future
whole-shell CPU/memory accounting. Normal exit signals stop; owner-process
death wakes the guard and restores the taskbars it hid. Saved handles are
rechecked against Explorer identity before restore. Startup failure unwinds
visibility changes. If the guard is also forcibly killed, automatic restore
cannot run; the recovery command below restores verified Explorer taskbars.
No real taskbar hide/restore was executed in sandbox validation.

The existing maximized-window exclusion could otherwise remove the dock.
In Home + taskbar-replacement mode, copied window influences/exclusion
rectangles protect the left rail. The same resulting field feeds CPU/GPU
and input. Ordinary/maximized windows can remain behind that overlay column;
no Windows work-area reservation or app repositioning is performed. True
fullscreen still yields according to existing policy. Other configurations
retain the original window policy. Unit tests verify the Home/power points
remain available and legacy policy stays unchanged.

## Evidence and practical limits

- 100 workspace tests passed, including finite easing/reversal, nested pill
  sizing, unchanged dock scale, power hit target, protected rail and command
  plans which never force-close apps. Latest small active-highlight color
  refinement was compiled in the final build; it changes no geometry.
- Native motion fixture: opening via offsets adds zero presents, keeps surface
  identities, and completes; eased pill frames keep zero strip rebuilds and
  zero empty-root commits. Red power glyph verified in GPU readback.
- Ten-second native UI idle: presents 116 -> 116, commits 45 -> 45.
- Native Home paint checks passed at 96/120 DPI, collapsed/expanded, CPU/GPU,
  with zero painted pixels outside the existing region. Twenty injected
  renderer recoveries passed with Home/power content.
- Native guard safety test passed: a hidden fixture with taskbar-like class
  but a non-Explorer owner is rejected and untouched. It does not exercise
  the real Explorer taskbar or owner-process-death restoration.
- Logs: target/motion-power-workspace.log, motion-power-native.log,
  motion-power-home-native.log, motion-power-guard-native.log.
- Synthetic preview target/motion-power-fixtures/preview.png was privacy-
  reviewed: generated gray fixture icons/shapes only; no live app capture.
- Full-shell input/visual animation quality, taskbar edge-hover/Win-key reveal,
  Explorer restart, normal/crash restoration and real device power behavior
  still need owner normal-shell checks. Existing D1 packaged identity and
  long idle/leak gates remain open. Native fixtures do not close those gates.

## Owner run / recovery

Close the old Rust instance with Ctrl+Alt+Shift+Q, then run from normal
PowerShell in the repository:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/motion-power-owner.log
```

Check opening and repeated/rapid Home toggles; the smaller pill should grow
with its apps. Check the red power button and cancel the menu to inspect it
without acting. Selecting Sleep/Shut down/Restart really requests that action.
Check taskbar suppression at monitor edges, then quit with Ctrl+Alt+Shift+Q
and confirm the original taskbars return. Do not treat native fixture results
as evidence for these physical checks. Avoid killing the guard process/tree
when checking restoration after stopping only the main Awl process.

If both processes were forcibly terminated, after closing Awl restore with:

```powershell
.\target\release\Awl-Rust-Dev.exe --restore-taskbar
```

To opt out of suppression, set hide_taskbar=false and restart. It defaults
false for historical configs which omit the new field; shipped configs
explicitly enable it. No next feature phase started. Git was not run.

Files changed:
- apps/awl/src/main.rs
- apps/awl/src/shell_geometry.rs (new)
- config/awl.toml
- config/b3-sections.toml
- crates/config/src/lib.rs
- crates/config/tests/edge_thickness.rs
- crates/core/src/lib.rs
- crates/core/src/home_dock.rs
- crates/core/src/ui_motion.rs (new)
- crates/platform/src/lib.rs
- crates/platform/src/motion.rs
- crates/platform/src/power.rs (new)
- crates/platform/src/taskbar_guard.rs (new)
- crates/platform/tests/home_dock.rs
- crates/platform/tests/motion_power.rs (new)
- crates/render/src/lib.rs
- crates/render/src/home.rs
- docs/MOTION_POWER_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md
- docs/HOME_DOCK_REPORT.md
- docs/TOPBAR_PLAN.md

Suggested commit: Animate nested Home dock, add power menu and temporary taskbar guard.
## Final release verification

Offline release rebuild and Rust format check passed. Eight fresh retained
legacy BGRA exports are byte-identical (original configs, new UI/guard off).
No historical baselines changed. Receipt:
target/motion-power-legacy-eight/receipt.json.
Release Awl-Rust-Dev.exe SHA-256: 76c40c3e4e01aca9852a7a9778307edd84fc19d5edabfa5a93fbc99be1b71b0e.
No real sleep/shutdown/restart, real taskbar mutation or registry/work-area/
display change was performed during tests. Owner live checks remain open.
