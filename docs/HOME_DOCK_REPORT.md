# Left-rail Home dock

Owner authorizes left width 39 DIP (1.5 x 26) and a collapsible vertical
running-app dock near the top-left, leaving the absolute top free for a
future icon. Home is the only tab; categories, pin/reorder/grouping UI and
top-bar content are not included. This new dock scope supersedes the earlier
planning-only restriction for this specific feature; D1 owner gates stay open.

Frozen checks before implementation measurements: collapsed Home button,
expanded app-count-driven outer pill, nested Home pill, real running-window
icons/actions via existing D1 worker, bounded overflow navigation, original
shared border/input coverage, no new HWND/idle polling/crates/features, zero
position-only strip rebuilds during content updates, static idle zero
presents/commits, legacy eight images unchanged with their original configs.
Only fixture icons/shapes in evidence; no personal window titles/content.
Physical clicks and full-shell startup are owner-run (sandbox QuitHotkey
access-denied remains a known limitation). No unrun physical check is passed.

## Behavior and integration

Left rail is now 39 DIP (26 x 1.5); other edges remain 12 DIP. Fill remains
#080808 with the existing 1.5px, 14% white underlay. The Home dock starts
64 DIP below the monitor top, reserving that area without a placeholder icon.
A narrow rounded outer pill contains a smaller Home pill with a vector house.
Click Home to expand/collapse instantly downward. Height follows the current
number of eligible running windows; zero windows leaves Home alone. App
icons show the active entry with a background highlight.

When the list exceeds monitor height, up/down controls page through it;
no icon is silently discarded just because the rail is short. The existing
D1 request cap of 128 entries still applies. Multiple windows of one app
remain independent entries, preserving D1 click targets. Home is the sole
tab: no category assignments, game tab, pins, reorder or grouping added.

Runtime reuses RunningDock, its asynchronous icon worker, process/AUMID
identity resolution and existing focus/minimize/restore actions. Eligible
windows are visible, non-cloaked application windows, excluding shell,
taskbar, tools and the Rust overlay. Minimized eligible apps remain included.
Unresolved icons use the existing generic fallback. D1d hosted/minimized
package identity live cases remain open, not passed by this implementation.
No personal titles or content are logged or captured in fixture evidence.

The default config is a clean Home dock on the border, replacing its legacy
bottom dock. The optional b3-sections demo enables Home too, retaining its
old draggable sample sections. Explicit historical configs omit home_dock
and keep legacy behavior. Home requires a left rail at least 28 DIP wide;
the Home mode and old [dock] section are mutually exclusive. Expansion and
paging are runtime state, reset on restart, independently per monitor.

Paint and hit testing share Home layout rectangles within the existing left
border. GPU masks content by shared field coverage; CPU clips to the shared
path. Protected/fullscreen/window deformation follows existing frame policy.
The fixed dock is a control painted inside the rail, not a new detachable
B4 section. The future top-left icon and top bar are not implemented.

Pointer input uses the existing hardware-event filter. A press captures the
pointer; release outside or capture loss cancels. Capture releases/restores
prior focus before invoking an app action. A window-list revision change
between press/release rejects stale icon activation. App targets retain the
existing process-identity checks. Home painting is above other section labels,
matching its input priority. Dock label cache revisions include layout and
icon changes, so async icons and active state cannot remain stale.

Home/icon-only updates preserve exact regions and do not submit a new
contour job. All pill sizes fit existing bounded rail surfaces: no geometry
or scene-size rebuild as the list grows. Motion continues to use B4 fixed
allocations, populated swaps and conservative regions; no polling or extra
rendered HWND, crate or Cargo feature added.

## Verification

- 94 non-ignored workspace tests passed. Offline release rebuild and format
  check passed. Final app-capture/layer-order edits compiled in that release;
  the native fixture was rerun after paint-order changes.
- Two layout/state tests: collapse/expand, app-count height, top reservation,
  Home/app hit targets, overflow reachability for 128 windows, count shrink.
- Config checks: explicit Home opt-in, legacy fallback, shipped clean setup,
  minimum rail width and invalid flag type. Existing edge-width test updated
  to the owner-requested 39 DIP left rail.
- Native fixture: CPU/GPU, collapsed/expanded at 96/120 DPI, vector Home glyph
  visible and every painted pixel within the existing simplified input region.
  Twelve count/expand updates retain identical surface identities: zero strip
  rebuilds and zero empty-root commits.
- Marked ten-second native idle: presents 52 -> 52; commits 13 -> 13.
- Twenty injected renderer recovery trials pass across changing Home content
  states, including CPU fallback and GPU restoration. This is content-change
  fixture evidence, not owner real-mouse motion/full-shell certification.
- Logs: target/home-dock-workspace.log and target/home-dock-native.log.
- Preview target/home-dock-fixtures/preview.png was privacy-reviewed: synthetic
  colored fixture icons and shapes only. These are not the owner's live apps.
  Actual app icons populate from the D1 worker when the full shell is launched.

One manual adversarial pass reviewed stale index activation, release outside,
capture loss, foreground restoration before active-window minimization,
empty-list/shrink behavior, pagination bounds, label-cache invalidation,
paint/hit order, per-monitor renderer state and recovery restoration. Physical
mouse actions and real running-app population remain owner checks; no posted
mouse messages were used as evidence. Full-shell startup remains unavailable
in the sandbox due to the previously identified QuitHotkey::new access denial.

## Owner run and review

Close the previous Rust dev shell with Ctrl+Alt+Shift+Q, then from normal
PowerShell in the repository:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/home-dock-owner.log
```

Click Home, open/close dedicated test apps, check inactive-click focus,
active-click minimize, minimized-click restore, collapse/reopen, and cancel
a press by releasing outside or losing capture. Check navigation if the
list overflows. Verify the top 64 DIP remains free and the open desktop
passes through; B1's visible border band continues to capture clicks.
Send relevant home_dock_state/home_dock_click lines and observed results.
Earlier D1 and long idle owner checks remain open; this report does not close
them. No top-bar or category work has started.

Changed files:
- config/awl.toml
- config/b3-sections.toml
- crates/core/src/lib.rs
- crates/core/src/home_dock.rs (new)
- crates/config/src/lib.rs
- crates/config/tests/edge_thickness.rs
- crates/config/tests/home_dock.rs (new)
- crates/render/src/lib.rs
- crates/render/src/home.rs (new)
- apps/awl/src/main.rs
- apps/awl/src/dock.rs
- crates/platform/tests/home_dock.rs (new)
- docs/HOME_DOCK_REPORT.md (new)
- docs/PROGRESS.md
- docs/DECISIONS.md
- docs/TOPBAR_PLAN.md

Git was not run. Suggested commit: Add collapsible Home app dock to the wider left rail.
## Final release receipt

All eight retained legacy BGRA outputs are byte-identical with their original
configs (Home disabled there). No retained images/baselines were changed.
Receipt: target/home-dock-legacy-eight/receipt.json.
Final release SHA-256: 3fd33f7d050ac865ee7965b506fee2e270184670888bb26c86e632bcdf5c16bd.
Final native fixture passed after layering/capture review; native paint,
content surface reuse, idle counters and 20 recovery trials retained as
scoped evidence. Final Rust format check passed. No Git commands run.

## Superseding owner refinements - 2026-11-21

MOTION_POWER_REPORT.md supersedes the instant sizing/header-only background
and 39-DIP rail described above: left is 58.5 DIP, dock/icon scale unchanged,
both pills ease together and the inner Home pill encloses the app list.
A red power control and temporary taskbar guard are also implemented under
new explicit owner authorization. Earlier evidence remains historical.