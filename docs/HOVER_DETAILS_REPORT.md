# Hover detail sections - frozen gates (2026-11-21)

Owner scope: stronger travelling hover stretch; 500 ms dwell on app/status
icons opens one small draggable text section per monitor aligned to that item.
Growth/retraction uses existing finite easing and the shared CPU field. Existing
B4 drag/cancel/snap remains the source of free poses. Keep attached section open
while pointer enters it; retain detached detail until a different dwell replaces
it. No persistent config changes, HWNDs, dependencies, features or new renderer.
Names/SSID are UI only, never logged. Synthetic names/network for evidence.

Frozen implementation values: hover leading edge 100 ms, trailing 280 ms;
dwell 500 ms (not before), panel growth/retraction 180 ms; one runtime slot
before power, within existing 32-section cap; nominal depth 260 DIP, height
44 DIP, clamped within monitor with 8-DIP edge margins. Text bounded to fit.
One native one-shot dwell wake, no idle polling or rendering during dwell.

Gates before measurement: dwell cancellation/retarget/revision/once checks;
panel alignment/clamp/grow/retract/settle and existing B4 drag/snap checks;
strong stretch and finite reversal, unchanged height/DPI tests; workspace and
format; explicit synthetic native growth/drag/settle with stable surfaces,
zero rebuilds/empty commits on attached growth and marked ten-second idle
counter deltas zero; existing 20 recoveries and eight legacy byte comparisons;
fresh offline release. Review synthetic preview. Record allocation change and
physical/live input/SSID limitations. Stop on failed frozen gate.

Before measurement: adjacent hover peak height must exceed 1.35 times the 35-DIP circle, reversal at dt=0 must be continuous, settle exact within existing tolerance. Native detached movement uses stable IDs after its first free-surface allocation; attached growth requires zero rebuilds.

## Implementation notes

A single __awl_hover runtime section is inserted before __awl_power, retaining
the power section's last-slot identity and staying within the existing 32-slot
limit. It uses 260-DIP nominal depth and 44-DIP height; the CPU field creates
both painted shape and hit ownership. Existing section label rendering uses
14-DIP text with an inset past the dock while attached, and symmetric content
padding when detached. Long names are ellipsized, controls removed. The existing
surface reserve grows to cover this depth; the native fixture records bytes.
The motion input superset covers possible vertical alignment and is replaced
by existing exact-region completion at settle.

One native SetTimer wake targets the dwell deadline and kills itself before
waking the existing event loop. Finite 180-ms easing handles growth/retraction.
Entering the detail keeps it open. Existing B4 drag capture, cancellation and
snap behavior is used; a detached detail remains until a different dwell replaces
it. One detail per monitor is an implementation choice for this owner request.

App labels use Windows Shell display names with a path-stem/Application fallback,
not window titles. Status text uses the worker's existing connectivity/battery
snapshot; connected SSID is read from WLAN profile details when permitted, and
falls back to connection state when unavailable. SSID/name text is UI-only.
Bluetooth still reports radio status, not paired/connected devices. No new
Windows features or crates are required.

Changed product files: apps/awl/src/{main,dock,hover_detail,shell_geometry}.rs;
crates/core/src/{lib,ui_motion,system_status}.rs;
crates/platform/src/{pointer,dock,system_status}.rs;
crates/render/src/home.rs. Tests: core/tests/dock_circles.rs,
platform/tests/{dock_sections,status_icons}.rs, and hover_detail.rs unit/native
fixtures. Documentation: this report, PROGRESS.md and DECISIONS.md.

## STOP: existing hover settle gate failed

2026-11-21: workspace failed at
crates/core/tests/dock_sections.rs:118 in
switching_reflows_continuously_hover_eases_and_removed_tabs_settle.
After retargeting hover the existing test advances 60 ms then 200 ms and
requires !active. The new 280-ms trailing edge is still active at 260 ms.
Assertion and thresholds unchanged. Stopped under AGENTS.md; no attempted
rescue, assertion edits or new machinery. This slice is not accepted and
there is no validated new release. The concurrent release build was interrupted.

Passed before STOP:
- cargo fmt --all -- --check.
- Three new dwell/status-text/clamp/growth/shared-drag/snap unit tests.
- New stronger adjacent stretch/reversal/exact-settle test; existing circle
  geometry/DPI test and motion polish test.
- Unchanged height/DPI matrix, including status separation/reachability.
- Native detail fixture: attached growth zero rebuilds/empty commits,
  detached movement stable free-surface IDs after allocation, shared drag/snap.
  Marked 10-second idle presents 225->225 and commits 50->50.
- Native status snapshot and subscription teardown. This is not real SSID
  availability or hardware transition acceptance.

Native plane reserve: 590,688 -> 708,192 bytes (+117,504 per BGRA plane)
for the 640x480 fixture; left strip 285x408 with 640x36 top/bottom and
36x408 right. Actual scene/monitor totals remain dependent on DPI/size.
Synthetic preview target/hover-details-preview.png reviewed: growing/open/
dragged text panels, synthetic network only; long text is ellipsized.
No images committed and no real app/network names captured for evidence.

Logs: target/hover-details-{workspace,native,status,release}.log.
Remaining legacy comparisons and 20 recoveries were not rerun after STOP.
Full workspace did not complete. Physical dwell/drag/click behavior, live
network names/permissions and full-shell idle/leaks remain untested.

Narrow follow-up: preserve the stronger stretch while keeping the trailing
edge within the existing settle window (for example, make the leading edge
faster rather than extending the tail beyond 200 ms), then rerun all frozen
gates. Existing test remains unchanged. Product code is left reviewable in
the working tree; previous accepted status-icons binary remains separate.

## Owner-authorized narrow continuation - frozen before measurement

2026-11-21: preserve dock_sections.rs:118 unchanged. Leading <=100 ms,
trailing <=180 ms, full hover settle <=200 ms after final retarget. Stretch
uses velocity-difference amplification (gain and DIP cap) rather than a
longer tail. Adjacent peak >1.35x35 DIP and dt=0 reversal continuity remain.
All prior gates rerun, plus actual scene allocations at physical 1920x1080
and 3840x2160 at DPI 96/120/144. Report two swap-chain buffers plus label
textures and other scene-owned texture planes separately from driver overhead
and renderer-wide scratch. Budget is a proposal only, never a new pass gate.
Fresh release target: target/hover-details-final-build (new directory).
Synthetic review includes adjacent frames and app/status-aligned growth.
Feature freeze begins after this slice until owner verification is complete.

## Final tuning and memory accounting

Tuning constants are public at the top of crates/core/src/ui_motion.rs:
- HOVER_LEAD_SECONDS = 0.08 (80 ms; keep <=0.10).
- HOVER_TRAIL_SECONDS = 0.18 (180 ms; keep <=0.18).
- HOVER_STRETCH_GAIN = 1.6 (amplifies current edge-velocity separation).
- HOVER_STRETCH_CAP_DIP = 48 (maximum extra visible height beyond width).

The last two control peak amplitude, not duration. The displayed extension is
min(max(raw height - width, 0) * gain, cap * DPI scale), centred on current raw
edges. It is derived rather than restarted on retarget, so dt=0 reversal keeps
the displayed rectangle exactly. Horizontal ease remains 160 ms, fade 120 ms;
all hover components settle within 200 ms after a fixed final retarget.
Fixture peak adjacent height: 58.562553 DIP / 35 = 1.6732159, greater than 1.35.
No change to crates/core/tests/dock_sections.rs:118 or its timing/assertions.
The earlier 100/280-ms tuning is superseded by this owner-authorized repair.

Memory accounting uses the actual production FrameGeometry and attached GPU
FrameScene allocation counters on hidden synthetic windows. Resolutions below
are physical pixels; DPI is 96/120/144, with logical geometry scaled accordingly.
The application does not change monitor settings. Steady-state attached scene:
two BGRA8 swap-chain buffers plus one BGRA8 label texture for each strip.
D2D bitmaps/RTVs/SRVs alias these textures and do not add another plane. Thus
TOTAL = pixel_buffer_bytes + label_texture_bytes = three single-plane reserves.
The GPU path allocates no renderer raster-scratch bitmap in this measurement.
CPU fallback, transient export/staging textures, font/icon caches, DComposition
internal copies, row alignment, driver metadata and physical VRAM residency are
not included in these logical texture byte counts; they are not measured
process-wide GPU memory. Other monitors each have their own scene total.

| Physical size | DPI / scale | Both swap buffers (bytes) | Label textures (bytes) | TOTAL attached scene (bytes) | Both runtime panels detached TOTAL (bytes) |
| --- | --- | ---: | ---: | ---: | ---: |
| 1920x1080 | 96 / 100% | 3,694,464 | 1,847,232 | 5,541,696 | 6,603,024 |
| 1920x1080 | 120 / 125% | 4,566,240 | 2,283,120 | 6,849,360 | 8,509,080 |
| 1920x1080 | 144 / 150% | 5,406,912 | 2,703,456 | 8,110,368 | 10,490,208 |
| 3840x2160 | 96 / 100% | 7,573,824 | 3,786,912 | 11,360,736 | 12,422,064 |
| 3840x2160 | 120 / 125% | 9,421,920 | 4,710,960 | 14,132,880 | 15,792,600 |
| 3840x2160 | 144 / 150% | 11,230,272 | 5,615,136 | 16,845,408 | 19,225,248 |

The detached measurement includes the four attached strips plus two additional
free-section surfaces, each with two color buffers and a label texture, using
the existing motion_frame padding. It is a bounded fixture, not a claim about
arbitrarily large custom configured free sections.

Fixed reserve contributors: base border strips and their existing blend/AA
padding; __awl_power (180-DIP depth) reserves fallback power reach even when
closed/inline; __awl_hover (260-DIP depth) reserves detail reach even when
closed. The deeper section determines the shared left-strip width; their depths
are not summed. Home/category/Pinned/status icons paint into that strip and do
not each add another reserved section. Configured sections, if added, can raise
reserve on their corresponding edges. Default config/awl.toml has none.

The 640x480 history 378,528 -> 590,688 -> 708,192 bytes is PER SINGLE PLANE.
Corresponding full attached scene totals are 1,135,584 -> 1,772,064 -> 2,124,576
bytes. Hover adds 352,512 total bytes there, not just 117,504.

PROPOSED budget, not enforced: 24 MiB of persistent scene textures per monitor
for the current default Home configuration through 4K/150%, including both
runtime sections detached. Observed maximum is 18.33 MiB, leaving 5.67 MiB
headroom. For N equivalent monitors the proposed aggregate is N*24 MiB. Track
process-wide GPU/CPU/driver allocations separately before choosing a whole-app
budget. No surface-reserve optimization or architecture/design change made.

## Reproduction and owner handoff

Run native cases in separate processes: each owns its test window-class
registration. A combined helper run passed the detail and review cases, then
the memory helper could not start because the class was already registered.
The memory measurement was rerun successfully by itself; final individual
logs are authoritative. An initial review-helper compile preflight also caught
that DockIcon is not Clone; construction was corrected before acceptance
measurements. No frozen assertion, limit or metric was relaxed.

The memory/review helper output paths explicitly resolve from CARGO_MANIFEST_DIR
back to the repo target directory, independent of Cargo's per-crate cwd.

```powershell
cargo test --workspace --offline
cargo fmt --all -- --check
cargo test --offline -p awl --bin Awl-Rust-Dev native_detail_growth_drag_and_idle -- --ignored --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev hover_owner_review_exports -- --ignored --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev hover_scene_texture_totals -- --ignored --nocapture
cargo test --offline -p awl-platform --test dock_sections -- --ignored --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev power_visuals_use_shared_field_and_settle_without_rebuild_or_idle_work -- --ignored --nocapture
cargo test --offline -p awl-platform --test home_dock -- --ignored --nocapture
cargo test --offline -p awl-platform --lib native_status_snapshot_and_subscription_shutdown -- --ignored --nocapture
```

Fresh release built offline in the previously absent target/hover-details-final-build
directory. Final confirmation uses the same directory. Exit the prior Rust dev
shell, then run the reviewed build in normal PowerShell:

```powershell
.\target\hover-details-final-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/hover-final-owner.log
```

The consolidated owner pass is docs/OWNER_VERIFICATION.md. The idle trace script
now accepts optional -ExecutablePath and -ConfigPath, retaining its previous
defaults. This selects the reviewed binary/config without copying over an older
executable. PowerShell parser validation passed. No elevated trace or real power
action was executed here. Physical input, SSID permissions, taskbar pin fidelity,
D1 hosted/elevated cases and full-shell idle/leaks remain owner verification.

Feature freeze: no new features until the owner completes the verification pass
and authorizes subsequent scope. Memory budget is a proposal only.

Files changed in this narrow continuation (the preceding feature changes are
listed earlier in this report; the working tree also contains older work):

```text
apps/awl/src/main.rs
apps/awl/src/hover_review_tests.rs (new synthetic measurement/review helpers)
crates/core/src/ui_motion.rs
crates/core/tests/dock_circles.rs
tools/run-idle-trace.ps1
docs/HOVER_DETAILS_REPORT.md
docs/OWNER_VERIFICATION.md (new)
docs/PROGRESS.md
docs/DECISIONS.md
```

Git was used read-only; no add/commit/reset/checkout or repository sync occurred.
Suggested commit message: Finish hover details with bounded stretch and owner verification

## Final frozen-gate results — 2026-11-21

Owner-authorized narrow repair verified. Prior STOP remains historical; this
result supersedes it for the reviewed build. No existing assertion was changed.

| Gate | Final result | Evidence |
| --- | --- | --- |
| Offline workspace | 121 passed, 0 failed; 33 native/manual cases ignored by default; relevant cases run explicitly | target/hover-final-workspace.log |
| Format | PASS | cargo fmt --all -- --check |
| Adjacent peak/reversal/settle | 58.562553 DIP (1.6732159x), dt=0 continuous, <=200 ms tested timeline; original section settle assertion passes | dock_circles tests; target/hover-final-review.log |
| Detail growth/drag | Attached growth zero rebuilds/empty commits; detached movement stable free-surface IDs after first allocation | target/hover-final-detail.log |
| Marked detail 10-s idle | presents 225->225; commits 50->50 | target/hover-final-detail.log |
| Category/status motion and 10-s idle | 230 updates, stable surfaces, zero rebuilds/empty commits; presents 924->924; commits 231->231 | target/hover-final-category.log |
| Power/status motion and 10-s idle | 216 updates, stable surfaces, zero rebuilds/empty commits; presents 868->868; commits 217->217 | target/hover-final-power.log |
| Renderer recovery and 10-s idle | 20/20; presents 52->52; commits 13->13 | target/hover-final-recovery.log |
| Status worker | Native snapshot and subscription teardown PASS; no personal identifiers logged | target/hover-final-status.log |
| Memory matrix | Six production scene allocations measured, attached and both-runtime-detached; budget proposed only | target/hover-final-memory.log; target/hover-final-memory.csv |
| Synthetic review | Eight exports combined into one image; inspected app/status growth and four adjacent-hover frames, no personal content | target/hover-final-review.png |
| Legacy images | 8/8 byte-identical; no baseline changes; receipt includes exact release SHA-256 | target/hover-final-legacy.log; target/hover-final-legacy-eight/receipt.json |
| Fresh offline release | PASS, new target directory; final confirmation PASS | target/hover-final-release.log; target/hover-final-release-confirm.log |
| Idle trace helper | PowerShell syntax PASS; elevated trace NOT RUN | tools/run-idle-trace.ps1 |

The review shows generated placeholder app icons and fixture text only; it is
not a capture of a desktop, real app names or real SSIDs. Long text remains
ellipsized as previously documented. It does not certify live feel, permissions,
physical hover/capture or actual device/status transitions. Hardware refresh
latency is not inferred from the synthetic motion timeline.

No further features started. Owner verification and D1 live/elevated/hosted,
full-shell idle/leak acceptance remain open under the feature freeze.

## Owner-authorized text refinement — frozen before measurement (2026-11-21)

Scope: vertically center hover-detail text, fit visible section width to measured
text plus existing 10-DIP left/right padding beyond the rail, and strip only a
terminal .exe (case-insensitive) from app labels. Use DirectWrite 14-DIP Segoe UI
measurement, single-line text; pixel-fit ellipsis for text exceeding the existing
260-DIP reserve. Preserve fixed reserve, dwell, drag, timing and feature freeze.
Gates: suffix edge cases, production text-fit width checks and synthetic app/status
preview; unchanged workspace/format, native detail stable surfaces/zero idle,
20 recoveries, 8 legacy byte comparisons and offline release in new
 target/hover-text-build. No dependencies/features/architecture or thresholds changed.

### Text refinement implementation and handoff

Detail labels now carry an explicit detail-style bit through the shared CPU and
shader label data. Only detail text uses DirectWrite paragraph CENTER and
NO_WRAP; other section label alignment/wrapping is reset to its prior defaults
on each draw, including when a cached format is shared. CPU and GPU paths use
the same style and bounds.

Renderer::fit_detail_text measures 14-DIP Segoe UI with DirectWrite text metrics,
including trailing whitespace and rounded-up DIP width. It strips controls and
adds a pixel-measured ellipsis if needed. Detail::fit caches by source text;
visible attached depth is rail + 10 + measured text width + 10, animated by the
existing growth value. Nominal section depth stays 260 DIP for the existing
fixed surface reserve. B4 detached pose excludes the rail portion and retains
10-DIP text padding on both sides. Live detached status text changes update the
body width. No character-count approximation is used in the live fit path.

RunningDock::name removes only a final .exe (case-insensitive) after obtaining
the Shell display name/fallback. Paths, executable identity and launch arguments
are unchanged. Tests include .exe/.EXE, an embedded .exe substring, an ordinary
name and an empty-result fallback.

Synthetic preview: target/hover-text-preview.png, reviewed generated app icons
and fixture text only. App and status detail labels are single-line, vertically
centred and fitted to measured text with padding. No personal names or network
identifiers were captured.

An initial compile preflight caught an app-layer error type import; corrected
to the existing awl_platform::NativeError alias without adding a dependency.
No acceptance assertion or threshold was changed.

Release: target/hover-text-build/release/Awl-Rust-Dev.exe (fresh offline target,
with final source confirmation). Close the previous Rust instance and run:

```powershell
.\target\hover-text-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/hover-text-owner.log
```

OWNER_VERIFICATION.md now selects this build for both the normal run and the
owner's elevated idle trace. Physical hover/drag/real app labels, Settings and
full-shell idle/leak verification remain owner-run. Feature freeze continues;
this owner-authorized refinement does not open new feature scope.

Changed files in this refinement: apps/awl/src/{dock,hover_detail,main,
hover_review_tests}.rs, crates/core/src/lib.rs, crates/render/src/{home,lib}.rs,
docs/{HOVER_DETAILS_REPORT,OWNER_VERIFICATION,PROGRESS,DECISIONS}.md.
No dependencies, Windows settings or fixed reserve changes; no Git writes.
Suggested commit: Fit and vertically center hover details and clean app names

Text refinement final checks: 122 workspace tests passed, 33 native/manual
cases ignored by default; the relevant native cases were run explicitly.
Format passed. Native detail glyph-fit/ellipsis checks, attached growth zero
rebuilds/empty commits, detached movement stable IDs and marked 10-second idle
225/50 -> 225/50 passed. Renderer recovery passed 20/20 with Home idle
52/13 -> 52/13. Synthetic review passed and preview inspected. Eight legacy
exports are byte-identical; fresh offline release and final source confirmation
passed. Logs: target/hover-text-{workspace,detail,review,recovery,legacy,release,
release-confirm}.log. Receipt: target/hover-text-legacy-eight/receipt.json.
Physical/live owner checks remain open; stopped at this authorized refinement.

Owner delay refinement frozen before measurement (2026-11-21): change detail dwell only from 500 to 200 ms; test no activation before 200 ms, activation at 200 ms, once/cancel/retarget, native detail growth/drag/marked idle, format and offline release. Owner checklist follows 0.2 seconds. Existing growth/hover/hold timings and feature freeze remain.

### Detail dwell reduced to 200 ms — 2026-11-21

Owner authorizes only the detail-panel hover delay change. DWELL_SECONDS in
apps/awl/src/hover_detail.rs is now 0.2; the existing one-shot native timer uses
the resulting deadline. Boundary checks assert no opening at 199.9 ms and
opening at 200 ms, with once/cancel/revision/retarget coverage. Synthetic native
and review fixtures use the new boundary too. Growth (180 ms), travelling hover
and three-second action holds retain their existing timing.

Three targeted detail tests and formatting pass. Native detail growth/drag,
text-fit and marked 10-second idle pass: presents 225->225, commits 50->50,
stable detached IDs and zero attached rebuilds/empty commits. Full workspace,
legacy comparisons and the 20-recovery fixture were not repeated for this
dwell-only change; their previous results are recorded above.

Owner checklist timing and run/trace paths now select the hover-delay build.
Evidence: target/hover-delay-tests.log and target/hover-delay-native.log.
Feature freeze continues after this authorized refinement; physical feel remains
owner acceptance. No dependency, settings, architecture or Git changes.
Offline release passed in target/hover-delay-build. Run after closing the prior
Rust dev instance:

```powershell
.\target\hover-delay-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/hover-delay-owner.log
```

Release evidence: target/hover-delay-release.log. Stopped at the delay refinement.
