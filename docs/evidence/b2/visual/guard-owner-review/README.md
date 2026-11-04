# Separate reference-plus-guard review

Current owner disposition (2026-11-04): **B2 DONE with accepted limits**. Four reviewed 96-DPI cases are (b) comparator artifacts; seven other numeric results remain open. Original FAIL metrics and thresholds are unchanged. [Classification and hairline counts](../OWNER_DISPOSITION.md). Earlier review wording below is historical.

All15 original failed results remain unchanged in raster2x-final and owner-review. These images use the explicitly approved geometry deviation with the original8x8 coverage and unchanged product limits. No convergence certification or renderer replacement. See labels for old-production/new-production policy detail rows.

| Case | Original | Reference plus guard | Remaining failed gates |
|---|---|---|---|
| [custom-margin-radius-96](custom-margin-radius-96.png) | FAIL | FAIL | window-0-top-left: {'iou': 0.994535519125683} |
| [overlap-reversed-creation-120](overlap-reversed-creation-120.png) | FAIL | FAIL | window-2-top-left: {'iou': 0.9770114942528736} |
| [overlap-reversed-creation-144](overlap-reversed-creation-144.png) | FAIL | PASS | None |
| [overlap-reversed-creation-192](overlap-reversed-creation-192.png) | FAIL | PASS | None |
| [overlap-stable-order-120](overlap-stable-order-120.png) | FAIL | FAIL | window-2-top-left: {'iou': 0.9770114942528736} |
| [overlap-stable-order-144](overlap-stable-order-144.png) | FAIL | PASS | None |
| [overlap-stable-order-192](overlap-stable-order-192.png) | FAIL | PASS | None |
| [taskbar-bottom-96](taskbar-bottom-96.png) | FAIL | FAIL | bottom-right: {'iou': 0.9132743362831859}; bottom-left: {'iou': 0.9169611307420494}; window-0-top-left: {'iou': 0.9537750385208013}; window-0-top-right: {'iou': 0.9521604938271605}; window-0-bottom-right: {'iou': 0.9132743362831859}; window-0-bottom-left: {'iou': 0.9169611307420494} |
| [two-half-monitor-windows-120](two-half-monitor-windows-120.png) | FAIL | FAIL | global {'iou': 0.9626865671641791}; top-right: {'iou': 0.9795918367346939}; bottom-right: {'iou': 0.9591836734693877}; window-0-top-right: {'iou': 0.9444444444444444}; window-0-bottom-right: {'iou': 0.8611111111111112}; window-1-top-left: {'iou': 0.9444444444444444}; window-1-top-right: {'iou': 0.9795918367346939}; window-1-bottom-right: {'iou': 0.9591836734693877}; window-1-bottom-left: {'iou': 0.8611111111111112} |
| [two-half-monitor-windows-144](two-half-monitor-windows-144.png) | FAIL | FAIL | global {'iou': 0.9827586206896551}; window-0-top-right: {'iou': 0.9615384615384616}; window-0-bottom-right: {'iou': 0.9230769230769231}; window-1-top-left: {'iou': 0.9615384615384616}; window-1-bottom-left: {'iou': 0.9230769230769231} |
| [two-half-monitor-windows-96](two-half-monitor-windows-96.png) | FAIL | FAIL | global {'iou': 0.09302325581395349}; topology; top-left: {'iou': 0.14285714285714285}; top-right: {'iou': 0.11428571428571428}; bottom-right: {'iou': 0.08571428571428572}; bottom-left: {'iou': 0.11428571428571428}; window-0-top-left: {'iou': 0.14285714285714285}; window-0-top-right: {'iou': 0}; window-0-bottom-right: {'iou': 0}; window-0-bottom-left: {'iou': 0.11428571428571428}; window-1-top-left: {'iou': 0}; window-1-top-right: {'iou': 0.11428571428571428}; window-1-bottom-right: {'iou': 0.08571428571428572}; window-1-bottom-left: {'iou': 0} |
| [workarea-normal-bounds-96](workarea-normal-bounds-96.png) | FAIL | FAIL | top-left: {'iou': 0.14285714285714285}; top-right: {'iou': 0.11428571428571428}; bottom-right: {'iou': 0.9907658881042911}; bottom-left: {'iou': 0.9918522542096686}; window-0-top-left: {'iou': 0.14285714285714285}; window-0-top-right: {'iou': 0.11428571428571428}; window-0-bottom-right: {'iou': 0.9890534449452673}; window-0-bottom-left: {'iou': 0.9903412749517064} |
| [workarea-plus-taskbar-120](workarea-plus-taskbar-120.png) | FAIL | FAIL | global {'iou': 0.9613899613899614}; top-right: {'iou': 0.9795918367346939}; bottom-right: {'iou': 0.9125}; bottom-left: {'iou': 0.9753086419753086}; window-0-top-right: {'iou': 0.9795918367346939}; window-0-bottom-right: {'iou': 0.8823529411764706}; window-0-bottom-left: {'iou': 0.9615384615384616}; window-1-top-left: {'iou': 0.9615384615384616}; window-1-top-right: {'iou': 0.8823529411764706}; window-1-bottom-right: {'iou': 0.9125}; window-1-bottom-left: {'iou': 0.9753086419753086} |
| [workarea-plus-taskbar-144](workarea-plus-taskbar-144.png) | FAIL | FAIL | global {'iou': 0.9819277108433735}; bottom-right: {'iou': 0.9619047619047619}; bottom-left: {'iou': 0.9809523809523809}; window-0-bottom-right: {'iou': 0.9420289855072463}; window-0-bottom-left: {'iou': 0.9710144927536232}; window-1-top-left: {'iou': 0.9710144927536232}; window-1-top-right: {'iou': 0.9420289855072463}; window-1-bottom-right: {'iou': 0.9619047619047619}; window-1-bottom-left: {'iou': 0.9809523809523809} |
| [workarea-plus-taskbar-96](workarea-plus-taskbar-96.png) | FAIL | FAIL | global {'iou': 0.09302325581395349}; topology; top-left: {'iou': 0.14285714285714285}; top-right: {'iou': 0.11428571428571428}; bottom-right: {'iou': 0.058823529411764705}; bottom-left: {'iou': 0.0784313725490196}; window-0-top-left: {'iou': 0.14285714285714285}; window-0-top-right: {'iou': 0.11428571428571428}; window-0-bottom-right: {'iou': 0}; window-0-bottom-left: {'iou': 0}; window-1-top-left: {'iou': 0}; window-1-top-right: {'iou': 0}; window-1-bottom-right: {'iou': 0.058823529411764705}; window-1-bottom-left: {'iou': 0.0784313725490196} |

## custom-margin-radius-96

![custom-margin-radius-96](custom-margin-radius-96.png)

[Original failure](../owner-review/custom-margin-radius-96.png) · [Unchanged guard metrics](../reference-plus-guard/custom-margin-radius-96/metrics.json)

## overlap-reversed-creation-120

![overlap-reversed-creation-120](overlap-reversed-creation-120.png)

[Original failure](../owner-review/overlap-reversed-creation-120.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-reversed-creation-120/metrics.json)

## overlap-reversed-creation-144

![overlap-reversed-creation-144](overlap-reversed-creation-144.png)

[Original failure](../owner-review/overlap-reversed-creation-144.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-reversed-creation-144/metrics.json)

## overlap-reversed-creation-192

![overlap-reversed-creation-192](overlap-reversed-creation-192.png)

[Original failure](../owner-review/overlap-reversed-creation-192.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-reversed-creation-192/metrics.json)

## overlap-stable-order-120

![overlap-stable-order-120](overlap-stable-order-120.png)

[Original failure](../owner-review/overlap-stable-order-120.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-stable-order-120/metrics.json)

## overlap-stable-order-144

![overlap-stable-order-144](overlap-stable-order-144.png)

[Original failure](../owner-review/overlap-stable-order-144.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-stable-order-144/metrics.json)

## overlap-stable-order-192

![overlap-stable-order-192](overlap-stable-order-192.png)

[Original failure](../owner-review/overlap-stable-order-192.png) · [Unchanged guard metrics](../reference-plus-guard/overlap-stable-order-192/metrics.json)

## taskbar-bottom-96

![taskbar-bottom-96](taskbar-bottom-96.png)

[Original failure](../owner-review/taskbar-bottom-96.png) · [Unchanged guard metrics](../reference-plus-guard/taskbar-bottom-96/metrics.json)

## two-half-monitor-windows-120

![two-half-monitor-windows-120](two-half-monitor-windows-120.png)

[Original failure](../owner-review/two-half-monitor-windows-120.png) · [Unchanged guard metrics](../reference-plus-guard/two-half-monitor-windows-120/metrics.json)

## two-half-monitor-windows-144

![two-half-monitor-windows-144](two-half-monitor-windows-144.png)

[Original failure](../owner-review/two-half-monitor-windows-144.png) · [Unchanged guard metrics](../reference-plus-guard/two-half-monitor-windows-144/metrics.json)

## two-half-monitor-windows-96

![two-half-monitor-windows-96](two-half-monitor-windows-96.png)

[Original failure](../owner-review/two-half-monitor-windows-96.png) · [Unchanged guard metrics](../reference-plus-guard/two-half-monitor-windows-96/metrics.json)

## workarea-normal-bounds-96

![workarea-normal-bounds-96](workarea-normal-bounds-96.png)

[Original failure](../owner-review/workarea-normal-bounds-96.png) · [Unchanged guard metrics](../reference-plus-guard/workarea-normal-bounds-96/metrics.json)

## workarea-plus-taskbar-120

![workarea-plus-taskbar-120](workarea-plus-taskbar-120.png)

[Original failure](../owner-review/workarea-plus-taskbar-120.png) · [Unchanged guard metrics](../reference-plus-guard/workarea-plus-taskbar-120/metrics.json)

## workarea-plus-taskbar-144

![workarea-plus-taskbar-144](workarea-plus-taskbar-144.png)

[Original failure](../owner-review/workarea-plus-taskbar-144.png) · [Unchanged guard metrics](../reference-plus-guard/workarea-plus-taskbar-144/metrics.json)

## workarea-plus-taskbar-96

![workarea-plus-taskbar-96](workarea-plus-taskbar-96.png)

[Original failure](../owner-review/workarea-plus-taskbar-96.png) · [Unchanged guard metrics](../reference-plus-guard/workarea-plus-taskbar-96/metrics.json)
