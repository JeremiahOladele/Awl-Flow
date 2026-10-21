# Independent B2 input evidence review

2026-10-14. Status: PASS for the observed subset below; B2 input gate remains OPEN for unexecuted scenarios. Reviewer inspected saved actions, accessibility metadata, actual images and runtime logs; root performed the real UI actions. This reviewer did not operate the UI.

Reviewed all 13 JPEGs currently in this directory. They show dedicated Notepad test content or a separate blank `about:blank` InPrivate Edge window. No personal chats, account names or unrelated document content is visible. Privacy PASS for this inventory; newly added images still require review.

Observed evidence:

- Maximized Notepad exposes the editor near physical monitor coordinate (18,90), previously inside the 26 DIP left border. A real pointer click moves the caret to line 1, column 1, and subsequent typing adds `B2_EDGE_INPUT_PASS` there. Actual screenshot and accessibility text agree. This supports B2 retreat input routing; it is not a new unaided first-click test because the helper selects/activates its target.
- Native Restore returns an 859x690 window at (311,107). A real title drag moves it to (511,267), with capture height constrained by the screen edge.
- The attempted mouse resize does NOT establish a resize: width remains 859. The subsequent system-menu Size keyboard operation changes width to 848. Report the latter as the successful resize evidence.
- Native Minimize has no screenshot while minimized; the next helper selection recovers the dedicated window. This supports minimize/restore lifecycle together with tracking logs, not a visible desktop-border recovery image.
- A subsequent title drag reaches (91,355); the recovery action explicitly records that snap was not established. No snap PASS is justified.
- F11 on the separate blank browser yields a full-monitor 1600x900 borderless capture. The runtime records `fullscreen_yield ... presents_suppressed=true input_suppressed=true`; F11 exit returns the browser to a restored window. No exclusive-fullscreen application was tested.
- The final-native fixture foreground check separately reports actual PID 28940 equals expected PID 28940 after F11. This supports the tested native fixture keeping foreground focus, not every app or every scenario.

Candidate provenance matters: `resumed-live.log` belongs to PID 10256 and ended with 2,176 presents / 544 commits / 543 generations. These images cannot be labelled as final PID 2868 UI validation. `final-live.log` belongs to the frozen C022A77B... executable and records fullscreen yield plus restore generation 1; foreground-after-f11.txt corroborates the dedicated native fixture only.

Open at the October 14 review: scripted close, actual snap, virtual-desktop switch, Explorer restart and return, unaided border retreat/capture at final boundaries where not covered by the owner's accepted B1 test, exclusive fullscreen. The dated follow-up below supersedes exclusive-fullscreen status only for its actual scenario. Simultaneous mixed DPI and video remain unavailable under the accepted B1 limits. Event-update times around 66–120 ms in the earlier candidate logs do not prove display-refresh-rate motion.

## Independent October 16 follow-up

**PASS for the scoped exclusive-fullscreen/recovery and maximized-edge delivery observations; overall B2 input remains OPEN.** Reviewed images `15-native-f11-restored.jpg`, `16-oct16-exclusive-restored.jpg` and `17-oct16-maximized-edge-input.jpg` directly. Each contains only the dedicated native fixture and its instructions/test marker; privacy PASS. Image 15 shows the restored titlebar with a plain rendered fill, so it is not evidence that the native edit control recovered on that earlier F11 attempt. Image 16 does show the actual restored edit control; image 17 shows the typed `B2_OCT16_EDGE_INPUT_PASS` marker inside a maximized fixture after pointer input at window-relative (18,74). The action record explicitly states `firstClickIsolation=false`; no new unaided first-click claim follows.

`../runtime/oct16-fixture.log` records actual fixture PID 4448, successful DXGI fullscreen request, `GetFullscreenState=true`, monitor rectangle (0,0)-(1600,900), and `SHQueryUserNotificationState=3`. After exit it records `fullscreen_exit=true`, restored rectangle (180,140)-(980,640), and notification state 2. `../runtime/oct16-live.log` records Awl PID 16708, fullscreen rendering/input suppression and subsequent generation/presents. `../runtime/oct16-exclusive-focus.txt` independently reads actual foreground PID 4448 equals expected PID 4448 after the scenario. This establishes the tested native fixture's exclusive-state transition, overlay yield/restoration and retained foreground; it does not establish universal game/exclusive-transition notification delivery or every application's focus behavior.

`../runtime/oct16-taskbar-before.txt` reports the real taskbar `visible=false`, with both yield settings ineligible. That is an honest native observation, not a visible-taskbar A/B retreat test. This reviewer did not perform GUI actions, change taskbar settings, reserve work area or manufacture window states. Other actual scenarios still require their own fresh evidence and role verdicts before B2 DONE.

### Post-restart observation, October 16

Directly inspected `18-oct16-post-explorer-restart-restored.jpg`: dedicated fixture edit instructions and the earlier test marker only; privacy PASS. Root performed native maximize/restore after Explorer replacement; the actual live log records generations 14–19 with enumeration count remaining two. This supports post-restart event delivery and recovery for that scenario, not repeated restart/leak endurance. The native taskbar remains invisible in `oct16-taskbar-after-restart.txt`; monitor work rectangle changes from top 28 before restart to top zero afterward. Its cause is unestablished; do not claim unchanged OS work area or attribute that change to Awl, WPF or another program without evidence. No taskbar setting or reservation mutation was performed by this reviewer.

Snap pointer drags to the left edge were refused by the computer-use helper before delivery. They establish a tool limitation, not a successful snap or demonstrated Awl defect; a possible region-fringe overlap is unproven. Actual snap, virtual-desktop switch and unaided B2 first-click remain pending/manual evidence requirements.

### Owner manual result and native coverage, October 16

The owner replied “it all works” to the root's combined, specific request to manually test snap/unsnap, Windows virtual-desktop switching out and back, and an unfocused first click near a retreated corner followed by typing, including border recovery and checking for lost clicks/stale input. **Owner-reported PASS for those requested scenarios.** This closes their pending manual observations; it is not an agent-scripted input sequence, video or independent capture. The earlier helper-refused snap attempts remain failed delivery attempts rather than retroactively passing scripts.

The fresh native test in `current-region-coverage.txt` examines all 84 actual D2D export cases: 9,690,941 drawn alpha pixels, zero cases with clipped antialiasing, PASS in 79.15 seconds. It compares painted alpha against `Region::for_frame` before the separate maximized opaque-exclusion step. Therefore it proves that scoped shared-contour/base-region coverage, not temporal input/render atomicity or post-exclusion coverage by itself. The real maximized-edge input scenario separately exercises the opaque policy. No exhaustive outside-fringe membership or unaided scripted focus test follows from this coverage run.

Remaining overall B2 gates and limitations are not waived by the owner's manual input result: final corrected visual matrix is still completing, visible-taskbar A/B is untested because the taskbar is invisible, WPR capture failed, and the current working-set target miss remains disclosed. B2 stays IN PROGRESS pending the root's final evidence/report and any required owner acceptance.


## Owner timeboxed closeout — 2026-10-21 (supersedes earlier pending-gate status)

See ../../../B2_REPORT.md and ../CLOSEOUT_ROLE_AUDIT.md for current scoped outcomes. Owner deferred definitive300-second marked ETW/positive controls to B4.44.52MiBWS/19.54MiBprivate are measured observations, neither PASS nor FAIL against the former40MB estimate; proposed64MiBcoreWS is not passed. Exclusive recovery and owner snap/desktop/first-click results remain scoped, not universal.

Current2xrenderer is unchanged. The straight-span-only guard adds no GPUtexture; five alternating contour medians add3.3411/2.4168/6.0072ms for normal/taskbar/overlap, with192/384/192bytes spanstorage. Actual taskbar GPU/input A/B passes; all23guardexports cover1,586,512painted pixels without base-region clipping. New real computer-use maximize/normalDWMx0/clickx1/typing passes under both taskbar settings; helper activation limitation remains. No personal WPFapp/settings/workarea changes. Guard visual results remain12PASS/11FAIL, with acceptance OPEN; no performance, input or build PASS overrides those failures.
