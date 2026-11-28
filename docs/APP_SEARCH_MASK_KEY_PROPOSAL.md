# Bare-Win mask-key proposal — not implemented

2026-11-27. Separate from the authorized geometry repair. The current replay
hook is unchanged; this document does not certify its safety or shortcut behavior.
No new dependency, Cargo feature, rendered window or Windows setting is needed.

## Proposed behavior

Physical Win-down passes to Windows. Keep an `other_key_pressed` boolean for the
current tap; do not keep a key-code array, event history, query or typed text.
Every other physical key passes unchanged and sets that boolean while Win is
held. Win chords therefore follow their original native input path, including
Ctrl+Alt+Shift+Q. The low-level hook never gathers search text.

On Win-up after a chord, pass through. On an eligible bare tap, inject a mask
press/release using virtual key 0xE8 (documented as unassigned), before releasing
Win, so the shell sees a chord rather than opening Start. Post a payload-free
search-toggle message only after the mask operation succeeds. Ignore injected
events for classification; pass them to the next hook.

This is a hypothesis requiring a native prototype and owner verification. The
Win32 input documentation does not promise that an unassigned mask suppresses
Start on every Windows shell. Do not silently enable it in the release build.

## Ordering detail that must be tested

Calling SendInput(mask-down, mask-up) and immediately passing the physical Win-up
does not have a documented ordering guarantee relative to that in-flight physical
event. It must not be presented as proven to put the mask first.

Recommended prototype: pass physical Win-down; on bare physical Win-up, submit
one fixed stack array containing mask-down, mask-up, synthetic Win-up. Suppress
that physical Win-up only if all three were inserted. This is a single Win-up
replacement on a bare tap; real chords are never replayed. SendInput documents
serial insertion within a submitted batch. The synthetic Win-up carries the
correct left/right Win and extended-key flag. No queued key-code forwarding.

If the requirement instead demands that the original bare Win-up also pass
unchanged, stop unless the native test establishes reliable mask-before-up
ordering; the API documentation alone is insufficient.

## State and callback constraints

- In addition to the requested chord boolean, a two-bit Win-held mask is needed
  for left/right Win, repeat and simultaneous-Win handling. Pre-held modifiers
  make a tap ineligible. These are transient classification flags, not stored
  keystrokes. Do not reset the chord boolean on Win autorepeat.
- Fail through for injected input and negative hook codes. Use no callback mutex,
  allocation, renderer call, filesystem access, text conversion or synchronous UI
  call. Do not inspect other applications' text or attach input queues.
- A fixed native SendInput batch is the sole exceptional native operation in the
  callback. It cannot be deferred to the UI without losing ordering. Thus this
  is an explicit exception to a literal "post only" callback rule and requires
  approval before implementation.
- Post only toggle/close control messages; process typing in the foreground
  overlay through native WM_KEYDOWN/WM_CHAR. If focus acquisition fails, leave
  typing with its existing target, show a generic focus hint or close search;
  never use the hook as a text-input fallback. Never log query/key contents or
  include them in panic/debug output. The visible query necessarily exists only
  as the field's transient editing state, not as a hook/history record.

## Failure and lifecycle policy

Zero inserted events: pass physical Win-up, do not toggle Awl; native Start is the
fallback. Partial insertion needs bounded mask-up cleanup, physical Win-up passed
through, no search toggle and interception disabled for the session. A partial
native call is not success. Test partial results with an injected API return
fixture before any physical owner test. Do not retry in a loop.

SendInput is restricted to equal/lower-integrity targets by UIPI. Do not promise
that ordinary Awl can replace Start or acquire focus over elevated applications.
The hook observing a key is not proof that forwarding/focus will succeed. Leave
native behavior intact on failure. On UAC/lock secure desktops, Awl's ordinary
desktop UI is unavailable; do not attempt cross-desktop capture or injection.
Reset classification when returning to the ordinary desktop before another tap.

Unhook/disarm on normal quit, the registered quit hotkey, session shutdown, before
device recovery replaces a window, and on Rust unwinding. Add a lock-free
best-effort panic cleanup that does not print the panic payload; fatal termination
cannot run application cleanup, and Windows removes the process's hook. Rebind
only after successful recovery with fresh classification state. No persistent
hook, registry entry, keyboard filter or elevation requirement.

## Proposed acceptance, before implementation

Use generated fixtures only. Check LWin/RWin taps and repeats, both Win keys,
pre-held Ctrl/Alt/Shift, Win+E/R/Shift+S/L/D/Tab, ordinary typing, fast tap then
typing, injected events, failed/partial insertion, lost foreground, teardown,
quit while search is open, Escape restoring typing and releasing capture, device
recovery and panic unwinding. Observe native Start suppression physically on the
owner's machine; a synthetic event-order test cannot certify the shell response.
Record callback timing without key/query contents; reject an allocation or lock
in the callback. All existing geometry, idle and image gates still apply.

## Primary references

- [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc): callback precedes asynchronous-state update; timeout can silently remove the hook; dedicated responsive thread recommended.
- [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput): batch insertion order, count returned, UIPI restriction; does not certify Start suppression or mask semantics.
- [Virtual-key codes](https://learn.microsoft.com/en-us/windows/win32/inputdev/virtual-key-codes): 0xE8 is unassigned; VK_NONAME/0xFC is reserved, so do not substitute it.
- [KBDLLHOOKSTRUCT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct): LLKHF_INJECTED identifies injected events; ignore for classification, not for pass-through.
