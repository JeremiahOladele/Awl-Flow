//! On-demand native volume/monitor brightness. Coalesces slider writes off the UI thread.
use std::sync::{Arc, Condvar, Mutex};
use windows::{
    Win32::{
        Devices::Display::*,
        Foundation::*,
        Graphics::Gdi::*,
        Media::Audio::{Endpoints::*, *},
        System::{Com::*, Rpc::*, Variant::*, Wmi::*},
    },
    core::*,
};
#[derive(Clone, Debug, Default)]
pub struct Levels {
    pub values: [Option<u8>; 2],
    pub errors: Vec<String>,
}
#[derive(Default)]
struct Pending {
    generation: u64,
    refresh: bool,
    values: [Option<u8>; 2],
    stop: bool,
}
pub struct Worker {
    shared: Arc<(Mutex<Pending>, Condvar)>,
    latest: Arc<Mutex<Option<Levels>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    pub fn new(monitor: crate::Monitor) -> std::io::Result<Self> {
        let shared = Arc::new((Mutex::new(Pending::default()), Condvar::new()));
        let latest = Arc::new(Mutex::new(None));
        let state = shared.clone();
        let output = latest.clone();
        let owner = crate::wallpaper::thread_id();
        let thread = std::thread::Builder::new()
            .name("awl-level-controls".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                let mut backend = None;
                loop {
                    let (lock, condition) = &*state;
                    let mut pending = lock.lock().unwrap_or_else(|e| e.into_inner());
                    while !pending.stop && !pending.refresh && pending.values == [None, None] {
                        pending = condition.wait(pending).unwrap_or_else(|e| e.into_inner());
                    }
                    if pending.stop {
                        break;
                    }
                    let refresh = std::mem::take(&mut pending.refresh);
                    let values = std::mem::take(&mut pending.values);
                    let generation = pending.generation;
                    drop(pending);
                    if backend.is_none() || refresh {
                        backend = Some(Backend::new(&monitor));
                    }
                    let backend = backend.as_mut().unwrap();
                    let mut errors = Vec::new();
                    for (lane, value) in values.into_iter().enumerate() {
                        if let Some(value) = value {
                            if let Err(error) = backend.set(lane, value) {
                                errors.push(format!(
                                    "{}: {error}",
                                    if lane == 0 { "volume" } else { "brightness" }
                                ));
                                backend.values[lane] = None;
                            }
                        }
                    }
                    errors.extend(backend.errors.drain(..));
                    let pending = lock.lock().unwrap_or_else(|e| e.into_inner());
                    if pending.generation == generation && !pending.stop {
                        *output.lock().unwrap_or_else(|e| e.into_inner()) = Some(Levels {
                            values: backend.values,
                            errors,
                        });
                        crate::wallpaper::wake(owner);
                    }
                }
                drop(backend);
                unsafe {
                    CoUninitialize();
                }
            })?;
        Ok(Self {
            shared,
            latest,
            thread: Some(thread),
        })
    }
    pub fn refresh(&self) {
        let mut p = self.shared.0.lock().unwrap_or_else(|e| e.into_inner());
        p.refresh = true;
        p.generation += 1;
        *self.latest.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.shared.1.notify_one();
    }
    pub fn set(&self, lane: usize, value: u8) {
        if lane < 2 {
            let mut p = self.shared.0.lock().unwrap_or_else(|e| e.into_inner());
            p.values[lane] = Some(value.min(100));
            p.generation += 1;
            *self.latest.lock().unwrap_or_else(|e| e.into_inner()) = None;
            self.shared.1.notify_one();
        }
    }
    pub fn take(&self) -> Option<Levels> {
        self.latest.lock().ok()?.take()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let mut p = self.shared.0.lock().unwrap_or_else(|e| e.into_inner());
        p.stop = true;
        self.shared.1.notify_one();
        drop(p);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
struct Backend {
    audio: Option<IAudioEndpointVolume>,
    brightness: Option<Brightness>,
    values: [Option<u8>; 2],
    errors: Vec<String>,
}
impl Backend {
    fn new(monitor: &crate::Monitor) -> Self {
        let mut errors = Vec::new();
        let audio = (|| unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let endpoint = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            endpoint.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
        })();
        let audio = audio
            .map_err(|e: Error| errors.push(format!("volume: {e}")))
            .ok();
        let volume = audio.as_ref().and_then(|a| unsafe {
            if a.GetMute().ok()?.as_bool() {
                Some(0)
            } else {
                a.GetMasterVolumeLevelScalar()
                    .ok()
                    .map(|v| (v * 100.).round().clamp(0., 100.) as u8)
            }
        });
        let brightness = Brightness::new(monitor)
            .map_err(|e| errors.push(format!("brightness: {e}")))
            .ok();
        let value = brightness.as_ref().map(Brightness::value);
        Self {
            audio,
            brightness,
            values: [volume, value],
            errors,
        }
    }
    fn set(&mut self, lane: usize, value: u8) -> Result<()> {
        let value = value.min(100);
        if lane == 0 {
            let audio = self
                .audio
                .as_ref()
                .ok_or_else(|| Error::new(E_FAIL, "No default audio endpoint"))?;
            unsafe {
                audio.SetMasterVolumeLevelScalar(value as f32 / 100., std::ptr::null())?;
                audio.SetMute(value == 0, std::ptr::null())?;
            }
        } else {
            self.brightness
                .as_mut()
                .ok_or_else(|| Error::new(E_NOTIMPL, "Monitor brightness is unavailable"))?
                .set(value)?;
        }
        self.values[lane] = Some(value);
        Ok(())
    }
}
enum Brightness {
    Ddc {
        handles: Vec<PHYSICAL_MONITOR>,
        selected: usize,
        min: u32,
        max: u32,
        value: u8,
    },
    Wmi {
        service: IWbemServices,
        method: IWbemClassObject,
        path: BSTR,
        value: u8,
    },
}
impl Brightness {
    fn value(&self) -> u8 {
        match self {
            Self::Ddc { value, .. } | Self::Wmi { value, .. } => *value,
        }
    }
    fn new(monitor: &crate::Monitor) -> Result<Self> {
        unsafe {
            let b = monitor.bounds;
            let hmon = MonitorFromPoint(
                POINT {
                    x: b.x + b.width / 2,
                    y: b.y + b.height / 2,
                },
                MONITOR_DEFAULTTONULL,
            );
            let mut count = 0;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_ok()
                && count > 0
                && count <= 8
            {
                let mut handles = vec![PHYSICAL_MONITOR::default(); count as usize];
                if GetPhysicalMonitorsFromHMONITOR(hmon, &mut handles).is_ok() {
                    for (selected, h) in handles.iter().enumerate() {
                        let (mut min, mut cur, mut max) = (0, 0, 0);
                        if GetMonitorBrightness(h.hPhysicalMonitor, &mut min, &mut cur, &mut max)
                            != 0
                            && max > min
                        {
                            let value =
                                ((cur - min) as f32 / (max - min) as f32 * 100.).round() as u8;
                            return Ok(Self::Ddc {
                                handles,
                                selected,
                                min,
                                max,
                                value,
                            });
                        }
                    }
                    let _ = DestroyPhysicalMonitors(&handles);
                }
            }
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let service = locator.ConnectServer(
                &BSTR::from("ROOT\\WMI"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            )?;
            CoSetProxyBlanket(
                &service,
                RPC_C_AUTHN_WINNT,
                RPC_C_AUTHZ_NONE,
                None,
                RPC_C_AUTHN_LEVEL_CALL,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            )?;
            let query = service.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT * FROM WmiMonitorBrightness WHERE Active=TRUE"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )?;
            let mut device = DISPLAY_DEVICEW::default();
            device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let name: Vec<_> = monitor.name.encode_utf16().chain(Some(0)).collect();
            if !EnumDisplayDevicesW(PCWSTR(name.as_ptr()), 0, &mut device, 0).as_bool() {
                return Err(Error::new(E_FAIL, "Monitor identity unavailable"));
            }
            let n = device
                .DeviceID
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(device.DeviceID.len());
            let identity = String::from_utf16_lossy(&device.DeviceID[..n]).to_uppercase();
            let hardware = identity
                .split('\\')
                .nth(1)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::new(E_FAIL, "Monitor hardware identity unavailable"))?;
            let mut matches = Vec::new();
            loop {
                let mut objects = [None];
                let mut count = 0;
                query.Next(1000, &mut objects, &mut count).ok()?;
                if count == 0 {
                    break;
                }
                let row = objects[0].take().unwrap();
                let instance = get(&row, w!("InstanceName"))?.text()?;
                if instance
                    .to_uppercase()
                    .starts_with(&format!("DISPLAY\\{hardware}\\"))
                {
                    matches.push((
                        instance,
                        get(&row, w!("CurrentBrightness"))?.number()? as u8,
                    ));
                }
            }
            if matches.len() != 1 {
                return Err(Error::new(
                    E_NOTIMPL,
                    "No unambiguous brightness control for this monitor",
                ));
            }
            let (instance, value) = matches.remove(0);
            let methods = service.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )?;
            let mut path = None;
            loop {
                let mut objects = [None];
                let mut count = 0;
                methods.Next(1000, &mut objects, &mut count).ok()?;
                if count == 0 {
                    break;
                }
                let row = objects[0].take().unwrap();
                if get(&row, w!("InstanceName"))?
                    .text()?
                    .eq_ignore_ascii_case(&instance)
                {
                    path = Some(BSTR::from(get(&row, w!("__PATH"))?.text()?));
                    break;
                }
            }
            let mut class = None;
            service.GetObject(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                WBEM_GENERIC_FLAG_TYPE(0),
                None,
                Some(&mut class),
                None,
            )?;
            let mut signature = None;
            class.unwrap().GetMethod(
                w!("WmiSetBrightness"),
                0,
                &mut signature,
                std::ptr::null_mut(),
            )?;
            Ok(Self::Wmi {
                service,
                method: signature
                    .ok_or_else(|| Error::new(E_FAIL, "Brightness method unavailable"))?,
                path: path.ok_or_else(|| Error::new(E_FAIL, "Brightness instance unavailable"))?,
                value,
            })
        }
    }
    fn set(&mut self, level: u8) -> Result<()> {
        unsafe {
            match self {
                Self::Ddc {
                    handles,
                    selected,
                    min,
                    max,
                    value,
                } => {
                    let native = *min + ((*max - *min) as f32 * level as f32 / 100.).round() as u32;
                    if SetMonitorBrightness(handles[*selected].hPhysicalMonitor, native) == 0 {
                        return Err(Error::from_thread());
                    }
                    *value = level;
                }
                Self::Wmi {
                    service,
                    method,
                    path,
                    value,
                } => {
                    let input = method.SpawnInstance(0)?;
                    let mut timeout = Value::text_value("0");
                    let mut brightness = Value::byte(level);
                    input.Put(w!("Timeout"), 0, &mut timeout.0, 0)?;
                    input.Put(w!("Brightness"), 0, &mut brightness.0, 0)?;
                    let mut result = None;
                    service.ExecMethod(
                        path,
                        &BSTR::from("WmiSetBrightness"),
                        WBEM_GENERIC_FLAG_TYPE(0),
                        None,
                        &input,
                        Some(&mut result),
                        None,
                    )?;
                    if let Some(result) = result {
                        if get(&result, w!("ReturnValue"))?.number()? != 0 {
                            return Err(Error::new(E_FAIL, "Monitor rejected brightness"));
                        }
                    }
                    *value = level;
                }
            }
            Ok(())
        }
    }
}
impl Drop for Brightness {
    fn drop(&mut self) {
        if let Self::Ddc { handles, .. } = self {
            unsafe {
                let _ = DestroyPhysicalMonitors(handles);
            }
        }
    }
}
struct Value(VARIANT);
impl Drop for Value {
    fn drop(&mut self) {
        unsafe {
            let _ = VariantClear(&mut self.0);
        }
    }
}
impl Value {
    fn number(&self) -> Result<u32> {
        unsafe { VariantToUInt32(&self.0) }
    }
    fn text(&self) -> Result<String> {
        unsafe {
            if self.0.Anonymous.Anonymous.vt != VT_BSTR {
                return Err(Error::new(E_FAIL, "Expected monitor instance text"));
            }
            Ok(self.0.Anonymous.Anonymous.Anonymous.bstrVal.to_string())
        }
    }
    fn text_value(s: &str) -> Self {
        Self(VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_BSTR,
                    Anonymous: VARIANT_0_0_0 {
                        bstrVal: std::mem::ManuallyDrop::new(BSTR::from(s)),
                    },
                    ..Default::default()
                }),
            },
        })
    }
    fn byte(v: u8) -> Self {
        Self(VARIANT {
            Anonymous: VARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(VARIANT_0_0 {
                    vt: VT_UI1,
                    Anonymous: VARIANT_0_0_0 { bVal: v },
                    ..Default::default()
                }),
            },
        })
    }
}
fn get(object: &IWbemClassObject, name: PCWSTR) -> Result<Value> {
    let mut value = Value(VARIANT::default());
    unsafe {
        object.Get(name, 0, &mut value.0, None, None)?;
    }
    Ok(value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "read-only audio and selected-monitor capability probe; never sets levels"]
    fn native_levels_readonly_probe() {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        }
        for (i, monitor) in crate::monitors().unwrap().iter().enumerate() {
            let backend = Backend::new(monitor);
            println!(
                "levels monitor={i} volume={:?} brightness={:?} errors={:?} writes=0",
                backend.values[0], backend.values[1], backend.errors
            );
        }
        unsafe {
            CoUninitialize();
        }
    }
}
