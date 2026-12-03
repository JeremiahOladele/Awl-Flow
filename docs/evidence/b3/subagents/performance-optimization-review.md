# Independent bounded optimization review

2026-11-04. Read `docs/B3_PERFORMANCE.md` before this review. Frozen total CPU-update gate: median <= 8 ms, p99 <= 16 ms at 1600×900. Do not include compositor/vsync waits in CPU-work numbers; report them separately. No product edits, new oracle, benchmark run or certification machinery from this review.

## Safe section influence and tile invalidation

Smooth-min with coefficient k is monotone in each argument, is exactly min outside its compact blend support, and lowers min by at most k/4 per blend. Consequently nearby sections can propagate earlier section influence through a chain of later smooth unions. A single k/4 or bare k expansion is not a universal justification for clipping early sections out of all tile keys.

For zero-contour relevance, k + (N-1)k/4 plus the contour extraction halo is a conservative starting bound on an individual section's raw box for N sequential section blends. Rounded-box distance with nonnegative radius is no less than the raw rectangle distance outside that rectangle. Using N*k plus a sufficient extraction halo is a simpler, looser bound. This is a review recommendation, not a proof that arbitrary field-value cache reuse is exact: if production changes operand evaluation, it must additionally establish that omitted operands are inactive throughout the sampled tile and its halo. Preserve TOML order, not associative/reordered unions.

Required small regression matrix after optimization: moving early/middle/last section in overlapping chains; reversed TOML order; adjacent and opposite edges; coefficient 0 and high coefficients; gaps/short end fillets; windows close to a section join; unchanged and removed sections. Compare cached production polygons and label clips against a fresh production cache for the same state, using existing scalar/reference tests unchanged. This is an invariant test, not a new reference oracle. Include tiles just outside the chosen influence boundary and the contour halo.

## Conservative motion input

Using the cached **shared contour** at nominal section depths and without ordinary window bites is a candidate conservative superset: rounded-box section distance is monotone with depth, smooth-min is monotone, and ordinary window subtraction/straight-edge guarding removes paint. It must remain a shared contour, not a rectangle covering each whole panel bound. Current maximized opaque exclusions may still be subtracted because paint excludes them; fullscreen must suppress the monitor's input entirely.

Install the superset before changed drawing can become visible. Retain it while active. Install the exact current region on the very update that snaps to target, even if the final polygon comparison would otherwise skip a draw. An interrupted/reversed transition must still contain its new path. A monitor leaving fullscreen needs the appropriate current region before being shown.

The superset necessarily captures some transparent area while active, possibly over ordinary windows or the taskbar. Report that as the explicitly authorized motion-superset behavior; do not claim exact opening click-through during motion. At settle, return to the exact shared contour plus the documented AA fringe. B2 first-click evidence cannot certify this new behavior.

Required native tests: every painted/fringe point belongs to the installed motion region at initial/intermediate/reversal states; no lost shape clicks; exact-region recovery at settle; maximized opaque carve and fullscreen empty input; taskbar true/false; restart/desktop changes; existing first-click case under real input. Pixel/field/native-region test techniques already exist and should be reused. No new oracle is required.

## Stop boundary

Retain baseline/profiling attribution before (a)–(e) product optimizations. Report field evaluation, contour extraction, polygon assembly, D2D geometry creation, region build, draw submission and instrumentation overhead separately. Transition-scoped workers must be bounded, joined on settle/shutdown and absent when idle. If post-(a)–(e) CPU median or p99 fails, stop CPU optimization. GPU feasibility is diagnostic only; no production GPU adoption, extra rendered HWND, loosened threshold or B4 implementation is authorized.

Verdict: **OPEN for implementation and measured gates**; recommendations above are source/math review, not a live input or performance PASS.
