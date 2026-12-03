# 0.8.0: the name "Awl Flow" — 2026-12-03

Owner decision (2026-12-03, after the 0.7.0 report's naming advice): "Accepted. build under the name "Awl Flow"". The original WPF Awl is "Awl Classic" (not touched, not renamed). Version numbers continue (0.8.0); 1.0.0 is kept for the first public release (VERSIONING.md: major = public release).

## Design (written before any measurement)

Names:
- Program: `Awl-Flow.exe` (cargo bin `Awl-Flow`); releases `releases/Awl-Flow-<version>.exe`. Shown name: "Awl Flow".
- The Awl logo's detail: "Awl Flow v<version>". The overlay window title: "Awl Flow". The startup log line names Awl Flow.
- Data folder: `%LOCALAPPDATA%\Awl-Flow` (settings, search preferences, wallpaper list, sidebar slots, default log). One constant names it.
- Windows package identity (notification access): `Awl.Flow`, publisher `CN=Awl-Flow`, application `AwlFlow`, display name "Awl Flow", executable `Awl-Flow.exe`; identity folder `%LOCALAPPDATA%\Awl-Flow\identity`. Because the identity changes, the owner registers it once more (owner-run script, Windows asks for notification access again). `Unregister-Identity.ps1 -Name Awl.Rust.Dev` removes the old one.
- Auto start: the Run value is named `Awl-Flow`. Turning the switch on or off also removes an old `Awl-Rust-Dev` value, so the old build never starts at sign-in next to the new one. Nothing is changed at startup.
- Unchanged: the repository folder, crate names, the overlay window class and kernel object names (internal, never shown), frozen baselines (old binaries keep their names), history in older docs.

Carry-over (first run of Awl Flow):
- For each of settings.json, search-preferences.json, wallpapers.json and sidebar-slots.txt: if it is missing in `Awl-Flow` and present in `Awl-Rust-Dev`, copy it. Never overwrite, never delete or move the old folder (0.7.0 keeps working). Logs are not copied.

## Acceptance gates (frozen before measuring)

N1. Names (pure): the embedded manifest and the package manifest agree (package `Awl.Flow`, publisher, application id) and the package runs `Awl-Flow.exe`; the logo title is "Awl Flow v" + version; the data paths of all four files are under `Awl-Flow`; the auto-start value name from `...\Awl-Flow.exe` is `Awl-Flow`; no non-test source file outside docs, baselines and history names `Awl-Rust-Dev` except the carry-over and legacy auto-start constants.
N2. Carry-over (pure, temporary folders): copies exactly the missing files; never overwrites a newer file; leaves the old folder byte-identical; a second run copies nothing; a missing old folder does nothing.
N3. Auto start legacy (fake store): on and off each remove `Awl-Rust-Dev` and leave other values; the switch reads `Awl-Flow`.
N4. Owner scripts: Register, Update and Unregister parse without errors (PowerShell parser), accept `Awl-Flow.exe` and `Awl-Flow-<version>.exe`, reject `Awl-Rust-Dev.exe`, and use `%LOCALAPPDATA%\Awl-Flow\identity`. They are not run by the agent.
N5. Unchanged: workspace tests; fmt; capture z-order, A7, A8; app-search native 2/2; Performance native; grab, R6/R7; drawer native (--release) idle 0/0; identity CPU 8/8 and GPU byte-identical to `evidence/baselines/spring-gpu` (a rename must not change a pixel).
N6. Release 0.8.0 as `releases/Awl-Flow-0.8.0.exe`.

Owner-run steps (HANDOFF.md):
1. Quit Awl 0.7.0. If its auto start is on, turn it off first (or let step 4 remove it).
2. Register the new identity: `tools\identity\Register-Identity.ps1 -Binary releases\Awl-Flow-0.8.0.exe`; optionally `tools\identity\Unregister-Identity.ps1 -Name Awl.Rust.Dev`.
3. Start Awl Flow; check wallpaper, favorites, sidebar slots and Config came over; hover the logo: "Awl Flow v0.8.0"; Notifications asks for access again.
4. Config → auto start on: Windows' Startup apps shows Awl-Flow, not Awl-Rust-Dev.

## Result (2026-12-03)

All gates N1–N6 pass. Thresholds unchanged.
- N1 `rename_tests::n1_names_and_data_paths` (data paths; a scan of every product source file with inline test modules removed, itself checked on a sample and on main.rs), the manifest agreement test (package `Awl.Flow`, `Awl-Flow.exe`), `hover_detail::h3_logo_title_shows_the_version` ("Awl Flow v…"), `autostart::tests::h7_command_and_name`. The release exe contains `packageName="Awl.Flow"` and the title "Awl Flow", and neither old name.
- N2 `product::tests::n2_carry_over`.
- N3 `release_070_tests::h7_autostart_switch` (now also: the old value is removed on and off; other values stay).
- N4 the three scripts parse with 0 errors; the name rule accepts Awl-Flow.exe and Awl-Flow-0.8.0.exe, rejects Awl-Rust-Dev.exe, Awl-Rust-Dev-0.7.0.exe and awl-flow.exe; both use `%LOCALAPPDATA%\Awl-Flow\identity`. Not run.
- N5: workspace 384 passed, 0 failed; fmt clean; capture z-order, A7, A8 (39), app-search native 2/2, Performance native 2/2, grab, R6/R7, drawer native (--release) 128 cases idle 0/0; identity CPU 8/8, GPU byte-identical to spring-gpu 8/8.
- N6: releases/Awl-Flow-0.8.0.exe, SHA-256 864EDA1F86F47452B9F749B4E81871FE146CCF626494BBBAED2DEF8806AF4C11.

Notes:
- The first version of the N1 scan stopped at a file's first `#[cfg(test)]`, which in main.rs is on line 3, so it checked almost nothing there. Found before measuring the release; the scan now removes only inline test modules and is itself tested.
- The 0.7.0 auto-start test's expected value name changed from Awl-Rust-Dev to Awl-Flow (the rename), not a relaxed check.
- AGENTS.md's identity rule and VERSIONING.md's release steps now name Awl-Flow (owner's rename).

Not tested (owner steps): registering the new identity and Windows' notification consent; the carry-over on the real data folder; auto start across a real sign-in.
