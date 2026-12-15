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
pub(crate) fn program_key(path: &str) -> String {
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
/// The background apps (AWL_158): programs with a live notification-area
/// icon, like Windows' own list. Without Windows' register: every process.
pub fn programs() -> Result<Vec<Program>> {
    let Some(icons) = crate::tray::icons() else {
        return snapshot_programs();
    };
    let files: std::collections::BTreeSet<_> = icons.iter().map(|i| program_key(&i.path)).collect();
    let own = std::env::current_exe().map(|p| program_key(&p.to_string_lossy())).unwrap_or_default();
    let windows = windows_folder();
    let mut session = 0;
    unsafe { ProcessIdToSessionId(std::process::id(), &mut session) };
    let mut tasks = Vec::new();
    for p in processes()? {
        let file = p.file.to_lowercase();
        let mut theirs = 0;
        if file == own
            || !files.contains(&file)
            || unsafe { ProcessIdToSessionId(p.pid, &mut theirs) } == 0
            || theirs != session
        {
            continue;
        }
        // A process that can't be read (another user's) has no name to show.
        let Some((born, path)) = running_identity(p.pid) else { continue };
        if !path.to_lowercase().starts_with(&windows) {
            tasks.push(App { pid: p.pid, born, path, name: String::new() });
        }
    }
    // The first process of a program is the one that started the others.
    tasks.sort_by_key(|t| (t.born, t.pid));
    let found = group(tasks);
    let keys: Vec<_> = found
        .iter()
        .map(|p| (p.path.clone(), p.tasks.iter().map(|t| t.pid).collect::<Vec<_>>()))
        .collect();
    let mut shown: Vec<Program> = found
        .into_iter()
        .zip(crate::tray::owners(&icons, &keys))
        .filter_map(|(mut program, owner)| {
            let (pid, title) = owner?;
            if let Some(i) = pid.and_then(|pid| program.tasks.iter().position(|t| t.pid == pid)) {
                let owner = program.tasks.remove(i);
                program.tasks.insert(0, owner);
            }
            let name = title
                .or_else(|| crate::dock::display_name(&program.path))
                .unwrap_or_else(|| "Background app".into());
            for task in &mut program.tasks {
                task.name = clean_name(&name);
            }
            Some(program)
        })
        .collect();
    shown.sort_by_key(|p| p.name.to_lowercase());
    Ok(shown)
}
struct Process {
    pid: u32,
    parent: u32,
    file: String,
}
fn processes() -> Result<Vec<Process>> {
    let raw = unsafe { CreateToolhelp32Snapshot(2, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(Error::from_thread());
    }
    let snapshot = owned(raw);
    let mut entry: Entry = unsafe { std::mem::zeroed() };
    entry.size = size_of::<Entry>() as u32;
    let mut result = Vec::new();
    let mut next = unsafe { Process32FirstW(handle(&snapshot), &mut entry) };
    while next != 0 {
        if entry.pid != 0 && entry.pid != std::process::id() {
            let n = entry.exe.iter().position(|c| *c == 0).unwrap_or(entry.exe.len());
            result.push(Process {
                pid: entry.pid,
                parent: entry.parent,
                file: String::from_utf16_lossy(&entry.exe[..n]),
            });
        }
        next = unsafe { Process32NextW(handle(&snapshot), &mut entry) };
    }
    Ok(result)
}
fn windows_folder() -> String {
    std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase() + "\\"
}
/// A process that is ending, or that something still holds open, can be
/// listed and read although it isn't running.
fn exited(process: HANDLE) -> bool {
    let mut code = 0;
    unsafe { GetExitCodeProcess(process, &mut code) }.is_ok() && code != 259
}
fn running_identity(pid: u32) -> Option<(u64, String)> {
    let process = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    (!exited(handle(&process))).then(|| identity(handle(&process))).flatten()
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
/// How closing a background app ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    Done,
    /// It kept a window open (it may be asking to save): left running.
    KeptWindow,
    /// It runs with more rights than Awl.
    Denied,
    Failed,
}
const CLOSE_WAIT: std::time::Duration = std::time::Duration::from_millis(3000);
/// Close a program and wait until it's gone (seconds: call it off the UI
/// thread). A program with an open window is asked first, never forced past
/// its own questions.
pub fn close_program(program: &Program) -> Closed {
    let helpers = helpers(program);
    let open = || -> Vec<HWND> {
        program
            .tasks
            .iter()
            .filter(|t| running_identity(t.pid).is_some_and(|(born, _)| born == t.born))
            .flat_map(|t| app_windows(t.pid))
            .collect()
    };
    let windows = open();
    if !windows.is_empty() {
        for hwnd in windows {
            if unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
                .is_err_and(|e| e.code() == E_ACCESSDENIED)
            {
                return Closed::Denied;
            }
        }
        let start = std::time::Instant::now();
        loop {
            let left = open();
            // A window that stopped responding can't be asking anything.
            if left.iter().all(|h| unsafe { IsHungAppWindow(*h) }.as_bool()) {
                break;
            }
            if start.elapsed() >= CLOSE_WAIT {
                return Closed::KeptWindow;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    let mut tasks: Vec<&App> = program.tasks.iter().collect();
    // Parents first, so none restarts a child that just ended.
    tasks.sort_by_key(|t| t.born);
    let mut result = Closed::Done;
    let mut ending = Vec::new();
    for task in tasks.into_iter().chain(&helpers) {
        match end(task) {
            Ok(Some(process)) => ending.push(process),
            Ok(None) => {}
            Err(e) if e.code() == E_ACCESSDENIED => result = Closed::Denied,
            Err(_) if result == Closed::Done => result = Closed::Failed,
            Err(_) => {}
        }
    }
    let start = std::time::Instant::now();
    for process in &ending {
        let left = CLOSE_WAIT.saturating_sub(start.elapsed()).as_millis() as u32;
        if unsafe { WaitForSingleObject(handle(process), left) } != WAIT_OBJECT_0
            && result == Closed::Done
        {
            result = Closed::Failed;
        }
    }
    result
}
/// Start ending a process. None: it's already gone.
fn end(app: &App) -> Result<Option<OwnedHandle>> {
    let gone = || running_identity(app.pid).is_none_or(|(born, _)| born != app.born);
    match verified(app, true) {
        Ok(process) => match unsafe { TerminateProcess(handle(&process), 1) } {
            Err(e) if !gone() => Err(e),
            _ => Ok(Some(process)),
        },
        Err(_) if gone() => Ok(None),
        Err(e) => Err(e),
    }
}
/// Windowless programs this one started from its own folder (updaters, crash
/// reporters, web helpers): left alone they can start it again.
fn helpers(program: &Program) -> Vec<App> {
    let Some((folder, _)) = program.path.rsplit_once(['\\', '/']) else { return Vec::new() };
    let folder = folder.to_lowercase() + "\\";
    let all = processes().unwrap_or_default();
    let mut family: Vec<(u32, u64)> = program.tasks.iter().map(|t| (t.pid, t.born)).collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < family.len() {
        let (parent, parent_born) = family[i];
        i += 1;
        for child in all.iter().filter(|p| p.parent == parent) {
            if family.iter().any(|(pid, _)| *pid == child.pid) {
                continue;
            }
            let Some((born, path)) = running_identity(child.pid) else { continue };
            // A reused parent id is younger than the child it seems to have.
            if born >= parent_born
                && path.to_lowercase().starts_with(&folder)
                && app_windows(child.pid).is_empty()
            {
                family.push((child.pid, born));
                found.push(App { pid: child.pid, born, path, name: String::new() });
            }
        }
    }
    found
}
/// A process' windows as someone using the PC sees them: on screen or
/// minimized, not tool windows or Windows' hidden (cloaked) ones.
fn app_windows(pid: u32) -> Vec<HWND> {
    struct Find(u32, Vec<HWND>);
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
        let find = unsafe { &mut *(data.0 as *mut Find) };
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != find.0 || !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let tool = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32
                & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0)
                != 0;
            let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|w| !w.0.is_null());
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4);
            let mut r = RECT::default();
            let sized = GetWindowRect(hwnd, &mut r).is_ok() && r.right > r.left && r.bottom > r.top;
            if !tool && !owned && cloaked == 0 && sized && GetWindowTextLengthW(hwnd) > 0 {
                find.1.push(hwnd);
            }
        }
        BOOL(1)
    }
    let mut find = Find(pid, Vec::new());
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut find as *mut _ as isize));
    }
    find.1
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
                if let Some(owner) = user(raw).filter(|_| !exited(raw)) {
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
            PROCESS_TERMINATE | PROCESS_SYNCHRONIZE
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
pub fn show_open_error(owner: usize) {
    message(owner, w!("This app could not open a window. It may have exited or run only in the background."));
}
/// Say why an app wasn't closed.
pub fn show_close_error(owner: usize, closed: Closed) {
    message(
        owner,
        match closed {
            Closed::Done => return,
            Closed::KeptWindow => {
                w!("This app kept its window open, so it was left running. It may be asking to save your work.")
            }
            Closed::Denied => {
                w!("This app runs as administrator, so Awl can't close it. Use the app's own menu or Task Manager.")
            }
            Closed::Failed => w!("This app could not be closed."),
        },
    );
}
fn message(owner: usize, text: PCWSTR) {
    unsafe {
        let _ = MessageBoxW(
            Some(HWND(owner as *mut _)),
            text,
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
pub fn open(app: &Program) -> Result<()> {
    let _process = verified(app, false)?;
    // Any of its processes can hold the window, not only the icon's.
    if let Some(hwnd) = app.tasks.iter().find_map(|t| app_windows(t.pid).first().copied()) {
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
        assert_eq!(close_program(&programs[0]), Closed::Done);
        for child in &mut children.0 {
            assert_eq!(child.wait().unwrap().code(), Some(1));
        }
        println!("one_program_icon=true grouped_tasks=2 dedicated_children_terminated=true");
    }
    /// B1 (AWL_158): a process that exited is not running, even while a
    /// handle keeps it around.
    #[test]
    fn an_exited_process_is_not_listed() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "background::tests::no_such_test"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        child.wait().unwrap();
        // `child` still holds the process open.
        assert!(running_identity(child.id()).is_none());
        assert!(snapshot().unwrap().iter().all(|a| a.pid != child.id()));
    }
    /// B1 (AWL_158): straight after being told to end, Windows can still
    /// list a process (printed); Awl doesn't once `close_program` returns.
    #[test]
    #[ignore]
    fn native_just_ended_processes() {
        let (mut listed, mut identified) = (0, 0);
        for _ in 0..20 {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "background::tests::background_child"])
                .env("AWL_BACKGROUND_FIXTURE", "1")
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(60));
            child.kill().unwrap();
            listed += usize::from(processes().unwrap().iter().any(|p| p.pid == child.id()));
            let raw = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, child.id()) }.unwrap());
            identified += usize::from(identity(handle(&raw)).is_some());
            let _ = child.wait();
        }
        println!("just_ended runs=20 still_listed={listed} still_identified={identified}");
    }
    /// B2 (AWL_158): the program, and the windowless helper it started from
    /// its own folder, are gone when the call returns.
    #[test]
    #[ignore]
    fn native_close_ends_a_program_and_its_helper() {
        let dir = std::env::temp_dir().join(format!("awl-158-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (main, helper) = (dir.join("Awl158Main.exe"), dir.join("Awl158Helper.exe"));
        std::fs::copy(std::env::current_exe().unwrap(), &main).unwrap();
        std::fs::copy(&main, &helper).unwrap();
        let mut child = std::process::Command::new(&main)
            .args(["--ignored", "--exact", "background::tests::background_child"])
            .env("AWL_BACKGROUND_FIXTURE", "1")
            .env("AWL_BACKGROUND_HELPER", &helper)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let find = |file: &str| processes().unwrap().into_iter().find(|p| p.file == file).map(|p| p.pid);
        let start = std::time::Instant::now();
        while find("Awl158Helper.exe").is_none() && start.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let helper_pid = find("Awl158Helper.exe").expect("the helper started");
        let program = group(snapshot().unwrap().into_iter().filter(|a| a.pid == child.id()).collect()).remove(0);
        let closed = close_program(&program);
        let gone = (running_identity(child.id()).is_none(), running_identity(helper_pid).is_none());
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!((closed, gone), (Closed::Done, (true, true)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
    /// B2 (AWL_158): an app that answers a close request by keeping its
    /// window (a save prompt) isn't ended; one that closes is.
    #[test]
    #[ignore]
    fn native_close_respects_a_window_that_stays() {
        for (answer, expected) in [("stay", Closed::KeptWindow), ("close", Closed::Done), ("hide", Closed::Done)] {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "background::tests::background_child"])
                .env("AWL_BACKGROUND_FIXTURE", "1")
                .env("AWL_BACKGROUND_WINDOW", answer)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            let start = std::time::Instant::now();
            while app_windows(child.id()).is_empty() && start.elapsed().as_secs() < 10 {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            let shown = !app_windows(child.id()).is_empty();
            let program = group(snapshot().unwrap().into_iter().filter(|a| a.pid == child.id()).collect()).remove(0);
            let closed = close_program(&program);
            let running = running_identity(child.id()).is_some();
            let _ = child.kill();
            let _ = child.wait();
            assert!(shown, "{answer}: the test window showed");
            assert_eq!((closed, running), (expected, expected == Closed::KeptWindow), "{answer}");
        }
    }
    /// B3 (AWL_158): reads the real list; prints counts and time, no names.
    #[test]
    #[ignore]
    fn native_background_list_is_quick() {
        let start = std::time::Instant::now();
        let list = programs().unwrap();
        let first = start.elapsed();
        println!("background_list programs={} tasks={} ms={}", list.len(), list.iter().map(|p| p.tasks.len()).sum::<usize>(), first.as_millis());
        assert!(list.iter().all(|p| !p.name.is_empty()));
        assert!(first.as_millis() < 100, "{first:?}");
    }
    unsafe extern "system" fn fixture_window(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe {
            if message == WM_CLOSE {
                match std::env::var("AWL_BACKGROUND_WINDOW").as_deref() {
                    Ok("stay") => {}
                    Ok("hide") => {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                    _ => std::process::exit(0),
                }
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, message, w, l)
        }
    }
    fn fixture_loop() {
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(fixture_window),
                lpszClassName: w!("Awl158Fixture"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("Awl158Fixture"),
                w!("Awl test window"),
                WS_OVERLAPPEDWINDOW,
                40,
                40,
                240,
                120,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                DispatchMessageW(&message);
            }
        }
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
            if let Some(helper) = std::env::var_os("AWL_BACKGROUND_HELPER") {
                let _ = std::process::Command::new(helper)
                    .args(["--ignored", "--exact", "background::tests::background_child"])
                    .env_remove("AWL_BACKGROUND_HELPER")
                    .stdout(std::process::Stdio::null())
                    .spawn();
            }
            if std::env::var_os("AWL_BACKGROUND_WINDOW").is_some() {
                fixture_loop();
            }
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
