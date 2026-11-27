# Restart hold and richer status icons - 2026-11-21

Frozen before measurement: Restart requires the existing continuous three-second
captured hold, cancels on release/off-target/Escape/capture/focus loss and fires
once. Sleep stays click-only. System Settings hold rings are white; power-action
rings remain red. Notification-driven status distinguishes Wi-Fi unknown/off/
disconnected/local/constrained/internet, Bluetooth unknown/off/on (radio only),
and battery unknown/absent/discharging/charging/plugged-in with charge level.
No new dependencies, Windows features, HWNDs, polling or architecture changes.

Gates: hold once/cancel coverage including Restart; deterministic status mapping
checks; unchanged height/DPI reachability; workspace tests; explicit native status
snapshot/teardown, category and power motion/idle, 20 renderer recoveries; eight
legacy byte comparisons; format and fresh offline release. Synthetic icon/ring
preview reviewed before handoff. Never execute real power actions in tests.
Physical holds, hardware transitions and Settings remain owner acceptance.

## Implementation

Restart now starts the same captured Hold as Shutdown, ignores click/release
activation, and requests Restart only when the three-second timer completes.
Existing cancellation paths and finite scheduling are retained. Settings rings
use a white brush; Shutdown/Restart rings retain red.

The worker publishes a small typed snapshot instead of three overloaded floats.
Wi-Fi uses WLAN profiles and Windows connectivity levels; local access displays
an exclamation warning, constrained access adds a restriction marker, disconnected
uses a cross, off uses a slash, internet uses the normal glyph. Windows supplies
the connectivity judgment; Awl does not issue probes or log SSIDs. Bluetooth
shows radio on/off/unknown only, never claims a connected device.

Battery percentage still controls the fill. Charging adds a contrast-backed
lightning bolt; idle with confirmed external power adds a plug; absent uses a
slash and unavailable readings use a question mark. Idle without confirmed
external supply retains the plain battery shape. Power-supply notifications
refresh the snapshot and are removed during watcher shutdown. No polling,
new crates or Windows features were added.

Synthetic production-renderer review: target/status-icons-preview.png,
source exports target/status-icons-review/state-{0..5}.bgra. Inspected six
synthetic panels: no desktop capture/personal content. White Settings rings,
red Restart ring and state variants are visible. This is visual fixture evidence,
not live hardware or physical-input acceptance.

Files changed in this slice:
- apps/awl/src/main.rs
- crates/core/src/lib.rs
- crates/core/src/hold.rs
- crates/core/src/home_dock.rs
- crates/core/src/system_status.rs
- crates/platform/src/system_status.rs
- crates/platform/tests/dock_sections.rs
- crates/platform/tests/status_icons.rs
- crates/render/src/home.rs
- docs/STATUS_ICONS_REPORT.md
- docs/PROGRESS.md
- docs/DECISIONS.md

## Verification results

All frozen automated gates passed:
- Format check and fresh offline release build.
- 117 workspace tests, zero failures; 30 native/manual tests ignored by the
  default runner. Relevant native tests ran explicitly as listed below.
- Unchanged seven-height/four-scale status separation/reachability matrix.
- Restart included in three-second activation, once-only, cancel and restart
  progress checks; deterministic Windows connectivity/battery mapping passed.
- Native status snapshot received and subscriptions released cleanly.
- Native category/status: 230 updates, stable surfaces, zero rebuilds/empty
  commits. Marked ten-second idle: presents 924->924, commits 231->231.
- Native power/status: 216 updates, stable surfaces, zero rebuilds/empty
  commits. Marked ten-second idle: presents 868->868, commits 217->217.
- Existing Home fixture: 20/20 recoveries. Marked ten-second idle:
  presents 52->52, commits 13->13.
- Six synthetic icon/ring exports passed and preview was visually reviewed.
- Eight retained legacy raw images byte-identical using the fresh release;
  receipt includes its binary hash. No baselines changed.

Logs: target/status-icons-{workspace,status,category,power,recovery,review,
release,legacy}.log. Byte receipt: target/status-icons-legacy-eight/receipt.json.
Cargo's incremental hard-link warnings fell back to copying; checks passed.

Physical hold/cancel/outside-click behavior, real hardware changes and actual
Settings destinations remain owner-run. No real restart/shutdown/sleep was
invoked. Native fixtures do not close full-shell elevated idle/leak gates.
Running app and previous binaries were left alone. No Git commits made.

Close the previous Rust dev instance, then run from the repo:

```powershell
.\target\status-icons-build\release\Awl-Rust-Dev.exe --config config/awl.toml --log target/status-icons-owner.log
```
