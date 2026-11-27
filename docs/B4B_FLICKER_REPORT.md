# B4b flicker correction

Current status: rendering correction built and scoped native tests passed. Owner re-recording pending.

## Frozen checks

Position-only updates keep their swap chains and use visual offsets. Blob
surface dimensions stay fixed across the opening and border crossings.
Changed surface sets prepare content before one root-swap commit. Ordinary
updates perform no scene release or composition wait. Tests check stable
surface identities and one populated commit on a size change.

The live harness must report at least 200 scripted updates, total_us
distribution, position-only rebuild count, and content availability.
Report idle counters, the existing eight image comparisons, and twenty
device-loss trials with the actual scope and any runtime blocker.

## Owner evidence and state

The owner confirms live overlay flicker during physical dragging, including
118 of 325 recorded frames without visible overlay. Physical dragging,
capture across the desktop and detached display were observed working.

B4b release retains the free pose even when it visually merges with the
border. It is logically detached and ignores window push-back. Capture loss
and Escape return it home. B4c will decide attachment on ordinary release,
including the rule for touching the border away from home, after owner approval.

## Rendering changes

A free operand has a fixed composition allocation based on its size, blend
radius and contour guard. Its allocation moves by visual offset. Surface
ownership masks overlapping allocations so the same field pixel is composed
once. The shared distance-field equations and attached geometry are retained.

Position updates reuse existing swap chains. A changed size or surface count
prepares a populated replacement root using the existing target, commits
the replacement once, then drops old content. The main position-update path
no longer calls release_scene. The blocking scene-release path is retained
for device recovery and shutdown. Added counters record rebuilds, populated
swaps and empty-root commits. Those counters audit composition structure.
Visible missing screen frames require the owner's recording observation.

## Earlier verification stop - 2026-11-21 (resolved below)

The all-target compile check passed for the initial rendering changes.
The native integration test compiled with the counters and then failed:

    thread 'position_only_reuses_surfaces_and_size_swap_is_populated' panicked
    at crates/platform/tests/b4_scene_lifecycle.rs:40:14:
    called Result::unwrap() on an Err value: "unclosed/branching contour"

The error arises in FrameGeometry::from_field_cached during the scripted
drag fixture. The run produced no timing summary, surface-reuse verdict,
size-swap verdict or idle snapshots. The error was retained in
target/b4-scene-lifecycle.log. The existing AGENTS.md rule requires stopping
on a failed gate, so no contour repair or further measurement followed.

| Requested evidence on this revision | Status |
| --- | --- |
| 240 scripted live update timing distribution | Blocked by contour extraction |
| Zero position-only rebuilds | Test added, verdict blocked |
| Size change uses one populated commit | Test added, verdict blocked |
| Frames with no visible overlay content | Unmeasured |
| Eight byte-identical attached comparisons | Unmeasured on this revision |
| Zero idle present/commit deltas | Unmeasured on this revision |
| Twenty device-loss recoveries | Unmeasured on this revision |

At that earlier stop the release executable was the previous B4b build.
The current correction and rebuilt executable are documented below.

## B4c state rule

After the owner's approval, the intended B4c rule is to ease a release within
snap_back_distance back to configured home and then clear its free pose.
A release farther from home retains its free pose, including a blob touching
or visually merging with another part of the border. Visual contact alone
will not make that distant blob eligible for window push-back.

## Files changed

- apps/awl/src/main.rs
- crates/core/src/lib.rs
- crates/render/src/lib.rs
- crates/platform/tests/b4_scene_lifecycle.rs (added)
- crates/core/tests/b4_free_geometry.rs
- docs/B4B_FLICKER_REPORT.md (added)
- docs/PROGRESS.md
- docs/DECISIONS.md

Suggested commit: Fix B4b drag flicker with persistent composition surfaces.

## Verified correction - 2026-11-21

The owner renewed the instruction to find and fix the visible flicker.
Position changes had called release_scene, removing the entire visual root
and committing empty content before replacement. Ordinary movement now
reuses swap chains and changes visual offsets. A size or surface-count
change draws a new populated root before committing it to the same target.
The old scene is released after the commit. The only blocking
WaitForCommitCompletion call remains in the device-recovery/shutdown release
method. The main movement path calls it only from device recovery.

The contour blocker was a separate label-clip defect. A free label crossing
the viewport edge was cropped without closing its contour on that boundary.
Free label contours now use that boundary in their clipping function.
A regression covers all four monitor edges.

### Release native fixture results

These measurements use a 640 x 480 dedicated composition fixture at 96 DPI,
with 240 changing section poses. The total_us samples include cached contour
extraction, synchronous GDI input-region construction/installation and the
production Renderer::update_scene call. They do not establish full-shell
input or WinEvent performance.

| Measurement | Result |
| --- | --- |
| Scripted updates | 240 |
| total_us median | 66,830 |
| total_us p99 | 99,995 |
| total_us maximum | 101,037 |
| Position-only rebuilds | 0, all swap-chain identities retained |
| Empty-root commits | 0 |
| Size change | 1 rebuild, 1 populated swap, 1 commit |
| Idle before | 1,210 presents, 242 commits |
| Idle after 10 seconds | 1,210 presents, 242 commits |
| Consecutive device losses | 20 of 20 recovered with CPU fallback and GPU return |

The recovery fixture changes field geometry on every trial. It covers the
renderer lifetime path. Both native tests are serialized because injected
device loss and Win32 class registration are shared within a test process.
The release run is retained in target/b4-scene-lifecycle-release.log.

Empty-root commits are a structural counter. The number of visibly absent
screen frames on the corrected executable awaits the owner's re-recording.

### Image parity and runtime scope

All eight fresh CPU BGRA exports were byte-identical to the retained
docs/evidence/b3/visual/matrix images. The receipt and exact binary hash are
in target/b4-flicker-attached/receipt.json. The existing comparator and
thresholds were retained. This check compared the fresh bytes directly to
the retained images.

The full-shell diagnostic still exits with:
FAILED startup call=QuitHotkey::new() error=Access is denied. (0x80070005)

Accordingly, the fixture idle measurement above is scoped to the renderer
fixture. Full-shell idle and the owner's visible flicker verdict remain
pending in a normal desktop session.

The corrected executable is target/release/Awl-Rust-Dev.exe. Run from the
repository root in normal PowerShell:

```powershell
.\target\release\Awl-Rust-Dev.exe --config config/b3-sections.toml --log target/b4b-owner.log
```

B4b release still retains a logically detached pose at border contact.
B4c remains unstarted pending owner confirmation.