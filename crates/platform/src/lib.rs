//! Native lifetime/input-region boundary for the 1a spike. Called only on the UI thread.
use awl_core::{FrameGeometry, Rect};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub struct Apartment;
impl Apartment {
    pub fn new() -> Result<Self> {
        // SAFETY: startup thread initializes STA before creating windows/COM resources.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

#[derive(Debug, Clone)]
pub struct Monitor {
    pub name: String,
    pub bounds: Rect,
    pub work: Rect,
}
fn rect(value: RECT) -> Rect {
    Rect {
        x: value.left,
        y: value.top,
        width: value.right - value.left,
        height: value.bottom - value.top,
    }
}

pub fn monitors() -> Result<Vec<Monitor>> {
    struct Enumeration {
        items: Vec<Monitor>,
        error: bool,
    }
    unsafe extern "system" fn callback(
        monitor: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        // SAFETY: LPARAM points to the live Enumeration for synchronous EnumDisplayMonitors.
        let state = unsafe { &mut *(data.0 as *mut Enumeration) };
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(monitor, &mut info as *mut _ as *mut MONITORINFO) }.as_bool() {
            state.error = true;
            return BOOL(0);
        }
        let len = info
            .szDevice
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(info.szDevice.len());
        state.items.push(Monitor {
            name: String::from_utf16_lossy(&info.szDevice[..len]),
            bounds: rect(info.monitorInfo.rcMonitor),
            work: rect(info.monitorInfo.rcWork),
        });
        BOOL(1)
    }
    let mut state = Enumeration {
        items: Vec::new(),
        error: false,
    };
    if !unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(callback),
            LPARAM(&mut state as *mut _ as isize),
        )
    }
    .as_bool()
        || state.error
    {
        return Err(Error::from_thread());
    }
    if state.items.is_empty() {
        return Err(Error::new(E_FAIL, "no active monitors"));
    }
    Ok(state.items)
}

const CLASS: PCWSTR = w!("Awl.Phase1.FrameOverlay");
const QUIT_ID: i32 = 0x4157;

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // No pointers/state borrowed across callback reentrancy. Never panic in this boundary.
    match message {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            unsafe {
                BeginPaint(hwnd, &mut paint);
                let _ = EndPaint(hwnd, &paint);
            }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_CLOSE => {
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

pub fn register_class() -> Result<()> {
    let instance = unsafe { GetModuleHandleW(None)? };
    let class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: instance.into(),
        lpszClassName: CLASS,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW)? },
        ..Default::default()
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}

/// Requests graceful shutdown only of the exact Awl overlay class (no simulated input).
pub fn request_shutdown() -> Result<()> {
    let hwnd = unsafe { FindWindowW(CLASS, None)? };
    unsafe {
        PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
    }
    Ok(())
}

pub struct Overlay {
    pub hwnd: HWND,
    pub monitor: Monitor,
    pub dpi: u32,
}
impl Overlay {
    pub fn new(monitor: Monitor) -> Result<Self> {
        let b = monitor.bounds;
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
                CLASS,
                w!("Awl frame — checkpoint 1a"),
                WS_POPUP,
                b.x,
                b.y,
                b.width,
                b.height,
                None,
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?
        };
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        if dpi == 0 {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return Err(Error::new(E_FAIL, "GetDpiForWindow returned zero"));
        }
        Ok(Self { hwnd, monitor, dpi })
    }

    pub fn frame_bounds(&self) -> Rect {
        // Preserve existing Explorer/appbar reservation in 1a without changing any OS setting.
        let m = &self.monitor;
        Rect {
            x: m.work.x - m.bounds.x,
            y: m.work.y - m.bounds.y,
            width: m.work.width,
            height: m.work.height,
        }
    }

    pub fn apply_region(&self, frame: &FrameGeometry) -> Result<()> {
        let b = frame.outer;
        let outer = Region::new(unsafe { CreateRectRgn(b.x, b.y, b.right(), b.bottom()) })?;
        let points: Vec<POINT> = frame
            .hole
            .iter()
            .map(|p| POINT { x: p.x, y: p.y })
            .collect();
        let hole = Region::new(unsafe { CreatePolygonRgn(&points, ALTERNATE) })?;
        if unsafe { CombineRgn(Some(outer.0), Some(outer.0), Some(hole.0), RGN_DIFF) } == RGN_ERROR
        {
            return Err(Error::from_thread());
        }
        if unsafe { SetWindowRgn(self.hwnd, Some(outer.0), false) } == 0 {
            return Err(Error::from_thread());
        }
        // SAFETY: successful SetWindowRgn transfers outer ownership; hole remains ours.
        std::mem::forget(outer);
        Ok(())
    }

    pub fn show(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn probe(&self, frame: &FrameGeometry) -> Result<Vec<String>> {
        let region = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
        if unsafe { GetWindowRgn(self.hwnd, region.0) } == RGN_ERROR {
            return Err(Error::from_thread());
        }
        let mut rows = Vec::new();
        let i = frame.inner;
        let r = frame.radius;
        for (name, x, y, expected) in [
            ("hole-center", i.x + i.width / 2, i.y + i.height / 2, false),
            ("hole-top-left", i.x + r + 2, i.y + 2, false),
            (
                "hole-bottom-right",
                i.right() - r - 2,
                i.bottom() - 2,
                false,
            ),
            (
                "frame-top",
                frame.outer.x + frame.outer.width / 2,
                frame.outer.y + 1,
                true,
            ),
            (
                "frame-left",
                frame.outer.x + 1,
                frame.outer.y + frame.outer.height / 2,
                true,
            ),
        ] {
            let in_region = unsafe { PtInRegion(region.0, x, y) }.as_bool();
            let screen = POINT {
                x: self.monitor.bounds.x + x,
                y: self.monitor.bounds.y + y,
            };
            let target = unsafe { WindowFromPoint(screen) };
            let ours = target == self.hwnd;
            let mut pid = 0;
            unsafe {
                GetWindowThreadProcessId(target, Some(&mut pid));
            }
            rows.push(format!("probe={name} screen=({}, {}) region={in_region} target={:?} target_pid={pid} own_overlay={ours} expected_region={expected}", screen.x, screen.y, target));
            if in_region != expected || ours != expected || target.0.is_null() || pid == 0 {
                return Err(Error::new(
                    E_FAIL,
                    format!(
                        "native region/WindowFromPoint probe failed: {}",
                        rows.last().unwrap()
                    ),
                ));
            }
        }
        Ok(rows)
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

struct Region(HRGN);
impl Region {
    fn new(handle: HRGN) -> Result<Self> {
        if handle.0.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Self(handle))
        }
    }
}
impl Drop for Region {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}

pub struct QuitHotkey;
impl QuitHotkey {
    pub fn new() -> Result<Self> {
        unsafe {
            RegisterHotKey(
                None,
                QUIT_ID,
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                u32::from(b'Q'),
            )?;
        }
        Ok(Self)
    }
}
impl Drop for QuitHotkey {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(None, QUIT_ID);
        }
    }
}

/// Blocks indefinitely at rest. Returns for shutdown; no timer, animation or polling loop.
pub fn message_loop() -> Result<()> {
    let mut message = MSG::default();
    loop {
        let status = unsafe { GetMessageW(&mut message, None, 0, 0) }.0;
        if status == -1 {
            return Err(Error::from_thread());
        }
        if status == 0 || (message.message == WM_HOTKEY && message.wParam.0 == QUIT_ID as usize) {
            return Ok(());
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
