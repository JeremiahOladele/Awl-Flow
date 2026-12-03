# Notification access, checkpoint 1: identity and access — 2026-12-02

Owner request: enable notification access ("Yes, start it", after being told it needs a Windows package identity and the owner's approval for that change). This checkpoint gives Awl-Rust-Dev an identity and real access states. The notification list itself is checkpoint 2 and is not part of this one.

## Design

Identity (a sparse package, the same model as the owner's passing spike of 2026-11-30):
- `packaging/identity/AppxManifest.xml`: package `Awl.Rust.Dev`, publisher `CN=Awl-Rust-Dev`, application `AwlRustDev`, executable `Awl-Rust-Dev.exe`.
  - Capabilities: exactly `userNotificationListener`, `runFullTrust` and `unvirtualizedResources`.
  - No Start menu entry (`AppListEntry="none"`).
  - Assets: the spike's synthetic logos.
- `apps/awl/awl.manifest` (embedded in the exe) gains the matching `msix` element.
  - Unregistered, the exe runs exactly as before with no identity; the spike proved this.
- Owner-run scripts in `tools/identity/` (the agent never runs them):
  - `Register-Identity.ps1 -Binary <exe>` copies the manifest and assets to `%LOCALAPPDATA%\Awl-Rust-Dev\identity\package`, and the exe and assets to `%LOCALAPPDATA%\Awl-Rust-Dev\identity\app`. It then runs `Add-AppxPackage -Register … -ExternalLocation …`. It refuses if the package is already registered. No signing, certificate, elevation or policy change.
  - `Update-IdentityBinary.ps1 -Binary <exe>` replaces only the exe in the app folder. It refuses while Awl is running from there.
  - `Unregister-Identity.ps1` removes the current-user package only. It does not delete files.
- Awl only has the identity when it is started from the app folder. Starting it from a `target\…` folder still runs it without identity.

Access (product):
- New `awl_platform::notification_access`:
  - `status()` is read-only. It checks for a package identity, then asks Windows for the access status, and returns NoIdentity, Unspecified, Allowed, Denied or Unavailable.
  - `request()` runs only on an explicit click. It calls `RequestAccessAsync` on a short-lived single-threaded worker with a message pump (the spike's working context), delivers one outcome and posts one wake. No polling; no notification contents are read in this checkpoint.
- New windows crate feature: `UI_Notifications_Management`. This is a feature of the existing dependency, not a new dependency.
- Notifications tab states (title / detail / button):

| Access | Title | Detail | Button |
|---|---|---|---|
| NoIdentity | Notification access not enabled | Register Awl's Windows identity first. | none |
| Unspecified | Show your notifications here | Windows will ask you to allow access. | Allow access |
| (requesting) | Waiting for Windows | Answer the Windows prompt. | none |
| Allowed | Notification access allowed | The notification list comes next. | none |
| Denied | Notification access denied | Allow Awl in Windows Settings. | Open Settings → `ms-settings:privacy-notifications` |
| Unavailable | Notifications unavailable | Windows notification access is not available. | none |

- When status is read: at startup, when the Notifications tab is clicked, and after a request completes.
- The drawer still opens on the System tab by default.

## Acceptance gates (frozen before measuring)

N1. Core:
  - The mapping table above holds for every access value.
  - The button hit exists only on the Notifications tab, and only in the Unspecified and Denied states.
  - Activating it gives RequestNotificationAccess in Unspecified and OpenSettings(`ms-settings:privacy-notifications`) in Denied.
  - Clicking the Notifications tab gives RefreshNotifications.
  - Any non-ready state drops feed entries.
N2. App wiring, fake devices only:
  - One click on Allow access makes exactly one request and shows "requesting". A second click while requesting makes none.
  - An Allowed or Denied outcome updates the state.
  - The tab click refreshes through the fake status.
  - The button rect is hit-tested at scales 1, 1.25, 1.5 and 2.
N3. Platform: in the test process (no identity), `status()` is NoIdentity. No test calls `request()`.
N4. Manifests:
  - Both XML files parse.
  - Package name, publisher and application id match between the package manifest and the embedded manifest.
  - Capabilities are exactly the three above, and the executable is `Awl-Rust-Dev.exe`.
  - The built release exe's embedded manifest contains the `msix` element (extracted with the SDK's mt.exe).
  - The scripts parse in PowerShell and are never run by the agent.
N5. Unregistered behaviour: the identity matrix runs the new release standalone. CPU 8/8 must be byte-identical. GPU must be no worse than the accepted spring result (4/8 identical, the rest at most 2/255).
N6. Native preview: Notifications tab exports for NoIdentity, Unspecified, requesting, Allowed and Denied, reviewed by eye; generated content only.
N7. Unchanged gates: workspace tests and fmt; app-search native 2/2; a fresh release.

Owner-run (not automated):
1. Register.
2. Start Awl from the app folder.
3. Open the drawer and click the Notifications tab, then Allow access, and answer the Windows prompt.
4. Check that data and logs still go to `%LOCALAPPDATA%\Awl-Rust-Dev`, and that the dock and taskbar behave as before.

## Result — 2026-12-02

All gates pass.
- N1: `notification_access_states_button_hit_and_actions`.
- N2: `notification_access_button_requests_once_and_follows_outcomes` at scales 1, 1.25, 1.5 and 2, fake devices only.
- N3: `test_process_has_no_identity`. No test calls `request()`.
- N4: `embedded_and_package_manifests_match`. mt.exe extraction of the release exe shows `<msix packageName="Awl.Rust.Dev" publisher="CN=Awl-Rust-Dev" applicationId="AwlRustDev">`. The three scripts parse with 0 errors and were not run.
- N5: the identity matrix ran the new release standalone, so it started without identity. CPU is byte-identical in 8/8 cases. GPU output is byte-identical to the accepted spring release in 8/8 cases (the same 4 seam differences against pre-blur).
- N6: Notifications tab exports for NotEnabled, Ask, Asking, Allowed and Denied (`drawer_native_progress_exact_input_stable_surfaces`, which passes with its 10 s idle check), reviewed by eye.
- N7: workspace 307 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2.

The package logos are the spike's synthetic shapes, reviewed by eye.

Not tested automatically: registration, launching with identity, the Windows consent prompt, and real access states. All of these are owner-run.

Release: target/notification-access-release/release/Awl-Rust-Dev.exe, SHA-256 80BCC8C55FE7918FBAB3828826CECDBC8F8A40CC8FCC107654A23083CF11D311.

# Checkpoint 2: the notification list — 2026-12-02

Owner: "works. now display actual notifications", with a reference design: a "3 notifications" header; one rounded card per app with a round app icon, the app name, the time ("now") and a count badge with a chevron; one line per notification (title, then the body muted and cut with an ellipsis); and a floating round-square button at the bottom right with a "clear all" icon.

## Design

Reading (platform, `notification_access`):
- `load()` runs on a short-lived worker. It reads `GetNotificationsAsync(Toast)` and returns at most `FEED_CAP` (256) entries.
- Per entry: id, app display name, the toast's text elements (first = title, the rest joined = body; each cut to 256 characters) and the creation time.
- App logos: `AppInfo.DisplayInfo.GetLogo(32×32)`, decoded with WIC. Fetched once per app per load, cached in memory only.
- Delivers one result and one wake.
- Change events: `NotificationChanged` is subscribed once access is Allowed. Each event sets a flag and posts one wake, and main starts one reload (never two at once). If the subscription fails, it is logged and the list reloads only when the Notifications tab is opened. No polling or timer.
- Clear all: on an explicit click only, `ClearNotifications()` on a worker, then a reload. This removes the notifications from Windows' notification centre, as the design's button implies.
- Contents stay in memory. They are never logged or written to disk (Debug output is redacted, as today). Logs record counts and outcomes only.
- New features of the existing windows crate: `ApplicationModel` and `Storage_Streams`.

States: once access is Allowed, the tab shows "Loading notifications" until the first load, then the list, or "No notifications". A tab click while Allowed reloads without dropping the list. Revoked or denied access drops every entry.

Layout (core, pure; DIP; inside the Notifications viewport):
- Header "N notifications" (or "1 notification"), 13 px muted, 28 high.
- One card per app group, newest group first, full viewport width, radius 14, gap 8, padding 10. Rows:
  - icon circle (28) at the left;
  - the app name;
  - the time on the right, then the badge (count and chevron, 40×22).
- Collapsed: up to 3 entry lines (20 high), each title plus muted body on one line.
- Expanded (badge click): every entry, each as a title line and a body of up to 2 lines.
- Time: under 1 minute "now", then "Nm", "Nh", "Nd". It updates when the drawer redraws; no timer.
- The list scrolls vertically inside the viewport when it overflows (drag, like the System tab), clamped to the content.
- Clear-all button: 44×44, radius 14, 12 from the viewport's bottom-right corner, drawn above the list. Only shown while there are entries.
- Hit-testing and drawing use the same layout.

## Acceptance gates (frozen before measuring)

C1. Core layout:
  - Cards stack in group order, newest first, with no overlap and inside the viewport width.
  - Collapsed cards show at most 3 lines; expanded ones show all entries.
  - The header counts all entries (singular and plural).
  - Relative times are "now", "5m", "3h" and "2d" at the boundaries 59 s, 60 s, 3599 s, 3600 s and 86400 s.
  - Scroll clamps to 0..content overflow.
  - Hits are exact: the badge toggles that card, the clear button is hit only when entries exist, and nothing else in the list is a button.
  - Checked at scales 1, 1.25, 1.5 and 2.
C2. Feed model: replacing the list keeps the order (newest first) and the 256 cap. Text is cut to 256 characters. Debug output stays redacted.
C3. App wiring, fake devices:
  - Access Allowed at the tab click starts exactly one load. A load result fills the list.
  - A change event while a load runs queues one more, never more.
  - Clear-all calls the fake clear once and empties the list.
  - The badge toggles expansion per app.
  - Revocation (Denied or NoIdentity) drops every entry.
C4. Platform: the test process has no identity, so `load()` is never called by tests. Text-element joining and time conversion are pure functions with unit tests (Windows epoch to Unix seconds).
C5. Native preview with synthetic notifications only (made-up apps and texts, generated icons):
  - empty;
  - one app with 3 entries (collapsed);
  - three apps, one expanded;
  - an overflowing, scrolled list.
  Reviewed by eye.
C6. Unchanged gates: workspace tests and fmt; app-search native 2/2; drawer native test; identity CPU 8/8 with GPU identical to the accepted spring release; a fresh release.

Owner-run: with identity, real notifications appear grouped by app; a new notification appears without reopening the drawer (if Windows delivers change events to this process); clear all empties both Awl's list and Windows' notification centre.

## Checkpoint 2 result — 2026-12-02

All gates pass.
- C1: `notification_list::tests::cards_stack_fit_hit_and_scroll`. While writing it, a real overlap turned up: at full scroll the floating clear button covered the last card's badge. Fixed by letting the list scroll past its end by the button's height plus insets.
- C2/C4: `notification_list::feed_tests::replace_keeps_order_cap_and_cuts_text`, which covers the text split and the Windows-to-Unix time conversion.
- C3: `notification_list_loads_once_clears_expands_and_drops_on_revoke` at scales 1, 1.25, 1.5 and 2, fake devices only. Checkpoint 1's wiring test was updated only for the new outcome signature (an Allowed outcome now starts a load, so it shows Loading rather than Allowed).
- C5: exports `list-empty`, `list-one`, `list-three` (one card expanded) and `list-scrolled`, with synthetic apps, texts and generated logos, reviewed by eye. The drawer native test passes: 104 cases, 4 surfaces, 0 rebuilds, idle delta 0/0.
- C6: workspace 310 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU output byte-identical to the accepted spring release in 8/8 cases.

Departure from the design text: app logos are cached for the whole process, not once per load, so change events do not re-read logos.

Not tested automatically: reading real notifications, change events reaching this process, real logos, and clear all against Windows. All owner-run.

Release: target/notification-list-release/release/Awl-Rust-Dev.exe, SHA-256 20E68FBC40D31451E3B2EB33BD4CA9BCF22454C471F61A08FAC20BA433797939.

# Checkpoint 3: delete one, swipe and fall motion, clear-button overlap — 2026-12-02

Owner:
- "clicking the arrows to expand each card … can make it overshoot and end up clipping with … the clear all notification buttons."
- "when you expand each card, it has a smaller delete button in it to remove that notification, that one alone."
- "clearing notifications don't just disappear, have a swipe away, … to the side if it's a single one. If it is all, … it falls out of view."

## Design

Overlap fix (a bug):
- Cause: the scroll limit was 0 whenever the cards fit in the viewport, even if the last card's bottom sat under the floating clear button.
- Fix: whenever the button shows, the list can scroll until its last card ends `CLEAR_INSET` above the button.

Delete one:
- Each entry line in an expanded card gets a small round delete button (20×20, Fluent "Cancel" glyph, 9 px) at the right end of its title line. The title is cut before it.
- Collapsed cards have no delete buttons.
- A click removes only that notification: from Awl after the swipe, and from Windows (`RemoveNotification(id)`) when the swipe ends.

Swipe (single delete):
- Phase 1: the line slides right by the viewport width and fades out (ease-in cubic, 0.20 s).
- Phase 2: its height collapses to 0 (ease-out cubic, 0.14 s), so the lines below close up.
- If it is the card's last entry, the whole card slides and then collapses, including the gap below it.

Fall (clear all):
- Every card falls with gravity (offset = 1.8 × viewport height × u², u = time since its start / 0.5 s) and fades out over its first 0.35 s.
- Cards start 0.04 s apart, newest first, with the total stagger capped at 0.2 s. The clear button fades with them.
- When the last card has left the viewport (≤ 0.7 s), the list empties and Windows' `ClearNotifications` runs.
- List input is ignored while cards fall.

Event-driven: the motion runs only while it is active. It advances once per frame through the shared drawer state; at rest no frames are scheduled. A reload during a motion keeps the motion; the removed entries are filtered out until Windows confirms.

## Acceptance gates (frozen before measuring)

D1. Overlap: for every expansion state of a fixture, at scales 1, 1.25, 1.5 and 2, at max scroll no card rect overlaps the clear button; this includes lists that fit the viewport. Lists without a clear button keep max scroll 0 when they fit.
D2. Delete hits:
  - Expanded cards have one delete rect per entry, inside the card, to the right of the title text area and not overlapping the badge.
  - Collapsed cards have none.
  - Each delete hit maps to (card, entry).
  - Badge and clear hits are unchanged.
D3. Swipe motion (core, pure):
  - Line offset 0 → viewport width with alpha 1 → 0 over phase 1.
  - Height factor 1 → 0 over phase 2. Lines below move up monotonically and end exactly where a layout without that entry puts them.
  - A card's last entry slides and collapses the whole card the same way.
  - Settles in 0.34 s and is then inactive.
D4. Fall motion (core, pure):
  - Card offsets grow monotonically. The stagger order is newest first and capped at 0.2 s.
  - Every card is outside the viewport when the motion ends (≤ 0.7 s). Alpha is non-increasing.
D5. App wiring, fake devices:
  - A delete click starts one swipe; the fake remove is called once, with that id, only after the swipe ends.
  - Clear all calls the fake clear once, after the fall ends, then the list is empty.
  - Input during the fall does nothing.
  - A reload mid-swipe does not resurrect the entry.
  - At rest the shared advance reports inactive.
D6. Native preview: synthetic exports of an expanded card with delete buttons, a mid-swipe frame and a mid-fall frame, reviewed by eye. The drawer native test still passes with its idle check.
D7. Unchanged gates: workspace tests and fmt; app-search native 2/2; identity CPU 8/8 and GPU identical to the accepted spring release; a fresh release.

## Checkpoint 3 result — 2026-12-02

All gates pass.
- D1: `max_scroll_clears_the_button_for_every_expansion`. All 8 expansion combinations at 4 scales, plus a list that fits the viewport but reaches under the button. This is the overlap fix.
- D2: `delete_buttons_only_when_expanded_and_hit_exactly`.
- D3: `swipe_slides_fades_then_closes_the_gap`.
- D4: `fall_staggers_accelerates_and_leaves_the_viewport`.
- D5: `delete_swipes_then_removes_and_clear_all_falls_then_clears`, fake devices only. Checkpoint 2's C3 test now waits for the fall before expecting the clear. That is the behaviour the owner asked for; no threshold changed.
- D6: exports `list-delete`, `list-swipe` and `list-fall` (synthetic), reviewed by eye. Drawer native test: 110 cases, 4 surfaces, 0 rebuilds, idle delta 0/0.
  - Review finding: in the first fall frame, the top card (which starts first, as frozen in D4) fell into the cards below and drew over them.
  - Fix, within the frozen gates: a falling card pushes the cards below it along, so the stack falls without overlap. The new test `falling_cards_never_overlap` covers it; the D4 checks are unchanged.
- D7: workspace 316 passed, 0 failed, 110 ignored; fmt clean; app-search native 2/2. Identity CPU 8/8; GPU output byte-identical to the accepted spring release in 8/8 cases.

Not tested automatically: removing a real notification, and how the motion feels on screen. Both are owner-run.

Release: target/notification-motion-release/release/Awl-Rust-Dev.exe, SHA-256 3C96DCECC78CECB49E1FAE89C5CC657177A7EE30C3DF750FAD6A59166F26E739.
