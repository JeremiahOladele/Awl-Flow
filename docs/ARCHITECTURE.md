# Awl architecture

Updated: 2026-11-04. B2 accepted DONE with documented limits (D062). B3 authorized; scope reconciliation started under D063 before product implementation. Historical authorization wording below is superseded by these decisions.


## 1. Constraints and scope

Awl is a Rust Windows 11 shell with a macOS-inspired visual style and extensive shell customization. Its Taskbar, Start Menu, bar, drawers, popouts and Widgets belong to one continuous frame per monitor. Use the `windows` crate for OS interfaces. Draw Direct2D/DirectWrite content into DXGI flip-model swap chains attached to DirectComposition visuals. Use compositor motion where expressible; the B-series compares bounded raster coverage with transition-scoped vsync-paced field contours.

No egui, iced, slint, Tauri, Electron, WebView, WPF, WinUI, managed runtime, or idle polling. Motion policy is **no work while idle**, rather than a blanket ban on application drawing during transitions. Outside finite transitions, per-frame drawing is allowed only while an audio visualizer is visible and audio is playing. Built-in behavior is compiled into a single self-contained `Awl.exe`, depending only on Windows system components. Rust dependencies are linked into it; release packaging must verify no redistributable runtime or application DLL is required. User-installed ZIP assets and declarative extensions are optional external content; native executable plugins are deferred until the core shell works and receive a separate review.

Initially run alongside Explorer as a normal, unelevated desktop application. Do not modify shell registration or terminate Explorer. Replacing the login shell is the last phase.

Approved baseline: Windows 11 build 22621 or later, x64 first. Solid tinted frame rendering is the default. Acrylic is an optional experiment and does not block Phase 1. ARM64 is a later native build.

Target near-zero idle CPU. Owner timeboxed B2 closeout replaces the old approximate10–40MiB memory comparison with measured results and a proposed64MiB steady core-shell working-set budget (D055); this is not a memory PASS. These are acceptance targets to measure, not current achievements. Track private committed memory and working set separately, report all Awl helper processes, and report GPU allocations independently. Start with bounded caches and surface-sized buffers; do not allocate full desktop textures for narrow bars.

## 2. Proposed Cargo workspace

| Path / crate | Responsibility | Allowed internal dependencies |
| --- | --- | --- |
| `apps/awl` / `awl` | Only shipped binary; startup, composition root, command modes, shutdown | All implementation crates |
| `crates/core` / `awl-core` | Typed events, IDs, immutable state snapshots, actions, generation numbers | None |
| `crates/platform` / `awl-platform` | Win32 windows, COM lifecycle, hooks, monitors, DPI, OS service adapters, process/IPC primitives | core |
| `crates/render` / `awl-render` | D3D11/DXGI/D2D/DWrite/DComposition resources, materials, visual animation | core, platform |
| `crates/ui` / `awl-ui` | Retained tree, measure/arrange, input/focus, scrolling, semantics, drawing commands | core; renderer consumed through an interface |
| `crates/config` / `awl-config` | Schema, validation, migrations, effective settings and change plans | core |
| `crates/packages` / `awl-packages` | ZIP validation, manifests, content hashes, transactional installation | core |
| `crates/plugins` / `awl-plugins` | Declarative extension validation and registered slots/actions | core, packages; no executable host now |
| `crates/plugin-api` / `awl-plugin-api` (deferred) | Future C ABI and bounded IPC contract; create only after native-plugin approval | core; no renderer or shell handles |
| `crates/wallpaper` / `awl-wallpaper` | Wallpaper Engine adapter, palette derivation, source health | core, platform |
| `crates/shell` / `awl-shell` | Taskbar/Start/Topbar/Widgets models and real OS actions | core, platform, ui |
| `crates/update` / `awl-update` | Signed channel manifests, download, staging, rollback | core, platform, packages |

Keep the graph acyclic. UI emits typed render commands; render implements their consumer without UI importing concrete GPU objects. Configuration and packages contain data, not HWNDs or COM pointers. `awl` wires adapters to interfaces and owns lifecycle. Small crates are boundaries, not separate shipping DLLs. Enable only required `windows` features, pin dependency versions and commit Cargo.lock when code begins.

Historical checkpoint 1a created only crates with actual implemented responsibilities: `awl`, core geometry, initial frame config, platform window/region lifetime, and rendering. UI/packages/plugins/wallpaper/shell/update crates are not empty scaffolds; they will be added only when their authorized work starts. The 1a config implements frame edge/thickness/radius and solid color only, read once from `--config` or the embedded baseline; production location/hot reload and broader schema remain future work. No retained controls, service data or panels are claimed in 1a.

Concentrate unsafe code in OS, rendering, and ABI boundaries. Use RAII for handles, COM objects, hooks, appbars, and overlapped operations. Never unwind across Win32 callbacks or a plugin ABI. Document ownership, apartment, pointer lifetime, and thread requirements at every unsafe boundary.

## 3. Events, threads, and shell state

One UI/OS thread owns HWNDs, the retained tree, and presentation resources. Initialize its COM apartment explicitly. At rest, block in `GetMessageW`; dispatch normal messages and bounded `WM_APP` work notifications. While a transition or eligible visualizer is active, use a message-aware blocking wait on graphics pacing and messages, unregistering pacing on completion/cancellation. Background workers block on overlapped I/O/completions or explicit jobs; coalesce notifications so one queued wake drains a bounded batch. No permanent render loop or general scheduler waking every few milliseconds.

Register shell hooks and narrowly scoped `SetWinEventHook` subscriptions for window creation/destruction, foreground, visibility, title, and relevant state changes. Use out-of-context hooks and ignore Awl's own windows. Callbacks only enqueue identifiers; resolve current state later, tolerate destroyed/reused HWNDs and callback reentrancy. Subscribe before a one-time startup enumeration and reconcile buffered events. Enumeration is also permitted after a known event loss or Explorer restart, never as an idle scan. Out-of-context hooks require a pumping thread. [Microsoft: SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook)

Providers subscribe to OS notifications for power, audio, network, media, display, and session changes where supported. Start Menu indexing uses directory notifications and an initial real application scan. If a provider lacks a usable notification mechanism, document it as unavailable pending review rather than add polling. A visible clock may schedule a single waitable deadline for its next displayed time unit; disable deadlines when hidden. Such semantic deadlines, config write settling, and active-operation timeouts never drive animation.

Frame work-area reservation and fullscreen behavior are specified in section 4A. Explorer remains operational during coexistence. [Microsoft: ABM_NEW](https://learn.microsoft.com/en-us/windows/win32/shell/abm-new)

Treat external windows as unreliable: never block the UI on cross-process messaging, and use bounded queries where unavoidable. Launch/activate/minimize actions obey Windows foreground restrictions and surface failures. A custom taskbar does not automatically provide Explorer's notification-area protocol, jump lists, virtual desktops, or taskbar extensions; each requires a separate implementation and gate. No claim of full shell parity until those capabilities are inventoried and verified.

## 4. Rendering and real materials

Pipeline:

```text
OS/input/config event -> state diff -> layout/paint invalidation
  -> DirectWrite text layouts + Direct2D draw commands
  -> D2D target bitmap wrapping DXGI back buffer (shared D3D11 device)
  -> Present1 on composition swap chain
  -> IDCompositionVisual.SetContent -> HWND composition target -> Commit
  -> DWM composition and compositor animation
```

Create a BGRA-capable D3D11 hardware device, obtain its DXGI device, and create the D2D device/context from it. Share device-level resources across windows where possible. Use premultiplied BGRA8 alpha, two buffers initially, single-sample buffers, `DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL`, and `DXGI_SCALING_STRETCH` with `CreateSwapChainForComposition`. Attach each chain to its visual. Present only when content changes; commit tree/property changes together. Dirty-rectangle presentation is an optimization after correctness. [Microsoft: composition swap chains](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgifactory2-createswapchainforcomposition), [Microsoft: D2D device contexts](https://learn.microsoft.com/en-us/windows/win32/direct2d/devices-and-device-contexts)

Use strip/panel-sized chains within the single monitor visual tree, as detailed in section 4A. Rasterize static subtrees once; use DirectComposition animation curves where they express the desired outline accurately. B0 supersedes that historical comparison with coverage raster versus contour extraction in section 4A. Interruptions must retain a coherent hit-test state. [Microsoft: IDCompositionAnimation](https://learn.microsoft.com/en-us/windows/win32/api/dcompanimation/nn-dcompanimation-idcompositionanimation)

Solid wallpaper-tinted frame/panel fill is the default material. Separately experiment with documented `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)` on a rectangular panel. Windows 11 maps this material to Desktop Acrylic; Mica is distinct from live backdrop blur. These attributes require build 22621. DWM controls material behavior; custom blur radius and exact tint are not promised. [Microsoft: system backdrop types](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type)

The exact interaction between HWND redirection styles, client-area transparency, clipping, and DWM material must be established experimentally. A full-monitor backdrop may affect the entire desktop hole, so it is not the default. A panel-sized experimental HWND may be used solely to isolate the optional material test; it does not authorize independent production popout windows. Do not assume `WS_EX_NOREDIRECTIONBITMAP` works with acrylic. Do not adopt undocumented `SetWindowCompositionAttribute`, WinUI or Windows.UI.Composition. A blur of Awl's own pixels is insufficient. Record failure/limitations of the experiment separately; they do not block the solid-frame Phase 1 gate.

Respect system transparency/accessibility policy. When Windows disables material, use an explicitly labeled opaque accessibility mode; never report it as acrylic. Validate true blur using moving high-contrast content behind Awl and video evidence.

On resize/DPI change, release target/back-buffer references, resize buffers, recreate target bitmaps, relayout and redraw. On device loss, discard GPU resources and rebuild from CPU state on an event-driven recovery path; repeated failure exposes a diagnostic and stops retry spinning. Suspend presentations when hidden or session-locked; restore on notification. Bound icon/text/bitmap caches with eviction and free unused popup buffers.

## 4A. Procedural border: B0 contract and feasibility

The owner's pasted direction supersedes the remaining 1b–1d plan. [awl-border-mockup.html](../design/awl-border-mockup.html) is the geometry/behavior reference; the earlier design/DESIGN_BRIEF.md supplied visual context (currently absent; no link or current inspection claimed). The supplied Downloads HTML was copied byte-for-byte into design; SHA-256 is 907BF05A720165BB1FBAAB2B9415A43778599AA91662B857337F6B0B38781A24. Its complete script was read. Browser inspection is BLOCKED: the browser tool rejected the local file URL protocol. No browser screenshot/interaction is claimed and no alternate route was attempted.

[archived BORDER_SYSTEM.md](archive/BORDER_SYSTEM.md) is a competing, unverified workspace document, not an implementation authority. Its square-root fillet, 60% pointer-follow, threshold detach, maximized-only carving, per-monitor full texture and 34/22-pixel defaults conflict with the owner's direction. This B0 contract supersedes those descriptions. Accepted 1a source was restored exactly from33934b0436a27dbce06a8f1605cf7342152867db and its unchanged tests/release build passed before B1 edits; [restoration evidence](evidence/b1/restoration/README.md). The competing document is archived with a superseded/unverified header. Git history/reflogs show no other committed implementation; unreachable source snapshots only include an earlier1a logging variant, not this competing border implementation.

### Perimeter and field

One nonactivating overlay HWND per physical monitor, one DirectComposition root and one immutable geometry generation. DIPs are monitor-local; transform DWM physical screen bounds into that monitor's DIPs, accounting for negative origins. A clockwise closed perimeter starts at the top-left: top left-to-right, right top-to-bottom, bottom right-to-left, left bottom-to-top. P = 2(W + H). Keep the full loop by default, with uniform thickness.

A gap removes an interval centered at center_pct with width_pct of P. Normalize seam wrapping, split at the seam, union overlapping cuts, then take their complement and split surviving spans at screen corners. Width zero disables a gap; width 100 removes the loop. Touching gaps merge; no tiny span is silently dropped merely because the reference skips spans shorter than 2 DIPs.

Use the reference rounded-box distance and polynomial smooth minimum: for k > 0, h = max(k - abs(a-b), 0)/k and smin(a,b,k) = min(a,b) - h*h*k/4; k = 0 uses min. Smooth maximum is -smin(-a,-b,k). Negative means inside. Preserve operation order: smooth-union border pieces; smooth-subtract inflated real-window boxes from that border; combine the screen-edge end-fillet branch; smooth-union sections with the carved border; take the minimum of the fillet and section branches. Screen-edge distance is min(x,y,W-x,H-y). End k = min(end_fillet, thickness-1), bounded below by zero. Clip the field to the physical monitor. No separately authored hit shape.

Defaults, all DIPs unless stated: thickness 26, inner_corner_radius 28, end_fillet 20, merge_blend_radius 40, snap_back_distance 90, border_box_corner_radius 14, section corner_radius 20, window_margin 14, window_smoothing 12, section_push_margin 14. The script additionally hardcodes window-box radius 18 and outward construction extents 60 for border/40 for attached sections; retain these as documented geometry constants for reference parity, approved under D026. The default tint remains solid; acrylic is an optional separate experiment.

The reference uses inner_corner_radius as the border-piece smooth-union coefficient, not an exact circular hole radius. Therefore literal circle-radius guarantees cannot be inferred from that parameter. Approved interpretation preserves reference semantics and measures the resulting contour; an exact-radius replacement would require an explicit geometry decision before B1. Smooth union is order-dependent; canonical order is surviving spans clockwise, sections in TOML order. Approved future B2 multi-window generalization subtracts eligible boxes in stable creation order, preserving that order until destruction; push target is the minimum clearance across overlapping windows. Test order sensitivity and document it rather than assert associativity.

### Sections, content and motion

An attached section has two endpoints, depth and corner radius, growing inward with concave joins and convex corners. Content clips to the section's visible contribution and the final union contour; text may not spill into a hole, gap or carved-away area. B3 must use real owned content and interaction, never fake system data. The labels/fake Notepad in the HTML are reference fixtures only.

Sample sections use GLOBAL perimeter percentages: Dashboard 8–20%, depth 150; Launcher 66–77%, depth 90; Media 36–44%, depth 130. At 960×540 these fall on top/bottom/right. At other aspect ratios a percentage can move edges. For edge-fixed layouts select edge-relative coordinates explicitly. A section crossing a corner is ambiguous: the script truncates its second endpoint to the first edge minus 1 DIP. D026 approves rejecting crossing-section configurations with an actionable error, allowing all four individual edges; gap wrapping remains supported. No silent truncation. Corner-spanning sections remain rejected when B3 implements sections.

Pointer capture follows the cursor at 1:1 displacement from home. Dragging switches to the free-blob geometry; compact smooth-min support forms a finite neck that pinches off crisply. No spring, rubber band or 60% follow. On release, Euclidean displacement < snap_back_distance triggers eased return to home; equality or farther stays detached. Moving a free blob near the border merges visually via the same field, without changing its logical home. Detached/dragged sections are exempt from window push.

Attached sections whose along-edge range intersects a margin-inflated window shrink their depth to clamped available inward clearance. For multiple windows use the tightest clearance. Reference factor .25 per 60-Hz frame becomes 1 - .75^(60*dt) so behavior does not accelerate at 120/144 Hz; snap return multiplier is .78^(60*dt). These are exponential easing, not springs. Report actual settling time: .25 has about 139 ms to 90% at 60 Hz, not a fixed 150-ms completion. Snap exactly to target when the reference .3-DIP depth/.4-DIP L1 offset tolerance is reached and disable pacing.

Follow real window bounds on each relevant location event; coalesce superseded bounds into the next active frame. Do not invent motion between unreported OS positions or smooth the bite so far behind a window that input is obstructed. The reference's maximize target interpolation is presentation behavior to assess against real OS transitions. "Continuous" is subject to actual event cadence; this is an unproven B2 gate.

### Window tracking and fullscreen

Register shell hooks plus narrowly scoped out-of-context SetWinEventHook for OBJID_WINDOW location/show/hide/destroy, minimize-start/end, foreground and relevant cloak/state changes. Subscribe before one startup enumeration and reconcile queued events. Callbacks enqueue window identity only; UI thread resolves bounds/visibility and compares against cached state. Store HWND with lifecycle identity to protect against reuse; remove destroyed records and unhook on exit.

Eligible windows are visible nonminimized top-level app windows with nonempty DWM extended frame bounds. Ignore Awl PID/window classes, desktop/shell windows (except the owner-approved Explorer taskbar retreat), tool windows, invisible or cloaked windows, and out-of-monitor/no-influence bounds. B2 treats Explorer primary/secondary taskbar rectangles as eligible retreat windows when frame.yield_to_taskbar=true (default); false opts out of this bite. Start/tray popouts remain separate coexistence handling. Never modify native taskbar settings. B1 parses this switch but has no window-tracking/retreat code; its runtime log explicitly marks behavior pending B2. Failed DWM queries are logged as unavailable; no fabricated bounds. Referenced APIs: [extended frame bounds/cloaking](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute), [hook delivery](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook), [event constants](https://learn.microsoft.com/en-us/windows/win32/winauto/event-constants).

Any eligible window within the influence margin carves the border, including normal windows. Work in a bounded neighborhood of the old/new bounds plus margins/blend support. Unchanged or irrelevant notifications do not wake rendering or rebuild regions. One reconciliation enumeration is allowed after explicit event loss or Explorer restart; no idle enumeration. Virtual-desktop changes must re-evaluate cloak/current-desktop eligibility on notifications. Reliability of these notifications, high-rate move/resize and Explorer recovery must be tested; no polling fallback is authorized.

A maximized app must remove border wherever it covers the monitor, including complete removal for a full-monitor rectangle. The actual Explorer work rectangle may leave a taskbar strip uncovered; report that distinction. Reference screen-edge fillet residual at zero distance needs B2 pixel validation: no unwanted residual Awl input band under a maximized app. Fullscreen coverage suppresses Awl rendering/input on covered monitors, cancels pacing/capture safely and restores on notification without stealing focus. Maximization alone applies the bite/push rules; fullscreen yield is a separate case. Behind-window/occlusion policy is not specified by the one-window mockup: proposed B2 baseline lets every eligible window contribute, even if another overlaps it, with explicit overlapping-window tests.

### Rendering and input candidates

| Approach | Native implementation and risks | Evidence required |
| --- | --- | --- |
| A: bounded coverage raster | Sample the single field into premultiplied BGRA buffers at physical-pixel resolution, upload via D2D into bounded composition chains. Use the same field to derive the OS region. Reference half-resolution bilinear enlargement is a separate baseline and blurs at HiDPI | Coverage generation/upload costs, alpha and fringe errors, footprint, cadence; no full-monitor buffer |
| B: marching-squares contour | Extract field zero contour with consistent saddle disambiguation and adaptive refinement; close/orient loops and holes. Fill D2D path and convert this SAME polygon to integer region runs/HRGN. Proposed first candidate, pending measurements | Max/p99 contour error, topology/pinch correctness, D2D seams, region build/install time, frame timing and idle/memory |
| C: optional GPU field shader | Native bounded D3D field coverage feeding required composition pipeline; CPU field/contour still needed for OS input | Only if A/B insufficient; include readback/synchronization and input costs, do not promise GPU hit regions |

This comparison replaces old compositor rectangle-clip/corner-filler versus spring-outline prototypes (D013). Rectangular compositor reveals cannot generally represent arbitrary polynomial bites/necks. Compositor transforms remain usable for cached rigid content, but do not excuse stale input regions. A/B refer to raster/contour implementations here, not the historical motion labels. Recommendation B is a hypothesis, never a measured result until B4. GPU candidate C is optional, not authorization for a different UI stack.

Prefer SetWindowRgn for cross-process click-through. Cache unchanged contour tiles; rebuild affected tiles while moving, then install the combined complete HWND region. SetWindowRgn does not expose a partial region update API, so total assembly/install cost must also be measured; bounded extraction alone is insufficient. Windows owns a successfully installed HRGN. [Microsoft: SetWindowRgn](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowrgn).

Render the zero contour with D2D AA; proposed input region is the same contour conservatively expanded by at most 1 physical pixel, with a measured ceiling of 2 physical pixels. This fringe is physical pixels, not scaled DIPs. No bounding-box input islands. Field-based section hit ownership respects visual order, clips and the current generation, including bridges; section priority must be documented/tested. Pointer capture may continue an already started drag across the hole; after release only the actual region captures new clicks.

Region installation and asynchronous composition are not inherently atomic. Install from the same generation presented and trace motion correspondence. A measurable hole/band mismatch beyond the fringe fails the gate. Compare documented layered-window alpha/styles only if they preserve DXGI/DComposition and selective input; visual alpha and HTTRANSPARENT alone are not cross-process guarantees. Multiple rendered HWNDs remain an owner-approved fallback only. If new-boundary click-through fails, STOP and present options.

### Surfaces, pacing and memory

Full-monitor HWND does not imply a full-monitor texture. Use bounded edge strips, corner/join tiles where needed, panel bounds and detached-blob bounds; include all blend support and 2 physical pixels of AA padding. Partition the final field coverage so overlapping chains never double-tint a neck. Move/reuse tiles and release dormant chains/caches. Wide sections can require a large panel texture: report actual bounds rather than pretend every frame fits 10–40 MiB.

Two BGRA buffers cost width*height*4*2 per chain before target/caches/driver overhead. For example four disjoint 26-pixel perimeter strips at 1600×900 allocate about 0.97 MiB at 100% before corners/panels; scaled strips and default deep panels add memory. Report actual GPU allocations, working set/private bytes and retained inactive resources, not this estimate as achievement.

Only relevant events or unfinished motion activate pacing. During finite motion use a message-aware graphics wait and display-vsync pacing, drawing only dirty chains with one monitor coordinator. Stop all waits/presents/contour/region work on settle, hide, lock or fullscreen; idle blocks in GetMessage. No sleep/timer/RAF loop. Per-frame drawing outside finite transitions is allowed only for a visible visualizer while audio is playing. Measure present intervals per chain and logical monitor frame; neither a frame-latency wait nor zero raster uploads alone proves refresh-rate motion.

### Work area and Explorer: superseding D014/D016/D018

Default work-area reservation is NONE: retreat accommodates real windows, so Awl does not register appbars or call SPI_SETWORKAREA. Explorer's existing reservation remains Windows-controlled; snapshot it and prove Awl leaves it unchanged. Optional reservation is future reviewed work, with restore/crash cleanup and helper-HWND experiments outside B1–B4; no current helper reservation gate.

Explorer taskbar retreat policy is DECIDED: include its rectangle in B2 eligible-window carving, controlled by frame.yield_to_taskbar=true by default. Leave its settings untouched: no ABM_SETSTATE, forced auto-hide, routine hiding/termination of Explorer or registry edits. The owner-authorized B2 Explorer-restart test is a separate recovery scenario, not a runtime policy. Previously researched visible/auto-hide/helper choices are historical alternatives, not a selected taskbar redesign. Its existing edge may conflict with the full loop: test reachability/Start/tray and document conflicts for owner review. B2 must prove the configured taskbar bite, visibility/auto-hide changes and reachability; no silent configured-edge removal or taskbar setting mutation. Fullscreen yield and regular-app retreat remain required.

### B0 review issues and evidence boundary

Feasibility unproven: efficient topology-changing contours/complete HRGN installation; atomic visual/input generation; high-rate real-window notification coverage; taskbar edge coexistence; full-monitor maximize edge residue; 10–40 MiB with deep panels. No fundamental impossibility has been established.

D026 approved semantics: smooth-union meaning of inner radius; window-box radius18; deterministic multi-window subtraction order/occlusion policy; explicit global/edge anchors; reject corner-crossing sections; finite validation/allocation bounds and legacy migration below. Node tools/gen-golden.js and reference-renderer.js now run the pinned original script under stubbed DOM/inert RAF and emit numeric/coverage artifacts, without a browser. Browser visual inspection remains blocked but is not needed for B1 reference generation; native video, unaided first-click and simultaneous mixed-DPI need owner evidence. The [subagent reports](evidence/subagents/README.md) distinguish original B0 plan reviews from B1 actual tests and open manual/independent-review issues. No B2–B4 tests or code are implied.

## 5. Retained UI, input, DPI, and accessibility

Each node has a stable ID, parent/children, style, bounds, clip, semantic role, interaction state and separate layout/paint/composition dirty flags. Measure/arrange in device-independent pixels, supporting row/column, padding, alignment, bounded grids and constrained overlays first. Persist no pixel-dependent coordinates as design settings. Virtualize large Start Menu lists and scroll content.

DirectWrite handles shaping, fallback, bidi, line breaking, measurement, caret positions and selection. Cache text layouts by text/style/DPI generation. Use grayscale text antialiasing on transparent surfaces where ClearType would introduce fringes. Native text input requires IME/TSF integration and tests with composed input, not just WM_CHAR.

Route pointer and keyboard events from Win32 to tree nodes with capture/target/bubble semantics. Hit-test against clips and transforms in reverse visual order. Keep keyboard focus independent of foreground activation; provide tab traversal, arrow navigation, Escape dismissal, access keys and visible focus. Support wheel, precision touchpad and pointer input. Expose UI Automation providers for roles, names, state, focus, invocation and text where applicable; verify using a screen reader. High contrast and reduced animation are first-class theme inputs.

Animated transforms complicate hit testing because CPU bounds can differ from compositor position. Section 4A requires the desktop hole to remain clickable throughout transitions. Commands use the current clipped geometry; section drag remains available through transitions. Do not freeze a section input island at its future bounds. Drag/interactive controls follow input-driven positions; region synchronization is part of the animation benchmark.

Embed Per-Monitor DPI Awareness v2 in the manifest before creating HWNDs. Handle `WM_DPICHANGED`, suggested rectangles, display topology changes, negative desktop coordinates and monitor removal. Use stable display identity where available, with a deterministic primary-monitor fallback and a diagnostic for unmatched selectors. Each monitor owns its surface instances and DPI. Test mixed DPI, portrait monitors, docking and sleep/resume. Proposed SDR sRGB UI needs explicit HDR display verification before HDR compatibility is claimed.

## 6. One configuration and hot reload

Production proposes UTF-8 TOML at `%LOCALAPPDATA%\Awl\awl.toml`, with an explicit `--config` path for portable use. It is the only authoritative user settings file. Logs, caches, package manifests, update journals and recovery backups are operational data, not additional settings layers. Do not use registry overrides or per-plugin configuration files. Store credentials, if eventually needed, in Windows Credential Manager with references in TOML.

Broader planned schema (B0 geometry extension below):

| Key | Contract |
| --- | --- |
| `schema_version` | Integer schema version, independent of app version |
| `shell` | Coexistence mode, startup preferences; shell replacement cannot be enabled through hot reload |
| `theme` | Solid tint by default; semantic palette with light/dark/contrast, clean UI font and display clock font with type scale, spacing/radii, easing and duration/settling bound (detachment uses no spring); wallpaper source/fallback policy |
| `frame` | Full-loop border field parameters, explicit anchor space, gaps/sections, fullscreen; reservation none by default |
| `monitors` | Named display selectors and overrides merged over global defaults |
| `taskbar`, `start_menu`, `topbar`, `widgets`, `dashboard`, `popouts`, `notifications`, `tray` | Enabled state, frame-relative anchors, monitor placement, dimensions in DIPs, ordered components/tabs, provider and history policies |
| `bindings` | Validated shortcuts mapped to typed Awl/OS actions |
| `packages` | Exact ID/version/content-hash pins for icon packs, templates and plugins |
| `plugins` | Enabled IDs, settings under each ID, explicit capability grants |
| `wallpaper_engine` | Enablement, installation path if needed, palette strategy, per-monitor policy |
| `updates` | Alpha/Beta/Release channel, check policy and installation preference |

Reject unknown fields outside explicitly namespaced plugin settings, duplicate IDs, invalid colors, unbounded dimensions, invalid action references, unsupported schema versions and incompatible package pins. Define constraints in a machine-readable schema when implementation begins. Every surface resolves tokens through the same theme snapshot. Precedence: built-in defaults -> file global values -> matching monitor override -> derived wallpaper tokens only where configured. Direct color overrides win over derived colors. No arbitrary scripts in config.

Replacing TOML changes the whole design when its referenced packages are installed. Missing dependencies cause a clear validation failure rather than a partly applied design. Exporting a template ZIP bundles the config and declared dependencies where licensing permits; import resolves/installs them before replacing the config. The single file cannot itself contain uninstalled binary assets.

Watch the containing directory with overlapped `ReadDirectoryChangesW`, covering both edits and editor rename/replace saves. Keep the watch armed; coalesce bursts using a one-shot settling deadline. On buffer overflow, rescan this directory once. Read a bounded snapshot off-thread, parse, migrate in memory, validate and prepare resources; re-check its content generation before application. An invalid or incomplete save retains the last good configuration and reports field-level errors. Sharing violations get a bounded event-triggered retry, not an endless loop. [Microsoft: ReadDirectoryChangesW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readdirectorychangesw)

Apply a validated change plan on the UI thread as one generation. Prepare all fallible resources first; preserve previous state and compensate appbar/OS changes on failure. Rendering, input and plugins must see a consistent generation. Superseded worker results are discarded. Revoke plugin capabilities before enabling a new generation. Restart-only changes are reported with the existing behavior retained. App-written config uses a flushed temporary file and atomic replacement on the same volume. Schema migration creates a recoverable backup and never silently downgrades newer files.


### Approved schema extension and B1 implementation boundary

Development binary is Awl-Rust-Dev.exe, with its own HWND classes/quit target/IPC identity and LOCALAPPDATA/Awl-Rust-Dev data, config, logs and caches. Never read/write/terminate the existing WPF Awl installation. Production can eventually ship Awl.exe; this does not merge development state with WPF.

Approved schema_version = 2 retains theme and the single file contract. B1 startup parser implements frame/theme/gaps and read-only schema1 migration; explicit section tables are rejected until B3, not displayed as placeholders. Geometry keys:

| Table | Keys/defaults |
| --- | --- |
| frame | border_thickness=26, inner_corner_radius=28, end_fillet=20, merge_blend_radius=40, snap_back_distance=90, border_box_corner_radius=14, window_margin=14, window_smoothing=12, window_corner_radius=18, section_push_margin=14, push_factor_60hz=.25, yield_to_taskbar=true, reservation="none" |
| [[gap]] | center_pct, width_pct: GLOBAL perimeter percentages, center100 aliases0 |
| [[section]] | unique id, coordinate_space="perimeter" or "edge", optional edge=top/right/bottom/left only for edge space, from_pct, to_pct, depth, corner_radius=20, content_id |
| theme | existing frame_color retained; material solid default |

In perimeter space percent is of total P; in edge space percent is of that edge clockwise (bottom/right-to-left, left/bottom-to-top). Do not use edge plus global percentage implicitly. The example Dashboard/Launcher/Media definitions use perimeter space, not edge-relative8–20/66–77/36–44. Content IDs bind actual registered content; unknown IDs reject config when that capability exists, never instantiate placeholder panels.

Approved validation bounds before allocation: config<=1 MiB; <=64 gaps/64 sections per monitor; finite numeric values only; thickness>1 and <=256 DIPs; radii/blends/margins/snap 0..512; depth>0 and <=monitor inward dimension; percentages0..100; gap widths0..100; sections nonzero, nonwrapping and within ONE edge; configured nominal radius<=min(nominal box half-extents). Approved safety ceilings: 64 MiB total chain buffers per monitor, 262144 contour vertices per monitor and 4096 tracked window records; failure ceilings, not memory targets. Push factor must be >0 and <=1. Reject excessive effective geometry before applying; runtime overflow must yield/clear affected overlay input and report failure rather than leave an invisible catcher. Zero radius/blend/margin/snap valid; negative values rejected. Overlapping gaps union; section overlaps merge in configured order, with deterministic input priority. Runtime pushed depth may reach zero although nominal depth must be positive. Proposed zero-depth state contributes no section interior/content/hit island; retain home/nominal depth so drag can restore a valid free blob. For other runtime-small boxes cap the effective radius to their half-extents, explicitly a departure from raw reference fixed-radius math. Freeze zero/near-zero fixtures separately for review; never evaluate inverted boxes or NaN. No tiny invalid spans or unchecked integer conversions. Bounds are B0 proposals to review, not claimed parser behavior.

Historical 1a required explicit schema_version=1. Treating versionless files as schema 1 is a proposed compatibility convention, not historical behavior. Do not silently reject, ignore or reinterpret legacy keys. Proposed tested migration: frame.thickness -> border_thickness; frame.radius -> inner_corner_radius; frame.bar_edge plus bar_thickness -> explicit full-edge section with that depth, preserving selected-edge intention; theme.frame_color unchanged. Legacy bar and new explicit equivalent fields cannot coexist ambiguously. Migration must report any difference between old analytic rounded-hole corners and the new smooth-union field, preview old/new geometry, and preserve the original file/backup. Exact pixel equivalence is not promised. B1 implements the approved migration now: the old selected bar becomes a static full-edge field extension with attached-section radius20/outward extent40/merge coefficient40. It has no placeholder content or B3 drag/push behavior. Historical1-DIP thickness is preserved for schema1 migration only; explicit schema2 still requires >1. Migration is in memory, logs changed smooth-union outlines and leaves the source file unchanged, so no rewrite/backup/export UI is claimed. Tests exercise all four legacy edges and the reference-derived33.6-DIP zero crossing of an8-DIP border with32-DIP bar. Per-edge bounded surfaces account for the extension. Nominal depth is not the final smooth-union zero depth.

B1 loads geometry from a file at startup and proves different designs by relaunch; strict full-schema hot reload remains planned Phase 3 work, unauthorized now. No live reload is claimed. Future transactional reload validates a whole generation before changing field, content, region or resources; invalid/partial saves retain the last good snapshot. Geometry-only Phase 1 config additions do not authorize packages/providers or the Phase 2 retained UI.

## 7. ZIP packages and safe extraction

Use standard ZIP containers with one root `manifest.toml`, a package-format version, kind (`plugin`, `icon-pack`, `template`), stable reverse-domain ID, display name, semantic version, compatible Awl/API/schema ranges, license, entry points, exact dependency pins, declared capabilities, and a sorted payload list with lengths and SHA-256 hashes. A detached signature is optional for local packages; trusted distribution requires signatures rooted in pinned publisher keys. Hashes detect corruption; they do not establish trust.

Kind-specific layout:

- Plugin (current): declarative component/tab/action definitions and settings schema with bounded assets; no executable entry point or scripts. Future native packages may use `bin/x86_64/plugin.dll` and an ABI version only after D008 is approved. No installer or post-install command.
- Icon pack: `icons/` raster PNG/ICO initially, plus logical icon-to-file mapping and supported scale sizes. Enforce decoded image limits. SVG needs a separately approved parser/rendering path before support.
- Template: `awl.toml`, dependency declarations and optional packaged dependencies verified by the same installer. Preview media is optional and never proves runtime behavior.

Install into `%LOCALAPPDATA%\Awl\packages\<id>\<version>\<hash>`. Retain imported ZIPs as source packages and treat extracted directories as immutable caches. A config pin activates one version; updates cannot mutate an active directory.

Extraction policy:

1. Bound the compressed input before parsing: proposed 64 MiB archive, 2,048 entries, 256 MiB total expanded data, 64 MiB per file, 100:1 compression ratio. Enforce limits while streaming, not only from claimed metadata. Bound image dimensions/decoded bytes and manifest size separately. Exceptions require revisiting policy.
2. Validate the manifest, ID grammar, exact file inventory and hashes. Reject encrypted archives, unsupported compression, duplicate entries and Windows case-insensitive collisions. Reject nested archives except declared template dependencies, with a single nesting level and aggregate budgets.
3. Reject absolute/UNC/drive-relative paths, traversal, both separator variants, NUL/control characters, ADS colons, reserved DOS names, trailing dots/spaces, invalid Windows names and overlong paths. Never trust a filename merely because ZIP calls it relative.
4. Accept regular files/directories only. Reject symlinks, hard links and reparse entries. Create a fresh staging directory under an Awl-owned root with restrictive ACLs. Resolve/check the final destination remains under that root, inspect parents for reparse points and use safe handles to prevent path substitution races. A string prefix comparison alone is insufficient.
5. Stream into newly created files without overwriting existing ones. Verify actual lengths, CRC and payload hashes; validate asset decoders under resource limits. Never load code while inspecting a package.
6. Commit by same-volume rename only after complete verification. Failed import removes only its verified staging directory. Interrupted installations remain inactive and are cleaned on the next startup. Uninstall affects only a verified package root and refuses in-use versions.

Installation is separate from activation. Templates cannot grant plugin permissions, select a weaker update trust policy, or trigger shell replacement. Installing native code requires a visible trust decision when that workflow is built.

## 8. Plugin runtime options and recommendation

Review outcome: **declarative extensions only now**. Native executable runtime D008 is deferred until the core shell works. The native design below records future options, not authorization, scheduled core work, or code to scaffold in Phase 1. Declarative packages use registered components/actions, validated bounded data, and Awl-owned rendering; they cannot run binaries, scripts or custom frame loops.

| Option | Benefits | Limitations / decision |
| --- | --- | --- |
| Declarative packages | Small memory footprint, retained UI controlled by Awl, no executable code | Recommended first extension tier; limited to registered components/actions |
| Native DLL in Awl process, stable C ABI | Lowest IPC overhead, native Rust/C compatibility | Reject for third-party plugins: crash, corruption and full user privileges affect the shell |
| Native DLL in isolated child process | Fits native-only rule; shell survives plugin faults; explicit IPC capabilities | Deferred future candidate; additional process RAM and sandbox engineering; not approved |
| Embedded Wasm interpreter/JIT | Capability-oriented guest APIs and execution limits | Not selected: adds an execution runtime contrary to the strict runtime rule; would require explicit architecture review |
| Lua/JS/.NET or web plugins | Existing ecosystems | Excluded by runtime/UI constraints |

`Awl.exe --plugin-host` loads a single native plugin in a separately launched process; no second host executable is shipped. Use a versioned C ABI with fixed-size integers, explicit buffer lengths, ABI-size negotiation, no Rust-layout objects, allocator crossing, raw shell pointers, HWNDs or COM interfaces. Parent/child communicate with length-bounded, versioned messages over an authenticated local pipe; verify the launched peer and restrict ACLs, handles and process role. Host mode never starts the normal shell.

Launch in AppContainer with minimum capabilities and a Job Object for lifetime/resource control, before loading the DLL. Expose only brokered package reads, plugin-owned storage, approved OS actions and subscription events. No raw file/network/process API in the Awl broker. The DLL still has native Windows APIs: a broker allowlist or Job Object alone is not a security sandbox. The AppContainer boundary, DLL dependencies, pipe access and package ACLs must be proven. Native executable plugins remain disabled if this gate fails. Unpackaged desktop applications can use AppContainer; Awl need not adopt MSIX or WinUI. [Microsoft: AppContainer apps](https://learn.microsoft.com/en-us/windows/msix/msix-container)

Plugins send bounded data and declarative node patches to registered slots; Awl renders and owns focus, text, themes and compositor animation. Validate node counts, strings, updates, generation numbers and action capabilities. Run blocking plugin work outside the UI process. Disconnect on invalid messages; contain hangs with active-call deadlines and process termination. Do not auto-restart in a crash loop. No plugin idle ticking. Measure total Awl process-tree memory; the 10–40 MiB target is not waived by moving allocations into children.

## 9. Wallpaper Engine integration research

Primary sources reviewed on 2026-10-12:

- The official CLI documents `getWallpaper` returning the current wallpaper path, including a selected monitor, and commands to select wallpapers/apply properties. It is a request/response interface, not a documented change subscription or palette feed. [Wallpaper Engine: Command Line Controls](https://help.wallpaperengine.io/en/functionality/cli.html)
- Wallpaper-authored properties are delivered to wallpaper scripts; this documentation does not define a universal external Awl color subscription. [Wallpaper Engine: User Properties](https://docs.wallpaperengine.io/en/web/customization/properties.html)
- RGB APIs expose color/image operations to supported LED hardware integrations. Their existence does not establish a public general-purpose external palette API for Awl. [Wallpaper Engine: RGB Hardware Support](https://docs.wallpaperengine.io/web/api/rgb)

Research conclusion: coexistence is feasible to investigate, but automatic color adaptation for every Wallpaper Engine wallpaper without polling is not yet established. No reverse-engineered SDK, undocumented desktop-window trick, or private config schema is approved as a stable dependency.

Approved v1 strategy and later research:

1. Keep Wallpaper Engine rendering untouched. Awl windows sit above wallpaper and coexist with Explorer; verify scene, video and web wallpapers, fullscreen pause and multiple monitors.
2. Approved v1 refresh triggers are **surface open, system settings-change message, and manual refresh**. On a trigger, coalesce requests and query `getWallpaper` once using direct process arguments, bounded stdout and a deadline. It identifies source content but does not provide live colors. Derive a bounded palette from an accessible preview/static image when available, or use an explicit per-wallpaper palette mapping in Awl's config. Label preview-derived palettes accurately. No repeated querying while a surface stays open; no extra startup/connect trigger is assumed.
3. Investigate a cooperating wallpaper/official integration that pushes palette-change events to a versioned Awl adapter. This is a feasibility experiment: transport availability, author participation and wallpaper-type coverage are unproven. Do not promise that wallpaper scripts can open an Awl named pipe. No WebView enters Awl even if a third-party wallpaper uses web technology.
4. Consider event-driven file observation only after verifying a stable, supported change artifact; Wallpaper Engine's private config file is not currently a contract. Screen capture is not the baseline: whole-desktop capture includes foreground apps, changes the palette incorrectly, and sustained capture threatens idle goals.

Phase 1 spike: log `WM_SETTINGCHANGE` (and relevant observed OS notifications) while changing scene/video/web wallpapers, properties, playlists, pause/resume and per-monitor assignments in Wallpaper Engine. Correlate timestamps and distinguish unrelated Windows notifications. Report positive and negative findings with Wallpaper Engine/OS versions; an incidental message is not a universal contract. Absence of a message is an acceptable research result and does not fail Phase 1 or v1. Surface-open/manual refresh remain supported triggers.

Normalize supplied colors, coalesce events, enforce readable foreground contrast, and derive semantic tokens rather than copying colors blindly. Retain a configured fallback/last accepted palette when disconnected. Per-monitor identity mapping and source availability must be explicit. Do not repeatedly query to detect changes. **V1 does not require fully event-driven universal adaptation.** Report actual trigger/type coverage; universal live adaptation is optional later research and cannot be claimed from manual refresh evidence.

## 9A. Phase 6 provider and interaction scope

All items below are scope, not implemented support. Native COM/WinRT OS service calls through `windows` do not introduce WinUI or a managed runtime. Package identity/capability requirements must be investigated before adopting APIs that conflict with portable single-exe delivery.

| Provider / surface | Planned real integration | Honest feasibility and acceptance evidence |
| --- | --- | --- |
| Notifications popout and history | Awl-originated notifications first; investigate Windows UserNotificationListener for other applications | Listener needs manifest capability and user permission; unpackaged feasibility and notification/action coverage unresolved. Own history cannot be called universal system history. Bound retention and verify arrival, dismissal, expansion, restart and denial with real notifications. [Microsoft: listener](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener) |
| Wi-Fi popout | Native WLAN queries/actions and `WlanRegisterNotification`; scan on open/manual request, not in idle loop | Test adapters absent/disabled, connection/auth failures and permission restrictions; scan results are real and timestamped. [Microsoft: WLAN callbacks](https://learn.microsoft.com/en-us/windows/win32/api/wlanapi/nc-wlanapi-wlan_notification_callback) |
| Bluetooth popout | Investigate native device/radio enumeration/watchers and pairing operations | Classic and LE coverage, radio toggles, permissions and pairing UI vary; test on real hardware and keep unsupported actions explicit. No repeated discovery while closed |
| Volume popout | Core Audio endpoint/session controls and callbacks; device-change subscription | Test volume/mute/device switches, absent endpoint and exclusive playback; never report a successful control without observing real state. [Microsoft: volume callback](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolumecallback) |
| Brightness popout | Investigate internal-display brightness provider; external displays use supported DDC/CI controls | Hardware support differs; external calls can block and must run off UI thread. Refresh on open/action/known notification only; unavailable on unsupported monitors. Physically verify rather than assume MCCS compliance. [Microsoft: monitor brightness](https://learn.microsoft.com/en-us/windows/win32/api/highlevelmonitorconfigurationapi/nf-highlevelmonitorconfigurationapi-getmonitorbrightness) |
| Battery popout | System power snapshot and power-setting notifications | Desktop without battery is unavailable, not 100%; test charging, discharge, saver and resume; validate device granularity before claiming per-battery estimates |
| Media controls / Media tab | Native GSMTC sessions, metadata/playback/timeline events, supported transport actions | Only participating apps expose sessions; action support and artwork vary. No per-frame progress redraw outside the visualizer exception; show event-derived timestamps. [Microsoft: Rust GSMTC projection](https://microsoft.github.io/windows-docs-rs/doc/windows/Media/Control/struct.GlobalSystemMediaTransportControlsSessionManager.html) |
| Dashboard drawer tabs | Dashboard, Media, Performance, Weather; declarative extension tabs | Performance counters/temperatures may require sampling or vendor APIs; no fabricated stats or implied sampling exemption. Start with event/on-open snapshots and mark live graphs unavailable pending policy review. Weather needs a real provider, network policy, caching and missing/offline states; no invented forecast. Tabs morph from frame and stop hidden work |
| Launcher / Start Menu | Real applications, favorites/hide/categories; `>` enters typed command mode | Commands use an allowlisted registry of real Awl/OS actions with arguments and error reporting; text does not silently execute arbitrary shell commands. Verify keyboard/IME, ordering, launch and failures. Shared phase 5 foundation; added command/category behavior verified in phase 6 |
| Tray host | Investigate third-party notification-area icon registration, callbacks, menus, version negotiation and restart recovery | `Shell_NotifyIcon` documents a sender API, not a ready-made alternate host or Explorer mirroring API. Full coexistence host feasibility is unresolved; do not scrape Explorer memory, fake icons, hijack its taskbar or label Awl-owned icons as a complete tray host. Separate gate needs real third-party apps and Explorer coexistence/restart. [Microsoft: Shell_NotifyIcon](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw) |
| Desktop widgets / edge audio visualizer | Frame-owned widget nodes; event-driven audio capture for visualizer | Verify desktop click-through separately. Sustained vsync presents only with visible visualizer and audio playing; stop on hide/stop/fullscreen/lock. Static clock deadlines are semantic updates, not an animation loop |

Each provider has its own status/evidence entry when work starts. A working drawer layout cannot mark unresolved tray/system-notification/live-stat integrations DONE. Unavailable integrations remain visible in progress records without fake UI data.

## 10. Versions, channels, and updates

Product version is `MAJOR.MINOR.PATCH`: major architecture/massive changes, minor significant feature or overhaul, patch bug fixes/tweaks. Begin at `0.0.0`; this is a project identifier, not a functioning release claim. Channel is distinct from version: Alpha uses `0.1.0-alpha.1`, Beta uses `0.1.0-beta.1`, Release uses `0.1.0`. Use SemVer precedence rather than lexical sorting. Promotion names the same reviewed source revision and retained evidence, with channel-specific release metadata.

Default checks occur on startup when policy permits or user request; no background idle polling. A scheduled check, if later requested, uses an explicit infrequent OS deadline, not a scan loop. Downloads and verification are asynchronous work. Installation requires an explicit restart action initially. Release never automatically consumes prereleases. Switching channel may offer a downgrade only with explicit compatibility warnings and a safe config restore path.

Each signed channel manifest specifies monotonically increasing metadata sequence, expiry, version, channel, architecture, minimum OS, config/package/API compatibility, payload URL, byte count, SHA-256 and release notes. Verify manifest against a pinned release key, then payload integrity and approved signer before activation. HTTPS alone is insufficient. Reject replay/expired metadata, unapproved key rotation, incompatible payloads and ambiguous channel/version pairs. Define signing/key rotation procedures before publishing any update.

Stage new versions side-by-side without overwriting the running image. A copy of the same verified `Awl.exe` runs `--update-helper`, waits for the parent exit, verifies parent/target paths, switches the active installation and restarts. No separately shipped updater or resident service. Keep the old executable and config backup until the new version completes startup/render/config health checks. Transaction journal permits recovery after power loss. Helpers exit after their operation and require no elevation for per-user installation.

Rollback preserves package pins and restores a schema-compatible config snapshot. A normal installer starts with Explorer present; updates in replacement-shell mode additionally need the final phase's independent recovery route. Test bad signatures, truncation, locked files, offline operation, incompatible schema, downgrade and interruption before updater completion.

## 11. Phased roadmap and evidence gates

1a remains DONE under owner-accepted partial evidence. B0 is APPROVED. B1 is DONE by owner acceptance (D041). B2 is accepted DONE with documented limits (D062). B3 is IN PROGRESS / NOT DONE (D067, D070). B4 onward and later phases remain unauthorized.

| Checkpoint | Deliverable | Verifiable gate and relevant independent roles |
| --- | --- | --- |
| B0 | Architecture, decisions, test procedures, progress and six independent test-plan reports | Documents reconcile owner behavior/old decisions, pin reference, list ambiguities and evidence limits; owner reviews before code |
| B1 | Full loop/gaps/fillets/radius driven by config | All four edges/corner-wrap gaps and schema 2 fixtures; approved read-only legacy migration works now; production golden/property tests, rendered crops, real click-through at every new boundary including fringe/unaided first click. Geometry, visual, input, performance-idle, adversarial roles |
| B2 | Real-window retreat and tracking | Real move/resize/maximize/restore/minimize/close/snap, overlap and notification filter tests, virtual desktop/Explorer recovery; no stale hooks/state or polling; maximize/input/fullscreen/taskbar reachability and unchanged work area. All six roles |
| B3 | Sections/content clipping/push | Actual owned content clipped to field, hit ownership/bridges, all edges, nominal/pushed/restored depth, detached exemption and multiple-window clearance. All six roles |
| B4 | Drag/detach/neck/snap and render comparison | Real capture/drag/release; finite crisp pinch-off, near/far/equality release, visual remerge, eased return; three runs of 20 comparable active trials per A/B candidate. Frame intervals/missed refresh, CPU/GPU/private/WS, contour/region build/install and peak texture measurements; marked 300s zero-present idle trace with positive control. Measured recommendation A/B, optionalC only if required. All six roles |

Stop/report after EACH checkpoint. DONE requires every relevant role PASS or explicit owner acceptance of listed open issues. A B0 plan PASS is never a B1–B4 runtime PASS. If cross-process input fails, stop immediately and present alternatives; multiple rendered HWNDs need owner approval.

Carry forward phase 1 compatibility/research without assuming they are implemented: monitor topology/change/resume and simultaneous mixed-DPI where hardware permits, fullscreen yield, Wallpaper Engine notification experiment (negative findings accepted), and optional rectangular-panel acrylic. Track these separately in PROGRESS and complete required ones before whole Phase 1 DONE; optional blur cannot block B1–B4. The owner superseded reservation gate, not idle/no-polling/native/monitor requirements. Sequenced 100%/125% evidence cannot substitute for topology or simultaneous mixed DPI.

| Phase | Deliverable | Verifiable exit gate |
| --- | --- | --- |
| 0 — Architecture | Original review and B0 accepted | B0 confirmed; B1 only authorized |
| 1 — Native feasibility | Historical 1a plus B1–B4 and carried compatibility/research | Checkpoint evidence above, zero idle presents/no polling, real window/input/motion and measured rendering recommendation; native self-contained build and honest unavailable hardware. Work area unchanged by default; no appbar requirement |
| 2 — UI foundation | Real layout, controls, text input, focus, scrolling, UIA | Meaningful layout/hit-test tests; actual editable Unicode/IME text, keyboard operation and screen-reader navigation; mixed-DPI screenshots; scrolling/transition input alignment and no idle pacing |
| 3 — Config and package foundation | Single config, atomic reload, template/icon imports | Valid replacement visibly redesigns live surfaces; invalid/partial saves preserve them; rename/overflow tests; migrations/rollback; malicious ZIP suite proves containment, bounds, collision and reparse rejection; no permissions silently granted |
| 4 — Taskbar in coexistence | Real running-window model, pins, activation, grouping and monitor placement | Real apps launch/close/minimize/restore/change titles/fullscreen across monitors; Explorer restart reconciles state; no default work-area mutation; optional reservation needs its own restore gate; screenshots plus hook trace show no idle enumeration |
| 5 — Start Menu | Real application discovery, search, launch and navigation | Installed Win32/packaged apps discovered with real metadata/icons; install/uninstall changes observed; keyboard/IME/search and launch evidence; missing/denied items handled; no mock results |
| 6 — Providers, drawer, launcher and tray research | Full provider list in section 9A: notifications/history; Wi-Fi/Bluetooth/volume/brightness/battery popouts; media; Dashboard/Media/Performance/Weather tabs; `>` launcher; tray host; widgets/visualizer | Verify each provider separately with real hardware/apps/services, denial, disconnect and error states; keyboard/UIA and frame morph evidence. Hidden work stops; visualizer presents cease on audio stop/hide. Tray and cross-app notifications need independent feasibility results; unsupported providers remain NOT STARTED or IN PROGRESS, never fake telemetry. Whole phase stays open while required integrations are unresolved |
| 7 — V1 wallpaper adaptation | Coexistence and palette refresh on approved triggers | Scene/video/web and per-monitor matrix covers surface-open, settings-message where observed, manual refresh, pause/stop and missing installation; real readable theme/fallback changes; idle trace has no query/capture loop. Universal automatic palette subscription is **not a v1 gate** |
| 8 — Declarative extensions | Validated package-defined components/tabs/actions | Real declarative package populates registered slots with real data; bounds, permissions, invalid definitions and config generation verified. Native runtime stays deferred until core shell works and a separate review approves D008; its sandbox gates in section 8 are future work |
| 9 — Alpha/Beta/Release delivery | Verified single-exe distribution and safe updater | Clean-machine launch, signed manifest/payload checks, promotion/channel ordering, interrupted upgrade and rollback demonstrated; regression evidence archived for each channel |
| 10 — Performance and compatibility gate | Whole application release candidate | Release build, 60-second warmup then 5-minute unchanged idle trace with semantic updates disabled: target <=0.1% CPU normalized across logical cores, no polling/pacing wakes and zero Awl presents; private bytes/working set reported with 10–40 MiB target. Separately measure ordinary clock/provider updates, active transitions and visible playing-audio visualizer. Repeat two mixed-DPI monitors, Wallpaper Engine active, resume, HDR, solid mode and declarative extensions. Missed targets stay open and require review |
| 11 — Replacement-shell mode, last | Opt-in shell installation and independent recovery | Disposable VM first; preserve exact prior shell setting, verified restore via Task Manager/Windows recovery with Awl absent or crashing; recovery launcher/watchdog uses same exe and blocking waits; logon/crash/update rollback restores Explorer and work area. Real-machine enablement only after user review of this evidence |

Performance results must specify wallpaper type, monitors/resolutions, enabled surfaces/plugins, hardware, OS build and sampling method. Separate Awl from Wallpaper Engine/DWM consumption; do not hide helper costs. Screenshots establish appearance, traces establish idle/animation behavior, and fault tests establish recovery. Until measurements exist, RAM and CPU remain targets.


## 12. Current review boundary

B1 is accepted DONE (D041); B2 is accepted DONE with documented limits (D062). B3 is IN PROGRESS / NOT DONE. B4 onward and later phases remain unauthorized. D026 is approved; runtime/manual evidence and unproven risks remain explicit in section4A and PROGRESS. D014/D016/D018 are superseded/amended in DECISIONS, old 1b work-area/helper plan removed. No multiple rendered HWNDs, taskbar settings changes, new native plugins or later-phase feature code are authorized. Reports/evidence: [PROGRESS.md](PROGRESS.md), [TESTING.md](TESTING.md).

### B1 measured geometry and visual protocol

Production field/contours are f64 DIPs and physical pixels respectively. Marching squares uses a1-physical-pixel lattice, actual-field edge bisection, deterministic loop closure, exact surface-bound clipping and early vertex/sample/chain allocation budgets. The same polygons fill Direct2D and feed GDI alternate-fill regions; integer rounding plus axial1px expansion is bounded by the documented2px fringe. Four disjoint bounded chains still use one HWND. Static startup presents only; no motion or real-window retreat is implemented.

The native diagnostic export writes actual D2D strip readback into raw BGRA evidence and exports the exact polygons. Geometric zero-contour distance is measured against the pinned original math on an independent0.25physicalpixel lattice with bisection. Comparing a50%-AA coverage contour to point-sampled field zero is not the same measurement: steep end-fillets show about0.55px in that diagnostic even when actual geometric error is about0.016px. Original failures/statistics are retained; frozen0.5px maximum/0.25px p99 geometry thresholds and all image/AA/IoU/topology thresholds remain unchanged. No browser is needed. Final results and provenance live under evidence/b1.

No final A/B performance selection: contour/region startup costs are substantial and have not passed a refresh-rate motion gate. B4 must compare raster/contours and optimize active geometry/region work, while retaining zero idle work.

## B1 shared boundary implementation and evidence

B1 constructs physical marching-squares contours from strictly negative raw-field occupancy intersected with the viewport. Viewport clipping contributes a boundary only where real field occupancy exists; treating screen-edge zero plateaus as filled produced ghost wedges and was corrected. Actual D2D and the native input region share the same polygons. GDI integer rounding can erase thin wedges, so the input region unions a direct floating-contour halo, not an expansion of the rounded polygon. Every added integer input point is within 2physicalpixels of a polygon segment; the result is clipped to monitor bounds, with empty contours remaining empty. 52 native readbacks verify no painted alpha pixel is excluded. This establishes static coverage, not moving-region timing or unaided pointer activation.

52 offscreen native cases pass unchanged contour/image/crop/topology thresholds. Shared contour JSON is pre-f32 D2D conversion (tested quantization below0.000125px); actual native raster readback is separately compared. Final executable byte-equivalence matches the frozen matrix. Original reference execution is Node-only, with no browser dependence. Owner accepted B1 DONE after physical first-click trials. B2 alone is authorized; later checkpoints remain unauthorized. See PROGRESS/TESTING for provenance, failures and exact reproduction.


### B2 implemented candidate and measured limits - 2026-10-16

The running product subscribes shell hooks and14 narrow out-of-context WinEvent hooks before its sole startup enumeration. A4096-entry queue preserves lifecycle ordering, coalesces only consecutive same-HWND location reports and flags loss for explicit reconciliation. Windows already present use owner-approved stable first-observed order; new lifetimes use observed creation-event order. PID/TID/process-birth checks and ordered destroy tombstones guard observed HWND reuse. Ordinary events requery relevant/known records without re-enumerating. Explorer restart and explicit event loss are the only reconciliation causes. Current-desktop API availability is logged; cloak filtering remains available if that COM query fails.

Application rectangles use DWM extended frame bounds. Explorer primary/secondary taskbars deliberately use GetWindowRect and the defaulttrue eligibility exception; invisible taskbars stay excluded. No settings or work-area mutation is part of the implementation. Full raw monitor coverage suppresses the frame completely; maximized rectangles also cut any residual field/screen-fillet coverage and post-fringe input region under their actual rectangles. This is an explicit maximize policy, distinct from ordinary rounded smooth subtraction.

Four disjoint flip chains remain under one rendered HWND per monitor. Field extraction is currently0.5physicalpixel with8 edge bisections, cached in128pixel contour tiles; unchanged polygons skip region installation and presents. Both live redraw and diagnostic export use the same2x D2D raster helper: draw existing physical polygons into one cached landscape strip-sized premultiplied bitmap, transpose vertical strips, and resolve by aligned linear sampling into ordinary1x chains. Scratch memory is reported once globally in addition to swap-chain bytes. It is not a full-monitor texture. The native region uses the same contour plus the documented2physicalpixel fringe, followed by opaque maximize exclusion. Region installation and compositor presentation are still separate operations, not an atomic transaction.

Fullscreen uses actual foreground/monitor coverage with borderless eligibility or the documented exclusive-D3D notification-state query. The dedicated real DXGI fixture has now demonstrated state3, suppression, restoration and preserved foreground PID. Microsoft provides no notification from SHQueryUserNotificationState itself, so mode-only transitions without other subscribed events remain an explicit coverage limit; no polling was added. Fullscreen hides the monitor overlay and suppresses its presents/input; recovery uses no-activate showing.

Native move/resize/maximize/restore/minimize/close and Explorer restart have scoped evidence; owner reports snap/virtual-desktop/first-click recovery works.84 actual D2D exports passed painted-pixel coverage against the base native region (9,690,941pixels, zero clipped), before the separately tested opaque-exclusion policy. Full static visual comparisons remain in progress. Active geometry/region costs remain substantial; no display-refresh motion claim is made. Measured quiet working set44.52MiB/private19.54MiB are observations, not a memory PASS/FAIL. Proposed core working-set target is64MiB. WPR policy failure prevented B2 ETW capture; the owner deferred definitive300-second marked idle with positive controls to B4. Visual numeric failures remain open for review. Sections, active-transition optimization/comparison, providers and later phases remain outside current authorization.


### B2 owner closeout adjustments — 2026-10-19

Production remains the manually tested2x strip raster. Experimental16x/A8/reference-certification code is retired to codex/b2-raster-experiments (e7dd9c1); no136case converged run and no further exact-half work. Known exact-half127/128 is an owner-accepted measurement limit, with all numeric product thresholds unchanged. Preserve all15old failed visual comparisons and their owner-review crops.

Record44.52MiB working set and19.54MiB private as measured results. Proposed single-monitor steady core-shell working-set target:64MiB; no target PASS. Additional monitor/panel/provider costs remain to be measured separately. Definitive300-second idle ETW with positive controls is deferred to B4 and owner capture. B2's short process sample and unchanged submission counters remain scoped evidence only.

D057's broad raw-rectangle proposal was not adopted. D058 below is the owner-approved bounded deviation. Original failed results remain exposed; none is relabeled. B2 is accepted DONE with limits (D062); B3 is IN PROGRESS; B4 remains unauthorized.


### Approved straight-edge rim guard — D058

The original screen-edge fillet could reintroduce a thin viewport rim after window subtraction. Remove only this straight-span contribution: for a real eligible window whose raw rectangle covers a monitor edge, project its raw endpoints a,b onto that edge and protect corner zones of radius r=min(configured window_corner_radius,raw half-width,raw half-height). Over [a+r,b-r], use a compact cubic smoothstep weight at each end, with taper=min(existing end-fillet cap,half the remaining span). No span or zero end-fillet means no guard. Do not clip endpoints to the monitor and invent new corner zones.

For each edge, take the maximum window guard weight. Replace only that edge's screen-fillet coefficient k by k*(1-weight), take the minimum of the four edge blends and retain the existing union branch. All-zero weights use the original single-minimum path exactly. The rounded-box window subtraction and its stable creation order are untouched. Radius18, window_margin and window_smoothing remain configurable; the guard adds no new setting, framebuffer or renderer. Existing maximized rectangle exclusion is unchanged. Ordinary windows receive no hard rectangular cut. The compact C1 taper preserves the existing rounded bite and cap zones; protected short corner remnants are intentional rather than a new rounding approximation.

This is explicitly reference PLUS guard, not a claim that the original reference changed. Original15FAILs and all thresholds are preserved. Separate23case results are12PASS/11FAIL (all8controls PASS), with11numerical failures still open, including two topology failures. See B2_REPORT.md and the two image indexes. B2 does not track arbitrary per-pixel window transparency or custom corner masks; it uses real bounds with the approved rounded geometric bite.
