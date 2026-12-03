# 0.3.0: slower bell-curve Performance animation, and Config sliders — 2026-12-03

Owner request:
- "slow down the animation in the performance tab. also use a curve for speed. bell curve"
- Config options: "frost strengths for the glass effect … how transparent it ends up … the control for the slider"; "elements contrast … a multiplier to … increase the contrast between objects in the border from the border … the pills … the sidebar"; "an animation time … speed control"; "Springiness, control for how springy things end up being."

## Design

Bell-curve motion (core `ui_motion`):
- A third `Ease` curve, `Ease::bell`. Its speed over time is a bell (a Gaussian, σ = 0.17 of the duration, centred at the middle), so the position is the normalised error function. It starts slowly, is fastest in the middle and settles gently. It never overshoots and is exactly 0 at the start and 1 at the end.
- The Performance values (CPU and GPU bars, storage and memory gauges, battery fill, graph growth) use `Ease::bell` with `FILL_SECONDS` raised from 0.9 to 1.6 s. The battery wave still shows only while the fill moves.

Config view (`>config`), now six rows under the title:
1. Hide Awl from recordings: the switch, unchanged.
2. Frost: how solid the frosted glass is, from 20% (most see-through) to 100% (solid colour), step 5%. It sets the border tint opacity; sections keep their configured offset above it (config default: border 60%, sections 80%, so sections = min(100%, frost + 20%)). The default is the config file's value.
3. Element contrast: a multiplier, 0.5× to 2.0× (step 0.1×, default 1.0×), on how far pills, cards, the sidebar's status pill, tiles and highlights stand apart from the border colour. It scales the shade offset of frosted element fills and the opacity of translucent element fills (`ui_color` alpha below 1, capped at 1). Text and the border itself do not change.
4. Animation speed: a multiplier, 0.5× to 2.0× (step 0.1×, default 1.0×), on every eased UI motion: sections, menus, hovers, rows and Performance values. 2.0× is twice as fast.
5. Springiness: 0% to 100% (step 5%, default 100% = today's bounce). It blends the spring curve with a plain ease-out: 0% means no overshoot. The maximum stays today's spring (peak ≈ 1.087), inside the sections' 10% overshoot room, so it can never exceed the geometry's limit.

Input in the Config view:
- Up and Down move a highlighted row (the frosted hover). Left and Right change the highlighted slider by one step. Enter or Space flips the switch row. Backspace goes back; Esc closes.
- Pointer: a press on a slider row sets the value from the pointer's position on the track, and dragging keeps setting it (also outside the panel) until release. A click on the switch row flips it, as before. Moving the pointer over a row highlights it.

Saving and applying:
- Values are saved in `settings.json` next to `hide_from_recordings` when a drag ends or a key changes them. Unset values use the defaults above. An out-of-range or non-number value makes the file unreadable, as today (defaults plus the visible error).
- Changes apply live on every monitor: the border and sections redraw with the new frost, elements with the new contrast, and the next motions use the new speed and springiness. Nothing animates because of the change itself.
- At the defaults, every frame is identical to 0.2.0, so the identity matrix applies unchanged.

## Acceptance gates (frozen before measuring)

C1. Bell curve: f(0) = 0, f(1) = 1, and f is monotonic, never above 1. Its speed peaks in the middle third and is symmetric: f(0.5) = 0.5, f(t) + f(1 − t) = 1 within 1e-4.
  - An `Ease::bell` from 0 to 1 settles exactly at its duration and is then inactive.
  - The existing spring and cubic curves are unchanged at springiness 100% and speed 1.0×.
C2. Performance uses the bell curve at 1.6 s:
  - the 0.2.0 fill gates hold with the new duration (start at 0, reach the reading, exact at the end, text follows, the battery waves while moving, idle at rest);
  - nothing ever exceeds the reading.
C3. Settings values (pure):
  - each slider's range, step, default, text ("60%", "1.0×", "100%") and fraction↔value mapping round-trips at the ends and middle;
  - the step clamps at both ends;
  - the frost→section mapping matches the design;
  - the springiness blend is 0 overshoot at 0%, today's curve at 100%, and peak ≤ 1 + `OVERSHOOT_ROOM` for every step;
  - the speed multiplier scales `dt` exactly.
C4. settings.json: the new values round-trip. Missing ones give the defaults. Out-of-range or non-number ones are an error, and the file is left untouched.
C5. Config view (core, scales 1, 1.25, 1.5 and 2):
  - six rows, all inside the section and above the input, none overlapping;
  - each slider's track and value text inside its row;
  - the section height fits `max_height`.
C6. Controller (fake, no device changes):
  - Up and Down move the highlight and clamp; Left and Right step only slider rows;
  - Enter and Space flip the switch only on the switch row;
  - press-drag-release on a track sets the value from the pointer, saves once at release and reports one appearance change per release;
  - a drag that leaves the panel keeps tracking;
  - Backspace and Esc as before.
C7. Native preview: the Config view with the six rows (one highlighted) and frames at frost 20% and 100% and contrast 2.0×, reviewed by eye; synthetic content only. Also the existing Config switch preview.
C8. Unchanged gates: workspace tests and fmt; app-search native 2/2; drawer native with idle; identity CPU 8/8 and GPU identical to `evidence/baselines/spring-gpu` (defaults); release 0.3.0 per VERSIONING.md.

Owner-run:
1. Move each slider and watch the border, pills and motion change live.
2. Restart Awl: the values are kept.
3. Open the Performance panel: the values rise slowly, speeding up then easing in.

## Result — 2026-12-03

All gates pass.
- C1: `ui_motion::curve_tests::bell_curve_is_symmetric_monotonic_and_exact_at_the_ends`. Exact ends, symmetric, monotonic, speed peaks mid-way; an `Ease::bell` settles in 1.6 s.
- C2: the Performance fill tests pass at 1.6 s with the bell curve, and no value passes its reading.
  - The old "reaches its reading by 0.6 s" check belonged to the spring overshoot. It is replaced by "reaches it by the end, never past it", as this design requires.
- C3: `appearance::tests::sliders_map_step_clamp_and_format` and `curve_tests::springiness_blends_and_speed_scales`. Every springiness step peaks ≤ 1 + `OVERSHOOT_ROOM`; 100% is exactly the old spring; speed scales `dt` exactly.
- C4: `settings::appearance_tests::appearance_values_round_trip_and_bad_values_are_errors`.
- C5: `config_rows_tests::config_view_six_rows_fit_without_overlap` at 4 scales.
- C6: `appearance_controller_tests::config_sliders_focus_step_and_drag`.
- C7: exports `config-on` (Element contrast highlighted), `config-frost-20`, `config-frost-100` and `config-contrast-2`, reviewed by eye: six rows, the frosted highlight, a see-through border at 20%, and stronger cards and rails at 2.0×. Synthetic content only.
- C8: workspace 333 passed, 0 failed, 113 ignored; fmt clean; app-search native 2/2; drawer native (116 cases, idle 0/0); Performance repaint and preview native tests pass. Identity CPU 8/8; GPU byte-identical to `evidence/baselines/spring-gpu` in 8/8 cases, so the defaults change nothing.

Implementation notes:
- Element contrast scales translucent element fills whose opacity is below 0.35 (cards, pills, rails, highlights), not every opacity below 1. Muted text also uses partial opacity, and the design keeps text unchanged. Element shades below the text level move away from the border colour by the multiplier. At 1.0× nothing changes.
- Frost at the config's own value gives exactly the config's section tint (no float drift).
- A renderer rebuilt after GPU device loss keeps the live frost and contrast.
- Animation speed and springiness are process-wide settings read by every `Ease`. Tests never change them.

Not tested automatically: the live feel of each slider on the real desktop, and the values surviving a restart (the file round-trip is tested; the startup read is owner-run).

Release 0.3.0: releases/Awl-Rust-Dev-0.3.0.exe, SHA-256 C3C892E580835723F695AE8D0CE5A8EBE13947238AF179731910ECA5E07DD286.
