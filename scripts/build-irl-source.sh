#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE_DIR="${ROOT_DIR}/obs-studio/plugins/obs-irl-source"
OUT_DIR="${1:-${ROOT_DIR}/deps-android/irl-source}"

if ! command -v cargo-ndk >/dev/null 2>&1; then
  echo "Error: cargo-ndk is not installed. Install with: cargo install cargo-ndk --locked" >&2
  exit 1
fi

if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  echo "Error: ANDROID_NDK_HOME is not set." >&2
  exit 1
fi

if [[ -z "${FFMPEG_DIR:-}" ]]; then
  echo "Error: FFMPEG_DIR must point to Android arm64-v8a static FFmpeg prefix (include/ and lib/)." >&2
  exit 1
fi

SYSROOT="${ANDROID_NDK_HOME}/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
API_LEVEL="${ANDROID_API_LEVEL:-29}"
export BINDGEN_EXTRA_CLANG_ARGS="--target=aarch64-linux-android${API_LEVEL} --sysroot=${SYSROOT} -D__ANDROID_API__=${API_LEVEL} ${BINDGEN_EXTRA_CLANG_ARGS:-}"
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_linux_android="${BINDGEN_EXTRA_CLANG_ARGS}"

export IRL_DEPS_PREFIX="${IRL_DEPS_PREFIX:-${FFMPEG_DIR}}"
if [[ ! -f "${IRL_DEPS_PREFIX}/irl-deps.env" ]]; then
  TRANSITIVE_LIBS=""
  for candidate in srt rist mbedtls mbedx509 mbedcrypto aom cjson dav1d opus vpx x264 fdk-aac z bz2 lzma png jpeg freetype xml2; do
    if [[ -f "${FFMPEG_DIR}/lib/lib${candidate}.a" ]]; then
      TRANSITIVE_LIBS="${TRANSITIVE_LIBS:+${TRANSITIVE_LIBS};}${candidate}"
    fi
  done
  cat > "${IRL_DEPS_PREFIX}/irl-deps.env" <<EOF
IRL_DEPS_LIBDIR=${FFMPEG_DIR}/lib
IRL_DEPS_TRANSITIVE_LIBS=${TRANSITIVE_LIBS}
IRL_DEPS_SYSTEM_LIBS=log;android;mediandk;m;dl;c
IRL_DEPS_FRAMEWORKS=
IRL_DEPS_FFMPEG_VERSION=8.0
IRL_DEPS_SRT_VERSION=
IRL_DEPS_LIBRIST_VERSION=
IRL_DEPS_MBEDTLS_VERSION=
EOF
fi

mkdir -p "${OUT_DIR}"
echo "[obs-irl-source] Building Android arm64-v8a release library (API ${API_LEVEL})..."
(cd "${CRATE_DIR}" && cargo ndk -t arm64-v8a --platform "${API_LEVEL}" -o "${OUT_DIR}" build --release -p irl-source)
echo "[obs-irl-source] Built: ${OUT_DIR}/arm64-v8a/libobs_irl_source.so"
