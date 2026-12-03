# B3 input role

Date: 2026-11-04. **PASS for bounded native region coverage; OPEN real cross-process input.** Read `docs/B3_ACCEPTANCE.md` before test execution. The initial inspection/plan below is retained; actual native test results and scope follow in the evidence section.

`Region::for_frame` creates the Win32 region from the same `FrameGeometry.polygons` used by Direct2D. It includes the existing contour halo capped at two physical pixels. This is the correct shared source for section capture and openings passing through; no extra rendered HWND should be introduced. Existing maximized-window exclusions are applied afterward and must remain included in evidence for pushed/maximized scenarios.

The current overlay callback records `WM_LBUTTONDOWN` and uses `MA_NOACTIVATE`. A final union region establishes native capture, but per-section ownership additionally requires a section-contribution test intersected with the final field. A point inside an uncarved section box but outside the visible final geometry must not be treated as section content. Placeholder labels do not authorize drag/detach behavior; that remains B4.

Planned bounded native tests: construct the production section field/geometry, call `Region::for_frame`, check representative inside-section, outside-section, concave join and pushed/restored locations, and reuse the native painted-pixel coverage check. These establish geometry/region consistency but do **not** prove cross-process input delivery or an unaided first click.

Real input cases require dedicated fixture/Notepad windows only: click/double-click/drag/scroll/focus in the opening and just outside section curves, clicks captured by sections, first click into an unfocused underlying window, and repeat after push/recovery. Report helper activation assistance explicitly and retain unsuccessful helper attempts as such. Root coordinates live automation; no concurrent computer-use input or desktop capture from this role. Stop and bring options to the owner if section click-through cannot be made correct with shared geometry.

No native region tests or real input have run for B3 in this role. No screenshots were taken. Root implementation/API is pending; privacy review must precede committing any future image. B2 input evidence is historical and is not relabeled as B3 evidence.

## Native shared-region evidence — 2026-11-04

**PASS for bounded native paint/region coverage; real cross-process input NOT TESTED.** The explicit native label test passed16 all-edge/DPI/depth cases, checking every nonzero-alpha pixel against `Region::for_frame` with zero misses. The separate opaque final-field-hole case checked3,036pixels at96DPI and4,959 at120DPI beyond the2px allowance: zero alpha and no region capture throughout. Logs: [label/region matrix](../label-input-native.txt), [final hole](../label-final-hole-native.txt).

These are actual Direct2D/DirectWrite offscreen exports and real GDI regions, with no HWND automation or desktop capture. They do not prove real focus, click-through, section click capture during motion, or first-click delivery to an unfocused process. No B3 live input was attempted in this role.

## Owner/root live follow-up

Owner reports section click capture and first-click typing work; manual PASS with severe multi-second shrink/recovery lag. Root observed real native maximize/edit click/type B3_MAXIMIZED_CLICK_THROUGH_PASS, restore targets recovered; helper activates target so root does not claim unaided first-click. See B3_REPORT.md.

## Conservative-motion region follow-up

After the owner-authorized input optimization, an explicit native test installed the actual nominal shared-contour region on an overlay, exported production paint at seven depth/reversal states on all four edges, and checked every alpha-positive pixel against the installed HWND region.818,270 checks produced zero misses; exact region membership was restored at settle. [Raw log](../input/motion-region-native.txt).

Verdict remains **PASS for generated native coverage, OPEN for physical motion input**. The earlier owner click PASS predates this conservative-motion policy. The superset intentionally captures some transparent area during motion; no claim of exact click-through or unaided first-click delivery while moving is made.
