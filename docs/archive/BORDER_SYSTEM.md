> SUPERSEDED AND UNVERIFIED — archived at owner direction. This document describes an unverified competing design, not the accepted 1a source or approved B-series implementation. Claims below are preserved as historical input only.

# Procedural border system

Status: active design and implementation baseline, 2026-10-12.

This document replaces the prior shell-frame plan for the new Rust restart.
Older architecture and evidence files remain historical records only; they do
not describe the executable now built from this workspace.

## Model

Each monitor receives one non-activating, transparent Win32 overlay and one
DirectComposition visual tree. `awl-core` describes the monitor in physical
pixels as a closed clockwise perimeter:

1. A border span has a start percentage, end percentage and depth. A `0 → 100`
   span creates the full desktop frame.
2. A span that crosses a corner is split into edge pieces. Its exposed endpoints
   taper with a square-root fillet, becoming flush with the monitor edge.
3. The central desktop hole uses rounded inner corners. The full frame remains
   visible while no regular app is maximized.
4. A section has another perimeter span and a depth. Its home rectangle grows
   inward from its anchor. Its short rounded neck and panel share the same
   material, creating one visually continuous surface.

All rendered contours, input regions and hit tests are derived from the same
`FrameGeometry` snapshot. There is no separately authored click map.

## Interaction

Dragging an attached section follows the pointer at 60% until the pointer
exceeds the configured detach distance. It then becomes a free panel. Releasing
one within the snap radius of its home anchor attaches it again. An attached
section retains its neck while it is moved; a detached section does not.

The native overlay region is the outer monitor rectangle minus the rounded
desktop hole and any maximized-window carve, plus all live panel regions. This
lets ordinary desktop input travel through the centre while the border and
sections remain interactive.

## Maximized windows

Win32 event hooks observe location and minimize changes without an idle timer.
Only maximized, visible top-level windows that intersect a monitor contribute a
local carve. The border is cleared in that path. Attached sections that would
overlap the carve are pushed along their inward normal; detached sections retain
their explicit position. Notifications are coalesced per overlay so a resize
does not create a redraw feedback loop.

## Native rendering

`awl-render` creates a BGRA D3D11 device, a Direct2D device context, DirectWrite
formatting, and a premultiplied flip-sequential composition swap chain per
monitor. The renderer clears the back buffer, draws the procedural frame,
clears window carve clips, and finally draws section bridges, rounded panels and
labels. It presents only on startup, pointer interaction, paint or a coalesced
window event; it has no idle render loop.

## Current defaults

The first live composition is a full perimeter with a 34px top-bar edge and
22px side/bottom edges, rounded 28px inner corners, and three draggable
sections: Dashboard, Launcher and Media. These are
intentional test surfaces for validating attachment, detachment, snap and
maximized-window avoidance before product content is put inside them.

## Verification boundary

`cargo test --workspace` covers perimeter splitting, the desktop hole,
detachment/snap state and maximized-window panel displacement. `cargo clippy
--workspace --all-targets -- -D warnings` checks the whole native workspace.
Runtime visual/input validation is still required on each target monitor setup;
prior screenshots in `docs/evidence/phase1a` do not validate this new design.
