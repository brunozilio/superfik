//! macOS: ONNX Runtime's CoreML code calls `___isPlatformVersionAtLeast`,
//! which lives in clang's runtime library; rustc's link line does not
//! include it.
//!
//! Linux: the binary links CEF's `libcef.so`, which sits beside it (the
//! build copies CEF's files there, and so does the package), so the loader
//! looks in the binary's own folder first.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let output = Command::new("clang").arg("--print-file-name=libclang_rt.osx.a").output();
    let Ok(output) = output else { return };
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    if path.is_absolute() && path.exists() {
        println!("cargo:rustc-link-arg={}", path.display());
    }
}
