# App search command mode — owner request 2026-12-02, gates frozen before code

Owner request: typing `>` in app search switches it to command mode. The app list is replaced by a list of commands. For now there are four: Calculator, Compressor, Converter, Wallpaper. Their actions are left empty and will be built separately. Each row keeps the app-row layout: a main icon, the name, and a short sentence under it.

Scope:
- Command mode is on while the query starts with `>`. The text after `>` filters the commands, using the same ranking as apps. Deleting the `>` returns to apps.
- Command rows show an icon tile (a Segoe Fluent glyph), the name, and a one-line description. They have no favorite or hide buttons. The hidden-apps button is not shown or clickable in command mode.
- Clicking a command row or pressing Enter runs the selected command. Running is a no-op stub for now and keeps search open.
- Hidden-apps view, favorites and the app catalog are not changed by command mode.
- No new HWND, surface, dependency or config key.

Gates (all must PASS):
1. Core unit tests:
   - `>` alone lists all four commands, in the order Calculator, Compressor, Converter, Wallpaper.
   - `>con` lists Converter only. `>zzz` lists none. Uppercase works the same.
   - A query without a leading `>` is not command mode.
   - At 1×, 1.25×, 1.5× and 2× scale, every command row's click returns `Action::Command(i)`. Favorite and hide buttons are never returned. The hidden-apps button is not a target. Rows sit inside the section and above the input.
   - Every command has a non-empty name and description.
2. App controller tests:
   - Typing `>` replaces the app matches with the four commands. Backspace returns the app list.
   - Enter and a click both run the selected command (stub recorded). Search stays open, and no app is launched.
   - Hidden view and favorites stay as they were.
3. Native preview: the existing app-search native preview also exports a command-mode frame. Stable surface ids, 0 rebuilds, 0 empty commits and the 10 s idle (0 presents, 0 commits) are unchanged. The frame is reviewed by eye.
4. Unchanged gates:
   - Workspace tests and fmt.
   - App-search native tests 2/2.
   - Feature-off identity: CPU 8/8, GPU 8/8.
   - A fresh release is built.

Not in scope: what each command does.

## Result: 2026-12-02, all gates PASS

1. Core: `command_mode_lists_filters_and_targets_commands` passes.
   - The order is Calculator, Compressor, Converter, Wallpaper.
   - `>con` and `>CON` list Converter only. `zzz` lists none. A query without a leading `>` (including ` >con`) is not command mode.
   - At all four scales, every point of each row, including where the favorite and hide buttons would be, returns `Action::Command(i)`. The hidden-apps button is not a target. Rows sit inside the section and above the input.
2. Controller: `command_mode_replaces_apps_and_runs_stub_commands` passes.
   - `>` replaces the apps with the four commands, `>wall` lists Wallpaper, and backspacing past `>` brings back the favourites-first app list.
   - Running a command records the stub, keeps search open and sets no error. An out-of-range index does nothing.
   - Preferences and hidden view are unchanged.
   - The test drives the same `action(Command)` path that Enter and a click use. The real key and click delivery is covered only by the existing native tests, not run with a real `>` keystroke.
3. Native preview: `commands.bgra` is exported (now 15 exports). Stable ids, 0 rebuilds, 0 empty commits; idle presents and commits delta 0.
   - The frame was reviewed by eye: icon tiles with glyphs, names, descriptions, and no heart or eye buttons.
   - A "Commands" caption above the input was tried and dropped, because it overlapped the last row's description. It was never part of the request.
4. Unchanged gates:
   - Workspace 266 passed, 0 failed, 102 ignored; fmt is clean.
   - App-search native 2/2. Each test is run alone, because two in one process fail at window-class registration; that is the existing test setup.
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Not tested: typing `>` in the real app (owner-run), and how the glyphs look in the real theme.

Release: target/search-commands-release/release/Awl-Rust-Dev.exe, SHA-256 F0782EDDB60B41D96EC6A18F540E3874EF42F69D531BF52C5DD2388FBEBD1FA3.
