//! A system backdrop must never fill the shell's transparent content hole.
use awl_core::Rect;
use awl_platform::{Apartment, Monitor, Overlay};
use windows::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DwmGetWindowAttribute};

#[test]
#[ignore = "native Windows 11 backdrop state, dedicated hidden test windows"]
fn startup_and_replacement_overlay_have_no_system_backdrop() {
    let _apartment = Apartment::new().unwrap();
    awl_platform::register_class().unwrap();
    let bounds = Rect {
        x: 0,
        y: 0,
        width: 640,
        height: 480,
    };
    for _ in 0..2 {
        let overlay = Overlay::new(Monitor {
            name: "Awl synthetic backdrop regression".into(),
            bounds,
            work: bounds,
        })
        .unwrap();
        let mut backdrop = -1i32;
        unsafe {
            DwmGetWindowAttribute(
                overlay.hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &mut backdrop as *mut _ as *mut _,
                std::mem::size_of_val(&backdrop) as u32,
            )
            .unwrap();
        }
        assert_eq!(backdrop, 1, "monitor-sized overlay must use DWMSBT_NONE");
    }
}
