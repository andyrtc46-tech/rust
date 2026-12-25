//! Lightweight audio level and PCM metering helpers for OBS for Android.

/// Silence floor in dBFS returned for zero or negative linear amplitudes.
pub const SILENCE_DB: f32 = -96.0;

/// Converts a linear amplitude (`>= 0.0`) to decibels relative to full scale (dBFS).
/// Values `<= 0.0` or `NaN` return [`SILENCE_DB`] (`-96.0`).
#[no_mangle]
pub extern "C" fn obs_rust_linear_to_db(amplitude: f32) -> f32 {
    if !amplitude.is_finite() || amplitude <= 0.0 {
        return SILENCE_DB;
    }
    let db = 20.0 * amplitude.log10();
    if db < SILENCE_DB {
        SILENCE_DB
    } else {
        db
    }
}

/// Converts a dBFS value to a linear gain multiplier.
/// Values `<= -96.0` or `NaN` return `0.0`.
#[no_mangle]
pub extern "C" fn obs_rust_db_to_linear(db: f32) -> f32 {
    if !db.is_finite() || db <= SILENCE_DB {
        return 0.0;
    }
    10.0_f32.powf(db / 20.0)
}

/// Computes the normalized RMS amplitude (`0.0..=1.0`) of an `i16` PCM buffer.
///
/// Returns `0.0` if `samples` is null or `count` is `0`.
///
/// # Safety
/// If `samples` is non-null, it must be valid for reading `count` elements.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_compute_rms_i16(samples: *const i16, count: usize) -> f32 {
    if samples.is_null() || count == 0 {
        return 0.0;
    }
    let slice = std::slice::from_raw_parts(samples, count);
    let mut sum_sq: f64 = 0.0;
    for &s in slice {
        let norm = (s as f64) / 32768.0;
        sum_sq += norm * norm;
    }
    (sum_sq / (count as f64)).sqrt() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_and_db_conversion() {
        assert_eq!(obs_rust_linear_to_db(0.0), SILENCE_DB);
        assert_eq!(obs_rust_linear_to_db(-0.5), SILENCE_DB);
        assert!((obs_rust_linear_to_db(1.0) - 0.0).abs() < 1e-4);
        assert!((obs_rust_linear_to_db(0.5) - (-6.0206)).abs() < 1e-2);

        assert_eq!(obs_rust_db_to_linear(SILENCE_DB), 0.0);
        assert!((obs_rust_db_to_linear(0.0) - 1.0).abs() < 1e-4);
        assert!((obs_rust_db_to_linear(-20.0) - 0.1).abs() < 1e-4);
    }

    #[test]
    fn test_compute_rms_i16() {
        assert_eq!(unsafe { obs_rust_compute_rms_i16(std::ptr::null(), 10) }, 0.0);
        let silence = [0i16; 4];
        assert_eq!(unsafe { obs_rust_compute_rms_i16(silence.as_ptr(), silence.len()) }, 0.0);

        let full = [i16::MAX; 4];
        let rms = unsafe { obs_rust_compute_rms_i16(full.as_ptr(), full.len()) };
        assert!(rms > 0.99 && rms <= 1.0);
    }
}
