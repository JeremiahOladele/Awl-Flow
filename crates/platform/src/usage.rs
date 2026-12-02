//! Visible-detail-only process sampling. No identity strings leave this module.
use awl_core::usage::{Reading, percent};
use std::{
    sync::{Arc, Condvar, Mutex},
    time::{Duration, Instant},
};
use windows::Win32::{Foundation::*, System::Threading::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub pid: u32,
    pub born: u64,
}
fn time(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}
fn times(h: HANDLE) -> Option<(u64, u64)> {
    let (mut b, mut e, mut k, mut u) = Default::default();
    unsafe {
        GetProcessTimes(h, &mut b, &mut e, &mut k, &mut u).ok()?;
    }
    Some((time(b), time(k) + time(u)))
}
pub fn current() -> Option<Target> {
    Some(Target {
        pid: std::process::id(),
        born: times(unsafe { GetCurrentProcess() })?.0,
    })
}
#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    faults: u32,
    peak: usize,
    working: usize,
    peak_paged: usize,
    paged: usize,
    peak_nonpaged: usize,
    nonpaged: usize,
    pagefile: usize,
    peak_pagefile: usize,
    private: usize,
}
#[repr(C)]
#[derive(Default)]
struct Physical {
    size: u32,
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
    fn K32GetProcessMemoryInfo(h: HANDLE, memory: *mut Memory, size: u32) -> i32;
    fn GlobalMemoryStatusEx(memory: *mut Physical) -> i32;
}
#[repr(C)]
struct Value {
    status: u32,
    value: f64,
}
#[repr(C)]
struct Item {
    name: *const u16,
    value: Value,
}
#[link(name = "pdh")]
unsafe extern "system" {
    fn PdhOpenQueryW(source: *const u16, data: usize, query: *mut isize) -> u32;
    fn PdhAddEnglishCounterW(
        query: isize,
        path: *const u16,
        data: usize,
        counter: *mut isize,
    ) -> u32;
    fn PdhCollectQueryData(query: isize) -> u32;
    fn PdhGetFormattedCounterArrayW(
        counter: isize,
        format: u32,
        bytes: *mut u32,
        count: *mut u32,
        items: *mut Item,
    ) -> u32;
    fn PdhCloseQuery(query: isize) -> u32;
}
pub(crate) struct Gpu {
    query: isize,
    counter: isize,
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}
impl Gpu {
    pub(crate) fn new() -> Option<Self> {
        let mut s = Self {
            query: 0,
            counter: 0,
        };
        unsafe {
            if PdhOpenQueryW(std::ptr::null(), 0, &mut s.query) != 0 {
                return None;
            }
            let path: Vec<u16> = r"\GPU Engine(*)\Utilization Percentage"
                .encode_utf16()
                .chain(Some(0))
                .collect();
            if PdhAddEnglishCounterW(s.query, path.as_ptr(), 0, &mut s.counter) != 0 {
                return None;
            }
        }
        Some(s)
    }
    fn sample(&self) -> Option<Vec<(u32, f64)>> {
        Some(
            self.engines()?
                .into_iter()
                .filter_map(|(name, value)| engine_pid(&name).map(|pid| (pid, value)))
                .collect(),
        )
    }
    /// Every engine instance's utilization, by PDH instance name.
    pub(crate) fn engines(&self) -> Option<Vec<(String, f64)>> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0, 0);
            if PdhGetFormattedCounterArrayW(
                self.counter,
                0x200,
                &mut bytes,
                &mut count,
                std::ptr::null_mut(),
            ) != 0x800007D2
                || bytes == 0
                || bytes > 1024 * 1024
            {
                return None;
            }
            // Eight-byte aligned backing, including the PDH-owned instance strings.
            let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
            let capacity = buffer.len() * 8;
            if PdhGetFormattedCounterArrayW(
                self.counter,
                0x200,
                &mut bytes,
                &mut count,
                buffer.as_mut_ptr().cast(),
            ) != 0
                || count as usize > capacity / std::mem::size_of::<Item>()
            {
                return None;
            }
            let mut values = Vec::new();
            let begin = buffer.as_ptr() as usize;
            for item in std::slice::from_raw_parts(buffer.as_ptr().cast::<Item>(), count as usize) {
                let ptr = item.name as usize;
                if ptr < begin || ptr >= begin + capacity || ptr % 2 != 0 || item.value.status > 1 {
                    continue;
                }
                let text =
                    std::slice::from_raw_parts(item.name, ((begin + capacity - ptr) / 2).min(512));
                let n = text.iter().position(|c| *c == 0)?;
                let name = String::from_utf16_lossy(&text[..n]);
                if item.value.value.is_finite() {
                    values.push((name, item.value.value));
                }
            }
            Some(values)
        }
    }
}
fn engine_pid(s: &str) -> Option<u32> {
    s.strip_prefix("pid_")?.split('_').next()?.parse().ok()
}
struct Process {
    target: Target,
    previous: Option<(u64, Instant)>,
}
impl Process {
    fn sample(&mut self, gpu: Option<&[(u32, f64)]>) -> Reading {
        let mut reading = Reading::default();
        let Ok(h) = (unsafe {
            OpenProcess(
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                false,
                self.target.pid,
            )
        }) else {
            self.previous = None;
            return reading;
        };
        // Keep handle alive for the complete birth-validated sample.
        let result = (|| {
            let (born, cpu) = times(h)?;
            let mut exit = 0;
            if born != self.target.born
                || unsafe { GetExitCodeProcess(h, &mut exit) }.is_err()
                || exit != 259
            {
                self.previous = None;
                return None;
            }
            let now = Instant::now();
            if let Some((before, stamp)) = self.previous {
                reading.cpu = cpu.checked_sub(before).and_then(|delta| {
                    awl_core::usage::cpu(delta, now.duration_since(stamp).as_secs_f64(), unsafe {
                        GetActiveProcessorCount(0xffff)
                    })
                });
            }
            self.previous = Some((cpu, now));
            let mut memory = Memory {
                size: std::mem::size_of::<Memory>() as u32,
                ..Default::default()
            };
            let mut physical = Physical {
                size: std::mem::size_of::<Physical>() as u32,
                ..Default::default()
            };
            if unsafe { K32GetProcessMemoryInfo(h, &mut memory, memory.size) } != 0 {
                reading.mib = Some(memory.working as u64 / 1048576);
                if unsafe { GlobalMemoryStatusEx(&mut physical) } != 0 && physical.total > 0 {
                    reading.ram = percent(memory.working as f64 / physical.total as f64 * 100.);
                }
            }
            // No matching valid engine is unknown, not proof of zero GPU work.
            reading.gpu = gpu
                .and_then(|values| {
                    values
                        .iter()
                        .filter(|(pid, _)| *pid == self.target.pid)
                        .map(|(_, v)| *v)
                        .reduce(f64::max)
                })
                .and_then(percent);
            Some(())
        })();
        unsafe {
            let _ = CloseHandle(h);
        }
        if result.is_some() {
            reading
        } else {
            self.previous = None;
            Reading::default()
        }
    }
}
#[derive(Default)]
struct State {
    targets: Vec<Option<Target>>,
    stop: bool,
    generation: u64,
}
pub struct Worker {
    state: Arc<(Mutex<State>, Condvar)>,
    latest: Arc<Mutex<Option<(u64, Vec<Reading>)>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    pub fn new() -> std::io::Result<Self> {
        let state = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let latest = Arc::new(Mutex::new(None));
        let shared = state.clone();
        let output = latest.clone();
        let owner = crate::wallpaper::thread_id();
        let thread = std::thread::Builder::new()
            .name("awl-visible-usage".into())
            .spawn(move || {
                let mut processes: Vec<Option<Process>> = Vec::new();
                let mut gpu = None;
                let mut version = u64::MAX;
                let mut due = Instant::now();
                loop {
                    let mut s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                    while !s.stop {
                        if !s.targets.iter().any(Option::is_some) {
                            processes.clear();
                            version = u64::MAX;
                            if gpu.is_some() {
                                drop(s);
                                gpu = None;
                                s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                                continue;
                            }
                            s = shared.1.wait(s).unwrap_or_else(|e| e.into_inner());
                        } else if Instant::now() >= due {
                            break;
                        } else {
                            s = shared
                                .1
                                .wait_timeout(s, due.saturating_duration_since(Instant::now()))
                                .unwrap_or_else(|e| e.into_inner())
                                .0;
                        }
                    }
                    if s.stop {
                        break;
                    }
                    let changed = version != s.generation;
                    if changed {
                        processes = s
                            .targets
                            .iter()
                            .map(|t| {
                                t.map(|target| Process {
                                    target,
                                    previous: None,
                                })
                            })
                            .collect();
                        version = s.generation;
                    }
                    drop(s);
                    if changed || gpu.is_none() {
                        gpu = Gpu::new();
                    }
                    let engines = gpu.as_ref().and_then(Gpu::sample);
                    let readings = processes
                        .iter_mut()
                        .map(|p| {
                            p.as_mut()
                                .map_or_else(Reading::default, |p| p.sample(engines.as_deref()))
                        })
                        .collect();
                    due = Instant::now() + Duration::from_secs(1);
                    let s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
                    if !s.stop && s.generation == version {
                        *output.lock().unwrap_or_else(|e| e.into_inner()) =
                            Some((version, readings));
                        crate::wallpaper::wake(owner);
                    }
                }
            })?;
        Ok(Self {
            state,
            latest,
            thread: Some(thread),
        })
    }
    pub fn set(&self, mut targets: Vec<Option<Target>>) {
        targets.truncate(64);
        let mut s = self.state.0.lock().unwrap_or_else(|e| e.into_inner());
        if targets == s.targets {
            return;
        }
        s.targets = targets;
        s.generation = s.generation.wrapping_add(1);
        *self.latest.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.state.1.notify_one();
    }
    pub fn take(&self) -> Option<Vec<Reading>> {
        let s = self.state.0.lock().unwrap_or_else(|e| e.into_inner());
        let (generation, values) = self
            .latest
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()?;
        (generation == s.generation).then_some(values)
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.state.0.lock().unwrap_or_else(|e| e.into_inner()).stop = true;
        self.state.1.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_worker_coalesces_retargets_and_sleeps_when_closed() {
        let worker = Worker::new().unwrap();
        let target = current();
        worker.set(vec![target]);
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(values) = worker.take() {
                assert!(values[0].mib.is_some());
                break;
            }
            assert!(Instant::now() < deadline, "visible sample unavailable");
            std::thread::sleep(Duration::from_millis(5));
        }
        worker.set(vec![target, None]);
        std::thread::sleep(Duration::from_millis(200));
        assert!(worker.take().is_none(), "retarget must not burst samples");
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(values) = worker.take() {
                assert_eq!(values.len(), 2);
                assert!(values[0].mib.is_some());
                assert_eq!(values[1], Reading::default());
                break;
            }
            assert!(Instant::now() < deadline, "retarget sample unavailable");
            std::thread::sleep(Duration::from_millis(5));
        }
        worker.set(vec![]);
        std::thread::sleep(Duration::from_millis(1100));
        assert!(worker.take().is_none(), "closed worker must remain asleep");
    }
    #[test]
    fn engine_identity_is_numeric_and_exact() {
        assert_eq!(engine_pid("pid_123_luid_1_phys_0_eng_2"), Some(123));
        assert_eq!(engine_pid("other_pid_123"), None);
        assert_eq!(engine_pid("pid_invalid_eng_0"), None);
    }
    #[test]
    fn birth_mismatch_cannot_reuse_process_readings() {
        let mut target = current().unwrap();
        target.born = target.born.wrapping_add(1);
        assert_eq!(
            Process {
                target,
                previous: None
            }
            .sample(None),
            Reading::default()
        );
    }
    #[test]
    fn native_own_process_memory_and_cpu() {
        let mut process = Process {
            target: current().unwrap(),
            previous: None,
        };
        let first = process.sample(None);
        assert!(first.mib.is_some());
        assert_eq!(first.cpu, None);
        assert_eq!(first.gpu, None);
        std::thread::sleep(Duration::from_millis(20));
        assert!(process.sample(None).cpu.is_some());
    }
}
