//! Real power requests. Tests must never call request(). No forced app termination.
use std::os::windows::process::CommandExt;
use windows::{
    Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*},
    core::*,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Sleep,
    Shutdown,
    Restart,
}
pub fn menu(hwnd: HWND, x: i32, y: i32) -> Result<Option<Action>> {
    unsafe {
        let mut point = POINT { x, y };
        let menu = CreatePopupMenu()?;
        let result = (|| {
            AppendMenuW(menu, MF_STRING, 1, w!("Sleep"))?;
            AppendMenuW(menu, MF_STRING, 2, w!("Shut down"))?;
            AppendMenuW(menu, MF_STRING, 3, w!("Restart"))?;
            windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut point).ok()?;
            let previous = GetForegroundWindow();
            let _ = SetForegroundWindow(hwnd);
            let chosen = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                point.x,
                point.y,
                Some(0),
                hwnd,
                None,
            )
            .0;
            let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
            if GetForegroundWindow() == hwnd
                && !previous.0.is_null()
                && IsWindow(Some(previous)).as_bool()
            {
                let _ = SetForegroundWindow(previous);
            }
            Ok(match chosen {
                1 => Some(Action::Sleep),
                2 => Some(Action::Shutdown),
                3 => Some(Action::Restart),
                _ => None,
            })
        })();
        let _ = DestroyMenu(menu);
        result
    }
}
#[repr(C)]
#[derive(Default)]
struct Privileges {
    count: u32,
    luid: LUID,
    attributes: u32,
}
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> BOOL;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut LUID) -> BOOL;
    fn AdjustTokenPrivileges(
        token: HANDLE,
        disable: BOOL,
        new: *const Privileges,
        length: u32,
        old: *mut Privileges,
        returned: *mut u32,
    ) -> BOOL;
}
#[link(name = "powrprof")]
unsafe extern "system" {
    fn SetSuspendState(hibernate: bool, force: bool, disable_wake: bool) -> bool;
}
fn shutdown_args(action: Action) -> Option<[&'static str; 3]> {
    match action {
        Action::Shutdown => Some(["/s", "/t", "0"]),
        Action::Restart => Some(["/r", "/t", "0"]),
        Action::Sleep => None,
    }
}
pub fn request(action: Action) -> std::io::Result<()> {
    if let Some(args) = shutdown_args(action) {
        let exe = std::path::PathBuf::from(
            std::env::var_os("SystemRoot")
                .ok_or_else(|| std::io::Error::other("SystemRoot unavailable"))?,
        )
        .join("System32/shutdown.exe");
        let status = std::process::Command::new(exe)
            .creation_flags(0x08000000)
            .args(args)
            .status()?;
        return if status.success() {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "power request exit {status}"
            )))
        };
    }
    unsafe {
        let mut token = HANDLE::default();
        if !OpenProcessToken(GetCurrentProcess(), 0x28, &mut token).as_bool() {
            return Err(std::io::Error::last_os_error());
        }
        let result = (|| {
            let mut state = Privileges {
                count: 1,
                ..Default::default()
            };
            if !LookupPrivilegeValueW(
                std::ptr::null(),
                w!("SeShutdownPrivilege").as_ptr(),
                &mut state.luid,
            )
            .as_bool()
            {
                return Err(std::io::Error::last_os_error());
            }
            state.attributes = 2;
            let mut old = Privileges::default();
            let mut returned = 0;
            SetLastError(ERROR_SUCCESS);
            if !AdjustTokenPrivileges(
                token,
                BOOL(0),
                &state,
                std::mem::size_of::<Privileges>() as u32,
                &mut old,
                &mut returned,
            )
            .as_bool()
                || GetLastError() != ERROR_SUCCESS
            {
                return Err(std::io::Error::last_os_error());
            }
            let result = if SetSuspendState(false, false, false) {
                Ok(())
            } else {
                Err(std::io::Error::last_os_error())
            };
            let _ = AdjustTokenPrivileges(
                token,
                BOOL(0),
                &old,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            result
        })();
        let _ = CloseHandle(token);
        result
    }
}

pub fn show_error(hwnd: HWND) {
    unsafe {
        MessageBoxW(
            Some(hwnd),
            w!("Windows could not complete the power request."),
            w!("Awl power"),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn action_plans_never_force_close_apps() {
        assert_eq!(shutdown_args(Action::Shutdown), Some(["/s", "/t", "0"]));
        assert_eq!(shutdown_args(Action::Restart), Some(["/r", "/t", "0"]));
        assert_eq!(shutdown_args(Action::Sleep), None);
    }
}
