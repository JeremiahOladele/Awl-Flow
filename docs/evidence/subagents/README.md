# Independent B0 role reports

Date: 2026-10-12. Documentation/test-plan reviews, not implemented tests or runtime PASS. Three independent agents ran two separate role passes each; root owns main docs. No product/test generator code written. B1–B4 need fresh relevant-role verdicts; issues need owner acceptance before DONE.

| Role | Agent / pass | B0 result | Runtime |
| --- | --- | --- | --- |
| [geometry-parity](geometry-parity.md) | geometry_parity / first | Plan PASS; semantic issues listed | NOT STARTED |
| [visual-regression](visual-regression.md) | visual_regression / first | Plan PASS; reference differences listed | NOT STARTED |
| [input-click-through](input-click-through.md) | input_clickthrough / first | Plan PASS WITH OPEN ISSUES | NOT STARTED |
| [window-tracking](window-tracking.md) | visual_regression / second | Plan PASS; multiwindow questions | NOT STARTED |
| [performance-idle](performance-idle.md) | input_clickthrough / second | Plan PASS WITH OPEN ISSUES | NOT STARTED |
| [adversarial-reviewer](adversarial-reviewer.md) | geometry_parity / second | Final plan PASS WITH LISTED REVIEW ISSUES; schema repairs verified, runtime untested | NOT STARTED |

B1 roles: geometry, visual, input, performance-idle, adversarial. B2–B4 all six. Main [architecture](../../ARCHITECTURE.md), [decisions](../../DECISIONS.md), [testing](../../TESTING.md) and [progress](../../PROGRESS.md) list issues for review.

## B1 outcomes — 2026-10-13

User explicitly requested geometry, visual, input, performance-idle and adversarial subagent roles. Three initial agents worked separate roles sequentially, then dedicated input and final adversarial reviewers inspected evidence. Root alone edited product code. Role files preserve earlier B0 plans rather than recast them as tests.

| Role | B1 result |
| --- | --- |
| Geometry | Independent initial 12-case parity/property PASS; root extended to13cases/174,460samples, final independent adversarial audit reran all6geometry tests PASS. |
| Visual | Final independent static B1 PASS: all52results/104hashes checked and7representative images inspected. Initial agent limit/failures preserved. [Review](../b1/visual/final-visual-review.md). |
| Input | Observed earlier real-app actions PASS WITH OPEN ISSUES: unaidedfirstclick, occupiedframe/fringe capture and correctedfinalbinary pointer repeat. |
| Performance-idle | Earlier static sample PASS scoped; ETW/wakes/GPU/motion OPEN. |
| Adversarial | Final source/automated-test PASS:12config,6geometry,52nativecoverage cases; precise hash/provenance and halo review. Input/ETW excluded. |

The table preserves the agent observations before owner acceptance. The owner subsequently accepted B1 as DONE after the manual first-click test passed, with simultaneous mixed DPI and video unavailable, and authorized B2 only. B3 onward remain unauthorized. See [current progress](../../PROGRESS.md) and [B1 acceptance](../b2/owner-b1-acceptance.md).

## B2 evidence review — 2026-10-16

| Role | Current scoped result |
| --- | --- |
| Geometry | Algorithmic parity/property PASS in the recorded geometry report; does not establish GUI tracking. |
| Visual | IN PROGRESS: complete 84-case current 2x raster matrix pending; retained earlier failures remain failures. |
| Input | Observed real-window and scoped exclusive/foreground/maximized-edge scenarios PASS. Owner reports manual snap/unsnap, virtual-desktop out/back and unaided near-retreated-corner first-click/typing/recovery PASS. Native base-region coverage: all84cases, 9,690,941 drawn pixels, zero clipped. Manual evidence is not agent-scripted input. |
| Window-tracking | Source/automated subset PASS; actual Explorer restart has one reconciliation and enum1→2, then native maximize/restore delivers events with enum2 stable. Snap/virtual-desktop checks are owner-reported PASS; universal exclusive notification and endurance limits remain. |
| Performance-idle | Current exact-candidate short quiet observation has low CPU and unchanged app counters; working set44.5195MiB exceeds approximate40MiB target. WPR policy failure means noETL/ETW proof. Cadence/GPU remain OPEN; additional strip scratch is counted separately. |
| Adversarial | Inspected source/automated subset and evidence provenance/privacy PASS; no overall runtime PASS while scenario/visual/trace gates remain open. |

Each linked role file distinguishes dates and measured candidate scope. Added dedicated-fixture screenshots15–18 pass independent privacy review. All947images in the fixed October16B2inventory were inspected via ten contact sheets and pass content/privacy review; subsequently generated/changed images still require review. This index does not supersede later raw evidence or turn unexecuted scenarios into DONE.
