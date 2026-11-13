fn main() {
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
