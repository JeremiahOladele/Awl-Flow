# Search keyboard, edge and safety-net status - 2026-11-28

This is the requested acceptance audit of the existing implementation, not an
implementation of the still-pending hook rewrite or dwell policy. Product code
was not changed during the resumed release/comparison/preview/audit sequence.
The two native focus gates are closed by OWNER-RUN PASS,2026-11-28. Their
interceptors remain unarmed; they do not certify hardware interception.

## Verified versus missing

| Requirement | Current evidence | Status |
| --- | --- | --- |
| Foreground text route | WM_KEYDOWN/WM_CHAR on the focused overlay; owner's two focus/reopen tests PASS | Focus gate CLOSED; hardware Win/edge trigger still owner check |
| No key/query logging or storage in hook | No query-history file or production query logger found in search modules, but WinKeys retains key state and Replay carries raw key codes in Vecs | Strict no-stored-key-codes requirement NOT MET; live UI query/cache memory exists; crash-dump exclusion not verified |
| Tiny bounded callback | keyboard() takes ROUTER/EVENTS mutexes; routing allocates Vecs; Replay events bypass the nominal1024 queue cap | Bounded/nonblocking callback requirement NOT MET; timeout resilience not certified |
| Pass through except bare Win/consumed search keys | Existing hook suppresses Win-down and replays chords, including subsequent chord events | Approved fixed first-two-event forwarding rewrite NOT implemented; mask-key alternative remains proposal-only |
| Chords/Start suppression | Pure windows_tap_and_shortcut_routing test PASS | Model only; real Win+E/Win+R/Win+Shift+S, repeats/modifier states and Start suppression NOT VERIFIED |
| Forwarding failure behavior | replay() records how many SendInput events succeeded, but does not implement the requested full short-send failure fallback/disarm policy | Pending implementation/tests; do not infer safety from a model pass |
| Normal hook teardown | search_hook_unarmed_teardown PASS3 cycles, interception=false, clean_teardown=true | Normal Drop/thread join/unhook path verified unarmed |
| Recovery/shutdown/panic teardown | Recovery calls app_search.close(), retaining process-lifetime Input; release uses panic=abort | Explicit recovery unhook/rebind and panic-path cleanup requirement NOT complete; shutdown/crash behavior not certified |
|300ms edge dwell, covered-edge/taskbar guard | edge_reveal::update_contacts sets SEARCH_ENTERED immediately; Search::poll opens it without dwell or a covering-window/revealed-taskbar check | Requirement NOT IMPLEMENTED; owner observations cannot close this source gap |
| D075 taskbar policy | Tracker distinguishes collapsed thin taskbar in influences; that does not gate the search-entry trigger | Existing tracker behavior is not proof of search yield; owner's auto-hidden taskbar still needs observation after guard implementation |
| Escape safety net | Controller maps Escape to close; end clears focus, releases owned pointer capture, restores NOACTIVATE | Source path present; owner focus tests prove explicit end/capture cleanup, not a physical Escape sequence |
| Quit safety net | QuitHotkey registers Ctrl+Alt+Shift+Q; native message loops handle WM_HOTKEY before window dispatch; normal scope exit drops Input | Source path present; physical quit while search open, normal typing and native Start after quit NOT VERIFIED |
| Outside click/real launch | Outside-press path closes; Enter/mouse call launch; hidden apps cannot launch in unit tests | Physical outside-click and actual app launch NOT VERIFIED |

Evidence for audit tests:

```cmd
cargo test --offline -p awl-core --lib app_search::tests::windows_tap_and_shortcut_routing -- --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_unarmed_teardown -- --ignored --exact --nocapture
```

Logs: target/search-descriptions-owner-keymodel.log and
target/search-descriptions-owner-hook-teardown.log. No armed-hook test or injected
hardware sequence was run. No owner query or description database contents were
recorded in evidence.

## Integrity, secure desktop and taskbar limits

Treat this non-elevated build as limited around elevated windows; observation,
suppression, focus and forwarding there have not been certified. SendInput is
restricted to equal/lower-integrity targets. The current implementation does not
provide a verified safe fallback when forwarding is blocked. Do not turn a
normal-interactive focus PASS into an elevated-window PASS.

Hooks and messages are desktop-scoped. Awl does not hook or operate on the secure
desktop; Windows retains that desktop's input. Ctrl+Alt+Shift+Q is not promised
there. Behavior after returning to the normal desktop is an owner check.

The application's existing hide_taskbar guard can temporarily hide Explorer;
when it is enabled, absence of the taskbar is not evidence that search yields to
an auto-hidden/revealed taskbar. Record this application setting during an owner
taskbar observation. No Explorer settings were changed for this acceptance run.
The required300ms dwell/revealed-taskbar/covering-window source changes still
need implementation; no manual observation can substitute for them.

## What requires whom

Implementation work still needed: bounded no-key-queue hook/forwarding failure
handling; recovery/crash lifecycle hardening;300ms covered-edge/taskbar-aware
dwell. The mask-key proposal has not been enabled. This audit does not close those
requirements or claim whole-search keyboard acceptance.

Owner observations still needed: physical Win tap; Win chords; native Start
suppression and restoration after quit; typing/arrows/Enter/Escape; outside-click
close; Ctrl+Alt+Shift+Q while open; real app launch; actual auto-hidden taskbar
interaction. OWNER_VERIFICATION.md has the single current search checklist.

## Source locations and API references

- crates/platform/src/app_search.rs: keyboard/queue/replay, Input::drop.
- crates/core/src/app_search.rs: WinKeys routing; UI State query storage.
- apps/awl/src/app_search.rs: poll, Escape/close/outside/launch.
- crates/platform/src/edge_reveal.rs: immediate SEARCH_ENTERED.
- crates/platform/src/tracking.rs: taskbar_collapsed_on_monitor.
- crates/platform/src/lib.rs: QuitHotkey and native message loops.
- apps/awl/src/main.rs: device recovery closes search; taskbar guard.
- Cargo.toml: release panic=abort.
- https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
- https://learn.microsoft.com/en-us/windows/win32/winstation/desktops
