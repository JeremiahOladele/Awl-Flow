# Frosted hover everywhere, and an Update command stub — 2026-12-02

Owner request:
- "Give the hover effect … when you're hovering over apps and stuff. Also the transparent frosted glass look, but at a higher opacity, so it's not nearly as transparent as the rest of the menu."
- "add another control to … that command menu, an update command to be used to update all whenever … release new updates … Just leave it on use for now."

Owner answer to "Where?": "Everywhere".

## Design

Frosted hover (`Renderer::glass`, one helper used by every hover):
- Fill: the theme hover colour mixed 35% toward white, at alpha 0.55 × strength. This is more opaque than the panel's frost, so the hovered item reads as a lighter, denser pane of glass.
- Sheen: a vertical gradient on top, white at alpha 0.16 × strength at the top fading to 0.02 × strength at the bottom.
- Rim: a 1 px (× scale) light inner stroke, white at alpha 0.22 × strength.
- Strength is each site's existing hover fade (0..1), so all hover timing and travel are unchanged. Nothing is drawn at strength 0.
- Sites:
  - app-search rows and commands (the hovered or selected row);
  - the dock's travelling hover marker, status pills and power buttons;
  - drawer tiles, Settings links, the gear button and the notification-access button;
  - notification badges, delete buttons and the clear-all button.
- The wallpaper picker's "From a file" button is a fill, not a hover, and stays as it is.
- Rendering only: no geometry, input or motion changes. The section frost itself is unchanged.

Update command:
- New command "Update Awl", described as "Get the latest Awl release (coming soon)", with the Segoe Fluent "Sync" glyph (0xE895). It is listed after Config and before Quit Awl.
- It is a stub like Quick Browse: running it records the command, keeps search open and does nothing else. The real updater needs its own design (release source, download, verification, restart) and owner approval.

## Acceptance gates (frozen before measuring)

G1. Core commands: eight commands in the order Calculator, Compressor, Converter, Wallpaper, Quick Browse, Config, Update Awl, Quit Awl. "update" ranks Update Awl first and "quit" ranks Quit Awl first. The list shows 6 rows; one wheel step down shows Update Awl and Quit Awl. Expectations change only for Quit's index (6 → 7) and that scroll view.
G2. Controller: running Update Awl records it, keeps search open, shows no error and never requests a quit.
G3. Native previews, reviewed by eye (synthetic content only):
  - a hovered search row;
  - the dock hover marker on an app;
  - a hovered drawer tile and Settings link;
  - a hovered notification badge.
  Each shows the frosted hover: lighter than the panel, with a sheen and a rim.
G4. Unchanged gates: workspace tests and fmt; app-search native 2/2; the drawer native test with its idle check; identity CPU 8/8 and GPU identical to the accepted spring release (the identity frames have no hover); a fresh release.

## Result — 2026-12-02

All gates pass.
- G1: `command_mode_lists_filters_and_targets_commands` covers eight commands, "update" and "quit" ranking, 6 visible rows, and one wheel step showing Update Awl and Quit Awl. Only Quit's index and that scroll view changed, as frozen.
- G2: `command_mode_replaces_apps_and_runs_stub_commands` checks that Update Awl is a stub: search stays open, no error, no quit.
- G3: previews reviewed by eye, all showing the frosted hover (denser and lighter than the panel, with a sheen and a rim):
  - a search row (`search-polish-review/hover-12`);
  - the dock hover on an app (`hover-final-review/stretch-12`);
  - a drawer tile and a Settings link (drawer native `hover-tile`, `hover-link`);
  - a notification badge (`list-hover`).
  The drawer native test passes: 116 cases, 4 surfaces, 0 rebuilds, idle delta 0/0.
- G4: workspace 318 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases.

Release: target/glass-hover-release/release/Awl-Rust-Dev.exe, SHA-256 DBCC3DA428B89B0B10A096B78D981EAD23FDEA74C4013CFF08B02FB644B30E55.
