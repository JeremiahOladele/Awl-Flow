# Taskbar / dock plan — D077

Status: **D1 authorized in slices under D079-D1. Stop after each slice.**

## D0 — icon and foreground-activation spike

No product dock code. On this machine, test icon extraction for a classic
Win32 app, a packaged/MSIX app, and Explorer/Terminal. Report the API actually
used per item (candidate paths: `IShellItemImageFactory`, package manifest
assets, `SHGetFileInfo`); output sizes at 96/120/144/192 DPI; alpha handling;
per-icon cost; bounded cache count/byte budget/eviction; and the proposed
handoff into the existing D2D strip chains. A test sheet may use only generated
or public-app icons and every image must receive privacy review.

Also test overlay-originated click-to-focus for normal, minimized, snapped and
other-virtual-desktop windows. Record the applicable Windows foreground rules
for a `WS_EX_NOACTIVATE` overlay. Do not change taskbar, registry, work area,
or display settings. Stop and report after D0.

## D1 — working dock slice (not yet authorized)

One always-visible, config-driven dock section attaches to the bottom edge;
test bottom and one other edge. No new animation. Content is config-pinned
apps plus event-driven eligible running windows, with D0 real icons, running
and active indicators. Define pinned entries in the single TOML config.

Click: focus a normal window; minimize an active one; restore a minimized one;
launch a pinned non-running app. No thumbnails, grouping, drag reorder, tray,
or notifications. Exclude Awl, hidden/cloaked/tool windows, fullscreen-yield
state, and Explorer taskbar. The dock pushes back from a revealed Explorer
taskbar using existing section push-back, clips and hit-tests with the shared
contour, captures its own clicks, and passes every other click through.

Strict gates are limited to input correctness, crashes, leaks, and idle
behavior (zero presents/commits after settle with before/after counters).
Visual acceptance is owner review. No new certification tooling and no
reference-comparator expansion beyond retaining the existing eight cases. One
adversarial review per checkpoint. One rendered HWND per monitor, no polling,
no personal titles in logs/evidence, and no Windows taskbar/registry/work-area
changes. Stop and report after D1.
