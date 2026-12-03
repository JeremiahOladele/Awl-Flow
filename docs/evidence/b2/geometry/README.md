# B2 independent geometry evidence

Generated nonpersonal window rectangles only. These fixtures are not OS window snapshots, native tracking proof or screenshots of personal applications.

Commands:

```
node tools/b2-gen-golden.js
cargo test -p awl-core --test b2_geometry -- --nocapture
```

The Node oracle executes the source-pinned original `design/awl-border-mockup.html` script in a VM with inert DOM/RAF. SHA-256: `907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24`. B2 single-window/default-parameter cases are cross-checked directly against the original `fld`; 148,368 samples agree exactly. The explicitly labeled multi-window/configurable-parameter extension recomposes the original `sd`, `smin` and `smax` functions in stable ascending creation-ID order. This is an approved generalization, not an original multi-window feature in the HTML.

Twenty-one fixtures contain **283,668 scalar values**, at 960×540 DIPs, including coarse interior and dense edge grids, each window's raw/inflated/corner landmarks with epsilon probes, and exact screen-edge/corner points. Cases include all four edges, corner bites, inside-margin/outside-influence rectangles, ordinary work-area-like bounds and maximized opaque exclusion, a taskbar-like rectangle, their combination, full-monitor coverage, overlapping windows in two creation orders, two half-monitor windows, gap plus bite, zero smoothing, custom margin/radius and no windows. All generated rectangles are test shapes; no fake system state is represented as a working provider.

The production `BorderField::with_windows` / `without_rects` integration suite passes **six tests**. Maximum absolute scalar discrepancy is **2.84e-14 DIP**, below the declared **1e-9 DIP** threshold. Reversing enumeration order with unchanged IDs changes nothing; changing creation IDs changes the order-sensitive field by a measured maximum **0.09751157407407618 DIP**. Other independent properties check finite/continuous fields outside explicit exclusion policy, subtraction never adding filled coverage, removal restoring the bare field, full-monitor suppression, and inclusive raw maximized exclusion while preserving math outside it. Raw output: `parity-test.txt`. Golden JSON SHA-256: `93add20496428ae7fe273d401a6ad56d08acd1be484f7a4a42957ab1037950fe`.

**Policy distinction:** a raw rectangle fully covering the monitor suppresses the native field to `1e9`, including the exact screen edge. This deliberately departs from original screen-edge fillet residue for safety under full-monitor maximization/fullscreen. The full-cover fixture is labeled `full_cover_suppressed`; it is not claimed as exact single-window HTML scalar parity. `reference-residue.txt` records actual original scalar values proving the residual (about `-0.73284` DIP at the origin). Separately tagged `opaque_exclusion_policy` fixtures set `1e9` inside inclusive raw rectangles for maximized windows, leaving original math outside unchanged. This policy is intentionally discontinuous at the raw rectangle and is excluded from the continuity property. `workarea-normal-bounds` still exercises the original single-window math; `workarea-maximized` and `maximized-right-half` exercise the explicit hard exclusion. Actual region subtraction after the AA halo and native input validation remain independent runtime checks.

This geometry suite does not test eligibility, real HWND lifecycle, event coalescing, taskbar setting preservation, native input routing, runtime synchronization, region latency or fullscreen pacing. Those are independent B2 roles. Actual D2D offscreen exports and visual comparisons follow once the frozen native B2 export interface is available.
