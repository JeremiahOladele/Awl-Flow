# 100% single-monitor computer-use pass

Date: 2026-10-12. Local input test **DONE** with partial evidence accepted by user. At this report overall 1a awaited the second scale run; the subsequent [125% pass](../gui-125pct/README.md) completes the accepted partial scope. Simultaneous mixed DPI is **UNAVAILABLE**, not passing.

Tested source accompanies this evidence commit. Release executable: 520,192 bytes, SHA-256 `26F162B2026D44FC6855A416C1474FA0BFBF884DB382956958292B4DF7E8D119`. Same embedded top-edge baseline (8-DIP frame, 32-DIP bar, 24-DIP radius, #18252D). Actual [runtime log](runtime.log) records PID 16088, one 1600×900 monitor at DPI 96, startup/shutdown counters 4 presents/1 commit. No ETW idle inference.

Input performed by the explicitly requested computer-use skill (`@oai/sky`, OS SendInput and UIA), against real Notepad and Explorer beneath the native overlay. No mock app or Awl input-forwarding path. The helper activates a target before input, so natural foreground switching from an unaided click is not isolated. [Timestamped actions](actions.json) retain selected text, focus and window origin metadata; images below are original helper JPEG captures.

| Action | Observed result | Evidence |
| --- | --- | --- |
| Click/focus and type | Notepad caret moves to line 001; unique typed marker visible in test document | [click](01-click-focus.jpg), [marker](02-typed-marker.jpg) |
| Double-click | `selection` selected as one word | [word selection](03-double-click-word.jpg) |
| Drag selection | Lines 002–004 selected | [selection](04-drag-selection.jpg) |
| Wheel down/up | First visible line changes 001 -> 017 -> 001 | [down](05-scroll-down.jpg), [up](06-scroll-up.jpg) |
| Title-bar drag | Window origin moves (17,37) -> (157,168) | [moved window](07-titlebar-drag.jpg), actions metadata |
| Actual visible frame | Solid frame and rounded desktop opening visible over maximized Notepad; title/tab overlap expected until work-area checkpoint 1b | [full monitor capture](08-maximized-frame.jpg) |
| Click near upper inner corner | Notepad File menu opens at screen (21,49) inside the hole | [opened menu](09-inner-corner-file-menu.jpg) |
| Explorer double-click/focus | Real navigation-test folder opens and verified-folder.txt is listed; later click focuses actual address editor | [folder](11-explorer-double-click-folder.jpg), focus metadata in actions.json |
| Safe exit | Hotkey shuts down spike; original Notepad tabs remain unmodified and Explorer's original folder restored | runtime shutdown entry and tool observations |

Limits: video UNAVAILABLE through this helper. Snipping Tool selection returned `foreground window did not report a process id`, then no targetable recorder on reselection. Recorder opened for test was closed. Simultaneous mixed DPI/negative-coordinate monitor/monitor transfer/touch UNAVAILABLE. Not every pixel/edge or hardware input device was exercised; no animation/provider/work-area/idle checkpoint claim.

The dedicated test text file was saved and closed; user's existing documents were not edited. No display/taskbar preference changed. Awl stopped after this pass. The originally planned 120% repeat was subsequently changed by the user to 125%; see the separate report for its verified actual DPI and results.

After predictable log-location change, [tests](tests.txt) and [Clippy](clippy.txt) passed, release build and format check passed. Earlier launch warning does not imply renderer failure: sky excludes the tool overlay from selectable windows. Current default log is `%LOCALAPPDATA%\Awl\logs\phase1a.log`.
