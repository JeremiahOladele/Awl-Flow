# B3-GPU geometry and adversarial pre-measurement review

Date: 2026-11-04. Independent review only; no product source, reference tool, threshold, shader, fixture result or measurement was changed by this role. B3-GPU is a single owner-authorized prototype inside B3. B4 remains unauthorized.

## Frozen CPU-vs-GPU parity protocol recommendation

Record this protocol before executing the GPU parity run. The production CPU `BorderField::sample` in f64 is the oracle; a test-only `R32_FLOAT` shader target may expose the pixel shader's pre-antialias field value for readback. That is a transport for the candidate field, not a new oracle. Use the established physical-coordinate conversion and existing CPU bisection/comparison helpers.

**Tolerance:** compare CPU and GPU zero crossings on the same 0.25-physical-pixel sampling grid. Maximum bidirectional crossing displacement must be **<=0.25 physical pixel** and nearest-rank p99 must be **<=0.10 physical pixel**. Every sample whose CPU field magnitude is greater than0.25physical pixel must have the same inside/outside sign on GPU. Topology/component/hole counts must match. Report the maximum and p99 over all fixtures and the worst fixture/coordinate. Do not exclude saddles, viewport boundaries, thin spans, opaque cuts, or exact-zero samples after seeing results; exact-zero points are compared through the crossing/topology rules rather than arbitrary sign tie-breaking.

The above is a candidate-internal parity gate. It does not replace or loosen the already frozen original-script visual thresholds (geometry maximum0.5px/p990.25px plus unchanged image/AA/IoU/topology/far-dispute limits). The existing bounded visual matrix must still pass unchanged.

Required fixture/sample coverage, all using production config-to-field construction and the production ordering:

- all four edge strips at96/120/144/192DPI, including monitor origins and physical/DIP conversion;
- each sample section attached at nominal depth, mid-push and zero/near-zero depth, plus all three configured sections together in TOML order;
- a normal window bite, rounded corner samples, two overlapping windows in stable creation order and the same rectangles with reversed creation order;
- a window covering each monitor edge so the C1 straight-span fillet guard and protected radius18 corner zones execute;
- end-fillet cap, short-taper span, gaps/corner wrapping, screen corners and section concave joins;
- Explorer taskbar geometry with `yield_to_taskbar=true`, and the identical scene with it false;
- maximized/opaque rectangle and fully covered monitor branches, verifying no shader paint where CPU returns the opaque sentinel;
- legacy/static field branch if it remains reachable in the shipping schema migration.

For each scene, include dense samples within two physical pixels of every CPU zero contour, a deterministic coarser interior/exterior grid, all contour vertices/crop anchors already used by the bounded comparator, and exact rectangle/guard endpoints. Freeze fixture names, counts and ordering before reading any result. Report all failures; no per-fixture tolerance or post-result sample deletion.

## Required ordered-field mapping

The shader must preserve this exact production sequence, not an algebraically convenient rewrite:

1. smooth-union configured border boxes in stored order;
2. subtract window rounded boxes one-by-one in stable lifecycle order using the current smoothing;
3. compute the optional legacy union branch;
4. smooth-union sections one-by-one in TOML order;
5. compute the screen-edge fillet from the **pre-section** window-subtracted border field, including the all-zero guard path that is bit-identical on CPU and the per-edge variable-coefficient guard path otherwise;
6. return `min(fillet, section/legacy union)`;
7. enforce full-monitor/opaque rectangle removal as a hard no-paint policy.

Arrays may be bounded, but active counts and iteration order must remain data-driven. Constant-folding three diagnostic windows/sections, sorting operands, reducing smooth unions as a tree, treating smooth-min as associative, or applying sections before window subtraction is a parity failure.

## Derivative antialiasing audit

The pixel shader should evaluate the final field for every covered strip pixel, then calculate a gradient width from the same value before nonuniform discard/branching. A defensible form is `coverage = saturate(0.5 - d / max(length(float2(ddx(d), ddy(d))), epsilon))`, with the exact epsilon frozen before measurement and separately exercised at flat/saddle points. `fwidth(d)` (L1 width) is a different correction and must not be substituted without being named and covered by parity/visual results. The field is not an exact SDF after smooth blends and variable guard coefficients; bare `saturate(0.5-d)` is therefore not acceptable.

Hard opaque/maximized suppression and strip clipping should set coverage to zero after the derivative evaluation, avoiding undefined derivatives from divergent control flow. Derivatives use2x2 pixel quads, so strip edges need sufficient existing AA/blend padding and must be checked for seams. Labels must remain D2D/DirectWrite and use the same final-shape mask; a rectangular label clip or independent shader approximation would diverge from the shared shape.

## Adversarial risks and mandatory checks

- **f32/f64 divergence:** HLSL literals, fused operations, reciprocal/`length`, denormal/NaN handling and compiler optimization can move zeros. Report actual worst displacement; do not describe visual similarity as numeric parity.
- **Threshold gaming:** no hand-selected omission of failing pixels/crops, per-scene epsilon, altered CPU evaluator, changed grid density after results, or replacement of the original visual comparator. Preserve raw per-fixture maxima and failing crops.
- **Guard divergence:** C1 weights use real raw window spans, protected configurable radius and capped taper. A constant guard or clipped endpoint changes the approved B2 deviation.
- **Ordering:** GPU buffer packing must include lifecycle IDs/order indirectly through the CPU-supplied ordered array and TOML section order. Tests must prove reversed order changes/matches CPU where appropriate.
- **Resource overflow:** counts beyond the bounded shader capacity must fail to CPU fallback before drawing, never truncate windows/sections/boxes. Empty arrays, maximum counts, and malformed/nonfinite parameters must be tested.
- **Coordinate precision:** large/negative desktop origins must be removed on CPU into monitor-local coordinates before f32 upload; test large local values and all supported DPIs. Do not upload absolute desktop coordinates and lose mantissa precision.
- **Device loss/fallback:** device removal must discard candidate resources and route the same generation to the CPU2x path with exact CPU input at settle. A fallback frame must not retain stale GPU paint or a stale conservative region.
- **Coverage versus field parity:** passing the R32 field comparison does not pass derivative coverage. The unchanged original-script D2D/native image comparator remains the visible gate.

## Verdict

**PASS as a pre-measurement protocol recommendation; implementation and all results OPEN.** The proposed0.25px maximum/0.10px p99 CPU-vs-GPU tolerance is stricter than the existing external geometry gate and is fixed independently of results. Any divergence, topology mismatch, unchanged-threshold visual failure, device-loss failure or hidden/truncated operand is a B3-GPU failure under the owner's stop rule.
