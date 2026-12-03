# System configuration feasibility — 2026-11-30

Research only; no setting was changed or hardware capability claimed on this machine. The future panel remains useful without package identity. A Settings shortcut is an explicit Open settings button/chevron, never a toggle, slider or On/Off indicator pretending to know system state.

## Native controls versus Settings actions

The table is the proposed first configuration checkpoint, not implemented behavior. "Settings" means leave editing to Windows; it does not assert no native API could ever be written. The URI mappings come from Microsoft's [Settings reference](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings); page availability varies by OS/hardware/SKU.

| Setting | Inline/native feasibility and initial action | Matching Settings URI |
| --- | --- | --- |
| Wi-Fi | Existing native read. Radio.GetRadiosAsync/StateChanged and permission-gated SetStateAsync can support a radio toggle; WLAN APIs are needed for network selection. Checkpoint1 attempts inline radio toggle after explicit consent/access request, confirmed by StateChanged; Settings fallback on rejection. No capability added to the identity spike. | ms-settings:network-wifi |
| Bluetooth | Existing native read. Radio.State/StateChanged/SetStateAsync can control the radio subject to permission. Checkpoint1 attempts inline radio toggle with permission and StateChanged confirmation; Settings fallback. Pairing/device management stays Settings. | ms-settings:bluetooth |
| Battery | Existing PowerManager status/percentage/events inline; no battery On/Off control. Editing Settings. | ms-settings:batterysaver |
| Power | Read supply/energy state inline; power policy editing Settings. Existing power actions keep their separate explicit/hold behavior. | ms-settings:powersleep |
| Volume/sound | Existing IAudioEndpointVolume scalar/mute and endpoint notifications support inline controls. Advanced routing/device setup Settings. | ms-settings:sound |
| Brightness | Existing WMI brightness query/WmiSetBrightness for supported monitors; show unknown/unavailable instead of a fake level. Other display setup Settings. | ms-settings:display |
| Mobile hotspot | Native API possible: NetworkOperatorTetheringManager capability/state/start/stop, subject to wiFiControl and policy. Initial checkpoint Settings; notification identity approval does not add wiFiControl. | ms-settings:network-mobilehotspot |
| Cellular/data | RadioKind.MobileBroadband can identify a radio; WWAN/PnP enumeration needed for reliable hardware presence. Plan/data/SIM changes Settings; no unapproved cellular control capability. | ms-settings:network-cellular |
| Airplane mode | Settings; toggling each known radio is not an accurate global airplane-mode implementation. | ms-settings:network-airplanemode |
| Ethernet | NetworkInformation/adapter read possible; IP/DNS editing Settings. | ms-settings:network-ethernet |
| VPN | Settings; do not capture credentials or pretend a generic profile switch exists. | ms-settings:network-vpn |
| Proxy | Settings. | ms-settings:network-proxy |
| Casting/connected devices | Initial action opens connected-device setup, explicitly labeled. This is NOT an inline cast-target picker and must not pretend to start casting. | ms-settings:connecteddevices |
| Wireless projection receiver | Initial action is Projecting to this PC setup; distinguish from outgoing display layout. | ms-settings:project |
| Outgoing projection/display layout | Initial action opens display layout; no automatic DisplaySwitch/SetDisplayConfig call. | ms-settings:display |
| Displays | Settings; read monitor information remains separate from changing configuration. | ms-settings:display |
| Night light | Settings; no registry/private implementation toggle. | ms-settings:nightlight |
| Storage | Settings; no deletion/cleanup triggered by a shortcut. | ms-settings:storagesense |
| Nearby sharing/shared experiences | Initial Settings action, not a simulated sender/receiver switch. | ms-settings:crossdevice |
| Notifications | Windows configuration via Settings. Awl's later feed off switch only pauses its own listener and clears owned memory. | ms-settings:notifications |
| Do not disturb | Settings, not UserNotificationListener (that listener does not control global DND). | ms-settings:notifications |
| Accessibility | Settings, initially accessibility display overview; individual controls require separate supported API work. | ms-settings:easeofaccess-display |
| Camera privacy | Settings; do not open a camera to determine availability. | ms-settings:privacy-webcam |
| Microphone privacy | Settings; do not record audio to determine availability. | ms-settings:privacy-microphone |
| Location privacy | Settings; no coordinate requests for status. | ms-settings:privacy-location |
| Printers | Settings. | ms-settings:printers |
| Other devices | Settings. | ms-settings:connecteddevices |
| Mouse | Settings. | ms-settings:mousetouchpad |
| Touchpad | Settings; this page is hardware-dependent. | ms-settings:devices-touchpad |
| Keyboard/typing | Settings. | ms-settings:typing |
| Language | Settings. | ms-settings:regionlanguage |
| Date/time | Existing clock read; editing Settings. | ms-settings:dateandtime |
| Personalization | Settings, initial background page. | ms-settings:personalization-background |
| Applications | Settings. | ms-settings:appsfeatures |
| Default applications | Settings. | ms-settings:defaultapps |
| Accounts | Settings, your-info page; no account identifiers copied into the panel/logs. | ms-settings:yourinfo |
| Windows Update | Settings; opening does not itself request installation/reboot. | ms-settings:windowsupdate |
| All settings | Explicit Settings root. | ms-settings: |

Native API evidence:

- [Radio control](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio.setstateasync?view=winrt-26100): permission/policy/hardware can reject a request; confirm actual StateChanged rather than reporting success as On. Read/enumeration and editing are distinct.
- [RadioKind](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radiokind?view=winrt-26100) includes mobile broadband; no active cellular profile is not proof of absent modem hardware.
- [Tethering API](https://learn.microsoft.com/en-us/uwp/api/windows.networking.networkoperators.networkoperatortetheringmanager?view=winrt-26100) and [StartTetheringAsync capability](https://learn.microsoft.com/en-us/uwp/api/windows.networking.networkoperators.networkoperatortetheringmanager.starttetheringasync?view=winrt-28000) show native hotspot control is possible but conditional, not already authorized/implemented by adding notification identity.
- [PowerManager](https://learn.microsoft.com/en-us/uwp/api/windows.system.power.powermanager?view=winrt-26100), [endpoint volume](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudioendpointvolume), and [WMI brightness methods](https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmimonitorbrightnessmethods) support the existing read/control paths.

## Checkpoint1 radio amendment — approved 2026-11-30

Attempt inline Wi-Fi/Bluetooth from the normal unpackaged Win32 process using Windows.Devices.Radios. Enumeration/read is separate from mutation. On an explicit user toggle, request access from a valid interactive context; Windows may show consent, allow, or reject by user/system/policy. Do not request at startup, retry automatically, or assume notification-package identity grants radio permission. Call SetStateAsync only after Allowed and only for the selected radio kind. Allowed queues a request; actual matching StateChanged confirms success. No optimistic On/Off display. A finite one-shot confirmation timeout, error, disabled radio, removal or denial leaves the actual/unknown state intact and offers the matching explicit Open settings action. No polling or automatic global-airplane-mode behavior.

Unpackaged consent/control acceptance is not guaranteed by the API documentation and has not been tested here. If that process is rejected, fallback must work while the shell remains fully standalone. No extra package/device capability is silently added. Native permission rules: [RequestAccessAsync](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio.requestaccessasync?view=winrt-26100) and [SetStateAsync](https://learn.microsoft.com/en-us/uwp/api/windows.devices.radios.radio.setstateasync?view=winrt-26100).

HARD RULE: no automated test ever changes a real radio, hotspot, airplane mode or ANY device setting. All action, consent/rejection, StateChanged, timeout, removal, fallback and drawer-arbitration tests use fakes. Do not instantiate a real mutating backend in synthetic/native fixture tests. Real toggles and all device writes are owner-run only. This rule now stands in AGENTS.md. Other configuration entries may begin as Settings actions; existing slim audio/brightness behavior is retained, with its tests synthetic/fake only.

## Hardware support and state model

Keep capability, operating state and permission separate. Supported + Off is not Unsupported. Disconnected is not Off. Denied/disabled-by-policy is not absent hardware. Unknown is shown honestly after API failure, denied/incomplete enumeration, timeout or missing provider. A Settings URI resolving or opening is not a hardware support test.

- Wi-Fi/Bluetooth: successful complete radio/adapter/device enumeration and explicit state; subscribe to supported radio/device/network events. Do not infer absence from a failed query or a disconnected network.
- Cellular: combine mobile-broadband radio and native WWAN/PnP interface/device evidence. Only a successful authoritative enumeration that establishes no device permits Unsupported. No connection profile alone leaves capability Unknown, not Unsupported.
- Hotspot: require an eligible adapter/profile plus TetheringCapability; distinguish policy restrictions and missing network/profile from absent Wi-Fi hardware. Start success must be followed by actual operational state, not an optimistic switch.
- Battery: explicit NotPresent is Unsupported/absent; percentage zero is a real empty battery; a failed power query is Unknown.
- Brightness: successful supported monitor-provider result enables the inline slider. A missing/failed WMI provider may mean unsupported by this control path, not absent monitor or level zero. Do not silently add DDC/CI, dependencies or display writes.
- Sound: missing default endpoint is Unavailable; failed enumeration Unknown; mute/zero are real states. Device insertion/removal callbacks refresh capability.
- Cast/projection: Settings actions do not claim availability or connection state. Miracast/receiver/driver capability needs a later supported probe; unsupported/unknown must not become a pretend toggle.
- Touchpad/camera/microphone/other optional devices: read-only device enumeration only. Unknown/absent states do not require activating the device. Privacy/policy blocks are distinct.

Unsupported optional options are hidden from enabled assignments or shown disabled with the reason. Unknown options have no enabled stateful control; an explicit Settings action can remain available. A selected optional slot that becomes unavailable stays identifiable with its state, rather than silently remapping the owner's choice.

## Three saved slots

Proposed bounded schema: exactly three allowlisted enum IDs, at most 4 KiB read. No arbitrary strings/URIs/commands from preferences; map IDs to fixed actions in code. Missing, malformed, oversized, wrong-length or unknown-ID files fall back to Wi-Fi/Bluetooth/Battery. Save in the existing Awl-Rust-Dev data folder without changing installer/data scope. Preserve the three slot order and update icon/detail/action together; synthetic tests cover every assignment, restart and capability transition. No telemetry or search history. Exact schema and new native gates must be frozen before implementation measurements; no settings code has been written here.
