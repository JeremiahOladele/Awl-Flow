# Quick Browse entry and level-following slider icons — 2026-12-02

Owner request: "new command entry: Quick Browse. basically like a mini browser (do not implement yet)" and "the volume & brightness icons on the slider. have the icons match the current %".

## Design

Quick Browse:
- A new command, "Quick Browse", described as "A mini browser for quick look-ups", with the Segoe Fluent globe glyph (0xE774).
- It sits after Wallpaper and before Config, so Config stays last.
- Running it is a stub, like Calculator, Compressor and Converter: it is recorded and search stays open. No browser, WebView or network code is added (AGENTS.md forbids WebView; the real design needs the owner).

Slider icons (the knobs on the right-edge volume and brightness sliders):
- Volume speaker: 0% shows the speaker with a small cross (muted); 1–33% one wave; 34–66% two waves; 67–100% three waves.
- Brightness sun: a ring with 8 rays whose length grows with the level, from no rays at 0% to full rays at 100%. The length changes continuously while dragging.
- Unknown values keep today's slash mark. While a knob is held it still shows the number, as today.
- The tiers and ray length are pure functions in `awl_core::quick_controls`, used by the renderer.

## Acceptance gates (frozen before measuring)

1. Core commands: six commands in the order Calculator, Compressor, Converter, Wallpaper, Quick Browse, Config. An empty `>` filter lists them in that order. "quick" and "browse" rank Quick Browse first. Every command has a name, description and glyph. Existing ranking expectations are updated only where Quick Browse's name now matches, or where Config's index moved from 4 to 5.
2. Controller: running Quick Browse records it, keeps search open, and shows no error. Config still opens the Config view.
3. Volume tiers: 0 → 0 waves (muted), 1 and 33 → 1, 34 and 66 → 2, 67 and 100 → 3; None → the unknown mark.
4. Sun rays: ray length is 0 at 0%, increases strictly with the level, and is the full length at 100%.
5. Native synthetic preview: slider exports at 0, 20, 50 and 90% for both lanes, plus the `>` list with six rows. All reviewed by eye; generated content only. No real volume or brightness is changed.
6. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8; a fresh release.

Owner-run: drag both sliders through their range and check that the icons follow the level.

## Result: 2026-12-02

All gates pass.
1. Core commands: pass. The ranking expectations changed only as gate 1 allows: Config's index moved from 4 to 5 (`conf`, `con`, `CON`), and " c" now also matches Quick Browse ([0, 1, 5, 2, 4]).
2. Controller: pass (`command_mode_replaces_apps_and_runs_stub_commands`, `config_view_toggles_recording_once_per_input_and_leaves_cleanly`).
3–4. Pass (`knob_icons_follow_the_level`).
5. Preview: `quick_controls_level_icon_exports` at 0, 20, 50 and 90%, plus the six-row `>` list, reviewed by eye. Generated content only; nothing committed.
6. Workspace: 302 passed, 0 failed, 110 ignored; fmt clean. App-search native 2/2. Identity CPU 8/8, GPU 8/8, pre-blur CPU 8/8.

Not tested automatically: dragging the real sliders. That is owner-run.

Release: target/quick-browse-release/release/Awl-Rust-Dev.exe, SHA-256 06F7B41069AB6C361C606A2733FA7C9C4337E25D0EB64A6A415E49237E4AFC7B.
