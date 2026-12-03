> STOPPED — owner result 2026-11-27: center sharp, border flat dark tint with no
> visible blur, no artifacts, closes correctly. Visible-blur gate FAILED.
> Inactive-window fallback is likely but UNCONFIRMED. Keep this prototype test-only,
> its Cargo features/windows-core dev-only, and do not revive it or use accent hacks.
# Geometry-clipped background blur proposal

2026-11-27. Proposed next step: a bounded native prototype before product integration.

Keep one overlay HWND per monitor and the existing DirectComposition foreground.
Prototype a Windows.UI.Composition host-backdrop visual in the HWND's unused
non-topmost composition target, below the current topmost target. Native Win32
composition supports two targets per HWND, one at each layer; interoperability
between these two API families still needs a dedicated test.

Clip the backdrop visual to the existing exact BorderField/FrameGeometry contour,
including the transparent center, section curves, opaque-window exclusions and
monitor edges. Never use the conservative input/drag region as the blur mask.
Use native geometric clips backed by the current Direct2D contour, with separate
bounded strip visuals. Keep system backdrop type DWMSBT_NONE. Host-backdrop access
is enabled only for this compositor brush; it must not add a full-window material.
The existing border tint remains 90% opaque over the blurred background. Keep the
current smaller controls. No desktop screenshots, readback, files or capture API.

Changes required after approval:
- Enable Windows.UI.Composition/Desktop, Windows.Graphics and related Win32
  interop/dispatcher queue API features on the existing windows 0.62.2 crate.
  No new package or UI framework.
- Renderer owns the native compositor, dispatcher-queue lifetime and lower target.
- Exact contour updates, visibility, detach/reattach, auto-hide and recovery update
  or remove the blur visuals with the foreground geometry.
- Recovery drops old targets before creating replacements; application teardown
  removes both trees. CPU fallback uses 90% tint if the backdrop is unavailable.

Acceptance before enabling in the owner build:
1. Dedicated synthetic HWND: both composition targets coexist; no second HWND.
2. Background pattern remains sharp in the center and visibly blurred only in
   the border/section contour. No white center, gaps or rectangular spill during
   grow/drag/retract. No personal content in evidence.
3. Center click-through and input region unchanged; native system backdrop stays
   DWMSBT_NONE, including after recovery and suppressed-transparency policy.
4. Static scene adds zero app presents/commits at idle; compositor handles live
   background updates. Report extra scene memory and resource lifetimes.
5. Workspace/format, native recoveries/teardown and a fresh offline release.
6. Owner desktop verification remains necessary for final visible effect.

Stop at prototype failure; do not replace the working 90% tint with a full-window
DWM material or undocumented accent-policy hack.

Proposed files: crates/render/{Cargo.toml,src/lib.rs,src/backdrop.rs}; bounded
native fixture under crates/platform/tests; apps/awl/src/main.rs lifecycle wiring;
docs/OWNER_VERIFICATION.md, PROGRESS.md, DECISIONS.md. Exact extent depends on the
prototype. This adds a compositor layer and requires architecture approval under
AGENTS.md before implementation.

References:
https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositiondevice-createtargetforhwnd
https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush

## Approved prototype result — 2026-11-27
Owner approved the prototype. The native hidden-window test passed:
- Existing topmost DirectComposition target and lower Windows.UI.Composition
  target coexist on one overlay HWND.
- The native D2D contour excludes the center and includes the border.
- Host backdrop brush and exact geometric clip creation succeed.
- DWMSBT_NONE remains active; no full-window system material is enabled.

This establishes API/geometry feasibility only. It does not prove that Windows
actually renders visible blur, that clips stay correct through animation, or that
production idle/memory/recovery gates pass. Prototype code is cfg(test) only and
is NOT enabled in the owner shell. Windows API features are dev-only. The COM
implementation macro uses a direct dev reference to windows-core 0.62.2, already
present in Cargo.lock through windows 0.62.2; no new package version was fetched.

For a visual feasibility check from Command Prompt in the repository:
```bat
set "AWL_BLUR_PROTOTYPE_VISIBLE=1"
cargo test --offline -p awl-render masked_backdrop_targets_and_exact_contour_prototype -- --ignored --nocapture
set "AWL_BLUR_PROTOTYPE_VISIBLE="
```
A 640x480 generated checker fixture appears at (80,80) for 12 seconds and closes.
The center should remain a sharp checker; only the border should look blurred
under its dark tint. This creates one blur-overlay HWND plus a dedicated checker
background HWND for testing only; the shell still has one overlay per monitor.
No desktop screenshots or files of personal content are captured. The visible
branch needs owner verification; automated validation used hidden windows.
Record whether the center stays sharp/visible, border actually blurs, and the
fixture closes. Do not integrate into the shell until visual and lifecycle gates
in this proposal pass. Hidden receipt: target/masked-blur-prototype.log.

