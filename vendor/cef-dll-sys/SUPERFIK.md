# cef-dll-sys 154.5.0+154.0.34, patched for Superfik

Upstream: https://crates.io/crates/cef-dll-sys (154.5.0+154.0.34, from
https://github.com/tauri-apps/cef-rs), wired in through `[patch.crates-io]` in
the workspace `Cargo.toml`.

- `build.rs`: on Windows the `libcef_dll_wrapper` CRT follows Rust's
  `crt-static` target feature: MD by default, MT only for an explicitly static
  CRT. Upstream always builds it MT, which clashes with Rust's default MD and
  with sherpa-onnx (`LNK2038` RuntimeLibrary mismatch). This is the same rule
  as `vendor/sherpa-onnx-sys`.
- `src/bindings/`: only the targets Superfik ships are kept (macOS aarch64,
  Linux x86-64, Windows x64); the other generated bindings are left out.

Drop this copy when upstream picks the CRT from `crt-static`.
