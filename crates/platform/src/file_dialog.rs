//! The Windows open-file dialog for the Compressor and Converter
//! (AWL_130.md). Automated tests never open it; picking a file is owner-run.
use std::path::PathBuf;
use windows::{
    Win32::{
        Foundation::*,
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    },
    core::*,
};

/// Ask for one existing file. `filters` are (name, pattern) pairs, like
/// ("Images", "*.png;*.jpg"); "All files" is added last. Ok(None) when
/// cancelled.
pub fn choose(owner: HWND, title: &str, filters: &[(&str, &str)]) -> Result<Option<PathBuf>> {
    let strings: Vec<(HSTRING, HSTRING)> = filters
        .iter()
        .map(|(n, p)| (HSTRING::from(*n), HSTRING::from(*p)))
        .chain(std::iter::once((
            HSTRING::from("All files"),
            HSTRING::from("*.*"),
        )))
        .collect();
    let specs: Vec<COMDLG_FILTERSPEC> = strings
        .iter()
        .map(|(n, p)| COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(p.as_ptr()),
        })
        .collect();
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetTitle(&HSTRING::from(title))?;
        dialog.SetFileTypes(&specs)?;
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
