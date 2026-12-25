//! Pure Rust decision engine for bitrate-based scene switching.
//!
//! Zero external dependencies so it compiles into the compact
//! `libobs_rust_core.so` C-ABI library.

/// Scene health classification returned across the C ABI.
///
/// - `0`: Normal / Live
/// - `1`: Low bitrate or elevated RTT
/// - `2`: Offline / disconnected
pub const SCENE_STATE_NORMAL: i32 = 0;
pub const SCENE_STATE_LOW: i32 = 1;
pub const SCENE_STATE_OFFLINE: i32 = 2;

/// Evaluates stream health from current bitrate (kbps) and RTT (ms).
///
/// Thresholds of `0` disable the corresponding RTT check.
#[no_mangle]
pub extern "C" fn obs_rust_classify_bitrate_state(
    bitrate_kbps: u32,
    rtt_ms: u32,
    low_bitrate_kbps: u32,
    offline_bitrate_kbps: u32,
    rtt_low_ms: u32,
    rtt_offline_ms: u32,
) -> i32 {
    if bitrate_kbps <= offline_bitrate_kbps
        || (rtt_offline_ms > 0 && rtt_ms >= rtt_offline_ms)
    {
        return SCENE_STATE_OFFLINE;
    }
    if bitrate_kbps <= low_bitrate_kbps
        || (rtt_low_ms > 0 && rtt_ms >= rtt_low_ms)
    {
        return SCENE_STATE_LOW;
    }
    SCENE_STATE_NORMAL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_normal_low_offline() {
        assert_eq!(
            obs_rust_classify_bitrate_state(4500, 40, 1500, 200, 300, 1000),
            SCENE_STATE_NORMAL
        );
        assert_eq!(
            obs_rust_classify_bitrate_state(1200, 40, 1500, 200, 300, 1000),
            SCENE_STATE_LOW
        );
        assert_eq!(
            obs_rust_classify_bitrate_state(4500, 450, 1500, 200, 300, 1000),
            SCENE_STATE_LOW
        );
        assert_eq!(
            obs_rust_classify_bitrate_state(100, 40, 1500, 200, 300, 1000),
            SCENE_STATE_OFFLINE
        );
        assert_eq!(
            obs_rust_classify_bitrate_state(4500, 1200, 1500, 200, 300, 1000),
            SCENE_STATE_OFFLINE
        );
    }

    #[test]
    fn test_zero_rtt_threshold_disables_rtt_check() {
        assert_eq!(
            obs_rust_classify_bitrate_state(4500, 5000, 1500, 200, 0, 0),
            SCENE_STATE_NORMAL
        );
    }
}
