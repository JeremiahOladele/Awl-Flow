# B2 owner visual disposition

## Owner disposition — 2026-11-04

B2 accepted DONE with the limits in B2_REPORT.md. The four cases below are classified **(b) comparator artifacts** by owner visual review: both reference and production retain the same sub-pixel corner hairline with roughly a one-pixel offset; near-empty-mask IoU is not meaningful for that judgment. The unwanted long straight rims are gone. Automated FAIL results, metrics and thresholds remain unchanged. This disposition is acceptance, not a numeric PASS.

Corner hairline counts use alpha > 0 and 8-connected components wholly within a 32×32 physical-pixel screen-corner square. They count the complete disconnected corner components, not every painted pixel in the image. The JSON also retains all other components (including intended borders and non-corner hairlines), bounding boxes and source hashes. Alpha is on the 0–255 scale.

| Case | Reference pixels / maximum alpha | Production pixels / maximum alpha |
|---|---:|---:|
| two-half-monitor-windows-96 | 188 / 219 | 197 / 243 |
| workarea-plus-taskbar-96 | 178 / 219 | 185 / 243 |
| taskbar-bottom-96 | 84 / 219 | 85 / 239 |
| workarea-normal-bounds-96 | 94 / 219 | 100 / 243 |

[Reproducible component accounting](hairline-audit.json). No new rendering or polish was performed. Maximized-corner visibility is optional owner follow-up, not a B2 gate.

Seven other numeric failures remain open and accepted as limits of B2: overlap-stable-order-120, overlap-reversed-creation-120, two-half-monitor-windows-120/144, workarea-plus-taskbar-120/144, and custom-margin-radius-96. The stored results contain six at 120/144 DPI plus custom-margin-radius-96; the latter is not silently reclassified as one of the four reviewed artifacts. Their existing crop links and failing metrics remain visible.
