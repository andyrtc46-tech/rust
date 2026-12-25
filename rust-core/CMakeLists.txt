cmake_minimum_required(VERSION 3.20)
project(obs_rust_core LANGUAGES C)

if(ANDROID)
  set(OBS_RUST_CORE_LIB_DEFAULT
      "${CMAKE_CURRENT_SOURCE_DIR}/../deps-android/rust-core/${ANDROID_ABI}/libobs_rust_core.so")
else()
  set(OBS_RUST_CORE_LIB_DEFAULT
      "${CMAKE_CURRENT_SOURCE_DIR}/target/release/libobs_rust_core.so")
endif()

set(OBS_RUST_CORE_LIB "${OBS_RUST_CORE_LIB_DEFAULT}"
    CACHE FILEPATH "Path to prebuilt libobs_rust_core.so")

if(NOT EXISTS "${OBS_RUST_CORE_LIB}")
  message(WARNING
    "obs-rust-core library not found at ${OBS_RUST_CORE_LIB}. "
    "Run scripts/build-rust-core.sh first.")
endif()

add_library(obs-rust-core SHARED IMPORTED GLOBAL)
set_target_properties(obs-rust-core PROPERTIES
  IMPORTED_LOCATION "${OBS_RUST_CORE_LIB}"
  INTERFACE_INCLUDE_DIRECTORIES "${CMAKE_CURRENT_SOURCE_DIR}/include"
)
