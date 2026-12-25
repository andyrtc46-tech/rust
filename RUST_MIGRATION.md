# Rust Integration & Lightweight Optimization Guide

This repository (`OBS for Android`) is primarily **C/C++ (`libobs`)**, **Qt**, and **Android (Kotlin/Java)**. Rather than attempting a risky full rewrite of OBS Studio v33, this guide sets up a **lightweight, incremental Rust core (`obs-rust-core`)** exposed over a C ABI.

## What Has Been Added

- [`rust-core/Cargo.toml`](rust-core/Cargo.toml): Zero-dependency Rust crate configured for minimal binary size (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).
- [`rust-core/src/lib.rs`](rust-core/src/lib.rs): C-ABI utilities and unit tests:
  - `obs_rust_recommend_bitrate_kbps(width, height, fps, bpp_milli)`
  - `obs_rust_is_valid_stream_url(url_ptr)`
  - `obs_rust_frame_stats_new / free / record / drop_rate_permille / reset`
- [`rust-core/include/obs_rust_core.h`](rust-core/include/obs_rust_core.h): Matching C header for direct inclusion from C/C++ code in `obs-studio`.
- [`scripts/build-rust-core.sh`](scripts/build-rust-core.sh): Build helper for both host and Android (`arm64-v8a` via `cargo-ndk`).

## Build & Test

```bash
# Run unit tests
cargo test --manifest-path rust-core/Cargo.toml

# Build host shared library (~309 KB stripped)
./scripts/build-rust-core.sh host

# Build Android arm64-v8a shared library (requires cargo-ndk + Android NDK)
cargo install cargo-ndk
rustup target add aarch64-linux-android
./scripts/build-rust-core.sh android
```

## Making the Android APK Lighter

Because `libobs` is already native C/C++, the biggest size and memory wins come from build configuration rather than rewriting existing C/C++:

1. **Keep hardware encoding only** when software fallbacks (`x264`, `x265`, software `AV1`) are not needed.
2. **Disable unused plugins** in the Android CMake build (`obs-scripting`, unused capture/filter plugins).
3. **Strip native libraries** (`CMAKE_BUILD_TYPE=Release` with `-Os` / LTO and `llvm-strip`).
4. **Move new or self-contained logic to `rust-core/`** (parsers, config validation, telemetry/ring buffers, network helpers) to keep additions memory-safe and compact.
