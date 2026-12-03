# Taskbar pins and animated power controls

Frozen before measurement (2026-11-21): add Pinned as a filtered section,
populated read-only from the user's taskbar shortcuts, without adding/removing
Windows pins. Preserve shortcut launch arguments through Shell execution;
focus an existing matching window where an identity is available. Home and
other categories remain running-app views. Changes are notification-driven.
Taskbar pin folder coverage and ordering must be reported honestly; no claim
of a universal Windows 11 pin enumeration API.

Power toggles three vector action icons (Sleep, Shutdown, Restart), sliding
out from behind the power button and reversing on close. The dock eases up
when needed. If the reserved top space cannot absorb the required movement,
use a bottom-left shared-field section with the existing B4 dragging and
capture/return behavior. Power action requests require physical press/release;
automated tests NEVER invoke a real power action.

Gates: pin identity/filter/launch routing tests; inline/push/fallback layout,
toggle/reversal/action-hit and drag-state tests; workspace checks; native
synthetic painting/motion/input, populated swaps and marked quiet counters;
20 existing renderer recovery trials; eight legacy raw images byte-identical;
format and offline release build. Physical input, actual Windows pins and
real power actions remain owner checks. One rendered HWND per monitor, no
polling, new crates/features, registry/work-area/display changes, or Git.

## Pinned

The final section is Pinned (pin glyph). It contains shortcuts discovered in
`%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar`.
It can contain closed apps; Home and the other categories remain running-app
views. The existing 128-entry budget is shared between pins and running
entries. Entries are sorted by shortcut path; this does not mirror taskbar
reordering. Empty Pinned hides like an empty category.

A separate bounded worker reads shortcut metadata and waits on native
filesystem notifications, publishing only the latest snapshot. It never
changes taskbar files, settings or registry. Pin display names/paths are
not written to logs. The current executable/package/window identity code
matches an existing window when possible; otherwise Shell opens the original
shortcut, preserving its arguments and working directory. Without an explicit
app identity, argument-specific shortcuts launch rather than selecting an
arbitrary window of the same executable.

This is a shortcut-folder import, not certified universal Windows 11 pin
enumeration. Modern, policy or special pins missing from that folder can be
missing here. Owner comparison with the real taskbar remains required.
If the source parent directory is absent, startup produces an empty snapshot;
it does not poll for directory creation. Restart after creating that source.

## Power interaction

The red footer button toggles three vector controls: Sleep (moon), Shut down
(red power), Restart (circular arrow). They slide from the button's covered
origin into the three positions above it over 200 ms and reverse on close.
The moving hover highlight also works on them. Actions become clickable
after the opening transition; real hardware press/release is required.

If the dock overlaps the required space, it eases upward as a unit, using up
to the 56 DIP available above the normal dock. If that cannot fit, power uses
a 180-DIP-deep left section, spanning height-82 through height-8, with the
three buttons beside the footer button. This is shared field geometry,
not a second window. Drag its blank background above/beside the buttons
after opening settles. Controls retain their click targets; the background
uses existing B4 capture, dead zone, release, Escape/capture-loss and return.
When detached, it stays in panel mode even if the app list shrinks.

Clicking the footer button to close a detached panel first eases it home,
then retracts the controls. Closing clears its temporary free pose. Restart
starts with the power menu closed. No config persistence was introduced.
The section is runtime-only and reserves the last of the existing 32 slots,
so Home mode allows up to 31 configured geometric sections.

Power opening reveals the left control lane even over a covering window;
the runtime power section is driven by menu animation rather than window
push-back, keeping actions accessible. Existing non-power B4 sections retain
their behavior. Once closed, normal covered-edge auto-hide resumes.

## Evidence

- 111 workspace tests passed (`target/pinned-power-workspace.log`), including
  pin filtering/global slots, inline/push/fallback, reverse/close, action hits
  and B4 fallback pose/return. Final app tests also passed.
- Native synthetic shortcut parsing passed: ordinary target identity and
  argument-specific shortcut handling; no launch or real pin writes
  (`target/pinned-power-shortcuts.log`).
- Native power fixture: 216 updates, zero surface rebuilds and zero
  empty-content commits. Marked 10-second idle: presents 868->868,
  commits 217->217 (`target/pinned-power-native.log`).
- Native category/Pinned fixture: 230 updates, zero rebuilds/empty-content
  commits; marked idle presents 924->924, commits 231->231
  (`target/pinned-power-categories.log`).
- Existing renderer recovery passed 20/20, with native idle presents
  52->52 and commits 13->13 (`target/pinned-power-recovery.log`). This is
  not a whole-shell leak test of the new shortcut worker.
- All eight legacy raw images are byte-identical
  (`target/pinned-power-legacy-eight/receipt.json`). Format and offline
  release build passed (`target/pinned-power-build.log`).
- Synthetic `target/pinned-power-fixtures/review.png` was privacy-reviewed:
  inline, pushed and fallback power states, with no personal content.

The fixed fallback envelope increases reserved strip area even while closed.
At 640x480/96 DPI, one BGRA plane grows from 378,528 to 590,688 bytes
(+212,160). This is per plane, not total GPU allocation. Its rectangles are:

| x | y | width | height | BGRA bytes |
|---|---|---|---|---|
|0|0|640|36|92,160|
|0|444|640|36|92,160|
|0|36|213|408|347,616|
|604|36|36|408|58,752|

The reserve avoids strip rebuilding during opening/closing; detached motion
continues to use B4 fixed-size free surfaces and populated swaps. GPU
swap-chain/label resources multiply plane storage; no full-shell VRAM or
long-idle certification is claimed.

## Owner run

Close the previous Rust shell with Ctrl+Alt+Shift+Q, then run from the repo:

```powershell
.\target\pinned-power-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/pinned-power-owner.log
```

Compare Pinned with your actual taskbar; test launching a closed app and
focusing/minimizing/restoring an existing one. Check pin/unpin updates and
report missing pins (folder coverage and order remain open).

Toggle the footer button repeatedly; check sliding, reversing and dock push.
Expand a sufficiently long section so there is no room above the button to
test fallback. Drag the fallback's blank background across the desktop,
release, drag again, cancel, and close it while detached. Physical behavior
and live idle remain owner checks. The action icons execute real system
power requests; automated verification did not select them. D1 packaged/live,
whole-shell leaks and the owner long idle trace remain open.

## Files changed

- `apps/awl/src/main.rs`
- `apps/awl/src/dock.rs`
- `apps/awl/src/shell_geometry.rs`
- `apps/awl/src/power_section.rs`
- `apps/awl/src/pinned_power_tests.rs`
- `crates/core/src/home_dock.rs`
- `crates/core/src/ui_motion.rs`
- `crates/core/src/drag.rs`
- `crates/core/tests/pinned_power.rs`
- `crates/platform/src/lib.rs`
- `crates/platform/src/dock.rs`
- `crates/platform/src/dock_property.rs`
- `crates/platform/src/taskbar_pins.rs`
- `crates/platform/tests/taskbar_pins.rs`
- `crates/platform/tests/dock_sections.rs`
- `crates/render/src/home.rs`
- `docs/PROGRESS.md`
- `docs/DECISIONS.md`
- `docs/PINNED_POWER_REPORT.md`

Git was not run. Suggested commit:
`Import taskbar pins and add animated power controls with draggable fallback`.
