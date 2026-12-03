# B3 independent window-tracking role

2026-11-04. **PASS for three candidate/filter unit tests; OPEN for B3 runtime scenarios.** Frozen `docs/B3_ACCEPTANCE.md` read before running tests. This role changed tests/reports only.

`cargo test -p awl-platform --test b3_tracking` completed with 3 passed, 0 failed, 0 ignored. Synthetic records are explicitly unit fixtures, not evidence of OS window movements.

- A window at y=140 is absent with the old 100-DIP border influence but included with 164-DIP section influence. B3 must expand influence to maximum nominal depth plus push/merge support, or obtain all eligible monitor windows. Using the B2 list unchanged would miss a real overlapping interior window. Root notified before integration.
- Hidden/minimized/cloaked/tool transitions remove candidates; restoring eligibility preserves lifecycle order. Removing the record removes influence. The test performs zero enumerations; it does not call OS hooks or claim those transitions were live-scripted.
- Taskbar true/false affects candidates and 120-DPI conversion on a negative-origin monitor produces the expected local DIP rectangle.

Still required for a checkpoint PASS: actual section targets driven by this candidate list; live move/resize/maximize/restore/minimize/close; snap, virtual-desktop and Explorer-restart recovery; no stale push state and no leaked hooks. B2 recorded/owner evidence does not certify new B3 push behavior. No computer input, Explorer restart, personal-app inspection, or screenshot was performed by this role.

## Integration source follow-up

Main now includes maximum nominal section depth, push margin and merge support in the influence reach, resolving the missing-interior-window concern at source level. It recomputes targets from fresh eligible windows on relevant tracking wakeups, using stable nominal config sections for targets and current depths only for presentation. Repeated active frames call tracker.update with an empty event list, which performs no enumeration or HWND re-query. Fullscreen suppresses rendering/input and recovery recomputes the field; live scenario evidence remains required.

Closeout verdict is unchanged: **PASS bounded source/unit behavior; OPEN lifecycle matrix**. The B3 candidate was not rerun through snap, virtual-desktop switch or Explorer restart after the performance changes. No B2 manual result is promoted to this candidate.
