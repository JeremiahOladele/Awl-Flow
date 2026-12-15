//! Read-only taskbar shortcut discovery. No Explorer settings or pin writes.
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub shortcut: String,
    pub identity: Option<String>,
    /// The program the shortcut starts when it names no app of its own
    /// (AWL_158), also with arguments: what it's a pin of, not what to focus.
    pub target: Option<String>,
}
#[repr(C)]
struct LinkVtable {
    unknown: [usize; 3],
    get_path: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u16,
        i32,
        *mut core::ffi::c_void,
        u32,
    ) -> HRESULT,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "CreateEventW"]
    fn create_event(
        a: *const core::ffi::c_void,
        manual: BOOL,
        initial: BOOL,
        name: PCWSTR,
    ) -> HANDLE;
    fn FindFirstChangeNotificationW(path: PCWSTR, subtree: BOOL, filter: u32) -> HANDLE;
    fn FindNextChangeNotification(handle: HANDLE) -> BOOL;
    fn FindCloseChangeNotification(handle: HANDLE) -> BOOL;
}
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain([0]).collect()
}
pub(crate) unsafe fn link_target(link: &IShellLinkW) -> Option<String> {
    let mut path = [0u16; 32768];
    let raw = link.as_raw();
    let vt = unsafe { &**raw.cast::<*const LinkVtable>() };
    unsafe {
        (vt.get_path)(
            raw,
            path.as_mut_ptr(),
            path.len() as i32,
            std::ptr::null_mut(),
            4,
        )
    }
    .ok()
    .ok()?;
    let end = path.iter().position(|c| *c == 0)?;
    (end > 0).then(|| String::from_utf16_lossy(&path[..end]))
}
pub fn read(folder: &Path) -> Vec<Pin> {
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")))
        .collect();
    paths.sort();
    paths.truncate(crate::dock::LIMIT);
    paths
        .into_iter()
        .map(|p| {
            let mut target = None;
            let identity = (|| -> Result<Option<String>> {
                unsafe {
                    let link: IShellLinkW =
                        CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                    let persist: IPersistFile = link.cast()?;
                    let name = wide(&p);
                    persist.Load(PCWSTR(name.as_ptr()), STGM_READ)?;
                    if let Some(id) = crate::dock_property::object_aumid(&link.cast()?)
                        .ok()
                        .flatten()
                    {
                        return Ok(Some(crate::dock::packaged_path(&id)));
                    }
                    target = link_target(&link);
                    // Without an explicit app identity, argument-specific pins
                    // (profiles/documents) must launch their shortcut rather
                    // than focus an arbitrary window of the same executable.
                    let mut arguments = [0u16; 32768];
                    link.GetArguments(&mut arguments)?;
                    if arguments[0] != 0 {
                        return Ok(None);
                    }
                    let mut path = [0u16; 32768];
                    let raw = link.as_raw();
                    let vt = &**raw.cast::<*const LinkVtable>();
                    (vt.get_path)(
                        raw,
                        path.as_mut_ptr(),
                        path.len() as i32,
                        std::ptr::null_mut(),
                        4,
                    )
                    .ok()?;
                    let len = path.iter().position(|c| *c == 0).unwrap_or(path.len());
                    Ok((len > 0).then(|| String::from_utf16_lossy(&path[..len])))
                }
            })();
            Pin {
                shortcut: p.to_string_lossy().into_owned(),
                identity: identity.ok().flatten(),
                target,
            }
        })
        .collect()
}
pub fn launch(pin: &Pin) -> bool {
    let p = wide(Path::new(&pin.shortcut));
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(p.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as isize
            > 32
    }
}
pub struct Watcher {
    stop: HANDLE,
    worker: Option<JoinHandle<()>>,
    latest: Arc<Mutex<Option<Vec<Pin>>>>,
    ready: Arc<AtomicBool>,
}
impl Watcher {
    pub fn new() -> std::io::Result<Self> {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("Microsoft/Internet Explorer/Quick Launch");
        let folder = base.join("User Pinned/TaskBar");
        let stop = unsafe { create_event(std::ptr::null(), BOOL(1), BOOL(0), PCWSTR::null()) };
        if stop.is_invalid() {
            return Err(std::io::Error::last_os_error());
        }
        let stop_value = stop.0 as usize;
        let wake = unsafe { GetCurrentThreadId() };
        let latest = Arc::new(Mutex::new(None));
        let worker_latest = latest.clone();
        let ready = Arc::new(AtomicBool::new(false));
        let worker_ready = ready.clone();
        let worker = std::thread::Builder::new()
            .name("Awl taskbar pin notifications".into())
            .spawn(move || {
                let _apartment = crate::Apartment::new().ok();
                let directory = wide(&base);
                let change = unsafe {
                    FindFirstChangeNotificationW(PCWSTR(directory.as_ptr()), BOOL(1), 1 | 2 | 16)
                };
                loop {
                    let pins = read(&folder);
                    *worker_latest.lock().unwrap_or_else(|p| p.into_inner()) = Some(pins);
                    worker_ready.store(true, Ordering::Release);
                    unsafe {
                        let _ = PostThreadMessageW(wake, crate::dock::READY, WPARAM(0), LPARAM(0));
                    }
                    if change.is_invalid() {
                        break;
                    }
                    let handles = [HANDLE(stop_value as *mut _), change];
                    let result = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                    if result != WAIT_EVENT(WAIT_OBJECT_0.0 + 1) {
                        break;
                    }
                    if !unsafe { FindNextChangeNotification(change) }.as_bool() {
                        break;
                    }
                }
                if !change.is_invalid() {
                    unsafe {
                        let _ = FindCloseChangeNotification(change);
                    }
                }
            });
        match worker {
            Ok(worker) => Ok(Self {
                stop,
                worker: Some(worker),
                latest,
                ready,
            }),
            Err(e) => {
                unsafe {
                    let _ = CloseHandle(stop);
                }
                Err(e)
            }
        }
    }
    pub fn has_completion(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }
    pub fn take(&self) -> Option<Vec<Pin>> {
        self.ready.store(false, Ordering::Release);
        self.latest.lock().unwrap_or_else(|p| p.into_inner()).take()
    }
}
impl Drop for Watcher {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.stop);
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        unsafe {
            let _ = CloseHandle(self.stop);
        }
    }
}
