# Dock icon, divider and hover refinement

Frozen gates before measurement (2026-11-21): synthetic shortcut icons must
resolve to their app artwork rather than generic placeholders; expanded tabs
have a subtle header/content divider. Hover may stretch vertically in transit
(owner request supersedes travel-circle requirement), stays rounded and
settles to the existing circle. Active highlights and settled headers stay
circular. Preserve sizes, compact fit, colors, power, field and surface lifetime.
Run workspace, synthetic native icon check, native category/power motion and
marked idle, legacy eight-image comparison, formatting and fresh release.
No real power actions, personal content, Git, dependencies or feature changes.

## Results

Pinned boxes match the generic fallback artwork. Direct shortcut extraction
now falls back to loading its ShellLink: use explicit AUMID artwork when
available, then executable-target artwork. The original shortcut remains the
launch target, preserving arguments. This reuses the existing GetPath ABI
adapter without enabling another Windows feature. Broken targets still use
the generic fallback; owner-specific pins need live verification.

Expanded tabs draw a short subtle horizontal divider in their existing
header/content gap, fading with selection. Hover leading/trailing vertical
edges ease over 140/200 ms respectively, stretching in either direction and
settling exactly. Header/active circles, icon sizes and layout remain intact.
The travel-circle test was updated for the owner's explicit stretch request;
the compact-fit/no-overlap assertions were not changed.

114 workspace tests passed. Synthetic argument-bearing shortcut artwork
passed at 16/32/48/64 pixels, with non-placeholder premultiplied output and no
launch. Native category motion: 230 updates, zero rebuilds/empty commits;
marked 10-second idle presents/commits 924/231 to 924/231. Native power:
216 updates, zero rebuilds/empty commits; idle 868/217 to 868/217.
Eight legacy image outputs are byte-identical. Formatting and fresh offline
release build passed. Logs are target/dock-polish-*.log and the image receipt
is target/dock-polish-legacy-eight/receipt.json. No full live-shell/physical
acceptance, owner-specific pin artwork or real power action is claimed.

After quitting the prior Rust dev instance, run from the repository:

```powershell
.\target\dock-polish-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/dock-polish-owner.log
```

Files changed: crates/platform/src/dock.rs,
crates/platform/src/taskbar_pins.rs, crates/render/src/home.rs,
crates/core/src/ui_motion.rs, crates/core/tests/dock_circles.rs,
docs/DOCK_POLISH_REPORT.md, docs/PROGRESS.md, docs/DECISIONS.md.
Suggested commit: Fix pinned artwork and refine dock divider and hover motion.
No Git commands were run.
