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
