//! A see-through window that lives on the desktop (AWL_138, owner approved
//! 2026-12-08): just above Progman/WorkerW and below every app window, so
//! windows cover it and Show desktop reveals it. It shows premultiplied
//! BGRA pixels (UpdateLayeredWindow). AWL_139: clicks pass through every
//! fully clear pixel; on the text (and a faint pad around it) a drag moves
//! the lyrics up or down and the wheel seeks. Those arrive through
//! [`take_events`].
use awl_core::Rect;
use windows::Win32::Foundation::{COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Error, Result, w};

pub struct DesktopLayer {
    hwnd: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    data: *mut u8,
    pub bounds: Rect,
    shown: bool,
}
fn is_desktop(hwnd: HWND) -> bool {
    ["Progman", "WorkerW"].contains(&crate::wallpaper::class(hwnd).as_str())
}
/// Input on the lyrics (screen pixels; wheel in notches, + = away from you).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayerEvent {
    Down(i32),
    Drag(i32),
    Up,
    Wheel(f32),
}
static EVENTS: std::sync::Mutex<Vec<LayerEvent>> = std::sync::Mutex::new(Vec::new());
/// Input since the last call.
pub fn take_events() -> Vec<LayerEvent> {
    EVENTS.lock().map(|mut e| std::mem::take(&mut *e)).unwrap_or_default()
}
fn push(e: LayerEvent) {
    if let Ok(mut q) = EVENTS.lock() {
        q.push(e);
    }
    crate::wake_thread(crate::current_thread());
}
fn cursor_y() -> i32 {
    let mut p = POINT::default();
    let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) };
    p.y
}
unsafe extern "system" fn layer_proc(
    hwnd: HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_SETCURSOR => {
                if let Ok(c) = LoadCursorW(None, IDC_SIZENS) {
                    SetCursor(Some(c));
                }
                return LRESULT(1);
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xffff) as u16 as i16;
                push(LayerEvent::Wheel(f32::from(delta) / 120.));
                return LRESULT(0);
            }
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
                push(LayerEvent::Down(cursor_y()));
                return LRESULT(0);
            }
            WM_MOUSEMOVE if GetCapture() == hwnd => {
                push(LayerEvent::Drag(cursor_y()));
                return LRESULT(0);
            }
            WM_LBUTTONUP => {
                if GetCapture() == hwnd {
                    let _ = ReleaseCapture();
                }
                return LRESULT(0);
            }
            WM_CAPTURECHANGED => {
                push(LayerEvent::Up);
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}
impl DesktopLayer {
    /// A hidden layer over `bounds` (physical pixels).
    pub fn new(bounds: Rect) -> Result<Self> {
        if bounds.width <= 0 || bounds.height <= 0 || bounds.width as u64 * bounds.height as u64 > 16 << 20 {
            return Err(Error::new(windows::Win32::Foundation::E_INVALIDARG, "Invalid desktop layer size"));
        }
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = w!("AwlDesktopLayer");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(layer_proc),
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(Error::from_thread());
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                class,
                w!("Awl desktop lyrics"),
                WS_POPUP,
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                None,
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
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut data, None, 0) {
                Ok(v) => v,
                Err(e) => {
                    let _ = DeleteDC(dc);
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, bitmap.into());
            Ok(Self {
                hwnd,
                dc,
                bitmap,
                old,
                data: data.cast(),
                bounds,
                shown: false,
            })
        }
    }
    /// Show `pixels` (premultiplied BGRA, the layer's size), just above the
    /// desktop.
    pub fn present(&mut self, pixels: &[u8]) -> Result<()> {
        let len = self.bounds.width as usize * self.bounds.height as usize * 4;
        if pixels.len() != len {
            return Err(Error::new(windows::Win32::Foundation::E_INVALIDARG, "Desktop layer pixels"));
        }
        unsafe {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.data, len);
            let size = SIZE {
                cx: self.bounds.width,
                cy: self.bounds.height,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let at = POINT {
                x: self.bounds.x,
                y: self.bounds.y,
            };
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&at),
                Some(&size),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
        }
        self.keep_low()?;
        self.shown = true;
        Ok(())
    }
    pub fn hide(&mut self) {
        if self.shown {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.shown = false;
        }
    }
    pub fn shown(&self) -> bool {
        self.shown
    }
    /// Whether the first visible window below this one is the desktop.
    fn above_desktop(&self) -> bool {
        unsafe {
            let mut below = GetWindow(self.hwnd, GW_HWNDNEXT).ok();
            while let Some(w) = below {
                if IsWindowVisible(w).as_bool() {
                    return is_desktop(w);
                }
                below = GetWindow(w, GW_HWNDNEXT).ok();
            }
            false
        }
    }
    /// Sit right above the desktop window (below every app window).
    fn keep_low(&self) -> Result<()> {
        let visible = unsafe { IsWindowVisible(self.hwnd) }.as_bool();
        if visible && self.above_desktop() {
            return Ok(());
        }
        unsafe {
            let mut floor = GetTopWindow(None).ok();
            while let Some(w) = floor {
                if w != self.hwnd && IsWindowVisible(w).as_bool() && is_desktop(w) {
                    break;
                }
                floor = GetWindow(w, GW_HWNDNEXT).ok();
            }
            let Some(floor) = floor else {
                return Err(Error::new(windows::Win32::Foundation::E_FAIL, "No desktop window"));
            };
            let after = match GetWindow(floor, GW_HWNDPREV).ok() {
                Some(w) if w == self.hwnd => GetWindow(w, GW_HWNDPREV).ok(),
                other => other,
            };
            let after = match after {
                None => HWND_TOP,
                Some(w) if GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 => {
                    HWND_NOTOPMOST
                }
                Some(w) => w,
            };
            SetWindowPos(
                self.hwnd,
                Some(after),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        }
    }
}
impl Drop for DesktopLayer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
