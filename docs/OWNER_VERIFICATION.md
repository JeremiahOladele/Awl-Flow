# Hotspot/cellular switches, inner panel, clock roll — 2026-12-02

Release SHA-256 B52BBC6DB987D2DDF08BBF4328023989CD4B6D3E489B0B6E8ABD064B033BD6CC. Quit Awl (Ctrl+Alt+Shift+Q), then:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\panel-live-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-live-owner.log
```

1. Turn the hotspot on in Windows: the drawer tile lights and, if Hotspot is in a tray slot, the sidebar icon brightens. Click the tile to turn it off or on (real change). If Windows refuses, the tile shows "Open settings".
2. Cellular: this PC has no cellular modem, so its tile opens Settings.
3. The drawer shows a lighter inner panel with the black frame around it.
4. Sidebar: the date is smaller, the pills stand out more, and the minute rolls when it changes.

# Drawer drag + animations, Wi-Fi state, rings, dock→Home — 2026-12-02

Release SHA-256 BB370E56BF37BF9B74B228404711B0DBAADDB4E6EE25D45683D1B9C7200EECAA. Quit Awl (Ctrl+Alt+Shift+Q), then:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\drawer-motion-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/drawer-motion-owner.log
```

1. Drawer: drag any tile onto another to swap; tiles glide into place. A plain click still toggles or opens. Drag from an empty area or the strip to close.
2. Turn Wi-Fi on while it connects: the tile shows "Not connected" or "Limited" until it is really "Connected".
3. Hover a running app and enter its detail: the rings draw in, then the numbers appear.
4. Open an app from Favorites or Pinned: that category closes and Home opens with the app highlighted.

# System panel overhaul — 2026-12-02

Release SHA-256 73C965A0FBAF51E69ACB66708893FD9DF4A3A366BFE3D0FDA933168BCE3E57CA. Quit Awl with Ctrl+Alt+Shift+Q, then:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\panel-overhaul-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-overhaul-owner.log
```

1. Pull the drawer out from the volume/brightness strip. The strip stays attached on the drawer's left edge and still works while the drawer is open.
2. Tray: click Wi-Fi or Bluetooth to toggle it (real device change, owner-run). Battery opens Settings.
3. Edit: click a slot, then a quick tile (or another slot); press Done. The left sidebar follows, and the choice persists after restart.
4. Quick tiles (Airplane mode, hotspot, Cellular, Cast, Project, Nearby sharing) and All settings open Windows Settings and close the drawer.
5. Close the drawer by clicking outside it or dragging it back.

# Drawer stays open + animation lag — 2026-12-01

Release SHA-256 FDBF81777F079F45E58E4389815C51D421203BC7FE5F2CA16EA2E8546887E00B. Quit the previous Awl with Ctrl+Alt+Shift+Q, then:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\animation-lag-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/animation-lag-owner.log
```

1. Pull the drawer open, then move the pointer far away, including over a maximized window: it must stay open. Click outside it: it closes. Dragging it back right also closes it.
2. Judge smoothness by eye: app search opening, dock icons and category expansion, hover detail, border reveal and the drawer. With the old build these ran at about 7–18 fps on your desktop.
3. While something animates, clicks right at the moving edge may use the shape from a few frames earlier. Once motion stops, clicks must hit exactly the drawn shape.

# Right-edge system drawer — 2026-12-01

Release SHA-256 1D7C6C53F4B0F1BB41A294A87544FCFE51B54513081747282E11EFAFE1C08C80. Quit the previous Rust Awl with Ctrl+Alt+Shift+Q, then:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\system-drawer-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/system-drawer-owner.log
```

Owner checks:
1. Touch the right screen edge near the middle; the slim controls appear. Drag a slider up or down: the level changes. A tap on a track sets the level. A small wiggle under 6 px does nothing.
2. Press on the slim strip and pull left: the drawer follows. Release past about a third of its width and it opens; release before that and it closes. Pulling left must never change volume or brightness.
3. In the drawer: switch tabs. Drag the list to scroll to "All settings". Drag the drawer right to close it, or click outside it.
4. Click a slot, then a row: the slot and the left sidebar icon change. Restart Awl: the choice persists. Hover and hold-click the sidebar icon: the text and the Settings page match that setting.
5. OWNER-ONLY real device change: click the Wi-Fi or Bluetooth toggle. Windows may ask for consent. The switch changes only after Windows reports the new state. On denial or a 5 s timeout it shows "Open settings".
6. Rows with a chevron open the matching Windows Settings page and close the drawer.
7. Also check at 125/150% DPI and with a maximized window.

Known limits: Escape closes the drawer only while a press is held; there is no mouse-wheel scrolling; Notifications shows "access not enabled" only.

# Identity spike artifact review — 2026-11-30

Current packet: IDENTITY_SPIKE_REVIEW.md and C:/Users/jerem/Desktop/Awl-Identity-Spike/README.md. Actual manifests, exact commands and expected output are included. Source/executable name is exclusively Awl-Identity-Spike.exe. Package name/publisher/application ID and capability namespaces match; three synthetic PNGs/scripts/source prepared. No executable or lockfile built, no Cargo features enabled or Cargo command run; product Cargo files hash-checked unchanged.

Review/approve the exact nine Windows features and implied parents before configuration/build. Artifact-only static checks passed, but no Windows type/link/runtime or installability proof. Commands are not instructions to register now. Registration, ACL before/after, identity/consent/count and rollback remain owner-run only after exact-command approval and successful build/review. No cert/trust/Developer Mode/elevation changes. Source performs no content enumeration, output is boolean/count only. Full snapshot allocation and native consent-context limits remain explicit.

Panel/settings may advance separately later, with Notifications access not enabled. Checkpoint1 attempts Wi-Fi/Bluetooth inline only on explicit owner clicks with permission and StateChanged confirmation; Settings fallback. Automated tests use fakes and must NEVER mutate any real radio/hotspot/airplane/device setting. No new release; earlier product commands/evidence below remain historical.

# Sparse identity spike plan review — 2026-11-30

Research only. See NOTIFICATION_IDENTITY_SPIKE.md for exact proposed commands and rollback; artifacts are not built yet and those commands were NOT executed. Owner approval is still required before registration, and owner runs it. No certificate/trust/Developer Mode/policy changes are proposed. Current local Developer Mode is already enabled and the non-elevated Appx command supports loose sparse development registration syntax; runtime success is unproven.

After review, prepare the isolated test-only executable/layout in a later authorized turn; then the owner-approved register/identity/consent/count/rollback sequence is the spike gate. Windows consent may appear, but no custom UI is built. Native request-context support remains to be proven; count output is capped32 without materializing contents, while Windows' internal snapshot size is not bounded by the API. Any spike failure stops work. No real feed or UI is enabled now. Settings feasibility is in SYSTEM_CONFIGURATION_FEASIBILITY.md; original frozen RIGHT_SYSTEM_PANEL.md gates still stand. No new release; previous commands/results below are historical and not evidence for the unrun spike.

# Portable Godot discovery — 2026-11-30

Godot is now registered by a user Start-menu shortcut to its actual GUI executable. Native AppsFolder presence and Shell resolution passed without launching it. No new release. Restart Rust Awl with the existing command below (Ctrl+Alt+Shift+Q first), search Godot and verify real launch. Files in portable folders do not automatically become Windows registered apps. Full diagnosis:PORTABLE_APP_REGISTRATION.md. Earlier app-detail checks below remain open for real owner interaction.

# Current dock/detail actions — 2026-11-30

Automated and synthetic native gates PASS:222 workspace tests;48 staged detail states;342 expanded detail/lifecycle frames;72 panel regression states;B4/closed idle;CPU8/GPU8 legacy byte identity. Generated previews reviewed. SHA256369914903A4CD425F819B8015A722204595BB954E4C9F4C3BE877083382D4C0D. See DETAIL_ACTIONS.md for exact verification commands/evidence. Real app interactions below remain owner-run. Previous commands below are historical.

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\dock-detail-actions-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-actions-owner.log
```

Owner checks: close the previous Rust Awl with Ctrl+Alt+Shift+Q before starting this candidate. Choose a running and a closed app in Favorites and Pinned: successful selection collapses the chosen category; failed launch leaves it open; other categories keep their behavior. Hover an app icon: name only, no rings. Cross the bridge onto the actual detail body: compact CPU/RAM/GPU rings expand; returning to the source retains expansion until close/retarget. A different icon starts again with name only. Test top/bottom/left placements at100/125/150% DPI and with a maximized/normal window covering the left rail. Click the tiny red X on a dedicated app with unsaved work: its normal close prompt must appear; cancel preserves the app. Click-drag-release off the X must neither close nor start a detail drag. Non-running entries and Awl logo have no X. Test real launch/focus/minimize/restore, Win-key tap/chords, Escape restoring typing, outside-click dismissal and taskbar-sensitive edge dwell. No real installed-app launches or unsaved-work prompts are claimed from synthetic checks.

AppsFolder repair remains in place: exact stored catalog identity and shell launch path, prior96/96 live resolutions (32 per packaged/desktop/other kind), no real installed launch in that check. Favorites uses the same catalog launch path. No launch code changed in this checkpoint. Animation repair remains partial (geometry-changing p95 previously47–87ms); adaptive contour work has not begun.

# Animation improvement checkpoint — current candidate, 2026-11-29

Relative performance and correctness checks passed; choppiness is NOT fully solved.
Geometry-changing input preparation still reaches47–87ms p95. Content-only pacing
measured16.6ms median in a separate synthetic test. Three bounded attempts used;
next-checkpoint proposal/measurements: ANIMATION_REPAIR.md. Older commands below
are historical. Close previous Rust Awl using Ctrl+Alt+Shift+Q, then CMD:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\animation-input-cache-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/animation-input-cache-owner.log
~~~

Check search open/close, app/battery detail reveal, category expansion/paging,
right-edge controls, actual refresh rate/DPI, covering windows, pointer bridge,
desktop clicks, Escape/typing, Win-key chords, shutdown/recovery and idle. Record
remaining visible jumps honestly; automated timing does not certify this desktop.
Real device slider writes and installed launches remain owner-run. The smaller
rings and partial-panel contour crash fix are retained. No taskbar/display changes
are needed. Owner decision on adaptive traversal is separate from trying this build.

---

# Search/controls crash repair — current release, 2026-11-29

Automatic repair checks passed; physical input/device checks remain OPEN.
Older release commands below are historical. Close previous Rust Awl using
Ctrl+Alt+Shift+Q. Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\panel-contour-repair-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/panel-contour-repair-owner.log
~~~

- On the desktop, tap the bare Win key: search opens and the process stays running.
  Close with Escape, reopen repeatedly, and verify typing returns to the prior app.
- Check Win+E/Win+R/Win+D still pass through and Start suppression on a bare tap.
- Reveal volume/brightness at the right edge, open/close repeatedly, drag both
  sliders and confirm actual device behavior. Automated fixtures never write settings.
- Repeat with a normal and maximized covering window; check125/150% DPI where used.
- Verify Ctrl+Alt+Shift+Q works while search is open; existing launch/usage checks
  below remain applicable. No installed launches were automated in this repair.

If it exits, retain `target/panel-contour-repair-owner.log` for diagnosis.
Exact evidence and commands: PANEL_CRASH_REPAIR.md. The smaller rings are retained.

---

# Compact usage details — current release, 2026-11-29

Automatic gates passed; physical readability remains owner-run. Rings28DIP,
labels8DIP, title11DIP in236x94DIP panel. Close prior Rust Awl using
Ctrl+Alt+Shift+Q, then Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\compact-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/compact-usage-rings-owner.log
~~~

Check readability at100/125/150% DPI, icon-to-panel hover retention, covering
windows, attach/detach and closure. All three readings/units and N/A should fit.
Underlying process readings and sampling are unchanged; real-app/driver checks
below remain applicable. Previous larger-ring release commands below are historical.
Exact evidence/commands/change list: COMPACT_USAGE_DETAILS.md.

---

# Usage details owner checks — 2026-11-29

The new candidate is `target/process-usage-rings-build`; automatic gates/results and
binary hash are recorded in HANDOFF.md and USAGE_DETAILS.md. Previous release
commands below remain historical. Close the previous Rust Awl with Ctrl+Alt+Shift+Q.
Automatic gates passed; physical desktop acceptance remains open. Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\process-usage-rings-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/process-usage-rings-owner.log
~~~

- Check all category icons are filled, including Home, Media, Music, Games, Social,
  Favorites and Pinned. Existing category selection/page/launch behavior should work.
- Hover the top-left Awl logo: its name and current process CPU/RAM appear; the GPU
  ring also reports a reading when the Windows provider supplies one. Allow two
  samples for rate counters. Compare owning-process CPU and Working set (memory),
  rather than the total for an application process tree.
- Hover running dock/Favorites/background entries: name above three read-only rings,
  CPU/RAM/GPU labels below. RAM displays working-set MiB and physical-RAM percentage;
  GPU is the busiest valid process engine. These are displays, not resource limits.
- Hover a closed app: N/A, with no launch. Move between different apps: no stale
  readings from the previous target. Exited/inaccessible processes and unsupported
  GPU providers show N/A. No app names, paths or queries are added to logs.
- Check top/bottom rail positions, a covering maximized or overlapping normal window,
  100/125/150% DPI, detach/re-attach and monitor changes. The title and all ring labels
  should remain visible. Cross from icon to panel; retain the bridge and 150ms grace.
- Check battery/Wi-Fi/Bluetooth details stay compact, and existing click/drag,
  application focus/minimize/restore and real app launches still work. The AppsFolder
  repair is retained; its last mixed-kind read-only resolution was96/96. It was not
  re-run for this display-only slice. Real installed launches remain owner-run.
- Leave/close all usage panels: sampling stops; the closed desktop should not redraw
  once per second. Check Ctrl+Alt+Shift+Q, shutdown/recovery and input restoration.

Exact automated commands are in USAGE_DETAILS.md. Physical checks above remain OPEN;
automated generated fixtures cannot certify real application attribution or every
GPU driver/provider. No taskbar/display settings or work-area changes are requested.

---

# Favorites and hover bridge - current owner checks, 2026-11-29

Available software gates PASS: workspace209/0failed/84ignored, format, native
field/input/B4/idle, text and CPU8/GPU8/pre-blur CPU8. Physical acceptance OPEN.
SHA256: A629326F905E82A37716D055F4CA12A7AFD1A41CDD580A6CE856EA8CEC177D15.
Close prior Rust Awl with Ctrl+Alt+Shift+Q. Command Prompt:

~~~cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\favorites-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/favorites-final-owner.log
~~~

- Favorite desktop and packaged catalog entries in search. Confirm heart category
  between Home and Pin in saved order; unfavorite/hide updates, empty hides,
  restart preserves. Dock shows first128 visible saved favorites; extras stay in
  search. Malformed/missing/oversize handling tested on generated files; no manual
  corruption of real preferences needed.
- Running favorite: focus from another app, click active favorite to minimize,
  click minimized favorite to restore. Closed desktop/packaged favorites: launch.
  Check name hover. Automation launched only the dedicated helper; real actions
  remain owner-run.
- No cover, then maximized and normal overlapping window: reveal left rail; hover
  apps/Favorites/battery/Wi-Fi/Bluetooth. Travel straight/diagonally into details,
  slowly/quickly. Another icon retargets after200ms; leave waits150ms then retracts
  over180ms; reentry cancels grace. Check source/bridge/body crossing.
- Bridge gap does not launch/drag; adjacent icons still click, desktop outside
  visible contour remains clickable during motion. Detach/move/reattach and
  check hits/coverage. Do not invoke real power actions.
- Expand Home/Favorites/Pin: fit all possible rows, arrows reach remaining items,
  zero rows opens sideways and closes cleanly. Check clock/status/power clearance.
- Existing100/125/150/200% configurations: check monitors/taskbar without changing
  Windows settings. Runtime80% dock scale: compact300/360DIP, full headers480+
  among requested samples. Full headers can still page or open sideways.
- Previous Win tap/Start suppression, Win+E/Win+R/Win+D, outside-click close,
  Escape typing restoration and Ctrl+Alt+Shift+Q while search is open remain
  open unless already reported. Real recovery/secure-desktop behavior is not
  newly certified by generated field fixtures.

Runtime entry points remain on the left rail. Native generic top/bottom Section
tests cover geometry/retention, not a new placement option. Clock has no hover
action; clock-like text is a render fixture. More CPU may be used during visible
motion by synchronous exact input; no idle polling/FPS certification. Full
protocol, results and exact automated commands: FAVORITES_FINAL.md, HANDOFF.md.
106 generated frames reviewed; no personal evidence.

## Historical records - current release above supersedes drafts

# Dock overflow rule - draft status (2026-11-28)

Fit/page/sideways layout tests PASS, including8 Favorites with3 slots and zero-row
sideways fallback. Native validation is blocked by the existing short-height
nominal allocation guard at800x300DIP, before input/preview. No new release exists
for this draft. The earlier Favorites stale fixture-count gate is resolved.
Await owner scope on the four-strip short-height reservation problem; exact
failure/commands in HANDOFF.md and DOCK_OVERFLOW.md. Historical releases below
do not contain Favorites, the bridge or new overflow behavior.

# Favorites dock/detail bridge - draft status (2026-11-28)

STOP: the draft passed cargo check and four focused tests, but the existing
height-matrix gate fails because its six-category fixture compares against
ALL now7. Native checks and new release are not completed. Await owner direction
on correcting that fixture assumption without relaxing thresholds/assertions.
The historical release commands below do NOT contain this draft. Once validated,
owner checks must cover search favorite add/remove/hide/restart, favorite dock
clicks and app/status-to-detail crossing/leave/re-target/drag with covering windows.
Details and exact reproduction command: HANDOFF.md, FAVORITE_DOCK_BRIDGE.md.

# Detail reveal repair - current owner checks (2026-11-28)

New release: target/detail-reveal-final-build. Native90-case/2430-step dense-input
matrix and B4 lifecycle PASS;10s idle0/0. Workspace200/0failed/80ignored, format,
text30/30 and CPU8/GPU8/pre-blur CPU8 PASS.90 generated frames reviewed.
SHA256 and exact commands: HANDOFF.md. Software checks complete; physical owner
acceptance remains OPEN.
Earlier STOP was resolved by the owner-authorized before/after B4 diagnosis.
Earlier builds below are historical and remain unchanged.

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In Command Prompt:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\detail-reveal-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/detail-reveal-final-owner.log
```

- With a maximized covering window, then a normal window overlapping the left
  rail, reveal by hover. Open app-icon, battery, Wi-Fi and Bluetooth details.
  Verify text and body during growth, hold, retraction, detach, position moves
  near left/top/bottom edges and reattach; hover targets follow the visible body.
- Close the detail: its extra input/paint region retracts, while the rail remains
  consistent with current pointer reveal. Check actual taskbar priority without
  changing Windows settings. Do not invoke real power actions.
- Repeat at existing100/125/150 percent DPI/monitor configurations. Automated
  native fixtures simulate cover/hover motion; actual desktop pointer/focus and
  tracking need these owner checks. Runtime hover details attach LEFT only.
  The clock currently has no hover-detail trigger; top/bottom attachment is not
  an existing runtime flow. Generated clock-like text is only a rendering test.
- AppsFolder repair: test installed desktop and packaged applications via click
  and Enter, then foreground typing. Latest read-only resolution96/96 passes;
  real launches remain unreported. Win tap/Start suppression/Win+E/Win+R/Win+D,
  outside click, Escape typing restoration and Ctrl+Alt+Shift+Q in search remain
  open unless already reported.

# Full-edge reveal repair - owner verification (2026-11-28)

Current border build: target/full-edge-reveal-build. Attempt2 passes eight
geometry tests, native endpoint/control input, fixed surfaces and static idle
0/0; workspace197/0failed/77ignored and format PASS. Generated-only previews
refreshed. Real desktop behavior and shared corner appearance remain NOT RUN.
Full protocol/commands: EDGE_REVEAL_REPAIR.md. Legacy receipt follows in HANDOFF.

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In Command Prompt:

```cmd
cd /d "C:\Users\jerem\Desktop\Awl-Rust"
start "" ".\target\full-edge-reveal-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/full-edge-reveal-owner.log
```

SHA256: C5EE766F6507EF4F88F01548714A085D8FC934C96F9B4296E0D0D4D3A4152766.
Earlier release directories/commands remain unchanged in HANDOFF.md.

- Compare no-window baseline, then normal, maximized and snapped covering
  windows, including windows extending past monitor bounds. Reveal each of the
  four edges: the selected rail should reach both ends.
- On the left, verify the whole dock, system/status controls and power button
  are visible; check hover and harmless click targets. Do not invoke power actions.
- Review shared corner joins by eye. Unopened edge interiors should stay hidden.
- With your existing auto-hidden taskbar, check collapsed and revealed states;
  a revealed Explorer taskbar retains priority. Do not change taskbar settings.
- Repeat on your monitor/DPI combinations. Actual pointer tracking, edge dwell,
  foreground focus and real taskbar interactions need these owner-run checks.
- Prior launch repair acceptance is still unreported: check installed desktop
  and packaged app click/Enter launches and ordinary typing afterward. Win tap,
  Win+E/Win+R/Win+D, Start suppression, outside-click close, Escape typing restore,
  and Ctrl+Alt+Shift+Q while search is open remain open unless already reported.

The earlier launch repair record and its historical commands follow.

# Launch identity repair - owner verification build (2026-11-28)

Attempt1 passed. Diagnosis showed stored identities byte-identical to enumeration
for96/96 entries; all normalization/rebuild flags false. Failed raw desktop
lookups needed the AppsFolder namespace, not display-name cleanup. The selected
identity stays unchanged. Final live resolution uses SHCreateItemFromParsingName:

| Kind | Success | Failure | Installed apps launched by check |
| --- | --- | --- | --- |
| Packaged-style AUMID | 32 | 0 | false |
| Desktop brace parsing name | 32 | 0 | false |
| Other | 32 | 0 | false |

Generated identities and actual shortcut/helper launch PASS; previous failing
first32 default-command check PASS; workspace193/0failed/76ignored, format,
static search10s idle0/0, fresh offline release and CPU8/GPU8 identity PASS.
No real app identity, path, name, AUMID or query was exported in diagnostics.
Raw desktop failures and HRESULTs are retained in APP_SEARCH.md/diagnostic logs;
final lookup success is reported separately. No installed application was
launched by automated checks. Packaged activation/Explorer fallback on real
apps remain owner-run. Available checks passed, not full owner acceptance.

## Historical launch repair Command Prompt launch

Close prior Rust Awl using Ctrl+Alt+Shift+Q. From the repository root:
```cmd
start "" ".\target\search-launch-identity-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-launch-identity-owner.log
```
SHA256: 5E8DF57BD9DF2619017601FD4A41AE654EB3889148F7249B9AE24729557BC5CC.
Earlier release directories and commands remain preserved in HANDOFF.md.

## Owner launch checklist - all NOT RUN on this repair build

- Launch an installed desktop app by clicking its result, then by selecting it
  and pressing Enter. The app opens and successful launch closes search.
- Repeat for an installed packaged app. Check activation of already-running and
  closed apps as applicable; no real power actions.
- After launch/close, confirm ordinary typing goes to the expected foreground
  app. Failed/uninstalled targets should show only the generic failure message.
- Existing Win tap/Start/chords, outside click, Escape/quit and actual auto-hidden
  taskbar checks remain open unless already reported. Both native focus fixtures
  retain the owner's PASS and were not rerun in the sandbox.

## Exact automated commands

All commands below already ran; real installed-app launching stays owner-run.
The helper build was completed in the preceding repair stage and its receipt
was regenerated successfully in this continuation. Final release directory
was NEW on this run. Do not rebuild preserved earlier targets.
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
Static idle is a generated renderer fixture, not full-shell clock-aware ETW or
leak certification. No real GPU recovery/secure-desktop behavior is newly
certified by this launch repair. No Windows settings were changed.

## Historical launch failure and earlier builds

The following records refer to older source/builds and are preserved for audit.

# Launch failure reported by owner — repair STOPPED (2026-11-28)

Owner reports real installed-app launch fails from both click and Enter in the
hook build below. This is a FAILED owner launch check. Draft repair dispatches
the selected Shell item's default command. Generated shortcut/helper launch and
argument/Unicode preservation PASS, but live AppsFolder default resolution FAILS
with HRESULT0x80070002 (file not found). No installed app was launched by tests.
STOP per acceptance rule; no new release, workspace/idle/identity rerun or extra
investigation after failure. HANDOFF.md records the next bounded step.
Do not treat the existing start line below as a launch fix; it is preserved for
the prior build only. No repeat owner launch test requested until repair passes.

# Prior search hook build (2026-11-28)

Available software checks PASS: workspace191/0failed/72ignored, format, three
unarmed and three armed hook install/teardown cycles, four unarmed native
quit/shutdown/emergency/Escape scenarios, search motion/10s static idle0/0,
fresh offline release and CPU8/GPU8 byte identity. The armed lifecycle test
emitted no hardware keys; it does not certify Start suppression/chord delivery.
All14 generated motion frames privacy-reviewed. Receipts: APP_SEARCH.md.

Current owner-verification build: target/search-hook-final-build/release/Awl-Rust-Dev.exe.
SHA256: 220D550FA4F245DB871C352889CD241350E359CC0EF5F98EE943FF93BD661136.
Close the prior Rust Awl with Ctrl+Alt+Shift+Q. From the repo in **Command Prompt**:
```cmd
start "" ".\target\search-hook-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-hook-final-owner.log
```
Last validated pre-hook build and its unchanged exact command remain in HANDOFF.md.

One short owner checklist (no elevation/settings changes; all hardware results
NOT RUN for this build):

| Check | Owner action | Result |
| --- | --- | --- |
| Win tap / Start | Tap either Win key, type immediately; repeat close/reopen from another dedicated test app. Search opens and native Start stays closed. | NOT RUN |
| Native chords | Win+E, Win+R, Win+D; pre-held Ctrl/Alt/Shift and Win+Shift+S/Tab. Native shortcuts continue, search closes, no stuck modifier. | NOT RUN |
| Outside / Escape | Click outside into a dedicated test app, type there; reopen search, Escape, type normally. Repeat both opening origins. | NOT RUN |
| Edge dwell / ownership | Brief contact must not open; hold centered bottom >=300 ms. Leave/reentry resets. A covering test window and revealed real Explorer taskbar block opening; repeat with the owner's existing auto-hidden taskbar collapsed/revealed, without changing its settings. | NOT RUN |
| Real launch | Filter/scroll and launch one harmless installed app with Enter and click; favorite/hide/restore still work. No power actions. | NOT RUN |
| Quit | With search open, Ctrl+Alt+Shift+Q exits; native Win behavior returns. | NOT RUN |

UIPI/elevated/secure-desktop limits: ordinary Awl cannot promise foreground focus
or first-chord delivery to elevated targets. Zero/partial SendInput failure
passes the physical event and disarms interception; partial insertion attempts
bounded Win release. This failure branch was NOT exercised natively. No
cross-desktop capture/elevation workaround. Physical ordering, Start suppression
and lock/UAC return remain owner checks. Full renderer device-loss recovery with
active search was source-reviewed but NOT exercised end to end; native Input
teardown/reinstall passed. Static scene idle is not full-shell clock-aware ETW
or a leak certification. Both foreground-focus gates below retain the owner's
PASS; they were not rerun in the sandbox.

Exact automated commands (already run; no owner rerun required):
```cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/search-hook-final-build
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_unarmed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_armed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_quit_shutdown_and_emergency_teardown_unarmed -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-hook-final-build/release/Awl-Rust-Dev.exe -Output target/search-hook-final-legacy
```

# OWNER-RUN native focus gates - PASS (2026-11-28)

Run in a normal interactive session; the sandbox cannot reliably obtain real
foreground focus. The owner ran both exact commands below and reported PASS.
Assertions unchanged; this closes the focus gate for the descriptions/default-list
slice. These tests leave the keyboard hook unarmed and do not certify hardware
Win/chord interception.

```cmd
cargo test --offline -p awl-platform --lib app_search::tests::native_search_focus_for_both_origins -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::native_search_reopen_without_retained_focus -- --ignored --exact --nocapture
```

| Owner-run gate | Result reported 2026-11-28 |
| --- | --- |
| native_search_focus_for_both_origins | PASS: origins=2 text_route=foreground_window capture_cleanup=true interception=false |
| native_search_reopen_without_retained_focus | PASS: origins=2 scenarios=4 retained_focus=false deferred_reacquire=true stale_retry_ignored=true |

---
# Prior build - search reopening focus (2026-11-28)

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In **Command Prompt**:

```cmd
start "" ".\target\search-refocus-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-refocus-owner.log
```

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| F1 | Immediately after launch with another normal app foreground: tap Win and type without clicking search. | No | NOT RUN by owner; native acquisition regression passes |
| F2 | Close with Win while search has focus; reopen and type. Repeat several times. | No | NOT RUN |
| F3 | Click outside search into another app, type there, then Win-open search and type immediately. This is the previously reported failure path. | No | NOT RUN; native no-retained-focus/reopen scenarios pass |
| F4 | Edge-open search, type, leave its section to close, interact with another app, then edge-open and type without clicking the field. | No | NOT RUN |
| F5 | Repeat with the border previously hidden by a covering window, and on each monitor. | No | NOT RUN; native hidden/visible overlays covered |
| F6 | Late click-to-type hint clears when focus actually arrives; caret/selected input agree with typing. Outside-click/Escape and quit shortcut restore normal input. | No | NOT RUN; native text/capture cleanup passes |
| F7 | Win+E/Win+R and ordinary shortcuts still work. Separately note elevated-app or secure-desktop behavior; this repair does not bypass Windows foreground policy. | No for normal checks; elevated test app only if chosen | NOT RUN |

Report, limits, command/hash and files: APP_SEARCH_REFOCUS.md. Native regression
uses synthetic same-thread windows and unarmed interception; real cross-process
Win/edge permission is an owner check. Earlier appearance/behavior checklists
remain applicable with this build.

---
# Prior build - reference landing/resize motion (2026-11-28)

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In **Command Prompt**:

```cmd
start "" ".\target\search-reference-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-reference-owner.log
```

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| R1 | Filter several rows to fewer: rapid sideways exit, springy landing with a smaller rebound, then exact settle. Compare feel with your video. | No | NOT RUN by owner; core/native fixtures pass |
| R2 | Section top resizes with overshoot and settles; search field stays anchored at the bottom. Last-row-only/zero-result filters do not clip remaining content. | No | NOT RUN |
| R3 | Rapidly type/backspace/reverse during motion; no positional jump, no stuck motion. Existing wheel/favorite/Hidden apps behavior remains usable. | No | NOT RUN; exact zero-time reversal tests pass |
| R4 | Recheck Win/edge focus and dismissal, Escape/outside click, real launch and quit shortcut. | No | NOT RUN; common native focus/cleanup passes |

Report, validation scope, file list and preview: APP_SEARCH_REFERENCE.md.
Synthetic preview: target/search-reference-review/review-sheet.png.
Earlier checklists remain applicable using this build. Visual match is an owner
judgment; fixtures verify behavior/settle/geometry, not exact video equivalence.

---
# Prior build - scroll, favorite order and fitted reflow (2026-11-28)

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In **Command Prompt**:

```cmd
start "" ".\target\search-fit-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-fit-owner.log
```

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| S1 | Open search, wheel down/up over the section: reach every installed app and stop at both ends. Check a touchpad/partial wheel movement if available. | No | NOT RUN by owner; core scroll tests pass |
| S2 | Favorite three apps in a deliberately nonalphabetical order; they appear first in that order. Remove/re-add the middle favorite: it moves to the end of the favorite group. Restart and verify order persists. | No | NOT RUN; persistence/refavorite tests pass |
| S3 | Filter six visible results to fewer: removed rows rapidly slide right, then rows above drop with a small landing bounce; no removed row launches. | No | NOT RUN; synthetic native sequence passes |
| S4 | With fewer results the section becomes shorter while the input stays at the bottom. Check one result, zero results, clear and rapid backspace/retype. No visible jump when reversing. | No | NOT RUN; core resize/exact-zero-time reversal tests pass |
| S5 | Arrows/PageUp/PageDown keep selection visible after scrolling; Enter and mouse launch the intended app. Favorite/eye actions remain separate from launching. | No | NOT RUN |
| S6 | Both opening methods focus typing; edge-opened search closes outside its current smaller bounds, Win-opened stays on pointer exit. Win/outside-click/Escape close; Ctrl+Alt+Shift+Q quits. | No | NOT RUN; native common focus/capture cleanup passes |

Report/evidence/build hash/file list: APP_SEARCH_SCROLL.md. Preview:
target/search-fit-review/review-sheet.png (generated names/artwork only).
Old preference files cannot recover original favorite click chronology; subsequent
changes retain order. Earlier checklists remain applicable using this build.

---
# Prior build - search focus and opening source (2026-11-28)

Close prior Rust Awl with Ctrl+Alt+Shift+Q. In **Command Prompt**:

```cmd
start "" ".\target\search-entry-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-entry-owner.log
```

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| E1 | Tap Win: search opens; type immediately without clicking the field. Start does not also open. | No | NOT RUN by owner; common native focus path passes |
| E2 | Move outside a Win-opened section: it stays open. Tap Win again: it closes and normal typing resumes. | No | NOT RUN |
| E3 | Open by bottom-middle contact; type immediately. Move into the section, then leave its area: it closes and previous app receives typing. | No | NOT RUN; source/bounds tests pass |
| E4 | Repeat edge opening at both horizontal ends of the activation span and on scaled/offset monitors; no instant self-close during expansion. | No | NOT RUN |
| E5 | Open with Win on one monitor, contact bottom of another: the keyboard session remains on its original monitor. | No | NOT RUN |
| E6 | For both origins: arrows/Enter, mouse launch, outside click and Escape work; no stuck pointer capture or typing capture after close. Ctrl+Alt+Shift+Q still quits while open. | No | NOT RUN; native capture cleanup passes |
| E7 | Win+E, Win+R and other Win chords retain their normal behavior. | No | NOT RUN; hook rewrite remains pending |
| E8 | If Windows refuses activation, generic click-to-type hint appears; clicking the search field acquires typing. Test elevated apps separately; secure desktop remains outside this check. | No; use an elevated test app only for that case | NOT RUN |

Report/build hash and validation limits: APP_SEARCH_ENTRY.md. Earlier checklists
below remain applicable using this build. Taskbar-aware dwell and keyboard-hook
hardening are still pending; this slice does not certify them.

---
# Prior build - opaque border, smooth controls and subtitles (2026-11-27)

Close only prior Rust Awl with Ctrl+Alt+Shift+Q first. This launch command
supersedes older commands below. In **Command Prompt**:

```cmd
start "" ".\target\search-polish-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-polish-owner.log
```

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| P1 | Entire visible border/section background is fully opaque; open center remains clear/sharp over a dedicated app window. | No | NOT RUN by owner |
| P2 | Search row highlight is more subtle and closer to its section color; existing sliding/stretching travel remains smooth. | No | NOT RUN |
| P3 | Click/reverse heart state: fill/pulse and favorite reordering animate without launching. | No | NOT RUN; fixtures pass |
| P4 | Hide: eye animates, outgoing app fades, other rows move up; the hidden app cannot launch. Hidden apps mode restores via animated slashed eye. | No | NOT RUN; fixtures pass |
| P5 | Apps with useful metadata show a smaller description under the raised name; others keep a centered title. Check long names/subtitles and right action spacing. | No | NOT RUN; native coverage77/183 |
| P6 | Restart: previous favorites/hidden choices remain. Ordinary launch, typing, Escape and outside-click behavior still work. | No | NOT RUN |

Report/file list: APP_SEARCH_POLISH.md. Preview:
`target/search-polish-review/review-sheet.png` (synthetic descriptions/artwork).
Real metadata is best-effort; reference-site marketing taglines are not universal.
Prior keyboard-hook hardening, taskbar-aware dwell and blur amendments remain
pending/outside this slice. Earlier owner checklists remain open using this build.

---
# Current build — search favorites/hidden/hover (2026-11-27)

Close only prior Rust Awl with Ctrl+Alt+Shift+Q first. This command supersedes
older build commands below. Run in **Command Prompt**:

```cmd
start "" ".\target\search-favorites-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-favorites-owner.log
```

| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| F1 | Focused input retains its selected color/caret, with no outline. Rows are taller and long names end in ellipsis before controls. | No | NOT RUN by owner |
| F2 | Move between rows, reverse midway and use keyboard arrows: selection slides with stretch and settles. | No | NOT RUN; native/core fixtures passed |
| F3 | Click heart: filled state and favorite-first order. It must not launch. Unfavorite reverses state/order. | No | NOT RUN |
| F4 | Click eye: app vanishes immediately, including when searching its exact full name. It must not launch. | No | NOT RUN |
| F5 | Input eye opens labeled Hidden apps mode. Slashed eye restores; input eye returns to normal search. Restored favorite remains favorite. | No | NOT RUN |
| F6 | Exit/restart this build: favorite/hidden choices remain; query does not persist. | No | NOT RUN; synthetic persistence tests passed |
| F7 | Ordinary row click/Enter still launch correctly; Escape/outside click close as before. | No | NOT RUN |

Report/file list: APP_SEARCH_FAVORITES.md. Preview:
`target/search-favorites-review/review-sheet.png` (generated content only).
Border opacity remains95%. Previous keyboard-hook hardening and taskbar-aware
edge dwell remain pending and are not certified by this slice. Earlier owner
checklists below remain open; use this executable for the current pass.

---
# Current build — app-search visual fixes (2026-11-27)

This launch command supersedes older inspection commands below. Close only the
previous Rust instance with Ctrl+Alt+Shift+Q first. In **Command Prompt**:

```cmd
start "" ".\target\app-search-visual-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/app-search-visual-owner.log
```

| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| V1 | Open search: real app artwork replaces generic outlines where Windows supplies artwork. Check your classic and packaged apps. | No | NOT RUN by owner; native extraction64/64 passed |
| V2 | Input has selected theme color and outline when actually focused; empty placeholder is readable, caret visible; type/backspace and check caret follows query. | No | NOT RUN; synthetic preview reviewed |
| V3 | Type a long query: text and caret stay inside input; close/reopen restores normal field state. | No | NOT RUN |
| V4 | Entire border/section fill is95% opaque; open desktop center remains clear. | No | NOT RUN |

Report: APP_SEARCH_VISUAL_FIX.md. Synthetic preview:
`target/app-search-visual-review/filtered.png`.
Keyboard replacement and300ms/taskbar dwell remain pending; the visual slice
does not certify those behaviors. Earlier geometry and full-shell checklists
below remain relevant, using this new executable for a fresh owner pass.

---
# Current app-search geometry inspection build — 2026-11-27

This is the current build for the narrow geometry repair; older commands and
STOP entries below are historical. Automated geometry/render gates passed; the
broader keyboard-safety/dwell slice is NOT accepted. The replay hook is unchanged,
mask-key replacement is proposal-only, and 300ms/taskbar-aware dwell is pending.
Do not mark those pending behaviors PASS from this build.

Close only Rust Awl with Ctrl+Alt+Shift+Q first. Run in **Command Prompt**:

```cmd
start "" ".\target\app-search-repair2-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/app-search-repair2-owner.log
```

Build SHA256:3909A16141E48A438CC3CC16339E1260EA7623B7541621A4240E989C8B9FCC67.
Report: APP_SEARCH_REPAIR_REPORT.md. Synthetic preview:
`target/app-search-review/review-sheet.png`. No personal app names in evidence.

| Step | Owner check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| S1 | Bare LWin/RWin opens search; native Start does not also open. Repeat/toggle. | No | NOT RUN; current replay hook, not hardened replacement |
| S2 | Win+E, Win+R, Win+Shift+S and other normal chords still perform their native actions. | No | NOT RUN |
| S3 | Type a harmless app name; filter, Backspace, arrows and Enter select/open the intended app. | No | NOT RUN |
| S4 | Click a result to launch; click outside to close without swallowing that click. | No | NOT RUN |
| S5 | Escape closes, restores normal typing to the previous app and leaves no pointer capture. | No | NOT RUN; expanded native safety test pending |
| S6 | Ctrl+Alt+Shift+Q exits while search is open; normal typing/native Start work after exit. | No | NOT RUN; expanded native safety test pending |
| S7 | Bottom-center contact requires300ms; leaving early cancels; revealed auto-hidden Explorer taskbar/covering window blocks activation (D075). | No | PENDING IMPLEMENTATION; current contact is immediate |
| S8 | Launch one installed classic app and one packaged app from real results; correct names/artwork and no.exe suffix. | No | NOT RUN |
| S9 | On each monitor, open/close search over empty desktop and a dedicated maximized fixture; adjacent edges stay hidden, closed bottom stays flat. | No | NOT RUN |

Full-shell owner checklist below remains open. No unsafe power action is required
for app search. Wallpaper-blur amendments remain on hold.

---
# Owner verification — frozen hover-details build

Build: `target/hover-delay-build/release/Awl-Rust-Dev.exe`.
Feature freeze: no new features until the owner completes this pass and decides
next scope. Fill PASS / FAIL / NOT RUN and a short note in the result column.
Automated fixture results do not fill these owner-result cells.

Run from the repo in a normal PowerShell. Close only the prior Rust dev instance
with Ctrl+Alt+Shift+Q. Do not close the separate WPF Awl by mistake.

```powershell
.\target\hover-delay-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/hover-delay-owner.log
```

Use dedicated empty fixture windows for input/window tests. No personal data in
screenshots, logs or shared traces. Normal checks need no administrator access.
The current config's existing taskbar guard may temporarily hide the Explorer
bar while Awl runs; exit Rust Awl to compare the real taskbar. Do not change
Windows display, taskbar settings or work area for this pass.

| Step | Short action and expected result | Elevated PowerShell? | Result / notes |
| --- | --- | --- | --- |
| 1 | Start the exact build above. Check border, status stack and circular headers on each monitor. Quit hotkey exits only Rust Awl. Relaunch. | No | NOT RUN |
| 2 | Open two empty test windows. Expand Home. Click an inactive entry: correct window focuses. | No | NOT RUN |
| 3 | Click its active entry: it minimizes. Click again: it restores and focuses. Check a restored and a topmost fixture with a physical mouse. Record PASS/FAIL/FLASH separately. | No | NOT RUN |
| 4 | Collapse/reopen Home; rapidly reverse it while expanding. Rows clip cleanly, remain clickable, and no blank flash appears. | No | NOT RUN |
| 5 | Open categories, including a long/paged list and an empty category if available. Entries filter correctly, page arrows reach all apps, rapid switches settle cleanly. | No | NOT RUN |
| 6 | Exit Rust Awl and note your real Windows taskbar pins/order without changing them. Relaunch; compare Pinned names/artwork and note missing, extra or reordered pins. Modern/policy pin coverage is not certified. | No | NOT RUN |
| 7 | Launch a harmless stopped pin. Check Pinned remains separate from running Home/category views and opens the intended app/shortcut arguments. | No | NOT RUN |
| 8 | Move between adjacent and distant circular targets in both directions. Confirm stronger stretch, smooth reversal and circular settled highlight, without lingering animation. | No | NOT RUN |
| 9 | Hover an app for less than 0.2 s, then leave: no detail opens. Hover for at least 0.2 s: its name section grows out of the border aligned with that row. | No | NOT RUN |
| 10 | Move from the icon into its detail; it stays open. Leave an attached detail: it retracts. Hover another app: dwell restarts and text/anchor changes correctly. Long text may be ellipsized. | No | NOT RUN |
| 11 | Hover Wi-Fi/Bluetooth/battery for 0.2 s. Check real network name when Windows permits it, connectivity warning, radio status and battery percentage/charging. Unavailable data must not claim a connected/charged state. | No | NOT RUN |
| 12 | Drag the detail away; release, re-drag, then bring it near home and release. Test Escape during dragging. Check text follows its field and no invisible stale hit area remains. One detached detail per monitor persists until another dwell replaces it. | No | NOT RUN |
| 13 | Open/close Power; click outside and change foreground. It dismisses and outside input reaches the other window. Check inline/fallback layout without changing display settings. | No | NOT RUN |
| 14 | Test only short or cancelled holds on Shutdown and Restart (release well before 3 s; also move off/Escape). Rings are red; no action should fire. **Do not complete Shutdown/Restart holds during this checklist. Save all work before any separate power-operation test.** | No | NOT RUN |
| 15 | Hold a status control for 3 s. White ring completes and the matching Settings page opens. Short clicks/off-target/release cancel. Test one control at a time. | No | NOT RUN |
| 16 | **Optional Sleep test only: SAVE ALL WORK FIRST.** Close sensitive activity, click Sleep once, then wake/sign in and confirm Awl recovers. Do not use Shutdown/Restart as substitutes. | No | NOT RUN |
| 17 | B4: drag existing configured sections or the fallback power section when available. Check dead zone, far drop, re-drag, near-home snap and Escape/capture-loss return, with text/content clipped to the field. | No | NOT RUN |
| 18 | D1 click-through: with an empty fixture behind the shell, click dock entries, open interior desktop beside the dock, and painted border separately. Entries capture; interior passes through; painted B1 border captures by design. | No | NOT RUN |
| 19 | D1 window lifecycle: move/resize/maximize/restore/minimize/close/snap dedicated windows, including two windows of the same app and another virtual desktop. No stale entries; only intended current-desktop window activates. See D1_OWNER_CHECKS.md. | No | NOT RUN |
| 20 | D1 packaged identity: test a direct packaged window, then an actual hosted ApplicationFrameWindow with hidden/minimized CoreWindow child if available; check artwork and restore after minimizing. Two packaged HWNDs keep independent actions. Calculator being direct does not prove hosted behavior. Record NOT AVAILABLE if no verified hosted fixture exists. | No | NOT RUN |
| 21 | D1 elevation boundary: keep Awl normal; use only a dedicated harmless elevated fixture. Check physical focus/minimize/restore, note denied focus/FLASH without weakening gates. | Yes, only to create elevated fixture; Awl stays normal | NOT RUN |
| 22 | Repeat fixture open/close and minimize/restore bursts, quit/relaunch Rust Awl, and note stale windows, crashes or increasing handle/resource use. This observation does not by itself close the D1 leak gate. | No | NOT RUN |
| 23 | Close personal apps and Rust Awl. Run the isolated idle trace command below in elevated PowerShell; follow its physical drag prompt, then leave input untouched. It checks a marked 300-s idle interval and graceful exit counters. | **Yes** | NOT RUN |
| 24 | Review trace/log locally. Record present/commit deltas (must be zero), check ETW for work at rest, and note remaining D1 idle/leak limitations. Review metadata before sharing ETL. | Trace capture yes; log review no | NOT RUN |

Idle trace for this exact build and Home configuration (choose a new output
folder each time; do not run another Rust Awl alongside it):

```powershell
.\tools\run-idle-trace.ps1 -RunDirectory target/owner-hover-delay-idle-01 -ExecutablePath target/hover-delay-build/release/Awl-Rust-Dev.exe -ConfigPath config/awl.toml
```

The script refuses existing/unknown WPR sessions rather than cancelling them.
It runs 30 s of owner dragging, 20 s settling, then 300 s of quiet capture.
WPR includes process/path/activity metadata; close personal apps first and
review the ETL before sharing. The script requires elevation and starts/stops
only its owned Rust dev PID. It was syntax-checked here, not executed elevated.

Owner decision after pass: ____________________  Date: ____________________
Blocking failures / approved next scope: __________________________________




Pending, unaccepted clock/status refinement would add the stacked local weekday/date/time
above dock-sized status controls (35-DIP rows, 41-DIP pill width). The clock is
hidden below 560-DIP logical height so Home/Pinned pages remain usable. Test
minute rollover and the local am/pm/date when the clock is visible. Status holds
and 0.2-second details retain their previous behavior.

The existing 300-second idle trace still requires zero total present/commit
changes; that criterion has NOT been changed. A visible live clock intentionally
updates each minute and will be counted by that script. Keep steps 23-24 marked
NOT RUN / clock-aware owner decision pending for this build; do not interpret
these intentional updates as a passed zero-update trace. Static native ten-second
fixture idle results remain separate. No elevated WPR trace was run here.


Clock/status slice STOP: the larger-control separation gate failed. No validated
clock build is available. Commands above retain the last validated hover-delay
build. The preceding clock-specific notes apply only to the pending refinement,
not that validated executable. See CLOCK_STATUS_REPORT.md.

## Clock repair inspection build - 2026-11-22 (UNVALIDATED)
This supersedes the earlier pending idle-policy note: the owner approved two
300-second runs, clock disabled with strict zero deltas, then enabled with ONLY
measured minute-boundary output. Native measured cost is 4 presents / 1 commit;
the trace calibrates its own actual scene before measuring. Neither elevated
trace has been executed here. The validated build at the top remains unchanged.
Inspection command (normal PowerShell, repository directory):
```powershell
.\target\clock-repair-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/clock-repair-owner.log
```
| Step | Additional inspection | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 25 | Check local weekday/date/time and am/pm; leave visible over a minute and confirm update at the minute boundary. | No | NOT RUN |
| 26 | On an available monitor below 560 logical DIP, confirm clock hidden; do not change display settings for this check. | No | NOT RUN |
| 27 | Run both clock-aware idle traces using the command below after closing personal apps and the inspection instance. | Yes | NOT RUN |
```powershell
.\tools\run-idle-trace.ps1 -RunDirectory target/owner-clock-repair-idle-01 -ExecutablePath target/clock-repair-build/release/Awl-Rust-Dev.exe -ConfigPath config/awl.toml
```
STOP: native category fixture failed at crates/platform/tests/dock_sections.rs:80.
This release cannot be labelled validated. Remaining frozen gates were stopped;
see CLOCK_STATUS_REPORT.md. Feature freeze remains.

## Edge reveal / background-app inspection - 2026-11-27
Build: target/background-apps-build/release/Awl-Rust-Dev.exe.
```powershell
.\target\background-apps-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-apps-owner.log
```
Close the previous Rust instance using Ctrl+Alt+Shift+Q before starting.
| Step | Action / expected result | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 28 | With a test window covering the border, approach within 1 pixel without touching: no reveal. Touch the physical edge: reveal promptly. | No | NOT RUN |
| 29 | Repeat each edge and corner, including another monitor if present. Move out of the rail/control area: retract without needing a second push. | No | NOT RUN |
| 30 | Move onto a revealed section, then leave it. Section remains reachable while hovered, but an open menu alone does not pin reveal. Repeat during animation and after window movement. | No | NOT RUN |
| 31 | Click the arrow above the clock: list grows upward and arrow turns down; click again: retracts and arrow turns up. Below the clock cutoff, arrow sits above status controls. | No | NOT RUN |
| 32 | Open with many background apps: grid remains in the border; use both page arrows to reach all entries. Hover an icon to identify its name and PID. | No | NOT RUN |
| 33 | Click a known background app. It receives a foreground/open request; apps without a UI may not show a window. Close/reopen disclosure to refresh the snapshot. | No | NOT RUN |
| 34 | Use only a disposable background test app: release before two seconds to open; hold two seconds to stop. Move off the icon or press Escape before completion: termination cancels. A completed hold must not also launch it. | No | NOT RUN |
| 35 | Open/close Power and background apps alternately; check mutual dismissal, outside-click dismissal, and keyboard foreground changes. Exit and check the Rust process terminates cleanly. | No | NOT RUN |
These additions do not certify the earlier outstanding full frozen gate set.

## Arrow click / circular system hover inspection build
Use target/background-hover-build/release/Awl-Rust-Dev.exe. Normal capture release
now preserves the disclosure, and restored foreground does not immediately
dismiss it. Verify two successive arrow clicks open then close the list; move
across the arrow and Wi-Fi/Bluetooth/battery to check circular gray highlights.
Physical owner result: NOT RUN.
```powershell
.\target\background-hover-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-hover-owner.log
```
Close the previous Rust instance with Ctrl+Alt+Shift+Q first.

## Compact background-program build
Build: target/background-compact-build/release/Awl-Rust-Dev.exe.
Close the old Rust instance first (Ctrl+Alt+Shift+Q).
```powershell
.\target\background-compact-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-compact-owner.log
```
Verify one icon per executable even when it has multiple tasks. Hover entries:
name belongs to an attached section above the grid, without a per-icon overlay.
On a disposable program only, confirm a red ring and termination of its grouped
tasks after two seconds; releasing early still opens it. Result: NOT RUN.

## Stable background header build
Close the prior Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\background-steady-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-steady-owner.log
```
Verify one icon per executable name across paths; distinct executable names
remain distinct even when their icons look alike. Move between icons and gaps:
header remains visible and only name changes; no .exe suffix. Divider separates
name from icons. Icons have circular hover highlights; two-second close ring
stays red. Owner result: NOT RUN. No administrator access required.

## Flat background panel inspection
Close old Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\background-flat-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/background-flat-owner.log
```
Inline list: hover an icon for 0.2 seconds; its ordinary detail opens beside its
row and retracts after leaving. No fixed inline header or divider. Grid: persistent
name remains above icons without divider. Inspect its right edge with a full and
partial last row; it should be flat apart from intended rounded outer corners.
Owner result: NOT RUN. No elevated PowerShell needed.

## Wallpaper theme / Awl icon inspection
Close the preceding Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\wallpaper-theme-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/wallpaper-theme-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 36 | Original Awl mark appears above app bar; executable shows original app icon. Compact layouts keep dock usable. | No | NOT RUN |
| 37 | Border/pills/hover colors reflect wallpaper while text stays legible. Red hold/power indicators remain red. | No | NOT RUN |
| 38 | With different wallpapers on existing monitors, inspect each monitor's palette. Source/ten colors are recorded as wallpaper_palette lines. | No | NOT RUN |
| 39 | Switch wallpaper in Windows or Wallpaper Engine/Lively normally, and check theme refresh. No wallpaper playback or display setting change is required for other checks. | No | NOT RUN |
| 40 | Live wallpaper: inspect logged source. GPU-only hosts may use Wallpaper Engine preview or Windows fallback. These live-renderer paths were not verified here. | No | NOT RUN |
| 41 | Set wallpaper=false under [theme] and restart to check configured color fallback; restore true afterward if desired. | No | NOT RUN |
Live palettes refresh on wallpaper/settings notifications, not each video frame.

## Wallpaper Engine switch / triple-click refresh build
Close the previous Rust instance with Ctrl+Alt+Shift+Q, then run:
```powershell
.\target\wallpaper-refresh-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/wallpaper-refresh-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 42 | Start while Wallpaper Engine runs. Log should show wallpaper-engine-active-project rather than the unrelated cached Windows image. | No | NOT RUN |
| 43 | Switch between visibly green and blue wallpapers in Engine. Colors refresh after its active config is written. | No | NOT RUN |
| 44 | Open categories, Power/background lists and a detail; detach a disposable section. Triple-click the Awl mark. Sections return to default, details/holds cancel, fresh ten-color request logs as awl_refresh. | No | NOT RUN |
| 45 | One/two clicks do not refresh. Delayed clicks or clicking another control reset the sequence. Three quick completed logo clicks refresh once. | No | NOT RUN |
No physical owner interaction has been certified by the native fixture tests.

## Dark wallpaper palette build
Close old Rust instance using Ctrl+Alt+Shift+Q and run:
```powershell
.\target\dark-wallpaper-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/dark-wallpaper-owner.log
```
Check the green/pink and blue wallpapers: border selects darkest palette color;
control backgrounds remain slightly lighter, with readable text and red action
indicators. Wallpaper switching and logo triple-click refresh stay available.
Owner appearance result: NOT RUN. Normal PowerShell suffices.

## Clock/filter/perimeter-wipe build (2026-11-27)
Close the old Rust instance using Ctrl+Alt+Shift+Q. Normal PowerShell:
```powershell
.\target\theme-swipe-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/theme-swipe-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 46 | Clock day/hour/minute digits are slightly smaller and remain aligned. | No | NOT RUN |
| 47 | Open background apps: Node, WhatsApp, Cross Device Services, Defender Session Helper and WebView2/Message View 2 are absent; regular apps remain grouped. | No | NOT RUN |
| 48 | Switch green/blue wallpapers: new palette starts bottom-center, spreads both ways around the frame, pills and controls, and meets at top-center in about 0.9 seconds. | No | NOT RUN |
| 49 | Switch twice rapidly: current wipe finishes, latest palette follows; hover/click input and dragging stay usable. Leave idle afterward and confirm no continuing wipe. | No | NOT RUN |

## Soft wallpaper wipe build (2026-11-27)
Close previous Rust instance with Ctrl+Alt+Shift+Q, then run in normal PowerShell:
```powershell
.\target\soft-wipe-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/soft-wipe-owner.log
```
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 50 | Switch between contrasting wallpapers. Colors blend gradually across the traveling front on border, pills and highlights; no hard color seam or transparency flash. | No | NOT RUN |
| 51 | After about 0.9 seconds the exact new palette settles, with no continuing animation. | No | NOT RUN |

## Wallpaper switching backend (picker deferred)
Use docs/WALLPAPER_SWITCHING.md for the new build and explicit test command.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 52 | Start the new Awl build; call --switch-wallpaper with an installed project path. Wallpaper Engine is already running. | No | NOT RUN |
| 53 | Old wallpaper stays visible until the new live wallpaper grows from a rounded center shape; apps/icons remain above it and clickable. | No | NOT RUN |
| 54 | Border, pills and controls adopt new colors only where the growing shape reaches them; transition layer disappears afterward. | No | NOT RUN |
| 55 | Try a scene, web and video wallpaper separately. Record capture-unavailable or timing problems; initial capture failure must leave the wallpaper unchanged. | No | NOT RUN |
| 56 | Invalid path, absent Wallpaper Engine, concurrent request and readiness timeout leave no stuck cover. Timeout after an accepted load may leave the new wallpaper selected. | No | NOT RUN |
| 57 | With multiple displays, target --monitor 0 then another index; only that monitor switches. Leave idle and check no continuing transition updates. | No | NOT RUN |

## Wallpaper capture repair build
Use the Command Prompt commands in docs/WALLPAPER_SWITCHING.md (new directory:
target/wallpaper-capture-fix-build). The original project.json path was valid.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 58 | Retry the supplied project. Preparation reports GPU or GDI capture; snapshot fills the entire display rather than 128x128. | No; Command Prompt works | NOT RUN |
| 59 | On failure, record the new detailed log. No wallpaper is changed if initial capture fails. | No | NOT RUN |
| 60 | Check loading timing on scene/web/video wallpapers; there is no renderer-ready callback, so slow load behavior remains to verify. | No | NOT RUN |

## Exact-first / replay fallback build
Current build and Command Prompt commands: docs/WALLPAPER_SWITCHING.md,
target/wallpaper-replay-build. Exact live-frame preservation is preferred;
owner permits animation restart when exact capture is unavailable.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 61 | Retry switching. Log shows exact_live_frame when direct capture works; otherwise animation_restart, replay captured and replay_closed=true before the desktop switch. | No | NOT RUN |
| 62 | Fallback does not show the preview GIF or a visible popup over apps; it closes the temporary replay after preparation. | No | NOT RUN |
| 63 | A scene/video may show a different animation pose or replay audio briefly. Confirm acceptable fallback behavior; rounded reveal and Awl palette still follow the same shape. | No | NOT RUN |
| 64 | Failed replay leaves the original desktop wallpaper selected and no temporary popup/taskbar icon; helper exit destroys its owner-bound popup. | No | NOT RUN |

## Reveal visibility / performance repair
Current Command Prompt commands: docs/WALLPAPER_SWITCHING.md,
target/wallpaper-reveal-smooth-build. Start from a visibly different wallpaper.
| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 65 | New log shows wallpaper_cover visible=true front=true before reveal. The old image remains until the growing shape reveals the new wallpaper. | No | NOT RUN |
| 66 | Border stays visible during replay preparation and reveal; it follows the shape palette and resumes normal auto-hide afterward. | No | NOT RUN |
| 67 | Check smoothness and record frames/max_frame_us. CPU raster benchmark alone is not a desktop frame-rate pass. | No | NOT RUN |

## Right-edge controls and smaller left-bar artwork — 2026-11-27
Current validated build: target/quick-controls-build/release/Awl-Rust-Dev.exe.
Command Prompt launch and validation details: docs/QUICK_CONTROLS.md.

| Step | Check | Elevated PowerShell? | Result |
| --- | --- | --- | --- |
| 68 | Left-bar icons, clock hour/minute digits and am/pm are smaller; weekday and date retain their sizes. | No | NOT RUN |
| 69 | Press the physical center-right edge: volume/brightness expand; leaving closes; unrelated right-edge positions do not open it. | No | NOT RUN |
| 70 | Drag volume: sound follows the knob, its icon becomes a plain number while held and returns on release. Restore your preferred level. | No | NOT RUN |
| 71 | Drag brightness on supported displays; check the intended display changes and restore your preferred level. Unsupported control is disabled. | No | NOT RUN |
| 72 | Test captured drag beyond the panel, multiple monitors and display scaling; release always ends the hold. | No | NOT RUN |
| 73 | Switch to a contrasting wallpaper: reveal animation is now 900 ms after preparation, with border retained. | No | NOT RUN |

Automatic validation: 159 workspace tests passed, 56 ignored; native read-only
volume probe and synthetic control rendering passed; brightness read was denied
in the sandbox. Device writes and real desktop interactions remain owner checks.

2026-11-27 owner follow-up: current quick-controls-build now uses the whole
visible panel-height edge span, instead of center +/-28 DIP. Verify the closed
right border is flat before and after opening, and test both ends of that span.
Clock date number alone is now 15 DIP. These checks need no elevation.

Current build refinement — compact glass (2026-11-27), same quick-controls-build
launch command. No elevation needed: check the left pills/icons/text are about
20% smaller and every visible center responds to clicks/hover. Check Wi-Fi,
Bluetooth and upright battery states. Check 90% translucent border over both
wallpaper and a dedicated test window: blur may be suppressed by Windows.
Check no backdrop covers the screen center or sticks after auto-hide/dragging,
and repeat after device recovery. Owner results: NOT RUN.
Compact glass current build path supersedes the earlier path: target/compact-glass-build/release/Awl-Rust-Dev.exe (CMD launch in QUICK_CONTROLS.md). Existing running executable was locked. Tests 162 passed, format and synthetic native exports passed; actual blur needs owner check.

WHITE-CENTER REPAIR — current build target/glass-center-fix-build (2026-11-27).
Previous compact-glass-build failed the owner's desktop check: white center.
Close it before starting the repair; CMD command in QUICK_CONTROLS.md. Check:
1. Wallpaper visible inside border immediately after startup.
2. A normal application is visible and clickable through the shell center.
3. Auto-hide/reveal and device recovery do not reintroduce white coverage.
No elevation needed. Results: NOT RUN. True blur disabled; 90% tint retained.

2026-11-27 — Current narrow-left-build (CMD launch in QUICK_CONTROLS.md): verify
left border is 20% narrower with controls unchanged in size, centered on rail.
Logo is larger, clickable across its painted bounds and briefly shakes per click;
triple-click still refreshes. No elevation needed; result NOT RUN.
Masked blur is a separate approved test-only prototype. See MASKED_BLUR_PROPOSAL.md
for the generated checker visual command. It must show a sharp center and blurred
border before product integration. Current owner build still uses 90% tint only.

2026-11-27 — Host-backdrop owner test FAILED visible blur (sharp center, flat tint,
no artifacts, closes). STOPPED permanently for this slice; inactive-window
fallback is an unconfirmed hypothesis. Do not enable its dev-only dependencies.

Wallpaper-only prototype is also STOPPED pending owner review of a failed legacy
byte-identity gate (bottom-pushed-120). Do not treat its new release as validated.
Normal config/awl.toml still disables wallpaper blur. Inspection-only profile,
run command, generated preview grid and baseline/current images are documented in
WALLPAPER_BLUR_PROTOTYPE.md. Real wallpaper placement/refresh/appearance remains
NOT RUN by owner. No additional owner action is required until the gate failure
has been reviewed; no implementation work continued beyond the stop.

2026-11-27 — Legacy comparison investigation complete: the omitted frozen window
fixture caused the prior mismatch. Correct complete-input runner and fresh
compiled-disabled build pass CPU 8/8 and GPU 8/8 without baseline changes. See
LEGACY_BLUR_INVESTIGATION.md for region/magnitude and raw receipts. No production
code changed during this investigation. Pending owner amendments and stronger
blur are not yet implemented; this is the requested stop/report boundary.

## Bottom app search - BLOCKED, no owner build yet (2026-11-27)

Do not test app search using the older builds listed above. Current source
stopped at the unchanged edge-coverage gate; no app-search release is validated.
See APP_SEARCH.md for the failure and reproduction command. Once repaired and
validated, the owner pass must check bottom-center contact; Windows tap opens
without native Start; typing/filtering; arrows/Enter and clicking a harmless app;
Escape/outside close; Win+E/Win+R/Win+Shift+S; normal typing and native Start after
Awl exits; multi-monitor focus and maximized-window reveal. No elevation is needed
for these normal checks. All app-search owner results are NOT RUN.

2026-11-27 repair update: still BLOCKED. Geometry repair test has 3 failures;
there is no new validated release. The approved bounded chord forwarding and
300ms/taskbar-aware edge dwell are pending implementation. Add to the eventual
owner pass: Ctrl+Alt+Shift+Q while search is open; Escape restores ordinary typing
and releases capture; auto-hidden Explorer taskbar wins when revealed; covering
windows block edge dwell. All are NOT RUN; normal checks require no elevation.
