# Dock sections, spacing and hover

Owner scope (2026-11-21): slightly wider section pills around unchanged-size
icons; animated hover/selection and accordion switching; Media (video),
Music (note), Games (controller), Social (chat). Hide empty categories and
populate only from running-window identities. Keep Awl colors and auto-hide.

Frozen before measurement: one selected section at most; former selection
collapses while the new selection expands, with following sections moving
continuously. Finite interruptible 200 ms geometry/selection and 120 ms hover.
Icons stay 23 DIP; inner pills 29 DIP where the rail has room. Home contains
all running entries; category views reference the same activation slots.
Unknown apps remain in Home. Recognition is an offline curated heuristic,
not inspection of titles/content, browser tabs or installed-app scanning.
No new crates/features, polling, rendered HWND or scene lifetime changes.

Gates: classification, exclusive selection, empty-category handling, slot
mapping, paging, animated hit/paint agreement, hover/reversal/settle tests;
workspace checks; native synthetic category switching with no strip rebuilds
or empty-content commits; marked 10-second idle counters; 20 existing native
renderer recovery trials; eight retained legacy images byte-identical;
format and release build. Physical hover/click/edge interaction and real-app
classification are owner checks; sandbox fixture results do not close D1.

## Behavior and limits

Home always contains the complete running-window list, including minimized
apps. Media/Music/Games/Social are filtered views of those same entries;
clicking one closes the previous section, with both heights and following
headers easing together. Empty categories shrink away, new populated ones
ease into the stack. The selected category clears if its last app closes.
Rapid switching retargets current visible geometry without jumping.

The outer container is 35 DIP wide and its inner capsules 29 DIP. App icons
remain 23 DIP, with 3 DIP of side padding. Home, video, note, controller and
chat glyphs are vector drawings. Header/app/power hover uses neutral Awl
shades; selection crossfades rather than copying the reference colors.
Paint and hit testing use the same animated rectangles and clipped rows.
Paging preserves global activation indices through filtered categories.
Very short displays that cannot fit all category headers fall back to Home
with all entries accessible; normal desktop heights show all populated tabs.

`crates/core/src/app_categories.tsv` has 200 exact executable/package-name
identity entries (including aliases). Existing D1 background icon/identity
completion supplies its input; category matching runs locally. Common Steam,
Epic, GOG and Riot game directories supplement the catalog. Known exe hints
take precedence over a game-folder hint. The catalog is intentionally
best-effort: generic browsers, Java processes and unknown executables remain
in Home; browser tabs and window contents are never inspected or logged.
Classification updates when the async identity resolves. This does not
prove D1's still-open hosted/minimized packaged-window live cases.

Hover uses native TrackMouseEvent leave notifications and hardware-origin
mouse moves. It does not consume desktop input or poll cursor positions.
Capture still drives actual dragging. Capture release preserves hover under
a stationary pointer; leaving the window fades it out. A routing regression
test guards release/cancel handling separately from hover/leave messages.

## Evidence

- 107 workspace tests passed: `target/categories-workspace.log`.
- Final affected app and pointer-routing tests passed:
  `target/categories-app-final.log`, `target/categories-pointer-final.log`.
- Native five-section fixture passed 84 switching/hover/removal updates,
  unchanged surfaces, zero strip rebuilds and zero empty-content commits:
  `target/categories-native.log`.
- Marked 10-second native idle: presents 340->340, commits 85->85.
- Existing Home fixture:20/20 injected renderer loss/fallback/recovery
  trials; its 10-second idle presents 52->52, commits 13->13:
  `target/categories-recovery.log`. This is not a whole-shell leak test.
- Synthetic `target/category-fixtures/review.png` was inspected for appearance
  and privacy. It contains only generated icon pixels and vector glyphs.
- All eight retained legacy images are byte-identical on the separate release:
  `target/categories-legacy-eight/receipt.json`.
- Offline separate release build and final format check passed. The standard
  executable remains the owner's running older copy; use the path below.

## Owner run

The currently running standard release executable could not be overwritten
(Windows error 5, file in use). It was not terminated. A separate release
build retains the same dev executable identity under `target/categories-build`.
Close the previous Rust shell with Ctrl+Alt+Shift+Q, then run from the repo:

```powershell
.\target\categories-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/categories-owner.log
```

Open recognizable test apps (for example VLC, Spotify, Discord and a game
or game launcher). Check that only populated categories appear, the right
icons activate the right running windows, selection switches smoothly and
hover fades in/out. Close the last app in a category to check disappearance.
Check minimized apps, rapid switching, paging and covered-edge reveal.
Physical input and live classification/full-shell idle remain owner-run;
the sandbox's known QuitHotkey access denial prevents live-shell acceptance.
Real power operations were not exercised. No Git commands were run.

## Files changed

- `apps/awl/src/main.rs`
- `apps/awl/src/dock.rs`
- `crates/core/src/lib.rs`
- `crates/core/src/home_dock.rs`
- `crates/core/src/ui_motion.rs`
- `crates/core/src/app_categories.rs`
- `crates/core/src/app_categories.tsv`
- `crates/core/tests/dock_sections.rs`
- `crates/platform/src/pointer.rs`
- `crates/platform/tests/dock_sections.rs`
- `crates/render/src/home.rs`
- `docs/PROGRESS.md`
- `docs/DECISIONS.md`
- `docs/DOCK_CATEGORIES_REPORT.md`

Suggested commit: `Add animated running-app categories and padded dock pills`.
Generated artifacts stay under target; retained evidence images are unchanged.
