# Revision 3 proposal: certified first-order area envelopes

Status: DESIGN/PROOF ONLY, awaiting root and adversarial review before implementation or benchmark. No matrix comparison has run. Revisions 1 and 2 remain frozen and unchanged. This proposal retains their target, original formulas, encoded coefficients, all 136 cases, every product threshold, exact quantization, 1/1020 coverage-interval width, support rules, hard exclusion handling, work caps and old/new audit requirements.

Reason: the frozen original smooth-corner benchmark required 125,753 charged full-expression evaluations and 34,266.6 ms for ONE pixel in the initial implementation. The rigorous unknown-area quadtree converges too slowly around curved boundaries. Pure cache acceleration helps cost per evaluation, but does not eliminate the number of boundary cells. This proposal bounds each cell's occupied area using two PROVED affine planes, instead of treating its entire area as unknown. Neither plane is fitted to source samples or native pixels.

## Derivative enclosure

For each unexcluded rectangular cell Q, compute outward intervals Gx and Gy containing the partial derivatives, and at nonsmooth locations the corresponding components of the Clarke generalized gradient, of the ORIGINAL REAL field throughout Q. The field is locally Lipschitz. Its restriction to a line segment is absolutely continuous; the generalized-gradient bound supplies the directional slope bounds required below, including a segment lying on a min/max crease.

The proof traversal follows the same pinned expression structure, parameters, source-adapter frame coefficients and stable operation order. It is a proof mirror only. Original-script scalar calls remain the numeric oracle and retain their unchanged parity checks. No production distance field, native contour, raster, old discrepancy map or pass/fail result influences the derivative intervals or refinement.

Elementary proof rules must be reviewed individually:

- Encoded constants have derivative zero; coordinate derivatives include the exact real physical/DIP scale transformation.
- Sum, product and quotient use the ordinary chain/product rules with outward interval arithmetic; division requires a denominator interval excluding zero.
- Abs uses sign-selected gradients when proven on the whole cell, otherwise the convex hull of both signs. Min/max use a selected branch only when whole-cell bounds prove it; otherwise take the componentwise hull of both derivative boxes. Bounds enclose every possible generalized gradient even though coordinate correlation is discarded.
- The original rounded-box norm is handled as a norm of its clamped coordinates. Where the norm is strictly positive, use its differentiated expression with an outward denominator. At norm zero, do not divide by zero or invent a derivative: use the proved norm/rounded-box generalized-gradient enclosure. A conservative [-1,1] per physical component bound for the WHOLE original field is always valid by the established 1-Lipschitz proof. It may be used when a tighter derivative rule cannot be certified.
- For positive constant k, the original polynomial smooth min has input weights `wa = clamp(1/2 + (b-a)/(2*k), 0, 1)` and `wb = 1-wa`; these are its mathematical derivatives, not a substituted field evaluator. Enclose these weights outward and use them to enclose the weighted input gradients. The hard k<=0 branch uses the min generalized-gradient hull. Smooth max follows negation. Do not use an empirical finite-difference gradient.
- At a branch boundary, an inconclusive comparison chooses the enclosing hull, never the more convenient branch. Hard opaque jumps remain split geometrically BEFORE this proof. Full-monitor suppression remains an explicit exact-zero policy.

The derivative enclosure must account for IEEE arithmetic error in its calculation using the same outward/exact proof primitives. We continue to integrate the original REAL expression with frozen encoded coefficients, not an IEEE staircase.

## Two enclosing planes and area proof

Choose an encoded center c in Q; it need not equal the exact geometric midpoint. Compute an outward enclosure `[f0lo,f0hi]` of the original expression at that center. Let `rx = max(|Q.x0-cx|, |Q.x1-cx|)` and similarly ry, all bounded upward. Choose finite encoded slopes ax and ay by a deterministic midpoint rule on Gx and Gy. The slopes need not be accurate for the proof to be valid.

Compute an outward upper bound:

```
E >= rx * max(|Gx.lo-ax|, |Gx.hi-ax|)
   + ry * max(|Gy.lo-ay|, |Gy.hi-ay|)
```

For every point p in Q, the generalized mean-value bound along the segment c..p gives:

```
| f(p) - f(c) - ax*(px-cx) - ay*(py-cy) | <= E
```

Therefore define the affine planes:

```
lower(p) = f0lo - E + ax*(px-cx) + ay*(py-cy)
upper(p) = f0hi + E + ax*(px-cx) + ay*(py-cy)
```

Then `lower <= f <= upper` throughout Q. Consequently:

```
area({ upper < 0 } intersect Q) <= occupied_area(Q)
occupied_area(Q) <= area({ lower < 0 } intersect Q)
```

Construct both plane coefficients with EXACT RATIONAL arithmetic from the encoded outward endpoints, slopes, E and center coordinates. In particular, do not round `f0lo-E-ax*cx-ay*cy` toward the interior of its intended plane. Use the existing exact rational polygon/half-plane clipping implementation to calculate the two areas, then outward-enclose those areas as needed for summation. This is an AREA ENCLOSURE, not an exact affine-expression certificate. Only equal exact rational areas, or a separately valid exact original-affine certificate, may establish exact coverage/ties.

On a smooth region with a Lipschitz gradient, G shrinks in proportion to cell width, so E shrinks quadratically. At creases, near a degenerate zero gradient or wherever bounds remain wide, retain ordinary deterministic subdivision. There is no promise that every pixel will resolve inside the fixed budget.

## Integrator bookkeeping and unchanged gates

Each frontier cell stores its own certified [areaLo,areaHi] contribution. Refining it removes BOTH its stored lower and upper contribution using outward arithmetic, then adds the child contributions. Summation must continue enclosing the true total after cancellation. Preserve the frozen largest-GEOMETRIC-area cell priority and ascending Morton ties; selecting by native error, case outcome or a desired verdict is forbidden.

Exact rational totals are available only when every remaining contribution has been proved exact. Do not mark a nonzero-width envelope exact, choose a midpoint alpha, or round two uncertain endpoints to the same byte using floating multiplication. The frozen exact-rational endpoint byte checks, exact half-up ties, interval-width criterion and unquantized support checks remain unchanged. A strictly positive certified lower area proves PRESENT even if its byte rounds to zero. A zero byte with unresolved geometric support remains UNKNOWN/FAIL.

Charge each full expression/gradient traversal, center proof traversal, original numeric query and affine-certificate traversal against the SAME frozen per-pixel/per-case evaluation budgets; report separate operation counts and actual elapsed time. Account for repeated traversals even if one public helper encapsulates several of them. Pure memoization may reuse an identical already-certified result, but no missing work may be reported as performed. Hitting ANY frozen budget remains hard FAIL, including a quantization-stable pixel that happened to exhaust its budget.

## Required pre-matrix validation

1. Unit-test each interval derivative rule on analytic expressions, including abs/min/max creases, hard union and zero norm. Test deliberately inconclusive branch comparisons.
2. Independently exact affine examples must have zero mathematical residual and reproduce their previous exact areas/ties. Existing original 125% DPI half-pixel case must remain 128. Preserve scalar-oracle parity tests across all fixture configurations.
3. For known quadratic/parabolic regions, analytically bound derivatives and integrate/clamp the true area independently; both envelope areas must enclose it. Include the smooth-min-of-two-planes region corresponding to the fixed smooth-corner benchmark. Test the segment-on-crease case explicitly.
4. Preserve thin-strip, isolated sub-byte island, near-tangent circle, opaque-overlap, UNKNOWN support, exact quantizer and all budget-exhaustion regressions. An envelope must not erase a sliver missed by 8/16/32 grids.
5. Repeat the SAME frozen fixed benchmark into a NEW result file; keep the initial and cache-accelerated measurements on disk. Compare every retained interval/quantization/support property with analytic truth, not necessarily the previous looser numerical interval endpoints. Report call counts, wall time and unresolved results. Do not silently raise a work cap if the acceleration still fails.
6. Root and adversarial source/design review must accept the implementation and benchmark before any matrix comparison. The full 136-case runner, original 8x8 preservation, machine-readable before/after audit and low-alpha support inventory remain mandatory. Final adversarial threshold-gaming review still applies to the actual all-case results.
