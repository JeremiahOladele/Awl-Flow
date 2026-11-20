//! Standalone D0 activation target.
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{COLOR_WINDOW, HBRUSH},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::w,
};

unsafe extern "system" fn window(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "normal".into());
    unsafe {
        if mode == "elevated-launch" {
            let exe = std::env::current_exe()?;
            use std::os::windows::ffi::OsStrExt;
            let path: Vec<_> = exe.as_os_str().encode_wide().chain([0]).collect();
            let result = ShellExecuteW(
                None,
                w!("runas"),
                windows::core::PCWSTR(path.as_ptr()),
                w!("normal"),
                None,
                SW_SHOWNORMAL,
            );
            if result.0 as isize <= 32 {
                return Err(format!("ShellExecuteW runas returned {}", result.0 as isize).into());
            }
            return Ok(());
        }
        let style = match mode.as_str() {
            "normal" | "minimized" | "restored" => WINDOW_EX_STYLE(0),
            "topmost" => WS_EX_TOPMOST,
            _ => {
                return Err(
                    "expected normal, minimized, restored, topmost or elevated-launch".into(),
                );
            }
        };
        let module = GetModuleHandleW(None)?;
        let name = w!("AwlRustDockD0Fixture");
        let atom = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: module.into(),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut _),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: name,
            ..Default::default()
        });
        if atom == 0 {
            return Err(windows::core::Error::from_thread().into());
        }
        let hwnd = CreateWindowExW(
            style,
            name,
            w!("Awl D0 Fixture"),
            WS_OVERLAPPEDWINDOW,
            120,
            120,
            440,
            260,
            None,
            None,
            Some(module.into()),
            None,
        )?;
        let _ = ShowWindow(
            hwnd,
            if mode == "minimized" || mode == "restored" {
                SW_SHOWMINIMIZED
            } else {
                SW_SHOWNORMAL
            },
        );
        if mode == "restored" {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let mut message = MSG::default();
        loop {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(windows::core::Error::from_thread().into()),
                0 => return Ok(()),
                _ => {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}
