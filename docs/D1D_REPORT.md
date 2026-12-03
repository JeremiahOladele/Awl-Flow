# D1d packaged identity

## Frozen checks

Verify process AUMID priority, including a hidden CoreWindow under a verified
ApplicationFrameHost frame, frame property fallback, unresolved fallback, and
independent window entries sharing one app icon. Measure zero presentation and
commit counter deltas after settle and check for leaks during fixture bursts
and device loss. Record actual runtime evidence separately from unit tests.

## Results

Direct windows use their verified process AUMID, with executable identity
for classic processes. Verified ApplicationFrameHost frames search descendants
for a CoreWindow, including hidden children. If the child is absent or cannot
provide an AUMID, the worker tries the frame's package-shaped
PKEY_AppUserModel_ID. Without either source, the worker uses the generic
icon. Minimize and restore invalidate the worker request snapshot.
AUMID pins and windows share the AppsFolder cache key. Separate windows
retain independent click targets.

The all-target workspace build check passed. Four dock unit tests passed,
including child-vs-property priority, missing-child fallback and shared
cache identity for two window requests. These tests exercise the selection
and cache logic. The owner observed only a direct Calculator CoreWindow.
A live minimized hosted app, two packaged HWNDs, and a real populated frame
property still require verification. The revised probe cleanup was compiled
but was not rerun against live Calculator.

D1c's visible-border cross-process input gate remains open. Idle
present/commit deltas, fixture-burst and device-loss leak checks, adversarial
review and owner live review remain pending. D1d is partial.
