# Coverage protocol adversarial review

2026-10-17. Role: adversarial reviewer. Scope: test/reference protocol only; no production changes or computer-use actions.

## Pre-run verdict: OPEN

The owner approved a converged coverage reference, subject to unchanged original field math and every existing numeric acceptance limit, application to all 52 B1 and 84 B2 fixture/DPI cases, retained old 8x8 results and per-case changes, and treatment of missing thin rims as production errors. This document does not declare the new protocol or a visual matrix PASS.

The following must be reviewed before accepting a computed result:

1. Freeze the criterion before running the matrix. Bind the protocol, reference source, adapters, comparator, case manifest and native artifacts by hashes. Changing the criterion after inspecting native failures requires a new documented run, preserving the former result.
2. Refinement and stopping must depend on the original reference field, not native coverage, the failure list, or a favorable IoU. Identical 8x8, 16x16 and 32x32 estimates alone do not prove convergence: a sufficiently narrow strip between all their sample columns is missed by all three.
3. Account for uncertainty near half coverage and alpha quantization. A tiny coverage difference across 0.5 changes an alpha-128 occupancy mask and may change topology. A maximum-depth/budget fallback must remain unresolved or FAIL, rather than being called converged.
4. Certified sign bounds may use the field's Lipschitz bound, with a separate treatment for hard opaque rectangle exclusion. A rectangle's discontinuous tagged exclusion cannot inherit a continuous signed-distance bound across its edge. Original rounded-box signed distance is 1-Lipschitz. Polynomial smooth minimum has nonnegative derivative weights summing to one in its blend interval, so smooth minimum/maximum, negation and ordinary minimum preserve that bound. This reasoning covers the continuous field; it does not erase the explicit rectangle policy.
5. Test low-coverage support as well as the existing alpha-128 topology. A reference thin rim must not disappear from the review merely because every pixel is below 128. Positive reference support with absent native support needs an explicit production-error verdict; uncertain support must not silently become empty.
6. Preserve all global and per-crop limits: IoU at least 0.995, whole-image alpha MAE at most 2/255, boundary MAE at most 16/255, geometric maximum at most 0.5 physical pixel, p99 at most 0.25 physical pixel, zero far disputes and unchanged topology checks. No crop removal, case selection, changed alpha threshold, widened boundary band or relaxed seam classification is authorized by the coverage change.
7. Keep the old 8x8 evidence untouched. Report every case, including unchanged and failing cases, with reference alpha/mask changes and resulting metric deltas. All 136 fixed fixture/DPI combinations are required; a partial run stays partial.

Known native errors survive the motivation for this change: the recorded overlap-stable-order 144-DPI sparse example has native alpha 131 versus dense original reference approximately 119.38 and independently clipped polygon area approximately 119.99. Denser reference coverage alone is not a production fix or a sufficient reason to change that case from FAIL to PASS.

Final protocol/implementation audit and matrix verdict are pending.

## Pre-run protocol review

Reviewed `CONVERGENCE_PROTOCOL.md` revision 1 before any converged run. The proposed enclosure width of 1/1020 pixel area, unchanged output rounding, same-byte endpoint requirement or exact area certificate, hard-rectangle splitting and explicit unresolved budget failures address sample-grid plateaus and half-alpha mask ties. No gate relaxation, native-dependent refinement or selection of formerly failing cases was found in that proposal. This is a conditional protocol-design finding, not implementation validation or visual PASS.

One additional gap was raised with the protocol author before freezing: a zero output byte does not prove absence of geometric coverage. For example, a positive strip of area 0.0001 can quantize to zero. The low-alpha rim audit must preserve unquantized bounds and certified support, rather than counting only positive PNG bytes. A pixel with L=0 and U>0 cannot be called geometrically empty merely because both endpoints round to zero. Unresolved support that could hide a missing rim must remain OPEN. Before/after comparisons must also bind the exact same native raw hash within each case, even where the historical B1 and B2 batches used different binaries.

Implementation review, synthetic tests, cost benchmark, the full 136-case matrix, old/new deltas and final production-error checks remain pending. Therefore the overall verdict stays OPEN.

## Source and synthetic audit, 2026-10-19

Scoped verdict: **PASS for the reviewed convergence engine/source design and synthetic regressions. Overall visual acceptance remains OPEN.** Audited file identities are in `convergence-adversarial-source-hashes.json`.

Revision 2 explicitly defines the target as the pinned original mathematical expression using frozen encoded source-adapter/frame coefficients. The JavaScript script remains the scalar oracle; the target is not an integral of intermediate floating-point casting plateaus. This was clarified before any converged matrix run. It enables exact half-area certificates without changing the original formula or half-up quantization rule. Revision 1 and revision 2 hashes are both checked by the manifest helper.

The affine certificate derives rational coefficients from whole-cell expression branches. Rounded-box straight-side simplification requires a whole-cell sign bound. Min/max branch selection requires interval separation or exact equal gradients; constant-difference smoothing propagates exact rational metadata. No plane fitting, native-dependent branch selection, failed-case selection, epsilon tie band or threshold relaxation was found. Curved or unproved branches conservatively reject the affine certificate.

Issues found during this audit and repaired before this scoped PASS:

- Raw IEEE negative point values no longer prove positive support for the mathematical target.
- Budget exhaustion forces UNRESOLVED even when tentative alpha and uncertainty could otherwise pass.
- Exact area certificates reject nonfinite bounds, malformed rationals, out-of-cell area and bounds that do not enclose the exact rational area.
- Endpoint quantization uses exact rational half-up arithmetic. At 127 of the 255 threshold doubles, floating multiplication before rounding would incorrectly classify the exact binary endpoint. This fix preserves the intended half-up rule rather than changing it.
- The enclosure width is checked against exact rational 1/1020, physical pixels are required to be 1x1, and all full-expression bound/certificate/scalar calls count toward the fixed budgets.
- The audit helper rejects changed numeric thresholds, changed crop identities, swapped native bytes and incomplete or duplicate 136-case delta manifests.

Reproduction: run `node --test tools/converged-reference.test.js tools/convergence-adversarial.test.js`. All **20 tests PASS**, recorded in `convergence-adversarial-tests.txt`. They include half ties, all 255 quantization thresholds, hard exclusions, thin strips missed by all 8/16/32 grids, byte-zero unknown support, budget exhaustion, isolated sub-byte islands and a near-tangent circular sliver. Sub-byte positive support remains PRESENT even when its output byte is zero.

Independent source-validation command: `node tools/convergence-adversarial-branches.js docs/evidence/b2/visual/convergence-adversarial-branches.json`. Across all 136 fixture/DPI configurations, **29,000 original scalar queries** lie in the whole-cell enclosures. There are **384 accepted affine cells and 776 non-affine rejections**; accepted-cell lattice values differ from original scalar values by at most **5.684341886080802e-14**. This samples accepted certificates as a regression check; the source branch argument, not those samples, is the proof. These commands do not integrate case coverage or read native pixels.

The fixed benchmark exposes a material feasibility issue: its original smooth-corner pixel requires 125,753 full-expression evaluations and about 34.27 seconds, versus the fixed 262,144-evaluation pixel budget. Its synthetic quarter-circle requires 24,463 evaluations and about 545 ms; the exact straight half pixel needs two evaluations and about 11.9 ms. These are per-pixel observations, not a completed-case cost estimate. The root must review this cost before authorizing an all-case run; protocol budgets must not be silently increased or failures accepted to force completion.

Still required before any overall visual PASS: the same algorithm on all 52 B1 plus 84 B2 cases, retained old 8x8 artifacts, exact same native bytes for old/new deltas within each case, unchanged metrics/crops/topology, a reviewed low-alpha support/component and missing-rim audit, and fixes/retests for real native discrepancies. A pixel-level PRESENT result establishes positive support, not a complete count of disconnected components inside that pixel. No complete matrix, old/new delta audit, missing-rim verdict or native visual PASS is claimed by this source review.
