# Wallpaper picker — owner request 2026-12-02, gates frozen before code

Owner request:
- Choosing the Wallpaper command in app search widens the search section sideways until it touches both screen edges. The whole panel is then used for wallpapers.
- Wallpapers sit in one row. At first there are none, only a "+" card. Clicking "+" opens an add sheet: choose a file (a local image or a Wallpaper Engine project), or paste a link to a Wallpaper Engine Workshop item.
- You move through the row by dragging with the cursor, the scroll wheel, or the arrow keys. The selected card is the one in the middle. It is pushed up and is bigger than the others, and cards grow continuously as they move towards the middle.
- Picking a Wallpaper Engine wallpaper requires that you are subscribed to it (it is downloaded). Wallpaper Engine then switches to it. Picking a local wallpaper closes Wallpaper Engine's wallpaper on that monitor and sets the Windows wallpaper.

Design:
- Same section and HWND. The app-search section's span eases from its centred width to the full monitor width (`wide`, 0.22 s). It is rebuilt per frame like the other dynamic sections. The startup superset reserve covers the full-width span. Height is unchanged.
- Core `wallpaper_picker`:
  - carousel position eased toward the selection; continuous card emphasis `e = max(0, 1 − |i − position|)`, which drives size (up to 1.3×) and lift;
  - drag follows the pointer and snaps to the nearest card on release;
  - click: a side card is selected; the middle card is activated;
  - the "+" card is the last card;
  - Workshop link parsing; the add-sheet layout.
- App `wallpaper_library`:
  - the list is persisted at `%LOCALAPPDATA%\Awl-Rust-Dev\wallpapers.json` (paths and workshop ids only, size-bounded);
  - Workshop items are resolved under every Steam library at `steamapps/workshop/content/431960/<id>/project.json`;
  - thumbnails are decoded off the UI thread, which is woken when they are ready;
  - applying goes through a backend trait, so tests use a fake.
- Real backend:
  - Wallpaper Engine uses the existing owner-verified `--switch-wallpaper` helper (reveal animation; it needs Wallpaper Engine running);
  - local uses `wallpaper64.exe -control closeWallpaper -monitor N` when Engine is running, then `IDesktopWallpaper::SetWallpaper` for that monitor only.
- File choice uses the Windows file dialog (a system dialog, not an Awl-rendered window). The search keyboard session is ended before it opens and restarted afterwards, and clicks made inside the dialog are discarded, so search does not close.
- No new crate dependency. Only `windows` crate features are added.

Gates (all must PASS):
1. Core picker unit tests:
   - Empty library: one "+" card, centred, the largest and highest; activating it returns Add.
   - With N cards: the selected card is centred horizontally, has the largest size and the highest lift, and the cards either side are symmetric. Emphasis is continuous while the position eases (no jump larger than one frame's step).
   - Arrow keys move by one and clamp at both ends. The wheel moves by one per notch.
   - A drag moves the row continuously with the pointer and snaps to the nearest card on release. A press without movement on a side card selects it; on the middle card it activates.
   - Link parsing accepts a bare id, a `steamcommunity.com/sharedfiles/filedetails/?id=` URL (with extra query parameters) and `steam://url/CommunityFilePage/<id>`. It rejects other hosts, empty input and non-numeric ids.
   - All of the above at scale 1, 1.25, 1.5 and 2.
2. Section span: wide 0 equals today's search span exactly; wide 1 is [0, w]; the span changes monotonically. `BorderField::with_sections` accepts it at 640×300, 800×600, 1920×1080 and 3840×2160. With wide 0 the field is byte-identical to today's.
3. Library (app tests, generated fixtures only):
   - Save and load round-trip. Oversized or invalid files load as an error and leave the list empty, never panic.
   - Workshop resolution finds a generated `431960/<id>/project.json` in a generated library. A missing id is "not subscribed".
   - Apply with the fake backend:
     - not subscribed: an error, and no backend call;
     - subscribed Engine item: exactly one engine call with its project;
     - local item: exactly one local call;
     - missing local file: an error, and no call.
4. Controller (app tests):
   - Running the Wallpaper command enters picker mode (wide target 1).
   - Esc closes search. Backspace returns to the command list (wide target 0).
   - Adding a link with the fake resolver appends an entry and persists it. A bad link shows an error and appends nothing.
   - Arrow keys and Enter drive the picker.
   - No real wallpaper, Engine or Windows setting is touched by any automated test.
5. Native preview (synthetic thumbnails, no personal images):
   - The app-search native preview also exports the widened picker with cards, and the add sheet.
   - Stable surface ids, 0 rebuilds, 0 empty commits, and the idle delta of 0 presents and 0 commits are unchanged.
   - Frames are reviewed by eye.
6. Unchanged gates:
   - Workspace tests and fmt.
   - App-search native 2/2.
   - Identity CPU 8/8, GPU 8/8.
   - A fresh release is built.

Owner-run only: actually switching a Wallpaper Engine or a local wallpaper, the file dialog, and the feel of the drag.

## Result: 2026-12-02, all gates PASS

1. Core picker: 7 tests pass at all four scales.
   - Empty library: one "+" card, centred, the largest; a click and Enter both return Add.
   - The middle card is centred, the biggest and the highest. Its neighbours are symmetric and never overlap it.
   - Emphasis while easing never jumps more than 0.25 per frame.
   - Arrows, Home and End move and clamp, and the wheel moves one card per notch.
   - A drag follows the pointer, clamps at the ends and snaps to the nearest card. A click on a side card selects it; a click on the middle card activates it.
   - Every add-sheet target sits inside the sheet.
   - Link parsing accepts and rejects as frozen, including a look-alike host and an over-long input.
2. Span: `span_widens_from_search_width_to_screen_edges` passes. At wide 0 the span equals the old section exactly; at wide 1 it is [0, w]; it changes monotonically. `with_sections` accepts it at 640×300, 800×600, 1920×1080 and 3840×2160. The view keeps its height and returns to the exact narrow bounds.
3. Library: 3 tests pass (round-trip and bad files; Workshop resolution only when subscribed; apply makes one backend call or returns an error with no call; a failed save keeps the list).
4. Controller: `wallpaper_command_opens_picker_adds_links_and_applies_through_backend` passes. It uses a recording backend: no real wallpaper, Engine or Windows setting is touched.
5. Native preview: `picker-widening`, `picker` and `picker-add` are exported with synthetic gradients (18 exports). Stable ids, 0 rebuilds, 0 empty commits; idle delta 0 presents and 0 commits. Frames reviewed by eye.
6. Unchanged gates:
   - Workspace 278 passed, 0 failed, 102 ignored; fmt is clean.
   - App-search native 2/2 (each run alone).
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8. The full-width startup reserve did not change any baseline.

Choices made without asking (easy to change):
- The "+" card is the last card.
- Applying a wallpaper closes search, so the change can be seen.
- A Workshop item that isn't downloaded yet can still be added; it shows "not subscribed", and picking it says "Subscribe to this wallpaper in Steam first".
- Esc in the add sheet closes only the sheet. Backspace in the picker returns to the command list.

Not tested (owner-run):
- Really switching to a Wallpaper Engine item. This uses the existing `--switch-wallpaper` helper while Engine is running, or starts Engine with `-control openWallpaper` when it isn't.
- Really setting a local wallpaper: `closeWallpaper` on that monitor, then `IDesktopWallpaper::SetWallpaper`.
- The Windows file dialog, Ctrl+V paste, the feel of the drag, and thumbnails of real images.

Release: target/wallpaper-picker-release/release/Awl-Rust-Dev.exe, SHA-256 EBCED44E4A5275AC60EE3D6F0146A3BC26D13DE80BFA18E35504BC1A6B334420.

## Owner report 2026-12-02 — local to Engine switch and panel height; gates frozen before code

Owner results:
- local to local works; Engine to Engine works; Engine to local works;
- local to Engine does not work: the cursor shows busy and nothing changes;
- the picker panel is too tall, half the screen. The owner wants 1:3.

Diagnosis: the helper logs, read-only, at %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-*.log. Each failed run logs:
- \exact_unavailable=No wallpaper-owned render window found under WorkerW/Progman\, then
- \FAILED Current wallpaper selection unavailable; replay not started\.

On a local wallpaper there is no Engine frame to freeze, and no selection to replay, so the helper stops before it sends the switch.

Repair:
1. The helper chooses its continuity plan from two facts: is there an exact live frame, and is there a current Engine selection?
   - Exact frame: reveal from the live frame, as today.
   - No exact frame but a selection: the replay fallback, as today.
   - Neither (a still Windows wallpaper): a plain switch. It cancels the pending reveal, sends `openWallpaper`, waits for Engine's command to finish, and logs `continuity=plain_switch`. Awl's palette wipe still recolours the border.
2. In picker mode the panel is one third of the screen height. The floor is 180 DIP, and it never exceeds today's maximum. Cards, pitch and lift scale down uniformly (factor at most 1) so the middle card, its title and the hint line fit. Card layout uses the final panel rectangle; the opening animation only reveals it.

Gates (all must PASS):
1. Plan unit test: exact → Reveal; no exact with a selection → Replay; neither → PlainSwitch.
2. Height:
   - picker height is h/3 at h = 720, 1080 and 2160; it is 180 at h = 300 and 480, and never above the search maximum;
   - at every tested height and scale 1 to 2, the lifted middle card's top and its title's bottom stay inside the panel;
   - at the old 440 DIP height the layout factor is 1 (existing carousel tests unchanged).
3. Existing picker, library and controller tests pass unchanged, except where a test asserts the old full height.
4. Unchanged gates:
   - workspace tests and fmt;
   - app-search native 2/2, with picker frames re-exported and reviewed;
   - identity CPU 8/8 and GPU 8/8;
   - a fresh release.

Owner-run: local to Engine on the real desktop.

### Repair result: 2026-12-02

1. Plan: `continuity_plan_falls_back_to_a_plain_switch_from_a_still_wallpaper` passes.
   - With no exact frame and no Engine selection, the helper cancels the pending reveal, sends `openWallpaper`, waits up to 10 s for Engine's command, and logs `continuity=plain_switch`.
   - The reveal and replay paths are unchanged.
2. Height: `cards_fit_the_one_third_panel_at_every_height` passes.
   - The picker height is h/3 at 720 and 1080 DIP, and 180 at 300 and 480.
   - At every height and scale 1 to 2, the lifted card keeps 26 DIP clear of the panel top (the section's drawn edge sits about 20 below its rectangle). Its title stays above the hint, and the add sheet fits vertically.
   - The layout factor is 1 at the old 440 height.
   - **Gate defect, reported to the owner:** the frozen gate asked for h/3 at 2160 DIP, but the same gate says "never above search's maximum" (440). The border field also rejects section depths over 512, so 720 cannot be drawn. The test checks the 440 cap at 2160 instead. This only affects a screen taller than 1320 DIP (for example 4K at 100% scaling). There the panel is 440 DIP, about one fifth of the height, not a third.
3. Changes beyond the gate text, made after reviewing the frames:
   - The top pad is now 30 DIP: the first frame showed the lifted card touching the border.
   - The add sheet is now a single 136 DIP row: the file button and the link field sit side by side. The old 216 DIP sheet overflowed the one-third panel.
   - Both frames were re-exported and reviewed by eye.
4. Unchanged gates:
   - Workspace 280 passed, 0 failed, 102 ignored; fmt is clean.
   - App-search native 2/2 (each run alone; 18 exports; stable ids; 0 rebuilds; idle delta 0).
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Fix attempts used on the targeted bug: 1 (the plain-switch fallback). It is not tested on the real desktop; local → Engine is owner-run.

Release: target/picker-repair-release/release/Awl-Rust-Dev.exe, SHA-256 AF1041809DE193E9CF819D87C0AA65EFE9DBE14931FDC9C610E74B16A7A27E8D.

## Owner request 2026-12-02 — add on both sides, custom names, switch on selection; gates frozen before code

Owner: "works now".
- Put the add option on both sides once enough wallpapers fill the screen.
- Wallpapers can be given custom names.
- A wallpaper switches automatically when it lands in the selected (middle) slot, with no Enter or click needed, so cycling swaps it each time.

Design:
- Both-side add: when the row (wallpapers + one "+") at its fitted pitch is wider than the panel, a second "+" card is placed first. The cards are then [+, wallpapers…, +]; otherwise [wallpapers…, +]. When the leading "+" appears or disappears, the selection shifts by one, so the same wallpaper stays selected.
- Switch on selection: when the row has settled (not dragging, position eased onto the selection) on a wallpaper that is not the last one applied, it is applied once. The 0.22 s settle ease is the debounce, so fast arrow presses, wheel notches or a drag apply only where the row comes to rest. There are no timers and no idle work. Opening the picker selects the last applied wallpaper and does not re-apply it. Search stays open after applying. A failed apply (for example, not subscribed) shows its error and is not retried until the selection changes.
- Apply queue: the desktop backend runs one apply at a time on a worker thread. A newer request replaces a waiting one (latest wins), so overlapping Engine switches never fight over the helper lock.
- Custom names: click the middle card's name, or press F2, to edit it inline. Enter saves, Esc cancels, and an empty name restores the default. Names are stored with the list, up to 80 characters. The list also stores the last applied wallpaper. Old list files without these fields still load.

Gates (all must PASS):
1. Core:
   - Both-side add: off with few wallpapers, on when the row exceeds the panel. With it on, index 0 and the last index are both Add and wallpapers map to their own entries. Toggling it keeps the same wallpaper selected. Covers scale 1 to 2.
   - Settled: None while easing or dragging, and on a "+" card. Some(entry) once the row comes to rest on a wallpaper, including after a drag release and after several quick arrow presses. Only the final resting wallpaper is reported.
   - Clicking the middle card's name returns Rename(entry). Clicking the name of a "+" card does not rename.
   - All existing picker tests pass.
2. Library:
   - Names and the last applied wallpaper round-trip.
   - A list file without them still loads.
   - Rename saves, an empty name clears it, a name longer than 80 characters is cut to 80, and a failed save keeps the old name.
   - The title uses the custom name.
3. Apply queue (unit test with a blocking fake runner): while one job runs, three more submitted leave only the last one waiting. Jobs run one at a time, in order.
4. Controller (recording backend):
   - Opening selects the last applied wallpaper and makes no backend call.
   - Arrow → then settling makes exactly one call, for the new wallpaper. Three quick arrows then settling make exactly one call, for the final one. Landing on "+" makes no call.
   - Search stays open after applying.
   - Not subscribed: an error and no call, and settling again on the same wallpaper does not retry.
   - Rename: F2, typing and Enter save the name. Esc cancels.
5. Native preview: export the both-sides row and a rename frame, and review them by eye. Stable ids, 0 rebuilds and an idle delta of 0 are unchanged.
6. Unchanged gates:
   - workspace tests and fmt;
   - app-search native 2/2;
   - identity CPU 8/8 and GPU 8/8;
   - a fresh release.

Owner-run: the feel of switching while cycling, and Engine/local switching under fast cycling.

### Result: add on both sides, custom names, switch on selection — 2026-12-02

1. Core: PASS.
   - `both_side_add_appears_when_the_row_is_wider_than_the_panel` covers scales 1 to 2. Off at 0 and 3 wallpapers; it switches on exactly where the row stops fitting. Index 0 and the last index are Add, and wallpapers map to their own entries. Toggling it (also mid-ease) keeps the same wallpaper selected.
   - `settled_reports_only_where_the_row_comes_to_rest`: None while easing or dragging and on "+". After three quick arrows only the final wallpaper is reported; after a drag release, the nearest one.
   - `clicking_the_middle_name_or_f2_renames_wallpapers_only`: Rename(entry), shifted correctly with a leading "+"; the "+" card's name line does nothing.
   - The existing picker tests pass (11/11 in the module).
2. Library: PASS. `names_and_current_round_trip_and_old_lists_still_load` (a duplicate row drops its name and `current` follows it) and `rename_saves_clears_cuts_and_keeps_the_old_name_on_failure`.
3. Apply queue: PASS. `queue_runs_one_job_at_a_time_and_the_latest_waiting_job_wins` (blocking fake runner: jobs 2, 3 and 4 submitted while 1 runs leave only 4 waiting; the run order is 1, 4, 5).
4. Controller: PASS. `wallpapers_switch_when_the_row_settles_and_names_can_be_edited`, with a recording backend:
   - Opening selects the last applied wallpaper with no call.
   - One arrow makes one call, and none before the row settles. Three quick arrows make one call, for the final wallpaper. "+" makes no call.
   - Search stays open.
   - Not subscribed shows the error with no call and no retry.
   - F2, typing and Enter save the name. Esc cancels. Renaming never applies.
   - Reopening starts on the last applied wallpaper.
   - The older controller test now asserts that search stays open after applying.
5. Native preview: PASS.
   - Exports picker-both and picker-rename, 20 synthetic exports in total. Stable ids; 0 rebuilds; 0 empty commits; idle presents and commits delta 0.
   - Both frames were reviewed by eye: the leading "+" sits at the left end, and the inline name field sits under the middle card. Generated gradients only.
6. Unchanged gates: PASS.
   - Workspace 287 passed, 0 failed, 102 ignored; fmt is clean.
   - App-search native 2/2 (each run alone).
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Not tested (owner-run): real switching while cycling fast (Engine and local), and how switching on settle feels. The queue runs Engine switches one at a time, waiting for each helper to exit; a local set waits for Engine's closeWallpaper. When Engine is not running, openWallpaper is started directly without the queue, as before.

Release: target/picker-auto-release/release/Awl-Rust-Dev.exe, SHA-256 BE1AE9039BB2CB2869D28F553F46ABC979D561F40AC41DE04110C3AE6FB13F08.

## Bug 2026-12-02: the picker closes after switching to a local wallpaper; gates frozen before code

Owner: "the wallpaper selection screen closes when i swap into a local wallpaper. instead of staying open".

Diagnosis (from code, not observed on the desktop):
- Search closes on any settled keyboard-focus loss.
- A local switch runs Wallpaper Engine's `closeWallpaper` and then the shell's wallpaper call. Either can move the foreground to the desktop (Progman/WorkerW), to no window, or to a Wallpaper Engine window.
- Engine → Engine switches do not take this path.

Fix (one attempt, two parts):
- (a) While the picker is open, a focus loss to the desktop, to no window, or to Wallpaper Engine does not close search. Search takes the keyboard back. A loss to any other window still closes it, as before. A click outside search still closes it through the existing pointer check.
- (b) The apply worker locks foreground changes (LockSetForegroundWindow) while a local switch runs, then unlocks.

Gates (all must PASS):
1. Reproduction (written first, fails before the fix): with the picker open, focus lost to the desktop or to Engine keeps search open. Focus lost to another app closes it. Without the picker, every focus loss closes it, as before.
2. The foreground classification is a pure function, tested on class names and executable paths:
   - Progman or WorkerW → desktop;
   - wallpaper32.exe or wallpaper64.exe in any folder, any case → Engine;
   - anything else → other;
   - no window → desktop.
3. Unchanged gates:
   - workspace tests and fmt;
   - app-search native 2/2;
   - identity CPU 8/8 and GPU 8/8;
   - a fresh release.

Owner-run: switch to a local wallpaper; the picker stays open and keeps keyboard focus (← → still work).

### Bug result: 2026-12-02

1. Reproduction `picker_stays_open_when_its_own_switch_moves_focus_to_the_desktop_or_engine` failed before the fix ("Desktop keeps the picker open") and passes after it.
2. `foreground_classifies_desktop_engine_and_other` passes.
3. Unchanged gates:
   - Workspace 289 passed, 0 failed, 102 ignored; fmt is clean.
   - App-search native 2/2: 20 and 6 exports; stable ids; 0 rebuilds; idle delta 0.
   - Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Fix attempts used: 1, both parts (a) and (b). It is not tested on the real desktop: the cause is inferred from the code, and the local switch is owner-run.

Release: target/picker-focus-release/release/Awl-Rust-Dev.exe, SHA-256 8ACA4B98F87F835A6ED6242A7094985FDA68DE8B0A9735F53057012E1F1D1DEF.
