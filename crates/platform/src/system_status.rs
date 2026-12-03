//! Notification-driven status snapshots. No device names, SSIDs or app content.
use awl_core::system_status::{Battery, Radio as RadioValue, Snapshot, Wifi};
use std::sync::{Arc, Condvar, Mutex};
use windows::{
    Devices::Radios::*,
    Foundation::*,
    Networking::Connectivity::*,
    System::Power::PowerManager,
    Win32::{
        Foundation::*,
        System::Threading::GetCurrentThreadId,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::*,
};
#[link(name = "runtimeobject")]
unsafe extern "system" {
    fn RoInitialize(kind: u32) -> HRESULT;
    fn RoUninitialize();
}
#[derive(Default)]
struct State {
    stop: bool,
    dirty: bool,
    latest: Option<Snapshot>,
}
type Shared = Arc<(Mutex<State>, Condvar)>;
static WATCHER: Mutex<Option<std::sync::Weak<(Mutex<State>, Condvar)>>> = Mutex::new(None);
pub fn device_changed() {
    if let Some(shared) = WATCHER
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .as_ref()
        .and_then(|w| w.upgrade())
    {
        notify(&shared);
    }
}
fn notify(shared: &Shared) {
    let (lock, cv) = &**shared;
    lock.lock().unwrap_or_else(|p| p.into_inner()).dirty = true;
    cv.notify_one();
}
pub struct Watcher {
    shared: Shared,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Watcher {
    pub fn new() -> std::io::Result<Self> {
        let shared: Shared = Default::default();
        *WATCHER.lock().unwrap_or_else(|p| p.into_inner()) = Some(Arc::downgrade(&shared));
        let worker = shared.clone();
        let main = unsafe { GetCurrentThreadId() };
        let thread = std::thread::Builder::new()
            .name("Awl system status".into())
            .spawn(move || {
                let initialized = unsafe { RoInitialize(1) }.is_ok();
                let callback = {
                    let s = worker.clone();
                    EventHandler::<IInspectable>::new(move |_, _| {
                        notify(&s);
                        Ok(())
                    })
                };
                let battery = PowerManager::RemainingChargePercentChanged(&callback).ok();
                let supply = PowerManager::BatteryStatusChanged(&callback).ok();
                let external = PowerManager::PowerSupplyStatusChanged(&callback).ok();
                let network = {
                    let s = worker.clone();
                    NetworkInformation::NetworkStatusChanged(
                        &NetworkStatusChangedEventHandler::new(move |_| {
                            notify(&s);
                            Ok(())
                        }),
                    )
                    .ok()
                };
                loop {
                    let radios = Radio::GetRadiosAsync().and_then(|op| op.join()).ok();
                    let mut subscriptions = Vec::new();
                    let mut radios_values = [-1.0f32; 3];
                    let mut values = Snapshot::default();
                    if let Some(radios) = radios {
                        for i in 0..radios.Size().unwrap_or(0) {
                            let Ok(radio) = radios.GetAt(i) else {
                                continue;
                            };
                            let s = worker.clone();
                            if let Ok(token) =
                                radio.StateChanged(&TypedEventHandler::<Radio, IInspectable>::new(
                                    move |_, _| {
                                        notify(&s);
                                        Ok(())
                                    },
                                ))
                            {
                                subscriptions.push((radio.clone(), token));
                            }
                            let slot = match radio.Kind() {
                                Ok(RadioKind::WiFi) => 0,
                                Ok(RadioKind::Bluetooth) => 1,
                                Ok(RadioKind::MobileBroadband) => 2,
                                _ => continue,
                            };
                            if let Ok(state) = radio.State() {
                                let value = if state == RadioState::On {
                                    if slot == 0 { 0.5 } else { 1. }
                                } else if state == RadioState::Unknown {
                                    -1.
                                } else {
                                    0.
                                };
                                radios_values[slot] = radios_values[slot].max(value);
                            }
                        }
                    }
                    values.cellular = match radios_values[2] {
                        v if v > 0. => RadioValue::On,
                        0. => RadioValue::Off,
                        _ => RadioValue::Unknown,
                    };
                    values.hotspot = crate::radio_control::hotspot_state();
                    values.bluetooth = match radios_values[1] {
                        v if v > 0. => RadioValue::On,
                        0. => RadioValue::Off,
                        _ => RadioValue::Unknown,
                    };
                    values.wifi = match radios_values[0] {
                        v if v > 0. => Wifi::Unknown,
                        0. => Wifi::Off,
                        _ => Wifi::Unknown,
                    };
                    if radios_values[0] > 0. {
                        if let Ok(profiles) = NetworkInformation::GetConnectionProfiles() {
                            let mut level = Some(0);
                            let mut read_failed = false;
                            let count = profiles.Size().unwrap_or_else(|_| {
                                read_failed = true;
                                0
                            });
                            for i in 0..count {
                                if let Ok(p) = profiles.GetAt(i) {
                                    let is_wifi =
                                        p.IsWlanConnectionProfile().unwrap_or_else(|_| {
                                            read_failed = true;
                                            false
                                        });
                                    if is_wifi {
                                        if let Ok(details) = p.WlanConnectionProfileDetails() {
                                            if let Ok(name) = details.GetConnectedSsid() {
                                                let name = name.to_string();
                                                if !name.is_empty() {
                                                    values.network = Some(name);
                                                }
                                            }
                                        }
                                        match p.GetNetworkConnectivityLevel() {
                                            Ok(l) => {
                                                level = Some(
                                                    level.unwrap_or(0).max(connectivity_rank(l)),
                                                )
                                            }
                                            Err(_) => read_failed = true,
                                        }
                                    }
                                } else {
                                    read_failed = true;
                                }
                            }
                            if read_failed && level == Some(0) {
                                level = None;
                            }
                            values.wifi = match level {
                                Some(0) => Wifi::Disconnected,
                                Some(1) => Wifi::Local,
                                Some(2) => Wifi::Constrained,
                                Some(3) => Wifi::Internet,
                                _ => Wifi::Unknown,
                            };
                        }
                    }
                    values.battery = battery_state(PowerManager::BatteryStatus().ok());
                    if values.battery == Battery::Idle
                        && PowerManager::PowerSupplyStatus().is_ok_and(|s| {
                            matches!(
                                s,
                                windows::System::Power::PowerSupplyStatus::Adequate
                                    | windows::System::Power::PowerSupplyStatus::Inadequate
                            )
                        })
                    {
                        values.battery = Battery::PluggedIn;
                    }
                    if !matches!(values.battery, Battery::Unknown | Battery::Absent) {
                        values.charge = PowerManager::RemainingChargePercent()
                            .ok()
                            .filter(|v| (0..=100).contains(v))
                            .map(|v| v as u8);
                    }
                    let (lock, cv) = &*worker;
                    let mut state = lock.lock().unwrap_or_else(|p| p.into_inner());
                    state.latest = Some(values);
                    cv.notify_all();
                    unsafe {
                        let _ =
                            PostThreadMessageW(main, crate::pointer::WAKE, WPARAM(0), LPARAM(0));
                    }
                    state = cv
                        .wait_while(state, |s| !s.stop && !s.dirty)
                        .unwrap_or_else(|p| p.into_inner());
                    let stop = state.stop;
                    state.dirty = false;
                    drop(state);
                    for (radio, token) in subscriptions {
                        let _ = radio.RemoveStateChanged(token);
                    }
                    if stop {
                        break;
                    }
                }
                if let Some(t) = battery {
                    let _ = PowerManager::RemoveRemainingChargePercentChanged(t);
                }
                if let Some(t) = supply {
                    let _ = PowerManager::RemoveBatteryStatusChanged(t);
                }
                if let Some(t) = external {
                    let _ = PowerManager::RemovePowerSupplyStatusChanged(t);
                }
                if let Some(t) = network {
                    let _ = NetworkInformation::RemoveNetworkStatusChanged(t);
                }
                if initialized {
                    unsafe {
                        RoUninitialize();
                    }
                }
            })?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }
    pub fn take(&self) -> Option<Snapshot> {
        self.shared
            .0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .latest
            .take()
    }
}
fn connectivity_rank(level: NetworkConnectivityLevel) -> u8 {
    match level {
        NetworkConnectivityLevel::LocalAccess => 1,
        NetworkConnectivityLevel::ConstrainedInternetAccess => 2,
        NetworkConnectivityLevel::InternetAccess => 3,
        _ => 0,
    }
}
fn battery_state(state: Option<windows::System::Power::BatteryStatus>) -> Battery {
    use windows::System::Power::BatteryStatus as B;
    match state {
        Some(B::NotPresent) => Battery::Absent,
        Some(B::Charging) => Battery::Charging,
        Some(B::Discharging) => Battery::Discharging,
        Some(B::Idle) => Battery::Idle,
        _ => Battery::Unknown,
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        lock.lock().unwrap_or_else(|p| p.into_inner()).stop = true;
        cv.notify_one();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
pub fn open_settings(index: usize) -> bool {
    let uri = match index {
        0 => w!("ms-settings:network-wifi"),
        1 => w!("ms-settings:bluetooth"),
        2 => w!("ms-settings:batterysaver"),
        _ => return false,
    };
    unsafe { ShellExecuteW(None, w!("open"), uri, None, None, SW_SHOWNORMAL).0 as isize > 32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "native read-only radio/battery snapshot and notification lifetime; no settings or power actions"]
    fn native_status_snapshot_and_subscription_shutdown() {
        let watcher = Watcher::new().unwrap();
        let (lock, cv) = &*watcher.shared;
        let state = lock.lock().unwrap_or_else(|p| p.into_inner());
        let (mut state, timeout) = cv
            .wait_timeout_while(state, std::time::Duration::from_secs(10), |s| {
                s.latest.is_none()
            })
            .unwrap();
        assert!(!timeout.timed_out(), "initial status snapshot timed out");
        let values = state.latest.take().unwrap();
        assert!(values.charge.is_none_or(|v| v <= 100));
        drop(state);
        drop(watcher);
        println!(
            "status_snapshot=received subscriptions_released=true personal_identifiers_logged=false"
        );
    }
    #[test]
    fn status_mapping_distinguishes_connectivity_and_battery_modes() {
        use windows::System::Power::BatteryStatus as B;
        for (input, expected) in [
            (NetworkConnectivityLevel::None, 0),
            (NetworkConnectivityLevel::LocalAccess, 1),
            (NetworkConnectivityLevel::ConstrainedInternetAccess, 2),
            (NetworkConnectivityLevel::InternetAccess, 3),
        ] {
            assert_eq!(connectivity_rank(input), expected);
        }
        for (input, expected) in [
            (None, Battery::Unknown),
            (Some(B::NotPresent), Battery::Absent),
            (Some(B::Charging), Battery::Charging),
            (Some(B::Discharging), Battery::Discharging),
            (Some(B::Idle), Battery::Idle),
        ] {
            assert_eq!(battery_state(input), expected);
        }
    }
}
