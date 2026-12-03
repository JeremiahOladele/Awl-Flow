//! Event-driven, reversible Explorer taskbar visibility. No settings/work-area writes.
use std::{
    collections::HashSet,
    os::windows::process::CommandExt,
    process::{Child, Command},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::{
    Win32::{
        Foundation::*,
        System::Threading::*,
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::*,
};
static HIDDEN: std::sync::LazyLock<Mutex<HashSet<(usize, u32)>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashSet::new()));
static FAILED: AtomicBool = AtomicBool::new(false);
struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "CreateEventW"]
    fn create_event(
        attributes: *const core::ffi::c_void,
        manual: BOOL,
        initial: BOOL,
        name: PCWSTR,
    ) -> HANDLE;
}
fn event(name: &str) -> Result<Owned> {
    let n: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let h = unsafe { create_event(std::ptr::null(), BOOL(1), BOOL(0), PCWSTR(n.as_ptr())) };
    if h.is_invalid() {
        Err(Error::from_thread())
    } else {
        Ok(Owned(h))
    }
}
fn failure(e: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, e.to_string())
}
fn birth(process: HANDLE) -> Result<u64> {
    unsafe {
        let (mut a, mut b, mut c, mut d) = Default::default();
        GetProcessTimes(process, &mut a, &mut b, &mut c, &mut d)?;
        Ok((a.dwHighDateTime as u64) << 32 | a.dwLowDateTime as u64)
    }
}
fn taskbar(hwnd: HWND) -> Option<u32> {
    unsafe {
        let mut name = [0u16; 64];
        let n = GetClassNameW(hwnd, &mut name);
        let name = String::from_utf16_lossy(&name[..n.max(0) as usize]);
        if name != "Shell_TrayWnd" && name != "Shell_SecondaryTrayWnd" {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let process = Owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let mut image = [0u16; 32768];
        let mut len = image.len() as u32;
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(image.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
        let actual = String::from_utf16_lossy(&image[..len as usize]);
        let expected =
            std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("explorer.exe");
        actual
            .eq_ignore_ascii_case(&expected.to_string_lossy())
            .then_some(pid)
    }
}
fn suppress(hwnd: HWND) {
    unsafe {
        if let Some(pid) = taskbar(hwnd) {
            if IsWindowVisible(hwnd).as_bool() {
                if let Ok(mut hidden) = HIDDEN.lock() {
                    hidden.insert((hwnd.0 as usize, pid));
                }
                let _ = ShowWindow(hwnd, SW_HIDE);
                if IsWindowVisible(hwnd).as_bool() {
                    FAILED.store(true, Ordering::Relaxed);
                }
            }
        }
    }
}
unsafe extern "system" fn visit(hwnd: HWND, _: LPARAM) -> BOOL {
    suppress(hwnd);
    BOOL(1)
}
unsafe extern "system" fn callback(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if (event == EVENT_OBJECT_SHOW || event == EVENT_OBJECT_CREATE)
        && object == OBJID_WINDOW.0
        && child == 0
    {
        suppress(hwnd);
    }
}
fn restore_saved() {
    if let Ok(mut hidden) = HIDDEN.lock() {
        for (raw, pid) in hidden.drain() {
            let hwnd = HWND(raw as *mut _);
            if taskbar(hwnd) == Some(pid) {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
    }
}
pub fn restore_all() -> Result<()> {
    unsafe extern "system" fn show(hwnd: HWND, _: LPARAM) -> BOOL {
        if taskbar(hwnd).is_some() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        BOOL(1)
    }
    unsafe { EnumWindows(Some(show), LPARAM(0)) }
}
pub struct Guard {
    stop: Owned,
    child: Child,
}
impl Guard {
    pub fn start() -> Result<Self> {
        let owner = std::process::id();
        let born = birth(unsafe { GetCurrentProcess() })?;
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(failure)?
            .as_nanos();
        let ready_name = format!("Local\\AwlRust.Taskbar.Ready.{owner}.{nonce}");
        let stop_name = format!("Local\\AwlRust.Taskbar.Stop.{owner}.{nonce}");
        let ready = event(&ready_name)?;
        let stop = event(&stop_name)?;
        let child = Command::new(std::env::current_exe().map_err(failure)?)
            .args([
                "--taskbar-guard",
                &owner.to_string(),
                &born.to_string(),
                &ready_name,
                &stop_name,
            ])
            .creation_flags(0x08000000)
            .spawn()
            .map_err(failure)?;
        let mut guard = Self { stop, child };
        if unsafe { WaitForSingleObject(ready.0, 5000) } != WAIT_OBJECT_0
            || guard.child.try_wait().map_err(failure)?.is_some()
        {
            return Err(failure("taskbar guard could not start safely"));
        }
        Ok(guard)
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.stop.0);
        }
        use std::os::windows::io::AsRawHandle;
        let wait = unsafe { WaitForSingleObject(HANDLE(self.child.as_raw_handle()), 5000) };
        if wait != WAIT_OBJECT_0 {
            let _ = restore_all();
        } else {
            if self.child.wait().map_or(true, |s| !s.success()) {
                let _ = restore_all();
            }
        }
    }
}
pub fn run_guard(owner: u32, expected_birth: u64, ready_name: &str, stop_name: &str) -> Result<()> {
    unsafe {
        let process = Owned(OpenProcess(
            PROCESS_ACCESS_RIGHTS(0x00100000) | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            owner,
        )?);
        if birth(process.0)? != expected_birth || WaitForSingleObject(process.0, 0) != WAIT_TIMEOUT
        {
            return Err(failure("guard owner identity is no longer live"));
        }
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        let rn = wide(ready_name);
        let sn = wide(stop_name);
        let ready = Owned(OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(rn.as_ptr()))?);
        let stop = Owned(OpenEventW(
            SYNCHRONIZATION_ACCESS_RIGHTS(0x00100002),
            false,
            PCWSTR(sn.as_ptr()),
        )?);
        let mut message = MSG::default();
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        let thread = GetCurrentThreadId();
        let handles = [process.0.0 as usize, stop.0.0 as usize];
        let waiter = std::thread::spawn(move || {
            let handles = handles.map(|x| HANDLE(x as *mut _));
            let _ = WaitForMultipleObjects(&handles, false, INFINITE);
            let _ = PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0));
        });
        let hook = SetWinEventHook(
            EVENT_OBJECT_CREATE,
            EVENT_OBJECT_SHOW,
            None,
            Some(callback),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let outcome = (|| {
            if hook.0.is_null() {
                return Err(Error::from_thread());
            }
            EnumWindows(Some(visit), LPARAM(0))?;
            if FAILED.load(Ordering::Relaxed) {
                return Err(failure("Explorer taskbar refused temporary hide"));
            }
            SetEvent(ready.0)?;
            loop {
                let status = GetMessageW(&mut message, None, 0, 0).0;
                if status < 0 {
                    return Err(Error::from_thread());
                }
                if status == 0 {
                    break;
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            Ok(())
        })();
        if !hook.0.is_null() {
            let _ = UnhookWinEvent(hook);
        }
        restore_saved();
        let _ = SetEvent(stop.0);
        let _ = waiter.join();
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "native fixture only; never hides Explorer"]
    fn similarly_named_fixture_is_not_explorer_taskbar() {
        unsafe {
            use windows::Win32::System::LibraryLoader::GetModuleHandleW;
            unsafe extern "system" fn window_proc(
                hwnd: HWND,
                message: u32,
                wparam: WPARAM,
                lparam: LPARAM,
            ) -> LRESULT {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
            let instance = GetModuleHandleW(None).unwrap();
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: HINSTANCE(instance.0),
                lpszClassName: w!("Shell_TrayWnd"),
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&class), 0);
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("Shell_TrayWnd"),
                w!("Awl taskbar identity fixture"),
                WS_POPUP,
                0,
                0,
                100,
                40,
                None,
                None,
                Some(HINSTANCE(instance.0)),
                None,
            )
            .unwrap();
            assert!(!IsWindowVisible(window).as_bool());
            assert_eq!(taskbar(window), None);
            suppress(window);
            assert!(!IsWindowVisible(window).as_bool());
            assert!(HIDDEN.lock().unwrap().is_empty());
            DestroyWindow(window).unwrap();
            let _ = UnregisterClassW(w!("Shell_TrayWnd"), Some(HINSTANCE(instance.0)));
        }
    }
}
