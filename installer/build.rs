//! Embeds the already-built app. Build it first:
//!   cargo build --release            (→ target/release/r1ctl.exe)
//!   cargo build --release -p r1ctl-setup
//! or point R1CTL_EXE at another r1ctl.exe.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=R1CTL_EXE");
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let exe = std::env::var("R1CTL_EXE").map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("..").join("target").join("release").join("r1ctl.exe"));
    println!("cargo:rerun-if-changed={}", exe.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("payload.bin");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let data = std::fs::read(&exe).unwrap_or_else(|e| {
            panic!("{} okunamadı ({e}). Önce `cargo build --release` ile uygulamayı derleyin.", exe.display())
        });
        std::fs::write(&out, data).unwrap();
    } else {
        std::fs::write(&out, b"").unwrap();
    }
}
