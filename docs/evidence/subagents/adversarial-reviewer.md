# Adversarial reviewer independent report

## Final B1 independent audit, 2026-10-13

**PASS for the bounded B1 parser/geometry/source audit.** Fresh production runs passed 11 config adversarial tests and 5 geometry/parity tests; 161,040 oracle samples differ by at most approximately 2.84e-14 DIP under the 1e-9 tolerance. The legacy exactly-1-DIP migration finding is resolved, with a regression covering all four edge extensions, finite bounded contours and clear central opening. Shared polygon use, explicit two-physical-pixel input fringe, empty region safety, GDI ownership, sparse surfaces, allocation ceilings and blocking idle message handling were inspected. No new product defect was found. [Final scope, source hashes, raw output and limits](../b1/adversarial/README.md).

This PASS does not close unaided first-click focus, native visual output, ETW idle, owner manual evidence or other roles' open issues. No exhaustive fuzzer, GDI failure injection, repeated-rebuild leak experiment or UI automation was performed by this reviewer. B2 taskbar retreat remains unimplemented; B1 contains only its config switch and changes no Windows taskbar settings. Earlier findings below are historical and superseded where expressly repaired.

## B1 independent implementation pass

Production adversarial suite: **PASS, 10 tests**, including 2,048 deterministic parser byte mutations and every truncated fixture prefix. Source audit: **OPEN ISSUE** for historical schema-1 thickness exactly 1 DIP versus the approved schema-2 greater-than-1 bound. Full coverage, raw command output, repairs and acceptance limits: [B1 report](../b1/adversarial/README.md). This implementation pass supersedes the B0 NOT STARTED status for parser/geometry attacks only. Real UI, ETW and exhaustive fuzzing are not claimed by this role.

Date: 2026-10-12. Scope: B0 plan and evidence audit. Role: adversarial-reviewer, separate pass from geometry-parity.

**B0 adversarial audit: ISSUES FOUND; test-plan preparation complete. Runtime implementation review and fuzzing: NOT STARTED.** The issues below concern the documents observed at the start of this pass; the main B0 revision may address them. No product source was restored, no test/fuzzer was written or run, and no runtime PASS is claimed. B1–B4 remain untested.

## Observed evidence and scope defects

- `git status --short` shows tracked Cargo manifests/lockfile, Rust source, configuration, native manifest/build script and measurement tools deleted in the working tree. A current build, Clippy result or production implementation cannot be verified from this checkout. Do not reverse these pre-existing deletions as part of B0. Historical committed source/evidence remains distinct from a new build.
- The observed PROGRESS header asserted that a restarted perimeter/section/snap/window-carve implementation exists and that tests/Clippy pass. No matching source or command output was present in this review. Withdraw or explicitly mark those assertions as unverified; B-series runtime status must be NOT STARTED. Preserve accepted 1a as historical evidence rather than downgrading it or repurposing it.
- The observed `BORDER_SYSTEM.md` claims different fillet math, spring-like pointer following and detach threshold, maximized-only carving, asymmetric defaults and a per-monitor chain. It also states tests pass. Those claims conflict with the approved request and lack evidence for a current build. Supersede its authority clearly; do not treat the text as executable proof.
- Earlier D007 spring settings, D014 reservation experiments, D016 optional taskbar mutation and D018 rounded-hole input geometry need current-scope amendments without deleting their historical rationale. No taskbar setting change or reservation experiment is part of B0 or the new default. A rounded-hole-only region does not establish future field/contour parity.
- Reference HTML fake Notepad and label-only panels are reference illustrations, not evidence that native window tracking or live Dashboard/Launcher/Media content works. No screenshots of that mockup may be presented as native Awl output. The script continues requesting animation frames while idle even when its draw count is steady; that scheduling pattern cannot be copied into the native no-idle-work implementation.
- First-click focus was not isolated in accepted 1a because helper target activation assisted it. Any new claim needs a control path that does not activate the underlying application before the injected click. Repeating the old helper sequence cannot close that issue.

These are observed documentation/source-availability findings, not a claim that historical captured evidence was fabricated. The root revision should identify the authoritative B0 design and remove unsupported present-tense implementation statements.

## Future schema and migration attack plan

After B0 confirmation, audit the actual production parser and validator, then fuzz that entry point in a bounded subprocess harness. Start with valid baseline and historical 1a configurations, mutating one field and combinations. Minimize every crash/rejection inconsistency into a committed seed with exact bytes and command output. Never create a second permissive parser for test success.

Attack inputs include negative/zero thickness, NaN/infinity TOML floats, signed zero, extreme exponents, huge numeric values, integer conversion overflow, percentages outside range, center 0/100 equivalence, widths 0/100/greater-than-100, descending/wrapping intervals, touching/overlapping gaps and a completely removed border. Probe corner radius exceeding half-extents, blend/snap/window margins larger than the monitor, zero-depth/zero-width sections, endpoints outside selected edge, section wraps over several corners, windows with inverted/empty rectangles, negative desktop origins and DIP-to-pixel overflows.

Reject unknown keys/tags, duplicate keys, invalid tagged coordinate variants, duplicate/empty section IDs, unknown content IDs, malformed edge names, ambiguous global-versus-edge endpoint combinations and unsupported schema versions with actionable diagnostics. Include Unicode confusables, embedded controls, very long strings, large arrays and nested/deep documents. Strings identifying content must not become arbitrary file paths or code. If package paths are later authorized, path traversal belongs to the package validator separately.

Document hard bounds for input byte size, number of gaps/sections/windows, field extent, contour subdivisions/vertices and native region complexity before tests assume them. Bounds must account for legitimate large/mixed-DPI monitors; a resource budget must fail deterministically rather than hang or silently emit wrong geometry. Test conversions to Win32 signed physical coordinates and Win32 region calls explicitly.

Migration must preserve valid 1a keys with a tested mapping, or perform the reviewed tested migration. Reject conflicting old/new representations deterministically. Transactional reload must retain the last valid snapshot on invalid or partial writes, replace render/input state together on success and avoid a persistent settling timer. Hot reload is planned, not implemented merely because it is in a schema document.

## Geometry, contour and input adversarial cases

Cross-check the geometry role's scalar oracle against production, then attack topology independently: almost-touching gaps, tiny remaining spans, corner-crossing gaps at perimeter zero, coincident sections, huge overlapping blend neighborhoods, near-tangent window cuts, several overlapping windows, narrow islands, holes, zero-depth pushed sections and necks at pinch-off. Sweep perturbations around sign changes and segment endpoints. NaN/invalid bounds must never reach D2D, allocation lengths or `SetWindowRgn`.

Watch for marching-squares ambiguous cells, unclosed paths, inverted winding, contour self-intersections, lost holes/islands, unstable topology under subpixel motion and spurious full-screen input capture after an empty contour. Prove that window-region and D2D geometry consume the same immutable snapshot. Region replacement failure must retain a known-safe region or stop visibly with a diagnostic, never leave an invisible full-monitor click catcher. Test GDI region-handle ownership on success and failure, repeated rebuilds and shutdown.

Input probes must include both sides of actual fillet/gap/bite/neck curves, the documented AA fringe and detached sections. Distinguish border capture from section drag ownership in overlapping blends; exclude points within the allowed fringe when asserting exact sign equality. Reject a hidden fallback to event replay/forwarding or multiple rendered HWNDs without owner approval. Drag pointer capture is not an excuse to retain unrelated screen-wide input capture after release/cancel.

## Event, allocation and idle audit

Inspect callbacks and scheduling for `SetTimer`, sleep loops, permanent frame callbacks, polling threads, heartbeat scans, unconditional presents, hook-induced redraw loops, wall-clock easing tied to refresh rate and hidden busy waits. Relevant WinEvent callbacks must coalesce and compare actual snapshots; irrelevant/stale/reused HWND notifications must not trigger geometry work. Explorer restart, destruction and shutdown must release subscriptions/handles deterministically.

Audit bounded dirty-area rendering against actual texture/allocation dimensions. A full-monitor render target, CPU raster, intermediate field image or oversized detached surface violates the sparse-surface requirement even if a strip visual covers it. Count chain buffers, D2D caches, field grids, contour storage and GDI allocations, then correlate CPU/private memory/working set/GPU allocations with the performance role's measurements. Test pathological geometry against latency and allocation budgets, including many overlapping windows and rapid canceled drags.

Counter-only startup/shutdown equality is supporting evidence, not zero-present idle proof. Require a marked ETW interval, process/executable identity, trace settings and no lost-events condition; separate capture overhead and relevant window events. Verify absence of idle wakes, not merely absence of drawing. No first-click reliability, missed-refresh rate, memory target or topology claim may be inferred from compilation.

## Evidence and acceptance audit

For every future DONE claim, match the exact source revision, binary hash/path/PID, effective config, DPI/monitor/OS/GPU setup, test command, raw output and native screenshot/video/trace. Distinguish the new dev process/data directory from the owner's WPF Awl. Check screenshots for native provenance and preserve unsuccessful attempts; no synthetic labels, placeholder provider content, mocked window rectangles or golden images generated from production may masquerade as feature acceptance.

Each relevant role must have a fresh checkpoint verdict. PASS applies only to its measured scope; unavailable hardware stays UNAVAILABLE and requires the owner's explicit partial-evidence acceptance. Open issues require owner acceptance before a checkpoint becomes DONE. Do not carry this B0 preparation report forward as fuzzing or runtime PASS.

B1 review covers actual parser/migration bounds, ring/gap/contour/input and authorized implementation scope; B2 adds eligible window filtering/events and carve state; B3 adds clipped real content and push semantics; B4 adds drag/merge/return correctness, scheduling and measured costs. Seed corpus, minimized regressions, sanitizer/allocator diagnostics where available and precise failures belong with the checkpoint evidence. No fuzz results exist yet.

## Final B0 document consistency pass

Read the revised ARCHITECTURE, DECISIONS, TESTING and PROGRESS after the main B0 edits. The revision removes the unsupported restart/build claims, restores accepted historical 1a scope, confines current authorization to B0, supersedes the reservation/taskbar trials and contradictory border descriptions, records the actual three-agent/six-role arrangement, and explicitly distinguishes plans from measurements. Shared-field input, physical-pixel AA limits, sparse surfaces, owner-supplied first-click/mixed-DPI evidence and checkpoint stops are consistently stated. No accidental B1–B4 authorization or new runtime PASS was found.

Reported three specific clarifications to the root before finalization:

1. Nominal configuration radius bounds must be distinguished from a runtime section pushed to depth zero and then detached. The current general radius-after-construction rule could reject an approved runtime transition or silently alter the reference radius. Document finite collapsed-section semantics and test the resulting field/contour rather than apply nominal validation to transient state.
2. Legacy migration maps the asymmetric 1a bar to a full-edge section, while B1 precedes section implementation. Its staging must explicitly preserve working legacy behavior or disclose a reviewed unsupported-stage limitation; B1 cannot claim completed compatibility if migrated sections silently disappear.
3. Historical 1a config and parser inspected through Git require `schema_version = 1`. Supporting files without an explicit schema is a new proposed compatibility convention, not demonstrated historical parser behavior.

These are documentation clarifications pending the root's final repair/owner review; they are not runtime findings. **Final B0 adversarial plan verdict: PASS WITH LISTED ISSUES for preparation only.** Runtime implementation, fuzzing, boundary input, idle tracing and B-series acceptance remain NOT STARTED. Owner approval of B0 and the listed semantic proposals remains required before code.

### Repair verification

Re-read the repaired architecture schema section. The three findings now have explicit dispositions: radius validation applies to nominal geometry; zero-depth omission and effective runtime radius clamping are separately disclosed proposals departing from raw reference math; historical explicit schema 1 is distinguished from a proposed versionless-file convention; and the legacy-bar/B1 staging conflict requires an owner-approved exception or moving its compatibility gate before code. Concrete allocation/contour/window-record ceilings are also proposed rather than represented as achieved budgets. Reported one remaining roadmap wording adjustment so B1 does not imply completed legacy compatibility while that exception is pending.

The documentation findings are therefore resolved or openly gated for owner review, rather than concealed. **B0 documentation-plan verdict remains PASS WITH LISTED REVIEW ISSUES; no runtime verdict changes.** No code, fuzzer, test or runtime measurement was executed in this repair pass.

## Final B1 shared-contour halo follow-up, 2026-10-13

**PASS within final parser/geometry/region source and automated-test scope.** Independently reran 12 config attacks, 6 core tests and the enabled native GDI coverage test: 52 saved production D2D matrices, 7,971,794 painted pixels, zero clipped pixels. Reviewed strict-negative field occupancy versus inclusive viewport clipping, approved static legacy-section blending and direct two-physical-pixel integer-coordinate halo from shared floating contours. Current core/config/renderer/main match the frozen visual identity; only the region builder differs, and the fresh coverage test exercises it. Verified the visual summary has 52 PASS entries and the frozen binary matches its hash. [Detailed follow-up and fresh output with exact hashes](../b1/adversarial/README.md). No new product defect found in this scope. No UI, first-click, exhaustive outside-fringe scan, failure injection or ETW certification is claimed; those gates remain open.
