# Legacy blur mismatch investigation — stage 1

2026-11-27. Scope: only the authorized legacy investigation. No wallpaper-source,
window-fade, dominant-color, live-capture or stronger-blur amendments started.

## Cause

The previous comparison invocation omitted `--window-fixture` for the frozen
pushed case. Its existing fixture is:

```json
[{"creation_id":1,"x0":200,"y0":460,"x1":660,"y1":520}]
```

Path: docs/evidence/b3/visual/matrix/bottom-pushed-120/windows.json.
Omitting this argument skips the exporter's window bite and straight-edge guard.
The comparison therefore used different geometry inputs than the frozen export.
No earlier owner-approved rendering slice is implicated. No blur-disabled runtime
code change or baseline update is needed to reproduce the correct image.

## Image diff: original mismatched invocation

1200x675 BGRA, 120% DPI. Region coordinates below are physical pixels, inclusive.

| Measure | Value |
| --- | --- |
| Changed pixels | 11,364 / 810,000 (1.403%) |
| Changed bytes | 45,454 / 3,240,000 |
| Bounding box | (221,639) through (857,664), 637x26 |
| Region | Bottom section only; zero changes in top, left, right or middle partitions |
| Maximum B/G/R/A byte differences | 45 / 37 / 24 / 255 |
| Sum of absolute byte differences | 3,935,809 |

Image: target/legacy-investigation/diff-bottom-pushed-120.png.
Diagnostics: target/legacy-investigation/diff.json. Heat visualization amplifies
channel differences (red x8, green x2); it is diagnostic, not an acceptance image.
It contains only the frozen synthetic section fixture and was privacy-reviewed.
Threshold is still exact byte identity, with no tolerance.

## Controlled reproduction

| Executable / inputs | CPU SHA-256 for bottom-pushed-120 |
| --- | --- |
| Frozen baseline | 5465F144C4CC8610EA5D1F01C0CBAE4B9AC8344CD6C803DF143CB8E6D4DA4BDF |
| Retained pre-blur executable, fixture omitted | 206DEE49B70FBB9C98A1CABBE823811F89CD16BDCE2A060B214078C0D53EFF51 |
| Blur compiled but disabled, fixture omitted | 206DEE49B70FBB9C98A1CABBE823811F89CD16BDCE2A060B214078C0D53EFF51 |
| Retained pre-blur executable, fixture included | 5465F144C4CC8610EA5D1F01C0CBAE4B9AC8344CD6C803DF143CB8E6D4DA4BDF |
| Blur compiled but disabled, fixture included | 5465F144C4CC8610EA5D1F01C0CBAE4B9AC8344CD6C803DF143CB8E6D4DA4BDF |

Pre-blur control: target/narrow-left-build/release/Awl-Rust-Dev.exe, SHA-256
960549AEF37644BB41994A4721F0A8414472D84DB1A0FDC902BBF678D71B42DA.
Its startup configuration does not contain the wallpaper_blur feature.
The retained hover-details-final, clock-repair, background-apps and wallpaper-
reveal-smooth executables also reproduce the exact omitted-input result. This
isolates the command-input mistake rather than inferring a source-slice regression
from the age of the baseline. No historical Git checkout or baseline edits.

Original prototype executable (compiled blur, feature disabled by frozen configs):
target/wallpaper-still-blur-build/release/Awl-Rust-Dev.exe, SHA-256
ECE9452CEC80AFBBB930644FB8A0B437061711104EF197544127983BC448E60A.
An attempted rebuild there encountered a Windows executable lock. A separate
fresh source build is used for final confirmation:
target/legacy-disabled-investigation-build/release/Awl-Rust-Dev.exe.

Build command:
```bat
cargo build --offline --release --target-dir target/legacy-disabled-investigation-build
```

## Runner correction and comparison references

Added tools/run-wallpaper-blur-legacy.ps1. It passes each case's existing windows
fixture when present, requires it for every pushed case, records input hashes,
and leaves baseline/config/fixture files untouched. Byte equality is mandatory.

CPU reference: the eight existing target/hover-final-legacy-eight BGRA files.
GPU reference: outputs from the retained pre-blur executable using exactly the
same frozen configs, dimensions, DPI and window fixtures. The provided frozen
legacy directory contains CPU exports, so GPU-to-CPU raster differences are not
misreported as a GPU regression. The script also compares pre-blur CPU outputs
to the frozen CPU images for all eight cases.

The first corrected run against the original prototype binary passed CPU 8/8,
GPU 8/8, and pre-blur CPU controls 8/8. Final fresh-build results and receipt are
appended below when complete.

Re-run from Command Prompt:
```bat
powershell -NoProfile -ExecutionPolicy Bypass -File tools\run-wallpaper-blur-legacy.ps1 -Output target/legacy-investigation/fresh-eight
```

Evidence: target/legacy-investigation/{diff.json,provenance.json,
binary-comparisons.jsonl,all-sixteen.log,fresh-disabled-build.log}; final results
in target/legacy-investigation/fresh-eight/receipt.json.

## Next authorized stage (not started)

After this investigation report: Wallpaper Engine-first source using the existing
integration, then IDesktopWallpaper, then tint; report project path/type/preview
availability and fit mapping; window-distance fade to tint with maximized and
fullscreen tint-only; dominant-colors mode using very large blur and boosted
saturation; stronger ordinary blur; research-only live-capture requirements;
synthetic previews for both modes at 90/70/50/30% tint. Keep all existing gates.
Host-backdrop approach remains stopped; no accent-policy hacks. Ask before any
additional Windows crate feature is enabled.

## Changed files in this investigation

- tools/run-wallpaper-blur-legacy.ps1
- docs/LEGACY_BLUR_INVESTIGATION.md
- docs/DECISIONS.md
- docs/PROGRESS.md
- docs/WALLPAPER_BLUR_PROTOTYPE.md
- docs/OWNER_VERIFICATION.md

No production Rust, config, Cargo dependency/feature or baseline changes.
Git read-only: no Git writes.
Suggested commit: test: restore frozen window fixtures in legacy export comparisons.

## Final result — investigation complete

Fresh offline build succeeded (3m43s). Executable SHA-256:
272104CA220B5AB3AE29E6E18BACA988D88094B7D441CE029839A8D14267C05B.
Blur code is compiled; every frozen config disables it. The fresh executable and
retained pre-blur control were compared using every case's complete existing
config/windows inputs.

| Case | Current CPU vs frozen CPU | Current GPU vs pre-blur GPU | Pre-blur CPU vs frozen CPU |
| --- | --- | --- | --- |
| top-attached-96 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| top-pushed-120 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| right-attached-96 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| right-pushed-120 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| bottom-attached-96 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| bottom-pushed-120 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| left-attached-96 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |
| left-pushed-120 | BYTE IDENTICAL | BYTE IDENTICAL | BYTE IDENTICAL |

Final: CPU 8/8; GPU 8/8; additional pre-blur CPU control 8/8. No baseline changes
or relaxed thresholds. Runner also refuses an output directory inside/equal to
the baseline directory; that rejection was tested and the baseline receipt hash
remained unchanged.

Fresh receipt: target/legacy-investigation/fresh-eight/receipt.json.
Fresh comparison log: target/legacy-investigation/fresh-sixteen.log.
Build/provenance: target/legacy-investigation/{fresh-disabled-build.log,
fresh-provenance.json}. The previous mismatch is explained by incomplete test
inputs; no production fix is required. No additional rendering changes were made.

STOP after investigation as requested. The source-priority, window-distance fade,
dominant-colors, stronger blur and research-note amendments remain authorized for
the next stage, but are NOT implemented by this investigation. This result closes
the legacy-comparison issue only, not those pending amendments.
