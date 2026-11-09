# sherpa-onnx-sys 2.0.1, patched for Superfik

Upstream: https://crates.io/crates/sherpa-onnx-sys (2.0.1), wired in through
`[patch.crates-io]` in the workspace `Cargo.toml`.

sherpa-onnx's static archive bundles its own ONNX Runtime (1.28), and memory's
embeddings (fastembed → ort → `ort-sys`) link another (1.31). Apple's linker
takes the first definition of each symbol; GNU ld refuses the duplicates, so
the app did not link on Linux.

sherpa-onnx reaches ONNX Runtime only through `OrtGetApiBase` (its C++ API is
header-only over the versioned C API, which newer runtimes keep serving), so on
Linux one runtime serves both:

- `build.rs`: the static link leaves out sherpa's `libonnxruntime.a` on Linux.
  It also reruns when the extracted libraries are gone, since a restored
  build cache keeps its output but not `target/sherpa-onnx-prebuilt`.
- `Cargo.toml`: on Linux it depends on `ort-sys` at fastembed's exact version
  (`links = "onnxruntime"` keeps a second one from creeping in).
- `src/lib.rs`: `extern crate ort_sys` on Linux, so ort-sys is linked after this
  crate and resolves `OrtGetApiBase` even in builds without embeddings.

macOS and Windows are unchanged. When fastembed moves to another `ort`, bump the
`ort-sys` pin here to match.
