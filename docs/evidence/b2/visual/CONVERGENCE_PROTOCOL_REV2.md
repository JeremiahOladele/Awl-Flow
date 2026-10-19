# Reference convergence protocol revision 2: mathematical target clarification

Frozen before any converged case comparison. Revision 1 remains unchanged at SHA-256 `b5de9b25c71591a065a560ad945db4ca5bcc647587eb3b545d60dad6428ecc83`.

All revision 1 criteria, budgets, cases, preservation requirements, support checks and acceptance thresholds remain in force. This revision clarifies only the meaning of its target C(P).

C(P) integrates the negative set of the ORIGINAL MATHEMATICAL `sd`/`smin`/`smax` expression, with frozen, encoded source-adapter/frame coefficient values, configuration parameters and window order. The source script remains the numeric oracle, with the existing scalar parity tolerance unchanged. We do not integrate an artificial staircase made by casting every possible real coordinate to a double and tracing every intermediate IEEE rounding plateau. The project never requested that alternative target. At an exact mathematical half-area edge such a staircase could move the apparent edge by an ulp; treating it as the target would prevent a finite exact affine certificate from proving a mathematical half tie.

An exact affine certificate must derive from interval-proved expression branches over the entire cell, using exact rational arithmetic for encoded coefficients. It proves the area of that original REAL expression. It must never come from a fitted plane or scalar sampling. Outward expression bounds cover numerical point queries; sampled queries to the original script additionally check the unchanged oracle parity contract. Passing samples are validation, not a substitute for whole-cell branch proof.

Root requested this clarification and the adversarial reviewer accepted it before any case comparison. This authorizes implementation and synthetic tests, not an all-case comparison or a visual PASS. Implementation/source review and root authorization are still required before the 136-case run. No original formula, parameter, field ordering, threshold, crop or case selection changes.
