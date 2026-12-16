//! Native lifetime/input-region boundary. Called only on the UI thread.
pub mod autostart;
pub mod capture;
pub mod clock;
pub mod desktop_layer;
pub mod web_player;
pub mod awl_web;
pub mod dialog;
pub mod display_mode;
pub mod dock;
mod dock_property;
pub mod edge_reveal;
pub mod file_dialog;
pub mod http;
pub mod image_convert;
pub mod keep_awake;
pub mod alarm;
pub mod app_volume;
pub mod media;
pub mod media_compress;
pub mod meter;
pub mod motion;
pub mod notification_access;
pub mod notification_feed;
pub mod performance;
pub mod pointer;
pub mod power;
pub mod radio_control;
pub mod recorder;
pub mod sound;
pub mod system_status;
pub mod taskbar_guard;
pub mod taskbar_pins;
pub mod tray;
pub mod tracking;
pub mod usage;
pub mod wifi;
use awl_core::{BorderField, FrameGeometry, Rect};
use std::sync::{Arc, Condvar, Mutex, mpsc};
type DockClick = (usize, i32, i32);
static DOCK_CLICKS: Mutex<Vec<DockClick>> = Mutex::new(Vec::new());

pub fn take_dock_clicks() -> Vec<DockClick> {
    DOCK_CLICKS
        .lock()
        .map(|mut clicks| std::mem::take(&mut *clicks))
        .unwrap_or_default()
}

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
    if message == WM_COPYDATA {
        return unsafe { wallpaper_switch::message(lparam) };
    }
    // AWL_145: wheel turns for the Media library (search keeps its own).
    if message == WM_MOUSEWHEEL {
        pointer::wheel(hwnd, wparam, lparam);
    }
    if app_search::message(hwnd, message, wparam, lparam) {
        return LRESULT(0);
    }
    pointer::record(hwnd, message, wparam, lparam);
    clock::message(hwnd, message);
    wallpaper::changed(message);
    if message == WM_DEVICECHANGE {
        system_status::device_changed();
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
        WM_LBUTTONUP => {
            if let Ok(mut clicks) = DOCK_CLICKS.lock()
                && clicks.len() < 128
            {
                clicks.push((
                    hwnd.0 as usize,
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
        WM_MOUSEACTIVATE => LRESULT(if app_search::active_window(hwnd) {
            MA_ACTIVATE
        } else {
            MA_NOACTIVATE
        } as isize),
        WM_CLOSE => {
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        // Awl Capture's move cursor over a drawn region (else the class arrow).
        WM_SETCURSOR
            if (lparam.0 & 0xFFFF) as u32 == HTCLIENT
                && MOVE_CURSOR.load(std::sync::atomic::Ordering::Acquire) =>
        {
            unsafe {
                if let Ok(c) = LoadCursorW(None, IDC_SIZEALL) {
                    SetCursor(Some(c));
                }
            }
            LRESULT(1)
        }
        WM_HOTKEY if wparam.0 == ESCAPE_ID as usize => {
            ESCAPE.store(true, std::sync::atomic::Ordering::Release);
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
        hIcon: unsafe { LoadIconW(Some(instance.into()), PCWSTR(1usize as *const u16)) }
            .unwrap_or_default(),
        ..Default::default()
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        return Err(Error::from_thread());
    }
    Ok(())
}

/// Requests graceful shutdown only of the exact Awl overlay class (no simulated input).
pub fn request_shutdown() -> Result<()> {
    request_shutdown_for(None)
}

/// Another process already shows Awl Flow's overlay (AWL_101 B2: the
/// single-instance check, which the quit hotkey used to do on the side).
pub fn running_elsewhere() -> bool {
    let me = std::process::id();
    let mut previous = None;
    loop {
        let Ok(hwnd) = (unsafe { FindWindowExW(None, previous, CLASS, None) }) else {
            return false;
        };
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        if owner != me {
            return true;
        }
        previous = Some(hwnd);
    }
}

pub fn request_shutdown_for(pid: Option<u32>) -> Result<()> {
    let mut previous = None;
    let hwnd = loop {
        let hwnd = unsafe { FindWindowExW(None, previous, CLASS, None)? };
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        if pid.is_none_or(|pid| pid == owner) {
            break hwnd;
        }
        previous = Some(hwnd);
    };
    unsafe {
        PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
    }
    Ok(())
}

pub struct Overlay {
    pub hwnd: HWND,
    pub monitor: Monitor,
    pub dpi: u32,
    /// While set (Awl Capture's layer is up), the window region is the whole
    /// monitor and the shell's own region installs are skipped.
    region_lock: std::cell::Cell<bool>,
    /// Awl Capture's recording pill: a rectangle added to every region.
    region_extra: std::cell::Cell<Option<Rect>>,
}
impl Overlay {
    pub fn new(monitor: Monitor) -> Result<Self> {
        let b = monitor.bounds;
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
                CLASS,
                w!("Awl Flow"),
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
        // A system backdrop paints the entire monitor-sized HWND, including
        // transparent content holes. Keep all shell paint in the existing
        // premultiplied composition surfaces, at startup and after recovery.
        unsafe {
            use windows::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute};
            let backdrop: i32 = 1; // DWMSBT_NONE; unsupported older Windows keeps its default.
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const _ as *const _,
                std::mem::size_of_val(&backdrop) as u32,
            );
        }
        let dpi = unsafe { GetDpiForWindow(hwnd) };
        if dpi == 0 {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return Err(Error::new(E_FAIL, "GetDpiForWindow returned zero"));
        }
        Ok(Self {
            hwnd,
            monitor,
            dpi,
            region_lock: std::cell::Cell::new(false),
            region_extra: std::cell::Cell::new(None),
        })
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
    /// Awl Capture (AWL_CAPTURE_SCREENSHOTS.md): `true` makes the whole
    /// monitor the window region and holds it; `false` releases the hold
    /// (the caller then installs the shell's region again).
    pub fn lock_full_region(&self, on: bool) -> Result<()> {
        self.region_lock.set(false);
        if on {
            let b = self.frame_bounds();
            let full = Region::new(unsafe { CreateRectRgn(0, 0, b.width, b.height) })?;
            if unsafe { SetWindowRgn(self.hwnd, Some(full.0), true) } == 0 {
                return Err(Error::from_thread());
            }
            std::mem::forget(full);
            self.region_lock.set(true);
        }
        Ok(())
    }
    pub fn region_locked(&self) -> bool {
        self.region_lock.get()
    }
    /// Awl Capture step 2: `Some` adds the recording pill's rectangle
    /// (window-relative pixels) to the window region, now and in every later
    /// install, so it takes clicks; `None` stops adding it (the caller then
    /// installs the shell's region again).
    pub fn set_extra_region(&self, extra: Option<Rect>) -> Result<()> {
        self.region_extra.set(extra);
        if extra.is_some() && !self.region_lock.get() {
            let current = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
            if unsafe { GetWindowRgn(self.hwnd, current.0) } == RGN_ERROR {
                return Err(Error::from_thread());
            }
            self.add_extra(&current)?;
            if unsafe { SetWindowRgn(self.hwnd, Some(current.0), true) } == 0 {
                return Err(Error::from_thread());
            }
            std::mem::forget(current);
        }
        Ok(())
    }
    fn add_extra(&self, region: &Region) -> Result<()> {
        if let Some(r) = self.region_extra.get() {
            let add = Region::new(unsafe { CreateRectRgn(r.x, r.y, r.right(), r.bottom()) })?;
            if unsafe { CombineRgn(Some(region.0), Some(region.0), Some(add.0), RGN_OR) }
                == RGN_ERROR
            {
                return Err(Error::from_thread());
            }
        }
        Ok(())
    }
    pub fn apply_region_excluding(
        &self,
        frame: &FrameGeometry,
        excluded: &[Rect],
    ) -> Result<(u128, u128)> {
        if self.region_lock.get() {
            return Ok((0, 0));
        }
        let start = std::time::Instant::now();
        let expanded = exact_input_region(frame, excluded)?;
        self.add_extra(&expanded)?;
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
        if self.region_lock.get() {
            return Ok((0, 0));
        }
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
        self.add_extra(&copy)?;
        let build = start.elapsed().as_micros();
        let install = std::time::Instant::now();
        if unsafe { SetWindowRgn(self.hwnd, Some(copy.0), false) } == 0 {
            return Err(Error::from_thread());
        }
        std::mem::forget(copy);
        Ok((build, install.elapsed().as_micros()))
    }
    pub fn install_prepared_region(&self, region: Region) -> Result<u128> {
        if self.region_lock.get() {
            return Ok(0);
        }
        self.add_extra(&region)?;
        let install = std::time::Instant::now();
        if unsafe { SetWindowRgn(self.hwnd, Some(region.0), false) } == 0 {
            return Err(Error::from_thread());
        }
        std::mem::forget(region);
        Ok(install.elapsed().as_micros())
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
// GDI regions are process-wide objects. The worker transfers unique ownership to
// the UI thread; the handle is never accessed concurrently.
unsafe impl Send for Region {}
impl Region {
    pub fn for_frame(frame: &FrameGeometry) -> Result<Self> {
        Self::for_frame_storage(frame, true)
    }
    fn for_frame_storage(frame: &FrameGeometry, optimized: bool) -> Result<Self> {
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
            if optimized && ring.len() >= 3 {
                if ring
                    .first()
                    .zip(ring.last())
                    .is_some_and(|(a, b)| a.x == b.x && a.y == b.y)
                {
                    ring.pop();
                }
                let n = ring.len();
                ring = (0..n)
                    .filter_map(|i| {
                        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
                        let between = |a: i32, b: i32, c: i32| a.min(c) <= b && b <= a.max(c);
                        let straight = (a.x == b.x && b.x == c.x && between(a.y, b.y, c.y))
                            || (a.y == b.y && b.y == c.y && between(a.x, b.x, c.x));
                        (!straight).then_some(b)
                    })
                    .collect();
            }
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
        // Bounded2MiB bitset for ordinary viewports; retain sparse storage above
        // that cap. Pixel membership and the existing2px fringe are identical.
        let width = frame.outer.width as usize;
        let pixels = width.checked_mul(frame.outer.height as usize);
        let mut dense = if optimized && pixels.is_some_and(|n| n <= 16 * 1024 * 1024) {
            Some(vec![0u64; pixels.unwrap().div_ceil(64)])
        } else {
            None
        };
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
                            if let Some(bits) = &mut dense {
                                let pixel = y as usize * width + x as usize;
                                bits[pixel / 64] |= 1u64 << (pixel % 64);
                            } else {
                                halo.insert((y, x));
                            }
                        }
                    }
                }
            }
        }
        let halo: Vec<_> = if let Some(bits) = dense {
            let mut ordered = Vec::new();
            for (block, word) in bits.into_iter().enumerate() {
                let mut remaining = word;
                while remaining != 0 {
                    let pixel = block * 64 + remaining.trailing_zeros() as usize;
                    ordered.push(((pixel / width) as i32, (pixel % width) as i32));
                    remaining &= remaining - 1;
                }
            }
            ordered
        } else {
            let mut ordered: Vec<_> = halo.into_iter().collect();
            ordered.sort_unstable();
            ordered
        };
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
    pub fn for_frame_simplified(
        frame: &FrameGeometry,
        tolerance: f64,
    ) -> Result<(Self, usize, usize, bool)> {
        if !tolerance.is_finite() || !(0. ..=0.25).contains(&tolerance) {
            return Err(Error::new(
                E_INVALIDARG,
                "invalid region simplification tolerance",
            ));
        }
        let original_vertices = frame.vertex_count;
        let mut used_fallback = false;
        let polygons = frame
            .polygons
            .iter()
            .map(|ring| match simplify_closed_ring(ring, tolerance) {
                Some(value) => value,
                None => {
                    used_fallback = true;
                    ring.clone()
                }
            })
            .collect::<Vec<_>>();
        let simplified_vertices = polygons.iter().map(Vec::len).sum();
        let simplified = FrameGeometry {
            outer: frame.outer,
            strips: frame.strips.clone(),
            polygons,
            contour_micros: frame.contour_micros,
            vertex_count: simplified_vertices,
            labels: Vec::new(),
        };
        Ok((
            Self::for_frame(&simplified)?,
            original_vertices,
            simplified_vertices,
            used_fallback,
        ))
    }
    pub fn union_with(&mut self, other: &Region) -> Result<()> {
        if unsafe { CombineRgn(Some(self.0), Some(self.0), Some(other.0), RGN_OR) } == RGN_ERROR {
            return Err(Error::from_thread());
        }
        Ok(())
    }

    pub fn subtract_rects(&mut self, excluded: &[Rect]) -> Result<()> {
        for r in excluded {
            let cut = Region::new(unsafe { CreateRectRgn(r.x, r.y, r.right(), r.bottom()) })?;
            if unsafe { CombineRgn(Some(self.0), Some(self.0), Some(cut.0), RGN_DIFF) } == RGN_ERROR
            {
                return Err(Error::from_thread());
            }
        }
        Ok(())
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

fn point_segment_distance(p: awl_core::Point, a: awl_core::Point, b: awl_core::Point) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx * dx + dy * dy;
    let t = if length == 0. {
        0.
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0., 1.)
    };
    (p.x - a.x - t * dx).hypot(p.y - a.y - t * dy)
}
fn rdp_open(points: &[awl_core::Point], tolerance: f64) -> Vec<awl_core::Point> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut farthest = (0usize, 0f64);
    for (index, point) in points[1..points.len() - 1].iter().enumerate() {
        let distance = point_segment_distance(*point, points[0], points[points.len() - 1]);
        if distance > farthest.1 {
            farthest = (index + 1, distance);
        }
    }
    if farthest.1 <= tolerance {
        return vec![points[0], points[points.len() - 1]];
    }
    let mut left = rdp_open(&points[..=farthest.0], tolerance);
    let right = rdp_open(&points[farthest.0..], tolerance);
    left.pop();
    left.extend(right);
    left
}
fn signed_area(points: &[awl_core::Point]) -> f64 {
    (0..points.len())
        .map(|i| {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            a.x * b.y - b.x * a.y
        })
        .sum::<f64>()
        / 2.
}
fn cross(a: awl_core::Point, b: awl_core::Point, c: awl_core::Point) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}
fn ring_is_simple(points: &[awl_core::Point]) -> bool {
    if points.len() > 2048 {
        return false;
    }
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        for j in i + 1..points.len() {
            if j == i || j == (i + 1) % points.len() || (j + 1) % points.len() == i {
                continue;
            }
            let c = points[j];
            let d = points[(j + 1) % points.len()];
            if cross(a, b, c) * cross(a, b, d) <= 0. && cross(c, d, a) * cross(c, d, b) <= 0. {
                return false;
            }
        }
    }
    true
}
fn simplify_closed_ring(
    points: &[awl_core::Point],
    tolerance: f64,
) -> Option<Vec<awl_core::Point>> {
    if points.len() < 4 || tolerance == 0. {
        return Some(points.to_vec());
    }
    let anchor = points[0];
    let split = points
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|(_, a), (_, b)| {
            ((a.x - anchor.x).powi(2) + (a.y - anchor.y).powi(2))
                .total_cmp(&((b.x - anchor.x).powi(2) + (b.y - anchor.y).powi(2)))
        })?
        .0;
    if split == 0 || split + 1 >= points.len() {
        return None;
    }
    let mut first = rdp_open(&points[..=split], tolerance);
    let mut second_chain = points[split..].to_vec();
    second_chain.push(points[0]);
    let second = rdp_open(&second_chain, tolerance);
    first.pop();
    first.extend(second);
    if first.last() == first.first() {
        first.pop();
    }
    first.dedup();
    let original_area = signed_area(points);
    let simplified_area = signed_area(&first);
    let max_error = points
        .iter()
        .map(|point| {
            (0..first.len())
                .map(|i| point_segment_distance(*point, first[i], first[(i + 1) % first.len()]))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0f64, f64::max);
    if first.len() < 3
        || original_area.signum() != simplified_area.signum()
        || simplified_area.abs() < 0.25
        || max_error > tolerance + 1e-9
        || !ring_is_simple(&first)
    {
        None
    } else {
        Some(first)
    }
}

pub const EXACT_REGION_READY_MESSAGE: u32 = WM_APP + 17;

/// The exact input region for a frame minus opaque cuts. Shared by the
/// synchronous path and the live worker so both install identical regions.
pub fn exact_input_region(frame: &FrameGeometry, excluded: &[Rect]) -> Result<Region> {
    let expanded = Region::for_frame(frame)?;
    for b in excluded {
        let cut = Region::new(unsafe { CreateRectRgn(b.x, b.y, b.right(), b.bottom()) })?;
        if unsafe { CombineRgn(Some(expanded.0), Some(expanded.0), Some(cut.0), RGN_DIFF) }
            == RGN_ERROR
        {
            return Err(Error::from_thread());
        }
    }
    Ok(expanded)
}

struct ExactRegionRequest {
    monitor: usize,
    generation: u64,
    outer: Rect,
    dpi: u32,
    field: BorderField,
    excluded: Vec<Rect>,
    /// Live input during motion (owner decision 2026-12-01): exact cached input
    /// frame and the synchronous path's region, installable while moving.
    live: bool,
}
pub struct PreparedRegion {
    pub live: bool,
    pub frame: FrameGeometry,
    pub monitor: usize,
    pub generation: u64,
    pub region: Region,
    pub contour_micros: u128,
    pub build_micros: u128,
    pub original_vertices: usize,
    pub simplified_vertices: usize,
    pub simplification_fallback: bool,
}
impl PreparedRegion {
    pub fn is_current(&self, requested: &[u64], moving: bool) -> bool {
        (self.live || !moving) && requested.get(self.monitor) == Some(&self.generation)
    }
}
pub struct ExactRegionFailure {
    pub monitor: usize,
    pub generation: u64,
    pub message: String,
}
pub enum ExactRegionCompletion {
    Ready(PreparedRegion),
    Failed(ExactRegionFailure),
}
#[derive(Default)]
struct ExactRegionState {
    pending: Option<ExactRegionRequest>,
    shutdown: bool,
    wake_hwnd: isize,
    /// The worker is deliberately capped at one thread. During visible motion it
    /// yields CPU time to the UI/render thread; exact latest-only work still
    /// completes after settling.
    lower_priority: bool,
}
pub struct ExactRegionWorker {
    state: Arc<(Mutex<ExactRegionState>, Condvar)>,
    receiver: mpsc::Receiver<ExactRegionCompletion>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl ExactRegionWorker {
    pub fn new(wake_hwnd: HWND) -> Self {
        let state = Arc::new((
            Mutex::new(ExactRegionState {
                pending: None,
                shutdown: false,
                wake_hwnd: wake_hwnd.0 as isize,
                lower_priority: false,
            }),
            Condvar::new(),
        ));
        let worker_state = state.clone();
        let (sender, receiver) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut lowered = false;
            let mut live_caches: std::collections::HashMap<usize, awl_core::ContourCache> =
                Default::default();
            loop {
                let (request, lower_priority) = {
                    let (lock, condition) = &*worker_state;
                    let mut state = lock.lock().unwrap_or_else(|p| p.into_inner());
                    while state.pending.is_none() && !state.shutdown {
                        state = condition.wait(state).unwrap_or_else(|p| p.into_inner());
                    }
                    if state.shutdown {
                        return;
                    }
                    (
                        state.pending.take().expect("pending exact-region request"),
                        state.lower_priority,
                    )
                };
                if lower_priority != lowered {
                    unsafe {
                        let priority = if lower_priority {
                            windows::Win32::System::Threading::THREAD_PRIORITY_BELOW_NORMAL
                        } else {
                            windows::Win32::System::Threading::THREAD_PRIORITY_NORMAL
                        };
                        let _ = windows::Win32::System::Threading::SetThreadPriority(
                            windows::Win32::System::Threading::GetCurrentThread(),
                            priority,
                        );
                    }
                    lowered = lower_priority;
                }
                let started = std::time::Instant::now();
                let result = if request.live {
                    let cache = live_caches.entry(request.monitor).or_default();
                    FrameGeometry::input_from_field_cached(
                        request.outer,
                        request.dpi,
                        &request.field,
                        cache,
                    )
                    .map_err(str::to_owned)
                    .and_then(|frame| {
                        let contour_micros = frame.contour_micros;
                        exact_input_region(&frame, &request.excluded)
                            .map_err(|error| error.to_string())
                            .map(|region| PreparedRegion {
                                live: true,
                                monitor: request.monitor,
                                generation: request.generation,
                                region,
                                frame,
                                contour_micros,
                                build_micros: started.elapsed().as_micros(),
                                original_vertices: 0,
                                simplified_vertices: 0,
                                simplification_fallback: false,
                            })
                    })
                } else {
                    FrameGeometry::from_field(request.outer, request.dpi, &request.field)
                        .map_err(str::to_owned)
                        .and_then(|frame| {
                            let contour_micros = frame.contour_micros;
                            Region::for_frame_simplified(&frame, 0.25)
                                .map_err(|error| error.to_string())
                                .and_then(|(mut region, original, simplified, fallback)| {
                                    region
                                        .subtract_rects(&request.excluded)
                                        .map_err(|error| error.to_string())?;
                                    Ok(PreparedRegion {
                                        live: false,
                                        monitor: request.monitor,
                                        generation: request.generation,
                                        region,
                                        frame,
                                        contour_micros,
                                        build_micros: started.elapsed().as_micros(),
                                        original_vertices: original,
                                        simplified_vertices: simplified,
                                        simplification_fallback: fallback,
                                    })
                                })
                        })
                };
                let newer_pending = {
                    let (lock, _) = &*worker_state;
                    lock.lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .pending
                        .as_ref()
                        .is_some_and(|pending| pending.generation > request.generation)
                };
                // Settle jobs are superseded by newer requests. A live result is
                // still delivered: it is newer than the last installed live input.
                if newer_pending && !request.live {
                    continue;
                }
                let completion = match result {
                    Ok(value) => ExactRegionCompletion::Ready(value),
                    Err(message) => ExactRegionCompletion::Failed(ExactRegionFailure {
                        monitor: request.monitor,
                        generation: request.generation,
                        message,
                    }),
                };
                if sender.send(completion).is_err() {
                    return;
                }
                let wake = {
                    let (lock, _) = &*worker_state;
                    lock.lock().unwrap_or_else(|p| p.into_inner()).wake_hwnd
                };
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(wake as *mut std::ffi::c_void)),
                        EXACT_REGION_READY_MESSAGE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        });
        Self {
            state,
            receiver,
            thread: Some(thread),
        }
    }
    pub fn set_wake_hwnd(&self, wake_hwnd: HWND) {
        let (lock, _) = &*self.state;
        lock.lock().unwrap_or_else(|p| p.into_inner()).wake_hwnd = wake_hwnd.0 as isize;
    }
    /// There is one worker (therefore always <= the approved two-thread cap).
    /// This only changes OS scheduling priority; it never changes field math,
    /// latest-only coalescing, or the exact settled region.
    pub fn set_motion_active(&self, active: bool) {
        let (lock, condition) = &*self.state;
        let mut state = lock.lock().unwrap_or_else(|p| p.into_inner());
        if state.lower_priority != active {
            state.lower_priority = active;
            condition.notify_one();
        }
    }
    pub fn submit(
        &self,
        monitor: usize,
        generation: u64,
        outer: Rect,
        dpi: u32,
        field: BorderField,
        excluded: Vec<Rect>,
    ) {
        let (lock, condition) = &*self.state;
        let mut state = lock.lock().unwrap_or_else(|p| p.into_inner());
        state.pending = Some(ExactRegionRequest {
            monitor,
            generation,
            outer,
            dpi,
            field,
            excluded,
            live: false,
        });
        condition.notify_one();
    }
    /// Live exact input while geometry moves; latest-wins like `submit`.
    pub fn submit_live(
        &self,
        monitor: usize,
        generation: u64,
        outer: Rect,
        dpi: u32,
        field: BorderField,
        excluded: Vec<Rect>,
    ) {
        let (lock, condition) = &*self.state;
        let mut state = lock.lock().unwrap_or_else(|p| p.into_inner());
        state.pending = Some(ExactRegionRequest {
            monitor,
            generation,
            outer,
            dpi,
            field,
            excluded,
            live: true,
        });
        // Live input must not be starved by the below-normal motion priority.
        state.lower_priority = false;
        condition.notify_one();
    }
    pub fn try_recv(&self) -> Option<ExactRegionCompletion> {
        self.receiver.try_recv().ok()
    }
}
impl Drop for ExactRegionWorker {
    fn drop(&mut self) {
        let (lock, condition) = &*self.state;
        lock.lock().unwrap_or_else(|p| p.into_inner()).shutdown = true;
        condition.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Esc while a click-to-close panel is open (PERFORMANCE_PANEL.md):
/// registered on that overlay only while the panel is open.
// Its own id: the quit hotkey is 0x4157 (sharing it made Esc quit Awl).
const ESCAPE_ID: i32 = 0x415B;
static ESCAPE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn escape_hotkey(hwnd: HWND, on: bool) -> bool {
    unsafe {
        if on {
            RegisterHotKey(Some(hwnd), ESCAPE_ID, MOD_NOREPEAT, u32::from(VK_ESCAPE.0)).is_ok()
        } else {
            UnregisterHotKey(Some(hwnd), ESCAPE_ID).is_ok()
        }
    }
}
static MOVE_CURSOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Show the move cursor over Awl's overlays (`false`: the arrow). Applied at
/// once when it changes, without waiting for the pointer to move.
pub fn set_move_cursor(on: bool) {
    if MOVE_CURSOR.swap(on, std::sync::atomic::Ordering::AcqRel) != on {
        unsafe {
            if let Ok(c) = LoadCursorW(None, if on { IDC_SIZEALL } else { IDC_ARROW }) {
                SetCursor(Some(c));
            }
        }
    }
}
/// Whether Esc was pressed since the last call.
pub fn take_escape() -> bool {
    ESCAPE.swap(false, std::sync::atomic::Ordering::AcqRel)
}
/// AWL_110.md game mode: Ctrl+Alt+Shift+G hides Awl everywhere until
/// pressed again. Process-wide, never saved (Awl starts with it off).
const GAME_ID: i32 = 0x4147;
static GAME_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn game_mode() -> bool {
    GAME_MODE.load(std::sync::atomic::Ordering::Relaxed)
}
/// Flip game mode; returns the new state.
pub fn toggle_game_mode() -> bool {
    flip(&GAME_MODE)
}
/// Turn game mode on or off from a click (AWL_133.md status window). The
/// main loop sees the change at its next update, as with the hotkey.
pub fn set_game_mode(on: bool) {
    GAME_MODE.store(on, std::sync::atomic::Ordering::Release);
}
fn flip(flag: &std::sync::atomic::AtomicBool) -> bool {
    !flag.fetch_xor(true, std::sync::atomic::Ordering::AcqRel)
}
#[cfg(test)]
mod game_tests {
    #[test]
    fn g1_game_mode_starts_off_and_toggles() {
        // The process flag starts off (no test flips it: the edge tests read it).
        assert!(!super::game_mode());
        let flag = std::sync::atomic::AtomicBool::new(false);
        assert!(super::flip(&flag));
        assert!(!super::flip(&flag));
        assert!(super::flip(&flag));
    }
}
fn game_hotkey(message: &MSG) -> bool {
    message.message == WM_HOTKEY && message.wParam.0 == GAME_ID as usize
}
pub struct GameHotkey;
impl GameHotkey {
    pub fn new() -> Result<Self> {
        unsafe {
            RegisterHotKey(
                None,
                GAME_ID,
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                u32::from(b'G'),
            )?;
        }
        Ok(Self)
    }
}
impl Drop for GameHotkey {
    fn drop(&mut self) {
        unsafe {
            let _ = UnregisterHotKey(None, GAME_ID);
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

/// AWL_145: Ctrl is held now.
pub fn ctrl_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL};
    unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 }
}
/// AWL_148: Shift is held for the key message being handled now.
pub fn shift_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};
    unsafe { GetKeyState(VK_SHIFT.0 as i32) < 0 }
}
/// AWL_145: the primary mouse button is held now.
pub fn primary_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SWAPBUTTON};
    let button = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { VK_RBUTTON } else { VK_LBUTTON };
    unsafe { GetAsyncKeyState(button.0 as i32) < 0 }
}
/// AWL_144: run Awl in Windows' High priority class. Programs Awl starts
/// still begin at Normal (Windows passes on only Idle and Below normal).
pub fn raise_priority() -> bool {
    use windows::Win32::System::Threading::{GetCurrentProcess, HIGH_PRIORITY_CLASS, SetPriorityClass};
    unsafe { SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS) }.is_ok()
}
/// A worker's result is ready (the updater, AWL_100.md): one wake per result.
pub const UPDATE_WAKE: u32 = WM_APP + 45;
/// The calling thread, for `wake_thread`.
pub fn current_thread() -> u32 {
    unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }
}
/// Wake the overlay thread `thread` once.
pub fn wake_thread(thread: u32) {
    let _ = unsafe { PostThreadMessageW(thread, UPDATE_WAKE, WPARAM(0), LPARAM(0)) };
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
        if game_hotkey(&message) {
            toggle_game_mode();
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if message.message == tracking::TRACK_WAKE
            || message.message == dock::READY
            || message.message == pointer::WAKE
            || message.message == UPDATE_WAKE
            || message.message == EXACT_REGION_READY_MESSAGE
            || game_hotkey(&message)
        {
            update()?;
        }
    }
}

/// Vsync work exists only during an active finite transition; GetMessage blocks otherwise.
/// Existing compositor frame pace, shared with native animation checks.
pub fn pace_animation_frame() -> Result<()> {
    unsafe { windows::Win32::Graphics::Dwm::DwmFlush() }
}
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
            if game_hotkey(&message) {
                toggle_game_mode();
            }
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            if message.message == tracking::TRACK_WAKE
                || message.message == dock::READY
                || message.message == pointer::WAKE
                || message.message == UPDATE_WAKE
                || message.message == EXACT_REGION_READY_MESSAGE
                || matches!(
                    message.message,
                    WM_LBUTTONDOWN
                        | WM_MOUSEMOVE
                        | WM_LBUTTONUP
                        | WM_CAPTURECHANGED
                        | WM_CANCELMODE
                        | WM_KEYDOWN
                        | WM_HOTKEY
                )
            {
                active = update()?;
            }
        } else {
            pace_animation_frame()?;
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                if message.message == WM_QUIT
                    || (message.message == WM_HOTKEY && message.wParam.0 == QUIT_ID as usize)
                {
                    return Ok(());
                }
                if game_hotkey(&message) {
                    toggle_game_mode();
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

/// Diagnostic process handle counter; returns current total open handle count.
pub fn process_handle_count() -> u32 {
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};
    let mut count = 0u32;
    unsafe {
        let _ = GetProcessHandleCount(GetCurrentProcess(), &mut count);
    }
    count
}

pub mod background;

pub mod image;

pub mod quick_controls;
pub mod screen_snapshot;
pub mod wallpaper;
mod wallpaper_capture;
pub mod wallpaper_set;
pub mod wallpaper_still;
pub mod wallpaper_switch;

pub mod app_search;

pub mod app_catalog;

#[cfg(test)]
mod animation_region_tests {
    use super::*;
    #[test]
    fn optimized_region_is_exactly_equal_to_original_storage() {
        use awl_core::{BorderField, BorderSpec, app_search, quick_controls};
        for section in [
            app_search::section(320., 280.),
            quick_controls::Panel::section(320., 280.),
        ] {
            let depth = section.depth;
            let base = BorderField::new(320., 280., BorderSpec::default())
                .unwrap()
                .with_sections(vec![section], 40.)
                .unwrap();
            for p in [0., 0.15, 0.5, 0.85, 1.] {
                let f = base.clone().with_section_depths(&[depth * p]).unwrap();
                let frame = FrameGeometry::from_field(
                    awl_core::Rect {
                        x: 0,
                        y: 0,
                        width: 320,
                        height: 280,
                    },
                    96,
                    &f,
                )
                .unwrap();
                let a = Region::for_frame_storage(&frame, false).unwrap();
                let b = Region::for_frame(&frame).unwrap();
                assert!(unsafe { EqualRgn(a.0, b.0) }.as_bool());
            }
        }
    }
}

#[cfg(test)]
mod identity_side_effect_tests {
    use super::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_F24;
    const TEST_ID: i32 = 0x5a11;
    fn register() -> Result<()> {
        unsafe {
            RegisterHotKey(
                None,
                TEST_ID,
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                u32::from(VK_F24.0),
            )
        }
    }
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe {
                let _ = UnregisterHotKey(None, TEST_ID);
            }
        }
    }
    #[test]
    #[ignore = "native private F24 chord exclusivity/release; no hardware keys, no product launch"]
    fn native_hotkey_exclusive_across_threads_and_reusable() {
        register().unwrap();
        let guard = Guard;
        let blocked = std::thread::spawn(|| match register() {
            Ok(()) => {
                drop(Guard);
                false
            }
            Err(_) => true,
        })
        .join()
        .unwrap();
        assert!(blocked);
        drop(guard);
        std::thread::spawn(|| {
            register().unwrap();
            drop(Guard);
        })
        .join()
        .unwrap();
        println!(
            "identity_hotkey independent_threads=true second_blocked=true released=true hardware_keys_generated=false"
        );
    }
}

#[cfg(test)]
mod escape_hotkey_tests {
    use super::*;
    /// 0.5.1 bug fix: Esc (Awl Capture, the Performance panel) must not end
    /// Awl. A posted Esc hotkey, then a wake: the loop must reach the wake.
    #[test]
    fn escape_hotkey_does_not_quit_the_message_loop() {
        unsafe {
            let thread = windows::Win32::System::Threading::GetCurrentThreadId();
            PostThreadMessageW(thread, WM_HOTKEY, WPARAM(ESCAPE_ID as usize), LPARAM(0)).unwrap();
            PostThreadMessageW(thread, pointer::WAKE, WPARAM(0), LPARAM(0)).unwrap();
        }
        let mut woke = false;
        let result = message_loop_events(|| {
            woke = true;
            Err(Error::from(E_ABORT))
        });
        assert!(
            woke && result.is_err(),
            "Esc ended the loop as the quit hotkey"
        );
    }
}

#[cfg(test)]
mod priority_tests {
    /// AWL_144 R1: Awl's process goes to the High class (the test process
    /// here; Normal is restored after).
    #[test]
    fn r1_raise_priority() {
        use windows::Win32::System::Threading::*;
        assert!(super::raise_priority());
        let class = unsafe { GetPriorityClass(GetCurrentProcess()) };
        unsafe {
            let _ = SetPriorityClass(GetCurrentProcess(), NORMAL_PRIORITY_CLASS);
        }
        assert_eq!(class, HIGH_PRIORITY_CLASS.0);
    }
}
