# B2 closeout report

Date: 2026-11-04. **B2 DONE by owner acceptance with the limits below.** B3 is authorized subject to the owner’s referenced scope/process limits; their later message is being retrieved before implementation. No optional hairline polish is authorized.

## Owner disposition — 2026-11-04

B2 accepted DONE with the limits in B2_REPORT.md. The four cases below are classified **(b) comparator artifacts** by owner visual review: both reference and production retain the same sub-pixel corner hairline with roughly a one-pixel offset; near-empty-mask IoU is not meaningful for that judgment. The unwanted long straight rims are gone. Automated FAIL results, metrics and thresholds remain unchanged. This disposition is acceptance, not a numeric PASS.

Corner hairline counts use alpha > 0 and 8-connected components wholly within a 32×32 physical-pixel screen-corner square. They count the complete disconnected corner components, not every painted pixel in the image. The JSON also retains all other components (including intended borders and non-corner hairlines), bounding boxes and source hashes. Alpha is on the 0–255 scale.

| Case | Reference pixels / maximum alpha | Production pixels / maximum alpha |
|---|---:|---:|
| two-half-monitor-windows-96 | 188 / 219 | 197 / 243 |
| workarea-plus-taskbar-96 | 178 / 219 | 185 / 243 |
| taskbar-bottom-96 | 84 / 219 | 85 / 239 |
| workarea-normal-bounds-96 | 94 / 219 | 100 / 243 |

[Reproducible component accounting](evidence/b2/visual/hairline-audit.json). No new rendering or polish was performed. Maximized-corner visibility is optional owner follow-up, not a B2 gate.

Seven other numeric failures remain open and accepted as limits of B2: overlap-stable-order-120, overlap-reversed-creation-120, two-half-monitor-windows-120/144, workarea-plus-taskbar-120/144, and custom-margin-radius-96. The stored results contain six at 120/144 DPI plus custom-margin-radius-96; the latter is not silently reclassified as one of the four reviewed artifacts. Their existing crop links and failing metrics remain visible.


## Implemented and verified

- Event-driven shell/WinEvent subscriptions precede the one startup enumeration. Stable first-observed startup order, then creation-event order; lifecycle reuse protection, bounded queue, and reconciliation only after loss or Explorer restart. No idle polling, taskbar-setting changes or work-area reservation.
- Eligible real windows retreat the border; existing maximized/full-monitor exclusion and fullscreen render/input suppression remain. Native move, resize, maximize, restore, minimize, close and Explorer restart have recorded scenario evidence. Restart produced exactly one reconciliation, followed by working events.
- The owner-approved straight-edge guard removes the shared thin straight viewport rims while retaining the existing rounded bite, radius18, configurable margin/smoothing, overlap order and square maximized policy. It smoothly reduces only the screen-fillet coefficient over straight spans. **No ordinary-window rectangle cut or renderer change.** Custom corner masks and per-pixel transparency are not tracked.
- The renderer is byte-identical to committed `4b64b8c`'s manually tested2x strip raster. Experimental16x/A8/certification code is retired to `codex/b2-raster-experiments` at `e7dd9c1`; generated supersampling artifacts are retained under ignored target/b2-retired-experiments. No full136case converged run occurred.
- 47 enabled Rust tests and strict all-target Clippy PASS. Original scalar parity remains intact; separately labeled reference-plus-guard has6,237samples over21configurations at the unchanged1e-9tolerance. Six geometry and four adversarial guard tests cover normal/max/taskbar policy, all edges/corners, configured parameters, C1tapers, overlap ordering, builder order and cache invalidation.

Current guarded executable SHA-256: `317e92396954dcbb21237e8bdabf7717a2ec31acc71c300866e2e0a207310f2e` (frozen locally at target/b2-straight-guard/Awl-Rust-Dev.exe). Source/comparator provenance: [guard run identity](evidence/b2/visual/reference-plus-guard/identity.json).

## Visual results — failures remain visible

The original84case matrix remains **69PASS/15FAIL**. [All15 original zoomed reference/production comparisons](evidence/b2/visual/owner-review/README.md) retain every failing crop and metric. [Triage and independent image review](evidence/b2/visual/OWNER_TRIAGE.md) distinguish shared visible rims from sampling/raster differences. The large alpha128 mask/topology discrepancies did not by themselves establish an absent native line: both old images visibly contained rims. The guard corrects the unwanted straight spans, not the oracle.

The separate, explicitly labeled **reference PLUS guard** comparison uses the original8x8sampling and every unchanged product threshold/crop. **23cases:12PASS/11FAIL.** All8regression controls pass; four of the original15cases now pass and eleven remain numerically failed. [All15 guarded comparisons and every remaining failed metric](evidence/b2/visual/guard-owner-review/README.md) include old/new failing crop union and labeled previous-production/guard-production details. Original artifacts are not overwritten or relabeled.

The owner accepted exact-half127versus128 as a1/255known measurement limit. That does not waive the11remaining results. Their protected corner caps, sparse alpha differences and mask-sensitive metrics remain reviewable; no tolerance was relaxed. Two guarded96DPI cases still fail topology. No further exact-half, convergence or renderer work is being pursued.

| Original failing case | Original failed gate summary | Separate guard result | Review images |
| --- | --- | --- | --- |
| custom-margin-radius-96 | crop IoU min 0.994536 | FAIL | [Original](evidence/b2/visual/owner-review/custom-margin-radius-96.png) / [Guard](evidence/b2/visual/guard-owner-review/custom-margin-radius-96.png) |
| overlap-reversed-creation-120 | crop IoU min 0.977011 | FAIL | [Original](evidence/b2/visual/owner-review/overlap-reversed-creation-120.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-reversed-creation-120.png) |
| overlap-reversed-creation-144 | crop IoU min 0.925000 | PASS | [Original](evidence/b2/visual/owner-review/overlap-reversed-creation-144.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-reversed-creation-144.png) |
| overlap-reversed-creation-192 | crop IoU min 0.983607 | PASS | [Original](evidence/b2/visual/owner-review/overlap-reversed-creation-192.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-reversed-creation-192.png) |
| overlap-stable-order-120 | crop IoU min 0.977011 | FAIL | [Original](evidence/b2/visual/owner-review/overlap-stable-order-120.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-stable-order-120.png) |
| overlap-stable-order-144 | crop IoU min 0.925000 | PASS | [Original](evidence/b2/visual/owner-review/overlap-stable-order-144.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-stable-order-144.png) |
| overlap-stable-order-192 | crop IoU min 0.983607 | PASS | [Original](evidence/b2/visual/owner-review/overlap-stable-order-192.png) / [Guard](evidence/b2/visual/guard-owner-review/overlap-stable-order-192.png) |
| taskbar-bottom-96 | global IoU 0.979532; crop IoU min 0.828250; topology | FAIL | [Original](evidence/b2/visual/owner-review/taskbar-bottom-96.png) / [Guard](evidence/b2/visual/guard-owner-review/taskbar-bottom-96.png) |
| two-half-monitor-windows-120 | crop IoU min 0.947368 | FAIL | [Original](evidence/b2/visual/owner-review/two-half-monitor-windows-120.png) / [Guard](evidence/b2/visual/guard-owner-review/two-half-monitor-windows-120.png) |
| two-half-monitor-windows-144 | crop IoU min 0.959184 | FAIL | [Original](evidence/b2/visual/owner-review/two-half-monitor-windows-144.png) / [Guard](evidence/b2/visual/guard-owner-review/two-half-monitor-windows-144.png) |
| two-half-monitor-windows-96 | global IoU 0.005413; crop IoU min 0.000000; crop boundary alpha MAE >16; topology | FAIL | [Original](evidence/b2/visual/owner-review/two-half-monitor-windows-96.png) / [Guard](evidence/b2/visual/guard-owner-review/two-half-monitor-windows-96.png) |
| workarea-normal-bounds-96 | global IoU 0.920195; crop IoU min 0.027972; topology | FAIL | [Original](evidence/b2/visual/owner-review/workarea-normal-bounds-96.png) / [Guard](evidence/b2/visual/guard-owner-review/workarea-normal-bounds-96.png) |
| workarea-plus-taskbar-120 | crop IoU min 0.947368 | FAIL | [Original](evidence/b2/visual/owner-review/workarea-plus-taskbar-120.png) / [Guard](evidence/b2/visual/guard-owner-review/workarea-plus-taskbar-120.png) |
| workarea-plus-taskbar-144 | crop IoU min 0.959184 | FAIL | [Original](evidence/b2/visual/owner-review/workarea-plus-taskbar-144.png) / [Guard](evidence/b2/visual/guard-owner-review/workarea-plus-taskbar-144.png) |
| workarea-plus-taskbar-96 | global IoU 0.005413; crop IoU min 0.000000; topology | FAIL | [Original](evidence/b2/visual/owner-review/workarea-plus-taskbar-96.png) / [Guard](evidence/b2/visual/guard-owner-review/workarea-plus-taskbar-96.png) |


The two remaining topology failures are `two-half-monitor-windows-96` and `workarea-plus-taskbar-96`. All23cases pass global mean-alpha, geometric maximum/p99 and far-dispute gates; individual crop IoU and the two topology results still block a blanket visual PASS. This is not B2 acceptance by compilation.

## Taskbar and input

After the owner quit old WPF Awl, a read-only real tracker snapshot found **zero other Awl-named tracked windows** without logging personal titles/content. The revealed Explorer taskbar rectangle was(0,852)-(1600,900), DPI96. Later it collapsed to y898 under its existing auto-hide behavior; work-area snapshots also varied between full900 and852. Awl changed neither setting nor reservation. This supports the current condition, not proof that WPF caused the older top28 work area. [Current audit](evidence/b2/taskbar/current-old-app-audit.txt).

[Actual taskbar A/B](evidence/b2/taskbar/native-ab-pixels-input.txt) uses its real tracked bounds and the shipped contour/D2D/native-region paths, isolating only that taskbar snapshot. At local(800,892): yield=true produces alpha0/regionfalse; yield=false alpha255/regiontrue. The central straight bottom span has no painted rim when yielding. [Clearly labeled native offscreen A/B image](evidence/b2/taskbar/actual-taskbar-native-ab.png). This image is a production GPU readback from actual bounds, **not a desktop screenshot**. Live true/false configurations were also run, with defaulttrue retained and separate logs.

New real computer-use input passed on the guarded executable: maximize and left-edge click/type, restore, title drag to real DWMx0, click one physical pixel from the straight boundary and type; repeat normal-edge input with yield=false. Three screenshots contain only the dedicated fixture/markers (the maximized one also shows OS taskbar icons). [Actions/evidence](evidence/b2/input/guard/README.md). Helper activation assists focus; these do not claim an unaided first click. Initial helper minimized/user-input errors are retained as tool limitations, followed by successful fresh-state execution after owner assistance.

All23native exports cover1,586,512painted alpha pixels with **zero clipped by the base shared-contour native region**. [Raw coverage result](evidence/b2/input/guard/region-coverage23.txt). This checks Region::for_frame before the separate maximized post-fringe exclusion; it is not atomic render/input timing or an exhaustive outside-fringe proof. Real maximized/normal boundary actions provide separate scenario evidence. Test fixture and dev shell were cleanly closed; existing WPF Awl was not controlled by the agent.

## Measured cost and resource proposal

[Five alternating release measurements](evidence/b2/guard-cost.txt),960x540; times are medians of active contour extraction, not present intervals:

| Case | Previous contour ms | Guard contour ms | Difference ms | Guard span storage bytes |
| --- | ---: | ---: | ---: | ---: |
| Normal window |116.8780|120.2191|+3.3411|192|
| Taskbar |105.1691|107.5859|+2.4168|384|
| Overlap |119.5413|125.5485|+6.0072|192|

Storage includes96bytes of four Vec headers; allocator/field alignment and total process memory are separate. No new GPU texture; observed1600x900 chain buffers1,920,000bytes and shared2x scratch1,280,000bytes stay unchanged. Scalar120k medians are also retained in the raw result. These loaded measurements do not establish refresh-rate response; active performance remains B4 work.

The earlier quiet sample measured **44.52MiB working set /19.54MiB private**, with about0.01927%normalized CPU over30.405seconds and unchanged saved submission counters. These are measured results, not PASS/FAIL against the old40MB estimate and not a definitive idle trace. Propose **64MiB steady core-shell working set** for the measured single-monitor core, with panels/providers/multiple monitors budgeted separately. No memory-target PASS is claimed.

Definitive **300-second marked idle ETW with positive controls is deferred to B4**. The owner will run the elevated capture per [TESTING](TESTING.md). Previous WPR0xc5585011 remains an unsuccessful attempt.

## Six-role verdicts

| Role | Verdict | Scope / open issues |
| --- | --- | --- |
| Geometry | PASS for bounded tested scope | Original parity plus separately labeled guard parity, all-edge/corner/C1/order/cache tests. No custom alpha masks. |
| Visual | PASS for straight-rim removal/corner preservation; accepted numeric limits | Original15FAIL retained; separate12/23PASS,11FAIL, including two topology failures. Owner accepted limits; see disposition above. |
| Input | PASS for observed native scenarios; LIMITED first-click evidence | Taskbar GPU/region A/B,23painted-pixel matrices and real guarded edge typing. Helper activation assists focus; owner's earlier unaided manual report is separate. |
| Window tracking | PASS for source/recorded scenarios; LIMITED universal fullscreen | Startup ordering, lifecycle/overflow tests, real move/resize/max/min/restore/close and controlled Explorer restart; owner snap/desktop report. Tested DXGI fixture recovery only. |
| Performance-idle | MEASURED / ETW DEFERRED | Active guard deltas and span storage disclosed.44.52/19.54MiB measured;64MiB proposed, no target PASS. No refresh-rate/GPU/definitive idle claim. |
| Adversarial | PASS for disclosed change and no threshold gaming; owner accepted limits | Reviewed guard, adapter/wrapper, exact old/new hashes, unchanged thresholds/crops, all15failures/23results, cost and scope limits. Numeric FAILs retained; owner accepted the documented limits. |

[Independent role audit](evidence/b2/CLOSEOUT_ROLE_AUDIT.md), [geometry review](evidence/b2/subagents/closeout-geometry-guard-review.md), [visual/privacy review](evidence/b2/visual/OWNER_TRIAGE.md).

## Accepted as limited and remaining review items

- Owner reports snap/unsnap, virtual-desktop out/back, and first-click near the retreated corner with typing/recovery all worked. These are owner-reported passes, not agent-scripted/video evidence. The helper's earlier snap rejection remains an injection limitation.
- Dedicated DXGI fixture verified actual exclusive state, overlay suppression/restoration and retained foreground. Universal exclusive-mode-only notification delivery is not established; no polling fallback was added.
- Simultaneous mixed-DPI, multi-monitor transfer and video remain unavailable on this single1600x900monitor; earlier sequential125% evidence is not simultaneous mixed DPI.
- Eleven numeric visual failures remain recorded (four owner-classified artifacts and seven open numeric results); protected rounded-corner remnants are retained as requested. Review both image indexes before accepting B2. Do not infer a geometry failure solely from a binary mask, or waive a real discrepancy solely because a global metric passes.
- Arbitrary per-pixel transparency and custom corner masks are not tracked. Radius18/margin remain tunable in the single config.
- Region installation/presentation are not atomic; exhaustive topology-history/stress and display-refresh motion are not certified. B4 ETW and performance work are deferred, not passed.

**B2 accepted DONE. B3 scope reconciliation has begun; no B3 product code yet. B4 and later implementation remain unauthorized.**
