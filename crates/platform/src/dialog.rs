//! Standard Windows task dialogs (AWL_100.md, owner-approved): the setup's
//! questions and the sign-in update prompt. They block only the calling
//! thread; Awl Flow shows them from a worker thread, never the overlay's.
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::*;
use windows::core::{BOOL, HSTRING, PCWSTR};

/// A question with two buttons and an optional checkbox.
pub struct Ask<'a> {
    pub title: &'a str,
    pub heading: &'a str,
    pub body: &'a str,
    pub yes: &'a str,
    pub no: &'a str,
    pub check: Option<&'a str>,
    pub checked: bool,
}

/// The answer: whether `yes` was chosen, and the checkbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub yes: bool,
    pub checked: bool,
}

const YES: i32 = 100;
const NO: i32 = 101;

pub fn ask(a: &Ask) -> Answer {
    let title = HSTRING::from(a.title);
    let heading = HSTRING::from(a.heading);
    let body = HSTRING::from(a.body);
    let yes = HSTRING::from(a.yes);
    let no = HSTRING::from(a.no);
    let check = a.check.map(HSTRING::from);
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: YES,
            pszButtonText: PCWSTR(yes.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: NO,
            pszButtonText: PCWSTR(no.as_ptr()),
        },
    ];
    let mut flags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_POSITION_RELATIVE_TO_WINDOW;
    if a.checked {
        flags |= TDF_VERIFICATION_FLAG_CHECKED;
    }
    let config = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: HWND::default(),
        dwFlags: flags,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszMainInstruction: PCWSTR(heading.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: YES,
        pszVerificationText: check
            .as_ref()
            .map_or(PCWSTR::null(), |c| PCWSTR(c.as_ptr())),
        ..Default::default()
    };
    let mut button = NO;
    let mut checked = BOOL(0);
    let ok =
        unsafe { TaskDialogIndirect(&config, Some(&mut button), None, Some(&mut checked)) }.is_ok();
    Answer {
        yes: ok && button == YES,
        checked: checked.as_bool(),
    }
}

/// A message with one OK button.
pub fn tell(title: &str, heading: &str, body: &str, error: bool) {
    let title = HSTRING::from(title);
    let heading = HSTRING::from(heading);
    let body = HSTRING::from(body);
    let config = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        dwCommonButtons: TDCBF_OK_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        Anonymous1: TASKDIALOGCONFIG_0 {
            pszMainIcon: if error { TD_ERROR_ICON } else { PCWSTR::null() },
        },
        pszMainInstruction: PCWSTR(heading.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        ..Default::default()
    };
    let _ = unsafe { TaskDialogIndirect(&config, None, None, None) };
}
