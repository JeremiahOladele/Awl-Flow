# Awl architecture

Date: 2026-10-12. Status: revised design confirmed; Phase 1 only authorized, split into checkpoints 1a–1d with a report/stop after each. D005/D006/D007/D010 are approved; native plugins and phases 2 onward remain unauthorized. Implementation evidence and limitations live in PROGRESS.md; contracts here do not imply working features.

## 1. Constraints and scope

Awl is a Rust Windows 11 shell with a macOS-inspired visual style and extensive shell customization. Its Taskbar, Start Menu, bar, drawers, popouts and Widgets belong to one continuous frame per monitor. Use the `windows` crate for OS interfaces. Draw Direct2D/DirectWrite content into DXGI flip-model swap chains attached to DirectComposition visuals. Prefer compositor animation; Phase 1 compares it with transition-scoped vsync-paced outline drawing.

No egui, iced, slint, Tauri, Electron, WebView, WPF, WinUI, managed runtime, or idle polling. Motion policy is **no work while idle**, rather than a blanket ban on application drawing during transitions. Outside finite transitions, per-frame drawing is allowed only while an audio visualizer is visible and audio is playing. Built-in behavior is compiled into a single self-contained `Awl.exe`, depending only on Windows system components. Rust dependencies are linked into it; release packaging must verify no redistributable runtime or application DLL is required. User-installed ZIP assets and declarative extensions are optional external content; native executable plugins are deferred until the core shell works and receive a separate review.

Initially run alongside Explorer as a normal, unelevated desktop application. Do not modify shell registration or terminate Explorer. Replacing the login shell is the last phase.

Approved baseline: Windows 11 build 22621 or later, x64 first. Solid tinted frame rendering is the default. Acrylic is an optional experiment and does not block Phase 1. ARM64 is a later native build.

Target near-zero idle CPU and roughly 10–40 MiB RAM. These are acceptance targets to measure, not current achievements. Track private committed memory and working set separately, report all Awl helper processes, and report GPU allocations independently. Start with bounded caches and surface-sized buffers; do not allocate full desktop textures for narrow bars.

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

Checkpoint 1a creates only crates with actual implemented responsibilities: `awl`, core geometry, initial frame config, platform window/region lifetime, and rendering. UI/packages/plugins/wallpaper/shell/update crates are not empty scaffolds; they will be added only when their authorized work starts. The 1a config implements frame edge/thickness/radius and solid color only, read once from `--config` or the embedded baseline; production location/hot reload and broader schema remain future work. No retained controls, service data or panels are claimed in 1a.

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

Use strip/panel-sized chains within the single monitor visual tree, as detailed in section 4A. Rasterize static subtrees once; use DirectComposition animation curves where they express the desired outline accurately. Prototype both compositor reveal and transition-scoped D2D outline drawing before selecting the morph implementation. Interruptions must retain a coherent hit-test state. [Microsoft: IDCompositionAnimation](https://learn.microsoft.com/en-us/windows/win32/api/dcompanimation/nn-dcompanimation-idcompositionanimation)

Solid wallpaper-tinted frame/panel fill is the default material. Separately experiment with documented `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)` on a rectangular panel. Windows 11 maps this material to Desktop Acrylic; Mica is distinct from live backdrop blur. These attributes require build 22621. DWM controls material behavior; custom blur radius and exact tint are not promised. [Microsoft: system backdrop types](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type)

The exact interaction between HWND redirection styles, client-area transparency, clipping, and DWM material must be established experimentally. A full-monitor backdrop may affect the entire desktop hole, so it is not the default. A panel-sized experimental HWND may be used solely to isolate the optional material test; it does not authorize independent production popout windows. Do not assume `WS_EX_NOREDIRECTIONBITMAP` works with acrylic. Do not adopt undocumented `SetWindowCompositionAttribute`, WinUI or Windows.UI.Composition. A blur of Awl's own pixels is insufficient. Record failure/limitations of the experiment separately; they do not block the solid-frame Phase 1 gate.

Respect system transparency/accessibility policy. When Windows disables material, use an explicitly labeled opaque accessibility mode; never report it as acrylic. Validate true blur using moving high-contrast content behind Awl and video evidence.

On resize/DPI change, release target/back-buffer references, resize buffers, recreate target bitmaps, relayout and redraw. On device loss, discard GPU resources and rebuild from CPU state on an event-driven recovery path; repeated failure exposes a diagnostic and stops retry spinning. Suspend presentations when hidden or session-locked; restore on notification. Bound icon/text/bitmap caches with eviction and free unused popup buffers.

## 4A. Continuous monitor frame: geometry, input, motion and reservation

Design authority: [DESIGN_BRIEF.md](../design/DESIGN_BRIEF.md). All six reference images in `design/` were inspected. The four Caelestia-style references establish the frame, concave panel joins, dashboard tabs, launcher and icon popouts; the two old Awl images inform functionality and identity, not the new layout. References are inspiration only; copy no code or assets.

### Frame model

Create one borderless overlay HWND per monitor covering that monitor's physical rectangle, with one DirectComposition root. Panels are extensions in its visual tree, never independent floating production windows. A CPU `FrameGeometry` snapshot generates the outer contour, inner desktop hole and attached panel contours from config: `frame.bar_edge = top|left|bottom|right`, perimeter thickness, bar thickness, corner radius, density and dock style. Work in DIPs, then convert to monitor pixels once. Clamp radii to available spans and join panels with concave curves using the same radius/color system. Rotate logical edge/anchor coordinates to support all four bar edges without four unrelated layouts.

The dock is an attached edge bump by default; launcher grows from it, drawers from the selected edge, and popouts from their icon anchors. The optional detached pill specified in the brief is an explicit dock style drawn inside the same HWND, with its own input island; the continuous attached style remains default. Desktop clock/visualizer/widgets also inhabit this tree. Noninteractive desktop decoration must not silently make the central hole capture input: transparent decoration hit testing is a separate feasibility case, and stays unsupported if selective pass-through cannot be proven.

### Click-through options and Phase 1 test

| Option | Real behavior / advantages | Limitations and disposition |
| --- | --- | --- |
| Window region following frame (`SetWindowRgn`) | Region is the union of frame strips and current panel/pill areas, excluding desktop hole; gives the OS a shaped window rather than a monitor-sized input rectangle | Preferred candidate. Region coordinates are window-relative integer pixels; ownership transfers to Windows after success. Curve approximation, antialias clipping, shadow footprint, update cost and DComposition compatibility require testing. Rendering and input must use the same geometry generation |
| `WS_EX_LAYERED`, per-pixel alpha; `WS_EX_TRANSPARENT` | Documented layered-window zero-alpha areas pass mouse messages through; transparent style on a layered window passes mouse input underneath | DComposition back-buffer alpha must not be assumed to become the layered hit-test bitmap. `UpdateLayeredWindow` bitmap upload is not an accepted replacement for the required DXGI pipeline. Global transparent style also loses Awl control input; style toggling based on cursor polling is excluded. Test only a combination preserving the required pipeline |
| `WM_NCHITTEST` / transparent DComposition pixels alone | Useful for Awl's own hit testing and normal activation behavior | `HTTRANSPARENT` forwarding is documented for windows in the same thread; it is not a cross-process desktop pass-through guarantee. Visual alpha alone is insufficient evidence |
| Multiple strip/panel HWNDs | Bounds naturally avoid the desktop hole; smaller regions and potential material isolation | Extra focus/z-order/seam/monitor complexity and conflicts with the required one-overlay model. Comparison/fallback research only; adoption requires user architecture approval |

[Microsoft: SetWindowRgn](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowrgn), [Microsoft: layered windows](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows), [Microsoft: WM_NCHITTEST](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-nchittest)

Phase 1 tests region + DComposition first and records styles used. With real apps in separate processes beneath Awl, verify click/double-click, drag, scroll, focus and touch/pointer where available through the hole and concave corners; verify Awl controls receive input in the frame/panel. Test during open/close/reversal, at both DPI scales, with negative monitor coordinates and overlapping windows. No synthetic forwarding or SendInput-based replay. At most a bounded fringe around the curve may be reserved; measure and document it, never reserve a panel's whole future bounding rectangle during a morph. If exact transition input requires CPU region updates, include those costs in both animation prototypes. Compositor-only rendering does not imply compositor-driven HWND input regions. A region/motion mismatch is a failed gate, not permission to swallow desktop clicks.

### Motion alternatives and measurement

| Prototype | Technique | Tradeoff |
| --- | --- | --- |
| A — compositor reveal | Pre-render panel and strip content; animate `IDCompositionRectangleClip` bounds and corner radii, offsets and corner-filler visuals to construct concave joins. Approximate configured spring curves with compositor segments | No per-frame content presents once uploaded; arbitrary contour morphs may reveal seams or diverge from input regions. Region synchronization may still need finite transition work |
| B — transition-scoped D2D outline | Evaluate the same configured spring from elapsed monotonic time on each paced frame; redraw only affected strip/panel outline chains and update matching input region | Exact evolving geometry with predictable input alignment; higher CPU/GPU/presents during motion. Must stop all pacing and presents when settled |

[Microsoft: rectangle clips](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nn-dcomp-idcompositionrectangleclip)

Prototype **both** in Phase 1 with identical geometry, duration, radius, spring stiffness/damping/mass, interruption/reversal and surface dimensions. For B, block on DXGI frame-latency readiness with vsync presentation, servicing messages using `MsgWaitForMultipleObjectsEx`; no sleep loop, timer animation or busy wait. Waitable readiness limits queued frames, so verify actual cadence against display refresh rather than assume the handle alone is a refresh clock. Share one active pacing coordinator per monitor rather than free-running each strip. [Microsoft: frame latency waitable object](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_3/nf-dxgi1_3-idxgiswapchain2-getframelatencywaitableobject)

Record video plus CPU time, GPU time, presents/commits, region-update time, frame intervals (p50/p95/p99), missed refreshes, memory and visible seam/input failures at 60 Hz and higher refresh where hardware exists. Record unavailable test hardware honestly. Preliminary preference is A if it reproduces concave spring morphs and input correctly; choose B if measurements demonstrate better contour/input correctness within the resource target. **Final recommendation must follow spike measurements; none exist yet.** This choice does not need another architecture permission if it remains within these approved alternatives.

On settle, cancellation, reduced-motion immediate completion, monitor removal, hide/fullscreen or session lock, remove the pacing wait and keep the final committed visuals. Config defines spring parameters, duration/maximum settling bound and reduced-motion behavior. Visible visualizer + audio-playing state permits sustained frame drawing using event-driven WASAPI capture and graphics pacing; hidden or stopped audio tears it down. Visibility alone does not qualify. No animated media progress ticker or live performance-chart sampling exception is implied. Ordinary input/settings/provider events may still invalidate a frame; unchanged idle means zero Awl presents and no animation work.

### Texture allocation

HWND extent is not texture extent. Root has no full-monitor backing swap chain; attach four narrow strip chains, bounded corner/join patches and panel-sized chains to positioned visuals. Reuse static text/icons/content, clip at seams and allocate panel backing stores on demand. A 3840×2160 BGRA double buffer alone is about 63.3 MiB; two horizontal 3840×32 and two vertical 32×2096 double-buffered strips are about 2.9 MiB before panels/driver overhead. These are GPU pixel-storage estimates, not RAM measurements. Track CPU working set/private bytes, GPU allocations and any DWM redirection separately. Test `WS_EX_NOREDIRECTIONBITMAP` for the solid region path to avoid accidental monitor-sized redirected storage; verify compatibility rather than assert it. Cap aggregate panel dimensions, shrink/release closed panels and avoid allocating each transition's maximum desktop-sized bounding box.

### Work area and fullscreen

Reserve persistent inner frame insets so maximized windows stop at the frame's inner edge; bar thickness replaces thin perimeter thickness on the selected edge. Temporary panels/drawers overlay this interior and never resize the work area on each animation frame. Appbars reserve rectangular edge bands, not concave paths, so the inner work area is a rectangle; corners may visually overlap its corners and must be verified. Negotiate `ABM_QUERYPOS`/`ABM_SETPOS`, respect existing Explorer reservations, re-negotiate after topology/settings changes and remove reservations on exit. [Microsoft: desktop toolbars](https://learn.microsoft.com/en-us/windows/win32/shell/application-desktop-toolbars)

One appbar HWND normally describes one edge band; do not register the full-monitor overlay as a monitor-sized appbar. Phase 1 must test nonrendering edge-sized reservation helper HWNDs (up to four per monitor) owned by the overlay lifecycle. They are reservation infrastructure, not additional UI windows; report their count. Hidden-helper participation in shell negotiation is unproven and must be tested. If supported reservation requires additional visible surfaces or invasive global work-area mutation, return that architecture conflict for review. Do not use `SPI_SETWORKAREA` to trample Explorer's work area as an unreviewed shortcut.

Default fullscreen policy: dismiss panels, cancel motion/visualizer, hide the overlay on affected monitors and yield z-order without taking focus. React to appbar fullscreen notifications and foreground/location events; validate actual foreground bounds/style/state rather than confuse maximized with fullscreen. Restore on exit or foreground change. Keep persistent reservations stable by default during fullscreen because fullscreen apps normally use monitor bounds; test borderless and exclusive modes and record any need for event-driven reservation suspension. No geometry polling. Secure desktop/session lock also suspends drawing. Multi-monitor fullscreen hides only the covered frame(s); no stealing focus to force restoration.

### Explorer taskbar coexistence policy (checkpoint 1b)

| Option | Supported path / work-area interaction | Decision |
| --- | --- | --- |
| Leave native taskbar visible | Do not change Explorer's setting. Existing taskbar reservation remains; negotiate Awl insets against that work area, without double-counting Explorer's band | Proposed default for Phase 1: preserves Start, tray, recovery and user preferences. Awl's single overlay region excludes the native taskbar's actual area so it is visible/clickable; contour follows the available desktop boundary. This accessibility exception must be explicit in geometry, not an invisible topmost obstruction |
| Supported auto-hide | User selects Settings > Personalization > Taskbar > Taskbar behaviors > Automatically hide the taskbar; alternatively documented `SHAppBarMessage(ABM_GETSTATE/ABM_SETSTATE)` | Optional explicit opt-in tested in 1b, not enabled now. Query saved auto-hide bit, journal original state before changing it, then verify actual state and native edge reveal. Auto-hide generally releases most native work-area reservation but retains an edge activation area; test each monitor, same-edge Awl collision and maximize behavior |
| Keep user's existing auto-hide | Preserve setting and native edge reveal path; no journal/mutation | Also covered by default preserve policy. Cut a measured reveal corridor from Awl's region if needed; if reliable coexistence is impossible on the same edge, report and offer alternate bar placement rather than silently disable Explorer |
| Hide/kill/reparent Explorer taskbar or mutate private registry state | `ShowWindow` on discovered Explorer HWNDs does not establish a supported shell policy and work-area synchronization; private registry writes are not a contract | Excluded. Do not kill Explorer or spoof its taskbar class to hide it |

Documented taskbar state messages expose auto-hide; `ABM_SETSTATE` returning TRUE alone is insufficient verification. `ABM_GETSTATE` does not return the always-on-top bit on modern Windows, so preserve/restore the meaningful auto-hide setting rather than claim an exact modern z-order roundtrip. [Microsoft: ABM_GETSTATE](https://learn.microsoft.com/en-us/windows/win32/shell/abm-getstate), [Microsoft: ABM_SETSTATE](https://learn.microsoft.com/en-us/windows/win32/shell/abm-setstate)

For optional application-managed auto-hide, restore on normal exit and expose a recovery command using the journal before that mode can ship. After crash, user can always restore through Windows Settings independently of Awl. Re-read current state before restoring; do not overwrite a setting the user changed meanwhile. Test restart/crash recovery and primary/secondary taskbar differences. No taskbar-state change in 1a. Fullscreen policy continues to yield to the application without disabling Explorer.

Checkpoint 1b records baseline monitor/work rectangles and native taskbar bounds/state, then negotiated helper reservations, maximize and edge reveal before/during/after Awl, Explorer restart, Awl exit, optional auto-hide restore and fullscreen. Hidden appbar helpers are an experiment; native taskbar policy and four-edge reservation must work together. Automatic contour adjustment/topology handling is 1d; 1a only records initial monitor geometry and leaves Explorer untouched.

## 5. Retained UI, input, DPI, and accessibility

Each node has a stable ID, parent/children, style, bounds, clip, semantic role, interaction state and separate layout/paint/composition dirty flags. Measure/arrange in device-independent pixels, supporting row/column, padding, alignment, bounded grids and constrained overlays first. Persist no pixel-dependent coordinates as design settings. Virtualize large Start Menu lists and scroll content.

DirectWrite handles shaping, fallback, bidi, line breaking, measurement, caret positions and selection. Cache text layouts by text/style/DPI generation. Use grayscale text antialiasing on transparent surfaces where ClearType would introduce fringes. Native text input requires IME/TSF integration and tests with composed input, not just WM_CHAR.

Route pointer and keyboard events from Win32 to tree nodes with capture/target/bubble semantics. Hit-test against clips and transforms in reverse visual order. Keep keyboard focus independent of foreground activation; provide tab traversal, arrow navigation, Escape dismissal, access keys and visible focus. Support wheel, precision touchpad and pointer input. Expose UI Automation providers for roles, names, state, focus, invocation and text where applicable; verify using a screen reader. High contrast and reduced animation are first-class theme inputs.

Animated transforms complicate hit testing because CPU bounds can differ from compositor position. Section 4A requires the desktop hole to remain clickable throughout transitions. Initially disable commands on transitioning panel content until final geometry is active, while keeping its actual evolving shape aligned with OS hit testing. Drag/interactive controls follow input-driven positions; region synchronization is part of the animation benchmark.

Embed Per-Monitor DPI Awareness v2 in the manifest before creating HWNDs. Handle `WM_DPICHANGED`, suggested rectangles, display topology changes, negative desktop coordinates and monitor removal. Use stable display identity where available, with a deterministic primary-monitor fallback and a diagnostic for unmatched selectors. Each monitor owns its surface instances and DPI. Test mixed DPI, portrait monitors, docking and sleep/resume. Proposed SDR sRGB UI needs explicit HDR display verification before HDR compatibility is claimed.

## 6. One configuration and hot reload

Recommend UTF-8 TOML at `%LOCALAPPDATA%\Awl\awl.toml`, with an explicit `--config` path for portable use. It is the only authoritative user settings file. Logs, caches, package manifests, update journals and recovery backups are operational data, not additional settings layers. Do not use registry overrides or per-plugin configuration files. Store credentials, if eventually needed, in Windows Credential Manager with references in TOML.

Proposed schema v1:

| Key | Contract |
| --- | --- |
| `schema_version` | Integer schema version, independent of app version |
| `shell` | Coexistence mode, startup preferences; shell replacement cannot be enabled through hot reload |
| `theme` | Solid tint by default; semantic palette with light/dark/contrast, clean UI font and display clock font with type scale, spacing/radii, spring stiffness/damping/mass and duration/settling bound; wallpaper source/fallback policy |
| `frame` | Bar edge (top/left/bottom/right), perimeter/bar thickness in DIPs, radius, dock style, density, fullscreen and work-area policy |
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

Phases are sequential where dependencies apply. Phase 1 checkpoint 1a is recorded DONE under the user's accepted single-monitor partial-evidence adjustment (100% and 125% runs; simultaneous mixed DPI and helper video UNAVAILABLE); checkpoints 1b onward are NOT STARTED. Full Phase 1 remains IN PROGRESS and phases 2 onward unauthorized. No phase is DONE from compilation alone. Each gate attaches test output, machine/OS/GPU details and screenshots/video or traces where behavior requires them, tied to a commit.

| Phase | Deliverable | Verifiable exit gate |
| --- | --- | --- |
| 0 — Architecture review | Revised document, decisions and progress | Confirmed by user; Phase 1 only authorized with four checkpoint stops |
| 1 — Native feasibility and workspace | One overlay HWND per monitor, real solid frame and extending panel, both motion prototypes | Build/check/clippy pass; video shows per-monitor drawn frame, real apps visible and clickable underneath, concave panel morph at measured display refresh rate, mixed-DPI move/reconfiguration and work-area reservation. Trace shows **zero Awl presents when unchanged and idle**, no polling and blocked waits. Compare A/B CPU/GPU/frame timing/memory/input evidence and recommend one; verify fullscreen yield and region alignment. Log whether Wallpaper Engine changes emit notifications; negative finding is allowed. No external runtime. Blur is a separate optional rectangular-panel experiment and cannot block this gate |
| 2 — UI foundation | Real layout, controls, text input, focus, scrolling, UIA | Meaningful layout/hit-test tests; actual editable Unicode/IME text, keyboard operation and screen-reader navigation; mixed-DPI screenshots; scrolling/transition input alignment and no idle pacing |
| 3 — Config and package foundation | Single config, atomic reload, template/icon imports | Valid replacement visibly redesigns live surfaces; invalid/partial saves preserve them; rename/overflow tests; migrations/rollback; malicious ZIP suite proves containment, bounds, collision and reparse rejection; no permissions silently granted |
| 4 — Taskbar in coexistence | Real running-window model, pins, activation, grouping and monitor placement | Real apps launch/close/minimize/restore/change titles/fullscreen across monitors; Explorer restart reconciles state; appbar removal restores work area; screenshots plus hook trace show no idle enumeration |
| 5 — Start Menu | Real application discovery, search, launch and navigation | Installed Win32/packaged apps discovered with real metadata/icons; install/uninstall changes observed; keyboard/IME/search and launch evidence; missing/denied items handled; no mock results |
| 6 — Providers, drawer, launcher and tray research | Full provider list in section 9A: notifications/history; Wi-Fi/Bluetooth/volume/brightness/battery popouts; media; Dashboard/Media/Performance/Weather tabs; `>` launcher; tray host; widgets/visualizer | Verify each provider separately with real hardware/apps/services, denial, disconnect and error states; keyboard/UIA and frame morph evidence. Hidden work stops; visualizer presents cease on audio stop/hide. Tray and cross-app notifications need independent feasibility results; unsupported providers remain NOT STARTED or IN PROGRESS, never fake telemetry. Whole phase stays open while required integrations are unresolved |
| 7 — V1 wallpaper adaptation | Coexistence and palette refresh on approved triggers | Scene/video/web and per-monitor matrix covers surface-open, settings-message where observed, manual refresh, pause/stop and missing installation; real readable theme/fallback changes; idle trace has no query/capture loop. Universal automatic palette subscription is **not a v1 gate** |
| 8 — Declarative extensions | Validated package-defined components/tabs/actions | Real declarative package populates registered slots with real data; bounds, permissions, invalid definitions and config generation verified. Native runtime stays deferred until core shell works and a separate review approves D008; its sandbox gates in section 8 are future work |
| 9 — Alpha/Beta/Release delivery | Verified single-exe distribution and safe updater | Clean-machine launch, signed manifest/payload checks, promotion/channel ordering, interrupted upgrade and rollback demonstrated; regression evidence archived for each channel |
| 10 — Performance and compatibility gate | Whole application release candidate | Release build, 60-second warmup then 5-minute unchanged idle trace with semantic updates disabled: target <=0.1% CPU normalized across logical cores, no polling/pacing wakes and zero Awl presents; private bytes/working set reported with 10–40 MiB target. Separately measure ordinary clock/provider updates, active transitions and visible playing-audio visualizer. Repeat two mixed-DPI monitors, Wallpaper Engine active, resume, HDR, solid mode and declarative extensions. Missed targets stay open and require review |
| 11 — Replacement-shell mode, last | Opt-in shell installation and independent recovery | Disposable VM first; preserve exact prior shell setting, verified restore via Task Manager/Windows recovery with Awl absent or crashing; recovery launcher/watchdog uses same exe and blocking waits; logon/crash/update rollback restores Explorer and work area. Real-machine enablement only after user review of this evidence |

Performance results must specify wallpaper type, monitors/resolutions, enabled surfaces/plugins, hardware, OS build and sampling method. Separate Awl from Wallpaper Engine/DWM consumption; do not hide helper costs. Screenshots establish appearance, traces establish idle/animation behavior, and fault tests establish recovery. Until measurements exist, RAM and CPU remain targets.

Phase 1 checkpoint order: **1a** workspace + per-monitor solid frame + real cross-process click/double-click/drag/scroll/focus at mixed DPI; **1b** helper reservation + native taskbar coexistence + fullscreen yield; **1c** motion A/B and section 4A measurements; **1d** zero-present idle ETW trace + topology changes + Wallpaper Engine notification test + optional blur. Stop/report after each. If 1a cannot achieve click-through with the continuous frame, stop and present alternatives before any further checkpoint; multiple rendered HWNDs still require explicit approval. Reproduction and evidence responsibilities: [TESTING.md](TESTING.md).

Test adjustment approved by user: on the current single 1600×900 monitor, simultaneous mixed-DPI/monitor-transfer evidence is UNAVAILABLE and partial 1a evidence is accepted. Actual 100% and user-selected 125% runs are recorded separately with verified DPI 96/120. This does not waive product multi-monitor support or convert sequential scale tests into mixed-DPI evidence. 1a report retains unavailable video and input-helper/retry caveats; 1b remains stopped.

## 12. Review decisions and open risks

Review outcome: workspace/frame direction D005, Windows 22621+ D006, TOML D007 and updates D010 are approved. Native runtime D008 is deferred. D009 is accepted with surface-open/settings-message/manual refresh for v1. D011 is lifted for **Phase 1 only**; the user confirmed the revision and instructed 1a to begin. Stop at every checkpoint; phases 2 onward remain unauthorized.

First implementation must prove solid continuous geometry, cross-process click-through, both motion alternatives, idle quiescence, work-area reservation and mixed-DPI behavior. Acrylic is optional. Open risks include region/compositor alignment, reservation helper compatibility, noninteractive desktop decoration, tray hosting and cross-app notification access, foreground activation restrictions, monitor identity and cache pressure. Native sandbox research remains deferred. None is reported as solved. Record choices and measurements in DECISIONS.md and PROGRESS.md.
