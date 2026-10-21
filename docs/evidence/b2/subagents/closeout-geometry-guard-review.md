# B2 closeout geometry review: straight-edge guard proposal

Status: DESIGN REVIEW ONLY. No product edits, native runs, numeric threshold changes or reference rewrites made by this role.

## Independent implementation test follow-up

After root implemented this policy, this role added `crates/core/tests/b2_guard.rs` without changing product code. `cargo test -p awl-core --test b2_guard -- --nocapture` passes all six tests; raw output is `../runtime/closeout-geometry-guard-tests.txt` (1.30 seconds test execution). The tests cover four-edge rim removal with protected-corner bit equality; monitor-corner equality and square maximized exclusion; no-op behavior for unrelated windows/zero fillet; configurable margin/radius, narrow-span finiteness and one-sided cap derivative continuity; stable-order overlap with a fixture demonstrating that creation order still changes the result; and cached/fresh contour-segment equality across enabling the guard and moving the window.

The initial test attempt had two fixture problems, corrected without product edits: a160×90 monitor cannot fit the configured bounded bands; the first overlap fixture did not expose noncommutativity in its sampled band. The final cache fixture uses240×180 and the overlap fixture has three near-coincident unequal boxes. No product thresholds were relaxed. Geometry role verdict: PASS for these bounded scalar/cache properties. Native image parity, taskbar eligibility A/B, input halo, active extraction cost and screenshots remain separate root evidence; this test verdict does not establish them.

The owner conditionally permits removing straight-edge rims while preserving the existing rounded bite. Applying raw rectangle exclusions to every eligible window would not satisfy that condition: it can square off the rounded boundary. Existing raw exclusions remain appropriate for the separately approved maximized-window policy.

## Narrow proposed field amendment

Retain `db`, the stable-order smooth subtraction, and the existing final section-union branch unchanged. For each monitor edge, use its inward plane distance `d_e`. A window contributes only when its raw rectangle intersects that monitor edge and it is eligible under the same taskbar switch used for carving. Do not clip a window's along-edge endpoints to the monitor before constructing its corner zones: that would invent corners at monitor boundaries.

For along-edge window endpoints `a,b`, use effective corner radius `r = min(configured_window_corner_radius, width/2, height/2)`. The protected corner zones end at `a+r` and start at `b-r`. If this leaves no straight interval, this guard contributes nothing. Within that interval define:

```
L = b-a-2*r
c = min(existing_fillet_cap, L/2)
smooth(t) = t*t*(3-2*t), with t clamped to [0,1]
w(u) = smooth((u-a-r)/c) * smooth((b-r-u)/c)
k_e = existing_fillet_cap * (1 - max_eligible_windows(w(u)))
fil = min_over_four_edges(smin(db, d_e, k_e))
result = min(fil, original_section_union_branch)
```

When the existing fillet cap is zero, skip the guard: no fillet resurrection exists. No division by zero is permitted. For very short straight spans the two smooth caps meet; this must remain explicit in fixtures rather than silently dropping the window or changing the configured radius.

At weight zero, the original field is preserved. With all four weights zero, monotonicity gives `min_e smin(db,d_e,k) == smin(db,min_e(d_e),k)`, the original screen-fillet operation. At weight one and `db >= 0`, `smin(db,d_e,0)` cannot recreate negative coverage on the viewport edge. The C1 weight tapers the residual rim within the straight span and leaves the original corner zones unchanged. This is a geometry-policy amendment, not an oracle correction. CPU cost adds up to four edge blends and window-span weights per relevant sample; the root must measure active extraction time before adoption. No new textures, swap chains or HWNDs are required.

## Required tests before adoption

- Guard disabled/no applicable window: original scalar field equality, including monitor corners and all four edges.
- Normal window: exact original field throughout protected rounded-corner zones; straight-span interior has no negative edge rim where carved `db` is nonnegative. Sample both sides of cap endpoints to establish continuity and finite values.
- Configured radius and margin variations, including radius zero, radius consuming the straight span, short windows, zero fillet and zero margin. Margin remains part of the original inflated bite; it must not silently become the guard's corner radius.
- Maximized square window: existing inclusive opaque exclusion remains authoritative, including monitor corners. Full raw monitor coverage still yields empty geometry/input.
- Taskbar true/false: true allows the edge guard; false supplies neither taskbar carve nor taskbar guard. Ordinary windows remain unaffected by this switch.
- Overlap and stable creation order: original `db` order sensitivity remains; guard weights combine by maximum without duplicate amplification. Destroying one window removes only its contribution.
- Four-edge and monitor-corner cases: a cap affecting one edge must not alter a different edge's fillet outside its own support. Include windows extending beyond monitor endpoints and exact corner crossings.
- Region coverage: use resulting geometry for both render and base input region. Recheck fringe behavior separately; preventing painted rims does not by itself prove the input halo no longer intercepts covered windows.
- Preserve all original fifteen failing artifacts and metrics. Add a separately labeled guard-policy oracle and production comparison using unchanged numeric thresholds. Report native active-time deltas against the committed 2x baseline with identical fixtures.

Per-pixel transparency and custom window masks are not tracked. A rectangular-window geometric policy must state that limitation explicitly.

## Contract/source basis

`ARCHITECTURE.md:89` preserves original operation order; `:115` and `:366` distinguish maximized raw exclusions from ordinary rounded subtraction. D026 preserves original corner and ordering semantics. `crates/platform/src/tracking.rs:522` currently restricts raw exclusions to maximized eligible windows. `crates/core/tests/b2_geometry.rs:220` explicitly tests the maximize policy as a hard boundary distinct from the ordinary field.
