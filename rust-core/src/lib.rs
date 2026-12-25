//! Lightweight Rust core utilities exposed via a C ABI for OBS for Android.
//!
//! Designed with zero external dependencies, `opt-level = "z"`, LTO, and
//! `panic = "abort"` so the resulting shared library (`libobs_rust_core.so`)
//! stays as small as possible.

use std::ffi::CStr;
use std::os::raw::c_char;

pub mod audio;
pub mod config;
pub mod switcher;

/// Recommended video bitrate (in kbps) for a given resolution, FPS, and
/// bits-per-pixel factor scaled by 1000 (e.g., `100` for 0.10 bpp).
///
/// Clamps the output between 500 kbps and 50,000 kbps.
#[no_mangle]
pub extern "C" fn obs_rust_recommend_bitrate_kbps(
    width: u32,
    height: u32,
    fps: u32,
    bpp_milli: u32,
) -> u32 {
    if width == 0 || height == 0 || fps == 0 {
        return 0;
    }
    let effective_bpp_milli = if bpp_milli == 0 { 100 } else { bpp_milli };
    let pixels_per_sec = (width as u64)
        .saturating_mul(height as u64)
        .saturating_mul(fps as u64);
    let kbps = pixels_per_sec
        .saturating_mul(effective_bpp_milli as u64)
        / 1_000_000;
    kbps.clamp(500, 50_000) as u32
}

/// Validates whether a null-terminated C string is a supported streaming URL.
///
/// Supported schemes: `rtmp://`, `rtmps://`, `srt://`, `rist://`, `http://`,
/// `https://`, `whip://`.
///
/// Returns `1` if valid, `0` otherwise.
///
/// # Safety
/// `url_ptr` must be either null or point to a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_is_valid_stream_url(url_ptr: *const c_char) -> i32 {
    if url_ptr.is_null() {
        return 0;
    }
    let c_str = CStr::from_ptr(url_ptr);
    let Ok(url) = c_str.to_str() else {
        return 0;
    };
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.contains(char::is_whitespace) {
        return 0;
    }
    is_supported_stream_url(trimmed) as i32
}

fn is_supported_stream_url(url: &str) -> bool {
    const SCHEMES: &[&str] = &[
        "rtmp://", "rtmps://", "srt://", "rist://", "http://", "https://", "whip://",
    ];
    let lower = url.to_ascii_lowercase();
    for scheme in SCHEMES {
        if let Some(rest) = lower.strip_prefix(scheme) {
            return !rest.is_empty() && !rest.starts_with('/');
        }
    }
    false
}

/// Lightweight frame statistics tracker (heap-allocated opaque handle for C).
pub struct ObsRustFrameStats {
    total_frames: u64,
    dropped_frames: u64,
}

/// Creates a new `ObsRustFrameStats` instance.
///
/// Caller must free it using [`obs_rust_frame_stats_free`].
#[no_mangle]
pub extern "C" fn obs_rust_frame_stats_new() -> *mut ObsRustFrameStats {
    Box::into_raw(Box::new(ObsRustFrameStats {
        total_frames: 0,
        dropped_frames: 0,
    }))
}

/// Frees an `ObsRustFrameStats` instance created by [`obs_rust_frame_stats_new`].
///
/// # Safety
/// `stats` must be either null or a valid pointer returned by `obs_rust_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_frame_stats_free(stats: *mut ObsRustFrameStats) {
    if !stats.is_null() {
        drop(Box::from_raw(stats));
    }
}

/// Records a frame. Set `dropped` to non-zero if the frame was dropped.
///
/// # Safety
/// `stats` must be either null or a valid pointer returned by `obs_rust_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_frame_stats_record(
    stats: *mut ObsRustFrameStats,
    dropped: i32,
) {
    if let Some(s) = stats.as_mut() {
        s.total_frames = s.total_frames.saturating_add(1);
        if dropped != 0 {
            s.dropped_frames = s.dropped_frames.saturating_add(1);
        }
    }
}

/// Returns the drop rate in permille (0..=1000, i.e. 25 means 2.5%).
///
/// # Safety
/// `stats` must be either null or a valid pointer returned by `obs_rust_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_frame_stats_drop_rate_permille(
    stats: *const ObsRustFrameStats,
) -> u32 {
    let Some(s) = stats.as_ref() else {
        return 0;
    };
    if s.total_frames == 0 {
        return 0;
    }
    ((s.dropped_frames.saturating_mul(1000)) / s.total_frames) as u32
}

/// Resets frame counters to zero.
///
/// # Safety
/// `stats` must be either null or a valid pointer returned by `obs_rust_frame_stats_new`.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_frame_stats_reset(stats: *mut ObsRustFrameStats) {
    if let Some(s) = stats.as_mut() {
        s.total_frames = 0;
        s.dropped_frames = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_recommend_bitrate() {
        assert_eq!(obs_rust_recommend_bitrate_kbps(0, 1080, 60, 100), 0);
        // 1920 * 1080 * 60 * 0.10 / 1000 = 12441 kbps
        assert_eq!(obs_rust_recommend_bitrate_kbps(1920, 1080, 60, 100), 12441);
        // Clamps low values to 500
        assert_eq!(obs_rust_recommend_bitrate_kbps(160, 120, 5, 50), 500);
        // Clamps high values to 50000
        assert_eq!(obs_rust_recommend_bitrate_kbps(7680, 4320, 120, 200), 50_000);
    }

    #[test]
    fn test_stream_url_validation() {
        let valid = [
            "rtmp://live.twitch.tv/app/stream_key",
            "rtmps://live-api-s.facebook.com:443/rtmp/key",
            "srt://example.com:9000?mode=caller",
            "https://ingest.example.com/whip",
        ];
        for url in valid {
            let c = CString::new(url).unwrap();
            assert_eq!(unsafe { obs_rust_is_valid_stream_url(c.as_ptr()) }, 1, "{url}");
        }

        let invalid = [
            "",
            "   ",
            "ftp://example.com/stream",
            "rtmp://",
            "rtmp:///missing-host",
            "rtmp://host with space/app",
        ];
        for url in invalid {
            let c = CString::new(url).unwrap();
            assert_eq!(unsafe { obs_rust_is_valid_stream_url(c.as_ptr()) }, 0, "{url}");
        }
        assert_eq!(unsafe { obs_rust_is_valid_stream_url(std::ptr::null()) }, 0);
    }

    #[test]
    fn test_frame_stats() {
        unsafe {
            let stats = obs_rust_frame_stats_new();
            assert_eq!(obs_rust_frame_stats_drop_rate_permille(stats), 0);
            for _ in 0..95 {
                obs_rust_frame_stats_record(stats, 0);
            }
            for _ in 0..5 {
                obs_rust_frame_stats_record(stats, 1);
            }
            assert_eq!(obs_rust_frame_stats_drop_rate_permille(stats), 50);
            obs_rust_frame_stats_reset(stats);
            assert_eq!(obs_rust_frame_stats_drop_rate_permille(stats), 0);
            obs_rust_frame_stats_free(stats);
        }
    }
}
