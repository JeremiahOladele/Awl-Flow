# B1 real native input evidence

Date: 2026-10-13 (Africa/Lagos). Verdict: **PASS for observed click-through cases, WITH OPEN ISSUES; the complete input gate is not PASS yet.** The root agent operated the computer-use skill against actual Notepad and Explorer. An independent reviewer read the saved records, native logs and original JPEGs; that reviewer performed no concurrent UI automation.

## Environment and provenance

The native process is `Awl-Rust-Dev.exe`, not the owner's WPF Awl. [full-runtime.log](full-runtime.log) records PID 25920, one 1600×900 monitor, actual overlay **DPI96**, four strip swap chains, no reservation and no taskbar mutation. [gaps-runtime.log](gaps-runtime.log) and [wrap-runtime.log](wrap-runtime.log) belong to later separately launched configurations. `yield_to_taskbar=true` is parsed but explicitly pending B2; no taskbar retreat is claimed.

[actions.json](actions.json) retains UTC timestamps, window identities, UIA state and screenshot dimensions/origins. Original JPEGs are separate files. Some Explorer captures contain a 1280×720 desktop image and an 859×580 app image; these helper representations do not prove a DPI change. This run is **100%/DPI96**, not certified 125% or simultaneous mixed DPI. Single-monitor mixed-DPI transfer is **UNAVAILABLE**.

The helper uses real OS input/UIA but activates selected targets before input. Application changes establish delivery beneath the overlay; they do not isolate unaided foreground activation. UIA document snapshots corroborate typed markers rather than substitute synthetic app data. No video is included.

## Observed results

| Case / raw action IDs | Result | Evidence and limits |
| --- | --- | --- |
| Full-loop opening click/type, 02–03 | PASS | `AWL_B1_FOCUS` appears at the clicked caret position in [03](03-typed-marker-0.jpg) and the document snapshot. Activation is assisted. |
| Word double-click, 04 | PASS | [04](04-double-click-0.jpg) shows `selection` selected. |
| Multiline drag selection, 05 | PASS | [05](05-drag-selection-0.jpg) shows selection spanning parts of lines 005–008. |
| Wheel down/up, 06–07 | PASS for direction changes | [06](06-scroll-down-0.jpg) starts at line 017; [07](07-scroll-up-0.jpg) starts at 009. Raw note “Return scroll top” is inaccurate: the view moved upward, but did **not** return to 001. |
| Menu near inner corner, 08 | PASS | [08 popup](08-near-inner-corner-menu-1.jpg) shows a real Edit menu. This is one outside-region curved-opening point, not exhaustive fringe coverage. |
| Four-edge gaps | PASS for recorded config | [four-edge-gaps.toml](four-edge-gaps.toml) places gaps on all four edges. [10b](10b-gaps-settled-0.jpg) shows the settled native frame. Separate launches were used; hot reload is not claimed. |
| Left gap click/type, 11–12 | PASS | Click approximately 18 physical pixels from the left edge produces `B1_LEFT_GAP` in [12](12-left-gap-typed-0.jpg). |
| Opening beside left upper fillet, 13–14 | PASS at sampled opening | `B1_FILLET_OPEN` appears in [14](14-fillet-opening-marker-0.jpg). This does not cover every ±1/±2-pixel boundary sample. |
| Right gap scrollbar, 15 | PASS | [15](15-right-gap-scrollbar-0.jpg) shows the document scrolled to line 027 after the scrollbar click. |
| Top gap title drag, 16 | PASS | [16](16-top-gap-title-drag-0.jpg) and recorded capture bounds show Notepad restored/moved from maximized to an 859×690 window at (343,0). No retreat behavior is claimed. |
| Bottom gap click/type, 17–20 | PASS | Previously enabled Notepad status bar was temporarily disabled, then restored. Click approximately 15 physical pixels from the bottom produces `B1_BOTTOM_GAP` in [19](19-bottom-gap-marker-0.jpg). |
| Explorer folder double-click, 24 | PASS | Raw title remains stale as `fixture`; [24 app image](24-explorer-double-click-folder-1.jpg) shows `navigation-test` containing `readme.txt`. Screenshot supports actual folder navigation. |
| Explorer pointer navigation, 25 | PASS for breadcrumb navigation | Raw title remains stale as `navigation-test`; [25 app image](25-explorer-pointer-address-1.jpg) shows parent `fixture`. UIA address-field focus does **not** establish separately isolated pointer-to-address-editor focus. |
| Origin/corner-wrapping gap, 26–27 | PASS at sampled opening | [corner-wrap.toml](corner-wrap.toml) wraps a gap across origin. [27](27-corner-wrap-file-menu-0.jpg) shows File menu opened approximately 22 physical pixels from the left edge in that opening. |

## Region corroboration and unexercised capture

Startup point-query grids report **8366 / 8387 / 8362 samples**, respectively, with **zero mismatches** between field/fringe and installed-region membership. Documented allowance is **2 physical pixels**. This corroborates geometry; point ownership/membership/PID do not establish delivered OS input.

Action 09 attempted retained-border click (10,450). The helper rejected it because the point belonged to Awl rather than requested Notepad. **No OS click was delivered.** Full/gaps logs have `captured_native_border_clicks=[]`. Action 16b similarly records helper blocking a covered maximize button. These are neither capture PASS nor demonstrated swallowed app clicks. Delivered occupied-border/end-fillet/fringe cases remain **OPEN**: use a real underlying target and physical mouse, then correlate Awl's capture log and app result.

## Mandatory first click into an unfocused window

Actions 21–23 start with Explorer foreground/Notepad unfocused, then produce `AWL_FIRST_CLICK_ASSISTED`. The helper activates Notepad first, so this is an **assisted control only**, not the required unaided trial. Capture bounds change across activation. No unaided first-click reliability conclusion follows.

**Owner manual result: PENDING.** Without helper/UIA activation, start with Explorer foreground, click visible Notepad editor once in an opening and type a unique marker. Record whether the first click activates Notepad and places its caret, including failures. Repeat near a gap/curved opening. Retained-border capture/fringe sampling are separate open cases. B1 remains IN PROGRESS unless completed or explicitly accepted by the owner.

No window retreat, sections, detach/snap-back, taskbar retreat, topology, idle ETW or OS video is proved by these captures. Static screenshots cannot establish motion. Cleanup status is maintained by the root report; this review does not infer cleanup from a final still.

## Corrected final binary repeat — root follow-up

Earlier successful photographs/actions above belong to binary SHA256 `553428B99137425A947A7385429C06F0F584ED17CA901D6EA5806894E75091A8`, before final viewport/AA region repairs. Final executable hash `1EE2C39F4B75CC6EA0535EDBB5D317704D514AB4207FE6F99807B891541AA14F` ran [native probes](final-build/gaps-runtime.log) and a [persistent session](final-build/gaps-live.log), both 8,387 samples / zero mismatch / DPI96. Diagnostic startup exits deliberately; captures01/02 in final-build do not show a verified settled frame and are not visual PASS evidence. The next capture returned `foreground window did not report a process id`; fresh inventory showed Notepad absent and native log recorded graceful shutdown. No corrected-final pointer action is claimed. Other user desktop apps were left alone.

Final actual D2D 52-case painted-pixel coverage passes the production GDI builder, separately from delivered input. Physical first click and band/fillet/fringe capture remain pending as specified in TESTING. Repeat pointer acceptance remains open; original screenshots and interrupted attempt are preserved.
