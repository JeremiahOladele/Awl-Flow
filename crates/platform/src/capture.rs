//! Awl Capture platform side (AWL_CAPTURE_SCREENSHOTS.md): the one
//! full-resolution grab of a monitor, the pickable window list, PNG saving,
//! the clipboard image and the Save as dialog. Nothing here logs pixels,
//! file names, paths or window titles.
use awl_core::Rect;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*, Imaging::*},
        System::{Com::*, DataExchange::*, Memory::*, SystemInformation::GetLocalTime},
        UI::{Shell::Common::COMDLG_FILTERSPEC, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

/// Opaque BGRA pixels, top row first.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
impl Image {
    /// The pixels inside `[x0, y0, x1, y1]`, clamped to the image.
    pub fn crop(&self, area: [i32; 4]) -> Image {
        let x0 = area[0].clamp(0, self.width as i32) as usize;
        let y0 = area[1].clamp(0, self.height as i32) as usize;
        let x1 = area[2].clamp(x0 as i32, self.width as i32) as usize;
        let y1 = area[3].clamp(y0 as i32, self.height as i32) as usize;
        let stride = self.width as usize * 4;
        let mut pixels = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        for y in y0..y1 {
            pixels.extend_from_slice(&self.pixels[y * stride + x0 * 4..y * stride + x1 * 4]);
        }
        Image {
            pixels,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        }
    }
}

/// Grab `bounds` (physical virtual-screen pixels) at full resolution. Each
/// window in `lift` that is excluded from capture is included for this one
/// grab and excluded again afterwards (Awl's own overlays, so the shot shows
/// Awl with its frost even when "Hide Awl from recordings" is on).
/// AWL_110 capture cursor: a game that clips or re-centres the cursor keeps
/// doing it while it has the foreground. Take the foreground for `hwnd` (the
/// capture's overlay; the same attach-and-focus step search uses) so the game
/// lets go, then drop any clip. Returns the window to hand the foreground
/// back to afterwards.
pub fn free_cursor(hwnd: HWND) -> Option<usize> {
    unsafe {
        let previous = GetForegroundWindow();
        if previous != hwnd {
            let _ = SetForegroundWindow(hwnd);
            let foreground = GetForegroundWindow();
            if foreground != hwnd && !foreground.0.is_null() {
                let theirs = GetWindowThreadProcessId(foreground, None);
                let ours = windows::Win32::System::Threading::GetCurrentThreadId();
                if theirs != 0 && theirs != ours {
                    let attached =
                        windows::Win32::System::Threading::AttachThreadInput(ours, theirs, true)
                            .as_bool();
                    let _ = BringWindowToTop(hwnd);
                    let _ = SetForegroundWindow(hwnd);
                    if attached {
                        let _ = windows::Win32::System::Threading::AttachThreadInput(
                            ours, theirs, false,
                        );
                    }
                }
            }
        }
        unclip_cursor();
        (previous != hwnd && !previous.0.is_null()).then_some(previous.0 as usize)
    }
}
/// Drop any cursor clip (ClipCursor(NULL)); cheap, no state.
pub fn unclip_cursor() {
    unsafe {
        let _ = ClipCursor(None);
    }
}
/// Hand the foreground back to `previous` if Awl's `hwnd` still has it.
pub fn give_back_foreground(hwnd: HWND, previous: Option<usize>) {
    let Some(previous) = previous else {
        return;
    };
    unsafe {
        let previous = HWND(previous as *mut _);
        if GetForegroundWindow() == hwnd && IsWindow(Some(previous)).as_bool() {
            let _ = SetForegroundWindow(previous);
        }
    }
}

pub fn grab(bounds: Rect, lift: &[HWND]) -> Result<Image> {
    if bounds.width <= 0 || bounds.height <= 0 {
        return Err(Error::new(E_INVALIDARG, "empty capture bounds"));
    }
    let lifted: Vec<HWND> = lift
        .iter()
        .copied()
        .filter(|h| {
            let mut affinity = 0u32;
            unsafe { GetWindowDisplayAffinity(*h, &mut affinity) }.is_ok()
                && affinity == WDA_EXCLUDEFROMCAPTURE.0
        })
        .collect();
    for h in &lifted {
        let _ = crate::screen_snapshot::exclude_from_capture(*h, false);
    }
    if !lifted.is_empty() {
        // The change shows from the next composed frame on.
        unsafe {
            let _ = DwmFlush();
            let _ = DwmFlush();
        }
    }
    let result = blit(bounds);
    for h in &lifted {
        let _ = crate::screen_snapshot::exclude_from_capture(*h, true);
    }
    result
}
fn blit(bounds: Rect) -> Result<Image> {
    let (w, h) = (bounds.width, bounds.height);
    struct Screen(HDC);
    impl Drop for Screen {
        fn drop(&mut self) {
            unsafe {
                ReleaseDC(None, self.0);
            }
        }
    }
    struct Memory(HDC, HBITMAP, HGDIOBJ);
    impl Drop for Memory {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.0, self.2);
                let _ = DeleteObject(self.1.into());
                let _ = DeleteDC(self.0);
            }
        }
    }
    unsafe {
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err(Error::new(E_FAIL, "screen DC unavailable"));
        }
        let screen = Screen(screen);
        let memory = CreateCompatibleDC(Some(screen.0));
        if memory.is_invalid() {
            return Err(Error::new(E_FAIL, "memory DC unavailable"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let dib = match CreateDIBSection(Some(memory), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(v) => v,
            Err(e) => {
                let _ = DeleteDC(memory);
                return Err(e);
            }
        };
        let old = SelectObject(memory, dib.into());
        let memory = Memory(memory, dib, old);
        BitBlt(
            memory.0,
            0,
            0,
            w,
            h,
            Some(screen.0),
            bounds.x,
            bounds.y,
            SRCCOPY | CAPTUREBLT,
        )?;
        let _ = GdiFlush();
        let mut pixels =
            std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
        for p in pixels.chunks_exact_mut(4) {
            p[3] = 255;
        }
        Ok(Image {
            pixels,
            width: w as u32,
            height: h as u32,
        })
    }
}

/// Visible, uncloaked top-level windows over `monitor`, topmost first, as
/// monitor-relative frame bounds; Awl's own windows (`own`) are left out.
pub fn windows(monitor: Rect, own: &[HWND]) -> Vec<Rect> {
    struct Walk<'a> {
        monitor: Rect,
        own: &'a [HWND],
        found: Vec<Rect>,
    }
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        let walk = unsafe { &mut *(data.0 as *mut Walk) };
        if walk.found.len() >= 256 {
            return BOOL(0);
        }
        unsafe {
            if walk.own.contains(&hwnd)
                || !IsWindowVisible(hwnd).as_bool()
                || IsIconic(hwnd).as_bool()
            {
                return BOOL(1);
            }
            let mut cloaked = 0u32;
            if DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                &mut cloaked as *mut _ as *mut _,
                std::mem::size_of::<u32>() as u32,
            )
            .is_ok()
                && cloaked != 0
            {
                return BOOL(1);
            }
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if ex & WS_EX_TOOLWINDOW.0 != 0 || ex & WS_EX_TRANSPARENT.0 != 0 {
                return BOOL(1);
            }
            let mut r = RECT::default();
            if DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut r as *mut _ as *mut _,
                std::mem::size_of::<RECT>() as u32,
            )
            .is_err()
                && GetWindowRect(hwnd, &mut r).is_err()
            {
                return BOOL(1);
            }
            let m = walk.monitor;
            if r.right - r.left < 8
                || r.bottom - r.top < 8
                || r.right <= m.x
                || r.left >= m.right()
                || r.bottom <= m.y
                || r.top >= m.bottom()
            {
                return BOOL(1);
            }
            // The desktop itself is the full screen, not a window.
            let mut class = [0u16; 32];
            let n = GetClassNameW(hwnd, &mut class) as usize;
            let class = String::from_utf16_lossy(&class[..n]);
            if class == "Progman" || class == "WorkerW" {
                return BOOL(1);
            }
            walk.found.push(Rect {
                x: r.left - m.x,
                y: r.top - m.y,
                width: r.right - r.left,
                height: r.bottom - r.top,
            });
        }
        BOOL(1)
    }
    let mut walk = Walk {
        monitor,
        own,
        found: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut walk as *mut _ as isize));
    }
    walk.found
}

/// Save `image` as PNG at `path`; returns the file's size in bytes.
pub fn save_png(path: &Path, image: &Image) -> Result<u64> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide_lossy()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromFilename(PCWSTR(wide.as_ptr()), GENERIC_WRITE.0)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or_else(|| Error::new(E_FAIL, "PNG frame absent"))?;
        frame.Initialize(None)?;
        frame.SetSize(image.width, image.height)?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format)?;
        if format != GUID_WICPixelFormat32bppBGRA {
            return Err(Error::new(E_FAIL, "PNG pixel format refused"));
        }
        frame.WritePixels(image.height, image.width * 4, &image.pixels)?;
        frame.Commit()?;
        encoder.Commit()?;
    }
    std::fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| Error::new(E_FAIL, e.to_string()))
}
trait WideLossy {
    fn encode_wide_lossy(&self) -> std::vec::IntoIter<u16>;
}
impl WideLossy for std::ffi::OsStr {
    fn encode_wide_lossy(&self) -> std::vec::IntoIter<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().collect::<Vec<_>>().into_iter()
    }
}

/// Load a PNG as BGRA (tests and the round-trip check).
pub fn load_png(path: &Path) -> Result<Image> {
    let bytes = std::fs::read(path).map_err(|e| Error::new(E_FAIL, e.to_string()))?;
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(&bytes)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnLoad,
        )?;
        let frame = decoder.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut pixels = vec![0; (w * h * 4) as usize];
        converter.CopyPixels(std::ptr::null(), w * 4, &mut pixels)?;
        Ok(Image {
            pixels,
            width: w,
            height: h,
        })
    }
}

/// "YYYY-MM-DD HHMMSS" in local time.
pub fn local_stamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}{:02}{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}
/// "Awl Screenshot <stamp>.png" in `folder`, numbered " (2)", " (3)", … when
/// the name is taken.
pub fn unique_path(folder: &Path, stamp: &str) -> PathBuf {
    let first = folder.join(format!("Awl Screenshot {stamp}.png"));
    if !first.exists() {
        return first;
    }
    (2..10_000)
        .map(|n| folder.join(format!("Awl Screenshot {stamp} ({n}).png")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}
/// The Windows Screenshots folder (Pictures › Screenshots), created if needed.
pub fn screenshots_folder() -> Result<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Screenshots, KF_FLAG_CREATE, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        Ok(PathBuf::from(
            text.map_err(|e| Error::new(E_FAIL, e.to_string()))?,
        ))
    }
}

/// A packed CF_DIB: BITMAPINFOHEADER then bottom-up 32-bit rows.
pub fn dib(image: &Image) -> Vec<u8> {
    let header = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: image.width as i32,
        biHeight: image.height as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: image.width * image.height * 4,
        ..Default::default()
    };
    let mut out = Vec::with_capacity(40 + image.pixels.len());
    out.extend_from_slice(unsafe {
        std::slice::from_raw_parts(
            &header as *const _ as *const u8,
            std::mem::size_of::<BITMAPINFOHEADER>(),
        )
    });
    let stride = image.width as usize * 4;
    for row in image.pixels.chunks_exact(stride.max(1)).rev() {
        out.extend_from_slice(row);
    }
    out
}
/// Put `image` on the clipboard as a bitmap (owner window `hwnd`).
pub fn copy_image(hwnd: HWND, image: &Image) -> Result<()> {
    clipboard(
        hwnd,
        windows::Win32::System::Ole::CF_DIB.0 as u32,
        &dib(image),
    )
}

/// A packed CF_HDROP for one file: DROPFILES (wide) then the path, NUL, NUL.
pub fn hdrop(path: &Path) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [20u32, 0, 0, 0, 1] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for unit in path.as_os_str().encode_wide_lossy().chain([0, 0]) {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}
/// AWL_147: put `text` on the clipboard as Unicode text.
pub fn copy_text(hwnd: HWND, text: &str) -> Result<()> {
    let mut bytes = Vec::new();
    for unit in text.encode_utf16().chain([0]) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    clipboard(hwnd, 13, &bytes)
}
/// AWL_147: the user's Downloads folder.
pub fn downloads_folder() -> Result<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_CREATE, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        Ok(PathBuf::from(
            text.map_err(|e| Error::new(E_FAIL, e.to_string()))?,
        ))
    }
}
/// Put the file at `path` on the clipboard (to paste into a folder, chat or mail).
pub fn copy_file(hwnd: HWND, path: &Path) -> Result<()> {
    clipboard(hwnd, 15, &hdrop(path))
}
fn clipboard(hwnd: HWND, format: u32, bytes: &[u8]) -> Result<()> {
    unsafe {
        OpenClipboard(Some(hwnd))?;
        struct Close;
        impl Drop for Close {
            fn drop(&mut self) {
                unsafe {
                    let _ = CloseClipboard();
                }
            }
        }
        let _close = Close;
        EmptyClipboard()?;
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let target = GlobalLock(memory) as *mut u8;
        if target.is_null() {
            let _ = GlobalFree(Some(memory));
            return Err(Error::new(E_FAIL, "clipboard memory lock failed"));
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
        let _ = GlobalUnlock(memory);
        if let Err(e) = SetClipboardData(format, Some(HANDLE(memory.0))) {
            let _ = GlobalFree(Some(memory));
            return Err(e);
        }
    }
    Ok(())
}
/// Open `path` in its default app (the review page's play sign).
pub fn open_file(path: &Path) -> bool {
    let wide: Vec<u16> = path.as_os_str().encode_wide_lossy().chain([0]).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    result.0 as isize > 32
}
/// Let the screen show the latest composition before a capture starts.
pub fn settle() {
    unsafe {
        let _ = DwmFlush();
        let _ = DwmFlush();
    }
}

/// The calling thread's id (to wake the main thread from workers).
pub fn current_thread() -> u32 {
    unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }
}
/// The result of a Save as… dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveAs {
    Saved,
    Cancelled,
    Failed,
}
static SAVE_AS: Mutex<Option<SaveAs>> = Mutex::new(None);
/// Show the Windows save dialog on its own thread and copy `source` to the
/// chosen file. The outcome arrives through `take_save_as`, waking `thread`.
pub fn save_as(source: PathBuf, thread: u32) {
    std::thread::spawn(move || {
        let outcome = unsafe { save_as_dialog(&source) };
        *SAVE_AS.lock().unwrap_or_else(|e| e.into_inner()) = Some(outcome);
        crate::wallpaper::wake(thread);
    });
}
pub fn take_save_as() -> Option<SaveAs> {
    SAVE_AS.lock().unwrap_or_else(|e| e.into_inner()).take()
}
unsafe fn save_as_dialog(source: &Path) -> SaveAs {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return SaveAs::Failed;
        }
        let outcome = (|| -> Result<SaveAs> {
            let dialog: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            let name: Vec<u16> = source
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Awl Screenshot.png".into())
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            dialog.SetFileName(PCWSTR(name.as_ptr()))?;
            let video = source
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("mp4"));
            if video {
                dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
                    pszName: w!("MP4 video"),
                    pszSpec: w!("*.mp4"),
                }])?;
                dialog.SetDefaultExtension(w!("mp4"))?;
            } else {
                dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
                    pszName: w!("PNG image"),
                    pszSpec: w!("*.png"),
                }])?;
                dialog.SetDefaultExtension(w!("png"))?;
            }
            if dialog.Show(None).is_err() {
                return Ok(SaveAs::Cancelled);
            }
            let item = dialog.GetResult()?;
            let path = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let text = path.to_string();
            CoTaskMemFree(Some(path.0 as *const _));
            let target = PathBuf::from(text.map_err(|e| Error::new(E_FAIL, e.to_string()))?);
            if target != source {
                std::fs::copy(source, &target).map_err(|e| Error::new(E_FAIL, e.to_string()))?;
            }
            Ok(SaveAs::Saved)
        })()
        .unwrap_or(SaveAs::Failed);
        CoUninitialize();
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hdrop_layout_is_wide_and_double_terminated() {
        let bytes = hdrop(Path::new("C:/v/a.mp4"));
        assert_eq!(&bytes[..4], &20u32.to_le_bytes());
        assert_eq!(&bytes[16..20], &1u32.to_le_bytes(), "wide");
        let units: Vec<u16> = bytes[20..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(String::from_utf16_lossy(&units[..10]), "C:/v/a.mp4");
        assert_eq!(&units[10..], &[0, 0]);
    }
    fn temp(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/capture-fixture")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn pattern(w: u32, h: u32) -> Image {
        let mut pixels = Vec::new();
        for y in 0..h {
            for x in 0..w {
                pixels.extend_from_slice(&[(x * 7) as u8, (y * 5) as u8, (x ^ y) as u8, 255]);
            }
        }
        Image {
            pixels,
            width: w,
            height: h,
        }
    }
    /// AWL_CAPTURE_SCREENSHOTS.md K5: PNG round trip and unique names.
    #[test]
    fn png_round_trip_exact_and_names_number_up() {
        let _com = crate::Apartment::new().unwrap();
        let dir = temp("png");
        let image = pattern(37, 23);
        let path = unique_path(&dir, "2026-12-03 101010");
        assert!(path.ends_with("Awl Screenshot 2026-12-03 101010.png"));
        let bytes = save_png(&path, &image).unwrap();
        assert!(bytes > 0);
        assert_eq!(load_png(&path).unwrap(), image, "exact pixels and size");
        let second = unique_path(&dir, "2026-12-03 101010");
        assert!(second.ends_with("Awl Screenshot 2026-12-03 101010 (2).png"));
    }
    /// K5: the clipboard DIB without touching the real clipboard.
    #[test]
    fn dib_header_and_bottom_up_rows() {
        let image = pattern(3, 2);
        let d = dib(&image);
        assert_eq!(d.len(), 40 + 3 * 2 * 4);
        let le = |o: usize| i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        assert_eq!(le(0), 40);
        assert_eq!((le(4), le(8)), (3, 2), "positive height: bottom-up");
        assert_eq!(u16::from_le_bytes([d[14], d[15]]), 32);
        assert_eq!(&d[40..52], &image.pixels[12..24], "last row first");
        assert_eq!(&d[52..64], &image.pixels[0..12]);
    }
    #[test]
    fn crop_clamps_to_the_image() {
        let image = pattern(10, 8);
        let c = image.crop([2, 3, 5, 6]);
        assert_eq!((c.width, c.height), (3, 3));
        assert_eq!(
            &c.pixels[0..4],
            &image.pixels[(3 * 10 + 2) * 4..(3 * 10 + 3) * 4]
        );
        let all = image.crop([-5, -5, 50, 50]);
        assert_eq!(all, image);
        assert_eq!(image.crop([9, 9, 3, 3]).pixels.len(), 0);
    }
    /// K5: full-resolution grab with dedicated test windows; an excluded one
    /// is absent from a plain grab, present when lifted, excluded again after.
    #[test]
    #[ignore = "native: dedicated test windows only; pixels stay in memory"]
    fn grab_shows_windows_and_lifts_exclusion_once() {
        use windows::Win32::System::LibraryLoader::GetModuleHandleW;
        let _ = unsafe {
            windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
                windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
            )
        };
        unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let window = |colour: u32, rect: Rect| unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let name = format!("AwlCaptureTest{colour:06x}\0");
            let class: Vec<u16> = name.encode_utf16().collect();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                lpszClassName: PCWSTR(class.as_ptr()),
                hbrBackground: CreateSolidBrush(COLORREF(colour)),
                ..Default::default()
            });
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                PCWSTR(class.as_ptr()),
                w!("Awl capture test"),
                WS_POPUP | WS_VISIBLE,
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap()
        };
        let pump = |ms: u64| {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
            let mut m = MSG::default();
            while std::time::Instant::now() < end {
                unsafe {
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&m);
                        DispatchMessageW(&m);
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        let rect = Rect {
            x: 140,
            y: 160,
            width: 200,
            height: 120,
        };
        let share = |image: &Image, bgr: [u8; 3]| {
            image
                .pixels
                .chunks_exact(4)
                .filter(|p| (0..3).all(|i| p[i].abs_diff(bgr[i]) < 24))
                .count() as f64
                / (image.width * image.height) as f64
        };
        let below = window(0x00FF00FF, rect);
        let above = window(0x0000FF00, rect);
        pump(400);
        let (green, magenta) = ([0, 255, 0], [255, 0, 255]);
        let plain = grab(rect, &[]).unwrap();
        assert_eq!((plain.width, plain.height), (200, 120), "full resolution");
        println!("CAPTURE_GRAB plain green={:.3}", share(&plain, green));
        assert!(share(&plain, green) > 0.9, "the test window shows");
        crate::screen_snapshot::exclude_from_capture(above, true).unwrap();
        pump(300);
        let hidden = grab(rect, &[]).unwrap();
        println!("CAPTURE_GRAB excluded green={:.3}", share(&hidden, green));
        assert!(share(&hidden, green) < 0.01 && share(&hidden, magenta) > 0.9);
        let lifted = grab(rect, &[above]).unwrap();
        println!("CAPTURE_GRAB lifted green={:.3}", share(&lifted, green));
        assert!(share(&lifted, green) > 0.9, "present when lifted");
        let mut affinity = 0u32;
        unsafe { GetWindowDisplayAffinity(above, &mut affinity) }.unwrap();
        assert_eq!(affinity, WDA_EXCLUDEFROMCAPTURE.0, "excluded again");
        pump(300);
        assert!(share(&grab(rect, &[]).unwrap(), green) < 0.01);
        // The window list finds the test window, frame bounds relative to the monitor.
        let monitor = Rect {
            x: 0,
            y: 0,
            width: 4000,
            height: 4000,
        };
        let listed = windows(monitor, &[]);
        assert!(listed.contains(&rect), "listed: {}", listed.len());
        assert!(
            !windows(monitor, &[above, below]).contains(&rect),
            "own windows left out"
        );
        unsafe {
            let _ = DestroyWindow(above);
            let _ = DestroyWindow(below);
        }
    }
}
