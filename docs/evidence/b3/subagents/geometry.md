# B3 geometry role

Date: 2026-11-04. Verdict: **PASS for the bounded scalar/core tests below**. Live input, animated window tracking, text clipping and native frame performance belong to their separate roles. This report does not mark B3 DONE.

Read docs/B3_ACCEPTANCE.md before generating fixtures or running tests. No product source was edited by this role. No threshold changed and no alternate coverage/certification oracle was introduced.

Existing tools/reference-renderer.js now exposes two additive adapter methods: configureSections populates the original script's existing secs and win objects, and sectionDepths calls its own pushDepth. Existing tools/gen-golden.js --b3 executes the original frame/fld/pushDepth using the pinned HTML SHA-256 907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24. The original formulas and B1 generation path remain intact. Numeric fixtures contain no labels/screenshots/personal data.

Evidence: geometry/goldens.json and geometry/test-results.txt. Reproduce with the bundled Node runtime `tools/gen-golden.js --b3`, followed by `cargo test -p awl-core --test b3_geometry -- --nocapture`.

- 11 original-script configurations, 44,550 scalar samples, maximum absolute error 2.842170943040401e-14 at the predeclared unchanged 1e-9 tolerance. All four edges attached/pushed, three sample sections together, and overlapping sections in forward/reversed order. This parity pass exercises the original single-window formula; multiple-window push minimum is checked separately rather than claiming that the single-window script implements it.
- Seven Rust tests PASS: original-script parity and push targets; minimum multiple-window clearance/order/removal/recovery on all four edges; inclusive margin intersection and no push outside it; equal elapsed 60/120/144-Hz easing; exact snap and unchanged idle depth; field continuity around attached sections/no distant border thickening; removal restores original field bit-for-bit; cached contours match fresh contours after push and removal, with zero tiles rebuilt for identical state.
- Initial test compilation failed on four missing leading zeroes in this role's Rust float literals. Those test-only typos were corrected before the recorded seven-test run; no product change or tolerance change was needed.

Motion arithmetic: default continuous 90% settling is `ln(0.1)/ln(0.75)/60 = 133.39871299418488 ms`. The historical approximate 139 ms is not the exact formula. At discrete 60-Hz frames the first sample beyond 90% is frame 9, 150 ms. A depth-150-to-zero transition reaches the exact .3-DIP snap criterion at frame 23 (383.333 ms) under the implemented pre-step snap rule. This distinction is reported, not retuned. Runtime must use actual elapsed time, stop pacing at exact target and separately measure real presentation; these unit tests do not certify refresh-rate performance.

Remaining scope: no independent live push-back/tracking or label-clipping claim here. No detached or drag state is implemented by this geometry test pass because B4 remains unauthorized. The geometry API takes attached sections only; exemption for future detached/dragged states must be handled when those states exist.
