# Right-edge system panel review draft — 2026-11-30

Status: owner approved WITH CONDITIONS on 2026-11-30, recorded in DECISIONS.md. Current authorized boundary is review-artifact preparation through step4, then stop before feature enabling/build/registration/access; no product implementation, new release, registration, certificate/trust or device-setting changes.

## Interaction

Keep the existing slim volume/brightness hover controls. Hold and pull left from their handle/background to draw a panel into the screen, approximately one third of that monitor's width, with 8 DIP top/bottom margins. It stays open after a committed pull; close or drag back to retract. Arbitrate horizontal drawer motion against vertical slider motion before sending device writes. Cancel/capture loss releases capture without changing device levels.

Exactly two tabs: Notifications and System configuration. Use the reference's compact grouped notification cards/count, without AI Assistant or News. Scrolling/paging keeps every entry reachable. Distinguish empty, loading, denied and unavailable states; never show mock events as a real feed.

The configuration tab starts with three slot selectors for the left sidebar, defaulting to Wi-Fi, Bluetooth and Battery. Select a slot, then choose its replacement from available settings. Icon, value, hover detail and action must follow the same setting identity. Persist only validated enum IDs in the Rust Dev data folder; bounded reads and malformed/missing-file defaults are required.

Include network/radio/power/sound/brightness, hotspot, cellular when supported, airplane mode, Ethernet, VPN/proxy, cast/connect, projection/displays/night light, storage, nearby sharing, notification/do-not-disturb, accessibility, camera/microphone/location privacy, printers/devices, input, language/time, personalization, apps/defaults, accounts, updates and All settings. Detect hardware support; unknown is distinct from off or unsupported. Existing native controls can operate inline; richer configuration pages should be explicitly marked as opening Windows Settings. Do not pretend settings shortcuts are stateful toggles.

## Approved sparse identity and staging

Sparse identity remains optional for the native product; no full installer, rendering/HWND/data-folder/installer-scope change. The review-only spike is Awl-Identity-Spike.exe in a physically separate sibling crate. Exact features need owner approval before enabling. Artifacts are prepared, unbuilt: IDENTITY_SPIKE_REVIEW.md contains actual manifest contents, source/artifact paths, exact owner command blocks, expected outputs, ACL capture/compare and validation limits. No registration/access/trust/policy/device changes. Current stop is after step4 artifact review, as requested.

Panel/settings work is now authorized independently of the pending spike; Notifications says access not enabled until spike success AND a later feed checkpoint. This supersedes the earlier UI-prerequisite sequencing. No UI work is started in this artifact-only turn; any failed spike still stops/reports. Feed contents remain bounded/ephemeral, never logged/persisted/transmitted; clear on close/revocation/off, NotificationChanged plus worker refresh, no polling/scraping/private DB.

Checkpoint1 attempts inline Wi-Fi/Bluetooth using permission-aware Windows.Devices.Radios, actual StateChanged confirmation and explicit Settings fallback when rejected/denied/unconfirmed. Other entries may start as Settings actions. The unpackaged process must remain useful when permission fails. Every mutating automated test uses a fake backend; NO automated test ever changes a real radio/hotspot/airplane mode/ANY device setting. Real changes are owner-run only. SYSTEM_CONFIGURATION_FEASIBILITY.md details this amendment, APIs, actions and state distinctions. Persistence uses bounded validated enum IDs/defaults.

## Frozen acceptance before implementation

- One rendered HWND per monitor; four attached content surfaces, stable identities, zero empty-root commits. Expand the existing right strip reservation, with no permanent fifth strip. Report rectangles/bytes before and after for closed/slim/drawer/detached states. Preserve B4 populated-swap invariants; freeze byte budget from the approved allocation before measurement.
- CPU f64 geometry drives paint, text clipping, input and reveal at every animation/drag step, including covering maximized/normal windows. No desktop-sized input superset.
- Test widths 640/800/1280/1600 DIP, heights 300/360/480/600/768/900/1080 DIP and 100/125/150/200% DPI: no overlapping/clipped controls, all entries reachable; preserve existing matrix assertions.
- Horizontal pull versus vertical slider, click, release off-target, cancel/capture loss and dismissal tested; horizontal/cancel gestures issue zero device writes.
- All supported choices assign to each slot; persistence/restart/invalid files tested; no sensitive contents in logs.
- Notification synthetic grouping/add/remove/bounds/access states tested; real read/dismiss and actual device changes remain owner-run. No permission prompt or real notification inspection during synthetic tests.
- Event-driven teardown and 10 s closed idle with zero presents/commits; no closed polling.
- Workspace/format, native input/lifecycle/idle, CPU8/GPU8 legacy identity and synthetic image review. Fresh offline release in a new target directory with exact CMD start line; preserve every earlier build.

## Handoff

Last completed: isolated review artifacts, feature inventory, matching manifest/namespace checks, SDK sanity, scripts/command parsing, PNG/Rustfmt validation and product Cargo hash comparison. No features enabled, build, registration or permission request. Current stop: after step4. Exact next step: owner reviews IDENTITY_SPIKE_REVIEW.md and approves or revises the nine Windows features before a later offline build. Registration/access remain separate owner-run approvals, not implied by feature approval. UI/settings can proceed independently in a later turn with no feed. Frozen acceptance above is unchanged. No new product release.

## Slice 1: core panel model — gates frozen 2026-12-01 before code or measurement

Owner authorized slice 1 only: pure `awl-core` model plus tests. No drawing, main-loop wiring, Windows radio backend, release or legacy run. Owner-run identity spike commands C–F are untouched. The checkpoint1 frozen acceptance above is unchanged and still applies to later slices.

Slice 1 must PASS all of:

1. Setting catalog: every entry in SYSTEM_CONFIGURATION_FEASIBILITY.md's table has a stable lowercase ID, label, kind and the exact Settings URI from that table. IDs are unique and round-trip. Only Wi-Fi and Bluetooth are inline toggles. Settings-only entries are never a toggle or level.
2. Slots: default Wi-Fi, Bluetooth, Battery. Every catalog entry assigns to each of the three slots. A setting already in another slot swaps with it, so the three slots stay distinct. Support is a three-way Supported/Unsupported/Unknown; only Unsupported is hidden from choices.
3. Persistence: a versioned text file of enum IDs. Missing file, malformed text, unknown ID, duplicate ID, wrong count and oversize (>4096 bytes, bounded read) each give defaults plus a distinct outcome. Save and load round-trip through an atomic temp+rename and leave no temp file. Tests write only under `target/`.
4. Gesture arbitration: undecided motion within the 6 DIP slop issues zero device writes. A leftward-dominant pull becomes a drawer drag with zero device writes for the whole gesture, including release. A vertical-dominant drag starting on a slider track becomes a slider drag. Cancel or capture loss restores the drawer's prior open/closed state with zero device writes. Release commits open at ≥35% pull progress; dragging the open drawer right by ≥35% closes it.
5. Drawer geometry (CPU f64): width is about one third of the monitor, at least 280 DIP and at most monitor width − 16. Top and bottom margins are 8 DIP. It is checked across widths 640/800/1280/1600 and heights 300/360/480/600/768/900/1080 DIP. Exactly two tabs. Configuration rows do not overlap and stay inside the drawer horizontally. A bounded scroll makes every row, and the three slot selectors, reachable at every size.
6. Radio toggle state machine against a fake backend: no request without a click and no automatic retry. Allowed → one SetState for the selected kind only. The displayed state is always the actual state, never optimistic. Matching StateChanged → confirmed. Denied, error or timeout → actual or unknown state kept, plus an Open settings fallback with the matching URI. The fake records every call; nothing touches a real radio.
7. Notifications model: the default state is NotEnabled. Loading, Empty, Denied, Unavailable and Ready are distinct. Synthetic add, remove and grouping by app keep newest first. Entries are capped at 256 with the oldest evicted. Clear empties everything. No notification text reaches Debug output used by logs (redacted Debug).
8. Existing workspace tests: none newly failing, compared with a baseline run at the slice-1 start. `cargo fmt --check` is clean.
