# Right-edge system panel review draft — 2026-11-30

Status: owner approved WITH CONDITIONS on 2026-11-30, recorded in DECISIONS.md. Current authorized boundary is review-artifact preparation through step4, then stop before feature enabling/build/registration/access; no product implementation, new release, registration, certificate/trust or device-setting changes.

## Interaction

Keep the existing slim volume/brightness hover controls. Hold and pull left from their handle/background to draw a panel into the screen, approximately one third of that monitor's width, with 8 DIP top/bottom margins. It stays open after a committed pull; close or drag back to retract. Arbitrate horizontal drawer motion against vertical slider motion before sending device writes. Cancel/capture loss releases capture without changing device levels.

Exactly two tabs: Notifications and System configuration. Use the reference's compact grouped notification cards/count, without AI Assistant or News. Scrolling/paging keeps every entry reachable. Distinguish empty, loading, denied and unavailable states; never show mock events as a real feed.

The configuration tab starts with three slot selectors for the left sidebar, defaulting to Wi-Fi, Bluetooth and Battery. Select a slot, then choose its replacement from available settings. Icon, value, hover detail and action must follow the same setting identity. Persist only validated enum IDs in the Rust Dev data folder; bounded reads and malformed/missing-file defaults are required.

Include network/radio/power/sound/brightness, hotspot, cellular when supported, airplane mode, Ethernet, VPN/proxy, cast/connect, projection/displays/night light, storage, nearby sharing, notification/do-not-disturb, accessibility, camera/microphone/location privacy, printers/devices, input, language/time, personalization, apps/defaults, accounts, updates and All settings. Detect hardware support; unknown is distinct from off or unsupported. Existing native controls can operate inline; richer configuration pages should be explicitly marked as opening Windows Settings. Do not pretend settings shortcuts are stateful toggles.

## Approved sparse identity and staging

Sparse identity remains optional for the native product; no full installer, rendering/HWND/data-folder/installer-scope change. The review-only spike is Awl-Identity-Spike.exe in a physically separate sibling crate. Exact features need owner approval before enabling. Artifacts are prepared, unbuilt: IDENTITY_SPIKE_REVIEW.md contains actual manifest contents, source/artifact paths, exact owner command blocks, expected outputs, ACL capture/compare and validation limits. No registration/access/trust/policy/device changes. Current stop is after step4 artifact review, as requested.

Panel/settings work is now authorized independently of the pending spike; Notifications says access not enabled until spike success AND a later feed checkpoint. This supersedes the earlier UI-prerequisite sequencing. No UI work is started in this artifact-only turn; any failed spike still stops/reports. Feed contents remain bounded/ephemeral, never logged/persisted/transmitted; clear on close/revocation/off, NotificationChanged plus worker refresh, no polling/scraping/private DB.

Checkpoint1 attempts inline Wi-Fi/Bluetooth using permission-aware Windows.Devices.Radios, actual StateChanged confirmation and explicit Settings fallback when rejected/denied/unconfirmed. Other entries may start as Settings actions. The unpackaged process must remain useful when permission fails. Every mutating automated test uses a fake backend; NO automated test ever changes a real radio/hotspot/airplane mode/ANY device setting. Real changes are owner-run only. SYSTEM_CONFIGURATION_FEASIBILITY.md details this amendment, APIs, actions and state distinctions. Persistence uses bounded validated enum IDs/defaults.

## Frozen acceptance before implementation

- One rendered HWND per monitor; four attached content surfaces, stable identities, zero empty-root commits. Expand the existing right strip reservation, with no permanent fifth strip. Report rectangles/bytes before and after for closed/slim/drawer/detached states. Preserve B4 populated-swap invariants; freeze byte budget from the approved allocation before measurement.
- CPU f64 geometry drives paint, text clipping, input and reveal at every animation/drag step, including covering maximized/normal windows. No desktop-sized input superset.
- Test widths 640/800/1280/1600 DIP, heights 300/360/480/600/768/900/1080 DIP and 100/125/150/200% DPI: no overlapping/clipped controls, all entries reachable; preserve existing matrix assertions.
- Horizontal pull versus vertical slider, click, release off-target, cancel/capture loss and dismissal tested; horizontal/cancel gestures issue zero device writes.
- All supported choices assign to each slot; persistence/restart/invalid files tested; no sensitive contents in logs.
- Notification synthetic grouping/add/remove/bounds/access states tested; real read/dismiss and actual device changes remain owner-run. No permission prompt or real notification inspection during synthetic tests.
- Event-driven teardown and 10 s closed idle with zero presents/commits; no closed polling.
- Workspace/format, native input/lifecycle/idle, CPU8/GPU8 legacy identity and synthetic image review. Fresh offline release in a new target directory with exact CMD start line; preserve every earlier build.

## Handoff

Last completed: isolated review artifacts, feature inventory, matching manifest/namespace checks, SDK sanity, scripts/command parsing, PNG/Rustfmt validation and product Cargo hash comparison. No features enabled, build, registration or permission request. Current stop: after step4. Exact next step: owner reviews IDENTITY_SPIKE_REVIEW.md and approves or revises the nine Windows features before a later offline build. Registration/access remain separate owner-run approvals, not implied by feature approval. UI/settings can proceed independently in a later turn with no feed. Frozen acceptance above is unchanged. No new product release.

## Slice 1: core panel model — gates frozen 2026-12-01 before code or measurement

Owner authorized slice 1 only: pure `awl-core` model plus tests. No drawing, main-loop wiring, Windows radio backend, release or legacy run. Owner-run identity spike commands C–F are untouched. The checkpoint1 frozen acceptance above is unchanged and still applies to later slices.

Slice 1 must PASS all of:

1. Setting catalog: every entry in SYSTEM_CONFIGURATION_FEASIBILITY.md's table has a stable lowercase ID, label, kind and the exact Settings URI from that table. IDs are unique and round-trip. Only Wi-Fi and Bluetooth are inline toggles. Settings-only entries are never a toggle or level.
2. Slots: default Wi-Fi, Bluetooth, Battery. Every catalog entry assigns to each of the three slots. A setting already in another slot swaps with it, so the three slots stay distinct. Support is a three-way Supported/Unsupported/Unknown; only Unsupported is hidden from choices.
3. Persistence: a versioned text file of enum IDs. Missing file, malformed text, unknown ID, duplicate ID, wrong count and oversize (>4096 bytes, bounded read) each give defaults plus a distinct outcome. Save and load round-trip through an atomic temp+rename and leave no temp file. Tests write only under `target/`.
4. Gesture arbitration: undecided motion within the 6 DIP slop issues zero device writes. A leftward-dominant pull becomes a drawer drag with zero device writes for the whole gesture, including release. A vertical-dominant drag starting on a slider track becomes a slider drag. Cancel or capture loss restores the drawer's prior open/closed state with zero device writes. Release commits open at ≥35% pull progress; dragging the open drawer right by ≥35% closes it.
5. Drawer geometry (CPU f64): width is about one third of the monitor, at least 280 DIP and at most monitor width − 16. Top and bottom margins are 8 DIP. It is checked across widths 640/800/1280/1600 and heights 300/360/480/600/768/900/1080 DIP. Exactly two tabs. Configuration rows do not overlap and stay inside the drawer horizontally. A bounded scroll makes every row, and the three slot selectors, reachable at every size.
6. Radio toggle state machine against a fake backend: no request without a click and no automatic retry. Allowed → one SetState for the selected kind only. The displayed state is always the actual state, never optimistic. Matching StateChanged → confirmed. Denied, error or timeout → actual or unknown state kept, plus an Open settings fallback with the matching URI. The fake records every call; nothing touches a real radio.
7. Notifications model: the default state is NotEnabled. Loading, Empty, Denied, Unavailable and Ready are distinct. Synthetic add, remove and grouping by app keep newest first. Entries are capped at 256 with the oldest evicted. Clear empties everything. No notification text reaches Debug output used by logs (redacted Debug).
8. Existing workspace tests: none newly failing, compared with a baseline run at the slice-1 start. `cargo fmt --check` is clean.

## Slice 2: drawer on screen — gates frozen 2026-12-01 before code or measurement

Owner authorized slice 2 on 2026-12-01. Scope: Windows radio backend, slot file wiring, drawer state, input and drawing in the existing right strip, sidebar slots showing the chosen settings, then the checkpoint1 frozen acceptance above plus a fresh release. Notifications tab shows "Notification access not enabled" only. No feed, no identity, no spike commands.

Allocation approved by the owner on 2026-12-01: **permanent reservation**. The existing quick-controls section keeps its ID. Its nominal depth becomes the drawer width, so the right strip is always sized for the full drawer, like the left strip already is for the 400 DIP detail. Closed and slim states do not change the strip size, so a pull never recreates a swap chain. Frozen byte budget:

- Right strip, per monitor: ≤ ceil((drawer_width(w) + 31 DIP) × scale) × monitor height px × 8 bytes, where 31 = corner radius 18 + merge/4 + 3 with the shipped merge radius 40.
- All strips: the existing 64 MiB chain cap and 4,000,000-cell band cap are unchanged.
- Still four content surfaces per monitor, one HWND, zero empty-root commits.
- Before/after rectangles and bytes are reported for the closed, slim, drawer and detached states. Estimate before measuring on the owner's 1600×900 at 96 DPI: about 8.2 MB → about 11.2 MB.

Slice-2 gates (all must PASS, in addition to the checkpoint1 list above):

1. Budget above holds at widths 640/800/1280/1600 × heights 300–1080 × DPI 100/125/150/200%. Strip count 4, surface IDs stable and zero scene rebuilds or populated swaps across slim → drawer → closed progress steps (native, synthetic HWND).
2. Exact input: at every drawer progress step, the sampled field interior lies inside the installed region and the exterior lies outside, with the existing ±2 px tolerance, including with a covering maximized window.
3. Gestures through the app's pointer handler, using a recording fake for device writes: a horizontal pull and a cancel or capture loss issue zero volume/brightness writes; a vertical slider drag writes; release off-target, outside-click and Escape dismiss or keep the drawer as specified.
4. Radio actions go only through the fake in automated tests; the Windows backend is exercised only read-only in an ignored native test. Settings fallback launches are recorded, never executed, in tests.
5. Sidebar: each of the three slots draws the chosen setting's icon, uses that setting's hover text and runs that setting's action. Slot changes persist and survive restart, through the slice-1 loader.
6. 10 s closed idle: zero presents and zero commits. No polling is added.
7. Workspace tests and format; existing native regression tests rerun; CPU8/GPU8 legacy identity; synthetic image review (no personal data); fresh offline release in a new target directory, with its exact CMD start line.

Existing assertions are not weakened. If an existing allocation assertion encodes the old right-strip width, stop and report rather than editing it.

Amendment 2026-12-01 (owner decision, before slice-2 measurement): the core section validator rejects depth > 512 DIP. Drawer width is therefore one third of the monitor, at least 280 DIP, **at most 512 DIP**, and at most width − 16. Slice-1 gate 5 and its test now include the 512 cap; the byte budget formula already uses `drawer_width`, so it tightens accordingly. The 512 limit itself is unchanged. Sizes that the unchanged pre-drawer geometry already rejects (for example "contour sample budget exceeded") are recorded in the allocation report as pre-existing, not rescued; only a new rejection caused by the drawer fails the gate.

## Slice 2 results — 2026-12-01

All slice-2 gates PASS after two owner-approved changes made during the run: the 512 DIP drawer cap and skipping the unused text clip (DECISIONS.md). One test fixture was corrected so the covering-window case models the right edge as revealed, which is how the app keeps it while the pointer is on the controls. Assertions and thresholds are unchanged.

1. Budget: 100 matrix cases pass the frozen right-strip budget and the 64 MiB/4M caps, with 4 strips in every state. 12 sizes at 200% scale and ≥768 DIP tall (every section at full nominal depth) are rejected identically by the unchanged pre-drawer geometry; these are recorded as pre-existing, and the drawer adds no new rejection. Owner's 1600×900 at 96 DPI: chain bytes 8,202,608 → 9,565,664 (+1.36 MB), right strip 105 → 543 px, detached 9,782,600. Report: target/system-drawer/allocation.csv.
2. Exact input and stable surfaces: 7 native fixtures (1600×900 at 96/120/144/192, the covered case, 640×300, 1280×1080 at 144), 88 states. The field interior is inside the region and the exterior outside at every step. Surface IDs stay stable, 4 content surfaces, 0 rebuilds/populated swaps/empty commits, and allocation is identical at every progress step.
3. Gestures (7 synthetic tests through the app handler with a recording fake): a pull and a cancel/capture loss make zero device writes; slider drag and tap write; release off-target does nothing; outside press and Escape-while-held dismiss.
4. Radio effects only via fakes; the Windows backend's mapping is tested and enumeration is a read-only ignored test. No Settings page was launched by any test.
5. Sidebar: slot icons, hover text and the hold action follow the slot's setting; assignment persists and reloads.
6. Idle: 10 s closed 0/0 presents/commits (drawer native test), plus existing usage, panel and closed-idle runs 0/0.
7. Workspace 239 passed/0 failed/96 ignored; fmt clean. Existing native regressions PASS: detail close (with AWL_CLOSE_FIXTURE), 48-state staged detail, 342-frame usage, 72-state panel contour, short-viewport B4. CPU 8/8, GPU 8/8, pre-blur CPU 8/8 byte-identical. Exported frames reviewed (synthetic content only).

Release: target/system-drawer-build/release/Awl-Rust-Dev.exe, SHA-256 1D7C6C53F4B0F1BB41A294A87544FCFE51B54513081747282E11EFAFE1C08C80.

Known limits, not tested: real Wi-Fi/Bluetooth toggling, real Settings launches, physical pointer feel and multi-monitor are owner-run. Escape closes an idle-open drawer only if a press is held; there is no mouse-wheel scrolling (drag to scroll); there is no notification feed (access not enabled).

## Slice 3: drawer UI overhaul from the approved mock-up — gates frozen 2026-12-02 before code or measurement

Owner approved the revised mock-up (https://claude.ai/artifact/AxzyBfnmhsPZfchpizSrVc, private) with "Build it", and decided:
- **Narrower drawer:** maximum 438 DIP, so drawer plus the attached 74 DIP strip stays within the unchanged 512 DIP section limit.
- **Settings tiles:** Airplane mode and Mobile hotspot open their Windows Settings pages for now (no real switches).

Design:
- **Layout:** the Notifications and System tabs; a Tray header with an Edit/Done button; three tray tiles; six quick tiles (3×2, Windows style); and an "All settings" footer.
- **Choices:** nine panel choices: Wi-Fi, Bluetooth, Battery, Airplane mode, Mobile hotspot, Cellular, Cast, Project, Nearby sharing. The tray shows three; the grid shows the rest.
- **Clicks:** outside Edit a click runs the tile's action: Wi-Fi/Bluetooth inline radio toggle as before; Battery and all others open Settings. In Edit, clicking a slot selects it; then a tile assigns it, or another slot switches places.
- **Attached strip:** the slim volume/brightness strip stays attached to the drawer's left edge and slides with it.

Geometry is two right-edge sections in the one field:
- the drawer section, full height, depth = drawer width × progress;
- the existing slim section, slim span, depth = drawer depth + 74 × slim growth, held open while the drawer is visible.

Gates (all must PASS):

1. Choices: the nine-entry choice list is checked against the catalog, and each choice assigns to each slot. Slot files with older non-choice IDs still load and display. Edit-mode swap and switch semantics are unit-tested.
2. Budget, replacing slice 2's formula for this geometry: right strip ≤ ceil((drawer_width + 74 + 31 DIP) × scale) × monitor height px × 8 bytes. That equals the slice-2 allocation on the owner's 1600 DIP screen (512 + 31). The 64 MiB and 4M caps are unchanged and the allocation matrix is rerun (pre-existing rejects are recorded, no new ones). Four strips, and the allocation is identical across the closed, slim, pulling, open and closing states.
3. Native: at every drawer progress step, exact input holds (±2 px). At p = 1, tabs, tray tiles, quick tiles, footer and both slim tracks lie inside the field. Surface IDs are stable, with 0 rebuilds, 0 populated swaps and 0 empty commits. A covered-window fixture and 10 s idle 0/0.
4. Layout matrix (640–1600 × 300–1080 DIP): all items are inside the drawer horizontally, non-overlapping, and reachable by bounded scroll; the footer stays inside the drawer.
5. Input (recording fake): a pull and a cancel make zero level writes. A vertical drag on the attached strip writes while the drawer is open. Release off-target does nothing. Outside press closes; capture change keeps it open. Settings tiles record OpenSettings and close the drawer; radio toggles go only through the fake.
6. Workspace and fmt; existing native regressions; CPU8/GPU8/pre-blur CPU8 identity; exported frames reviewed (synthetic only); fresh offline release in a new target directory.

## Slice 3 results — 2026-12-02: all gates PASS

1. Choices and Edit semantics are unit-tested; legacy slot IDs load (nine choices, six tiles, eight when legacy IDs are in the tray).
2. Budget matrix: 100 cases pass the frozen slice-3 formula with 4 strips and identical allocation across states. The same 12 pre-existing 200% rejects are recorded, and there are no new rejects.
3. Drawer native: 7 fixtures and 88 states. Exact input holds; tabs, tray, quick tiles, footer and both strip tracks are inside the field at p = 1. Surfaces are stable with 0 rebuilds and 0 empty commits; 10 s idle 0/0.
4. The layout matrix test passes.
5. Input tests pass, including the strip usable while open, Edit swaps, and Settings tiles (Airplane mode and hotspot included) recording OpenSettings via the fake only.
6. Workspace 247/0/99, fmt clean. Panel 72, staged detail 48, usage 342, detail close and short B4 pass. CPU 8/8, GPU 8/8 and pre-blur CPU 8/8 are identical. Exported frames reviewed: system, edit, mid-pull and notifications, all synthetic.

The owner-accepted draw-first first-frame vsync miss is unchanged (7/8 cases this run).

Not tested: real radio toggles and real Settings launches (owner-run), and physical feel.

Release: target/panel-overhaul-build/release/Awl-Rust-Dev.exe, SHA-256 73C965A0FBAF51E69ACB66708893FD9DF4A3A366BFE3D0FDA933168BCE3E57CA.

## Slice 4: drag-to-swap and animated drawer — gates frozen 2026-12-02 before code or measurement

Owner request 2026-12-02. Swapping is drag-and-drop: press a tray or quick tile, drag it over another, and release to swap positions; the Edit/Done mode is removed. Nothing snaps: tiles glide to new positions, the dragged tile follows the pointer and glides into place, and the drop target, hover, on/off and the tab indicator all ease.

Also in this request, as separate fixes:
- The Wi-Fi tile shows the live connection state instead of "Connected" whenever the radio is on.
- Usage rings animate in, with values shown only after the reveal.
- Opening an app from Favorites or Pinned closes that category and opens Home.

Gates (all must PASS):
1. Drop semantics are unit-tested: slot↔slot swaps, quick→slot assigns (the old one returns to the grid), slot→quick swaps; quick→quick, self and off-target drops do nothing. A tile click (no movement past 6 DIP) still runs the tile's action; a tile drag never runs it, never closes or moves the drawer, and never writes a level. Swaps persist.
2. Animation: after a swap, every moved tile starts at its old position and converges exactly to its layout position. The dropped tile starts where it was released. Cancel or capture loss glides the tile back with the slots unchanged. Hover, on/off, drop-target and tab easing settle within a bounded time, and with nothing moving the drawer reports no motion (event-driven; 10 s idle 0/0 in the native drawer test).
3. The Wi-Fi tile caption follows live connectivity (unit test over every Wi-Fi state).
4. Usage rings: tracks, labels and arcs grow monotonically, and values or N/A appear only at completion; the reveal restarts per panel (unit tests).
5. A Favorites/Pinned accepted click opens Home, and a failed launch leaves the category open (updated unit test; owner-requested behavior change).
6. Existing gates still pass: workspace and fmt, drawer native (budget, exact input, stable surfaces), the regression set, CPU8/GPU8/pre-blur CPU8 identity. Exported frames, including mid-drag, are reviewed (synthetic only). Fresh offline release.

## Slice 4 results — 2026-12-02: all gates PASS

1. Drop semantics unit-tested. A tile click still acts, while a tile drag never acts, never moves or closes the drawer and never writes a level; swaps persist across restart.
2. Glide-from-release and from old slot positions match to within 1e-3 DIP and converge to exactly 0 within 1 s. Cancel glides back with slots unchanged. Hover, lit, target and the tab pill ease and settle; nothing is moving at rest.
3. The Wi-Fi caption follows live connectivity in all six states.
4. Ring reveal: monotonic, values only at completion, restarts per panel.
5. Favorites/Pinned accepted clicks open Home.
6. Workspace 251/0/99, fmt clean. Drawer native 88 states with idle 0/0; panel 72, staged detail 48, usage 342, detail close and short B4 pass. CPU 8/8, GPU 8/8 and pre-blur CPU 8/8 identical.

Review of exported frames (mid-drag export added) found two issues, both fixed before release:
- the dragged tile was translucent and is now opaque;
- the export fixture didn't advance lit easing; it now does, as the app does every frame.

The owner-accepted draw-first first-frame vsync miss is unchanged (5/8 this run).

Not tested: physical drag feel, real radios and Settings launches, a real dock launch landing on Home, and the live ring timing against a real first usage sample (owner-run).

Release: target/drawer-motion-build/release/Awl-Rust-Dev.exe, SHA-256 BB370E56BF37BF9B74B228404711B0DBAADDB4E6EE25D45683D1B9C7200EECAA.

## Slice 5: real hotspot/cellular switches, live states, look tweaks, clock roll — gates frozen 2026-12-02 before code or measurement

Owner request 2026-12-02:
- **Hotspot and Cellular** become real switches. Airplane mode keeps opening Settings. States must show live in the drawer and the sidebar; the owner's hotspot was on but showed as off.
- **Drawer:** the interior is a lighter panel, so the black frame shows as a border around it.
- **Clock:** the date text is slightly smaller, and a changing line rolls (old value moves down and fades out, new value comes from above and fades in).
- **Left bar:** the pills get more contrast against the frame.

Implementation choices:
- Cellular uses Windows.Devices.Radios (MobileBroadband), with the same access → SetState → StateChanged confirmation as Wi-Fi and Bluetooth.
- Hotspot uses NetworkOperatorTetheringManager on the internet connection profile (Start/StopTetheringAsync). Its state is read through TetheringOperationalState on the existing network-change event, plus once after each Awl toggle; there is no polling.
- On refusal, error, timeout or missing hardware, the existing Settings fallback applies.
- One Windows feature (`Networking_NetworkOperators`) is added to the already-approved `windows` dependency (owner asked for the real switch).

Gates:
1. Hotspot and Cellular toggles go through the fake only: one request per click, no retry, the displayed state is actual (never optimistic), confirmation comes only from a matching live state, and refusal/timeout/unknown fall back to Settings. Mapping of tethering state and capability is unit-tested; a native read-only test enumerates state without changing it. No automated test changes a real radio or hotspot.
2. Live state: Shared.status feeds hotspot and cellular toggles. Sidebar glyphs for hotspot and cellular dim when off or unknown, and drawer tiles light when on (tests).
3. Clock roll: the roll progress eases 0→1 and settles; only changed lines animate; old/new offsets and fades are monotonic (unit test); nothing moves at rest.
4. Look: the drawer inner panel is inset inside the drawer, and all content stays inside it at the size matrix (layout test). Pill contrast and date size are reviewed in exported frames.
5. Existing gates: workspace and fmt, drawer native and regressions, CPU8/GPU8/pre-blur CPU8 identity, synthetic image review, fresh offline release.

## Slice 5 results — 2026-12-02: all gates PASS

1. Hotspot and Cellular switches pass with the fake only: one request, the actual state is displayed, confirmation comes from live state, and unknown or refused falls back to Settings. Tethering mapping is unit-tested. Read-only native probe on the owner's machine: 2 radios (Wi-Fi, Bluetooth), no cellular modem, hotspot read as Off; nothing was changed.
2. Live state feeds the drawer tiles and sidebar glyphs (tests; reviewed frames show hotspot bright and cellular dim).
3. The clock roll is monotonic and settles; only changed lines roll (unit test, reviewed mid-roll frame).
4. The inner panel layout test passes at the size matrix. Pill contrast and the smaller date were reviewed in exported frames.
5. Workspace 253/0/99, fmt clean. Drawer native 88 states with idle 0/0; panel 72, staged detail 48, usage 342, detail close and short B4 pass. CPU 8/8, GPU 8/8 and pre-blur CPU 8/8 identical.

A bug found during the build was fixed: the ring-reveal redraw flag had been set after the frame read it.

Not tested: a real hotspot or cellular toggle (owner-run; Windows may refuse tethering for an unpackaged app, in which case the tile shows "Open settings"). On this PC Cellular has no hardware, so its tile falls back to Settings.

Release: target/panel-live-build/release/Awl-Rust-Dev.exe, SHA-256 B52BBC6DB987D2DDF08BBF4328023989CD4B6D3E489B0B6E8ABD064B033BD6CC.

## Drawer redesign: the in-between mock-up plus a settings gear — owner request 2026-12-02, gates frozen before code

The owner approved the "In-between" artboard on the Awl System Panel canvas and asked to add a gear button at the bottom left that opens Windows Settings.

Changes:
- Headings: "Tray · Shown in the sidebar" with the drag hint; "Controls" with "› opens Windows Settings".
- Quick tiles become state tiles: icon top-left, label, then a state line (On, Off, Settings…). The whole tile turns accent when on. Tiles that only open Windows Settings get a small arrow top-right.
- A "Settings" list below: Displays, Personalization, Windows Update, All settings. Each row opens its Windows Settings page.
- The footer's right-hand "All settings" button is replaced by an icon-only gear button at the bottom left, which opens Windows Settings home (`ms-settings:`).
- The attached volume/brightness strip shows each bar's percentage under it. The slim strip on its own, without the drawer, is unchanged.
- Same nine choices, the same drag-to-swap and the same radios. No new dependency, and the drawer and strip sizes are unchanged.

Gates (all must PASS):
1. Layout, for every size in the existing layout matrix:
   - Headings, state tiles, Settings rows and the gear stay inside the inner panel horizontally and never overlap.
   - Every scrolled item is reachable by scrolling.
   - The gear sits in the footer at its left edge.
2. Clicks, on the fake backend:
   - Each Settings row opens exactly its page.
   - The gear opens `ms-settings:`.
   - Rows and the gear never start a drag.
   - Tile actions and the drag-to-swap tests are unchanged.
3. Strip: attached to the drawer, each bar has a percentage label below it, inside the strip. The slim strip's geometry and its existing tests are unchanged.
4. Unchanged:
   - Drawer native (exact input covers every new rectangle; stable surfaces; idle): 2/2.
   - Workspace and fmt.
   - Feature-off CPU 8/8 and GPU 8/8 identity.
   - Exported drawer frames are reviewed by eye.
   - Fresh offline release.

### Drawer redesign result: 2026-12-02, all gates PASS

1. Layout matrix: the core test passes. Headings, state tiles, Settings rows and the gear fit inside the panel and stack without overlap. Every tile and row is reachable by scrolling. The gear sits square at the footer's left edge.
   - One check was scoped: the Settings rows' background box is not clickable. On the 640×300 screen it is taller than the viewport, so it is checked for horizontal fit only, while each row inside it is checked for reachability.
2. Clicks:
   - Core and app-input tests: each row opens exactly its page (`ms-settings:display`, `ms-settings:personalization-background`, `ms-settings:windowsupdate`, `ms-settings:`). The gear opens `ms-settings:`. Rows and the gear never start a drag, and a release off the row does nothing.
   - The existing drag-to-swap and tile-action tests pass. The short-screen scroll test now expects the last Settings row at the bottom of the scroll (it used to expect the last tile there), and still checks that the last tile can be scrolled to.
3. Strip: each bar's percentage label sits under it, inside the strip and clear of the next bar. The knob still reaches 0 and 100. The room for the label eases in over the drawer's first 40 DIP. The slim strip's geometry on its own is unchanged, and its tests pass.
4. Unchanged gates:
   - Drawer native 2/2: 88 cases; exact input covers the new rows and labels; 4 stable surfaces; 0 rebuilds; closed idle 0/0.
   - Workspace: 263 passed, 0 failed, 101 ignored; fmt is clean.
   - Feature-off identity: CPU 8/8, GPU 8/8 and pre-blur CPU 8/8.
   - Exported frames reviewed: the System tab and mid-drag at 1600×900.

Not tested: the real look over frost and real Settings pages opening (owner-run; tests record the URI only and never launch it).

Release: target/drawer-redesign-release/release/Awl-Rust-Dev.exe, SHA-256 268984783B6487B03126173F60988E64EC78686C888E35061D34D83D79C6A0B1.

### Gear moved to the bottom right: 2026-12-02 (owner request)

Gate, frozen before code: the layout matrix asserts the gear's right edge is at the panel's right edge minus PAD, its left edge is right of the panel centre, and it stays square inside the footer. The app input test clicks it at the new place and expects `ms-settings:`. Both pass.
