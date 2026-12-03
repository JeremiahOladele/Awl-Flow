use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::*,
};
#[test]
#[ignore = "native synthetic shortcut parsing only; no launch or taskbar write"]
fn taskbar_shortcut_import_keeps_launch_link_and_resolves_identity() {
    let _apartment = awl_platform::Apartment::new().unwrap();
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/pinned-shortcut-fixture");
    std::fs::create_dir_all(&folder).unwrap();
    let exe = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/notepad.exe");
    let path = folder.join("Awl synthetic pin.lnk");
    let argument_path = folder.join("Awl synthetic argument pin.lnk");
    let wide = |p: &std::path::Path| {
        p.to_string_lossy()
            .encode_utf16()
            .chain([0])
            .collect::<Vec<_>>()
    };
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
        let target = wide(&exe);
        link.SetPath(PCWSTR(target.as_ptr())).unwrap();
        let persist: IPersistFile = link.cast().unwrap();
        let dest = wide(&path);
        persist.Save(PCWSTR(dest.as_ptr()), true).unwrap();
        link.SetArguments(w!("--synthetic-argument-preserved-by-shortcut"))
            .unwrap();
        let dest = wide(&argument_path);
        persist.Save(PCWSTR(dest.as_ptr()), true).unwrap();
    }
    let pins = awl_platform::taskbar_pins::read(&folder);
    assert_eq!(pins.len(), 2);
    let basic = pins
        .iter()
        .find(|p| p.shortcut == path.to_string_lossy())
        .unwrap();
    let specific = pins
        .iter()
        .find(|p| p.shortcut == argument_path.to_string_lossy())
        .unwrap();
    assert!(
        specific.identity.is_none(),
        "argument-specific shortcut must not focus a generic exe window"
    );
    assert!(
        basic
            .identity
            .as_deref()
            .is_some_and(|p| awl_platform::dock::same_exe(p, &exe.to_string_lossy()))
    );
    println!(
        "synthetic_pin_count=2 identity_resolved=true argument_pin_kept=true launch_target_is_shortcut=true launch_executed=false"
    );
}
