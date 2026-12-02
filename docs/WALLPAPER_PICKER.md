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
