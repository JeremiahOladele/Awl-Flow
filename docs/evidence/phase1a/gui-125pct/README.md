# 125% sequential single-monitor pass

Date: 2026-10-12. Status: **DONE with partial evidence accepted by user**. This is a separate scale run, not simultaneous mixed-DPI testing. No source/executable change since the [100% pass](../gui-100pct/README.md).

Executable SHA-256: `26F162B2026D44FC6855A416C1474FA0BFBF884DB382956958292B4DF7E8D119`, 520,192 bytes. Same embedded baseline: top edge, 8/32/24 DIPs for perimeter/bar/radius, solid #18252D. Native [runtime log](runtime.log) confirms one physical 1600×900 monitor, **DPI 120 / scale 1.25**, spike PID 12400 and 10/40/30-pixel perimeter/bar/radius. Pixel buffer storage is 1,534,400 bytes (about 1.46 MiB), not a measured process/GPU-memory total.

| Check | Observed result | Evidence |
| --- | --- | --- |
| Native hole/frame targeting | Hole points resolve to other processes; ring points to Awl | runtime.log |
| Click and typing | Editor caret responds; `AWL_FOCUS_125_PERCENT` appears on line 002 after a refocus/retry | [click](01-click-focus.jpg), [verified typing](02-typing-retry.jpg) |
| Double-click | Word `selection` selected | [selection](03-double-click-word.jpg) |
| Drag selection | Portions of lines 004–006 selected on the second attempt with points clearly within the text | [verified drag](04-drag-selection-retry.jpg) |
| Wheel down/up | First visible line changes 001 -> 026 -> 001 after scrolling settles | [down](05-scroll-down-settled.jpg), [up](06-scroll-up-settled.jpg) |
| Window drag | Helper-reported origin changes (87,31) -> (212,31) | [title drag](07-titlebar-drag.jpg), action metadata |
| Visible continuous frame | Actual solid frame/rounded opening remains visible over maximized Notepad | [frame](08-maximized-frame.jpg) |
| Click near upper inner curve | Real File menu opens | [menu](09-inner-corner-file-menu.jpg) |
| Explorer | Double-click opens navigation-test and lists verified-folder.txt; pointer click focuses address editor | [folder](11-explorer-double-click-folder.jpg), action metadata |
| Cleanup | Saved/closed only fixture; Explorer restored to observed Windows Kits/10 directory; Awl hotkey shutdown recorded | runtime.log and tool observations |

[Timestamped action records](actions.json) include focus/selection and screenshot geometry. Images are original helper captures. Its full-monitor screenshot at this DPI is 1280×720 (DPI-adjusted), while the native monitor remains 1600×900 physical pixels. Do not infer physical-pixel dimensions directly from JPEG or mix helper coordinates with native ones; the renderer's dimensions are established by the runtime log.

Retries and interruptions are retained honestly. Earlier dialog preparation was rejected as a non-target control and concurrent input was reported; Notepad disappeared/minimized before the turn was interrupted. These are not passing input evidence and their cause is not assigned to Awl. On resumption, fresh window selection worked. First typing did not show a marker; refocus plus one retry did. First drag produced no selection; re-observation plus an interior-point retry did. [First typing result](02-typed-marker.jpg) and [first drag result](04-drag-selection.jpg) are retained. This report does not claim every attempted action succeeded on its first try or establish the reason for these transient results.

Limits: helper activates targets before input, so unaided mouse-driven foreground switching is not isolated. Simultaneous mixed DPI, monitor transfer, negative-coordinate monitor and touch hardware remain **UNAVAILABLE**. Video through the helper was unavailable in the previous pass and was not retried here; screenshot evidence remains partial. No comprehensive boundary-pixel, motion, fullscreen, reservation, topology, device-loss, ETW idle or Wallpaper Engine gate is claimed. Maximized app title/tabs and portions of a menu can overlap the frame until work-area handling in 1b.

No display/taskbar setting was changed by the agent. App implementation and binary are unchanged; only evidence/documentation are updated. Awl exited with counters still 4 presents/1 commit; that is not an idle ETW trace. **Stopped after 1a; 1b is NOT STARTED.**
