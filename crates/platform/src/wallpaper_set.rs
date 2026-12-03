//! Owner-requested wallpaper writes for the picker (WALLPAPER_PICKER.md):
//! the Windows wallpaper of one monitor, and the Windows file dialog.
//! Automated tests never call these; real wallpaper changes are owner-run.
use awl_core::Rect;
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        Foundation::*,
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    },
    core::*,
};

/// Set the Windows wallpaper of the monitor whose rectangle is `bounds`.
pub fn set_local(path: &Path, bounds: Rect) -> Result<()> {
    unsafe {
        let wallpaper: IDesktopWallpaper =
            CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER)?;
        let wide: Vec<u16> = path
            .as_os_str()
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .encode_utf16()
            .chain([0])
            .collect();
        for index in 0..wallpaper.GetMonitorDevicePathCount()? {
            let id = wallpaper.GetMonitorDevicePathAt(index)?;
            let rect = wallpaper.GetMonitorRECT(PCWSTR(id.0));
            let matched = rect.is_ok_and(|r| {
                r.left == bounds.x
                    && r.top == bounds.y
                    && r.right == bounds.right()
                    && r.bottom == bounds.bottom()
            });
            let result = if matched {
                Some(wallpaper.SetWallpaper(PCWSTR(id.0), PCWSTR(wide.as_ptr())))
            } else {
                None
            };
            CoTaskMemFree(Some(id.0 as _));
            if let Some(result) = result {
                return result;
            }
        }
        Err(Error::new(E_FAIL, "monitor not found for wallpaper"))
    }
}

/// Unicode text on the clipboard (for pasting a Workshop link), bounded.
pub fn clipboard_text(owner: HWND, limit: usize) -> Option<String> {
    use windows::Win32::System::{DataExchange::*, Memory::*, Ole::CF_UNICODETEXT};
    unsafe {
        OpenClipboard(Some(owner)).ok()?;
        let text = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
            let global = HGLOBAL(handle.0);
            let ptr = GlobalLock(global) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let max = (GlobalSize(global) / 2).min(limit * 2 + 1);
            let len = (0..max).find(|i| *ptr.add(*i) == 0).unwrap_or(max);
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            let _ = GlobalUnlock(global);
            Some(text)
        })();
        let _ = CloseClipboard();
        text.filter(|t| t.chars().count() <= limit)
    }
}

/// The Windows file dialog for a wallpaper image or a Wallpaper Engine
/// project. None when cancelled.
pub fn choose_file(owner: HWND) -> Result<Option<PathBuf>> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetTitle(w!("Add a wallpaper"))?;
        dialog.SetFileTypes(&[
            COMDLG_FILTERSPEC {
                pszName: w!("Wallpapers (images, Wallpaper Engine project.json)"),
                pszSpec: w!("*.jpg;*.jpeg;*.png;*.bmp;*.webp;project.json"),
            },
            COMDLG_FILTERSPEC {
                pszName: w!("All files"),
                pszSpec: w!("*.*"),
            },
        ])?;
        let options = dialog.GetOptions()?;
        dialog.SetOptions(options | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
        if let Err(e) = dialog.Show(Some(owner)) {
            if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                return Ok(None);
            }
            return Err(e);
        }
        let item = dialog.GetResult()?;
        let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as _));
        Ok(Some(PathBuf::from(
            path.map_err(|_| Error::new(E_FAIL, "path is not text"))?,
        )))
    }
}
