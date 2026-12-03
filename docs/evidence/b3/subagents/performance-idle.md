# B3 independent performance-idle role

2026-11-04. **OPEN — no B3 runtime measurement yet.** Frozen `docs/B3_ACCEPTANCE.md` read before review. This role changes tests/reports only. No ETW run; definitive elevated 300-second marked-idle capture remains owner B4 work.

Initial source review found blocking `GetMessageW`, event-driven tracker wakeups and no app-side timer/sleep motion loop in the inspected baseline. This is a source observation, not a B3 zero-wake/present trace. Section pacing and labels were still being implemented during this review; a final source pass and actual settled counters are required.

Root was warned that original strip chains have fixed dimensions while `Renderer::redraw` zips them with the current frame strips. Section push changes depths; nominal-depth surfaces must remain stable, or chains must be recreated safely when dimensions change. Do not present old-size chains against moved/shrunk band metadata.

Measure before claiming completion:

- Section depth/target, elapsed dt and presentation timestamps for push/recovery. Record default 90% settling time and exact-target snap; report actual intervals rather than claiming 60/120/144-Hz execution from the analytic easing equation.
- Contour, native-region build/install and total update costs, including label-clipping contours. The old B2 contour medians already exceeded a refresh interval; do not silently treat pure math tests as a runtime refresh-rate PASS.
- Nominal surface buffer bytes, shared 2x scratch bytes, actual working/private memory and CPU over a quiet settled sample, unchanged presents/commits, zero pacing requests after snap.
- No target PASS is inherited from B2. Its 44.52 MiB working set / 19.54 MiB private are historical measured results, not this candidate's usage. The proposed 64 MiB core-shell target remains a proposal.

No new oracle, certification code, memory sampler, or desktop capture was introduced by this role.

## Integration source and invariant follow-up

`message_loop_motion` blocks in GetMessageW when inactive. DwmFlush and PeekMessageW pumping occur only after update reports a finite active transition; there is no timer or sleep. Main returns false with no hook events/loss/motion, resizes depth by elapsed time, snaps using the core helper, and returns active only if a depth differs from target. This supports zero pacing after settle at source level, but does not substitute for observed counters.

`cargo test -p awl-core --test b3_integration_audit`: 3 passed, 0 failed, 0 ignored. Stable nominal depths produce identical strip rectangles and buffer bytes at active depths 60,30,1,0,60. This resolves the source concern about mismatched chain/band sizes during push. Negative-origin label bounds and every contour vertex translate exactly; nonfinite/negative/excess-nominal active depths fail closed. Actual contour/runtime costs and present-interval statistics remain OPEN.

Default continuous-time 90% settling from the stated formula is ln(.1)/(60 ln(.75)) = 133.398713 ms; at discrete 60-Hz updates the threshold is first crossed on frame9 (150 ms). Approximate earlier 139-ms prose must not replace measured evidence.

## Root live result: FAIL

Restore total work790541/861690/745240us per update, contour715336/794750/677517us; owner confirms full seconds of lag. B3 timing gate fails; stopped product work under owner rule. No ETW/idle or memory target PASS.

## Owner-authorized optimization closeout

Instrumentation was captured before changes, then the frozen(a)-(e) sequence ran. The final1600x900 live set failed the unchanged gate:16 combined updates median10.320ms/p99696.040ms; four restore updates median492.721ms/p99696.040ms. Restore elapsed steps were225.948/534.681/515.444ms, so about150ms/~9updates/no-misses also fails. Two B2 retreat observations cost70.291/94.645ms, dominated by exact region builds45.256/69.113ms. CPU optimization stopped as required.

Scoped worker threads terminate with each contour build; settled source still blocks in GetMessage. This is source lifecycle evidence, not the owner-deferred300s ETW trace. Performance verdict: **FAIL active gate; idle trace OPEN/deferred to B4**. Full record: [B3_PERFORMANCE.md](../../../B3_PERFORMANCE.md).
