# D0 dock spike report

Status **D0 open.** Icon extraction and the public WIC sheets are available.
The classic identity probe returned a key. All seven owner-assisted physical activation cases passed. The owner confirmed Calculator and Winver identity. The all-samples alpha check remains open. B3 is closed under D073. D1 was subsequently authorized in slices under D079-D1.

## D0a icons and live identity

The probe used `SHCreateItemFromParsingName` and
`IShellItemImageFactory::GetImage(SIIGBF_ICONONLY)`. Explorer and the classic
Notepad icon used executable paths. Packaged Notepad, Terminal and Calculator
used `shell:AppsFolder\<AUMID>`.
The requested 32/40/48/64 physical pixels correspond to 96/120/144/192 DPI
at 32 DIP. The retained [50-sample CSV](icon-results.csv) records medians of
0.600–2.733 ms and maxima of 1.064–93.511 ms.

The five-icon WIC sheet contained **517** raw BGRA pixels with a colour channel
above alpha. The correction run reported **0** violations afterward. The sheet
tool corrects offending pixels in its 64 px samples. The earlier all-samples
alpha gate across four DPIs and 50 iterations per item remains unverified.
**D1 must always premultiply shell-extracted icons before D2D upload.**
The public-only sheets are [alpha](public-icons.png), [dark](public-icons-dark.png)
and [light](public-icons-light.png). The legacy PPM is superseded.

Proposed D1 cache limit is 128 entries, at most 64 × 64 × 4 bytes per entry
(2 MiB payload plus metadata), with LRU eviction keyed by app identity,
physical size and theme. Resolve icons off the render thread, coalesce
duplicate pending keys and request redraw on cache insertion. Upload into the
existing D2D strip chains. Use a generated generic icon if lookup fails and
retry on relevant app or package changes.

`cargo run --offline -p awl-platform --example dock_d0_identity` enumerated
AppsFolder and found `Microsoft.WindowsCalculator_8wekyb3d8bbwe!App`. The
activation manager could not be created in this run. The first classic
attempt (Character Map PID 19480) reached the 10-second matching HWND
timeout. The substituted Winver fixture returned the following final results.

| Fixture | PID | Class | Window AUMID property | Process AUMID | Package full name | Executable path | Correct key |
| --- | ---: | --- | --- | --- | --- | --- | --- |
| Calculator top-level and child | — | — | — | — | — | — | Blocked at COM creation with `0x80070005` (`E_ACCESSDENIED`), likely due to the sandbox token. The owner later confirmed the sandbox token was the cause. |
| Winver | 7824 | `#32770` | Empty | Win32 15703 | Win32 15700 | `C:\Windows\System32\winver.exe` | Executable path |

The probe posts `WM_CLOSE` only to a newly observed matching top-level HWND.
The logs contain no titles or captured window content.

## D0b overlay activation — posted-message results, inconclusive for physical clicks

Run `cargo build --offline -p awl-platform --examples`, then
`cargo run --offline -p awl-platform --example dock_d0_overlay`.
The non-elevated overlay uses `WS_EX_NOACTIVATE`, returns `MA_NOACTIVATE`,
and handles the click by checking the target desktop, requesting `SW_RESTORE`,
then calling `SetForegroundWindow`. An automated click posts `WM_LBUTTONUP`.
The second fixture held foreground before each measured click. A successful
transfer requires the target to begin out of foreground and finish restored
and foreground within the 750 ms observation. Denials are reported with
target-specific shell flash notifications when observed.

| Case | Initially minimized | SetForegroundWindow | Foreground at 750 ms | Shell flash |
| --- | --- | --- | --- | --- |
| Normal | No | True | Yes | No notification |
| Minimized | Yes | True | Yes | No notification |
| Restored before click | No | False | No | Observed |
| Topmost | No | False | No | Observed |

An initial run started with each target already foreground. The table uses
the separate run with the foreground control. The overlay used no explicit
foreground grant. A posted click carries no genuine last-input entitlement.
The run did not isolate which existing Windows foreground condition allowed
the two transfers. A physical click delivers input to the no-activate
overlay, while Windows still decides whether its synchronous activation
request may transfer foreground. The owner subsequently exercised the physical-click path below.

## Owner-assisted physical checks

From a normal, non-admin PowerShell at the repository root, run:

```powershell
.\tools\run-d0-owner-tests.ps1
```

The runner builds the examples and starts a fresh fixture and red activation
control for each case. It selects `dock_d0_overlay --physical-click PID`,
which requires Windows to identify the button-up as hardware mouse input.
The physical handler restores minimized targets and requests foreground for
targets on the current desktop. Restored and topmost are separate retests of
the earlier posted-message denials. Bring the test console to the foreground
before clicking the red area so the fixture starts out of foreground.

Use **P** for PASS, **F** for FAIL, or **L** for FLASH when the target flashes
without gaining foreground. The runner appends answers to
`docs/evidence/dock-d0/owner-results.txt`. Approve the UAC prompt for the blank
fixture in the elevated test and close that fixture manually after observing
the outcome.

On 2026-11-14, the owner recorded seven PASS answers in [owner-results.txt](owner-results.txt). The file contains one verdict per case. The restored and topmost physical passes coexist with the earlier posted-message denials. The physical handler also limits SW_RESTORE to minimized targets, so these runs do not isolate input origin as the only difference.

| Case | PASS observation | Status |
| --- | --- | --- |
| Normal | Fixture gains foreground. | Owner-reported PASS |
| Minimized | Fixture restores and gains foreground. | Owner-reported PASS |
| Restored | Previously minimized and restored fixture gains foreground. | Owner-reported PASS |
| Topmost | Topmost fixture gains foreground. | Owner-reported PASS |
| Snapped | Fixture gains foreground and stays snapped. | Owner-reported PASS |
| Elevated | Elevated fixture gains foreground. | Owner-reported PASS |
| Virtual desktop | Off-desktop click leaves the desktop unchanged and logs a skip. After moving the fixture back, the retry gains foreground. | Owner-reported PASS |

## Owner identity rerun in a normal shell

| Fixture | PID | Window class | Window AUMID property | Process AUMID | Package full name | Correct key |
| --- | ---: | --- | --- | --- | --- | --- |
| Calculator | 14956 | `Windows.UI.Core.CoreWindow` | Empty | `Microsoft.WindowsCalculator_8wekyb3d8bbwe!App` | `Microsoft.WindowsCalculator_11.2607.0.0_x64__8wekyb3d8bbwe` | CoreWindow process AUMID |
| Winver | | | Empty | Win32 error 15703 | | Executable path |

The owner observed that Calculator remained open after the probe. Cleanup
now resolves GA_ROOT and posts WM_CLOSE to that verified new root HWND.
The owner run observed a direct CoreWindow. It supplies no observation
of an ApplicationFrameWindow property or minimized child.