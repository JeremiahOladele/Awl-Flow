# Animation performance repair — 2026-11-29

Frozen before timed comparison. Authorized bug repair: choppy search, hover details
and category expansion. Up to three bounded attempts. Use existing CPU geometry,
region, renderer and native tests; no new oracle, input superset, dependencies,
extra HWND, renderer adoption or threshold relaxation.

Baseline and candidate: identical synthetic1600x900/96DPI runtime sections, search,
compact app detail and category overflow, six intermediate growth states each;
warm native renderer/cache, same field samples and input coverage. Record existing
contour extraction, region-build/install, CPU work and present wait timing, plus
rebuilt tiles. Do not include compilation, startup, image export or setup in timing.
Performance gate: each path's median and p95 synchronous input preparation at least
50% lower than uncached baseline; report absolute frame work and60Hz16.67ms budget
honestly, without claiming smooth60Hz from relative improvement alone.

Correctness gates: cached/uncached polygons, label clips and input identical;
workspace/format pass; no crash on partial panel opening; stable4/5/4 lifecycle
where exercised, zero empty-root commits/position-only rebuilds, closed10s0/0;
CPU8/GPU8 legacy byte identity. Review synthetic previews if paint changes.
Fresh offline release in a NEW directory; retain previous builds/run commands.
Real physical smoothness and monitor refresh rates remain owner-run.


Attempt1 implementation (before timed comparison): reuse the existing per-monitor
contour cache in GPU input preparation. The same builder may omit CPU text masks
that native input never consumes; full render-frame APIs retain all masks and
must still match fresh label clips byte-for-byte. Compare input polygons and
native region coverage exactly against the unmodified full builder. Geometry
precision, sample spacing and topology checks remain unchanged.


Attempt1 failed only the targeted performance gate: search median318.275 ->143.907ms,
p95322.507 ->197.920ms. Detail181.091 ->71.639ms median;186.524 ->76.329ms p95.
Category316.898 ->150.883ms median;435.216 ->214.748ms p95. Input polygons,
full label clips and native region witnesses matched; idle0/0. No thresholds changed.

Attempt2: exact arithmetic short-circuits (axis-aligned hypot and smooth-min
operands whose weight is exactlyzero); original expressions retained for bitwise
unit equivalence. Native input halo uses a bounded2MiB bitmap for ordinary viewports,
with existing sparse storage above that cap; remove only exact collinear integer
vertices before GDI polygon filling. Original halo distance/fringe unchanged.
Native EqualRgn confirms equality with the original storage on ten panel states;
20,000 scalar cases match original expressions bit-for-bit. Re-run the same timed
gate unchanged. These are implementation/data-structure optimizations, not a new
geometry oracle. Dependency caches copied read-only into the NEW candidate directory;
no previous release executable copied or modified.


Attempt2 met the unchanged relative gate: search186.449 ->80.611ms median and
232.728 ->107.996ms p95; detail110.323 ->33.604ms median and122.053 ->38.451ms p95;
category158.552 ->78.072ms median and209.214 ->95.452ms p95. Still above60Hz budget.

Attempt3 (final bounded attempt): precompute section bounds through the same
geometry function when sections/depths/free poses change; preserve dynamic width/
height mutation semantics with an uncached fallback. Skip native region installation
only when window, extent, exact polygons and exclusions match; invalidate on device
recovery. Keep existing DwmFlush pacing and queue steady GPU strip presents without
an additional vertical-blank wait. Existing trace471 fast-work moving frames had
33.30ms median interval despite4.17ms CPU work,11.22ms present wait.

Additional pacing gate, frozen before candidate pacing measurement: dedicated
synthetic-window active loop, six warm-up frames plus24 measured frames, median
<=20ms and p95<=33.4ms. Record actual values; do not claim all animation frames meet
60Hz merely from this isolated pacing check. No display settings or real input.
Prepared/dynamic section samples match bit-for-bit across depth/free-pose changes.


Attempt3 met the unchanged relative preparation gate. Same-run uncached/candidate:
search153.399/71.279ms median,185.091/87.462ms p95;
detail95.278/28.514ms median,112.878/47.494ms p95;
category142.277/57.418ms median,158.551/72.984ms p95.
These are still above16.67ms. The uncached comparison also benefits from shared
exact arithmetic/preparation improvements, so this relative comparison is conservative.
Isolated active-loop pacing passed:16.639ms median,16.920ms p95,24 measured frames
following6 warmups. Existing owner fast-work trace median33.30ms is observational,
not a controlled old-binary pacing benchmark. Do not claim full-animation60Hz:
geometry-changing frames still incur substantial synchronous preparation.

## Proposed next checkpoint — NOT IMPLEMENTED / needs owner authorization

Three bounded attempts are used. A larger contour traversal change is proposed to
address the remaining fixed-grid extraction bottleneck rather than add a fourth fix.
Keep the same CPU f64 field,0.5px leaf grid, eight bisection steps, topology/budgets,
input fringe, exact polygon/label comparisons, one HWND and current GPU renderer.
Use adaptive uniform-sign pruning with the existing distance bounds, subdividing
uncertain cells to the existing leaf grid; process surviving leaf cells in the same
row order. For opaque discontinuities, prune only when rectangle membership is
uniform over the node. No asynchronous stale input or hidden input supersets.

Proposed memory cost: bounded memoized samples for one128px contour tile are about
1.1MB per worker (about4.4MB at the existing four-worker cap), plus bounded traversal
storage; existing surface/vertex/cell limits remain. Exact performance is unproven.
Acceptance would compare every resulting polygon/input region with the existing
extractor and require per-path native preparation within the60Hz budget, without
weakening image/input/idle gates. This is a concrete next-checkpoint proposal, not
approval to implement it. Current changes can be reviewed/run independently.


## Final three-attempt checkpoint result

Relative performance and correctness gates PASS; ORIGINAL CHOPPINESS NOT FULLY
RESOLVED. All three bounded attempts are used. No adaptive traversal implemented.
Current worst-case synthetic preparation remains47.494–87.462ms, above16.67ms.
Do not describe this as full60Hz or a completed animation-lag fix. Owner decision
needed for the proposed next checkpoint. Physical smoothness remains owner-run.

Final same-run timings (milliseconds):

| Path | Uncached median | Candidate median | Uncached p95 | Candidate p95 |
| --- | ---: | ---: | ---: | ---: |
| Search |153.399|71.279|185.091|87.462|
| Detail |95.278|28.514|112.878|47.494|
| Category overflow |142.277|57.418|158.551|72.984|

Content-only pacing:16.639ms median/16.920ms p95 in the isolated native active loop.
This does not include the expensive changing-geometry preparation above. Unchanged
geometry/native regions are reused; recovery invalidates the region reuse key.
Input-only frames omit unused text masks; complete render-frame labels/polygons
still match fresh preparation exactly. Fixed-grid field precision unchanged.

Workspace219 passed/0failed/88ignored; format/diff PASS. Native72 partial search/
controls states at96/120/144DPI retain exact input and four stable surfaces; no
rebuilds/empty commits and10s idle0/0. B4 three-DPI lifecycle4/5/4, two populated
swaps/case, no position-only rebuilds or empty commits.20,000 scalar comparisons
match original expressions bit-for-bit; prepared/dynamic bounds match after depth/
free-pose changes; native EqualRgn validates optimized/original region storage.
Eight generated panel frames reviewed at target/animation-panel-review/review.png.
No personal content, real app launches, injected keys or device setting writes.

Final offline release SHA256: 60AE3A1E73029B4B1DE27516E3DAAE7619DF9757AA4F10924242B5D728BE87A6.
CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL; unchanged baselines and matching receipt:
target/animation-legacy/receipt.json. Evidence: target/animation-attempt{1,2,3}.log;
animation-{math,region,prepared,pacing,workspace,format,diff,release,panel-regression,
b4,legacy}.log. Attempt1's only failed gate was the targeted performance bound;
attempt2/3 passed the same bound. Compile error in the new pacing test was fixed
by reusing the platform compositor helper; no dependencies added.

The candidate target directory was NEW. Only immutable dependency/build-cache
folders were copied from the previous release to reduce compilation time; the
previous product executable was not copied or altered. The proposed whole-release
copy/removal helper was automatically rejected before execution; copying only
cache directories completed safely with no deletions. Prior releases preserved.

Command Prompt (close previous Rust Awl with Ctrl+Alt+Shift+Q):

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\animation-input-cache-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/animation-input-cache-owner.log
~~~

## Reproduction commands

~~~cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/animation-input-cache-build
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/animation-input-cache-build auto_hide_tests::animation_input_preparation_baseline_and_candidate -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/animation-input-cache-build auto_hide_tests::animation_single_pacer -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/animation-input-cache-build auto_hide_tests::panel_open_contour_regression -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/animation-input-cache-build favorite_dock_tests::short_viewport_b4_surface_lifecycle -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/animation-input-cache-build/release/Awl-Rust-Dev.exe -Output target/animation-legacy
~~~

Pacing API references: [DwmFlush](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmflush)
and [Present synchronization](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-present).
The existing active-loop compositor wait remains; steady GPU strip presents use
sync0, followed by the existing single composition commit. No tearing flag,
refresh-rate/display setting, idle timer or renderer/device architecture is added.

## Files changed in this slice

- apps/awl/src/main.rs
- apps/awl/src/auto_hide_tests.rs
- crates/core/src/lib.rs
- crates/platform/src/lib.rs
- crates/render/src/lib.rs
- docs/ANIMATION_REPAIR.md (new)
- docs/HANDOFF.md
- docs/OWNER_VERIFICATION.md
- docs/PROGRESS.md
- docs/DECISIONS.md

Git remains read-only; earlier dirty changes/builds retained. Suggested commit:
`perf: cache exact animation input and remove redundant frame waits`

## Checkpoint 2: adaptive exact contour traversal — gates frozen 2026-12-01 before measurement

Owner request 2026-12-01: animation lag in every scene (search opening "in chunks", dock icons/borders, drawer). This authorizes the proposed next checkpoint above. Evidence before any change: the owner's desktop log (target/system-drawer-owner.log, release a1b0122) shows 239 geometry-changing frames. Total update time is 56.6 ms median and 140.1 ms p95; contour extraction is 47.8 ms median and 127.0 ms p95; region build+install is 2.8/11.1 ms; 28 median/55 p95 rebuilt tiles. 1–4 opaque window rectangles were present. Opaque rectangles disable today's row skipping, so every 0.5 px sample is evaluated.

Change (bug-fix slice, at most three bounded attempts):
- Replace per-row sample skipping with a 2D subdivision over the same 0.5 px sample grid. A node is filled with one sign only when the node is provably uniform:
  - entirely outside the tile band;
  - entirely inside an opaque rectangle;
  - or entirely clear of every opaque rectangle and inside the band, with |d(center)| > L × node radius, using the existing Lipschitz bound of the smooth field.
- Everything else subdivides to single samples. Cell processing, real-field bisection (8 steps), saddle handling, stitching order, budgets, input fringe, one HWND and the GPU renderer are unchanged. There is no asynchronous or superset input and no new dependency. Memory: one sign grid per tile worker (≤ about 70 KB per 128 px tile).

Frozen gates:
1. Exactness: for every fixture state below, the candidate polygons, strips and full label clips equal those from the unmodified extractor (kept selectable in tests only) exactly, and native region containment matches on a 5 px grid.
2. Performance on 1600×900 at 96 DPI with a warm cache: paths are search, detail, category overflow and drawer; each runs plain and with a covering maximized window plus its opaque rectangle; 6 intermediate states each. Synchronous input preparation (exact input frame plus region build/install) must have **p95 ≤ 16.67 ms per path and case**. Medians are reported. Total frame time is reported honestly; the physical feel stays owner-run.
3. Unchanged: workspace tests and format; existing native regressions (panel 72, staged detail 48, usage 342, B4 short viewport, drawer native 88, detail close); 10 s closed idle 0/0; CPU8/GPU8/pre-blur CPU8 byte identity; fresh offline release in a new directory.

No threshold, budget or precision change. If all three attempts miss gate 2, stop and report.

### Checkpoint 2 attempts 1–2 (exact extractor), recorded before attempt 3

Attempt 1 (2D uniform-sign subdivision with opaque-aware classification) and attempt 2 (fill the two always-outside sample rings; reuse shared-edge bisections) keep polygons, strips, labels and native regions exactly equal to the unmodified extractor at all 48 states. Gate 2 was still missed. After attempt 2, synchronous preparation in ms, median/p95: search 31.9/33.5 (covered 10.3/12.7 PASS); detail 14.9/17.9 (covered 12.6/15.2 PASS); category 28.0/31.3 (covered 24.0/26.8); drawer 34.1/51.2 (covered 18.2/20.0). Baseline before attempt 1: 29–165 ms medians. Region build alone is 6–14 ms in plain cases.

### Owner decision 2026-12-01 and attempt 3 gate (frozen before attempt 3 measurement)

The owner chose "draw first, input follows", explicitly reversing the 2026-11-28 "synchronous exact input during home UI motion" decision, **only while geometry is moving**.

While moving, the main thread draws from the GPU field and submits the exact input job (same `input_from_field_cached` plus the same `Region::for_frame` and opaque subtraction as the synchronous path) to the existing single latest-wins worker. The newest completion for the latest requested generation is installed during motion. Older completions are discarded by generation. No superset and no simplified region are used for live input. The final motion state's completion is exact; any later synchronous recompute supersedes older generations.

Attempt-3 gates, replacing gate 2 above for this attempt; gates 1 and 3 still apply:

- **2a.** Main-thread visual frame preparation (field, shader snapshot, scene update, job submission) has p95 ≤ 16.67 ms for every path and case of gate 2.
- **2b.** The worker's installed region for each step and the settled state equals the synchronous exact region (5 px containment grid); a stale generation is never installed.
- **2c.** Worker job time per step is reported (not gated). Physical feel stays owner-run.

### Attempt 3 result — 2026-12-01: gate 2a MISSED by the first-frame vsync wait; all correctness gates PASS

Three bounded attempts are used; checkpoint stopped and reported per AGENTS.md. Gate unchanged.

- 2a, main-thread visual frame (field, shader snapshot, scene update, live job submit): median **1.0–1.9 ms** in every path and case, from 29–165 ms. The frozen p95 over 6 frames is the single slowest frame, which is always the first frame after a scene attach. That frame is almost entirely present wait (vsync). Two runs: 3/8 then 6/8 cases pass; misses are 17.6–21.2 ms, of which 16.9–17.3 ms is present wait. Every non-first frame is 1.0–2.3 ms of work.
- 2b PASS: at every step and at settle, the live worker region equals the synchronous exact region (5 px grid) and its polygons equal the unmodified extractor's. The stale-generation acceptance rule is unit-tested.
- 2c: live worker job median 11–37 ms, max 72 ms. Input therefore trails the visible edge by about 1–4 frames during motion and is exact once the last job lands.
- Gate 1 PASS (identical outlines, 48 states). Gate 3 PASS: workspace 241/0/98, fmt; drawer native 88; panel 72; staged detail 48; usage 342; B4 short viewport; detail close; 10 s idle 0/0; CPU 8/8, GPU 8/8, pre-blur CPU 8/8. The old synchronous timing gate (2) still fails by design; that path now runs only when geometry is not moving.

Not tested: the real app loop's live install timing on the owner desktop, physical feel and refresh rates (owner-run). Release target/animation-lag-build/release/Awl-Rust-Dev.exe SHA-256 FDBF81777F079F45E58E4389815C51D421203BC7FE5F2CA16EA2E8546887E00B.
