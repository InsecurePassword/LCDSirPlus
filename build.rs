use std::io::{self, Write};
use std::path::Path;

fn seed_config(source: &Path, destination: &Path) -> io::Result<()> {
    if destination.symlink_metadata().is_ok() {
        return Ok(());
    }
    let bytes = std::fs::read(source)?;
    let mut file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(error),
    };
    if let Err(error) = file.write_all(&bytes) {
        drop(file);
        std::fs::remove_file(destination)?;
        return Err(error);
    }
    Ok(())
}

fn main() {
    const ICON: &str = "LCDSirPlus.ico";
    const CONFIG: &str = "lcdsirplus.txt";
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed={CONFIG}");

    if std::env::var_os("CARGO_CFG_TARGET_OS").as_deref() == Some("windows".as_ref()) {
        if std::env::var_os("CARGO_CFG_TARGET_ENV").as_deref() == Some("msvc".as_ref()) {
            // Setup may run the approval-only entry point from a temporary folder.
            println!("cargo:rustc-link-arg-bin=LCDSirPlus=/DEPENDENTLOADFLAG:0x800");
        }
        winres::WindowsResource::new()
            .set_icon_with_id(ICON, "1")
            .compile()
            .expect("failed to compile LCDSirPlus.ico as Windows resource ID 1");
    }

    let out_dir = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("Cargo did not provide OUT_DIR"),
    );
    let build_dir = out_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("unexpected Cargo OUT_DIR layout");
    assert_eq!(
        build_dir.file_name(),
        Some(std::ffi::OsStr::new("build")),
        "unexpected Cargo OUT_DIR layout"
    );
    let profile_dir = build_dir
        .parent()
        .expect("Cargo OUT_DIR has no profile directory");
    let destination = profile_dir.join(CONFIG);
    seed_config(Path::new(CONFIG), &destination).unwrap_or_else(|error| {
        panic!(
            "failed to copy {CONFIG} to {}: {error}",
            destination.display()
        )
    });
    println!("cargo:rerun-if-changed={}", destination.display());
}
