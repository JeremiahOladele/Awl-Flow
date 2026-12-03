# Power hold and system status slice

Frozen before measurement: shutdown requires 3 seconds of continuous physical
hold on its own action, with a red progress ring, fires once and cannot fire
on short click/release/cancel/capture loss or leaving the target. Sleep and
restart remain click actions. Outside physical presses and focus loss close
the power menu without consuming the other application's input. Add a compact
Wi-Fi/Bluetooth/battery pill above power; each settings target uses the same
hold ring. Status is event-driven; unavailable readings are not reported as
connected or charged. No real shutdown/sleep/restart in tests.
Owner approved Windows features: Devices_Radios, Networking_Connectivity,
System_Power, Foundation, Foundation_Collections. No new crate.
Gates: hold/cancel/once tests, status-layout containment/reachability, workspace,
native surface/idle checks, eight legacy byte comparisons, format, fresh release.
Physical mouse/status/settings acceptance remains owner-run.

## Implementation and results - 2026-11-21

Shutdown is hold-only: continuous captured hardware press on its action for
three monotonic seconds, one activation, red ring progress. Early release,
moving off (including a moving target), Escape, capture loss and foreground
loss cancel the hold. A short shutdown click does nothing. Sleep and restart
retain their existing physical click/release behavior. Tests never invoke
real power actions. The completed hold invokes the existing non-forced
Windows shutdown path; Windows can still block shutdown for unsaved apps.

The existing non-consuming hardware mouse hook records outside presses only
while the power menu is open. Pressing elsewhere closes it and leaves the
original input untouched; foreground changes close it too. Detached fallback
panels still use the existing return-home/close animation.

A compact horizontal status pill sits above power, with Wi-Fi/Bluetooth/
battery glyphs. Wi-Fi indicates radio/connection state, Bluetooth radio state,
and battery fill charge fraction. Dim means unavailable/no reading; no SSID,
device name or private content is collected for logging. Each glyph has a
three-second hold ring opening its Settings URI: network-wifi, bluetooth,
batterysaver. Short clicks do not open Settings. Power opening shifts the
pill smoothly upward when using the inline actions; existing fallback
actions remain beside power. Following a moving target is required to keep
its hold alive.

WinRT radio/network/power notifications drive a worker that sleeps on a
condition variable. Device-change messages refresh radio enumeration. Idle
has no polling. Subscriptions are removed at shutdown. The approved five
Windows features are enabled on the existing crate; no new crate or HWND.
Runtime layout reserves 40 DIP for status; at heights below 360 DIP the dock
starts at 24 DIP to retain a usable compact page. Existing fixture layouts
without status retain their original geometry and assertions.

Verification passed:

- 116 workspace tests, including three-second/once/cancel state tests and
  status containment, power separation and all-entry reachability at
  300/360/480/600/768/900/1080 DIP and four DPI scales, power open/closed.
- Native read-only initial status snapshot and subscription teardown.
  This does not certify every owner's hardware transition or permissions.
- Native category/status/hold visuals: 230 updates, zero rebuilds or empty
  commits; marked 10-second presents/commits 924/231 to 924/231.
- Native power/status motion: 216 updates, zero rebuilds/empty commits;
  marked 10-second counters 868/217 to 868/217.
- Existing renderer recovery fixture: 20/20, Home idle 52/13 to 52/13.
- Eight legacy exports byte-identical; format and fresh offline release pass.

Logs: target/system-controls-{workspace,core,status,category,power,recovery,
release}.log. Initial compile caught an SDK import-library mismatch; corrected
to RuntimeObject, then successful final link/build and native tests rerun.
Byte receipt: target/system-controls-legacy-eight/receipt.json.
Preview: target/system-controls-review.png, reviewed synthetic icons/field
only; no desktop capture or personal content.

Physical hold/cancel, outside clicks, actual Settings destinations and live
hardware transitions remain owner-run. Full-shell elevated idle/leak checks
remain separate; native fixture results do not close them.

Quit the previous Rust dev instance, then run from the repository:

```powershell
.\target\system-controls-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/system-controls-owner.log
```

Files changed:

- crates/platform/Cargo.toml
- crates/platform/src/lib.rs
- crates/platform/src/edge_reveal.rs
- crates/platform/src/system_status.rs
- crates/platform/tests/dock_sections.rs
- crates/core/src/lib.rs
- crates/core/src/hold.rs
- crates/core/src/home_dock.rs
- crates/core/src/ui_motion.rs
- crates/core/tests/dock_height_matrix.rs
- crates/render/src/home.rs
- apps/awl/src/main.rs
- apps/awl/src/pinned_power_tests.rs
- docs/SYSTEM_CONTROLS_REPORT.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Suggested commit: Add hold-to-shutdown, dismissible power menu and system status pill.
No Git commands or real power actions were run.

Vertical correction frozen gates: stack Wi-Fi/Bluetooth/battery above power, retain hold/status behavior; existing height/DPI reachability and power separation tests, native motion/idle, format and fresh offline release must pass. No assertion relaxation.

Vertical correction STOP: status_pill_reserves_space_and_all_entries_remain_reachable failed its unchanged status-versus-dock separation assertion. The stacked pill requires a larger inline-power clearance than the horizontal arrangement. No validated vertical handoff. Stopped under AGENTS.md; no assertions relaxed. Existing accepted horizontal build remains target/system-controls-build/release/Awl-Rust-Dev.exe.

Clearance repair frozen gates (2026-11-21): derive inline-power dock clearance from the stacked status bounds, retaining the existing 8-DIP separation, fallback behavior and all unchanged assertions. Run height/DPI reachability, workspace, native category/power motion and marked idle, renderer recovery, eight legacy comparisons, format and fresh offline release. No new dependencies, thresholds or architecture.

Clearance repair STOP (2026-11-21): inline ceiling now derives from the actual status-stack top minus its 116-DIP power shift and 8-DIP gap. Unchanged dock_height_matrix: 3/3 pass, including status separation/reachability at seven heights and four scales. cargo fmt --all -- --check failed on wrapping of this edit; stopped under AGENTS.md. Workspace/release had started concurrently and were interrupted; neither is certified. Native motion/idle, recovery and legacy comparisons were not rerun. No accepted release. Evidence: target/clearance-height.log, target/clearance-workspace.log, target/clearance-release.log.

## Clearance repair verification completed - 2026-11-21

Owner accepted the repair solution and authorized continuation after the
formatting STOP. Applied rustfmt's line wrapping; no assertions or gates
changed. Inline clearance derives from the stacked status top, subtracting
the existing 116-DIP power shift and 8-DIP separation. The existing fallback
is selected when the required shift cannot fit above the dock.

Checks on this repair:
- Format check passed.
- Offline workspace: 116 passed, 0 failed; 29 native/manual tests ignored by
  the default runner. The relevant native fixtures below ran explicitly.
- Unchanged height/DPI matrix passed, including status separation and entry
  reachability at 300/360/480/600/768/900/1080 DIP and scales 1/1.25/1.5/2,
  power open/closed and Pinned/Music/collapsed states.
- Native category/status: 230 updates, stable surfaces, zero rebuilds and
  empty commits; marked 10-second idle presents 924->924, commits 231->231.
- Native power/status: 216 updates, stable surfaces, zero rebuilds and
  empty commits; marked 10-second idle presents 868->868, commits 217->217.
- Existing Home renderer fixture: 20/20 recoveries; marked 10-second idle
  presents 52->52 and commits 13->13.
- All eight legacy raw exports byte-identical using the fresh release.
- Fresh offline release build passed. Cargo reported incremental-cache hard
  link warnings and used copying instead; no compilation/test failures.

Evidence: target/clearance-workspace.log, target/clearance-category.log,
target/clearance-power.log, target/clearance-recovery.log,
target/clearance-release.log, target/clearance-legacy.log and
 target/clearance-legacy-eight/receipt.json. The legacy runner is the existing
comparison script with only binary/output paths redirected.

Physical visual acceptance, hold/cancel/outside clicks, actual Settings and
hardware transitions, full-shell elevated idle and leak gates remain owner
checks. Fixtures never invoke real power actions. No dependencies, settings,
architecture or baseline images changed; no commit or running app replacement.

Quit the previous Rust dev instance, then run:

```powershell
.\target\clearance-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/clearance-owner.log
```
