# D0 dock spike report

Status: **IN PROGRESS — no D1 authorization implied.**

## Environment discovery

The real-machine discovery confirms these public fixtures are installed:

| Class | Fixture | Resolution path |
| --- | --- | --- |
| Classic Win32 | `C:\Windows\explorer.exe` | `SHCreateItemFromParsingName` -> `IShellItemImageFactory::GetImage` |
| Packaged/MSIX | Microsoft.WindowsNotepad | package install location / manifest visual assets, with shell-item fallback |
| Packaged/MSIX | Microsoft.WindowsTerminal | package install location / manifest visual assets, with shell-item fallback |

The D0 implementation will request 32/40/48/64 physical pixels for
96/120/144/192 DPI respectively (32 DIP base), preserve premultiplied BGRA
alpha, and upload resulting D2D bitmaps only into the existing bounded strip
surfaces. Proposed bounded cache: 128 entries, 64-pixel maximum icon extent,
four bytes/pixel, at most 2 MiB payload plus metadata; LRU eviction keyed by
stable app identity, physical size and theme variant.

## Not yet completed

No D0 icon extraction run, timing result, generated/public icon test sheet, or
foreground test result is claimed yet. The current available Computer Use
surface exposed a pre-existing modified Notepad document rather than a clean
dedicated fixture, so no screenshot was captured or retained. The remaining
work must use a dedicated fixture and public/generated icon assets only.

The other-virtual-desktop case cannot be automated through the current helper:
its Windows-key virtual-desktop shortcuts are prohibited, and the documented
Win32 virtual-desktop manager interfaces are not a supported way for an
unpackaged `WS_EX_NOACTIVATE` overlay to force-focus a window on another
desktop. D0 must report the supported behavior as: do not switch desktops or
steal focus; activate only after the target is on the current desktop. Owner
assistance is needed to validate switch-back behavior.
