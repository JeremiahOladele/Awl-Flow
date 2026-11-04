# B3 independent adversarial role

2026-11-04. **PASS for five new parser-attack tests; OPEN for final integration and runtime claims.** Frozen `docs/B3_ACCEPTANCE.md` read before tests. Product source remains root-owned; this role writes tests/reports only.

`cargo test -p awl-config --test b3_adversarial` completed with 5 passed, 0 failed, 0 ignored:

- Explicit edge percentages resolve to the expected DIPs on all four edges, then pass the shipped field validator.
- Nonfinite/negative/excessive percentage, depth and radius values, reversed/zero ranges, bad edge/coordinate combinations, unknown fields, duplicate/oversized IDs, NUL/oversized labels and more than 32 sections fail closed.
- Perimeter 30–35% crosses a corner at 960×540 and is rejected without truncation; it is valid on a wider 2000×500 aspect ratio. Validation is per monitor, not a fake fixed-aspect result.
- 2,048 deterministic byte mutations plus every prefix truncation of a section TOML input did not panic the real parser; successful parse attempts also exercised section resolution.

The old incomplete-section rejection in `crates/config/tests/adversarial.rs` remains valid because that input lacks explicit coordinate-space/label and supplies unsupported content_id. No prior checks or product thresholds were removed.

Source risks sent to root: B2 influence cutoff can exclude windows intersecting deep sections; strip sizes must remain stable while depths move; label contour coordinates must match physical outer-origin coordinates on negative-origin monitors; large label contours must use bounded resource rejection. These are integration checks, not claims of reproduced runtime failure.

No comparator limits, pinned source hash or reference math changed by this role. No screenshots or personal data collected. No hidden test result was relabeled PASS. A first compile attempt caught an in-flight root edit with an out-of-scope union loop; root fixed it before the successful tests. Compilation is not checkpoint completion.

Final adversarial approval remains OPEN until renderer clipping, motion scheduling, shared input integration, report claims and all required evidence are available. Labels are explicitly owner-authorized B3 placeholders, not a violation of the earlier no-placeholder-content rule. B4 dragging/detaching and optional corner polish remain out of scope.

## Integration source follow-up

Additional independent core integration suite passed 3/3. It verifies stable nominal surface rectangles across pushed depth changes, exact translation of label clips on a negative-origin monitor and active-depth budget rejection. Main now expands candidate reach by nominal section depth/push/merge support, fixing the earlier edge-only concern.

Two concrete integration issues were sent to root and corrected in product source: (1) D2D layer geometricMask cast references were stored in ManuallyDrop and never released; current code releases immediately after PushLayer with no intervening fallible call; (2) a geometry-only redraw skip could retain stale label clips/bounds when section depth changed inside the existing border; current skip also compares frame.labels. The source fixes were inspected, not represented as memory-leak or GUI runtime measurements.

Active pacing is DwmFlush-scoped and idle waits in GetMessageW. No polling/timer fallback found in the new loop. B4 dragging/detaching are absent. B3 remains OPEN for live section input, actual clipping/readback evidence, window lifecycle push/recovery and performance measurements. No universal runtime PASS is inferred from these source/tests.

## Frozen-performance change review

The independent optimization review requires conservative transitive blend influence, no raw-rectangle substitute for shared contours, exact settle restoration and explicit disclosure of transparent motion interception. Root's bounded tests exercise those requirements, including forward/reverse section order and merge40/128/512. Distance skips disable on opaque discontinuities; scoped workers have no idle lifetime. The GPU program is a diagnostic-only dev example and its report explicitly withholds parity, visual, input and product PASS.

Threshold-gaming verdict: **PASS for the bounded change**. No comparator threshold, field equation, original-script source or failed CPU result changed. Checkpoint verdict remains OPEN because the frozen performance gate failed and the lifecycle/physical-motion-input cases remain unrun.
