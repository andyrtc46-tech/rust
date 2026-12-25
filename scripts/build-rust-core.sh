#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE_DIR="${ROOT_DIR}/rust-core"

MODE="${1:-host}"

case "${MODE}" in
  host)
    echo "[rust-core] Building host release library..."
    cargo build --release --manifest-path "${CRATE_DIR}/Cargo.toml"
    echo "[rust-core] Built: ${CRATE_DIR}/target/release/libobs_rust_core.so"
    ;;
  android)
    if ! command -v cargo-ndk >/dev/null 2>&1; then
      echo "Error: cargo-ndk is not installed. Install with: cargo install cargo-ndk" >&2
      exit 1
    fi
    OUT_DIR="${2:-${ROOT_DIR}/deps-android/rust-core}"
    mkdir -p "${OUT_DIR}"
    echo "[rust-core] Building Android arm64-v8a release library..."
    cargo ndk -t arm64-v8a -o "${OUT_DIR}" \
      build --release --manifest-path "${CRATE_DIR}/Cargo.toml"
    echo "[rust-core] Built: ${OUT_DIR}/arm64-v8a/libobs_rust_core.so"
    ;;
  *)
    echo "Usage: $0 [host|android] [android-output-dir]" >&2
    exit 1
    ;;
esac
