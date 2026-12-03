//! D0-only foreground experiment. Automated clicks are posted messages.
use awl_platform::Apartment;
use std::{
    cell::Cell,
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{CreateSolidBrush, HBRUSH},
        System::{
            Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            Input::{GetCurrentInputMessageSource, IMDT_MOUSE, IMO_HARDWARE, INPUT_MESSAGE_SOURCE},
            Shell::{IVirtualDesktopManager, IsUserAnAdmin, VirtualDesktopManager},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, w},
};

const FLASH: usize = 0x8006;
thread_local! {
    static PHYSICAL: Cell<bool> = const { Cell::new(false) };
    static TARGET: Cell<(HWND, u32)> = const { Cell::new((HWND(std::ptr::null_mut()), 0)) };
    static FLASH_SEEN: Cell<bool> = const { Cell::new(false) };
    static SHELL_MESSAGE: Cell<u32> = const { Cell::new(0) };
    static ATTEMPT: Cell<Option<(bool, bool, bool)>> = const { Cell::new(None) };
    static DESKTOPS: std::cell::OnceCell<IVirtualDesktopManager> = const { std::cell::OnceCell::new() };
}

fn pid(hwnd: HWND) -> u32 {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut process)) };
    process
}

unsafe extern "system" fn handler(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        if message == SHELL_MESSAGE.get() && message != 0 {
            if wparam.0 == FLASH && lparam.0 == TARGET.get().0.0 as isize {
                FLASH_SEEN.set(true);
                println!("Target shell flash notification observed");
            }
            return LRESULT(0);
        }
        match message {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_LBUTTONUP => {
                if PHYSICAL.get() {
                    let mut source = INPUT_MESSAGE_SOURCE::default();
                    if GetCurrentInputMessageSource(&mut source).is_err()
                        || source.originId != IMO_HARDWARE
                        || source.deviceType != IMDT_MOUSE
                    {
                        return LRESULT(0);
                    }
                }
                let (target, process) = TARGET.get();
                if pid(target) != process || process == 0 {
                    println!("Skipped: fixture HWND is unavailable");
                    return LRESULT(0);
                }
                let current = DESKTOPS.with(|manager| {
                    manager
                        .get()
                        .and_then(|manager| manager.IsWindowOnCurrentVirtualDesktop(target).ok())
                });
                if !current.is_some_and(|value| value.as_bool()) {
                    println!("Skipped: fixture is off desktop or desktop query failed");
                    return LRESULT(0);
                }
                let already = GetForegroundWindow() == target;
                let minimized = IsIconic(target).as_bool();
                FLASH_SEEN.set(false);
                if minimized || !PHYSICAL.get() {
                    let _ = ShowWindow(target, SW_RESTORE);
                }
                let accepted = SetForegroundWindow(target).as_bool();
                ATTEMPT.set(Some((already, minimized, accepted)));
                println!(
                    "Click: already_foreground={already} initially_minimized={minimized} SetForegroundWindow={accepted} foreground_now={} restored_now={}",
                    GetForegroundWindow() == target,
                    !IsIconic(target).as_bool()
                );
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

unsafe extern "system" fn find_fixture(hwnd: HWND, context: LPARAM) -> BOOL {
    let search = unsafe { &mut *(context.0 as *mut (u32, HWND)) };
    if pid(hwnd) == search.0 && unsafe { IsWindowVisible(hwnd) }.as_bool() {
        let mut class = [0; 64];
        let length = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
        if String::from_utf16_lossy(&class[..length]) == "AwlRustDockD0Fixture" {
            search.1 = hwnd;
        }
    }
    true.into()
}

fn fixture(process: u32) -> windows::core::Result<HWND> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut search = (process, HWND::default());
    while Instant::now() < deadline {
        unsafe {
            EnumWindows(
                Some(find_fixture),
                LPARAM((&mut search as *mut (u32, HWND)) as isize),
            )?
        };
        if !search.1.is_invalid() {
            return Ok(search.1);
        }
        sleep(Duration::from_millis(25));
    }
    Err(windows::core::Error::new(
        windows::core::HRESULT(0x800705b4u32 as i32),
        "fixture HWND timeout",
    ))
}

fn automatic(overlay: HWND, shell_hook: bool) -> Result<(), Box<dyn std::error::Error>> {
    let fixture_exe = std::env::current_exe()?.with_file_name("dock_d0_fixture.exe");
    for (case, mode) in [
        ("normal", "normal"),
        ("minimized", "minimized"),
        ("restored", "minimized"),
        ("topmost", "topmost"),
    ] {
        let mut child = Command::new(&fixture_exe).arg(mode).spawn()?;
        let target = match fixture(child.id()) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                println!("{case}: {error}");
                // Only this exact spawned child, whose HWND never appeared.
                let _ = child.kill();
                let _ = child.wait();
                continue;
            }
        };
        let mut holder = Command::new(&fixture_exe).arg("normal").spawn()?;
        let holder_window = fixture(holder.id())?;
        let result = unsafe {
            TARGET.set((target, child.id()));
            ATTEMPT.set(None);
            if case == "restored" {
                let _ = ShowWindow(target, SW_SHOWNOACTIVATE);
                if IsIconic(target).as_bool() {
                    let _ = ShowWindow(target, SW_RESTORE);
                }
            }
            let minimized = IsIconic(target).as_bool();
            let topmost = GetWindowLongW(target, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
            let baseline_matches =
                minimized == (case == "minimized") && topmost == (case == "topmost");
            let _ = SetForegroundWindow(holder_window);
            println!(
                "{case}: control_foreground={}",
                GetForegroundWindow() == holder_window
            );
            PostMessageW(Some(overlay), WM_LBUTTONUP, WPARAM(0), LPARAM(0)).map(|()| {
                let deadline = Instant::now() + Duration::from_millis(750);
                while Instant::now() < deadline {
                    let mut message = MSG::default();
                    while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&message);
                    }
                    sleep(Duration::from_millis(10));
                }
                let foreground = GetForegroundWindow() == target;
                let restored = !IsIconic(target).as_bool();
                let outcome = match ATTEMPT.get() {
                    _ if !baseline_matches => "invalid baseline",
                    None => "skipped",
                    Some((true, _, _)) => "already foreground",
                    Some((false, _, _)) if foreground && restored => "focused",
                    Some(_) => "denied",
                };
                let flash = if !shell_hook { "unavailable" } else if FLASH_SEEN.get() { "observed" } else { "no notification" };
                println!("{case}: {outcome}; foreground={foreground} restored={restored} shell_flash={flash}");
            })
        };
        if pid(target) == child.id() {
            unsafe { PostMessageW(Some(target), WM_CLOSE, WPARAM(0), LPARAM(0))? };
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while child.try_wait()?.is_none() && Instant::now() < deadline {
            sleep(Duration::from_millis(25));
        }
        if pid(holder_window) == holder.id() {
            unsafe { PostMessageW(Some(holder_window), WM_CLOSE, WPARAM(0), LPARAM(0))? };
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while holder.try_wait()?.is_none() && Instant::now() < deadline {
            sleep(Duration::from_millis(25));
        }
        result?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _apartment = Apartment::new()?;
    let manual = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => None,
        [flag, pid] if flag == "--physical-click" => Some(pid.parse::<u32>()?),
        _ => return Err("usage: dock_d0_overlay [--physical-click PID]".into()),
    };
    PHYSICAL.set(manual.is_some());
    if let Some(process) = manual {
        TARGET.set((fixture(process)?, process));
    }
    unsafe {
        if IsUserAnAdmin().as_bool() {
            return Err("overlay must run without elevation".into());
        }
        let manager: IVirtualDesktopManager =
            CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER)?;
        DESKTOPS.with(|slot| {
            let _ = slot.set(manager);
        });
        let module = GetModuleHandleW(None)?;
        let class = w!("AwlRustDockD0Overlay");
        let brush = CreateSolidBrush(COLORREF(0x000000e0));
        if brush.is_invalid() {
            return Err(windows::core::Error::from_thread().into());
        }
        let atom = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(handler),
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_HAND)?,
            hbrBackground: HBRUSH(brush.0),
            lpszClassName: class,
            ..Default::default()
        });
        if atom == 0 {
            return Err(windows::core::Error::from_thread().into());
        }
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class,
            w!("Awl D0 activation control"),
            WS_POPUP,
            32,
            32,
            80,
            48,
            None,
            None,
            Some(module.into()),
            None,
        )?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SHELL_MESSAGE.set(RegisterWindowMessageW(w!("SHELLHOOK")));
        let shell_hook = SHELL_MESSAGE.get() != 0 && RegisterShellHookWindow(hwnd).as_bool();
        let result = if manual.is_some() {
            println!(
                "Physical-click overlay ready. Windows must identify the red-area click as hardware mouse input."
            );
            let mut message = MSG::default();
            loop {
                match GetMessageW(&mut message, None, 0, 0).0 {
                    -1 => break Err(windows::core::Error::from_thread().into()),
                    0 => break Ok(()),
                    _ => {
                        DispatchMessageW(&message);
                    }
                }
            }
        } else {
            println!("Posted-message mode. No explicit foreground grant or hardware click.");
            automatic(hwnd, shell_hook)
        };
        if shell_hook {
            let _ = DeregisterShellHookWindow(hwnd);
        }
        DestroyWindow(hwnd)?;
        UnregisterClassW(class, Some(module.into()))?;

        result
    }
}
