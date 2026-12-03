# D1c dock interactions

## Frozen checks

- Strict TOML accepts an ordered list of pins, each with exactly one launch target.
- Dock slots use the same layout for rendering and click dispatch. The dock
  contour owns input, including empty space. Other pixels pass through when
  the dock is enabled. Fullscreen yield still hides the overlay.
- A live, eligible current-desktop target focuses, minimizes if foreground,
  and restores only if minimized. Invalid or off-desktop targets do nothing.
- A stopped pin launches its configured target. Classic windows match by
  executable path. Packaged window matching awaits D1d.
- Enabled workspace tests and strict Clippy pass. Record physical/live checks
  separately from code, geometry and parser tests.

## Pinned app configuration

Pins are optional, ordered, and configured under the existing dock table in
the single TOML file. Each pin accepts one target. Example:

```toml
[[dock.pin]]
exe = 'C:\Windows\winver.exe'

[[dock.pin]]
aumid = 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'
```

The classic pin takes the first matching eligible window's slot. Additional
windows stay separate. An AUMID pin invokes ApplicationActivationManager and
uses a generic icon. Its running-window association depends on D1d.

## Input gate blocked

The cross-process pass-through criterion conflicts with retaining full-frame
rendering in the current one-HWND input path. A dock-only SetWindowRgn also
clips the visible HWND outside the dock, including the border. See
[SetWindowRgn](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowrgn)
and the existing input-region constraints in [ARCHITECTURE.md](ARCHITECTURE.md).
The existing full-frame region is retained. Points outside the dock shape
cannot dispatch a dock action but may still be captured by the overlay where
the frame is rendered. D1c is incomplete and no alternate architecture was
introduced.

The click handler checks live window/process identity and the current virtual
desktop, requests minimize for the foreground window, restores only iconic
windows, and otherwise requests foreground. Launch and activation behavior
in the product still need physical, live verification. The D0 fixture
results are separate evidence. The existing eight visual comparisons were
not rerun.

Enabled workspace tests and the all-target build check passed. Strict
all-target Clippy failed on pre-existing unnecessary u32 casts in
dock_d0_sheet.rs:37 and dock_d0_icons.rs:40. Those D0 tools were left intact.

## Owner clarification, 2026-11-18

The visible border band captures clicks by design under B1. The D1c gate
checks dock entry capture, open desktop pass-through, and B1 border capture.
The earlier interpretation requiring pass-through over the painted border is
superseded. Physical verification remains open. Use [the owner result form](D1_OWNER_CHECKS.md).
