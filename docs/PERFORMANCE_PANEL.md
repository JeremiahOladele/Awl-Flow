# Top-edge Performance panel — 2026-12-03

Owner request, with a reference image (tabs Dashboard, Media, Performance, Weather, Terminal and LocalSend; Performance shows CPU, GPU, Battery, Storage, Network and Memory cards):
- "a new section … grows out from the top border. To open it, you push your cursor against the edge, then click, and it drops [down] … with the same design as shown in the image. … remove all the other tabs. For now, just the performance tab, and have it show the current information that is shown in the image."

Owner answers (2026-12-03):
- CPU temperature: "Hide it". Windows has no user-mode CPU temperature without a kernel driver.
- Closing: "Click outside or Esc".

Also in this slice: the wallpaper picker's selected-card plate now extends down to cover the name line.

## Design

Section and motion:
- A new runtime section, `__awl_performance`, on the top edge, centred, width min(880, monitor width − 160) DIP and nominal depth 372 DIP. It is reserved like the drawer: inserted at the front of the section list, so existing end-relative indices are unchanged.
- It is closed by default (depth 0). It opens with the shared spring (`Ease::spring`, 0.26 s), and its depth is nominal × growth (within the 10% overshoot room).
- Open: a click on the top border inside the panel's span, i.e. after pushing the pointer against the edge.
- Close: a click outside it, or Esc. Esc is a hotkey registered on the overlay only while the panel is open, and released when it closes.
- The contents ride down with the section's current depth.

Content (DIP, inside the section):
- Tab row: one tab, "Performance", with a gauge icon and an underline, centred.
- Grid (gap 10):
  - Row 1 (112 tall): CPU card and GPU card.
    - CPU: icon, title, model name, "Usage" label, a frosted value box with the percentage, and a usage bar. No temperature line.
    - GPU: the same, plus a temperature line when Windows reports one.
  - Battery card on the right spanning both rows (112 wide): title, a fill rising from the bottom by charge, the state ("Charging", "On battery", "Plugged in") and a large "⚡ N%". It shows "No battery" when there is none.
  - Row 2 (164 tall):
    - Storage: a 270° gauge ring with "N%" and "Used", title, "used / total GB", and a drive pill "C: ⌄"; a click cycles the fixed drives.
    - Network: title, a sparkline of the last 40 download samples, Download and Upload rates, and Total "↓ … ↑ …" since boot.
    - Memory: title, a gauge ring with "N%" and "Used", and "used / total GB".
- Look: cards use the drawer's card fill on the frosted section. Values are white, labels muted, and the accent is the drawer accent. Hovered cards get no effect; the drive pill and tab use the frosted hover.

Data (platform `performance`, one worker thread):
- It samples once per second, only while the panel is visible (open or animating). At rest the worker waits on a condition variable: no polling and no timers. Each sample delivers one snapshot and one wake.
- CPU usage: `GetSystemTimes` deltas. CPU name: the registry `ProcessorNameString`.
- GPU usage: the PDH `\GPU Engine(*)\Utilization Percentage`, summed per engine type, busiest type, capped at 100. GPU name: DXGI adapter 0 description. GPU temperature: `D3DKMTQueryAdapterInfo(KMTQAITYPE_ADAPTERPERFDATA)` (deci-°C, no admin); hidden when unavailable.
- Memory: `GlobalMemoryStatusEx`.
- Storage: fixed drives (`GetLogicalDriveStringsW`, `GetDriveTypeW`, `GetDiskFreeSpaceExW`).
- Network: `GetIfTable2` octet counters summed over up, non-loopback interfaces. Rates come from deltas; a counter going backwards gives rate 0 for that sample.
- Battery: the existing status watcher.
- Nothing is logged except "performance sampling started/stopped".
- New features of the existing windows crate: `Win32_System_Registry`, `Win32_NetworkManagement_IpHelper`, `Win32_NetworkManagement_Ndis`, `Win32_Storage_FileSystem` (if not already enabled). PDH and D3DKMT are declared by hand, as the usage module already does for PDH.

## Acceptance gates (frozen before measuring)

P1. Core layout at scales 1, 1.25, 1.5 and 2, on 1280×720, 1600×900 and 1920×1080 (DIP):
  - every card inside the panel and below the tab row, no two cards overlapping;
  - the battery card spans both rows;
  - every text, ring, bar and pill rect inside its card;
  - the section fits the monitor (depth < height − border).
P2. Formatting (pure):
  - bytes as "B / KB / MB / GB / TB" with one decimal from KB up;
  - rates with "/s";
  - percent rounding;
  - CPU usage from time deltas (idle/kernel/user; zero delta gives None);
  - network rates from octet deltas (a reset gives 0);
  - the history keeps the last 40 samples.
P3. Panel state:
  - a click in the top trigger strip opens it, only inside the span, and only when closed;
  - an outside click closes it; Esc closes it;
  - the growth springs open and settles; depth stays ≤ nominal × (1 + room); it is inactive at rest;
  - the drive pill cycles drives and wraps;
  - nothing samples while closed (fake sampler call count).
P4. Native synthetic preview at 1600×900 and 1280×720 (generated stats, no real machine names), reviewed by eye against the reference layout: tab, CPU and GPU (GPU with temperature, CPU without), Battery, Storage, Network and Memory. Plus a closed frame: the top border is flat.
P5. Unchanged gates:
  - workspace tests and fmt; app-search native 2/2; the drawer native test with idle;
  - identity CPU 8/8;
  - GPU identical to the accepted spring release. If it differs only because the top reserve strip grew, report it and the owner judges by eye (same rule as the spring room);
  - a fresh release.

Owner-run:
1. Push the pointer to the top edge and click: the panel drops down with live values.
2. Click outside or press Esc: it closes.
3. The values look right against Task Manager.
4. With the panel closed, Awl does no sampling (the log shows sampling stopped).

## Result — 2026-12-03

All gates pass.
- P1: `performance::tests::cards_fit_the_panel_without_overlap_at_every_size` (3 monitor sizes, 4 scales).
- P2: `values_format_and_deltas_compute`.
- P3: `opens_from_the_top_strip_closes_outside_and_cycles_drives` (core), and `samples_only_while_enabled_and_sums_engine_types` (platform worker with a fake sampler: 0 calls while closed, about one per second while open, none after closing).
- P4: `performance_panel_review_exports`, generated stats only. Reviewed by eye at 1600×900 and 1280×720 against the reference: tab, CPU (no temperature), GPU (with temperature), battery fill, storage and memory gauges, network sparkline, rates and totals. The closed frame has a flat top border.
- P5: workspace 325 passed, 0 failed, 111 ignored; fmt clean; app-search native 2/2; drawer native (116 cases, idle 0/0). Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases. The reserve did not change the identity frames, so no owner judgement was needed.

Native read-only check on this machine (`native_sampler_reports_availability`, availability flags only):
- available: CPU name and usage, GPU name and usage, memory, 1 fixed drive, network rates and totals;
- not available: GPU temperature. The driver returned success but 0 °C for the only hardware adapter Windows exposes here, so the line hides, as designed. A machine whose driver reports temperature will show it.

Not tested automatically:
- the real open click on the top border, Esc and an outside click on a live desktop;
- live values against Task Manager;
- the feel of the drop.

Release: target/performance-release/release/Awl-Rust-Dev.exe, SHA-256 1E406BD385ADEA3550D3B612DB6F15E7B2BE62F55108905C6831009B611DB5EA.

## Bug: values only update after closing and reopening — 2026-12-03

Owner report: "have the values update live. instead of having to close & open."

Cause: the sampler did deliver a new sample every second, and the frame ran. But a strip repaints its content only when its cached repaint key changes. That key held the drawer's view but not the panel's, so at rest new values never repainted. While the panel moves, its changing shape repaints it, which is why reopening showed new numbers.

Reproduction (written first; it failed with "a new sample must repaint the open panel"): `hover_review_tests::performance_values_repaint_while_open`. It uses a dedicated synthetic window and the panel open and still. It checks that an unchanged frame does not repaint and a new sample does, through a new `Renderer::label_redraws` counter (a plain count like `presents`).

Fix attempt 1: the panel's view for the band is part of the strip repaint key (`performance_for_band`). The reproduction passes, and the unchanged frame still does not repaint.

Gates: workspace 325 passed, 0 failed, 113 ignored; fmt clean; app-search native 2/2; drawer native (116 cases, idle 0/0). Identity CPU 8/8; GPU byte-identical to the accepted spring release in 8/8 cases.

Release: target/performance-live-release/release/Awl-Rust-Dev.exe, SHA-256 F6EE619250B56F1C38BC7C549FC1834AC16E6A90E42703899E03AA8ACC6398C4.
