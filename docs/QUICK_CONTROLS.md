# Right-edge controls and compact left-bar build

2026-11-27. Build: target/quick-controls-build/release/Awl-Rust-Dev.exe.

Close the previous Awl with Ctrl+Alt+Shift+Q. From Command Prompt in the repository:

```bat
start "" ".\target\quick-controls-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/quick-controls-owner.log
```

Push the pointer against the physical right edge within 28 DIP of the monitor's vertical center. The section expands in 160 ms. Volume is above brightness. Drag either knob; while held, its icon becomes the value without a percent symbol. Move away to close; a captured drag keeps it open until release. Unsupported controls show a crossed-out icon.

The managed wallpaper reveal is 900 ms, reduced from 1200 ms. This excludes wallpaper preparation/loading time.

Left-bar application artwork is 21 DIP, category artwork is scaled to 90%, and status artwork is smaller. Clock hour/minute text is 17 DIP and am/pm is 14 DIP; weekday and date sizes are unchanged. Hit targets and the circle/separation assertions are unchanged.

Native implementation uses Core Audio for the default output and selected-monitor DDC/CI or WMI for brightness. Device access and coalesced slider writes run on an event-driven worker; no idle device polling. Uses the existing windows crate with additional API features, no new dependency packages or rendered windows. The panel uses one runtime section slot from the existing limit.

Validation: workspace tests 159 passed, 56 ignored; format check passed; workspace check passed; fresh offline release passed and latest-source release confirmation passed. The native read-only probe found volume 38; brightness returned access denied in the sandbox. No automatic test changed device levels. Actual volume/brightness setters and desktop edge behavior remain owner checks. Synthetic native exports passed at 96 and 144 DPI; the three-state montage was visually privacy-reviewed and contains only generated UI.

Receipts: target/quick-controls-{workspace-final,check,native,preview,release-final}.log.
Synthetic montage: target/quick-controls-preview.png.

Build command:
```bat
cargo build --offline --release --target-dir target/quick-controls-build
```

Files changed for this slice:
apps/awl/src/{main,hover_detail,hover_review_tests,shell_geometry,wallpaper_switch}.rs;
crates/core/src/{lib,quick_controls}.rs;
crates/platform/Cargo.toml and src/{lib,pointer,edge_reveal,quick_controls}.rs;
crates/render/src/{lib,gpu,home,quick_controls}.rs;
docs/{QUICK_CONTROLS,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.

Git was read-only. Suggested commit: Add right-edge volume and brightness controls and compact left-bar artwork.

2026-11-27 knob polish: filled bars now use a darker blue-gray, with opaque near-white thumbs for a distinct boundary. Hover eases over 120 ms toward a light cyan tint and 1-DIP radius increase; holding grows the radius by 2 DIP. Motion stops when settled. Date text alone reduced from 19 to 17 DIP; weekday, hour/minute and am/pm retain the preceding build sizes.
Changed files for this refinement: crates/core/src/quick_controls.rs, crates/render/src/{home,quick_controls}.rs, apps/awl/src/main.rs and docs/{QUICK_CONTROLS,PROGRESS,DECISIONS}.md.
Suggested commit: Separate slider thumbs visually and animate hover and drag emphasis.
Validation for knob refinement: workspace 159 tests passed, plus new targeted hover/drag/settle test passed; native synthetic export passed at 96/144 DPI and reviewed with no personal imagery. Format and offline release passed. Run command remains the quick-controls-build command above. Actual hardware writes remain owner verification.

2026-11-27 right-edge repair: closed quick-controls bounds retract beyond the smooth-union blend support, eliminating the residual right-border bulge. CPU sampling and GPU snapshot consume the same corrected bounds. Physical trigger and panel activation share the visible section's half-height (160 DIP, reduced on short displays); pressing anywhere along that full span opens it. Clock date alone reduced from 17 to 15 DIP.
Changed files: crates/core/src/{lib,quick_controls}.rs, apps/awl/src/main.rs, crates/render/src/home.rs, docs/{QUICK_CONTROLS,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Suggested commit: Remove closed quick-control bulge and expand edge activation span.
Validation: 161 workspace tests passed, 58 ignored; closed-border/full-span regression passed; format check and offline release passed. Real desktop visual confirmation remains owner verification. Receipts: target/quick-edge-{regression,tests,format,release}.log.

2026-11-27 compact controls and glass:
- Shell-only left UI uses 0.8 scale for geometry, artwork, text, pills, gaps and hit testing. Physical rail placement and monitor DPI are preserved; clock still hides below 560 actual DIP.
- Wi-Fi uses a compact filled fan; Bluetooth retains its rune and disabled indication; battery is upright with live level/charging/absent indicators. Smaller state glyphs remain distinct.
- Border tint alpha is 0.9 on the active Home shell. Renderer opacity defaults to 1 for legacy fixtures and is carried through CPU/GPU recovery and wallpaper wipes. Controls/text remain readable.
- Requests Windows 11 transient acrylic through DWMWA_SYSTEMBACKDROP_TYPE on the existing overlay, including replacement windows after recovery. Existing native window regions clip it. No extra HWNDs, new dependencies, desktop capture or idle polling. Startup logs frosted_backdrop result; Windows policy/compositor may suppress blur, leaving 90% translucent tint. Successful API acceptance does not certify visible blur. Desktop appearance, rounded edges and auto-hide need owner verification.
Changed files for this refinement: apps/awl/src/{main,hover_review_tests}.rs, crates/platform/src/lib.rs, crates/render/src/{lib,home}.rs, docs/{QUICK_CONTROLS,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Suggested commit: Compact the left controls and add translucent native glass styling.
Build-path correction: the running quick-controls executable could not be replaced (Windows access denied on file removal). Current build now goes to target/compact-glass-build/release/Awl-Rust-Dev.exe. Close the old instance with Ctrl+Alt+Shift+Q before launching:
```bat
start "" ".\target\compact-glass-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/compact-glass-owner.log
```
Validation: workspace 162 passed; layout/input/motion scaling passed at four DPIs; native synthetic icon exports passed and were privacy-reviewed; format passed. Actual Windows blur and owner desktop interaction remain unverified. Fresh release receipt: target/compact-glass-release-fresh.log.
Native backdrop API reference: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type (DWMSBT_TRANSIENTWINDOW; Windows 11 build 22621+). Acceptance remains a visual owner check on this region-clipped overlay.
Fresh offline release PASSED: cargo build --offline --release --target-dir target/compact-glass-build. Receipt: target/compact-glass-release-fresh.log.

2026-11-27 white-center repair (supersedes the native-acrylic claims above): owner observed the system backdrop filling the entire transparent desktop/application area. Native window regions did not safely constrain the system backdrop on this overlay. Removed all startup and recovery acrylic calls and the enable method. Every newly created overlay explicitly selects DWMSBT_NONE. Keep the shader/CPU border tint at 90%, smaller left controls and reference-style status icons. This is translucent tint only; true frosted blur is disabled pending a geometry-clipped implementation.
Acceptance: native hidden-window regression queries DWMSBT_NONE for both initial and replacement overlay; workspace tests and format must pass, then fresh offline release. No desktop/app capture is used. Owner must confirm the desktop and opened app remain visible, including after auto-hide and recovery.
Current run command after closing old Awl with Ctrl+Alt+Shift+Q:
```bat
start "" ".\target\glass-center-fix-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/glass-center-owner.log
```
Build: cargo build --offline --release --target-dir target/glass-center-fix-build.
Changed files: apps/awl/src/main.rs; crates/platform/src/lib.rs; crates/platform/tests/overlay_backdrop.rs; docs/{QUICK_CONTROLS,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Suggested commit: Disable full-window backdrop to restore transparent shell content.
White-center repair fresh offline release PASSED (target/glass-center-fix-build, 1m53s). Workspace 162 passed / 59 ignored; dedicated native no-backdrop regression passed; format passed. Desktop owner check pending.

2026-11-27 narrow rail and logo:
Actual left border in config/awl.toml is now 46.8 DIP (58.5 x 0.8). The existing
80% element scale remains unchanged, so controls keep their previous sizes and
are centered on the narrower rail. Logo paint and hit rectangle grow 25%; click
adds a bounded +/-1.6 logical-DIP horizontal vibration lasting 180 ms. This is
paint-only motion around a fixed hit rectangle and fully stops at idle. Existing
triple-click refresh remains intact. Exact shipped-width test now checks 46.8 DIP
and its matching field boundary, preserving exact assertions for the other edges.

Blur: owner approved docs/MASKED_BLUR_PROPOSAL.md. Hidden structural prototype
passed: two composition targets coexist on one overlay, native exact contour
excludes center, and full-window backdrop remains NONE. The optional generated
checker visual fixture is provided there. This is test-only code, not a product
blur implementation. Visible blur, live movement/recovery/idle/memory gates have
not passed yet, so the owner build retains only the 90% translucent tint.

Build/run (close previous Awl with Ctrl+Alt+Shift+Q):
```bat
start "" ".\target\narrow-left-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/narrow-left-owner.log
```
Build command: cargo build --offline --release --target-dir target/narrow-left-build.
Files changed for this slice: config/awl.toml; apps/awl/src/{main,hover_review_tests}.rs;
crates/core/src/{home_dock,refresh}.rs; crates/config/tests/edge_thickness.rs;
crates/render/{Cargo.toml,src/lib.rs,src/home.rs,src/backdrop_prototype.rs};
Cargo.lock (existing windows-core dev reference); docs/{MASKED_BLUR_PROPOSAL,
QUICK_CONTROLS,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
Suggested commit: Narrow the left rail and animate logo clicks; add bounded masked-blur prototype.
Validation for narrow rail/logo: workspace 163 passed / 60 ignored; latest four-DPI scaled hit/motion/logo check passed; vibration amplitude/settle test passed; native synthetic preview exported and privacy-reviewed; format passed. Fresh offline release and latest-source release confirmation passed in target/narrow-left-build. Masked blur hidden prototype passed again (receipt target/masked-blur-prototype-final.log); visible blur remains unverified and is not enabled in owner build. No Git writes.
