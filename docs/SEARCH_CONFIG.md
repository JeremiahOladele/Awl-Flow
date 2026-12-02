# Search: command hint and the Config command — 2026-12-02

Owner request:
- The empty search box hints that `>` opens commands.
- A new `>config` command opens a config section. For now it holds one simple, flat toggle: hide Awl from recordings. More settings and the real config design come later.
- The owner wants to record Awl.

## Design

- Placeholder: "Search apps, or type > for commands".
- Command list: Calculator, Compressor, Converter, Wallpaper, **Config** ("Awl settings", Segoe Fluent settings glyph).
- Running Config switches search into a settings view (like the wallpaper picker, but in the normal-width section):
  - A title, "Config", and one row: "Hide Awl from recordings", with a short description and a flat on/off switch on the right.
  - Click on the row, Enter, or Space flips it. Backspace returns to the command list; Esc closes search. Typed characters are ignored.
- What the toggle does:
  - On: Awl's overlays are excluded from screen capture (screenshots and recordings). This is today's behaviour in frost snapshot mode, and on stays the default there.
  - Off: Awl is visible in recordings. Frost snapshots would now capture Awl itself, so while it is off the frosted border blurs the wallpaper image instead (the config file's existing "wallpaper" source).
  - With the config source "wallpaper", the default is off. Turning it on only excludes Awl from capture; the frost source does not change.
- The choice is saved in `%LOCALAPPDATA%\Awl-Rust-Dev\settings.json` and applied at startup. A missing file means the default. An unreadable file means the default plus a visible error in the config view, and the file is not overwritten until the owner flips the toggle.
- No new dependency, no new window, no polling. Nothing here changes a Windows or device setting; display affinity applies only to Awl's own windows.

## Acceptance gates (frozen before measuring)

1. Core: the placeholder constant is the text above. Command mode lists five commands in the order above, `>conf` ranks Config first, and every command has a name, description and glyph.
2. Core view: in settings mode the section keeps the normal width, shows no app or command rows, and the switch and row rectangles sit inside the section and above the input at scales 1, 1.25, 1.5 and 2.
3. Controller (no real capture changes; the effect is recorded, not applied):
   - Running Config opens the settings view and keeps search open.
   - Enter, Space and a click on the row each flip the value once and report one change to apply.
   - Backspace returns to the command list; Esc closes; typed text does not change the query.
4. Settings file: save → load round-trips both values; a missing file gives the default; a corrupt or oversized file gives the default with an error, and the file is left untouched.
5. Frost fallback: with snapshots switched off, the blur worker's snapshot source captures nothing and returns no image; switched on again, a due snapshot is taken (unit test with a fake capture).
6. Native synthetic preview: exports of the empty search box and the config view (on and off), reviewed by eye; generated content only.
7. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8; a fresh release.

Owner-run: record the screen with the toggle off (Awl visible) and on (Awl absent), and check that the choice survives a restart.

## Result: 2026-12-02

All gates pass.
1. Core: pass. `placeholder_hints_commands_and_config_view_fits_the_section` and the updated command-mode test.
2. Core view: pass at scales 1, 1.25, 1.5 and 2 (same test).
3. Controller: pass. `config_view_toggles_recording_once_per_input_and_leaves_cleanly`.
4. Settings file: pass. `settings_round_trip_default_and_reject_bad_files`.
5. Frost fallback: pass. `disabled_snapshots_capture_nothing_and_resume_when_enabled`.
6. Preview: placeholder, config-on, config-off and commands exports reviewed by eye. Synthetic content only, nothing committed.
7. Workspace: 301 passed, 0 failed, 109 ignored; fmt clean. App-search native 2/2. Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Notes for the owner:
- Adding Config changed existing test expectations as a direct consequence: `>` now lists five commands, and "con" matches both Config and Converter. No threshold was relaxed.
- An empty `>` filter now lists commands in their declared order (Config last), not alphabetically, so the list matches the design above.

Not tested automatically: a real screen recording, and the real capture-exclusion switch on a live desktop. Both are owner-run.

Release: target/search-config-release/release/Awl-Rust-Dev.exe, SHA-256 92429A04455D462B8932B8637686D13520895906D5F7C4AE4DF6A54FDF59164D.
