cmake_minimum_required(VERSION 3.28...3.30)

# Prebuilt Android integration wrapper for the Rust-based obs-irl-source plugin.
# Build libobs_irl_source.so with cargo-ndk (aarch64-linux-android, Rust >= 1.97,
# FFMPEG_DIR pointing to Android static FFmpeg libs, and libobs headers for bindgen),
# then configure CMake with:
#   -DENABLE_IRL_SOURCE=ON
#   -DOBS_ANDROID_IRL_SOURCE_LIB=/path/to/libobs_irl_source.so

set(OBS_ANDROID_IRL_SOURCE_LIB "$ENV{OBS_ANDROID_IRL_SOURCE_LIB}" CACHE FILEPATH
    "Path to prebuilt Android libobs_irl_source.so")

if(NOT OBS_ANDROID_IRL_SOURCE_LIB OR NOT EXISTS "${OBS_ANDROID_IRL_SOURCE_LIB}")
    message(FATAL_ERROR
        "ENABLE_IRL_SOURCE=ON requires OBS_ANDROID_IRL_SOURCE_LIB pointing to a prebuilt "
        "libobs_irl_source.so (missing: '${OBS_ANDROID_IRL_SOURCE_LIB}'). "
        "Pass -DENABLE_IRL_SOURCE=OFF to disable.")
endif()

add_library(obs-irl-source SHARED IMPORTED GLOBAL)
set_target_properties(obs-irl-source PROPERTIES
    IMPORTED_LOCATION "${OBS_ANDROID_IRL_SOURCE_LIB}"
)
