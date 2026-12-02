//! Explicit, transient wallpaper transition backend. No wallpaper picker or idle polling.
use super::*;
use awl_core::wallpaper_reveal::Shape;
use std::sync::Mutex;

const TAG: usize = 0x41574c52;
const COVER: PCWSTR = w!("Awl.Wallpaper.Transition");
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetTickCount64() -> u64;
    fn CreateMutexW(attributes: *const std::ffi::c_void, owner: BOOL, name: PCWSTR) -> HANDLE;
}
pub struct SwitchLock(HANDLE);
impl SwitchLock {
    pub fn acquire() -> Result<Self> {
        let handle =
            unsafe { CreateMutexW(std::ptr::null(), BOOL(0), w!("Local\\Awl.WallpaperSwitch")) };
        if handle.is_invalid() {
            return Err(Error::from_thread());
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return Err(Error::new(E_FAIL, "Another wallpaper switch is active"));
        }
        Ok(Self(handle))
    }
}
impl Drop for SwitchLock {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub fn ticks() -> u64 {
    unsafe { GetTickCount64() }
}
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Reveal {
    pub monitor: u32,
    pub sides: u32,
    pub rotation: f32,
    pub duration_ms: u32,
    pub started: u64,
    pub colors: [f32; 12],
    pub stage: u32,
    pub reserved: u32,
}
impl Reveal {
    pub fn shape(self) -> Shape {
        Shape {
            sides: self.sides,
            rotation: self.rotation,
        }
    }
    pub fn progress(self) -> f32 {
        ticks().saturating_sub(self.started) as f32 / self.duration_ms as f32
    }
    pub fn theme(self) -> awl_core::theme::Theme {
        awl_core::theme::Theme {
            border: self.colors[0..4].try_into().unwrap(),
            hover: self.colors[4..8].try_into().unwrap(),
            text: self.colors[8..12].try_into().unwrap(),
            themed: true,
        }
    }
    fn valid(self) -> bool {
        self.stage <= 2
            && self.monitor < 32
            && self.shape().valid()
            && (200..=5000).contains(&self.duration_ms)
            && self.started.abs_diff(ticks()) < if self.stage == 0 { 25000 } else { 10000 }
            && self
                .colors
                .iter()
                .all(|c| c.is_finite() && (0. ..=1.).contains(c))
    }
}
#[repr(C)]
struct CopyData {
    tag: usize,
    len: u32,
    data: *const std::ffi::c_void,
}
static PENDING: Mutex<Option<Reveal>> = Mutex::new(None);
pub fn take() -> Option<Reveal> {
    PENDING.lock().ok()?.take()
}
pub(crate) unsafe fn message(lparam: LPARAM) -> LRESULT {
    if lparam.0 == 0 {
        return LRESULT(0);
    }
    let data = unsafe { &*(lparam.0 as *const CopyData) };
    if data.tag != TAG || data.len as usize != std::mem::size_of::<Reveal>() || data.data.is_null()
    {
        return LRESULT(0);
    }
    let event = unsafe { std::ptr::read_unaligned(data.data.cast::<Reveal>()) };
    if !event.valid() {
        return LRESULT(0);
    }
    let Ok(mut slot) = PENDING.lock() else {
        return LRESULT(0);
    };
    if let Some(previous) = *slot {
        if previous.monitor != event.monitor {
            return LRESULT(0);
        }
        if previous.stage == 0 && event.stage == 2 {
            *slot = None;
            return LRESULT(1);
        }
    }
    *slot = Some(event);
    wallpaper::wake(wallpaper::thread_id());
    LRESULT(1)
}
pub fn awl_window() -> Result<HWND> {
    unsafe { FindWindowW(CLASS, None) }
}
pub fn announce(event: &Reveal) -> Result<()> {
    let hwnd = awl_window()?;
    let data = CopyData {
        tag: TAG,
        len: std::mem::size_of::<Reveal>() as u32,
        data: (event as *const Reveal).cast(),
    };
    let mut reply = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const _ as isize),
            SMTO_ABORTIFHUNG,
            1000,
            Some(&mut reply),
        )
    };
    if sent.0 == 0 || reply != 1 {
        return Err(Error::new(E_FAIL, "Awl did not accept wallpaper reveal"));
    }
    Ok(())
}
unsafe extern "system" fn cover_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => LRESULT(1),
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}
/// Frozen old wallpaper only. Layer belongs to the desktop host, below apps and Awl.
pub struct Cover {
    hwnd: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    data: *mut u8,
    /// The old frame; darkened in place once the dim has faded in.
    pixels: Vec<u8>,
    /// A still target drawn inside the shape (a local wallpaper switch).
    next: Option<Vec<u8>>,
    /// The dim is applied to `pixels` (WALLPAPER_SWITCHING.md, 2026-12-02).
    dimmed: bool,
    pub bounds: Rect,
    pub capture_method: &'static str,
}
/// The host of a cover over a still Windows wallpaper. Prefer Progman's
/// visible WorkerW child, the composed wallpaper layer below the icons (the
/// same host an Engine cover uses): Progman itself has no redirection
/// surface, so its layered children never show (2026-12-02). Otherwise the
/// window that holds the desktop icons, with the cover just below them.
fn still_host() -> Option<HWND> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None).ok()?;
        if let Ok(layer) = FindWindowExW(Some(progman), None, w!("WorkerW"), None) {
            if IsWindowVisible(layer).as_bool() {
                return Some(layer);
            }
        }
        if FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None).is_ok() {
            return Some(progman);
        }
        let mut worker = None;
        while let Ok(w) = FindWindowExW(None, worker, w!("WorkerW"), None) {
            if FindWindowExW(Some(w), None, w!("SHELLDLL_DefView"), None).is_ok() {
                return Some(w);
            }
            worker = Some(w);
        }
        Some(progman)
    }
}
impl Cover {
    pub fn from_replay(bounds: Rect, replay: &mut ReplayWindow) -> Result<Self> {
        let source = wallpaper::source_window(bounds, true)?;
        let parent = wallpaper::desktop_host(source)
            .ok_or_else(|| Error::new(E_FAIL, "Current wallpaper desktop host disappeared"))?;
        replay.validate()?;
        let frame = replay.bounds()?;
        if frame.width != bounds.width || frame.height != bounds.height {
            return Err(Error::new(
                E_BOUNDS,
                "Replay render window does not match monitor size",
            ));
        }
        let pixels = match super::wallpaper_capture::capture_window(replay.hwnd, frame) {
            Ok(p) => p,
            Err(gpu) => wallpaper::gdi_pixels(replay.hwnd, frame, frame.width, frame.height)
                .ok_or_else(|| {
                    Error::new(E_FAIL, format!("Replay frame capture unavailable: {gpu}"))
                })?,
        };
        if !pixels
            .chunks_exact(4)
            .any(|p| p[..3].iter().any(|v| *v > 3))
        {
            return Err(Error::new(
                E_FAIL,
                "Replay has not produced a nonblack frame yet",
            ));
        }
        // Capture the ordinary top-level window before changing ownership: a
        // hidden root owner can make a window ineligible for Windows capture.
        if replay.owner.is_none() {
            replay.owner = Some(ReplayOwner::bind(replay.hwnd)?);
        }
        let mut cover = Self::from_pixels(parent, bounds, pixels)?;
        cover.capture_method = "wallpaper-engine-replay";
        Ok(cover)
    }
    /// A cover over a still Windows wallpaper (`pixels` rendered from its file).
    pub fn still(bounds: Rect, pixels: Vec<u8>) -> Result<Self> {
        let parent =
            still_host().ok_or_else(|| Error::new(E_FAIL, "Desktop icon host unavailable"))?;
        let mut cover = Self::from_pixels(parent, bounds, pixels)?;
        cover.capture_method = "windows-still-wallpaper";
        Ok(cover)
    }
    /// Draw this still frame inside the shape instead of a hole (local target).
    pub fn set_next(&mut self, pixels: Vec<u8>) -> Result<()> {
        if pixels.len() != self.pixels.len() {
            return Err(Error::new(E_INVALIDARG, "Invalid new wallpaper frame"));
        }
        self.next = Some(pixels);
        Ok(())
    }
    /// Show the old frame darkened by `amount` (the dim fading in).
    pub fn dim_to(&mut self, amount: f32) -> Result<()> {
        if self.dimmed {
            return Ok(());
        }
        let dest = unsafe { std::slice::from_raw_parts_mut(self.data, self.pixels.len()) };
        darken(&self.pixels, dest, amount);
        self.present()?;
        self.raise_front()
    }
    /// Apply the full dim to the old frame once, so each reveal frame only copies.
    fn bake_dim(&mut self) {
        if !self.dimmed {
            let source = self.pixels.clone();
            darken(&source, &mut self.pixels, awl_core::wallpaper_reveal::DIM);
            self.dimmed = true;
        }
    }
    /// After a full reveal of a still target: keep showing it (also if the
    /// window must be recreated) until the real wallpaper is in place.
    pub fn finish(&mut self) -> Result<()> {
        if let Some(next) = self.next.take() {
            self.pixels = next;
            self.dimmed = true;
            let dest = unsafe { std::slice::from_raw_parts_mut(self.data, self.pixels.len()) };
            dest.copy_from_slice(&self.pixels);
            self.present()?;
        }
        self.raise_front()
    }
    pub fn capture(bounds: Rect) -> Result<Self> {
        let (source, pixels, method) = wallpaper::transition_pixels(bounds)?;
        let parent = wallpaper::desktop_host(source)
            .ok_or_else(|| Error::new(E_FAIL, "Wallpaper has no supported desktop host"))?;
        let mut cover = Self::from_pixels(parent, bounds, pixels)?;
        cover.capture_method = method;
        Ok(cover)
    }
    fn from_pixels(parent: HWND, bounds: Rect, pixels: Vec<u8>) -> Result<Self> {
        if bounds.width <= 0
            || bounds.height <= 0
            || pixels.len() != bounds.width as usize * bounds.height as usize * 4
        {
            return Err(Error::new(E_INVALIDARG, "Invalid wallpaper frame"));
        }
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let wc = WNDCLASSW {
                lpfnWndProc: Some(cover_proc),
                hInstance: instance.into(),
                lpszClassName: COVER,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(Error::from_thread());
            }
            let mut position = POINT {
                x: bounds.x,
                y: bounds.y,
            };
            let _ = ScreenToClient(parent, &mut position);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                COVER,
                w!("Awl wallpaper transition"),
                WS_CHILD,
                position.x,
                position.y,
                bounds.width,
                bounds.height,
                Some(parent),
                None,
                Some(instance.into()),
                None,
            )?;
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: bounds.width,
                    biHeight: -bounds.height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut data = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut data, None, 0)
            {
                Ok(v) => v,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, bitmap.into());
            let cover = Self {
                hwnd,
                dc,
                bitmap,
                old,
                data: data.cast(),
                pixels,
                next: None,
                dimmed: false,
                bounds,
                capture_method: "synthetic",
            };
            std::ptr::copy_nonoverlapping(cover.pixels.as_ptr(), cover.data, cover.pixels.len());
            cover
                .present()
                .map_err(|e| Error::new(e.code(), format!("UpdateLayeredWindow failed: {e}")))?;
            // Keep Explorer's icon layer above the cover if it shares this host.
            let icons =
                FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None).unwrap_or(HWND_TOP);
            SetWindowPos(
                hwnd,
                Some(icons),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
            Ok(cover)
        }
    }
    fn present(&self) -> Result<()> {
        let size = SIZE {
            cx: self.bounds.width,
            cy: self.bounds.height,
        };
        let source = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                None,
                Some(&size),
                Some(self.dc),
                Some(&source),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        }
    }
    pub fn update(&mut self, shape: Shape, progress: f32) -> Result<()> {
        if !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            self.refresh_host()?;
        }
        self.bake_dim();
        let dest = unsafe { std::slice::from_raw_parts_mut(self.data, self.pixels.len()) };
        raster_cover(
            &self.pixels,
            self.next.as_deref(),
            dest,
            self.bounds.width as usize,
            self.bounds.height as usize,
            shape,
            progress,
        );
        self.present()?;
        self.raise_front()
    }
    pub fn refresh_host(&mut self) -> Result<()> {
        let alive = unsafe { IsWindow(Some(self.hwnd)) }.as_bool();
        let parent = match wallpaper::source_window(self.bounds, true) {
            Ok(source) => wallpaper::desktop_host(source).ok_or_else(|| {
                Error::new(E_FAIL, "Wallpaper desktop host unavailable during reveal")
            })?,
            // No wallpaper-owned window (a still wallpaper, or Engine just
            // closed its own): keep the current host, else the icon host.
            Err(error) => match unsafe { GetParent(self.hwnd) } {
                Ok(parent) if alive => parent,
                _ => still_host().ok_or(error)?,
            },
        };
        if !alive {
            let method = self.capture_method;
            let (next, dimmed) = (self.next.take(), self.dimmed);
            *self = Self::from_pixels(parent, self.bounds, self.pixels.clone())?;
            self.capture_method = method;
            self.next = next;
            self.dimmed = dimmed;
        } else if unsafe { GetParent(self.hwnd) }? != parent {
            unsafe {
                SetParent(self.hwnd, Some(parent))?;
                let mut point = POINT {
                    x: self.bounds.x,
                    y: self.bounds.y,
                };
                let _ = ScreenToClient(parent, &mut point);
                SetWindowPos(
                    self.hwnd,
                    None,
                    point.x,
                    point.y,
                    self.bounds.width,
                    self.bounds.height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )?;
            }
        }
        self.raise_front()
    }
    fn raise_front(&self) -> Result<()> {
        let parent = unsafe { GetParent(self.hwnd) }?;
        let icons = unsafe { FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None) }
            .unwrap_or(HWND_TOP);
        let shown = unsafe { GetWindowLongPtrW(self.hwnd, GWL_STYLE) } as u32 & WS_VISIBLE.0 != 0;
        let correct = if icons == HWND_TOP {
            unsafe { GetWindow(parent, GW_CHILD) }.ok() == Some(self.hwnd)
        } else {
            unsafe { GetWindow(self.hwnd, GW_HWNDPREV) }.ok() == Some(icons)
        };
        if shown && correct {
            return Ok(());
        }
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(icons),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        }
    }
    pub fn placement(&self) -> Result<(bool, bool)> {
        let parent = unsafe { GetParent(self.hwnd) }?;
        let icons = unsafe { FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None) }
            .unwrap_or(HWND_TOP);
        let front = if icons == HWND_TOP {
            unsafe { GetWindow(parent, GW_CHILD) }.ok() == Some(self.hwnd)
        } else {
            unsafe { GetWindow(self.hwnd, GW_HWNDPREV) }.ok() == Some(icons)
        };
        Ok((
            unsafe { IsWindowVisible(self.hwnd.into()) }.as_bool(),
            front,
        ))
    }
    pub fn pump() -> bool {
        unsafe {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                if message.message == WM_QUIT {
                    return false;
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        true
    }
}

/// Old frame darkened by `amount` (colour only; alpha kept).
fn darken(source: &[u8], dest: &mut [u8], amount: f32) {
    let k = (255. * (1. - amount.clamp(0., 1.))).round() as u32;
    for (d, s) in dest.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
        for c in 0..3 {
            d[c] = ((s[c] as u32 * k + 127) / 255) as u8;
        }
        d[3] = s[3];
    }
}
/// One reveal frame: the (already dimmed) old frame outside the shape, and
/// inside it either a hole onto the live new wallpaper or the still `next`.
fn raster_cover(
    source: &[u8],
    next: Option<&[u8]>,
    dest: &mut [u8],
    width: usize,
    height: usize,
    shape: Shape,
    progress: f32,
) {
    if progress <= 0. {
        dest.copy_from_slice(source);
        return;
    }
    if progress >= 1. {
        match next {
            Some(next) => dest.copy_from_slice(next),
            None => dest.fill(0),
        }
        return;
    }
    let mask = shape.frame(width as f32, height as f32, progress);
    for y in 0..height {
        let row = y * width * 4;
        dest[row..row + width * 4].copy_from_slice(&source[row..row + width * 4]);
        let (outer, inner) = mask.row_spans(y as f32 + 0.5, width);
        let middle = row + inner.start * 4..row + inner.end * 4;
        match next {
            Some(next) => dest[middle.clone()].copy_from_slice(&next[middle]),
            None => dest[middle].fill(0),
        }
        for x in (outer.start..inner.start).chain(inner.end..outer.end) {
            let i = row + x * 4;
            let alpha =
                (255. * (1. - mask.coverage(x as f32 + 0.5, y as f32 + 0.5))).round() as u32;
            match next {
                Some(next) => {
                    for c in 0..4 {
                        dest[i + c] = ((source[i + c] as u32 * alpha
                            + next[i + c] as u32 * (255 - alpha)
                            + 127)
                            / 255) as u8;
                    }
                }
                None => {
                    for c in 0..3 {
                        dest[i + c] = ((source[i + c] as u32 * alpha + 127) / 255) as u8;
                    }
                    dest[i + 3] = alpha as u8;
                }
            }
        }
    }
}
/// Only a uniquely named, wallpaper-process-owned top-level replay can be used.
pub struct ReplayWindow {
    hwnd: HWND,
    name: String,
    owner: Option<ReplayOwner>,
}
struct ReplayOwner(HWND);
impl ReplayOwner {
    fn bind(target: HWND) -> Result<Self> {
        unsafe {
            let owner = Self(CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Awl replay lifetime"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )?);
            SetLastError(ERROR_SUCCESS);
            let previous = SetWindowLongPtrW(target, GWLP_HWNDPARENT, owner.0.0 as isize);
            if previous == 0 && GetLastError() != ERROR_SUCCESS {
                return Err(Error::from_thread());
            }
            Ok(owner)
        }
    }
}
impl Drop for ReplayOwner {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}
impl ReplayWindow {
    pub fn find(name: &str) -> Option<Self> {
        if !valid_replay_name(name) {
            return None;
        }
        struct Search<'a> {
            name: &'a str,
            found: Option<HWND>,
        }
        unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
            let search = unsafe { &mut *(data.0 as *mut Search<'_>) };
            if replay_title(hwnd, search.name) && wallpaper::wallpaper_process(hwnd) {
                search.found = Some(hwnd);
                return BOOL(0);
            }
            BOOL(1)
        }
        let mut search = Search { name, found: None };
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut search as *mut _ as isize));
        }
        search.found.map(|hwnd| Self {
            hwnd,
            name: name.into(),
            owner: None,
        })
    }
    fn validate(&self) -> Result<()> {
        if !valid_replay_name(&self.name)
            || !replay_title(self.hwnd, &self.name)
            || !wallpaper::wallpaper_process(self.hwnd)
            || unsafe { GetAncestor(self.hwnd, GA_ROOT) } != self.hwnd
        {
            return Err(Error::new(E_FAIL, "Replay window identity changed"));
        }
        Ok(())
    }
    fn bounds(&self) -> Result<Rect> {
        let mut r = RECT::default();
        unsafe {
            GetWindowRect(self.hwnd, &mut r)?;
        }
        Ok(Rect {
            x: r.left,
            y: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
        })
    }
    pub fn prepare(&mut self, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
        self.validate()?;
        if width <= 0 || height <= 0 || width as u64 * height as u64 > 16_777_216 {
            return Err(Error::new(E_BOUNDS, "Replay size exceeds capture budget"));
        }
        unsafe {
            let style = GetWindowLongPtrW(self.hwnd, GWL_STYLE) as u32;
            let style = style & !(WS_CAPTION.0 | WS_THICKFRAME.0);
            SetWindowLongPtrW(self.hwnd, GWL_STYLE, style as isize);
            let extended = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) as u32;
            SetWindowLongPtrW(
                self.hwnd,
                GWL_EXSTYLE,
                (extended | WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize,
            );
            SetWindowPos(
                self.hwnd,
                None,
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            )?;
        }
        Ok(())
    }
    pub fn close(&self) -> Result<()> {
        self.validate()?;
        unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
    }
}
fn valid_replay_name(name: &str) -> bool {
    name.strip_prefix("Awl-Replay-").is_some_and(|suffix| {
        suffix.len() < 64
            && suffix.split_once('-').is_some_and(|(pid, tick)| {
                pid.parse::<u32>().is_ok_and(|v| v > 0) && tick.parse::<u64>().is_ok_and(|v| v > 0)
            })
    })
}
fn replay_title(hwnd: HWND, name: &str) -> bool {
    let mut text = [0u16; 512];
    let count = unsafe { GetWindowTextW(hwnd, &mut text) };
    let title = String::from_utf16_lossy(&text[..count as usize]);
    // Some versions append a descriptive suffix to the supplied window name.
    title == name
        || title
            .strip_prefix(name)
            .is_some_and(|tail| tail.starts_with(" - ") || tail.starts_with(" ("))
}
impl Drop for Cover {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Native, read-only: prints only class names and booleans.
    #[test]
    #[ignore = "reads the live desktop window tree"]
    fn still_cover_host_is_the_composed_wallpaper_layer() {
        unsafe {
            let progman = FindWindowW(w!("Progman"), None).unwrap();
            let layer = FindWindowExW(Some(progman), None, w!("WorkerW"), None)
                .ok()
                .filter(|w| IsWindowVisible(*w).as_bool());
            let host = still_host().unwrap();
            let ex = GetWindowLongPtrW(host, GWL_EXSTYLE) as u32;
            let class = wallpaper::class(host);
            println!(
                "progman_layer={} host={class} no_redirection={}",
                layer.is_some(),
                ex & WS_EX_NOREDIRECTIONBITMAP.0 != 0
            );
            if let Some(layer) = layer {
                assert_eq!(host, layer, "host={class}");
            }
            assert_eq!(ex & WS_EX_NOREDIRECTIONBITMAP.0, 0, "host={class}");
        }
    }
    #[test]
    fn scanline_raster_is_byte_identical_to_the_full_distance_mask() {
        let (w, h) = (240, 180);
        let source = [19u8, 70, 113, 255].repeat(w * h);
        for sides in 3..=6 {
            for progress in [0., 0.02, 0.2, 0.5, 0.8, 1.] {
                let shape = Shape {
                    sides,
                    rotation: 0.37,
                };
                let mask = shape.frame(w as f32, h as f32, progress);
                let mut actual = vec![0; source.len()];
                raster_cover(&source, None, &mut actual, w, h, shape, progress);
                for y in 0..h {
                    for x in 0..w {
                        let i = (y * w + x) * 4;
                        let alpha = (255. * (1. - mask.coverage(x as f32 + 0.5, y as f32 + 0.5)))
                            .round() as u32;
                        for c in 0..3 {
                            assert_eq!(
                                actual[i + c],
                                ((source[i + c] as u32 * alpha + 127) / 255) as u8,
                                "sides={sides} p={progress} x={x} y={y}"
                            );
                        }
                        assert_eq!(actual[i + 3], alpha as u8);
                    }
                }
            }
        }
    }
    #[test]
    fn dimmed_old_and_still_new_frames_blend_through_the_shape() {
        let (w, h) = (240, 180);
        let old: Vec<u8> = (0..w * h)
            .flat_map(|i| [(i % 251) as u8, (i % 97) as u8 + 100, 200, 255])
            .collect();
        let new: Vec<u8> = (0..w * h)
            .flat_map(|i| [30, (i % 173) as u8, (i % 89) as u8 + 60, 255])
            .collect();
        let mut dimmed = vec![0; old.len()];
        darken(&old, &mut dimmed, awl_core::wallpaper_reveal::DIM);
        let k = 191; // round(255 * 0.75)
        for (d, o) in dimmed.chunks_exact(4).zip(old.chunks_exact(4)) {
            for c in 0..3 {
                assert_eq!(d[c] as u32, (o[c] as u32 * k + 127) / 255);
            }
            assert_eq!(d[3], 255);
        }
        // No dim changes nothing.
        let mut same = vec![0; old.len()];
        darken(&old, &mut same, 0.);
        assert_eq!(same, old);
        for sides in 3..=5 {
            let shape = Shape {
                sides,
                rotation: 0.37,
            };
            let mut last: Option<Vec<u8>> = None;
            for progress in [0., 0.1, 0.3, 0.5, 0.7, 0.9, 1.] {
                let mask = shape.frame(w as f32, h as f32, progress);
                let mut out = vec![0; old.len()];
                raster_cover(&dimmed, Some(&new), &mut out, w, h, shape, progress);
                let mut hole = vec![0; old.len()];
                raster_cover(&dimmed, None, &mut hole, w, h, shape, progress);
                for y in 0..h {
                    for x in 0..w {
                        let i = (y * w + x) * 4;
                        let c = mask.coverage(x as f32 + 0.5, y as f32 + 0.5);
                        let p = &out[i..i + 4];
                        assert_eq!(p[3], 255, "opaque with a new image");
                        if c == 0. {
                            assert_eq!(p, &dimmed[i..i + 4], "outside is dimmed old");
                        } else if c == 1. {
                            assert_eq!(p, &new[i..i + 4], "inside is the new image");
                            assert_eq!(hole[i + 3], 0, "inside is a hole without one");
                        } else {
                            for ch in 0..3 {
                                let (a, b) = (
                                    dimmed[i + ch].min(new[i + ch]),
                                    dimmed[i + ch].max(new[i + ch]),
                                );
                                assert!(p[ch] >= a && p[ch] <= b, "edge blends");
                            }
                        }
                        // Each pixel only moves towards the new image.
                        if let Some(prev) = &last {
                            for ch in 0..3 {
                                let before = (prev[i + ch] as i32 - new[i + ch] as i32).abs();
                                let now = (p[ch] as i32 - new[i + ch] as i32).abs();
                                assert!(now <= before + 1, "monotonic {x} {y}");
                            }
                        }
                    }
                }
                if progress == 1. {
                    assert_eq!(out, new);
                    assert!(hole.iter().all(|v| *v == 0));
                }
                if progress == 0. {
                    assert_eq!(out, dimmed);
                }
                last = Some(out);
            }
        }
    }
    #[test]
    #[ignore = "synthetic overlay frames for review; generated gradients only, no desktop"]
    fn synthetic_overlay_frames_export() {
        let (w, h) = (800usize, 450usize);
        let gradient = |a: [f32; 3], b: [f32; 3]| -> Vec<u8> {
            (0..w * h)
                .flat_map(|i| {
                    let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
                    let t = (x * 0.7 + y * 0.3).clamp(0., 1.);
                    let c = |k: usize| (255. * (a[k] + (b[k] - a[k]) * t)) as u8;
                    [c(2), c(1), c(0), 255]
                })
                .collect()
        };
        let old = gradient([0.95, 0.6, 0.3], [0.5, 0.15, 0.35]);
        let new = gradient([0.1, 0.45, 0.8], [0.1, 0.8, 0.6]);
        let mut dimmed = vec![0; old.len()];
        darken(&old, &mut dimmed, awl_core::wallpaper_reveal::DIM);
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/overlay-review");
        std::fs::create_dir_all(&out).unwrap();
        let shape = Shape {
            sides: 5,
            rotation: 0.37,
        };
        let mut frame = vec![0; old.len()];
        std::fs::write(out.join("overlay-0-before.bgra"), &old).unwrap();
        for (name, progress) in [
            ("1-dimmed", 0.),
            ("2-p030", 0.3),
            ("3-p070", 0.7),
            ("4-end", 1.),
        ] {
            raster_cover(&dimmed, Some(&new), &mut frame, w, h, shape, progress);
            std::fs::write(out.join(format!("overlay-{name}.bgra")), &frame).unwrap();
        }
        // Engine target: a hole onto the live wallpaper, composited for review.
        raster_cover(&dimmed, None, &mut frame, w, h, shape, 0.5);
        let live: Vec<u8> = frame
            .chunks_exact(4)
            .zip(new.chunks_exact(4))
            .flat_map(|(c, n)| {
                let a = c[3] as u32;
                [0, 1, 2, 3].map(|k| {
                    if k == 3 {
                        255
                    } else {
                        (c[k] as u32 + (n[k] as u32 * (255 - a) + 127) / 255).min(255) as u8
                    }
                })
            })
            .collect();
        std::fs::write(out.join("overlay-5-engine-p050.bgra"), &live).unwrap();
        println!("overlay_frames exported=6 synthetic=true size={w}x{h}");
    }
    #[test]
    #[ignore = "native synthetic child ordering; requires production Windows-aware manifest"]
    fn native_cover_stays_above_a_replacement_wallpaper_child() {
        let _apartment = Apartment::new().unwrap();
        unsafe {
            let parent = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Synthetic wallpaper host"),
                WS_POPUP,
                0,
                0,
                320,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let cover = Cover::from_pixels(
                parent,
                Rect {
                    x: 0,
                    y: 0,
                    width: 320,
                    height: 240,
                },
                [30, 60, 90, 255].repeat(320 * 240),
            )
            .unwrap();
            let replacement = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Synthetic new wallpaper"),
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                320,
                240,
                Some(parent),
                None,
                None,
                None,
            )
            .unwrap();
            SetWindowPos(
                replacement,
                Some(HWND_TOP),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
            .unwrap();
            assert_eq!(GetWindow(parent, GW_CHILD).unwrap(), replacement);
            cover.raise_front().unwrap();
            assert_eq!(GetWindow(parent, GW_CHILD).unwrap(), cover.hwnd);
            drop(cover);
            let _ = DestroyWindow(parent);
        }
    }
    #[test]
    #[ignore = "synthetic release raster timing; no HWND or desktop capture"]
    fn release_cover_raster_timing() {
        let (w, h) = (1600, 900);
        let source = [19u8, 70, 113, 255].repeat(w * h);
        let next = [200u8, 120, 40, 255].repeat(w * h);
        let mut dest = vec![0; source.len()];
        let mut samples = Vec::new();
        for i in 1..=30 {
            let start = std::time::Instant::now();
            raster_cover(
                &source,
                Some(&next),
                &mut dest,
                w,
                h,
                Shape {
                    sides: 5,
                    rotation: 0.37,
                },
                i as f32 / 31.,
            );
            samples.push(start.elapsed().as_micros());
        }
        samples.sort();
        println!(
            "cover_raster 1600x900 with_new_image=true median_us={} max_us={} frames=30",
            samples[15], samples[29]
        );
    }
    #[test]
    #[ignore = "native synthetic popup lifetime only; no Wallpaper Engine changes"]
    fn native_replay_owner_destroys_its_popup() {
        let _apartment = Apartment::new().unwrap();
        unsafe {
            let popup = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Synthetic replay lifetime fixture"),
                WS_POPUP,
                0,
                0,
                64,
                64,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let owner = ReplayOwner::bind(popup).unwrap();
            assert!(IsWindow(Some(popup)).as_bool());
            drop(owner);
            assert!(!IsWindow(Some(popup)).as_bool());
        }
    }
    #[test]
    fn replay_names_are_scoped_to_a_process_and_request() {
        assert!(valid_replay_name("Awl-Replay-123-456"));
        for name in [
            "",
            "Wallpaper",
            "Awl-Replay-",
            "Awl-Replay---",
            "Awl-Replay-0-12",
            "Awl-Replay-12-x",
        ] {
            assert!(!valid_replay_name(name));
        }
    }
    #[test]
    #[ignore = "native hidden IPC receiver; no wallpaper changes"]
    fn native_reveal_transport_reaches_running_overlay() {
        let _apartment = Apartment::new().unwrap();
        register_class().unwrap();
        unsafe {
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                w!("Synthetic Awl receiver"),
                WS_POPUP,
                0,
                0,
                64,
                64,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let event = Reveal {
                monitor: 0,
                sides: 4,
                rotation: 0.2,
                duration_ms: 1200,
                started: ticks() + 80,
                colors: [0.5; 12],
                stage: 1,
                reserved: 0,
            };
            announce(&event).unwrap();
            let received = take().unwrap();
            assert_eq!(received.sides, 4);
            assert_eq!(received.started, event.started);
            assert_eq!(received.colors, event.colors);
            assert!(take().is_none());
            let _ = DestroyWindow(hwnd);
        }
    }
    #[test]
    #[ignore = "read-only capture compatibility probe; prints metadata only, never saves pixels"]
    fn native_wallpaper_capture_probe() {
        let _apartment = Apartment::new().unwrap();
        for (i, monitor) in monitors().unwrap().iter().enumerate() {
            match wallpaper::transition_pixels(monitor.bounds) {
                Ok((_, pixels, method)) => println!(
                    "wallpaper_capture monitor={i} supported=true bytes={} method={method} pixels_saved=false",
                    pixels.len()
                ),
                Err(error) => println!(
                    "wallpaper_capture monitor={i} supported=false reason={error} pixels_saved=false"
                ),
            }
        }
    }
    #[test]
    fn malformed_reveal_is_rejected_and_lock_serializes_switches() {
        let event = Reveal {
            monitor: 0,
            sides: 3,
            rotation: 0.,
            duration_ms: 1200,
            started: ticks(),
            colors: [0.5; 12],
            stage: 0,
            reserved: 0,
        };
        assert!(event.valid());
        assert!(!Reveal { sides: 2, ..event }.valid());
        assert!(
            !Reveal {
                colors: [f32::NAN; 12],
                ..event
            }
            .valid()
        );
        assert!(
            !Reveal {
                duration_ms: 0,
                ..event
            }
            .valid()
        );
        let lock = SwitchLock::acquire().unwrap();
        assert!(SwitchLock::acquire().is_err());
        drop(lock);
        assert!(SwitchLock::acquire().is_ok());
    }
    #[test]
    #[ignore = "requires awl.manifest (Windows-aware layered children); synthetic only, no wallpaper changes"]
    fn synthetic_cover_fades_hole_and_releases_window() {
        let _apartment = Apartment::new().unwrap();
        unsafe {
            let parent = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Synthetic wallpaper parent"),
                WS_POPUP,
                0,
                0,
                640,
                480,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let bounds = Rect {
                x: 0,
                y: 0,
                width: 640,
                height: 480,
            };
            let mut cover =
                Cover::from_pixels(parent, bounds, [30, 60, 90, 255].repeat(640 * 480)).unwrap();
            let hwnd = cover.hwnd;
            let shape = Shape {
                sides: 3,
                rotation: 0.3,
            };
            for progress in [0., 0.25, 0.5, 0.75, 1.] {
                cover.update(shape, progress).unwrap();
                let bytes = std::slice::from_raw_parts(cover.data, cover.pixels.len());
                if progress == 0. {
                    // The old frame is shown with the switch dim applied.
                    let mut dimmed = [0; 4];
                    darken(
                        &[30, 60, 90, 255],
                        &mut dimmed,
                        awl_core::wallpaper_reveal::DIM,
                    );
                    assert!(bytes.chunks_exact(4).all(|p| p == dimmed));
                }
                if progress == 1. {
                    assert!(bytes.iter().all(|v| *v == 0));
                }
            }
            drop(cover);
            assert!(!IsWindow(Some(hwnd)).as_bool());
            let _ = DestroyWindow(parent);
        }
    }
}
