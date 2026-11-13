# B3-GPU Round 3 pre-measurement audit

Date: 2026-11-14. Compared committed range `b6feeaf..2d245e9` before trusting prior claims.

## Scope result

- Changed: `apps/awl/build.rs`, `apps/awl/src/main.rs`, core/platform/render source, render GPU example/tests, B3 protocol/report/decision/progress files, B3 evidence, visual-export logs and runner scripts. The complete committed range contains 34 files and 7,229 insertions / 110 deletions.
- The existing CPU `BorderField::sample` field evaluator and `FrameGeometry` strip construction were not modified. Core changes add immutable shader snapshots only.
- The configured four bounded strip chains remain the rendering layout. No full-monitor texture was added.
- Normal startup still creates one overlay per enumerated monitor. Recovery's fallback branch creates a replacement `Overlay` before assignment drops the old object; that is a transient two-HWND risk and does not strictly demonstrate the one-at-a-time D071 wording. It was not exercised by the retained Round 2 log.
- The whole committed range is broader than D071: it adds the GPU pixel pipeline, embedded HLSL, shader snapshots, exact-region worker and associated tests. Those are attributable to the previously authorized D069 prototype, not to D071's narrow recovery authorization.
- The recovery-specific release protocol (unbind D2D target, clear D3D state, detach strip/root visuals, `SetRoot(None)`, commit/wait, CPU fallback, then GPU reattachment) is within D071's allowed device/composition/visual/swap-chain ownership scope. No frozen numeric threshold is changed in source or `B3_GPU_ACCEPTANCE.md`.

## Baseline rerun

The working tree contains unrelated, uncommitted `apps/restore` workspace changes. To audit the 2d245e9 checkpoint without adopting that crate, these commands excluded only `awl-restore`:

```text
cargo test --workspace --exclude awl-restore
cargo clippy --workspace --exclude awl-restore --all-targets -- -D warnings
cargo build --release --workspace --exclude awl-restore
```

Results: **70 passed, 0 failed, 10 ignored**; strict Clippy passed; release build passed. The test command emitted cache hard-link notices and one non-fatal `awl-core` warning; strict Clippy itself emitted no diagnostics.

This is build health, not a checkpoint acceptance result.
