//! Native lifetime/input-region boundary. Called only on the UI thread.
pub mod tracking;
use awl_core::{BorderField, FrameGeometry, Rect};
use std::sync::Mutex;
static CAPTURED: Mutex<Vec<(i32, i32)>> = Mutex::new(Vec::new());
pub fn captured_clicks() -> Vec<(i32, i32)> {
    CAPTURED.lock().map(|v| v.clone()).unwrap_or_default()
}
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

const CLASS: PCWSTR = w!("Awl.RustDev.B1.FrameOverlay");
const QUIT_ID: i32 = 0x4157;

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if tracking::shell_message(message, wparam, lparam) {
        return LRESULT(0);
    }
    // No pointers/state borrowed across callback reentrancy. Never panic in this boundary.
    match message {
        WM_ERASEBKGND => LRESULT(1),
        WM_LBUTTONDOWN => {
            if let Ok(mut hits) = CAPTURED.lock()
                && hits.len() < 1024
            {
                hits.push((
                    (lparam.0 as u16 as i16) as i32,
                    ((lparam.0 >> 16) as u16 as i16) as i32,
                ));
            }
            LRESULT(0)
        }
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
                w!("Awl Rust Dev — B1"),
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
        Rect {
            x: 0,
            y: 0,
            width: self.monitor.bounds.width,
            height: self.monitor.bounds.height,
        }
    }
    pub fn apply_region(&self, frame: &FrameGeometry) -> Result<(u128, u128)> {
        self.apply_region_excluding(frame, &[])
    }
    pub fn apply_region_excluding(
        &self,
        frame: &FrameGeometry,
        excluded: &[Rect],
    ) -> Result<(u128, u128)> {
        let start = std::time::Instant::now();
        let expanded = Region::for_frame(frame)?;
        for b in excluded {
            let cut = Region::new(unsafe { CreateRectRgn(b.x, b.y, b.right(), b.bottom()) })?;
            if unsafe { CombineRgn(Some(expanded.0), Some(expanded.0), Some(cut.0), RGN_DIFF) }
                == RGN_ERROR
            {
                return Err(Error::from_thread());
            }
        }
        let build = start.elapsed().as_micros();
        let install = std::time::Instant::now();
        if unsafe { SetWindowRgn(self.hwnd, Some(expanded.0), false) } == 0 {
            return Err(Error::from_thread());
        }
        // Successful install transfers ownership to OS, failure leaves RAII ownership local.
        std::mem::forget(expanded);
        Ok((build, install.elapsed().as_micros()))
    }
    /// Installs an owner-authorized motion superset derived from the shared contour.
    pub fn apply_motion_region(&self, source: &Region, excluded: &[Rect]) -> Result<(u128, u128)> {
        let start = std::time::Instant::now();
        let copy = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
        if unsafe { CombineRgn(Some(copy.0), Some(source.0), Some(source.0), RGN_COPY) }
            == RGN_ERROR
        {
            return Err(Error::from_thread());
        }
        for r in excluded {
            let cut = Region::new(unsafe { CreateRectRgn(r.x, r.y, r.right(), r.bottom()) })?;
            if unsafe { CombineRgn(Some(copy.0), Some(copy.0), Some(cut.0), RGN_DIFF) } == RGN_ERROR
            {
                return Err(Error::from_thread());
            }
        }
        let build = start.elapsed().as_micros();
        let install = std::time::Instant::now();
        if unsafe { SetWindowRgn(self.hwnd, Some(copy.0), false) } == 0 {
            return Err(Error::from_thread());
        }
        std::mem::forget(copy);
        Ok((build, install.elapsed().as_micros()))
    }
    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn show(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn probe(&self, frame: &FrameGeometry, field: &BorderField) -> Result<Vec<String>> {
        let region = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
        if unsafe { GetWindowRgn(self.hwnd, region.0) } == RGN_ERROR {
            return Err(Error::from_thread());
        }
        let scale = self.dpi as f64 / 96.;
        let mut rows = Vec::new();
        let mut tested = 0;
        let mut failures = 0;
        // Only test points outside documented2px fringe and clear from system screen boundary.
        for y in (4..frame.outer.height - 4).step_by(13) {
            for x in (4..frame.outer.width - 4).step_by(13) {
                let value = field.sample(x as f64 / scale, y as f64 / scale) * scale;
                if value.abs() < 3. {
                    continue;
                }
                let expected = value < 0.;
                let actual = unsafe { PtInRegion(region.0, x, y) }.as_bool();
                let target = unsafe {
                    WindowFromPoint(POINT {
                        x: self.monitor.bounds.x + x,
                        y: self.monitor.bounds.y + y,
                    })
                };
                // Explorer taskbar/shell can be topmost; report sampled region mismatch separately.
                if actual != expected {
                    failures += 1
                }
                if tested % 200 == 0 {
                    let mut pid = 0;
                    unsafe {
                        GetWindowThreadProcessId(target, Some(&mut pid));
                    }
                    rows.push(format!("probe=grid local=({x},{y}) field_px={value:.4} region={actual} expected={expected} target={target:?} target_pid={pid} own_overlay={}",target==self.hwnd));
                }
                tested += 1;
            }
        }
        rows.push(format!(
            "native_region_grid tested={tested} mismatches={failures} aa_fringe_physical_px=2"
        ));
        if failures != 0 {
            return Err(Error::new(
                E_FAIL,
                format!("region differs from field at{failures} grid points"),
            ));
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

/// Owned native input region built from the exact shared contour polygons.
pub struct Region(HRGN);
impl Region {
    pub fn for_frame(frame: &FrameGeometry) -> Result<Self> {
        let mut points = Vec::new();
        let mut counts = Vec::new();
        for p in &frame.polygons {
            let mut ring: Vec<POINT> = p
                .iter()
                .map(|v| POINT {
                    x: v.x.round() as i32,
                    y: v.y.round() as i32,
                })
                .collect();
            ring.dedup_by(|a, b| a.x == b.x && a.y == b.y);
            if ring.len() >= 3 {
                counts.push(ring.len() as i32);
                points.extend(ring)
            }
        }
        let base = Region::new(if points.is_empty() {
            unsafe { CreateRectRgn(0, 0, 0, 0) }
        } else {
            unsafe { CreatePolyPolygonRgn(points.as_ptr(), &counts, ALTERNATE) }
        })?;
        let expanded = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
        if unsafe { CombineRgn(Some(expanded.0), Some(base.0), Some(base.0), RGN_COPY) }
            == RGN_ERROR
        {
            return Err(Error::from_thread());
        }
        // Cover diagonal antialiasing too; cap added pixels against the floating contour below.
        // GDI rounding can lose a subpixel wedge altogether. Add a contour halo
        // directly. Each added integer point is within 2 physical pixels of the path.
        let mut halo = std::collections::HashSet::<(i32, i32)>::new();
        for ring in &frame.polygons {
            for i in 0..ring.len() {
                let a = ring[i];
                let b = ring[(i + 1) % ring.len()];
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let len2 = dx * dx + dy * dy;
                for y in ((a.y.min(b.y).floor() as i32 - 2).max(0))
                    ..=((a.y.max(b.y).ceil() as i32 + 2).min(frame.outer.height - 1))
                {
                    for x in ((a.x.min(b.x).floor() as i32 - 2).max(0))
                        ..=((a.x.max(b.x).ceil() as i32 + 2).min(frame.outer.width - 1))
                    {
                        let t = if len2 == 0. {
                            0.
                        } else {
                            (((x as f64 - a.x) * dx + (y as f64 - a.y) * dy) / len2).clamp(0., 1.)
                        };
                        let d2 =
                            (x as f64 - a.x - t * dx).powi(2) + (y as f64 - a.y - t * dy).powi(2);
                        if d2 <= 4. {
                            halo.insert((y, x));
                        }
                    }
                }
            }
        }
        let mut halo: Vec<_> = halo.into_iter().collect();
        halo.sort_unstable();
        let mut i = 0;
        let mut runs = Vec::<RECT>::new();
        while i < halo.len() {
            let (y, start) = halo[i];
            let mut end = start + 1;
            i += 1;
            while i < halo.len() && halo[i] == (y, end) {
                end += 1;
                i += 1;
            }
            runs.push(RECT {
                left: start,
                top: y,
                right: end,
                bottom: y + 1,
            });
        }
        if !runs.is_empty() {
            let header = RGNDATAHEADER {
                dwSize: std::mem::size_of::<RGNDATAHEADER>() as u32,
                iType: RDH_RECTANGLES,
                nCount: runs.len() as u32,
                nRgnSize: (runs.len() * std::mem::size_of::<RECT>()) as u32,
                rcBound: RECT {
                    left: 0,
                    top: 0,
                    right: frame.outer.width,
                    bottom: frame.outer.height,
                },
            };
            // u32 backing gives required DWORD alignment. Header and sorted, non-overlapping
            // row rectangles are copied into contiguous RGNDATA; the native API reads synchronously.
            let bytes =
                std::mem::size_of::<RGNDATAHEADER>() + runs.len() * std::mem::size_of::<RECT>();
            let mut data = vec![0u32; bytes / 4];
            unsafe {
                std::ptr::copy_nonoverlapping(
                    &header as *const _ as *const u8,
                    data.as_mut_ptr() as *mut u8,
                    std::mem::size_of::<RGNDATAHEADER>(),
                );
                std::ptr::copy_nonoverlapping(
                    runs.as_ptr() as *const u8,
                    (data.as_mut_ptr() as *mut u8).add(std::mem::size_of::<RGNDATAHEADER>()),
                    runs.len() * std::mem::size_of::<RECT>(),
                );
            }
            let halo_region = Region::new(unsafe {
                ExtCreateRegion(None, bytes as u32, data.as_ptr() as *const RGNDATA)
            })?;
            if unsafe {
                CombineRgn(
                    Some(expanded.0),
                    Some(expanded.0),
                    Some(halo_region.0),
                    RGN_OR,
                )
            } == RGN_ERROR
            {
                return Err(Error::from_thread());
            }
        }
        let bounds =
            Region::new(unsafe { CreateRectRgn(0, 0, frame.outer.width, frame.outer.height) })?;
        if unsafe { CombineRgn(Some(expanded.0), Some(expanded.0), Some(bounds.0), RGN_AND) }
            == RGN_ERROR
        {
            return Err(Error::from_thread());
        }
        Ok(expanded)
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        unsafe { PtInRegion(self.0, x, y) }.as_bool()
    }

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
    message_loop_events(|| Ok(()))
}
pub fn message_loop_events(mut update: impl FnMut() -> Result<()>) -> Result<()> {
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
        if message.message == tracking::TRACK_WAKE {
            update()?;
        }
    }
}

/// Vsync work exists only during an active finite transition; GetMessage blocks otherwise.
pub fn message_loop_motion(mut update: impl FnMut() -> Result<bool>) -> Result<()> {
    let mut active = false;
    loop {
        let mut message = MSG::default();
        if !active {
            let status = unsafe { GetMessageW(&mut message, None, 0, 0) }.0;
            if status == -1 {
                return Err(Error::from_thread());
            }
            if status == 0 {
                return Ok(());
            }
            if message.message == WM_HOTKEY && message.wParam.0 == QUIT_ID as usize {
                return Ok(());
            }
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            if message.message == tracking::TRACK_WAKE {
                active = update()?;
            }
        } else {
            unsafe {
                windows::Win32::Graphics::Dwm::DwmFlush()?;
            }
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                if message.message == WM_QUIT
                    || (message.message == WM_HOTKEY && message.wParam.0 == QUIT_ID as usize)
                {
                    return Ok(());
                }
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            active = update()?;
        }
    }
}

pub type NativeError = windows::core::Error;
pub fn native_error(message: String) -> NativeError {
    NativeError::new(E_FAIL, message)
}

/// Pump only already queued startup messages, after subscription and enumeration.
pub fn reconcile_startup_messages() -> Result<()> {
    let mut msg = MSG::default();
    for _ in 0..4096 {
        if !unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            return Ok(());
        }
        if msg.message == WM_QUIT {
            return Err(Error::new(E_FAIL, "shutdown during startup reconciliation"));
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Err(Error::new(E_FAIL, "startup message budget exceeded"))
}

/// Diagnostic process CPU counter; includes scoped contour workers (100ns units).
pub fn process_cpu_100ns() -> Result<u64> {
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exited,
            &mut kernel,
            &mut user,
        )?;
    }
    let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
    Ok(ticks(kernel) + ticks(user))
}
