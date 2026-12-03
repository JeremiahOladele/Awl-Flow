//! On-demand current-user process snapshots. Never polls or elevates.
use std::{
    ffi::c_void,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};
use windows::{
    Win32::{
        Foundation::*,
        System::Threading::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(snapshot: HANDLE, entry: *mut Entry) -> i32;
    fn Process32NextW(snapshot: HANDLE, entry: *mut Entry) -> i32;
    fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> i32;
}
/// Discovery must not require token-query rights just to recognize a wallpaper host.
pub fn process_present(executable: &str) -> bool {
    let raw = unsafe { CreateToolhelp32Snapshot(2, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return false;
    }
    let snapshot = owned(raw);
    let mut entry: Entry = unsafe { std::mem::zeroed() };
    entry.size = size_of::<Entry>() as u32;
    let mut own_session = 0;
    if unsafe { ProcessIdToSessionId(std::process::id(), &mut own_session) } == 0 {
        return false;
    }
    let mut next = unsafe { Process32FirstW(handle(&snapshot), &mut entry) };
    while next != 0 {
        let n = entry
            .exe
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(entry.exe.len());
        if String::from_utf16_lossy(&entry.exe[..n]).eq_ignore_ascii_case(executable) {
            let mut session = 0;
            if unsafe { ProcessIdToSessionId(entry.pid, &mut session) } != 0
                && session == own_session
            {
                return true;
            }
        }
        next = unsafe { Process32NextW(handle(&snapshot), &mut entry) }
    }
    false
}
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> i32;
    fn GetTokenInformation(
        token: HANDLE,
        class: u32,
        data: *mut c_void,
        size: u32,
        needed: *mut u32,
    ) -> i32;
    fn EqualSid(a: *const c_void, b: *const c_void) -> i32;
}
fn owned(h: HANDLE) -> OwnedHandle {
    unsafe { OwnedHandle::from_raw_handle(h.0) }
}
fn handle(h: &OwnedHandle) -> HANDLE {
    HANDLE(h.as_raw_handle())
}
fn user(process: HANDLE) -> Option<Vec<usize>> {
    let mut token = HANDLE::default();
    if unsafe { OpenProcessToken(process, 8, &mut token) } == 0 {
        return None;
    }
    let token = owned(token);
    let mut needed = 0;
    unsafe { GetTokenInformation(handle(&token), 1, std::ptr::null_mut(), 0, &mut needed) };
    let mut data = vec![0usize; (needed as usize).div_ceil(size_of::<usize>())];
    (unsafe {
        GetTokenInformation(
            handle(&token),
            1,
            data.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    } != 0)
        .then_some(data)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub pid: u32,
    pub born: u64,
    pub path: String,
    pub name: String,
}
#[derive(Clone, Debug)]
pub struct Program {
    pub tasks: Vec<App>,
}
impl std::ops::Deref for Program {
    type Target = App;
    fn deref(&self) -> &App {
        &self.tasks[0]
    }
}
fn program_key(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_lowercase()
}
fn clean_name(name: &str) -> String {
    let text = name.trim();
    if text.to_ascii_lowercase().ends_with(".exe") {
        text[..text.len() - 4].into()
    } else {
        text.into()
    }
}
pub fn group(apps: Vec<App>) -> Vec<Program> {
    let mut programs: Vec<Program> = Vec::new();
    for mut app in apps {
        app.name = clean_name(&app.name);
        if let Some(program) = programs
            .iter_mut()
            .find(|p| program_key(&p.path) == program_key(&app.path))
        {
            program.tasks.push(app)
        } else {
            programs.push(Program { tasks: vec![app] })
        }
    }
    programs
}
pub fn snapshot_programs() -> Result<Vec<Program>> {
    let own_path = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    Ok(group(snapshot()?)
        .into_iter()
        .filter(|p| background_app_visible(&p.path, &p.name))
        // The taskbar-restoration helper uses this executable too.
        .filter(|p| {
            !own_path
                .as_ref()
                .is_some_and(|path| crate::dock::same_exe(path, &p.path))
        })
        .filter(|p| p.tasks.iter().any(|t| visible_window(t.pid).is_none()))
        .collect())
}

// Infrastructure hosts are not independently openable background apps. Keep
// this policy separate from snapshot(): wallpaper discovery still needs hosts.
fn background_app_visible(path: &str, name: &str) -> bool {
    let exe = program_key(path);
    let compact = |s: &str| {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let name = compact(name);
    !matches!(
        exe.as_str(),
        "node.exe"
            | "msedgewebview2.exe"
            | "webviewhost.exe"
            | "whatsapp.exe"
            | "whatsapp.root.exe"
            | "crossdeviceservice.exe"
            | "crossdeviceresume.exe"
            | "crossdeviceexperiencehost.exe"
            | "securityhealthsystray.exe"
            | "mpdefendercoreservice.exe"
            | "mpcmdrun.exe"
            | "smartscreen.exe"
    ) && ![
        "crossdevice",
        "defendersessionhelper",
        "webview2",
        "messageview2",
        "whatsapp",
    ]
    .iter()
    .any(|marker| name.contains(marker))
}

#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    fn hides_infrastructure_and_requested_apps_without_hiding_regular_apps() {
        for (exe, name) in [
            ("NODE.EXE", "Node.js"),
            ("msedgewebview2.exe", "WebView2"),
            ("helper.exe", "Cross Device Services"),
            ("helper.exe", "Defender Session Helper"),
            ("helper.exe", "Microsoft Defender Session Helper"),
            ("helper.exe", "Microsoft Edge WebView2"),
            ("helper.exe", "Message View 2"),
            ("WhatsApp.Root.exe", "WhatsApp"),
        ] {
            assert!(!background_app_visible(&format!("C:\\Apps\\{exe}"), name));
        }
        for name in ["Discord", "Opera", "Codex", "Notepad", "Nodepad"] {
            assert!(background_app_visible(
                &format!("C:\\Apps\\{name}.exe"),
                name
            ));
        }
    }
}
pub fn terminate_program(program: &Program) -> Result<()> {
    let mut failure = None;
    for task in &program.tasks {
        if let Err(error) = terminate(task) {
            // A sibling may have exited along with the first process. Only
            // report a failure if that original process still exists.
            if unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, task.pid) }
                .map(|h| {
                    let process = owned(h);
                    let mut code = 0;
                    let alive = unsafe { GetExitCodeProcess(handle(&process), &mut code) }.is_ok()
                        && code == 259;
                    alive && identity(handle(&process)).is_some_and(|(born, _)| born == task.born)
                })
                .unwrap_or(error.code() != E_INVALIDARG)
            {
                failure = Some(error);
            }
        }
    }
    failure.map_or(Ok(()), Err)
}
fn identity(h: HANDLE) -> Option<(u64, String)> {
    let (mut born, mut exit, mut kernel, mut time) = Default::default();
    unsafe { GetProcessTimes(h, &mut born, &mut exit, &mut kernel, &mut time) }.ok()?;
    let mut path = vec![0u16; 32768];
    let mut n = path.len() as u32;
    unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut n) }
        .ok()?;
    Some((
        (born.dwHighDateTime as u64) << 32 | born.dwLowDateTime as u64,
        String::from_utf16_lossy(&path[..n as usize]),
    ))
}
pub fn snapshot() -> Result<Vec<App>> {
    let current = user(unsafe { GetCurrentProcess() })
        .ok_or_else(|| Error::new(E_ACCESSDENIED, "Cannot identify current user"))?;
    let raw = unsafe { CreateToolhelp32Snapshot(2, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(Error::from_thread());
    }
    let snapshot = owned(raw);
    let mut entry: Entry = unsafe { std::mem::zeroed() };
    entry.size = size_of::<Entry>() as u32;
    let mut result = Vec::new();
    let mut next = unsafe { Process32FirstW(handle(&snapshot), &mut entry) };
    let windows = std::env::var("WINDIR")
        .unwrap_or_else(|_| "C:\\Windows".into())
        .to_lowercase()
        + "\\";
    while next != 0 {
        if entry.pid != 0 && entry.pid != std::process::id() {
            if let Ok(raw) =
                unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, entry.pid) }
            {
                let process = owned(raw);
                if let Some(owner) = user(raw) {
                    if unsafe { EqualSid(current[0] as *const c_void, owner[0] as *const c_void) }
                        != 0
                    {
                        if let Some((born, path)) = identity(raw) {
                            // Exclude OS infrastructure and applications already present in Home.
                            if !path.to_lowercase().starts_with(&windows) {
                                let name = crate::dock::display_name(&path)
                                    .unwrap_or_else(|| "Background app".into());
                                result.push(App {
                                    pid: entry.pid,
                                    born,
                                    path,
                                    name,
                                });
                            }
                        }
                    }
                }
                drop(process);
            }
        }
        next = unsafe { Process32NextW(handle(&snapshot), &mut entry) };
    }
    result.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then(a.pid.cmp(&b.pid))
    });
    Ok(result)
}
fn verified(app: &App, terminate: bool) -> Result<OwnedHandle> {
    let access = PROCESS_QUERY_LIMITED_INFORMATION
        | if terminate {
            PROCESS_TERMINATE
        } else {
            PROCESS_ACCESS_RIGHTS(0)
        };
    let process = owned(unsafe { OpenProcess(access, false, app.pid) }?);
    let (born, path) =
        identity(handle(&process)).ok_or_else(|| Error::new(E_FAIL, "App exited"))?;
    if born != app.born || !crate::dock::same_exe(&path, &app.path) {
        return Err(Error::new(E_FAIL, "Process identity changed"));
    }
    let mut critical = BOOL(0);
    unsafe { IsProcessCritical(handle(&process), &mut critical) }?;
    if critical.as_bool() {
        return Err(Error::new(
            E_ACCESSDENIED,
            "Critical process cannot be terminated",
        ));
    }
    Ok(process)
}
pub fn terminate(app: &App) -> Result<()> {
    let process = verified(app, true)?;
    unsafe { TerminateProcess(handle(&process), 1) }
}
pub fn show_error(owner: usize, terminating: bool) {
    unsafe {
        let _ = MessageBoxW(
            Some(HWND(owner as *mut _)),
            if terminating {
                w!(
                    "This app could not be stopped. It may have exited or require additional permissions."
                )
            } else {
                w!(
                    "This app could not open a window. It may have exited or run only in the background."
                )
            },
            w!("Awl background apps"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
struct Find {
    pid: u32,
    hwnd: Option<HWND>,
}
unsafe extern "system" fn window(hwnd: HWND, data: LPARAM) -> BOOL {
    let find = unsafe { &mut *(data.0 as *mut Find) };
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == find.pid
        && unsafe { IsWindowVisible(hwnd) }.as_bool()
        && unsafe { GetWindow(hwnd, GW_OWNER) }.map_or(true, |w| w.0.is_null())
    {
        find.hwnd = Some(hwnd);
        return BOOL(0);
    }
    BOOL(1)
}
fn visible_window(pid: u32) -> Option<HWND> {
    let mut find = Find { pid, hwnd: None };
    unsafe {
        let _ = EnumWindows(Some(window), LPARAM(&mut find as *mut _ as isize));
    }
    find.hwnd
}
pub fn open(app: &App) -> Result<()> {
    let _process = verified(app, false)?;
    if let Some(hwnd) = visible_window(app.pid) {
        unsafe {
            let _ = ShowWindowAsync(hwnd, SW_RESTORE);
            if !SetForegroundWindow(hwnd).as_bool() {
                return Err(Error::new(E_FAIL, "App did not accept focus"));
            }
        };
        return Ok(());
    }
    // Apps without a window decide whether another launch reveals their existing UI.
    let path: Vec<u16> = app.path.encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(path.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(Error::new(E_FAIL, "App could not open a window"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_strip_only_executable_suffix() {
        assert_eq!(clean_name("codex.exe"), "codex");
        assert_eq!(clean_name("Example.EXE"), "Example");
        assert_eq!(clean_name("Example.exe helper"), "Example.exe helper");
        assert_eq!(clean_name("日本語"), "日本語");
    }
    #[test]
    #[ignore]
    fn native_grouped_program_terminates_only_its_children() {
        use std::os::windows::process::CommandExt;
        struct Children(Vec<std::process::Child>);
        impl Drop for Children {
            fn drop(&mut self) {
                for child in &mut self.0 {
                    if child.try_wait().ok().flatten().is_none() {
                        let _ = child.kill();
                    }
                    let _ = child.wait();
                }
            }
        }
        let mut children = Children(Vec::new());
        for _ in 0..2 {
            children.0.push(
                std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--ignored",
                        "--exact",
                        "background::tests::background_child",
                    ])
                    .env("AWL_BACKGROUND_FIXTURE", "1")
                    .creation_flags(0x08000000)
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .unwrap(),
            );
        }
        let ids: Vec<_> = children.0.iter().map(|c| c.id()).collect();
        let programs = group(
            snapshot()
                .unwrap()
                .into_iter()
                .filter(|app| ids.contains(&app.pid))
                .collect(),
        );
        assert_eq!(programs.len(), 1);
        assert_eq!(programs[0].tasks.len(), 2);
        terminate_program(&programs[0]).unwrap();
        for child in &mut children.0 {
            assert_eq!(child.wait().unwrap().code(), Some(1));
        }
        println!("one_program_icon=true grouped_tasks=2 dedicated_children_terminated=true");
    }
    #[test]
    fn one_program_per_executable_keeps_every_task() {
        let make = |pid, path: &str| App {
            pid,
            born: pid as u64,
            path: path.into(),
            name: "Synthetic app".into(),
        };
        let programs = group(vec![
            make(1, "C:\\Apps\\Example.exe"),
            make(2, "c:\\apps\\EXAMPLE.EXE"),
            make(3, "C:\\Other\\Example.exe"),
            make(4, "C:\\Apps\\Different.exe"),
        ]);
        assert_eq!(programs.len(), 2);
        assert_eq!(programs[0].tasks.len(), 3);
        assert_eq!(programs[1].tasks.len(), 1);
        assert_eq!(
            programs[0].tasks.iter().map(|t| t.pid).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }
    #[test]
    #[ignore]
    fn background_child() {
        if std::env::var_os("AWL_BACKGROUND_FIXTURE").is_some() {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    }
    #[test]
    #[ignore]
    fn native_background_identity_and_termination() {
        use std::os::windows::process::CommandExt;
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "background::tests::background_child",
            ])
            .env("AWL_BACKGROUND_FIXTURE", "1")
            .creation_flags(0x08000000)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let result = (|| {
            let app = snapshot()?
                .into_iter()
                .find(|a| a.pid == pid)
                .ok_or_else(|| {
                    Error::new(
                        E_FAIL,
                        "Dedicated child missing from user background snapshot",
                    )
                })?;
            let mut stale = app.clone();
            stale.born += 1;
            assert!(terminate(&stale).is_err());
            assert!(child.try_wait().unwrap().is_none());
            terminate(&app)?;
            assert_eq!(child.wait().unwrap().code(), Some(1));
            assert!(terminate(&app).is_err());
            Ok::<_, Error>(())
        })();
        if child.try_wait().unwrap().is_none() {
            let _ = child.kill();
            let _ = child.wait();
        }
        result.unwrap();
        println!(
            "background_identity_rejection=true dedicated_child_terminated=true exited_pid_rejected=true"
        );
    }
}
