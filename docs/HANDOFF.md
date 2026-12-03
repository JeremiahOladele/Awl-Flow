# Current checkpoint: v1.0.0 — first public release — 2026-12-03

Branch `main` (one fresh commit, pushed to https://github.com/JeremiahOladele/Awl-Flow). Full earlier history: local branch `history-0.8.0` (never pushed; it holds the November traces and a private address).
Slice: AWL_100.md: clean-up, GitHub, Awl-Flow-Setup.exe, Update Awl, the sign-in update prompt.
Last completed step: release 1.0.0 published, https://github.com/JeremiahOladele/Awl-Flow/releases/tag/v1.0.0 (setup attached, digest matches). All gates U1–U9 pass; see "Result" in AWL_100.md.
Next step: the owner steps below. Not authorized yet: a code-signing certificate, Compressor, Converter, Quick Browse.

Owner steps:
1. Quit the running Awl Flow 0.8.0 (it runs from %LOCALAPPDATA%\Awl-Flow\identity\app).
2. Download Awl-Flow-Setup-1.0.0.exe from https://github.com/JeremiahOladele/Awl-Flow/releases/latest and run it. SmartScreen: More info → Run anyway. Leave "Start Awl Flow when I sign in" as you like, then Install. Awl Flow starts from %LOCALAPPDATA%\Awl-Flow\app.
3. Check: Start menu "Awl Flow"; Settings → Apps lists Awl Flow 1.0.0; the logo detail says "Awl Flow v1.0.0"; your settings and wallpaper are still there.
4. Notifications: Developer Mode is on on this PC, so setup re-registers the identity and Windows asks for notification access again. Setup replaces the old 0.8.0 registration.
5. Search → `>Update Awl`: "Awl Flow is up to date (v1.0.0)".
6. Optional: the old dev copy in %LOCALAPPDATA%\Awl-Flow\identity can be deleted once 1.0.0 works.
The real update and the sign-in prompt can first be seen with the next release (1.0.1).

Known, outside this slice: five older native tests fail (two animation-lag 60 Hz gates, one input-preparation timing, detail_close_lifecycle_native without its generated fixture, hover_scene_texture_totals contour budget). They are not 1.0.0 gates; see AWL_100.md.

Releases:
- releases/Awl-Flow-1.0.0.exe, SHA-256 071DAE7F30B3D03C1F74D876BB7F171270285C2512CD42E699B06479DB40291B
- releases/Awl-Flow-Setup-1.0.0.exe, SHA-256 986720712AA6EE34A454E56202B751E100A4B01D668D8B11E728816FFACAD9CE (the file attached to the GitHub release)

Command Prompt (the installed copy):
```cmd
start "" "%LOCALAPPDATA%\Awl-Flow\app\Awl-Flow.exe"
```

Next release (docs/VERSIONING.md):
```powershell
cargo build --release -p awl; cargo build --release -p awl-setup
```
Then: copy both exes to releases/, commit, `git push`, then
`gh release create v<version> releases\Awl-Flow-Setup-<version>.exe --title "Awl Flow <version>"`
(gh is at %LOCALAPPDATA%\Programs\GitHubCLI\bin\gh.exe, signed in as JeremiahOladele).

# Current checkpoint: v0.8.0 — renamed Awl Flow — 2026-12-03

Branch `main`. Slice: AWL_FLOW_RENAME.md (owner: "build under the name Awl Flow"). Last completed step: release 0.8.0; all gates N1–N6 pass (see "Result" in AWL_FLOW_RENAME.md). Committed. Next step: owner steps below (the identity must be registered again because its name changed). Not authorized: 1.0.0 / a public release, Compressor, Converter, Quick Browse, Update.

Owner steps (PowerShell, in the repository folder):
1. Quit Awl 0.7.0 (if its auto start is on, you can leave it: step 4 removes it).
2. Register the new identity (Windows will ask for notification access again):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Register-Identity.ps1 -Binary .\releases\Awl-Flow-0.8.0.exe
```
   Optionally remove the old registration:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Unregister-Identity.ps1 -Name Awl.Rust.Dev
```
3. Start Awl Flow (lines below). Your wallpaper, favorites, hidden apps, sidebar slots and Config settings should be there (copied from the old folder). Hover the logo: "Awl Flow v0.8.0". Notifications asks for access again.
4. Config → "Start Awl when you sign in" on: Windows' Startup apps lists Awl-Flow, and the old Awl-Rust-Dev entry is gone.
(0.7.0's checks 1–5 still apply on 0.8.0.)

Later updates use the new folder: `.\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Flow-<version>.exe`.

Known, outside this slice: the drawer native test overflows in a debug build (run it with --release); `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` fails, the same on 0.3.0.

Release: releases/Awl-Flow-0.8.0.exe, SHA-256 864EDA1F86F47452B9F749B4E81871FE146CCF626494BBBAED2DEF8806AF4C11.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Flow\identity\app\Awl-Flow.exe" --config config/awl.toml --log target/awl-0.8.0-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Flow\identity\app\Awl-Flow.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.8.0-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: v0.7.0 — pre-release changes (runner speed and sounds, version, Calculator, Coming soon, auto start) — 2026-12-03

Branch `main`. Slice: AWL_070.md (owner request of 2026-12-03). Last completed step: release 0.7.0; all gates H1–H10 pass (see "Result" in AWL_070.md). Committed. Next step: owner check, and the owner's choice of a product name (advice in the 0.7.0 report; nothing renamed; a rename changes the dev identity rule in AGENTS.md and needs the owner). Not authorized: renaming, Compressor, Converter, Quick Browse, Update.

Update the identity copy (quit Awl, then in PowerShell):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Rust-Dev-0.7.0.exe
```

Open owner-run checks:
1. Awl Runner: slower start; every 100 points a chime and a step up in speed; a blip on each jump.
2. Hover the Awl logo: the panel shows "Awl v0.7.0".
3. ">Calculator": type and click sums with brackets, x², √; Enter; Backspace on an empty sum goes back to commands; Esc closes.
4. Compressor, Converter, Quick Browse (and Update Awl) show "Coming soon".
5. Config → "Start Awl when you sign in" on; sign out and in: Awl starts with your wallpaper. It writes a value named Awl-Rust-Dev under your user's Run key; turn the switch off to remove it.
(0.6.0's checks 1–4 remain open if not yet done.)

Known, outside this slice: the drawer native test overflows in a debug build (run it with --release); `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` fails, the same on 0.3.0.

Release: releases/Awl-Rust-Dev-0.7.0.exe, SHA-256 B9817A068CC3B07CFFD89CEDD0267BF3E9841F4704F54BC912A836384B520D27.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config config/awl.toml --log target/awl-0.7.0-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.7.0-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: v0.6.0 — Awl Runner, report in the corner, move cursor — 2026-12-03

Branch `main`. Slice: AWL_RUNNER.md (owner request of 2026-12-03). Last completed step: release 0.6.0; all gates G1–G9 pass (see "Result" in AWL_RUNNER.md). Committed. Next step: owner check. Not authorized: more minigames, Compressor and Converter (still stubs), any further Awl Capture work.

Update the identity copy (quit Awl, then in PowerShell):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Rust-Dev-0.6.0.exe
```

Open owner-run checks:
1. Recording: the report sits in the top-right corner, joined to the top and right border; drag it away and back (it snaps home near the corner); a click still expands; Pause and Stop work.
2. Print Screen, Region: over the drawn box the pointer is the move cursor; on its corners and outside it, the arrow.
3. With no notifications, the Notifications tab shows the idle scene; click it and play (Space/Up/click jump, Down ducks); X closes; other apps get Space again after closing.
4. A notification arriving while playing shows a dot on the tab; closing the game shows it in the list.
(0.5.0's checks 1–7 remain open if not yet done.)

Known, outside this slice: the drawer native test overflows in a debug build (run it with --release, same as before); `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` fails, the same on 0.3.0.

Release: releases/Awl-Rust-Dev-0.6.0.exe, SHA-256 CAF4C68D5FD500671B57FCC2247296A39EDEDE20854D4D3BB6F45167D713074C.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config config/awl.toml --log target/awl-0.6.0-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.6.0-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: v0.5.1 — bug fix of 0.5.0 Awl Capture (bar hidden, Esc quit Awl) — 2026-12-03

Branch `main`. Slice: AWL_CAPTURE_ATTACHED.md (owner request of 2026-12-03). Last completed step: release 0.5.1, the bug fix of the owner's 0.5.0 report (bar hidden under the picking layer; Esc quit Awl). See "0.5.1 bug fix" in AWL_CAPTURE_ATTACHED.md; all gates pass. Committed. Next step: owner check. Not authorized: Compressor and Converter (still stubs), system sound, any further Awl Capture work.

Update the identity copy (quit Awl, then in PowerShell):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Rust-Dev-0.5.1.exe
```

Open owner-run checks (0.5.0's, now on 0.5.1; plus 7):
1. With the topdash closed, the top border is straight: no bump.
2. Print Screen: the bar grows out of the top border as one shape; picking, Screenshot and Record work as in 0.4.0.
3. After a screenshot the desktop is live; the review panel hangs from the top border; Copy, Save as… and Done work; Esc closes it; a click elsewhere does not.
4. Recording: the report hangs from the top border at the top right; click it for time, size, Pause and Stop; Print Screen stops.
5. After a recording: play it in the panel (picture and sound), pause, seek; nothing opens outside Awl.
6. With the review open, click the top border to open the topdash: the review moves down with it, attached, and comes back up as it closes. The same for the report on a narrow screen.
7. Esc closes Awl Capture (and the open Performance panel) without quitting Awl.

Known limits: on a small screen (800×600 at 150 %) the riding review keeps only a thin preview; the report is in the recording (as in 0.4.0); the quality list and hint float under the bar (not sections).
Known, outside this slice: the drawer native test overflows in a debug build (its fixture's `app.len() as u8 * 23`; passes with --release, same before this change); `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` fails, the same on 0.3.0.

Release: releases/Awl-Rust-Dev-0.5.1.exe, SHA-256 A438FAE7B10B616C49F3CA5E2481451B37927328022A453B02D8CC488B446912.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config config/awl.toml --log target/awl-0.5.1-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.5.1-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: v0.4.0 — Awl Capture (screenshots and recording) — 2026-12-03

Branch `main`. Slice: Awl Capture steps 1 and 2, released together as 0.4.0 (owner: "put both screenshot and record as 0.4.0, not separately"). Last completed step: release 0.4.0 rebuilt with recording; all gates pass (AWL_CAPTURE_SCREENSHOTS.md "Result" and "Step 2 result"). Committed. Next step: owner check. Not authorized: Compressor and Converter (still stubs), system sound, any further Awl Capture work.

Update the identity copy (quit Awl, then in PowerShell):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Rust-Dev-0.4.0.exe
```

Open owner-run checks:
1. Press Print Screen: Awl Capture opens on the monitor under the pointer, and the Windows Snipping Tool does not. In `>config`, turn "Print Screen opens Awl Capture" off: Print Screen goes to Windows again.
2. Region (drag a box, drag a corner, drag inside), Window (click one) and Full screen each give the right picture. Awl's frosted border is in it, also with "Hide Awl from recordings" on.
3. The review page: Copy, then paste into another app; Save as… saves a copy; the file is in Pictures › Screenshots.
4. Esc, the close button, Done and a click outside the page all close it; afterwards Awl works normally (hover, panels, search).
5. Print Screen, then Record: Full screen, Window and Region each record the right area; the video plays; the file is in Videos › Screen Recordings.
6. The pill: "Recording started" for 3 s, then the icon; a click shows the time and size growing; Pause and Resume; Stop, or Print Screen, ends it.
7. Mic on: your voice is in the video; Mic off: no sound. Each quality gives the expected size.
8. Awl's frosted border is in the recording, also with "Hide Awl from recordings" on, and afterwards Awl is hidden from other recorders again.
9. The review page after recording: the preview opens the video; Copy, then paste into a folder; Save as… saves a copy.

Known limits: the pill is in the recording; the frost holds still while recording; Awl is visible to other capture apps while recording; Window recording keeps the area from the click; microphone only, no system sound.
Known, outside this slice: the ignored native test `wallpaper_capture::tests::native_gpu_window_capture_fills_full_frame` fails, the same on 0.3.0.

Release: releases/Awl-Rust-Dev-0.4.0.exe, SHA-256 2D3815F0D5B39B0FF643E1DD229C87891ED2FCF570FE7D52D4C9762732308E52.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config config/awl.toml --log target/awl-0.4.0-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.4.0-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: v0.3.0 — Config sliders and bell-curve Performance animation — 2026-12-03

Branch `main`. Last completed step: release 0.3.0. All gates pass (CONFIG_SLIDERS.md "Result"). Committed. Next step: owner check. No further slice is authorized.

Update the identity copy (quit Awl, then in PowerShell):
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; .\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Rust-Dev-0.3.0.exe
```

Open owner-run checks:
1. `>config`: six rows. Up and Down move the highlight; Left and Right change a slider; drag a slider with the pointer.
2. Frost: lower is more see-through, 100% is solid. Element contrast: pills, cards and the sidebar stand out more. Animation speed: everything moves faster or slower. Springiness: 0% means no bounce.
3. Restart Awl: the values are kept (in %LOCALAPPDATA%\Awl-Rust-Dev\settings.json).
4. The Performance panel: the values rise slowly, speeding up then easing in (about 1.6 s at 1.0× speed).

Release: releases/Awl-Rust-Dev-0.3.0.exe, SHA-256 C3C892E580835723F695AE8D0CE5A8EBE13947238AF179731910ECA5E07DD286.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" "%LOCALAPPDATA%\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config config/awl.toml --log target/awl-0.3.0-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process "$env:LOCALAPPDATA\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/awl-0.3.0-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: Quick Browse entry and slider icons — 2026-12-02

Branch `main`. Last completed step: both changes are implemented and all gates pass (QUICK_BROWSE_AND_SLIDER_ICONS.md "Result"). Committed. Next step: owner check. No further slice is authorized; Quick Browse itself needs an owner design (a browser engine; WebView is not allowed).

Open owner-run checks:
1. Type `>`: Quick Browse appears above Config with a globe icon. Choosing it does nothing yet.
2. Drag the volume slider: the speaker shows a cross at 0% and one, two or three waves as the level rises.
3. Drag the brightness slider: the sun's rays grow with the level.
4. The Config switch from the previous checkpoint still works.

Release: target/quick-browse-release/release/Awl-Rust-Dev.exe, SHA-256 06F7B41069AB6C361C606A2733FA7C9C4337E25D0EB64A6A415E49237E4AFC7B.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\quick-browse-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/quick-browse-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process ".\target\quick-browse-release\release\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/quick-browse-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: search placeholder and Config switch — 2026-12-02

Branch `main`. Last completed step: the search-config slice is implemented and all gates pass (SEARCH_CONFIG.md "Result"). Committed. Next step: owner check. No further slice is authorized; the fuller Config UI is a later slice.

Open owner-run checks:
1. Open search: the empty box reads "Search apps, or type > for commands".
2. Type `>` and choose Config. The view shows "Hide Awl from recordings" with a switch. Click it, or press Enter or Space, to flip it.
3. Switch off and record the screen: Awl appears in the recording, and the frosted border now blurs the wallpaper image.
4. Switch on and record again: Awl is absent from the recording.
5. Restart Awl: the last choice is kept.

Release: target/search-config-release/release/Awl-Rust-Dev.exe, SHA-256 92429A04455D462B8932B8637686D13520895906D5F7C4AE4DF6A54FDF59164D.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\search-config-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-config-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process ".\target\search-config-release\release\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/search-config-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: missed switches fixed, faster reveal — 2026-12-02

Branch `main`. Last completed step: the stall fix (attempt 1) and the 600 ms reveal are implemented. The reproduction and all gates pass (WALLPAPER_SWITCHING.md "Result: missed switches and faster switch"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`):
1. Switch quickly several times, including to and from the rotated photos. Each switch starts animating within about a second and lands on the selected wallpaper.
2. The reveal feels faster but still smooth.
3. If a switch still seems stuck, send the newest %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log.

Release: target/switch-speed-release/release/Awl-Rust-Dev.exe, SHA-256 DC5F8057303057D781F54682DA0D5F5C24C2CDAA0053322227572C628F235832.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\switch-speed-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/switch-speed-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process ".\target\switch-speed-release\release\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/switch-speed-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: switch fixes (rotated photos, border colour) — 2026-12-02

Branch `main`. Last completed step: both bugs fixed (attempt 1 each). The reproductions and all gates pass (WALLPAPER_SWITCHING.md "Result: shifted image and grey border"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`):
1. Switch to one of the photos that showed the jump: the animation shows the same framing as the final wallpaper, so there is no jump at the end.
2. White → black (and back): the border darkens (lightens) progressively as the shape passes, with no snap at the end.
3. Smoothness is unchanged in this build. If it still stutters, send the newest %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log.

Release: target/overlay-frost-release/release/Awl-Rust-Dev.exe, SHA-256 FA94AF4BBA6AD1FC74FF0839D70B6CD1A0AAEC64852FC5BEF714B72C5D41DC4D.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\overlay-frost-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/overlay-frost-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process ".\target\overlay-frost-release\release\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/overlay-frost-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: overlay fix attempt 2 (top-level overlay) — 2026-12-02

Branch `main`. Last completed step: fix attempt 2 of 3 is implemented. The reproduction and all gates pass (WALLPAPER_SWITCHING.md "Attempt 2 result: 2026-12-02"). Committed. Next step: owner check. One fix attempt remains. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`), with contrasting wallpapers:
1. The desktop dims and the new wallpaper fills the growing shape, then covers the screen; no jump at the end.
2. Open app windows are never covered by the animation.
3. Nothing is left on screen afterwards, and the desktop icons come back.
4. If it still shows only the outline, send the newest %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log.

Release: target/overlay-layer-release/release/Awl-Rust-Dev.exe, SHA-256 906C8A0C23DBF52E14CAE293701A1C421B3AC085CE48818D3F5CC17BDBBED10A.

Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\overlay-layer-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/overlay-layer-owner.log
```

PowerShell:
```powershell
cd "C:\Users\USER\Desktop\Awl-Rust"; Start-Process ".\target\overlay-layer-release\release\Awl-Rust-Dev.exe" -ArgumentList '--config config/awl.toml --log target/overlay-layer-owner.log'
```

Earlier checkpoints follow.

# Current checkpoint: overlay cover host fix — 2026-12-02

Branch `main`. Last completed step: fix attempt 1 of 3 is implemented. The reproduction and all gates pass (WALLPAPER_SWITCHING.md "Cover host result: 2026-12-02"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`):
1. Local → local and Engine → local: the desktop dims and the new wallpaper fills the growing shape, then covers the screen with no jump at the end.
2. Desktop icons stay visible above the animation.
3. If it still shows only the outline, send the newest %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log.

Release: target/overlay-host-release/release/Awl-Rust-Dev.exe, SHA-256 8BBA69CCE144F9A10FF2DD9A20B2DADB251AC191B74F634BBEBF38D4ACB85A3D.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\overlay-host-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/overlay-host-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: overlay fix (animation, green border) — 2026-12-02

Branch `main`. Last completed step: fix attempt 1 is implemented. The reproduction and all gates pass (WALLPAPER_SWITCHING.md "Bug result: 2026-12-02"). Committed. Next step: owner check. Two fix attempts remain per bug. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`):
1. Switching between local wallpapers shows the dim and the growing shape.
2. The border colours match the wallpaper (an almost white wallpaper gives a light border, not green).
3. If it still feels slow, send the newest %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log. Its `ms=` values show where the time goes.

Release: target/overlay-fix-release/release/Awl-Rust-Dev.exe, SHA-256 E45D92A521500EE18A68D19AB0D9C489E0D66B9134F63A8A6B30DE1BF35E38F2.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\overlay-fix-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/overlay-fix-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: wallpaper switch overlay — 2026-12-02

Branch `main`. Last completed step: the dim overlay and centre shape for every switch are implemented, and all frozen gates pass (WALLPAPER_SWITCHING.md "Result: 2026-12-02"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks, from the picker (`>wallpaper`):
1. Local → local, Engine → local, local → Engine and Engine → Engine. The desktop dims slightly, a rounded triangle, square or pentagon grows from the centre with the new wallpaper inside, and the border recolours as the shape passes.
2. There is no jump or flash when the animation ends, especially when switching to a local image.
3. After switching to a local image, the border keeps the new wallpaper's colours.

Helper logs: %LOCALAPPDATA%\Awl-Rust-Dev\logs\wallpaper-switch-<pid>.log. `continuity=` says which path ran: exact frame, replay, still wallpaper or plain switch.

Release: target/overlay-reveal-release/release/Awl-Rust-Dev.exe, SHA-256 2AE72E99E231298A00FE48F4C23255F50CF962914109F6CE777A350644BFF70C.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\overlay-reveal-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/overlay-reveal-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: picker stays open on a local switch — 2026-12-02

Branch `main`. Last completed step: bug fix attempt 1 is implemented. The reproduction and all gates pass (WALLPAPER_PICKER.md "Bug result"). Committed. Next step: owner check. Two fix attempts remain if it still closes. No further slice is authorized.

Open owner-run checks:
1. Open the picker and cycle onto a local wallpaper. The wallpaper changes, and the picker stays open with ← → still working.
2. Engine wallpapers still switch, and the picker stays open.
3. Clicking another app or outside search still closes it.


Release: target/picker-focus-release/release/Awl-Rust-Dev.exe, SHA-256 8ACA4B98F87F835A6ED6242A7094985FDA68DE8B0A9735F53057012E1F1D1DEF.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\picker-focus-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/picker-focus-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: wallpaper picker, both-side add, names, switch on selection — 2026-12-02

Branch `main`. Last completed step: the slice is implemented and all frozen gates pass (WALLPAPER_PICKER.md, "Result: add on both sides…"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks:
1. Cycle with ← → or the wheel. Each wallpaper the row stops on is applied, with no Enter needed. Cycling fast applies only where you stop.
2. With enough wallpapers to fill the screen, there is a "+" at both ends.
3. Click the middle wallpaper's name, or press F2. Type a name and press Enter; Esc cancels; an empty name restores the default.
4. Engine ↔ local switching still works while cycling.

Release: target/picker-auto-release/release/Awl-Rust-Dev.exe, SHA-256 BE1AE9039BB2CB2869D28F553F46ABC979D561F40AC41DE04110C3AE6FB13F08.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\picker-auto-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/picker-auto-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: wallpaper picker repair — 2026-12-02

Branch `main`. Last completed step: the local → Engine fallback and the one-third panel are implemented. Gates pass, with one gate defect reported (a 2160 DIP screen is capped at 440, WALLPAPER_PICKER.md "Repair result"). Committed. Next step: owner check. No further slice is authorized.

Open owner-run checks:
1. Set a local wallpaper, then pick a Wallpaper Engine item. Engine should switch. There is no shape reveal on this path; the helper log says `continuity=plain_switch`.
2. The other three directions still work.
3. The picker panel is about a third of the screen tall, and the cards and add sheet fit.

Release: target/picker-repair-release/release/Awl-Rust-Dev.exe, SHA-256 AF1041809DE193E9CF819D87C0AA65EFE9DBE14931FDC9C610E74B16A7A27E8D.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\picker-repair-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/picker-repair-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: wallpaper picker — 2026-12-02

Branch `main`. Last completed step: the picker is implemented, all frozen gates pass (WALLPAPER_PICKER.md "Result"), and it is committed. Next step: owner check of real switching. No further slice is authorized.

Open owner-run checks:
1. Open app search, type `>`, and pick Wallpaper. The section widens to both screen edges and shows a "+" card.
2. Click "+" → "Choose a file": add a local image. Also add a Wallpaper Engine project.json.
3. Click "+", paste a Workshop link (Ctrl+V), then Add. Try one you're subscribed to and one you aren't.
4. Browse by dragging, scrolling and pressing ← →. The middle card should grow and lift smoothly.
5. Pick a Wallpaper Engine item: Engine should switch (with the reveal if Engine is running).
6. Pick a local image: Engine's wallpaper should close on that monitor and the Windows wallpaper should be set.

Release: target/wallpaper-picker-release/release/Awl-Rust-Dev.exe, SHA-256 EBCED44E4A5275AC60EE3D6F0146A3BC26D13DE80BFA18E35504BC1A6B334420.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\wallpaper-picker-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/wallpaper-picker-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: app search command mode — 2026-12-02

Branch `main`. Last completed step: command mode is implemented, all frozen gates pass (APP_SEARCH_COMMANDS.md "Result"), and it is committed. Next step: owner check. No further slice is authorized; each command's behaviour is a separate, future slice.

Open owner-run checks:
1. Open app search and type `>`. The four commands should replace the apps.
2. Type `>con`: only Converter is listed.
3. Clicking a command or pressing Enter does nothing yet, and search stays open.
4. Backspace past `>` brings the apps back.

Release: target/search-commands-release/release/Awl-Rust-Dev.exe, SHA-256 F0782EDDB60B41D96EC6A18F540E3874EF42F69D531BF52C5DD2388FBEBD1FA3.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\search-commands-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-commands-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: snapshot on reveal + gear at the bottom right — 2026-12-02

Branch `main`. Last completed step: both changes are implemented, all frozen gates pass (WALLPAPER_BLUR_PROTOTYPE.md "Snapshot on reveal result", RIGHT_SYSTEM_PANEL.md "Gear moved"), and they are committed. Next step: owner check. No further slice is authorized.

Open owner-run checks:
1. In a maximized or fullscreen app, reveal the left dock, the drawer and app search. The frost should show the app, not the wallpaper. The log shows `frost_snapshot ... reason=reveal` on the first opening after a window change.
2. The gear sits at the bottom right of the drawer and opens Windows Settings.

Release: target/reveal-frost-release/release/Awl-Rust-Dev.exe, SHA-256 237559D94EEE8EDE1393460F9D3F26D3F4EF1D2DD12929D98AD6075E3E05A5F3.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\reveal-frost-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/reveal-frost-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: drawer redesign (in-between mock-up + settings gear) — 2026-12-02

Branch `main`. Last completed step: the drawer redesign is implemented, all frozen gates pass (RIGHT_SYSTEM_PANEL.md "Drawer redesign result"), and it is committed. Next step: owner look check. No further slice is authorized.

The drawer:
- Tray heading with the drag hint.
- "Controls" state tiles, with an arrow on tiles that only open Windows Settings.
- A Settings list: Displays, Personalization, Windows Update, All settings.
- A gear at the bottom left that opens Windows Settings home.
- Percentages under the attached volume/brightness bars.

Open owner-run checks:
1. The look over the frosted border.
2. Each Settings row and the gear open the right page.
3. Drag-to-swap still works.

Release: target/drawer-redesign-release/release/Awl-Rust-Dev.exe, SHA-256 268984783B6487B03126173F60988E64EC78686C888E35061D34D83D79C6A0B1.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\drawer-redesign-release\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/drawer-redesign-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: frosted sections + screen-snapshot frost — 2026-12-02

Branch `main`. Last completed step: the slice is implemented, all frozen gates pass (WALLPAPER_BLUR_PROTOTYPE.md "Frosted sections and screen-snapshot frost result"), and it is committed. Next step: owner look acceptance. No further slice is authorized.

- Sections inside the border are frosted at tint 0.8 (`section_tint_opacity`).
- The frost blurs a screen snapshot. It is retaken only when windows open, close, move, minimize or change focus, or when the wallpaper changes, 300 ms after things settle, and never while the border is hidden.
- In snapshot mode Awl is excluded from screen capture. To record Awl, set `source = "wallpaper"` in config/awl.toml [theme.wallpaper_blur].

Open owner-run checks:
1. Look of the frosted sections and border over real windows.
2. Moving, opening and minimizing a window updates the frost after it settles. An idle desktop never updates it. The owner log shows one `frost_snapshot` line per capture.
3. With `source = "wallpaper"`, Awl appears in screenshots again.

Release: target/snapshot-frost-build/release/Awl-Rust-Dev.exe, SHA-256 7A8A17529AF6BB7F0226C00190B2EF99C238F782C6EF07E55BC60BC5D7E1D442.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\snapshot-frost-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/snapshot-frost-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: frosted-glass border — 2026-12-02

Branch `main`. The border now shows the wallpaper blurred under a 60% tint, using the existing wallpaper-blur pipeline. The source is the Wallpaper Engine active preview when that is running, otherwise the Windows wallpaper. All gates pass (WALLPAPER_BLUR_PROTOTYPE.md "Frosted border result"). Owner look acceptance is open. Tune it in config/awl.toml [theme.wallpaper_blur].

Release: target/frost-build/release/Awl-Rust-Dev.exe, SHA-256 D05FF49CA9FF230826C8F89B7F90F84497D439EE78E3BF5660B58ADEE1A31657.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\frost-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/frost-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: polish (clock roll speed, weekday size, dock pill contrast, strip clicks) — 2026-12-02

Branch `main`. The owner confirmed slice 5 works. Polish this turn:
- clock roll slowed to 0.8 s;
- only the weekday text is smaller;
- dock inner category pills have more contrast;
- clicks on the attached volume/brightness strip keep the drawer open.

Workspace 254/0/99; drawer native 88, panel 72 and short B4 pass; CPU 8/8 and GPU 8/8 identical. Exported sidebar, dock and clock frames reviewed.

Release: target/polish-build/release/Awl-Rust-Dev.exe, SHA-256 60DDE4D2DD83BA4EC00579B89F5FDAEAA6135DBA77987E9E67F6EA4137D328BA.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\polish-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/polish-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: real hotspot/cellular switches, live states, look tweaks, clock roll — 2026-12-02

Branch `main`. All slice-5 gates pass (RIGHT_SYSTEM_PANEL.md "Slice 5 results"). Owner desktop acceptance is open.

Release: target/panel-live-build/release/Awl-Rust-Dev.exe, SHA-256 B52BBC6DB987D2DDF08BBF4328023989CD4B6D3E489B0B6E8ABD064B033BD6CC.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\panel-live-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-live-owner.log
```

Exact next step: the owner checks:
- the Hotspot tile reflects the real state and switches it (real device change, owner-run);
- the drawer inner panel and border;
- the date size, pill contrast and minute roll.

Earlier checkpoints follow.

# Current checkpoint: drawer drag-to-swap + animations, live Wi-Fi state, ring reveal, dock→Home — 2026-12-02

Branch `main`. All slice-4 gates pass (RIGHT_SYSTEM_PANEL.md "Slice 4 results"). Owner desktop acceptance is open.

Release: target/drawer-motion-build/release/Awl-Rust-Dev.exe, SHA-256 BB370E56BF37BF9B74B228404711B0DBAADDB4E6EE25D45683D1B9C7200EECAA.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\drawer-motion-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/drawer-motion-owner.log
```

Exact next step: the owner checks drag-to-swap and the animation feel, the Wi-Fi tile while connecting, usage rings on a hover detail, and opening an app from Favorites/Pinned landing on Home.

Earlier checkpoints follow.

# Current checkpoint: system panel UI overhaul (slice 3) — 2026-12-02

Branch `main`. Built from the approved mock-up:
- tray with Edit/Done;
- six Windows-style quick tiles and an All settings footer;
- the volume/brightness strip attached to the drawer's edge;
- drawer max 438 DIP;
- Airplane mode and hotspot open Settings.

All slice-3 gates pass (RIGHT_SYSTEM_PANEL.md "Slice 3 results"). Owner desktop acceptance is open.

Release: target/panel-overhaul-build/release/Awl-Rust-Dev.exe, SHA-256 73C965A0FBAF51E69ACB66708893FD9DF4A3A366BFE3D0FDA933168BCE3E57CA.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\panel-overhaul-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-overhaul-owner.log
```

Exact next step: the owner checks pull/close, the attached sliders, tray actions, Edit swaps (they persist across restart), and the quick tiles opening Settings. Identity spike C–F outputs are still not recorded; the owner can paste them.

Earlier checkpoints follow.

# Current step: system panel UI overhaul — mock-up for owner review — 2026-12-02

Branch `main`, no product code changed this turn. The owner asked for a mock-up before any implementation. An interactive design canvas is published (private) at https://claude.ai/artifact/AxzyBfnmhsPZfchpizSrVc:
- the 1600×900 screen with the drawer open and the sidebar tray;
- the 512×884 drawer, with the Notifications/System tabs, three swappable tray slots (Wi-Fi, Bluetooth, Battery by default), Sound/Brightness sliders, a controls grid and a Settings list.

Tweaks: accent, filled/outline tiles, 3/4 columns, sliders on/off. Controls with an arrow are Settings-only in the real app, per SYSTEM_CONFIGURATION_FEASIBILITY.md. Mobile hotspot is shown as a toggle, but a native hotspot toggle needs a new owner-approved capability.

Identity spike: ACL before/after/rollback files exist in the spike folder and the package is not registered now. The spike's own output (commands C/E) was not shared, so the results are not recorded.

Exact next step: the owner reviews and adjusts the mock-up. Then freeze gates for the overhaul slice and implement. Do not implement before the owner approves the design.

Revision 2026-12-02 (owner feedback "too busy, like the Windows tray"):
- The drawer now has tabs, the three tray slots, and six Windows-style quick tiles (Airplane mode, Mobile hotspot, Cellular, Cast, Project, Nearby sharing), plus an "All settings" footer.
- Removed: Location, Microphone, Camera, VPN, Do not disturb, Night light, Energy saver, Accessibility, the Settings list and the horizontal sliders.
- The slim volume/brightness strip stays attached to the drawer's left edge and slides out with it instead of collapsing.
Still awaiting owner approval before implementation.

Earlier checkpoints follow.

# Current checkpoint: section growth, detail rings/X, detail close — 2026-12-01 (owner: "All good", accepted)

Branch `main`. Three owner bugs fixed (DECISIONS.md):
1. Edge-opened panels sometimes didn't grow. An edge-contact change discarded the final live input region, and the stale window region clipped the panel. Fixed, with a regression test.
2. Usage rings now require a running process. Favorites no longer match Android windows by the shared host executable.
3. Closing an app with the detail X now dismisses the detail once the window is gone or hidden.

Workspace 245/0/99; detail close, staged detail 48, usage 342, panel 72, drawer 88, short B4 pass; CPU 8/8 and GPU 8/8 identical. Not verified on the owner's desktop.

Release: target/section-fix-build/release/Awl-Rust-Dev.exe, SHA-256 540D6058552B5CA23EDE08230AF31D68F191F833546F1003D79455729ED8B534.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\section-fix-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/section-fix-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: search focus from any app + edge activation diagnostics — 2026-12-01 (owner: "both work now", accepted)

Branch `main`.
- Search now takes keyboard focus even when another app (such as Discord) owns the foreground. The fix was reproduced and passes a native cross-process test 5/5.
- Slim-control edge failures were not reproduced. The stale-hold repair and quick_edge diagnostics are added. Owner: reproduce once and share target/focus-edge-owner.log lines containing quick_edge / quick_held_repaired.
- Workspace 243/0/99; CPU 8/8 and GPU 8/8 identical.
- Not verified on the owner's desktop.

Release: target/focus-edge-build/release/Awl-Rust-Dev.exe, SHA-256 62D33E984F259094981B70E7D891E17D99788DAD04849E626375AC851D1FD834.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\focus-edge-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/focus-edge-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: drawer release + covered-panel clipping fixes — 2026-12-01

Branch `main`. Two owner-reported bugs fixed (DECISIONS.md):
1. The drawer closed right after a pull. Our own capture release (WM_CAPTURECHANGED → Cancel) was treated as Escape. Now only an outside press or a drag back closes it.
2. Open panels were cut by a hard line under a covering window. The drawer/slim controls, app search, background and power panels now keep their live extent clear of windows and opaque cuts, as detail and overflow already did.

Regression tests reproduce both bugs. All checks pass: workspace tests, drawer native 88, panel 72, staged detail 48, short B4, exact outlines, idle 0/0, CPU 8/8, GPU 8/8. The draw-first timing shows the same owner-accepted first-frame vsync miss. Not verified: the owner's desktop and virtual-desktop case. The detail panel already had this protection, so if it still cuts, a screenshot is needed.

Release: target/drawer-fix-build/release/Awl-Rust-Dev.exe, SHA-256 81438E9204DD5161181FC1AA2EB009BA688C7843645DF6D43D01ADA3EDD75590.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\drawer-fix-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/drawer-fix-owner.log
```

Exact next step: the owner quits Awl (Ctrl+Alt+Shift+Q), runs the line above, pulls the drawer past its edge and releases, and opens the drawer, search, background and detail panels with a window open. Identity spike C–F are still owner-only.

Earlier checkpoints follow.

# Current checkpoint: drawer stays open + animation lag checkpoint 2 — 2026-12-01 (owner: "smooth now", accepted by eye)

Branch `main`. Drawer: an open drawer holds the right edge until an outside click or a drag back (unit-tested; owner desktop check open). Animation: attempts 1–3 used, see ANIMATION_REPAIR.md "Attempt 3 result":
- exact adaptive extractor gives identical outlines;
- owner-approved "draw first, input follows" while moving;
- visual frame work is 1–2 ms median, down from 29–165 ms;
- the frozen p95 gate was missed only by the first frame's vsync wait, and the checkpoint is STOPPED as reported;
- all correctness gates pass.

New release: target/animation-lag-build/release/Awl-Rust-Dev.exe, SHA-256 FDBF81777F079F45E58E4389815C51D421203BC7FE5F2CA16EA2E8546887E00B. Earlier releases untouched.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\animation-lag-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/animation-lag-owner.log
```

Exact next step: the owner quits Awl (Ctrl+Alt+Shift+Q), runs the line above, and judges search, dock, borders and the drawer by eye. Then the owner decides whether to accept or redirect the first-frame gate miss. The live_input log lines show real install timing. Identity spike C–F are still owner-only and not run.

Earlier checkpoints follow.

# Current checkpoint: right-edge panel slice 2 (drawer on screen) — 2026-12-01

Branch `main`, no remote. Slice 2 is software-complete, and all frozen gates pass (see RIGHT_SYSTEM_PANEL.md "Slice 2 results"). Owner desktop acceptance is OPEN.

Last completed:
- Drawer pulled left from the slim volume/brightness strip, with Notifications ("Notification access not enabled") and System tabs.
- Three sidebar slot selectors and all 38 settings rows.
- Inline Wi-Fi/Bluetooth toggles confirmed by actual StateChanged, with a Settings fallback.
- Sidebar slots drawn by setting.
- Owner decisions this slice: permanent right-strip reservation; 512 DIP drawer cap; skip of the unused text clip.

New release: target/system-drawer-build/release/Awl-Rust-Dev.exe, SHA-256 1D7C6C53F4B0F1BB41A294A87544FCFE51B54513081747282E11EFAFE1C08C80. Earlier release directories are untouched.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\system-drawer-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/system-drawer-owner.log
```

Exact next step: the owner quits the running Awl (Ctrl+Alt+Shift+Q), starts the command above, and runs the checks in OWNER_VERIFICATION.md. Real Wi-Fi/Bluetooth toggles and Settings launches are owner-run only. Identity spike commands C–F remain owner-only and not run. The notification feed is a later checkpoint after a successful spike.

Commands: `cargo test --workspace --offline`; native gates are listed in RIGHT_SYSTEM_PANEL.md slice-2 results; `powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/system-drawer-build/release/Awl-Rust-Dev.exe -Output target/system-drawer-legacy`.

Earlier checkpoints follow.

# Current checkpoint: right-edge panel slice 1 (core model) — 2026-12-01

Branch `main` (renamed from `master` on 2026-12-01 at owner request; older entries below say master). No remote is configured. Experiment branch `codex/b2-raster-experiments` kept unmerged at owner request.

Git housekeeping done this turn (owner request):
- All prior uncommitted work is committed in three commits: AGENTS.md; product code plus `assets/`; docs. `assets/` was referenced by build.rs and tests but had never been committed, so a clean checkout could not build before.
- Repo-local `core.autocrlf=false`, so `.gitattributes` (LF) governs. 295 CRLF/mixed working files were re-checked-out as LF; the index was already LF.
- Removed four partial temp objects (about 117 MB) left by interrupted git writes, then ran a normal `git gc`. fsck is clean apart from dangling objects, which were kept.

Last completed: slice 1 of RIGHT_SYSTEM_PANEL.md (gates frozen in that file before code). New `crates/core/src/system_panel.rs`:
- setting catalog (38 entries, URIs checked against SYSTEM_CONFIGURATION_FEASIBILITY.md)
- three distinct sidebar slots with swap-on-assign and versioned, bounded persistence
- pull-versus-slider gesture arbitration
- CPU f64 drawer geometry and configuration layout with scrolling
- radio toggle state machine (fake backend only)
- ephemeral notification feed model (default NotEnabled, capped at 256, redacted Debug)

All 8 slice-1 gates PASS: 7 new tests, workspace 230 passed/0 failed/92 ignored (baseline exit 0), `cargo fmt --check` clean. No dependency, Windows feature, HWND or architecture change.

NOT done or NOT tested: no drawing, main-loop wiring, Windows radio backend or slot file use in the app, so nothing is visible yet. No native, idle or legacy CPU8/GPU8 gates were run (nothing native changed). No release. The four-surface byte budget still needs to be frozen from an approved allocation before slice 2 measures it.

Identity spike (sibling folder `C:\Users\USER\Desktop\Awl-Identity-Spike`, outside this repo): its own HANDOFF records that the owner approved ten Windows features and the executable was built offline. This file previously said "unbuilt"; that was stale. SHA-256 `F14C87BEC6DE4FCA761E5BFDCA198145B7432B3AE356084E73D7F84DAC862DE7` re-verified 2026-12-01; package not registered. Commands C–F in its OWNER_COMMANDS.md have NOT been run. They are owner-only: standalone baseline, ACL save + register + ACL compare, identity/consent/count run, rollback. Agents must not run them. A failed spike stops/reports. The panel shows "Notification access not enabled" regardless until a later feed checkpoint.

Exact next step: owner runs spike commands C–F (optional; they do not block the panel) and authorizes panel slice 2. Slice 2 is the platform radio backend plus slot file wiring, drawing of the drawer/tabs/config list in the existing right strip, and the full checkpoint1 frozen gates (matrix, native input, idle, CPU8/GPU8, fresh release).

Commands for the owner:

```powershell
cargo test -p awl-core --offline --lib system_panel
```

Latest delivered release is unchanged (no new release this turn):

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: identity spike artifacts prepared — 2026-11-30

Branch master/HEAD56a2a53; Git read-only. Current owner STOP is after step4 review artifacts/commands, BEFORE enabling Cargo features, building, registration or access. Sparse identity in principle and artifact preparation are already approved; do not ask again. Exact Windows feature set needs approval before enabling/building. Registration/access remain separate owner-run approvals.

Last completed: isolated sibling crate C:/Users/USER/Desktop/Awl-Identity-Spike, executable Awl-Identity-Spike.exe only; Rust sources, package/embedded manifests, three synthetic PNGs, ACL save/compare and guarded build/validation scripts. Full actual manifest contents, exact command blocks and expected outputs: IDENTITY_SPIKE_REVIEW.md (same as sibling README.md). Product Cargo manifests/lock/dependencies hash-checked unchanged. No Cargo command, spike lockfile/executable or device writes. No package/cert/trust/Developer Mode/elevation/notification-access changes.

Validation: Rustfmt parse/check; matching name/publisher/AwlIdentitySpike ID and correct uap3/rescap/executable; SDK mt embedded-manifest validation; MakeAppx /nv metadata sanity (NOT installability); PowerShell scripts and command blocks parse; PNG size/mode/signature; feature-disabled/isolation/product-Cargo checks. Source Windows type/link/runtime validation is deferred because features are unapproved. ACL snapshot script is prepared, not run; baseline must be after exe preparation and before registration.

Exact next step: owner reviews packet and approves/revises the nine windows0.62.2 features (std,ApplicationModel,Foundation,UI_Notifications_Management,Win32_Foundation,Win32_Storage_Packaging_Appx,Win32_System_WinRT,Win32_System_Threading,Win32_UI_WindowsAndMessaging), including seven implied parent features listed there and the disabled local spike-api gate. Only then configure/build the isolated crate offline in a later turn. No registration/access even after feature approval unless separately owner-approved; owner runs those commands. All runtime spike gates remain unproven; failure stops/reports.

Panel/settings can proceed independently in a later turn, Notifications access not enabled. Inline Wi-Fi/Bluetooth now required for checkpoint1 where native permission allows, confirmed by StateChanged and explicit Settings fallback. HARD RULE in AGENTS.md: NO automated test changes any real device setting; action tests use fakes, actual radio/hotspot/airplane/device changes owner-run only. Frozen RIGHT_SYSTEM_PANEL.md gates unchanged. No product UI implementation this turn, no new release. Broader animation lag and older owner-run checks remain open.

Latest delivered release unchanged; not a new spike/release command:

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Changed files/source paths and suggested commit are in IDENTITY_SPIKE_REVIEW.md. External crate is outside product Git; no commits/staging. Earlier checkpoints follow.

# Current checkpoint: sparse identity spike research — 2026-11-30

Branch master/HEAD56a2a53; Git read-only. OWNER approved sparse identity only with conditions recorded in DECISIONS.md; do not ask again about identity in principle. Current requested STOP is after research/plan, BEFORE any registration, trust/certificate change or UI. This stop boundary remains in force after the owner's continue message.

Last completed: read-only local prerequisite/parameter-set checks, official API/deployment research, exact proposed registration/rollback commands and future minimal tool contract in NOTIFICATION_IDENTITY_SPIKE.md; every setting mapped in SYSTEM_CONFIGURATION_FEASIBILITY.md. Windows26300.9974/26H2, Developer Mode already enabled, process not elevated, Add-AppxPackage RegisterSet supports ExternalLocation, SDK10.0.28000.0 tools present, isolated spike identity absent. Four proposed PowerShell blocks parse without syntax errors; none executed. No manifest/tool generated or built; no runtime spike gate measured/passed. No notifications read or permission requested.

Exact next step: owner reviews the proposed current-user loose sparse registration and rollback commands. In a later authorized turn prepare/review the isolated test artifacts; owner explicitly approves and runs only the exact deployment commands. No automatic registration, certificate import, trust/policy/elevation fallback or full installer. If spike fails, stop/report with no UI built on it. Native UI-thread consent feasibility and the API's lack of a max-count fetch argument are called out in the plan.

After the spike prerequisite passes, first UI checkpoint is drawer/two tabs/three configurable sidebar slots/system settings, Notifications access not enabled by default. Real feed is later and opt-in, event-driven with bounded owned contents cleared on close/revocation/off. All RIGHT_SYSTEM_PANEL.md frozen acceptance remains unchanged; native rendering/HWND/data-folder/installer scope unchanged. Actual device actions/notification grant remain owner-run. Existing launch/detail/Godot owner checks and broader animation lag remain open.

No product source/dependency/build/install changes or new release this turn. Latest delivered release remains unchanged:

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Changed docs: DECISIONS.md; RIGHT_SYSTEM_PANEL.md; NOTIFICATION_IDENTITY_SPIKE.md; SYSTEM_CONFIGURATION_FEASIBILITY.md; HANDOFF.md; OWNER_VERIFICATION.md; PROGRESS.md. Suggested commit: Record sparse identity spike plan and system settings feasibility.

Earlier checkpoints follow.

# Current checkpoint: right-edge system panel — 2026-11-30

Branch master/HEAD56a2a53; Git read-only. Last completed: inspected native quick controls, fixed sidebar status mappings, Win32 manifest and Microsoft notification-listener requirements. Concrete interaction/settings proposal and frozen gates: RIGHT_SYSTEM_PANEL.md. Product implementation has not started; no new release or installation/settings changes.

Exact next step: owner chooses a real Windows notification feed with development package identity/capability, or standalone Awl-only notifications. AGENTS.md requires approval before architecture changes; the standalone executable has no package manifest/notification-listener capability. No private database or scraping workaround. After that decision, implement the approved panel and run the frozen gates. Notification access and real device actions remain owner-run. No feature gates measured yet. Previous launch/detail/Godot owner checks and broader animation lag remain open.

Latest delivered release remains unchanged; this draft is not a release:

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Earlier checkpoints follow.

# Current checkpoint: portable Godot discovery — 2026-11-30

Branch master/HEAD56a2a53; Git read-only. Completed the requested registration repair: the supplied .exe-suffixed path is a folder, and its unique non-console executable now has a current-user Start-menu Godot shortcut. Before:AppsFolder entry absent. After:exact target preserved,AppsFolder entry present and Shell item resolves; all true, no app launched. Existing registrations were not overwritten. Boolean evidence:target/portable-registration.log. Details/changed files:PORTABLE_APP_REGISTRATION.md.

Last completed: native registration and bounded catalog resolution check. Exact next step: owner quits the running Rust Awl with Ctrl+Alt+Shift+Q and restarts using the command below, then searches Godot and tests launch. Catalog loads at startup. Real app launch remains owner-run. No Rust/config changes or new build in this slice; previous release gates remain the recorded results below. All release directories/commands remain untouched. Broader animation lag remains open; no adaptive work started.

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Earlier checkpoint/release evidence follows.

<!-- DETAIL_ACTIONS_START -->
# Current dock/detail actions checkpoint — 2026-11-30

Branch master, HEAD56a2a53; Git read-only, no staging/commit. Pinned/Favorites collapse after successful app selection; name-only app hover expands usage on detail-body entry; tiny red X requests normal close on a saved, revalidated window lifecycle. Existing 200 ms dwell/150 ms leave grace remain. No new dependencies, HWNDs or architecture.

Last completed: final offline build and all selected gates PASS:222 workspace tests/0 failed/90 ignored; format/whitespace;48 staged covered-edge states; generated normal close/stale/dead identity checks;342 expanded detail frames with4/5/4 lifecycle and10 s closed idle0/0;72 search/controls states;three short-viewport B4 cases;CPU8/GPU8/pre-blurCPU8 byte identity. Two generated staged previews reviewed. Details/exact test commands and changed files: DETAIL_ACTIONS.md.

Release SHA256:369914903A4CD425F819B8015A722204595BB954E4C9F4C3BE877083382D4C0D; matches the legacy receipt. No product changes after build. Previous release directories and commands, especially the pre-hook last validated build, remain untouched; pre-hook and previous animation hashes rechecked.

Exact next step: owner runs the command below and checks real app selection/hover/normal close/unsaved-work prompts. No further product work begun. Broader animation stutter remains open; adaptive contour proposal still unimplemented.

## New release Command Prompt command

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Owner checks: close the previous Rust Awl with Ctrl+Alt+Shift+Q before starting this candidate. Choose a running and a closed app in Favorites and Pinned: successful selection collapses the chosen category; failed launch leaves it open; other categories keep their behavior. Hover an app icon: name only, no rings. Cross the bridge onto the actual detail body: compact CPU/RAM/GPU rings expand; returning to the source retains expansion until close/retarget. A different icon starts again with name only. Test top/bottom/left placements at100/125/150% DPI and with a maximized/normal window covering the left rail. Click the tiny red X on a dedicated app with unsaved work: its normal close prompt must appear; cancel preserves the app. Click-drag-release off the X must neither close nor start a detail drag. Non-running entries and Awl logo have no X. Test real launch/focus/minimize/restore, Win-key tap/chords, Escape restoring typing, outside-click dismissal and taskbar-sensitive edge dwell. No real installed-app launches or unsaved-work prompts are claimed from synthetic checks.

AppsFolder repair remains in place: exact stored catalog identity and shell launch path, prior96/96 live resolutions (32 per packaged/desktop/other kind), no real installed launch in that check. Favorites uses the same catalog launch path. No launch code changed in this checkpoint. Animation repair remains partial (geometry-changing p95 previously47–87ms); adaptive contour work has not begun.

<!-- DETAIL_ACTIONS_END -->

Earlier checkpoints below are historical.

<!-- ANIMATION_START -->
# Animation repair checkpoint — 2026-11-29

Three bounded attempts FINISHED. Relative performance/correctness gates PASS;
OVERALL CHOPPINESS REMAINS OPEN. Owner authorization needed for the proposed new
adaptive-contour checkpoint; it has NOT begun. Branch master/HEAD56a2a53, Git
read-only; no commits/staging. Do not label all animations smooth60Hz.

Last completed: exact input cache, skipped unused text masks, exact arithmetic/
region storage, prepared section bounds, unchanged-region reuse/recovery invalidation
and single active-loop compositor pace. Workspace219/0fail/88ignored, format/diff,
exact geometry/region comparisons, native72 panel states/10s0/0, B4 three cases
4/5/4 stable lifecycle, eight-frame review and CPU8/GPU8/pre-blur CPU8 PASS.
Final receipt matches binary SHA. Earlier build/commands below remain preserved.

Exact next step: owner can try this improved release, then authorize/decline the
adaptive contour traversal proposal in ANIMATION_REPAIR.md. Existing fixed-grid
extraction still costs47–87ms p95 in geometry-changing fixtures. The next proposal
keeps CPU f64 geometry,0.5px leaves, topology/input/image/idle gates and one HWND;
expected extra sample-cache memory about4.4MB at four workers, performance unproven.
No fourth fix or renderer/architecture change is implemented without new authority.

## Improved release — exact Command Prompt start line

NEW target/animation-input-cache-build. SHA256:
60AE3A1E73029B4B1DE27516E3DAAE7619DF9757AA4F10924242B5D728BE87A6.
No product changes after final build. Previous releases, including the pre-hook
last validated build directory and command, are unchanged.

~~~cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\animation-input-cache-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/animation-input-cache-owner.log
~~~

## Honest performance limits

Same-run median/p95 preparation (uncached -> candidate, ms):
search153.399/185.091 ->71.279/87.462;
detail95.278/112.878 ->28.514/47.494;
category overflow142.277/158.551 ->57.418/72.984.
All meet the frozen50% relative gate; none meets16.67ms p95. Content-only active-loop
pacing separately measured16.639ms median/16.920ms p95. That isolated result is not
an all-animation FPS claim. Current owner trace before repair had33.3ms median
fast-work intervals; it was an observation, not a controlled old-binary benchmark.

Exact commands, all three attempt records,10-file list, frozen gates and next
proposal: ANIMATION_REPAIR.md. Logs: target/animation-attempt{1,2,3}.log and
animation-{workspace,format,diff,release,pacing,panel-regression,b4,legacy}.log.
Parity receipt: target/animation-legacy/receipt.json. Reviewed synthetic panels:
target/animation-panel-review/review.png. No key/query/app identity logging,
installed launches, device/display/taskbar setting changes, extra HWND or new
geometry oracle. Physical smoothness/input/device/recovery checks remain owner-run.
Suggested commit: perf: cache exact animation input and remove redundant frame waits
<!-- ANIMATION_END -->

<!-- PANEL_CRASH_START -->
# Search/controls crash repair — 2026-11-29

Authorized software repair COMPLETE; physical owner desktop acceptance OPEN.
Branch master, HEAD56a2a53; Git read-only, no commits/staging. Stop at this slice.
Earlier release blocks below are historical, including known owner-reported crashes
on compact/Favorites builds; those automatic fixtures missed this partial-open path.

Last completed step: attempt1 fixes the reproduced unclosed/branching contour by
clipping partially off-monitor attached label contours to the monitor. Core36 cases,
workspace216/0fail/86ignored, format/diff, native72 states (three DPIs), stable4
surfaces, zero rebuilds/swaps/empty commits and10s closed-idle0/0 PASS. Eight synthetic
frames reviewed. Fresh offline release CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL;
receipt SHA matches final binary. No threshold changes or error suppression.

Exact next step: owner closes prior Rust Awl (Ctrl+Alt+Shift+Q), runs this build,
opens/closes search with bare Win-key tap and Escape, verifies restored typing and
Win-key chords, then opens/closes and uses volume/brightness. Actual OS input and
device slider writes are owner-run; synthetic tests do not change either setting.
See the new checks at the top of OWNER_VERIFICATION.md.

## Repair release — exact CMD start line

NEW target/panel-contour-repair-build. SHA256:
E6C5179096D4DBC0F72A9C770060B290A426972C8A21CD271B199D0D48467BC4.
No product changes after this build. Previous directories/commands, including the
pre-hook last validated build, are preserved.

~~~cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\panel-contour-repair-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-contour-repair-owner.log
~~~

## Evidence and scope

Root cause: reveal offsets put attached panels partly outside the monitor. Their
label sampling bounds were cropped but their contour domain was not. Properly clip
that domain, using the existing detached-section rule. Topology/geometry limits,
CPU oracle/input coverage, compact rings and hook/search/control APIs retained.
One bounded fix used; remaining attempts unnecessary. No installed app launches.

Exact commands, frozen gates, before/after evidence and8-file change list:
PANEL_CRASH_REPAIR.md. Logs: target/panel-crash-{workspace,format,diff,release,native,
legacy}.log; target/panel-contour-{repro,fixed}.log. Native72 states at1600x900DIP,
96/120/144DPI, full runtime sections, opening/closing fractions. Review sheet:
target/panel-crash-review/panel-crash-review.png. Parity receipt:
target/panel-crash-legacy/receipt.json. Owner logs report no keys/queries/app names
added by this slice. AppsFolder repair unchanged; actual launches remain owner-run.
Suggested commit: fix: clip off-screen panel contours during reveal
<!-- PANEL_CRASH_END -->

<!-- COMPACT_USAGE_START -->
# Compact usage details handoff — 2026-11-29

Authorized software slice COMPLETE; physical readability/desktop acceptance OPEN.
Branch master, HEAD56a2a53. Git read-only; no commits/staging. Stop at this slice.

Last completed:215 workspace tests pass/0fail/85ignored; format/diff PASS; native
18 cases/342 frames at100/125/150% DPI covering maximized/normal windows, attached,
growing/retracting and detached usage panels; existing input,4/5/4 surfaces, stable
IDs, two populated swaps/case, zero position-only rebuilds/empty commits and10s
closed idle0/0 pass. All nine generated full frames and detail crops reviewed.
CPU8/GPU8/pre-blur CPU8 byte identity PASS; receipt hash matches final binary.

Exact next step: owner closes prior Rust Awl (Ctrl+Alt+Shift+Q), runs this release,
checks smaller text/rings at normal DPI and hover/detach/reattach. Real application
attribution and GPU-provider checks remain owner-run as documented below.

## New compact release — Command Prompt

NEW target/compact-usage-rings-build. SHA256:
6C5ACDB15D241DCD638C0E1FC76A7F431EB22E972F7978498A386250B44BA577.
No product changes after final build. All previous releases/run commands below,
including the pre-hook last validated build, are preserved.

~~~cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\compact-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/compact-usage-rings-owner.log
~~~

## Presentation and evidence

Ring diameter50 ->28 DIP (44% smaller), stroke3 ->1.5 DIP; labels10 ->8 DIP,
title14 ->11 DIP. Panel300x140 ->236x94 DIP, about47% less area. All three readings,
units, unavailable states and sampling remain. Status details retain their size.
No new dependency, architecture, HWND, permanent strip, threshold or taskbar change.

Exact commands, frozen gates and nine-file change list: COMPACT_USAGE_DETAILS.md.
Evidence: target/compact-usage-{workspace,format,diff,release,native,legacy}.log;
target/compact-usage-legacy/receipt.json. Reviewed generated previews:
target/compact-usage-details-review/compact-{panel,full}-review.png.

AppsFolder repair unchanged; prior96/96 mixed-kind resolution/helper launch evidence
retained below. No installed application launches performed in this visual slice.
Suggested commit: style: compact process usage rings and detail panels
<!-- COMPACT_USAGE_END -->

<!-- USAGE_CURRENT_START -->
# Usage details handoff — 2026-11-29

Current authorized software slice COMPLETE; OWNER DESKTOP ACCEPTANCE OPEN.
Branch master, HEAD56a2a53. Git read-only; no Git writes or commits. Stop at this
slice; no next checkpoint begun. Earlier dirty files/assets and release targets
remain preserved, including the pre-hook "last validated build" command below.

Last completed step: final-source workspace215 passed/0failed/85ignored, format/diff,
fresh offline release, native usage coverage/input/lifecycle/idle and preview review;
CPU8/GPU8/pre-blur CPU8 BYTE_IDENTICAL. Receipt SHA matches final binary.

Exact next step: owner closes prior Rust Awl (Ctrl+Alt+Shift+Q), starts the release
below and follows the usage checks at the top of OWNER_VERIFICATION.md. Open gates:
real process/host/child attribution, GPU-driver/provider readings, physical
hover/click/bridge/detach, DPI/monitors/recovery, and actual application launches.

## Current release and CMD start line

NEW target/process-usage-rings-build. SHA256:
1DA951E4A588B1ACE2C5C3D3FFEBBADDD798D7F7EBF46962A72C71AE01535C1F.
No product changes after this final build. Earlier release directories and commands
are unchanged in the historical handoff below. Command Prompt:

~~~cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\process-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/process-usage-rings-owner.log
~~~

## Behavior and evidence

Filled category silhouettes; Awl logo hover and application details show three
read-only rings. CPU = owning-process share of total CPU capacity; RAM = working
set MiB/physical-RAM percent; GPU = busiest valid process engine. Not an application
process-tree total. Unavailable/protected/exited/warm-up -> N/A. Target PID plus
creation time is bound with the title on dwell-open. Requests coalesce to at most
one sample/second, including retargets; closed workers sleep with no timed waits.
Status details stay compact. No identity/query logs, extra HWND, permanent strip,
new dependency/feature, taskbar/display setting or work-area changes.

Native18 cases/342 frames at100/125/150% DPI: maximized and normal covering windows,
Awl/app/background panels; attached4, detached5 (one populated swap), reattached4
(one populated swap); stable IDs afterwards, zero empty-root commits/position-only
rebuilds. Closed10s idle adds0 presents/commits. Geometry336 cases across seven
heights/four DPIs passed. Nine synthetic full frames and panel crops reviewed.
Final sampler changes have workspace tests; title binding compiled and was
reviewed. The native matrix covers current geometry/paint. No installed apps launched by automation.

Exact commands, frozen gates, receipts, preview paths and16-file change list:
USAGE_DETAILS.md. Final logs: target/usage-{workspace,format,diff,release}-delivery.log;
usage-native-reviewed.log; usage-legacy-delivery.log. Parity receipt:
target/usage-rings-legacy-delivery/receipt.json. Previews:
target/usage-details-review/usage-{panel,full}-review.png.

AppsFolder launch repair retained: last mixed-kind read-only96/96 resolution and
generated helper launch/matching PASS; not re-run for this display-only slice.
Real installed click/Enter launches, Favorites focus/minimize/restore remain
owner-run. Metrics lookup never launches an item.

Suggested commit: feat: add filled dock icons and live process usage details
<!-- USAGE_CURRENT_END -->

# Favorites, overflow and hover bridge handoff - 2026-11-29

Current authorized software slice COMPLETE; OWNER DESKTOP ACCEPTANCE OPEN.
Branch master, HEAD56a2a53. Git read-only; no commits or Git writes. Stop at this
slice; no next checkpoint begun. Earlier dirty files/assets and release directories
remain preserved. All historical STOP records below are superseded by this status.

Last completed step: native lifecycle and short-viewport B4, expanded runtime
height tests, workspace209 passed/0failed/84ignored, format/diff checks, image
privacy review and release receipt verification. CPU8/GPU8/pre-blur CPU8 PASS.
Native90 cases/2430 steps,108 placement frames,30 glyph comparisons and10s idle0/0
pass.106 generated frames reviewed; owner screenshots were not copied.

Exact next step: owner closes prior Rust Awl (Ctrl+Alt+Shift+Q), runs this release
and follows OWNER_VERIFICATION.md. Check actual Favorites persistence/order/hide,
running focus/minimize/restore and closed desktop/packaged launches; physical
straight/diagonal icon-to-panel crossing, retarget,150ms grace, adjacent icons/
desktop pass-through, fit/page/sideways behavior, taskbar/DPI/monitor/focus.
Physical desktop acceptance remains open. No installed apps launched by automation.

## Current release

NEW target/favorites-final-build. SHA256:
A629326F905E82A37716D055F4CA12A7AFD1A41CDD580A6CE856EA8CEC177D15.
No product code changed after final build; later edits extended tests/reporting.
Close prior Rust Awl with Ctrl+Alt+Shift+Q. Command Prompt:

~~~cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\favorites-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/favorites-final-owner.log
~~~

## Height and behavior results

Actual runtime (existing80% dock scale/background reserve): compact300/360DIP;
full populated headers480/600/768/900/1080. Core clock/status fixture: compact
300/360/480/600, full768+. Without stack compact300/360. Four DPIs and empty-hidden/
populated Favorites tested. Full headers may still page or expand sideways.

Same filled heart painter as search; saved order, hidden/unavailable excluded.
Empty/missing/malformed/over1MiB preferences hide Favorites. Dock cap128 visible
saved favorites; persisted cap4096. Running matches use validated dock activation,
others exact catalog launch.150ms leave grace precedes existing180ms retraction.
Different icon retargets through200ms dwell. Bridge is retention-only, not a drag
target; source clicks route first. Moving input uses current CPU contour, not an
invisible maximum-section superset. No idle polling; visible-motion CPU cost may
rise. Four attached surfaces; one populated swap to five on detach and back to four.
No extra HWND/dependency, budget relaxation, renderer architecture or work-area
reservation. Runtime entry points remain left-rail; top/bottom native fixtures
exercise Section geometry, not a new placement option. Clock has no hover action.

## AppsFolder repair status

Retained; refreshed read-only96/96 resolution,32 packaged/desktop-brace/other,
zero final failures, no installed launches or identity modification. Generated
shortcut executable matching and actual helper launch pass. Favorites shares
the immutable App identities and launch API: live check covers shared resolution,
not every saved favorite, actual click/Enter launch or foreground activation.
No favorite names, target paths, AUMIDs or queries exported.

## Exact commands

Full protocol, all receipts, measured limits and commands: FAVORITES_FINAL.md.
All commands below run from this repository. Release directory was NEW on build;
preserve earlier release targets.

~~~cmd
cargo test --offline -p awl-core --test dock_height_matrix -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::expansion_fits_rows_then_pages_or_opens_sideways_without_overlap -- --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev hover_detail::tests -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::sideways_category_preview_input_and_idle -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::favorites_bridge_preview_input_and_idle -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::bridge_placements_motion_exact_input -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/favorites-final-build favorite_dock_tests::short_viewport_b4_surface_lifecycle -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/favorites-final-build auto_hide_tests::covered_detail_growth_preview_and_idle -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/favorites-final-build auto_hide_tests::covered_detail_text_pixels -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/favorites-final-build auto_hide_tests::covered_edges_ease_on_fixed_surfaces_and_settle_exactly -- --ignored --exact --nocapture
cargo build --offline -p awl-platform --example search_launch_fixture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_generated_shortcut -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_mixed_launch_target_resolution -- --ignored --exact --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/favorites-final-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/favorites-final-build/release/Awl-Rust-Dev.exe -Output target/favorites-final-legacy
~~~

Receipts: target/favorites-final-*.log; latest workspace/format:
favorites-final-{workspace,format}-verified.log. Parity receipt:
target/favorites-final-legacy/receipt.json. Review sheets listed in FAVORITES_FINAL.md.

## Files changed in the combined Favorites/overflow/bridge slice

- apps/awl/src/app_search.rs
- apps/awl/src/dock.rs
- apps/awl/src/favorite_dock_tests.rs (new)
- apps/awl/src/hover_detail.rs
- apps/awl/src/main.rs
- apps/awl/src/search_preferences.rs
- crates/core/src/home_dock.rs
- crates/core/src/lib.rs
- crates/core/src/ui_motion.rs
- crates/core/tests/dock_height_matrix.rs
- crates/platform/src/app_catalog.rs
- crates/render/src/app_search.rs
- crates/render/src/home.rs
- docs/FAVORITES_FINAL.md (new)
- docs/DOCK_OVERFLOW.md
- docs/FAVORITE_DOCK_BRIDGE.md
- docs/DECISIONS.md
- docs/PROGRESS.md
- docs/OWNER_VERIFICATION.md
- docs/HANDOFF.md

Earlier dirty search/hook/border sources, Cargo.lock, AGENTS.md, assets and helper
example were preserved. Suggested commit:
Add Favorites dock, safe overflow, and retained hover details.

## Historical handoffs - superseded status, preserved commands

Earlier release command blocks below remain verbatim.

# Dock fit/page/sideways rule - STOP at native allocation (2026-11-28)

Current authorized slice includes Favorites from search, source-to-detail bridge,
and owner rule: expand to available rows, page overflow, sideways border Section
when no vertical row fits. Branch master, HEAD56a2a53. Git read-only, no commits.

Last completed step: implementation compiles; original height matrix PASS3/3,
retaining480DIP/clearance/reachability assertions. New matrix PASS100/125/150%,
300/360/480/600/900DIP,8/40 entries, Home/Favorites/Pin, both power states. Explicit
8-app case shows3 plus arrows; zero-row case sideways. All tested entries reachable,
no item/control overlap and viewport-contained hits. Earlier four new Favorites/
bridge unit tests PASS. Frozen protocol/results: DOCK_OVERFLOW.md.

Native acceptance FAILED at the800x300DIP nominal allocation, before sideways
input/preview: "bounded border bands consume opening". Existing AppsFolder search
nominal bottom reserve plus top reserve exceeds short height. New left overflow
Section does not alter those bands. Guard/threshold unchanged. STOP under AGENTS;
no native bridge rerun, new full suite, release or legacy gate after failure.

Exact next step requires owner direction on the short-height nominal allocation
failure using the existing four-strip design. Do not drop the search reserve,
weaken the fixture/guard or add a new rendering allocation without owner scope.
After that is resolved: run native sideways+bridge, full workspace/format,
NEW target/dock-overflow-favorites-build release and unchanged CPU8/GPU8.

Reproduce from Command Prompt in the repo:

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::sideways_category_preview_input_and_idle -- --ignored --exact --nocapture
```

Passed layout commands:

```cmd
cargo test --offline -p awl-core --test dock_height_matrix
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::expansion_fits_rows_then_pages_or_opens_sideways_without_overlap -- --exact --nocapture
```

Receipts: target/dock-overflow-{check,height,layout,native}.log. No installed app
launch, native pointer manipulation or personal export. Owner checks remain open:
actual overflow paging/sideways controls, favorites persistence and launches,
source-to-detail crossing/leave/re-target, taskbar/DPI/focus. Prior AppsFolder
read-only resolution96/96 passed; real click/Enter launches unreported.

Changed combined slice: apps/awl/src/{main,dock,app_search,hover_detail}.rs and
NEW favorite_dock_tests.rs; crates/core/src/{home_dock,ui_motion}.rs;
crates/core/tests/dock_height_matrix.rs; crates/render/src/home.rs;
docs/{DOCK_OVERFLOW,FAVORITE_DOCK_BRIDGE,DECISIONS,PROGRESS,OWNER_VERIFICATION,
HANDOFF}.md. Earlier dirty files/assets preserved. Suggested eventual commit:
Fit dock category expansion, page overflow and add search Favorites.

No new release; historical commands below DO NOT contain this draft. Earlier
release directories and exact start lines remain preserved.

# Favorites dock and detail bridge - STOP at acceptance gate (2026-11-28)

Current authorized slice: Favorites between Home and Pin, using app-search
favorites, plus source-to-detail pointer retention. Branch master, HEAD56a2a53.
Git read-only; no commits/Git writes. Earlier dirty sources/assets preserved.

Last completed step: draft product implementation, cargo check PASS and four
focused tests PASS. Workspace FAILED existing dock_height_matrix.rs:153:
six-category fixture compares its tab count against expanded Category::ALL.len()
now7; at480DIP compact=true vs expectedfalse. No threshold/assertion changed.
STOP under AGENTS failed acceptance-gate rule. Report: FAVORITE_DOCK_BRIDGE.md.

Exact next step requires owner direction on this stale fixture assumption:
retain the original480DIP/clearance/reachability gates, compare full mode to the
fixture's actual six-category universe, add Favorites-specific height coverage,
then run native bridge preview/input/idle, full workspace/format and new release
with unchanged CPU8/GPU8. No native check, new release or legacy gate was run
after the failure. Native fixture source exists but is not compiled/tested.

Reproduce failed gate (Command Prompt from repository root):

```cmd
cargo test --offline -p awl-core --test dock_height_matrix requested_height_matrix_keeps_controls_clear_and_every_entry_reachable -- --exact --nocapture
```

Pending native command after owner direction and gate resolution:

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev favorite_dock_tests::favorites_bridge_preview_input_and_idle -- --ignored --exact --nocapture
```

Open owner checks: real favorite add/remove/hide/restart and click launches;
actual app/status-to-detail pointer crossing and leave/re-target/drag; taskbar,
DPI/monitor/focus, plus earlier installed AppsFolder click/Enter acceptance.
No personal capture or installed apps launched. Earlier read-only AppsFolder
resolution96/96 remains passed; real launches remain unreported.

Changed this slice: apps/awl/src/{main,dock,app_search,hover_detail}.rs;
NEW apps/awl/src/favorite_dock_tests.rs; crates/core/src/{home_dock,ui_motion}.rs;
crates/render/src/home.rs; docs/{FAVORITE_DOCK_BRIDGE,DECISIONS,PROGRESS,
OWNER_VERIFICATION,HANDOFF}.md. Suggested eventual commit after acceptance:
Add search Favorites dock category and bridge hover detail retention.

No new release. Previous release below does NOT contain this draft; its exact
CMD command and all earlier releases remain preserved as historical records.

# Detail panel reveal repair handoff - 2026-11-28

Current slice: hover detail clipping over covering windows. Owner authorized
surface diagnosis and B4 lifecycle assertion repair; previous STOP is superseded.
Branch master, HEAD56a2a53; Git read-only, no commits/Git writes. No next slice.

Last completed step: native before/after allocation diagnosis PASS, case(a).
Four strips closed/open, fifth free surface only at detach, one populated swap
there and one back to four at reattach. Rectangles/bytes/timing identical before
and after reservation. DECISIONS.md records why the global identity assertion
was stale and the stronger phase-specific invariants replacing it. No renderer
product change, permanent strip, dependency or architecture change.

CPU geometry10/10, workspace200 passed/0failed/80ignored, format, text bounds
BGRA30/30, live AppsFolder resolution96/96 and fresh offline release PASS.
CPU8/GPU8/pre-blur CPU8 identity PASS, receipt hash matches release. First optimized
native90-case/2430-step lifecycle/input/coverage/close/idle gate PASS397.41s.
Final strengthened dense-body-input run PASS360.92s, same90 cases/2430 steps;
10s idle11160/2520 unchanged. Existing edge regression PASS112 updates,0 rebuilds/
empty commits and10s idle452/113 unchanged (14.25s). All available gates pass.
The debug run was intentionally interrupted for its geometry cost, not a failed
gate; unchanged assertions/cases run optimized. A concurrent debug link failure
was the expected Windows running-executable lock and resolved after interruption.

Exact next step: owner closes prior Rust Awl, runs the new release below and
performs OWNER_VERIFICATION.md checks. Stop at this completed software slice;
owner desktop acceptance remains OPEN. Real pointer hover,
covering native windows, auto-hidden taskbar, corners, DPI/monitor/focus and
installed app launches remain owner-run. Runtime details currently attach LEFT
only, at top/middle/bottom anchors. Clock has no hover-detail trigger; clock-like
text is a generated render fixture. No top/bottom runtime attachment is claimed.

## New detail repair release

NEW directory target/detail-reveal-final-build; offline release3m44s.
SHA256: 328B6FECC45467B522AED32E0B9AAE36B23369E76FBA825CA1BD6641543ABBF1.
No product code changed after build. Close prior Rust Awl with Ctrl+Alt+Shift+Q.
In Command Prompt:

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\detail-reveal-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-reveal-final-owner.log
```

## Exact commands

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::detail_surface_allocation_diagnosis -- --ignored --exact --nocapture
cargo test --offline --release -p awl --bin Awl-Rust-Dev --target-dir target/detail-reveal-final-build auto_hide_tests::covered_detail_growth_preview_and_idle -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::covered_detail_text_pixels -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests -- --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl-platform --lib app_catalog::tests::native_mixed_launch_target_resolution -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/detail-reveal-final-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/detail-reveal-final-build/release/Awl-Rust-Dev.exe -Output target/detail-reveal-final-legacy
```

Receipts: target/detail-reveal-{surface-diagnosis,native-optimized,native-input-final,edge-regression,text,workspace-complete,
format-complete,appsfolder,release-final,legacy-final}.log and
 target/detail-reveal-final-legacy/receipt.json. Protocol, rectangles/byte table,
limits and generated previews: DETAIL_REVEAL_REPAIR.md. Ninety generated export frames
reviewed: text-review/review-dpi-{96,120,144}.png and
final-review/review-step-{6,18,26}.png under target/detail-reveal-*. Owner
attachments were not copied into repository evidence.

## AppsFolder launch repair status

The repair remains in current source/release: exact stored identity, AppsFolder
namespace fallback after raw parsing, packaged activation where appropriate,
Shell default-command then Explorer fallback. No query execution. Refreshed
read-only sample96/96 (32 per kind), no installed applications launched. Earlier
generated actual shortcut/helper launch passed. Owner installed desktop/packaged
click and Enter launches remain unreported; resolution is not launch acceptance.

Changed this detail slice: apps/awl/src/{hover_detail,shell_geometry,main,
auto_hide_tests}.rs; docs/{DETAIL_REVEAL_REPAIR,DECISIONS,PROGRESS,HANDOFF,
OWNER_VERIFICATION}.md. Earlier dirty files/assets preserved. Suggested commit:
Fix hover detail reveal coverage and verify B4 surface lifecycle.

## Historical border and search handoffs - preserved releases

# Full-edge reveal repair handoff - 2026-11-28

Current slice: covering-window border endpoint/dock/status/power clipping repair.
Attempt2 succeeded; available software checks complete, OWNER DESKTOP ACCEPTANCE
OPEN. Stop at this bug-fix slice. Branch master, HEAD56a2a53; Git read-only,
no commits or Git writes. Earlier dirty search files/assets remain preserved.

Last completed step: fresh offline release plus unchanged legacy identity:
CPU8/8, GPU8/8, pre-blur CPU8/8 PASS. Receipt binary hash matches this release.
Eight geometry tests, native endpoint/control input, 112 updates/0 rebuilds/
0 empty commits and marked10s idle0/0 PASS. Workspace197 passed/0failed/77ignored;
format and diff check PASS. Fourteen generated frames privacy-reviewed; owner
screenshots were not copied. Exact metrics/evidence: EDGE_REVEAL_REPAIR.md.

The active rail now owns both end corners; wide panels retain their guards.
Outside-only window subtraction handles off-monitor overhang without carving
native taskbar influences. This preserves D075/yield policy. Corner ownership
expectations were recorded before measurement; existing field/input midpoint and
centered search assertions and numeric thresholds remain unchanged. Whole-frame
identity with the uncovered four-edge scene is not claimed.

Exact next step: close prior Rust Awl with Ctrl+Alt+Shift+Q, run the new build,
then perform OWNER_VERIFICATION.md's covering normal/maximized/snapped/overhang
window checks on all four edges. Verify full left dock/status/power visibility,
harmless hover/click targets, corner appearance and actual auto-hidden taskbar
collapsed/revealed priority without changing settings. Real DPI/multi-monitor,
focus, physical dwell/Win/Start/chords/outside-click/Escape/quit and real app
launch checks remain owner-run/unreported. No real power actions.

## New border repair release

NEW directory: target/full-edge-reveal-build; offline release2m37s.
SHA256: C5EE766F6507EF4F88F01548714A085D8FC934C96F9B4296E0D0D4D3A4152766.
No product code changed after this build. In Command Prompt:

```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\full-edge-reveal-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/full-edge-reveal-owner.log
```

## Exact border repair commands

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests -- --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::covered_edges_ease_on_fixed_surfaces_and_settle_exactly -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev auto_hide_tests::full_edge_production_controls_preview -- --ignored --exact --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/full-edge-reveal-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/full-edge-reveal-build/release/Awl-Rust-Dev.exe -Output target/full-edge-reveal-legacy
```

Receipts: target/full-edge-reveal-{attempt2,native-final,preview-final,workspace,
format,release,legacy}.log and target/full-edge-reveal-legacy/receipt.json.
Reproductions before attempt1 and after attempt1 are retained separately;
attempt2 passed the added 8/64-DIP overhang case. No third attempt needed.
No threshold/baseline/dependency/architecture/Windows settings changes.

Changed this slice: apps/awl/src/{shell_geometry,main,auto_hide_tests}.rs;
docs/{EDGE_REVEAL_REPAIR,DECISIONS,PROGRESS,OWNER_VERIFICATION,HANDOFF}.md.
Suggested commit: Fix full-edge reveal clipping and preserve taskbar priority.

## Historical search release records - preserved

Prior real-launch acceptance remains unreported; earlier command blocks below
are preserved. The pre-hook directory remains the last validated build.

## New launch repair release - owner real-launch checks pending

NEW directory: target/search-launch-identity-build; offline release2m10s.
SHA256: 5E8DF57BD9DF2619017601FD4A41AE654EB3889148F7249B9AE24729557BC5CC.
No product code changed after this build. Close prior Rust Awl with
Ctrl+Alt+Shift+Q. In Command Prompt:
```cmd
cd /d "C:\Users\USER\Desktop\Awl-Rust"
start "" ".\target\search-launch-identity-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-launch-identity-owner.log
```
Owner checklist and exact full test commands: OWNER_VERIFICATION.md.

## Last validated build — preserve this pre-hook snapshot

Directory: target/search-handoff-build. SHA256:
D739C2AA12E78C8D194281D51385E68922A34295E46806FEE064259735C5961C.
Passed CPU8/GPU8/pre-blur CPU8 and generated preview before hook amendments.
It retains the old hook/dwell behavior. Exact CMD run command, unchanged:
```cmd
start "" ".\target\search-handoff-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-handoff-owner.log
```
Do not rebuild or overwrite that pre-hook target or its existing command/logs.

## Earlier hook release - known owner launch failure

Directory: target/search-hook-final-build; unchanged, not the repair draft.
SHA256: 220D550FA4F245DB871C352889CD241350E359CC0EF5F98EE943FF93BD661136.
Preserved prior CMD start line (this build still has the reported launch bug):
```cmd
start "" ".\target\search-hook-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-hook-final-owner.log
```
## Exact reproduction commands

Final target was NEW on the recorded run; preserve earlier release targets.
The first diagnosis ran before the fix and was repeated afterward in a separate
log. No identities are printed; live checks resolve without launching.
```cmd
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_identity_diagnosis -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::generated_catalog_identities_are_byte_identical -- --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_mixed_launch_target_resolution -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_apps_folder_default_commands -- --ignored --exact --nocapture
cargo build --offline -p awl-platform --example search_launch_fixture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_generated_shortcut -- --ignored --exact --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-launch-identity-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-launch-identity-build/release/Awl-Rust-Dev.exe -Output target/search-launch-identity-legacy
```
Receipts: target/search-launch-identity-{diagnosis,generated,attempt1,defaults,
native,final-audit,workspace,format,idle,release,legacy}.log and
search-launch-identity-legacy/receipt.json. Reviewed generated-only sheet:
target/search-launch-identity-review/motion-review.png. No UI design change,
Windows settings/power actions, personal capture, threshold or baseline change.
Static fixture idle is not full-shell ETW/leak certification. Full active-search
renderer recovery and secure-desktop behavior are not newly certified.

Changed in launch repair: crates/platform/src/app_catalog.rs;
crates/platform/examples/search_launch_fixture.rs (preceding stage); AGENTS.md;
docs/{APP_SEARCH,APP_SEARCH_DESCRIPTIONS,DECISIONS,OWNER_VERIFICATION,PROGRESS,HANDOFF}.md.
Earlier dirty search sources, Cargo.lock and assets/ were preserved.
Suggested commit: Fix AppsFolder search launch identity resolution.

Clock/status and blur source already in master via916e058; no local
wip/clock-status ref. Clock's separate failed category/full idle acceptance
remains open. Blur's later complete-input investigation resolved its old legacy
mismatch; blur amendments and units questions remain ON HOLD.
