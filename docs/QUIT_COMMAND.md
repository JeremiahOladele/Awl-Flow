# Quit command — 2026-12-02

Owner request: "add an extra command to the command page … it just closes all and reverts Windows back to default."

## Design

- New command "Quit Awl", described as "Close Awl and give Windows back its taskbar", with the Segoe Fluent power glyph (0xE7E8). It is listed last, after Config.
- Running it (Enter or a click in the `>` list) asks the app to quit. Main posts `WM_CLOSE` to this process's own overlay (`request_shutdown_for(Some(own pid))`). That is the same path as the existing `--quit` switch and the quit hotkey: the message loop ends and the normal teardown runs.
- What "back to default" means here, from the existing teardown:
  - the input hooks are removed;
  - every overlay window closes;
  - the taskbar guard is dropped, so a taskbar hidden by `hide_taskbar` comes back.
  Awl changes no other Windows setting (no work area, no display settings).
- Not reverted, on purpose: the chosen wallpaper, radio states, settings.json and the package identity registration. These are the owner's own choices; `Unregister-Identity.ps1` remains the way to remove the identity.
- Search itself only records the request (`take_quit`), so tests never close anything.

## Acceptance gates (frozen before measuring)

Q1. Core: seven commands, in the order Calculator, Compressor, Converter, Wallpaper, Quick Browse, Config, Quit Awl. An empty `>` filter lists them in that order; "quit" ranks Quit Awl first. Existing ranking expectations change only where "Quit Awl" now matches.
Q2. Controller: running Quit Awl records exactly one quit request and keeps nothing else changed. `take_quit` reports it once. Other commands never request a quit.
Q3. Native preview: the `>` list with seven rows, reviewed by eye; generated content only.
Q4. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU identical to the accepted spring release; a fresh release.

Owner-run: run `>quit`. Awl closes on every monitor, the taskbar is back if it was hidden, and the log ends with its normal exit lines.

## Result: STOPPED at Q3 — 2026-12-02

- Q1: pass in code. Seven commands in the stated order; "quit" ranks Quit Awl first. No existing ranking expectation changed: "Quit Awl" matches none of the old filters.
- Q2: pass (`command_mode_replaces_apps_and_runs_stub_commands`, extended).
- Q3: FAIL as frozen. The search section is capped at 440 DIP on every screen size, which fits 6 rows (`capacity`, an existing rule). The `>` list therefore shows 6 commands at a time, and Quit Awl is reached by scrolling or arrowing down past Config. The core test asserting 7 visible rows (`command_mode_lists_filters_and_targets_commands`) fails for this reason; nothing else fails (315 passed, 1 failed).
- Not run: the native preview, identity and the release. Nothing committed; the work is in the working tree.

Owner options:
A. Keep 6 visible rows; Quit Awl is one scroll step down. The test changes to "capacity rows, and the 7th reachable by scrolling".
B. Let the command list (only) grow to fit all commands: about 52 DIP taller when typing `>`. This changes the section size rule.

## Owner decision and result — 2026-12-02

Owner chose option A: "Keep 6, scroll". The Q3 expectation becomes: the `>` list shows 6 rows, and one wheel step down brings Quit Awl into view. This is the owner's decision, not a relaxed threshold.
- `command_mode_lists_filters_and_targets_commands` now asserts 6 visible rows without Quit Awl, and Quit Awl as the last row after one scroll step, at scales 1, 1.25, 1.5 and 2. The native preview asserts 6 rows.
- The `>` list preview was reviewed by eye: 6 rows, Config last on screen.
- Workspace 316 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU output byte-identical to the accepted spring release in 8/8 cases.
- Not tested automatically: actually quitting through the command. Tests only check the recorded request; quitting is owner-run.

Release: target/quit-command-release/release/Awl-Rust-Dev.exe, SHA-256 AB6EE07320E0FEF51C9AADE2435D3847024FDC2A86CE12867880AA0021614089.
