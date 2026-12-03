//! Dedicated launch-test helper. No desktop enumeration, window, or power action.
fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--awl-generated-launch-fixture")) {
        return Err(std::io::Error::other(
            "Generated launch fixture argument missing",
        ));
    }
    let receipt = args
        .next()
        .ok_or_else(|| std::io::Error::other("Generated receipt missing"))?;
    std::fs::write(receipt, b"generated launch completed")
}
