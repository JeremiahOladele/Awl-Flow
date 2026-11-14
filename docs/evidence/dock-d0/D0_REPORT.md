# D0 dock spike report

Status: **D0a IN PROGRESS (owner-requested corrections); D0b IN PROGRESS — no D1 authorization implied.**

**Alpha finding:** the D0 WIC sheet audit found **517** real shell-extracted
BGRA pixels with a colour channel greater than alpha. The standalone sheet
premultiplied those pixels and verified **0** violations afterward. D1 must
always premultiply shell-extracted icon pixels before D2D upload. Correct
public-only outputs are `public-icons.png`, `public-icons-dark.png`, and
`public-icons-light.png`; the old PPM is superseded and must be removed.

### Blocker receipt — WIC crate feature

Attempting the required native WIC implementation produced:

```
error[E0432]: unresolved import `windows::Win32::Graphics::Imaging`
note: item configured out behind feature `Win32_Graphics_Imaging`
```

The workspace's existing `windows` feature list does not include
`Win32_Graphics_Imaging`. Per the owner rule requiring approval before a new
crate feature, D0 cannot produce the required WIC PNG/composites until the
owner authorizes adding that existing `windows` crate feature. No dependency
would be added. The source was restored to buildable state after this probe.

## Current progress / exact next step

The first D0a extraction evidence is retained, but its PNG, empirical
premultiplication/composite, and live-window identity requirements remain
open. Next: extend `crates/platform/examples/dock_d0_icons.rs` using native
WIC PNG encoding, test every extracted BGRA pixel for `B,G,R <= A`, emit dark
and light composites, and query public live fixture/classic/packaged HWNDs via
`SHGetPropertyStoreForWindow` and process `GetApplicationUserModelId` without
logging titles. Then add the purpose-built D0b no-activate overlay/fixture and
run only its harmless windows. No D1 product code is permitted.

## D0a icon extraction — DONE

The real-machine discovery confirms these public fixtures are installed:

| Class | Fixture | Resolution path |
| --- | --- | --- |
| Classic Win32 | `C:\Windows\explorer.exe` | `SHCreateItemFromParsingName` -> `IShellItemImageFactory::GetImage` |
| Packaged/MSIX | Microsoft.WindowsNotepad | package install location / manifest visual assets, with shell-item fallback |
| Packaged/MSIX | Microsoft.WindowsTerminal | package install location / manifest visual assets, with shell-item fallback |

The probe requested 32/40/48/64 physical pixels for
96/120/144/192 DPI respectively (32 DIP base), preserve premultiplied BGRA
alpha (extracted as top-down 32-bit BGRA), and will upload resulting D2D
bitmaps only into the existing bounded strip surfaces. Bounded cache: 128
entries, 64-pixel maximum icon extent,
four bytes/pixel, at most 2 MiB payload plus metadata; LRU eviction keyed by
stable app identity, physical size and theme variant.

The native probe uses `SHCreateItemFromParsingName` followed by
`IShellItemImageFactory::GetImage(SIIGBF_ICONONLY)`. Package inputs use
`shell:AppsFolder\\<AUMID>` and succeeded for Notepad, Terminal and Calculator;
manifest assets remain a fallback only. A running window maps to the same key
through package process identity/AUMID or, where supplied, its app-user-model
property; an unpackaged window maps through executable path. Extraction is
queued off the render thread, latest-only per cache key during window-event
bursts, and only posts a UI redraw after a cache insertion.

50-run medians/maxima are retained in [icon-results.csv](icon-results.csv).
They range from 0.600–2.733ms median and 1.064–93.511ms max; the cold-tail
maxima mean D1 must never synchronously extract on the render/UI path. The
public-only 64px contact sheet is [public-icons.ppm](public-icons.ppm): Explorer,
classic Notepad, package Notepad, Terminal and Calculator. It contains no
window captures, titles, accounts or personal content; privacy review passed.

Failure policy for D1: cache a deterministic generic generated icon after an
invalid AUMID/path, access-denied, missing package, or extraction failure;
retry only on relevant package/app change. Elevated target windows are not
queried for icon pixels from their process; their AUMID/path is resolved from
the shell/property path, and the same generic fallback applies if access is
denied.

## D0b click-to-focus — IN PROGRESS

No click-to-focus result is claimed yet. D0b will use only a purpose-built
fixture and a non-elevated `WS_EX_NOACTIVATE` overlay. Normal, minimized,
restored and topmost cases are fixture-automatable. The tested behavior must
record `ShowWindow(SW_RESTORE)` for minimized windows followed by
`SetForegroundWindow`; `SetForegroundWindow` can be denied by Windows
foreground-lock rules unless Awl receives the user click/foreground permission.
`AllowSetForegroundWindow` grants another process permission; it is not a
general bypass and does not elevate Awl. A `WS_EX_NOACTIVATE` overlay does not
receive foreground merely by being clicked, which is why its click handler must
perform the requested target activation synchronously.

The other-virtual-desktop case cannot be automated through the current helper:
its Windows-key virtual-desktop shortcuts are prohibited, and the documented
Win32 virtual-desktop manager interfaces are not a supported way for an
unpackaged `WS_EX_NOACTIVATE` overlay to force-focus a window on another
desktop. D0 must report the supported behavior as: do not switch desktops or
steal focus; activate only after the target is on the current desktop. Owner
assistance is needed to validate switch-back behavior.

### Owner-assisted cases — exact steps/result form

1. Start the D0 fixture and Awl D0 overlay when provided; use no personal app.
2. Snap the fixture with Windows Snap, click its D0 activation control, and
   record foreground reached: `PASS / FAIL`.
3. Start the supplied elevated harmless fixture, click its D0 activation
   control, and record: `PASS / FAIL`, plus whether Windows flashed instead.
4. Move the fixture to another virtual desktop, return to the original desktop,
   trigger activation, then switch back manually. Record whether Awl stayed on
   its desktop and whether the target was foreground only after return:
   `PASS / FAIL / NOT RUN`.

| D0 item | Status |
| --- | --- |
| Public icon extraction, four DPIs, 50 runs | DONE |
| Public-only sheet, privacy review | DONE |
| Cache/queue/D2D handoff design | DONE |
| Normal/minimized/restored/topmost focus fixture | NOT RUN |
| Snapped focus | NEEDS OWNER |
| Elevated focus | NEEDS OWNER |
| Other virtual desktop behavior | NEEDS OWNER |

### Frozen gates for the correction run

The public contact sheets must decode as 320 by 64 images with five horizontal
64-pixel cells in probe order. The alpha sheet must retain transparency, and
the dark and light composites must be opaque. Check every returned pixel in
all 50 samples per fixture and DPI for B, G and R <= A. Record raw violations
and require zero violations after any necessary premultiplication.
