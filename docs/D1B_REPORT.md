# D1b running dock entries

## Frozen checks

- Running membership comes from existing tracker events. Hidden, cloaked,
  tool, shell/taskbar and own windows are excluded. Visible minimized
  windows remain running. The fullscreen-yield path suppresses the dock.
- An entry is drawn within the existing dock section clip on both renderer
  paths. Running and active indicators are distinct. No window text is read.
- A single worker processes the latest requested set. Cache storage is at
  most 128 entries and 2 MiB of premultiplied BGRA, with 64 px maximum extent
  and LRU eviction. Failed extraction and packaged processes show generated
  icons. No shell image retrieval runs on the renderer thread.
- Enabled workspace tests pass. Record native or live checks separately.

## Results

The configured dock displays windows in tracker creation order. Visible
minimized windows stay in the list. Each monitor uses the same running list,
limited by available section width or height. A short mark denotes a running
window and a wider mark denotes the foreground window. The renderer uses the
existing label-surface clip on GPU and the section contour clip on CPU.
Fullscreen uses the existing overlay-yield path. There are no entry actions.

One worker resolves process identity and extracts classic icons. It replaces
pending snapshots and discards obsolete results. The LRU keys are executable
path, physical size and frame theme. The worker requests a shared size based
on the highest startup monitor DPI, clamped to 64 px. The 2 MiB bound applies
to the worker cache payload. Pending and displayed snapshots hold shared pixel
references and transient D2D bitmaps are created for drawing. Generic icons
cover unresolved and packaged entries. An unchanged worker completion does
not request a render.

Enabled workspace tests passed. Explicit native offscreen readback verified
both icon marks and the outside sample on CPU and GPU with generated icons.
A separate native test extracted the public Explorer icon and found nonzero
alpha with zero channel-above-alpha violations. Premultiplication and cache
capacity/LRU tests passed.

Live WinEvent-to-dock updates, multi-monitor appearance, idle counters and
device-loss behavior with populated entries were not measured in this slice.
The eight visual comparisons were not rerun. Owner visual review remains open.
