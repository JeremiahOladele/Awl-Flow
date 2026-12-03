fn main() {
    payload();
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = root.join("../../assets/Awl.ico").canonicalize().unwrap();
    println!("cargo:rerun-if-changed={}", icon.display());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc = out.join("setup-icon.rc");
    let res = out.join("setup-icon.res");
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
    println!("cargo:rustc-link-arg-bin=Awl-Flow-Setup={}", res.display());
    let manifest = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("setup.manifest");
    println!("cargo:rerun-if-env-changed=CARGO_MANIFEST_DIR");
    println!("cargo:rerun-if-changed=setup.manifest");
    println!("cargo:rustc-link-arg-bin=Awl-Flow-Setup=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bin=Awl-Flow-Setup=/MANIFESTINPUT:{}",
        manifest.display()
    );
}

/// The Awl Flow exe the setup carries (AWL_100.md): the release build, which
/// must be built first (`cargo build --release -p awl`). Without it the
/// payload is empty and the setup refuses to install.
fn payload() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let exe = root.join("../../target/release/Awl-Flow.exe");
    println!("cargo:rerun-if-changed={}", exe.display());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("payload.exe");
    if exe.is_file() {
        std::fs::copy(&exe, &out).unwrap();
    } else {
        std::fs::write(&out, []).unwrap();
    }
    println!("cargo:rustc-env=AWL_PAYLOAD={}", out.display());
}
