# Awl architecture

Date: 2026-10-12. Status: design proposal awaiting user review. No executable, renderer, UI, or integration has been implemented. Examples below define proposed contracts, not working features.

## 1. Constraints and scope

Awl is a Rust Windows 11 shell with a macOS-inspired visual style and extensive shell customization. It owns four surfaces: Taskbar, Start Menu, Top Bar, and Widgets. Use the `windows` crate for OS interfaces. Draw Direct2D/DirectWrite content into DXGI flip-model swap chains attached to DirectComposition visuals. All visual animation runs on the compositor.

No egui, iced, slint, Tauri, Electron, WebView, WPF, WinUI, managed runtime, app-side animation tick, or idle polling. Built-in behavior is compiled into a single self-contained `Awl.exe`, depending only on Windows system components. Rust dependencies are linked into it; release packaging must verify no redistributable runtime or application DLL is required. User-installed ZIP assets and native plugins are optional external content.

Initially run alongside Explorer as a normal, unelevated desktop application. Do not modify shell registration or terminate Explorer. Replacing the login shell is the last phase.

Proposed initial baseline: Windows 11 build 22621 or later, x64 first. This is an architectural proposal, not permission to narrow support silently: documented system acrylic requires that baseline. Supporting build 22000 requires a separately reviewed backdrop strategy. ARM64 is a later native build, with architecture-specific plugin payloads.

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
| `crates/plugin-api` / `awl-plugin-api` | Versioned C ABI definitions and bounded IPC wire contract | core; no renderer or shell handles |
| `crates/plugins` / `awl-plugins` | Plugin activation, capability broker, native host lifecycle | core, platform, packages, plugin-api |
| `crates/wallpaper` / `awl-wallpaper` | Wallpaper Engine adapter, palette derivation, source health | core, platform |
| `crates/shell` / `awl-shell` | Taskbar/Start/Topbar/Widgets models and real OS actions | core, platform, ui |
| `crates/update` / `awl-update` | Signed channel manifests, download, staging, rollback | core, platform, packages |

Keep the graph acyclic. UI emits typed render commands; render implements their consumer without UI importing concrete GPU objects. Configuration and packages contain data, not HWNDs or COM pointers. `awl` wires adapters to interfaces and owns lifecycle. Small crates are boundaries, not separate shipping DLLs. Enable only required `windows` features, pin dependency versions and commit Cargo.lock when code begins.

Concentrate unsafe code in OS, rendering, and ABI boundaries. Use RAII for handles, COM objects, hooks, appbars, and overlapped operations. Never unwind across Win32 callbacks or a plugin ABI. Document ownership, apartment, pointer lifetime, and thread requirements at every unsafe boundary.

## 3. Events, threads, and shell state

One UI/OS thread owns HWNDs, the retained tree, and presentation resources. Initialize its COM apartment explicitly. Block in `GetMessageW`; dispatch normal messages and bounded `WM_APP` work notifications. No render loop. Background workers block on overlapped I/O/completions or explicit jobs; coalesce notifications so one queued wake drains a bounded batch. No general scheduler waking every few milliseconds.

Register shell hooks and narrowly scoped `SetWinEventHook` subscriptions for window creation/destruction, foreground, visibility, title, and relevant state changes. Use out-of-context hooks and ignore Awl's own windows. Callbacks only enqueue identifiers; resolve current state later, tolerate destroyed/reused HWNDs and callback reentrancy. Subscribe before a one-time startup enumeration and reconcile buffered events. Enumeration is also permitted after a known event loss or Explorer restart, never as an idle scan. Out-of-context hooks require a pumping thread. [Microsoft: SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook)

Providers subscribe to OS notifications for power, audio, network, media, display, and session changes where supported. Start Menu indexing uses directory notifications and an initial real application scan. If a provider lacks a usable notification mechanism, document it as unavailable pending review rather than add polling. A visible clock may schedule a single waitable deadline for its next displayed time unit; disable deadlines when hidden. Such semantic deadlines, config write settling, and active-operation timeouts never drive animation.

Taskbar/Top Bar work-area reservation uses appbar negotiation, including removal on shutdown and display reconfiguration. Explorer remains operational during coexistence. Fullscreen, auto-hide, z-order and popup focus policies must be tested on actual windows. [Microsoft: ABM_NEW](https://learn.microsoft.com/en-us/windows/win32/shell/abm-new)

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

Use one bounded chain per visible surface initially, with additional chains only for independently animated content that needs them. Rasterize static subtrees once; transform, clip and fade visuals without repainting. Use DirectComposition animation curves for translation, scale and opacity. Geometry or brush changes that cannot be expressed as compositor properties are discrete state transitions, or crossfades between pre-rendered states; never implement a CPU frame ticker. Interruptions must retain a coherent hit-test state. [Microsoft: IDCompositionAnimation](https://learn.microsoft.com/en-us/windows/win32/api/dcompanimation/nn-dcompanimation-idcompositionanimation)

For materials, first prove documented `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)` behind transparent DComposition content on the actual borderless shell HWND style. Windows 11 maps this material to Desktop Acrylic; Mica is a distinct material and does not satisfy live backdrop blur. These attributes require build 22621. DWM controls material behavior; custom blur radius and exact acrylic tint are not promised through this API. [Microsoft: system backdrop types](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type)

The exact interaction between HWND redirection styles, client-area transparency, rounded clipping, and DWM material must be established experimentally. Do not assume `WS_EX_NOREDIRECTIONBITMAP` works with the selected backdrop. Do not adopt undocumented `SetWindowCompositionAttribute` as the production baseline. A D2D Gaussian blur of Awl's own pixels does not blur other windows and is insufficient. If documented acrylic cannot satisfy the required shell geometry, stop at the rendering gate for an architecture decision. Do not quietly switch to WinUI or Windows.UI.Composition.

Respect system transparency/accessibility policy. When Windows disables material, use an explicitly labeled opaque accessibility mode; never report it as acrylic. Validate true blur using moving high-contrast content behind Awl and video evidence.

On resize/DPI change, release target/back-buffer references, resize buffers, recreate target bitmaps, relayout and redraw. On device loss, discard GPU resources and rebuild from CPU state on an event-driven recovery path; repeated failure exposes a diagnostic and stops retry spinning. Suspend presentations when hidden or session-locked; restore on notification. Bound icon/text/bitmap caches with eviction and free unused popup buffers.

## 5. Retained UI, input, DPI, and accessibility

Each node has a stable ID, parent/children, style, bounds, clip, semantic role, interaction state and separate layout/paint/composition dirty flags. Measure/arrange in device-independent pixels, supporting row/column, padding, alignment, bounded grids and constrained overlays first. Persist no pixel-dependent coordinates as design settings. Virtualize large Start Menu lists and scroll content.

DirectWrite handles shaping, fallback, bidi, line breaking, measurement, caret positions and selection. Cache text layouts by text/style/DPI generation. Use grayscale text antialiasing on transparent surfaces where ClearType would introduce fringes. Native text input requires IME/TSF integration and tests with composed input, not just WM_CHAR.

Route pointer and keyboard events from Win32 to tree nodes with capture/target/bubble semantics. Hit-test against clips and transforms in reverse visual order. Keep keyboard focus independent of foreground activation; provide tab traversal, arrow navigation, Escape dismissal, access keys and visible focus. Support wheel, precision touchpad and pointer input. Expose UI Automation providers for roles, names, state, focus, invocation and text where applicable; verify using a screen reader. High contrast and reduced animation are first-class theme inputs.

Animated transforms complicate hit testing because CPU bounds can differ from compositor position. Initially block clicks on transitioning popup content until its final geometry is active, and keep drag/interactive controls tied to input-driven positions. Any later interactive animation requires a documented synchronized hit-test strategy and dedicated verification.

Embed Per-Monitor DPI Awareness v2 in the manifest before creating HWNDs. Handle `WM_DPICHANGED`, suggested rectangles, display topology changes, negative desktop coordinates and monitor removal. Use stable display identity where available, with a deterministic primary-monitor fallback and a diagnostic for unmatched selectors. Each monitor owns its surface instances and DPI. Test mixed DPI, portrait monitors, docking and sleep/resume. Proposed SDR sRGB UI needs explicit HDR display verification before HDR compatibility is claimed.

## 6. One configuration and hot reload

Recommend UTF-8 TOML at `%LOCALAPPDATA%\Awl\awl.toml`, with an explicit `--config` path for portable use. It is the only authoritative user settings file. Logs, caches, package manifests, update journals and recovery backups are operational data, not additional settings layers. Do not use registry overrides or per-plugin configuration files. Store credentials, if eventually needed, in Windows Credential Manager with references in TOML.

Proposed schema v1:

| Key | Contract |
| --- | --- |
| `schema_version` | Integer schema version, independent of app version |
| `shell` | Coexistence mode, startup preferences; shell replacement cannot be enabled through hot reload |
| `theme` | Material, semantic color tokens, typography, spacing, radii, compositor animation durations; wallpaper source/fallback policy |
| `monitors` | Named display selectors and overrides merged over global defaults |
| `taskbar`, `start_menu`, `topbar`, `widgets` | Enabled state, monitor placement, dimensions in DIPs, ordered component IDs, component settings |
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

- Plugin: `bin/x86_64/plugin.dll` (later `bin/aarch64/plugin.dll`), ABI version and settings schema; optional bounded assets. No arbitrary installer or post-install command.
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

| Option | Benefits | Limitations / decision |
| --- | --- | --- |
| Declarative packages | Small memory footprint, retained UI controlled by Awl, no executable code | Recommended first extension tier; limited to registered components/actions |
| Native DLL in Awl process, stable C ABI | Lowest IPC overhead, native Rust/C compatibility | Reject for third-party plugins: crash, corruption and full user privileges affect the shell |
| Native DLL in isolated child process | Fits native-only rule; shell survives plugin faults; explicit IPC capabilities | Recommended executable plugin tier; additional process RAM and sandbox engineering |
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

Recommended staged strategy:

1. Keep Wallpaper Engine rendering untouched. Awl windows sit above wallpaper and coexist with Explorer; verify scene, video and web wallpapers, fullscreen pause and multiple monitors.
2. At explicit connect/startup/manual refresh, query `getWallpaper` once using direct process arguments, bounded stdout and a deadline. It can identify source content but does not provide live colors. Derive a bounded palette from an accessible preview/static image only when available, or use an explicit per-wallpaper palette mapping stored in Awl's single config. Label preview-derived palettes accurately.
3. Investigate a cooperating wallpaper/official integration that pushes palette-change events to a versioned Awl adapter. This is a feasibility experiment: transport availability, author participation and wallpaper-type coverage are unproven. Do not promise that wallpaper scripts can open an Awl named pipe. No WebView enters Awl even if a third-party wallpaper uses web technology.
4. Consider event-driven file observation only after verifying a stable, supported change artifact; Wallpaper Engine's private config file is not currently a contract. Screen capture is not the baseline: whole-desktop capture includes foreground apps, changes the palette incorrectly, and sustained capture threatens idle goals.

Normalize supplied colors, bound frequency through coalescing, enforce readable foreground contrast, and derive semantic tokens rather than copying colors blindly. Retain a configured fallback/last accepted palette when disconnected. Per-monitor identity mapping and source availability must be explicit. Do not repeatedly call `getWallpaper` to detect changes. If universal automatic adaptation needs polling, undocumented capture, or a runtime exception, bring that conflict to architecture review before claiming the feature complete.

## 10. Versions, channels, and updates

Product version is `MAJOR.MINOR.PATCH`: major architecture/massive changes, minor significant feature or overhaul, patch bug fixes/tweaks. Begin at `0.0.0`; this is a project identifier, not a functioning release claim. Channel is distinct from version: Alpha uses `0.1.0-alpha.1`, Beta uses `0.1.0-beta.1`, Release uses `0.1.0`. Use SemVer precedence rather than lexical sorting. Promotion names the same reviewed source revision and retained evidence, with channel-specific release metadata.

Default checks occur on startup when policy permits or user request; no background idle polling. A scheduled check, if later requested, uses an explicit infrequent OS deadline, not a scan loop. Downloads and verification are asynchronous work. Installation requires an explicit restart action initially. Release never automatically consumes prereleases. Switching channel may offer a downgrade only with explicit compatibility warnings and a safe config restore path.

Each signed channel manifest specifies monotonically increasing metadata sequence, expiry, version, channel, architecture, minimum OS, config/package/API compatibility, payload URL, byte count, SHA-256 and release notes. Verify manifest against a pinned release key, then payload integrity and approved signer before activation. HTTPS alone is insufficient. Reject replay/expired metadata, unapproved key rotation, incompatible payloads and ambiguous channel/version pairs. Define signing/key rotation procedures before publishing any update.

Stage new versions side-by-side without overwriting the running image. A copy of the same verified `Awl.exe` runs `--update-helper`, waits for the parent exit, verifies parent/target paths, switches the active installation and restarts. No separately shipped updater or resident service. Keep the old executable and config backup until the new version completes startup/render/config health checks. Transaction journal permits recovery after power loss. Helpers exit after their operation and require no elevation for per-user installation.

Rollback preserves package pins and restores a schema-compatible config snapshot. A normal installer starts with Explorer present; updates in replacement-shell mode additionally need the final phase's independent recovery route. Test bad signatures, truncation, locked files, offline operation, incompatible schema, downgrade and interruption before updater completion.

## 11. Phased roadmap and evidence gates

Phases are sequential where dependencies apply. All implementation phases are NOT STARTED. No phase is DONE from compilation alone. Each gate attaches test output, machine/OS/GPU details and screenshots/video or traces where behavior requires them, tied to a commit.

| Phase | Deliverable | Verifiable exit gate |
| --- | --- | --- |
| 0 — Architecture review | This document, decisions and honest progress tracking | User reviews proposals, resolves baseline/plugin/integration questions and authorizes implementation; documentation-only commit exists |
| 1 — Native feasibility and workspace | Cargo workspace, one executable, real HWND/D2D text/acrylic/DComposition path | Build/check/clippy pass; video shows live backdrop blur and compositor fade while Awl issues no animation redraws; ETW shows blocked idle thread; no external runtime; DPI move and device recovery demonstrated. If blur fails, phase stays IN PROGRESS |
| 2 — UI foundation | Real layout, controls, text input, focus, scrolling, UIA | Meaningful layout/hit-test tests; actual editable Unicode/IME text, keyboard operation and screen-reader navigation; mixed-DPI screenshots; scrolling/transition input tests and no animation ticker |
| 3 — Config and package foundation | Single config, atomic reload, template/icon imports | Valid replacement visibly redesigns live surfaces; invalid/partial saves preserve them; rename/overflow tests; migrations/rollback; malicious ZIP suite proves containment, bounds, collision and reparse rejection; no permissions silently granted |
| 4 — Taskbar in coexistence | Real running-window model, pins, activation, grouping and monitor placement | Real apps launch/close/minimize/restore/change titles/fullscreen across monitors; Explorer restart reconciles state; appbar removal restores work area; screenshots plus hook trace show no idle enumeration |
| 5 — Start Menu | Real application discovery, search, launch and navigation | Installed Win32/packaged apps discovered with real metadata/icons; install/uninstall changes observed; keyboard/IME/search and launch evidence; missing/denied items handled; no mock results |
| 6 — Top Bar and Widgets | Defined built-in providers and native surfaces | Each enabled provider tested against actual OS/service changes, disconnection and errors; hidden providers stop work; keyboard/UIA verification; unsupported providers remain NOT STARTED, never fake telemetry |
| 7 — Wallpaper adaptation | Coexistence and approved event-driven palette source | Matrix covers scene/video/web, source change, pause, stop, missing installation and per-monitor cases; readable theme changes demonstrated; idle trace has no query/capture loop. Universal adaptation cannot pass with manual refresh alone |
| 8 — Executable plugins | Native host, broker, declarative UI slots | Real packaged plugin works; crash/hang/malformed IPC does not break shell; denied file/network/process access proven under actual sandbox; ABI mismatch rejected; all helpers included in CPU/RAM accounting |
| 9 — Alpha/Beta/Release delivery | Verified single-exe distribution and safe updater | Clean-machine launch, signed manifest/payload checks, promotion/channel ordering, interrupted upgrade and rollback demonstrated; regression evidence archived for each channel |
| 10 — Performance and compatibility gate | Whole application release candidate | Release build, 60-second warmup then 5-minute unchanged idle trace: target <=0.1% CPU normalized across logical cores, no recurring Awl polling wakes, no sustained presents, private bytes and working set reported with 10–40 MiB target; repeat two mixed-DPI monitors, Wallpaper Engine active, resume, HDR, transparency off and representative plugins. Missed targets stay open and require review |
| 11 — Replacement-shell mode, last | Opt-in shell installation and independent recovery | Disposable VM first; preserve exact prior shell setting, verified restore via Task Manager/Windows recovery with Awl absent or crashing; recovery launcher/watchdog uses same exe and blocking waits; logon/crash/update rollback restores Explorer and work area. Real-machine enablement only after user review of this evidence |

Performance results must specify wallpaper type, monitors/resolutions, enabled surfaces/plugins, hardware, OS build and sampling method. Separate Awl from Wallpaper Engine/DWM consumption; do not hide helper costs. Screenshots establish appearance, traces establish idle/animation behavior, and fault tests establish recovery. Until measurements exist, RAM and CPU remain targets.

## 12. Review decisions and open risks

Review before implementation: approve TOML/schema direction; Windows build 22621 minimum versus earlier Windows 11 support; native subprocess plugins with AppContainer and extra RAM; and Wallpaper Engine's currently unproven universal event-driven palette feed. Runtime constraints already exclude Wasm without a changed requirement.

First implementation must prove DWM acrylic with the exact DirectComposition HWND arrangement. Later risks include foreground activation restrictions, missing Explorer shell services, accurate hit testing during animation, native sandbox compatibility, monitor identity, icon/text cache pressure and recovery without Explorer. None is reported as solved. Record accepted changes in DECISIONS.md and gate evidence in PROGRESS.md.
