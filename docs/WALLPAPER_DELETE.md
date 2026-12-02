# Wallpaper picker: Delete key, and a frosted plate for the selected card — 2026-12-02

Owner request:
- "give me the ability to delete wallpapers … when you select them, can hit the delete key, delete it, and then … select the … wallpaper … on the right of that one. [If there's] no [one] on the right, select one of the left."
- "give the wallpaper selection, the one you are currently … selected, … not really outline. Its own … little hover effect."

## Design

Delete:
- In the picker (not while renaming or adding), the Delete key on the middle card removes that wallpaper from Awl's wallpaper list (`wallpapers.json`). Image files, Wallpaper Engine projects and Workshop items on disk are never touched or deleted. The "+" card ignores Delete.
- Selection afterwards: the wallpaper that was on the right of it; if there is none, the one on the left; if the list is now empty, the "+" card. The row eases there, and the usual "switch on selection" applies the newly selected wallpaper once it settles.
- Bookkeeping: the remembered current wallpaper and each monitor's applied entry shift down past the removed index. If one of them was the removed entry, it is cleared.
- A failed save keeps the list unchanged and shows "Couldn't save the wallpaper list". A list that failed to load refuses deletion, as rename and add already do.
- The picker hint gains "Delete removes".

Selected-card effect:
- The thin white outline on the middle card is replaced by the frosted-glass hover (`Renderer::glass`), drawn as a plate 8 DIP larger than the card behind it, at strength = the card's emphasis. It fades in and out as the row moves.

## Acceptance gates (frozen before measuring)

W1. Library: `remove` deletes exactly that entry and its name, shifts `current`, saves, and restores the list if the save fails. Removing from a list that failed to load is refused. Files on disk are untouched; a fixture file still exists after removal.
W2. Picker: Delete on a wallpaper card reports that entry, and on a "+" card nothing.
  - After removal the selection is the right neighbour; the left neighbour when the last was removed; the "+" card when the list empties.
  - Checked with and without the leading "+".
W3. Controller (fake backend, temporary library file):
  - Delete removes the selected entry, selects as W2 says and adjusts `applied`.
  - The next settle applies the newly selected wallpaper through the fake backend, exactly once.
  - Delete while renaming edits the name instead (does not delete).
W4. Native preview: the picker with the selected card's frosted plate, reviewed by eye; synthetic thumbnails only.
W5. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU identical to the accepted spring release; a fresh release.

Owner-run: delete a wallpaper from the middle, from the right end and the last one left; the right (or left) neighbour is selected and applied.

## Result — 2026-12-03

All gates pass.
- W1: `remove_deletes_the_entry_shifts_current_and_never_touches_files`.
- W2: `delete_key_reports_the_entry_and_selection_goes_right_then_left_then_plus`, with and without the leading "+".
- W3: `delete_removes_the_middle_wallpaper_and_applies_its_neighbour`, fake backend and temporary list. The right neighbour is applied once; then the left neighbour; then the "+" card makes no call. The image file stays on disk. Delete while renaming removes nothing.
- W4: picker preview (`search-polish-review/picker`) reviewed by eye: the middle card sits on a frosted plate instead of the old outline, and the hint ends with "Delete removes".
- W5: workspace 321 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases.

Release: target/wallpaper-delete-release/release/Awl-Rust-Dev.exe, SHA-256 1E553368556981CD8A1FA23A14521376074B39181B0598F7C67301ECAA4AD3A0.
