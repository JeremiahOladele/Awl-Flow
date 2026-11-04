# B3 interim report — stopped on live push-back timing

2026-11-04. **IN PROGRESS, not DONE.** B2 remains accepted DONE. B4 onward unauthorized. Product changes stopped after live timing failure under the owner's push-back stop rule; no geometry/input approach was replaced.

Implemented candidate: strict schema2 section tables with explicit edge/perimeter coordinates, duplicate/bounds/budget validation and corner-crossing rejection; attached rounded section fields merged in config order; multi-window minimum clearance and time-scaled easing; stable nominal-size strip surfaces; DirectWrite placeholder labels inside an antialiased section AND final-field contour mask; shared final contour feeds the native input region. No product content, drag/detach, taskbar setting changes or work-area reservation. `config/b3-sections.toml` contains the original mockup global-perimeter sample defaults; `config/awl.toml` remains the B2 default while this candidate is incomplete. Config reload remains unimplemented, as already documented.

Acceptance was recorded before tests in [B3_ACCEPTANCE.md](B3_ACCEPTANCE.md). Existing pinned-script VM/golden tools were extended with section configuration only; no new oracle/certification or threshold changes.

## Evidence and six role dispositions

| Role | Verdict | Evidence / limitations |
|---|---|---|
| Geometry | PASS bounded core | Seven independent tests, 44,550 samples/11 original-script cases; maximum error 2.84217e-14 <= 1e-9. All-edge push/recovery/minimum clearance, order, continuity and cache tests. [Report](evidence/b3/subagents/geometry.md). |
| Visual | PASS native label clipping; PASS bounded original-script comparison | 16 all-edge/DPI/depth native tests and separate final-field-hole test; [reviewed crop](evidence/b3/visual/label-clip-review.png). Eight bounded original-script reference/native comparisons completed before the stop: all eight pass the unchanged comparator gates, including topology. Labels disabled for those geometry comparisons; no expanded certification. Font currently uses 18 physical units at both DPIs: DIP font consistency remains open. [Report](evidence/b3/subagents/visual.md). |
| Input | PASS bounded region/observed maximized typing; owner-reported real capture/first click PASS; lifecycle OPEN | Native painted pixels covered by actual region; oversized label ink stays inside both clips within existing 2px fringe. Real maximize, edit click and typing marker observed. Helper activates target; unaided first click not claimed. Overlay is not exposed as targetable window by helper; owner manual section/first-click check requested. [Report](evidence/b3/subagents/input.md). |
| Window tracking | PASS bounded unit tests; OPEN B3 lifecycle matrix | Three independent eligibility/reach/DPI/taskbar tests; startup subscription/order retained. Live maximize/restore keeps enumeration1 and depth targets recover. Snap/desktop/Explorer restart not repeated for B3. [Report](evidence/b3/subagents/window-tracking.md). |
| Performance-idle | FAIL live response; definitive idle deferred | Active vsync pacing stops at exact target, then blocks in GetMessage; source behavior is not ETW proof. Live restore total work 790.541/861.690/745.240ms per update. No refresh/150ms response PASS, no new CPU/memory target PASS. Elevated ETW remains owner B4. [Report](evidence/b3/subagents/performance-idle.md). |
| Adversarial | PASS bounded tests/source review; OPEN final checkpoint | Five parser attacks including 2048 deterministic mutations plus three integration tests. Temporary COM-mask reference and stale-label skip fixed before live test. No final B3 acceptance. [Report](evidence/b3/subagents/adversarial.md). |

## Concrete blocker and options

Live executable SHA256 `CB4CC96E3A55A32549E88DC3F8964208FF7DA6F1F75E9A77A35BA16273CD7DA0`. [Raw live log](evidence/b3/runtime/live-motion.log): maximize reaches exact depths [0,0,0]; restore reaches [126,0,130] for the actual fixture/taskbar positions. Restored Dashboard nominal150 is correctly limited to126 by the fixture's real top140 minus margin14; Launcher is limited to0 by the taskbar. One startup enumeration; no polling fallback.

The first restore updates have contour times 715.336/794.750/677.517ms, region build 51.691/58.030/58.416ms and total work 790.541/861.690/745.240ms. Thus the correct analytic easing target does not produce the requested roughly150ms visual response. The default mathematical 90% response is133.40ms continuous, first qualifying60Hz sample150ms; actual rendering is much slower. Do not present the math tests as a live animation PASS. No optimization was attempted after discovering this failure.

1. Recommended: authorize a bounded B3 optimization of the existing shared-contour path: invalidate only section-influenced tiles, cache label clipping geometry, and rebuild the native region only for actual contour changes. Keep one HWND, renderer, field math and frozen acceptance metrics. Measure the same maximize/restore path before any further expansion; stop again if this cannot meet the intended response. These are proposed changes, not measured wins.
2. Alternatively, explicitly defer active-motion performance to B4 and accept B3 geometry/labels as limited only after the remaining input and visual checks. That changes checkpoint acceptance and requires owner direction; B3 is not marked DONE now.

No multiple-HWND or alternate geometry proposal is needed from the current evidence. No new oracle or hairline work. A negative-coordinate upward title drag was rejected by the helper before input; maximize/restore provided the actual recorded transition. The typing screenshot contains dedicated fixture text only and was reviewed before saving. The helper's transient maximize/restore screenshots were not saved as stable-state evidence.

## Owner manual result and final test state

Owner reports section capture and first-click typing work, but sections take full seconds to shrink/recover. This is owner-reported input PASS and confirmed performance FAIL, not a completed B3 gate. Root closed only the dev overlay and dedicated fixture gracefully after this report. Final workspace tests:65enabled PASS; strict all-target Clippy PASS. Explicit native label tests ran separately as documented.

Eight geometry-image cases (all four edges, attached96/pushed120) reused the original-script field and existing comparator with the invalid border-only empty-interior shortcut disabled and section crops added. All8PASS. Reports written before that bounded run remain chronological; this addendum records its completed outcome. Sixteen full source/native images were privacy-reviewed by root as a contact sheet; only generated geometry, no desktop/personal content. Other generated crops remain untracked pending individual review and are not part of the committed evidence.
