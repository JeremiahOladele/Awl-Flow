fn main() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = root.join("../../assets/Awl.ico").canonicalize().unwrap();
    println!("cargo:rerun-if-changed={}", icon.display());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc = out.join("awl-icon.rc");
    let res = out.join("awl-icon.res");
    std::fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"\n",
            icon.to_string_lossy()
                .trim_start_matches(r"\\?\")
                .replace('\\', "/")
        ),
    )
    .unwrap();
    let kits = std::path::PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap())
        .join("Windows Kits/10/bin");
    let mut compilers: Vec<_> = std::fs::read_dir(kits)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    compilers.sort();
    let compiler = compilers
        .last()
        .expect("Windows SDK resource compiler required");
    assert!(
        std::process::Command::new(compiler)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res)
            .arg(&rc)
            .status()
            .unwrap()
            .success(),
        "icon resource compilation failed"
    );
    println!("cargo:rustc-link-arg-bin=Awl-Rust-Dev={}", res.display());
    let manifest =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("awl.manifest");
    println!("cargo:rerun-if-env-changed=CARGO_MANIFEST_DIR");
    println!("cargo:rerun-if-changed=awl.manifest");
    println!("cargo:rustc-link-arg-bin=Awl-Rust-Dev=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bin=Awl-Rust-Dev=/MANIFESTINPUT:{}",
        manifest.display()
    );
}
