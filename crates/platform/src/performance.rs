//! Machine-wide stats for the Performance panel (PERFORMANCE_PANEL.md).
//!
//! One worker thread samples once per second, and only while the panel is
//! visible; otherwise it waits on a condition variable (no polling, no
//! timers). Each sample is delivered with one wake. Nothing is logged here.
use awl_core::performance::{Drive, Stats, cpu_usage, rate};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{FILETIME, LUID},
        Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1},
        NetworkManagement::{
            IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2},
            Ndis::IfOperStatusUp,
        },
        System::{
            Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
            Threading::GetSystemTimes,
        },
    },
    core::w,
};

#[repr(C)]
#[derive(Default)]
struct MemoryStatus {
    length: u32,
    load: u32,
    total: u64,
    avail: u64,
    page_total: u64,
    page_avail: u64,
    virtual_total: u64,
    virtual_avail: u64,
    extended: u64,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
    fn GetLogicalDriveStringsW(length: u32, buffer: *mut u16) -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetDiskFreeSpaceExW(
        root: *const u16,
        available: *mut u64,
        total: *mut u64,
        free: *mut u64,
    ) -> i32;
}
#[repr(C)]
struct OpenAdapter {
    luid: LUID,
    adapter: u32,
}
#[repr(C)]
struct QueryAdapter {
    adapter: u32,
    kind: i32,
    data: *mut core::ffi::c_void,
    size: u32,
}
#[repr(C)]
struct CloseAdapter {
    adapter: u32,
}
/// D3DKMT_ADAPTER_PERFDATA.
#[repr(C)]
#[derive(Default)]
struct PerfData {
    physical_adapter_index: u32,
    memory_frequency: u64,
    max_memory_frequency: u64,
    max_memory_frequency_oc: u64,
    memory_bandwidth: u64,
    pcie_bandwidth: u64,
    fan_rpm: u32,
    power: u32,
    /// Deci-degrees Celsius.
    temperature: u32,
    power_state_override: u8,
}
const KMTQAITYPE_ADAPTERPERFDATA: i32 = 62;
#[link(name = "gdi32")]
unsafe extern "system" {
    fn D3DKMTOpenAdapterFromLuid(open: *mut OpenAdapter) -> i32;
    fn D3DKMTQueryAdapterInfo(query: *const QueryAdapter) -> i32;
    fn D3DKMTCloseAdapter(close: *const CloseAdapter) -> i32;
}

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}
fn system_times() -> Option<(u64, u64, u64)> {
    let (mut idle, mut kernel, mut user) = Default::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    Some((ticks(idle), ticks(kernel), ticks(user)))
}
fn cpu_name() -> String {
    let mut buffer = [0u16; 128];
    let mut size = (buffer.len() * 2) as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"),
            w!("ProcessorNameString"),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .is_ok();
    if !ok {
        return String::new();
    }
    let n = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..n])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
/// The hardware adapter with the most dedicated memory: name and LUID.
fn gpu_adapter() -> Option<(String, LUID)> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    let mut best: Option<(usize, String, LUID)> = None;
    for i in 0..8 {
        let Ok(adapter) = (unsafe { factory.EnumAdapters1(i) }) else {
            break;
        };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let n = desc
            .Description
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..n]);
        if best
            .as_ref()
            .is_none_or(|b| desc.DedicatedVideoMemory > b.0)
        {
            best = Some((desc.DedicatedVideoMemory, name, desc.AdapterLuid));
        }
    }
    best.map(|(_, name, luid)| (name, luid))
}
fn gpu_temperature(luid: LUID) -> Option<f32> {
    unsafe {
        let mut open = OpenAdapter { luid, adapter: 0 };
        if D3DKMTOpenAdapterFromLuid(&mut open) != 0 {
            return None;
        }
        let mut data = PerfData::default();
        let query = QueryAdapter {
            adapter: open.adapter,
            kind: KMTQAITYPE_ADAPTERPERFDATA,
            data: (&mut data as *mut PerfData).cast(),
            size: std::mem::size_of::<PerfData>() as u32,
        };
        let status = D3DKMTQueryAdapterInfo(&query);
        D3DKMTCloseAdapter(&CloseAdapter {
            adapter: open.adapter,
        });
        (status == 0 && data.temperature > 0 && data.temperature < 1500)
            .then(|| data.temperature as f32 / 10.)
    }
}
/// Busiest engine type (sum over its instances), 0..100.
pub fn gpu_busiest(engines: &[(String, f64)]) -> Option<f32> {
    let mut types: Vec<(&str, f64)> = Vec::new();
    for (name, value) in engines {
        let kind = name
            .rsplit("engtype_")
            .next()
            .filter(|_| name.contains("engtype_"))?;
        match types.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, sum)) => *sum += value,
            None => types.push((kind, *value)),
        }
    }
    types
        .iter()
        .map(|(_, v)| *v)
        .fold(None, |m: Option<f64>, v| Some(m.map_or(v, |m| m.max(v))))
        .map(|v| v.clamp(0., 100.) as f32)
}
fn memory() -> Option<(u64, u64)> {
    let mut status = MemoryStatus {
        length: std::mem::size_of::<MemoryStatus>() as u32,
        ..Default::default()
    };
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0)
        .then(|| (status.total.saturating_sub(status.avail), status.total))
}
fn drives() -> Vec<Drive> {
    let mut buffer = [0u16; 512];
    let n = unsafe { GetLogicalDriveStringsW(buffer.len() as u32, buffer.as_mut_ptr()) } as usize;
    let mut out = Vec::new();
    for root in buffer[..n.min(buffer.len())]
        .split(|c| *c == 0)
        .filter(|r| !r.is_empty())
    {
        let z: Vec<u16> = root.iter().copied().chain(Some(0)).collect();
        // DRIVE_FIXED
        if unsafe { GetDriveTypeW(z.as_ptr()) } != 3 {
            continue;
        }
        let (mut avail, mut total, mut free) = (0, 0, 0);
        if unsafe { GetDiskFreeSpaceExW(z.as_ptr(), &mut avail, &mut total, &mut free) } == 0
            || total == 0
        {
            continue;
        }
        let name = String::from_utf16_lossy(root)
            .trim_end_matches('\\')
            .to_owned();
        out.push(Drive {
            name,
            used: total.saturating_sub(free),
            total,
        });
        if out.len() >= 16 {
            break;
        }
    }
    out
}
/// Bytes received and sent since boot over up, non-loopback interfaces.
fn network_totals() -> Option<(u64, u64)> {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return None;
        }
        let rows =
            std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let mut totals = (0u64, 0u64);
        for row in rows {
            // IF_TYPE_SOFTWARE_LOOPBACK = 24; hardware interfaces only.
            // Bit 0 of the flags is HardwareInterface.
            let hardware = row.InterfaceAndOperStatusFlags._bitfield & 1 == 1;
            if row.OperStatus != IfOperStatusUp || row.Type == 24 || !hardware {
                continue;
            }
            totals.0 += row.InOctets;
            totals.1 += row.OutOctets;
        }
        FreeMibTable(table.cast());
        Some(totals)
    }
}

/// AWL_152: CPU use since `prev` (None the first time) and memory (used,
/// total bytes), without the full sampler. For extension scripts.
pub fn cpu_memory(prev: &mut Option<(u64, u64, u64)>) -> (Option<f32>, Option<(u64, u64)>) {
    let now = system_times();
    let cpu = match (*prev, now) {
        (Some(before), Some(now)) => cpu_usage(before, now),
        _ => None,
    };
    *prev = now;
    (cpu, memory())
}
/// Keeps previous counters between samples.
pub struct Sampler {
    started: bool,
    cpu_name: String,
    gpu: Option<(String, LUID)>,
    pdh: Option<crate::usage::Gpu>,
    times: Option<(u64, u64, u64)>,
    net: Option<((u64, u64), Instant)>,
}
impl Default for Sampler {
    fn default() -> Self {
        Self {
            started: false,
            cpu_name: String::new(),
            gpu: None,
            pdh: None,
            times: None,
            net: None,
        }
    }
}
impl Sampler {
    pub fn sample(&mut self) -> Stats {
        if !self.started {
            self.started = true;
            self.cpu_name = cpu_name();
            self.gpu = gpu_adapter();
            self.pdh = crate::usage::Gpu::new();
        }
        let now = system_times();
        let cpu = match (self.times, now) {
            (Some(before), Some(now)) => cpu_usage(before, now),
            _ => None,
        };
        self.times = now;
        let gpu = self
            .pdh
            .as_ref()
            .and_then(|p| p.engines())
            .and_then(|e| gpu_busiest(&e));
        let totals = network_totals();
        let at = Instant::now();
        let (down, up) = match (self.net, totals) {
            (Some((before, then)), Some(now)) => {
                let seconds = at.duration_since(then).as_secs_f64();
                (
                    Some(rate(before.0, now.0, seconds)),
                    Some(rate(before.1, now.1, seconds)),
                )
            }
            _ => (None, None),
        };
        self.net = totals.map(|t| (t, at));
        Stats {
            cpu_name: self.cpu_name.clone(),
            cpu,
            gpu_name: self.gpu.as_ref().map(|g| g.0.clone()).unwrap_or_default(),
            gpu,
            gpu_temp: self.gpu.as_ref().and_then(|g| gpu_temperature(g.1)),
            memory: memory(),
            drives: drives(),
            down,
            up,
            totals,
        }
    }
}

#[derive(Default)]
struct State {
    enabled: bool,
    stop: bool,
}
pub struct Worker {
    state: Arc<(Mutex<State>, Condvar)>,
    latest: Arc<Mutex<Option<Stats>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    pub fn new() -> std::io::Result<Self> {
        let mut sampler = Sampler::default();
        Self::with(move || sampler.sample(), crate::wallpaper::thread_id())
    }
    /// A worker around any sampler (tests use a fake); `wake` is the thread
    /// that is woken after each sample (0 = none).
    pub fn with(
        mut sample: impl FnMut() -> Stats + Send + 'static,
        wake: u32,
    ) -> std::io::Result<Self> {
        let state = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let latest = Arc::new(Mutex::new(None));
        let (shared, output) = (state.clone(), latest.clone());
        let thread = std::thread::Builder::new()
            .name("awl-performance".into())
            .spawn(move || {
                let mut due = Instant::now();
                loop {
                    let mut s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if s.stop {
                            return;
                        }
                        if !s.enabled {
                            s = shared.1.wait(s).unwrap_or_else(|e| e.into_inner());
                            due = Instant::now();
                            continue;
                        }
                        let now = Instant::now();
                        if now >= due {
                            break;
                        }
                        s = shared
                            .1
                            .wait_timeout(s, due - now)
                            .unwrap_or_else(|e| e.into_inner())
                            .0;
                    }
                    drop(s);
                    let stats = sample();
                    due = Instant::now() + Duration::from_secs(1);
                    *output.lock().unwrap_or_else(|e| e.into_inner()) = Some(stats);
                    if wake != 0 {
                        crate::wallpaper::wake(wake);
                    }
                }
            })?;
        Ok(Self {
            state,
            latest,
            thread: Some(thread),
        })
    }
    /// Sample only while the panel is visible.
    pub fn set_enabled(&self, on: bool) -> bool {
        let mut s = self.state.0.lock().unwrap_or_else(|e| e.into_inner());
        let changed = s.enabled != on;
        s.enabled = on;
        self.state.1.notify_one();
        changed
    }
    pub fn take(&self) -> Option<Stats> {
        self.latest.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.state.0.lock().unwrap_or_else(|e| e.into_inner()).stop = true;
        self.state.1.notify_one();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    /// PERFORMANCE_PANEL.md gate P3 (sampling only while visible) and the
    /// engine-type sum.
    #[test]
    fn samples_only_while_enabled_and_sums_engine_types() {
        let calls = Arc::new(AtomicU32::new(0));
        let counter = calls.clone();
        let worker = Worker::with(
            move || {
                counter.fetch_add(1, Ordering::SeqCst);
                Stats::default()
            },
            0,
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(calls.load(Ordering::SeqCst), 0, "nothing while closed");
        assert!(worker.set_enabled(true));
        std::thread::sleep(Duration::from_millis(1300));
        let open = calls.load(Ordering::SeqCst);
        assert!((1..=3).contains(&open), "about one per second, got {open}");
        assert!(worker.take().is_some());
        assert!(worker.set_enabled(false));
        std::thread::sleep(Duration::from_millis(100));
        let after = calls.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(1200));
        assert_eq!(calls.load(Ordering::SeqCst), after, "stops when closed");
        drop(worker);
        let engines = vec![
            ("pid_1_luid_0x1_phys_0_eng_0_engtype_3D".to_string(), 20.),
            ("pid_2_luid_0x1_phys_0_eng_0_engtype_3D".to_string(), 18.),
            (
                "pid_2_luid_0x1_phys_0_eng_3_engtype_VideoDecode".to_string(),
                30.,
            ),
        ];
        assert_eq!(gpu_busiest(&engines), Some(38.));
        assert_eq!(gpu_busiest(&[]), None);
        assert_eq!(gpu_busiest(&[("x_engtype_3D".into(), 250.)]), Some(100.));
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    /// Read-only native check: which values this machine provides. Prints
    /// availability only, never names or numbers.
    #[test]
    #[ignore = "native read-only sampling; prints availability booleans only"]
    fn native_sampler_reports_availability() {
        let _apartment = crate::Apartment::new();
        let mut s = Sampler::default();
        let first = s.sample();
        std::thread::sleep(Duration::from_millis(1100));
        let second = s.sample();
        println!(
            "PERF cpu_name={} cpu={} gpu_name={} gpu={} gpu_temp={} memory={} drives={} down={} totals={}",
            !second.cpu_name.is_empty(),
            second.cpu.is_some(),
            !second.gpu_name.is_empty(),
            second.gpu.is_some(),
            second.gpu_temp.is_some(),
            second.memory.is_some(),
            second.drives.len(),
            second.down.is_some(),
            first.totals.is_some()
        );
        assert!(second.cpu.is_some() && second.memory.is_some() && !second.drives.is_empty());
    }
}
