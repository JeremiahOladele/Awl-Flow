# B1 independent reference geometry

The oracle executes the complete original `<script>` from `design/awl-border-mockup.html` in a Node VM with inert DOM controls and `requestAnimationFrame`. It invokes the original `frame`, `fld` and `borderIntervals` functions. It does not copy their math into a second implementation. Source SHA-256 is pinned and checked before evaluation: `907bf05a720165bb1fbaab2b9415a43778599aa91662b857337f6b0b38781a24`.

Run `node tools/gen-golden.js` from the repository root. Node built-in `fs`, `vm`, `crypto`, `zlib` implement execution and PNG writing; no browser or external JavaScript dependency is required.

The twelve cases cover the full loop, one and three gaps, all four corner crossings including perimeter zero, overlapping gaps, capped fillets, hard unions, a wide border and the full-perimeter gap. `goldens.json` contains the exact config, intervals, cap and 161,040 original-script scalar samples on a coarse interior grid plus dense edge bands. Rust integration tests invoke the production `BorderField` against these fixed values with an absolute tolerance of `1e-9` DIP.

The adapter removes all sections and places the reference's simulated window at one million DIPs away. That intentionally isolates B1 geometry without claiming native window or section functionality. Border box radius remains the reference's hard-coded 14. PNGs sample the same original math at full-resolution pixel centers, with the reference's coverage ramp and tint. They exclude labels and half-resolution bilinear enlargement; the visual role separately compares production contours at supersampled resolution. These PNGs are mathematical reference coverage, not screenshots of Awl.

Known exact reference behavior: an empty gap complement still evaluates the screen-edge term, leaving nonnegative inward edge distances and possible reference AA at the exact monitor edge. The actual drawn geometry must not turn that AA artifact into a filled border. The reference omits border spans shorter than two DIPs; native tiny-span retention is a documented generalization outside the exact parity fixtures. The reference uses coefficient `inner_corner_radius` for smooth union rather than an exact circular inner radius.

The properties independently check straight depth within `0.01` DIP, no depth increase from the fillet cap, four-corner closure, equivalent 0/100-percent origin wrapping, gap-complement length/order and finite continuity. Scalar agreement does not prove native input routing, contour topology, idle behavior or visual AA; those remain independent roles.
