# B1 independent adversarial review

## Final independent audit, 2026-10-13

**Adversarial role: PASS within the tested B1 parser/geometry/source scope. No open product defect found in this pass.** Fresh commands against the current production tree passed all **11 configuration attacks and 5 geometry/parity tests**. [Raw output and exact source SHA256 hashes](tests-final-b1.txt) identify the reviewed files. The numeric oracle compared 161,040 samples at a 1e-9 DIP tolerance; the maximum absolute difference was approximately 2.84e-14 DIP. This independent rerun does not substitute for the visual, input or idle roles.

The previous schema-1 compatibility issue is repaired: exactly 1 DIP is permitted only for a migrated legacy bar, remains rejected for schema 2, and uses a zero fillet cap. The new production regression constructs finite, bounded contours, confirms the selected-edge extension on all four edges and confirms a clear central opening. The exact legacy pixel appearance is not preserved; migration remains the disclosed smooth-union mapping, in memory, without overwriting the input.

Reviewed the latest contour repair: field clipping classifies equality as occupied at the strip boundary, with bisection output clamped to the exact strip rectangle. D2D consumes the same contour loops as the native region. Win32 integer rounding plus one-pixel axis expansion is explicitly a conservative input fringe of at most two physical pixels. Empty geometry installs an empty region rather than a full-monitor input catcher. Intermediate HRGN ownership uses RAII; only successful SetWindowRgn transfers ownership. Region installation errors occur before showing the overlay and unwind its HWND. Native click logging is bounded to 1,024 entries and does not create a polling loop.

Normal rendering uses four bounded, nonoverlapping strip chains and streamed contour rows, with checked physical coordinate addition, extent, allocation, sample and vertex limits. Diagnostic offscreen export writes a full-monitor raw evidence file on disk, assembles bounded strip readbacks, and does not allocate a full-monitor GPU texture. At rest GetMessageW blocks; the sole normal presentation path is startup scene attachment, using Present1 with sync interval 1. No app-side recurring animation, timer or sleep loop was found in the inspected product source. No window retreat provider is implemented in B1. The taskbar switch is config only, with behavior explicitly pending B2; no taskbar settings call is present.

Acceptance limits remain: deterministic byte mutations are a smoke corpus, not exhaustive fuzzing; no GDI failure injection or repeated native rebuild leak test was executed. This role did not run UI automation, independently observe unaided first-click focus, or capture an idle ETW trace. Root-reported GUI checks and owner manual input are separate evidence. The historical restored-tree build/test evidence and superseded archived design are historical inputs, not fresh product feature evidence. B1 must not be marked DONE until its remaining input/performance/visual findings are resolved or explicitly accepted by the owner.

The material below is preserved as the earlier audit; its 10-test count and open compatibility finding are superseded by this final pass.

Date: 2026-10-12. Scope: production configuration parsing/migration, bounded geometry inputs and native region/source audit. This report is not UI, ETW or performance evidence.

**Automated adversarial suite: PASS, 10 tests. Review: OPEN ISSUE listed below.** Command: `cargo test -p awl-config --test adversarial`. Raw final output: [tests-final.txt](tests-final.txt). These tests call the production `Config::parse`, `Config::border_spec`, `BorderField::new` and `FrameGeometry::from_field`; no alternate parser or field implementation was written by this role.

Covered attacks:

- NaN/infinity, negatives and huge numbers across ten frame parameters; zero/one/oversized thickness; signed zero for optional radius/blend/margin settings.
- Unknown/duplicate/schema-mixing keys, unsupported versions, malformed taskbar switch and reservation mode. Actual schema-2 section definitions are rejected rather than accepted as unimplemented placeholders.
- Out-of-range/nonfinite gap values, missing/unknown gap fields, 64 accepted versus 65 rejected gaps, zero/full-perimeter/tiny gaps, and a configuration larger than 1 MiB.
- Malformed hex/Unicode colors, invalid monitor dimensions and physical-coordinate addition overflow.
- Actual legacy selected-edge extensions on all four edges: a point 24 DIPs inward is occupied and one 40 DIPs inward is clear for the historical 8/32/24 fixture. Migration reports its geometric difference and leaves the input untouched. Versionless compatibility and ambiguous legacy/new keys are tested.
- 2,048 deterministic single-byte ASCII mutations and every truncated baseline prefix cause no panic. This is a small mutation smoke test, not exhaustive fuzzing or a sanitizer result.
- `yield_to_taskbar` defaults true, accepts false and rejects numeric/string surrogates. This verifies configuration only; taskbar retreat is B2.

## Findings and repairs

An early audit found unchecked `outer.x + width` / `outer.y + height` in physical geometry. The implementation now rejects these overflows before construction; the regression test passes. Early test attempts encountered in-progress Rust float literal compile errors; no success was claimed until the actual compiled production suite completed.

The native region builds from the same production contour polygons used for rendering, rounds their coordinates and unions four one-pixel axis offsets. This is the documented conservative two-physical-pixel fringe. Empty polygons produce an empty region. GDI intermediate regions use RAII, and ownership transfers only after successful `SetWindowRgn`. Startup failures unwind owned HWNDs rather than leave an invisible overlay. Grid probes compare field sign with `PtInRegion` outside a three-pixel exclusion band; their sampled `WindowFromPoint` result is diagnostic, so grid success alone is not claimed as real cross-process click-through.

Source review found bounded strip buffers, streamed contour rows, contour sample/vertex ceilings and no full-monitor texture in normal border rendering. At rest the native loop blocks in `GetMessageW`; presentation is confined to explicit scene creation. These are source observations, not a zero-present ETW measurement. No system taskbar mutation, native window-retreat provider, mock shell content, periodic polling or permanently paced animation is introduced by the inspected B1 code.

## Open issue / acceptance boundary

Historical schema 1 allowed thickness exactly 1 DIP. Approved schema 2 requires thickness greater than 1 DIP, and the current migration applies that bound to legacy files. The accepted historical baseline (8 DIPs) migrates and renders successfully; a historical configuration using exactly 1 DIP is rejected. Root was notified. This compatibility edge needs an explicit disposition in the final migration documentation or a preserving implementation before claiming migration for every historically valid input. The source migration is in-memory, with a diagnostic; no on-disk rewritten file/backup or old/new preview UI is claimed.

Real input including the unaided first click, native visual readback, idle ETW evidence and owner manual first-click result belong to their separate roles. This report cannot mark those gates PASS, and source/test success cannot by itself mark B1 DONE.

## Final shared-contour halo follow-up, 2026-10-13

**PASS for this follow-up source/test scope; input and idle ETW remain open.** Independently reran current production suites: 12 config adversarial tests, 6 core parity/property tests, and the explicitly enabled native GDI region coverage test passed. The oracle contains 174,460 samples with maximum error approximately 2.84e-14 DIP against the 1e-9 limit. Native HRGNs rebuilt from all 52 saved production D2D matrices cover **7,971,794 nonzero-alpha pixels with zero clipped pixels**. [Fresh output, exit codes and exact source hashes](halo-final-audit.txt) supersede earlier counts. Coverage is not cross-process input or HWND compositor evidence.

Reviewed field occupancy separately from clipping: the raw field must be strictly negative, while the strip rectangle includes its zero boundary. This prevents the reference's zero screen-edge plateau becoming a filled corner island; origin-gap and full-gap regression cases now exercise it. Bisection uses that same predicate, clamping tiny numerical overshoot to exact strip bounds. D2D and input consume the same resulting polygons.

The new region builder retains its rounded GDI base and directly adds a halo from floating shared contour segments. Added integer hit-test coordinates must lie within two physical pixels of a segment; runs are unioned and clipped to HWND-local monitor bounds. This covers subpixel wedges lost by rounding and diagonal antialiasing. The two-pixel statement applies to integer hit-test coordinates relative to the floating contour, not every point of the unit square represented by a GDI pixel rectangle. Empty polygons still produce empty input. Successful install transfers ownership; construction or install failure retains RAII cleanup. No exhaustive outside-fringe scan or injected GDI failure was executed.

The legacy bar now uses the approved static attached-section shape: box radius 20 DIPs and smooth-union coefficient 40 DIPs, separately from border inner-corner smoothing. The 8/32/24 top fixture has the reference straight-edge crossing at 33.6 DIPs and is tested. Legacy exactly 1 DIP remains supported with zero fillet cap; schema 2 still rejects it. This is migrated reference geometry, not pixel-identical historical 1a appearance or B3 section content/drag behavior.

The visual summary has 52 entries and zero failures. Frozen visual binary target/b1-verified/Awl-Rust-Dev.exe hashes to 44CBCA47FB54AB84F3BCF8DBB26D1AB7035745C1935BAD6C1006CC4CC97D9246, matching identity.json. Current core (83CB076A...), config (98D9C616...), renderer (ED88466C...) and main (D6F3BB89...) match that recorded identity. Platform alone differs among these product files: current region builder F20985A5... versus the frozen matrix's earlier builder. The rendering/parity matrix therefore remains tied to unchanged source, and the fresh coverage test exercises the new region builder against those exact saved artifacts. Full hashes are in the raw audit. No production edit was made by this reviewer. No new product defect found within this scope; first-click/input and idle ETW remain separate gates.
