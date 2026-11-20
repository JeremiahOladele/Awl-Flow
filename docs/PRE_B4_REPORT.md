# Pre-B4 verification

| Open item at Step 0 | Status |
| --- | --- |
| B3 exact-region worker latest-only, stale rejection and simplified paint containment | NOT DONE |
| B3 marked idle present/commit before and after | NOT DONE |
| D1 visible-border cross-process click-through | NOT DONE |
| D1 native hosted and minimized packaged windows | NOT DONE |
| D1 settled idle and leak gates | NOT DONE |

The requested D1d commit could not be staged because .git/index.lock creation
was denied. The staged set also contains D0 through D1c changes. The existing
D1a configuration change sits outside the authorized staging paths.

## Frozen pre-B4 checks

- For a burst on one monitor, accept only the latest generation. A queued
  stale result and results during motion must be rejected.
- The actual worker's 0.25 px simplified region must contain every nonzero
  alpha pixel exported by the existing offscreen renderer for the fixture.
- Across a marked 10-second quiet interval after settling, both live
  cumulative counters must have zero delta.

## Results

The native worker test passed on one monitor at 96 DPI. Generation 20
was accepted, the stale generation and the moving state were rejected,
simplification reduced the contour vertex count, and the resulting region
contained all 31,902 painted pixels from the existing CPU offscreen renderer.
Multi-monitor scheduling and other renderer/DPI combinations were outside this run.

The live dev shell exited before the quiet interval could begin. A direct
retry reported Access is denied (0x80070005) before startup present/commit
counters. The idle gate remains NOT DONE and there is no measured delta.
No B4 geometry work followed the blocked prerequisite.

## Owner disposition, 2026-11-18

The exact-region check is accepted. The live idle check, hosted/minimized
packaged cases and leak checks are owner-run and do not block B4a. Run
`tools/run-idle-check.ps1` in normal PowerShell for the idle counters.
D1 click-through follows the B1 border policy and is pending physical review.
