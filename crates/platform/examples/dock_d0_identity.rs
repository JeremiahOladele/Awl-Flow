//! D0 identity probe. Never reads window titles.
use awl_platform::Apartment;
use std::{
    path::PathBuf,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WIN32_ERROR, WPARAM},
        Storage::Packaging::Appx::{GetApplicationUserModelId, GetPackageFullName},
        System::{
            Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree},
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
        },
        UI::{
            Shell::{
                AO_NONE, ApplicationActivationManager, BHID_EnumItems,
                IApplicationActivationManager, IEnumShellItems, IShellItem,
                SHCreateItemFromParsingName, SIGDN_DESKTOPABSOLUTEPARSING,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, HRESULT, PCWSTR, PWSTR, w},
};

fn calculator_id() -> windows::core::Result<String> {
    unsafe {
        let folder: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut slot = [None];
            items.Next(&mut slot, None)?;
            let Some(item) = slot[0].take() else { break };
            let name = item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)?;
            let result = name.to_string();
            CoTaskMemFree(Some(name.0.cast()));
            let name = result?;
            let id = name.rsplit('\\').next().unwrap_or(&name);
            if id.starts_with("Microsoft.WindowsCalculator_") && id.ends_with("!App") {
                return Ok(id.to_owned());
            }
        }
    }
    Err(windows::core::Error::new(
        HRESULT(0x80070490u32 as i32),
        "Calculator missing from AppsFolder",
    ))
}

unsafe extern "system" fn collect(hwnd: HWND, context: LPARAM) -> BOOL {
    unsafe { (&mut *(context.0 as *mut Vec<HWND>)).push(hwnd) };
    true.into()
}
fn windows(parent: Option<HWND>) -> windows::core::Result<Vec<HWND>> {
    let mut result = Vec::new();
    let context = LPARAM((&mut result as *mut Vec<HWND>) as isize);
    unsafe {
        if let Some(parent) = parent {
            let _ = EnumChildWindows(Some(parent), Some(collect), context);
        } else {
            EnumWindows(Some(collect), context)?;
        }
    }
    Ok(result)
}
fn pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}
fn class(hwnd: HWND) -> String {
    let mut buffer = [0; 256];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length as usize])
}
fn process_string(
    handle: HANDLE,
    query: unsafe fn(HANDLE, *mut u32, Option<PWSTR>) -> WIN32_ERROR,
) -> String {
    let mut length = 0;
    let status = unsafe { query(handle, &mut length, None) };
    if status.0 != 122 || length == 0 {
        return format!("Win32 {}", status.0);
    }
    let mut buffer = vec![0; length as usize];
    let status = unsafe { query(handle, &mut length, Some(PWSTR(buffer.as_mut_ptr()))) };
    if status.is_ok() {
        String::from_utf16_lossy(&buffer[..length.saturating_sub(1) as usize])
    } else {
        format!("Win32 {}", status.0)
    }
}
fn report(role: &str, hwnd: HWND, expected: &str) {
    let process = pid(hwnd);
    let property = match awl_platform::dock::window_aumid(hwnd) {
        Ok(Some(value)) => value,
        Ok(None) => "empty".into(),
        Err(error) => format!("{:#010x}", error.code().0),
    };
    let (aumid, package, path) = unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) {
            Ok(handle) => {
                let aumid = process_string(handle, GetApplicationUserModelId);
                let package = process_string(handle, GetPackageFullName);
                let mut buffer = vec![0; 32768];
                let mut length = buffer.len() as u32;
                let path = match QueryFullProcessImageNameW(
                    handle,
                    PROCESS_NAME_WIN32,
                    PWSTR(buffer.as_mut_ptr()),
                    &mut length,
                ) {
                    Ok(()) => String::from_utf16_lossy(&buffer[..length as usize]),
                    Err(error) => format!("{:#010x}", error.code().0),
                };
                let _ = CloseHandle(handle);
                (aumid, package, path)
            }
            Err(error) => (
                format!("OpenProcess {:#010x}", error.code().0),
                "unavailable".into(),
                "unavailable".into(),
            ),
        }
    };
    let key = if aumid == expected && property == expected {
        "window property and process AUMID"
    } else if aumid == expected {
        "process AUMID"
    } else if property == expected {
        "window property"
    } else if path.eq_ignore_ascii_case(expected) {
        "executable path"
    } else {
        "none"
    };
    println!(
        "| {role} | {process} | {} | {property} | {aumid} | {package} | {path} | {key} |",
        class(hwnd)
    );
}

fn probe(role: &str, process: u32, expected: &str, before: &[HWND]) -> windows::core::Result<bool> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        for hwnd in windows(None)? {
            if before.contains(&hwnd) || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
                continue;
            }
            let children = windows(Some(hwnd))?;
            let child = children
                .iter()
                .copied()
                .find(|&child| pid(child) == process);
            if pid(hwnd) != process && (class(hwnd) != "ApplicationFrameWindow" || child.is_none())
            {
                continue;
            }
            let owner = pid(hwnd);
            report(role, hwnd, expected);
            if let Some(child) = child.filter(|&child| pid(child) != owner) {
                report("Calculator child", child, expected);
            }
            let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
            if !root.0.is_null() && !before.contains(&root) && pid(root) == owner {
                unsafe { PostMessageW(Some(root), WM_CLOSE, WPARAM(0), LPARAM(0))? };
            } else {
                println!(
                    "Cleanup skipped: root is unavailable or was not verified as newly opened"
                );
            }
            return Ok(true);
        }
        sleep(Duration::from_millis(50));
    }
    println!("| {role} | {process} | timeout | | | | | no new matching HWND |");
    Ok(false)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _apartment = Apartment::new()?;
    println!(
        "| Fixture | PID | Class | Window property | Process AUMID | Package full name | Executable | Correct key |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    let calculator = (|| -> windows::core::Result<bool> {
        let id =
            calculator_id().inspect_err(|_| eprintln!("Calculator AppsFolder lookup failed"))?;
        println!("Calculator AppsFolder AUMID: {id}");
        let before = windows(None)?;
        let id_wide: Vec<_> = id.encode_utf16().chain([0]).collect();
        let manager: IApplicationActivationManager = unsafe {
            CoCreateInstance(
                &ApplicationActivationManager,
                None,
                CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER,
            )?
        };
        let process = unsafe {
            manager
                .ActivateApplication(PCWSTR(id_wide.as_ptr()), PCWSTR::null(), AO_NONE)
                .inspect_err(|_| eprintln!("Calculator ActivateApplication failed"))?
        };
        probe("Calculator top-level", process, &id, &before)
    })();
    if let Err(error) = &calculator {
        println!(
            "| Calculator | | | | | | | HRESULT {:#010x} |",
            error.code().0
        );
    }
    let system = PathBuf::from(std::env::var_os("SystemRoot").ok_or("missing SystemRoot")?);
    let classic = system.join("System32").join("winver.exe");
    let before = windows(None)?;
    let child = Command::new(&classic).spawn()?;
    let classic_found = probe("Winver", child.id(), &classic.to_string_lossy(), &before)?;
    if !matches!(calculator, Ok(true)) || !classic_found {
        return Err("identity run incomplete; see result table".into());
    }
    Ok(())
}
