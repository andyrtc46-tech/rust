//! Additional lightweight C-ABI helpers for OBS for Android:
//! - Even-aligned aspect-ratio resolution scaling (for H.264/HEVC/AV1 encoders)
//! - Recording storage size estimation
//! - Minimal zero-allocation INI `[Section] key=value` lookup

use std::ffi::CStr;
use std::os::raw::c_char;

/// Computes an aspect-ratio-preserving resolution that fits within
/// `(max_w, max_h)` and aligns both dimensions down to an even number
/// (required by most mobile hardware video encoders).
///
/// Writes results to `out_w` and `out_h`. Returns `1` on success, `0` on invalid input.
///
/// # Safety
/// `out_w` and `out_h` must be non-null, properly aligned, writable pointers.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_calc_scaled_resolution(
    src_w: u32,
    src_h: u32,
    max_w: u32,
    max_h: u32,
    out_w: *mut u32,
    out_h: *mut u32,
) -> i32 {
    if src_w == 0 || src_h == 0 || max_w < 2 || max_h < 2 || out_w.is_null() || out_h.is_null() {
        return 0;
    }

    let (mut w, mut h) = if src_w <= max_w && src_h <= max_h {
        (src_w, src_h)
    } else {
        // Compare src_w / max_w vs src_h / max_h without floating point
        if (src_w as u64) * (max_h as u64) >= (src_h as u64) * (max_w as u64) {
            let scaled_h = ((src_h as u64) * (max_w as u64)) / (src_w as u64);
            (max_w, scaled_h as u32)
        } else {
            let scaled_w = ((src_w as u64) * (max_h as u64)) / (src_h as u64);
            (scaled_w as u32, max_h)
        }
    };

    // Align down to even numbers for YUV420 hardware encoders
    w = (w & !1).max(2);
    h = (h & !1).max(2);

    *out_w = w;
    *out_h = h;
    1
}

/// Estimates recording file size in MiB (rounded up) for a given video bitrate,
/// audio bitrate (both in kbps), and duration in seconds.
#[no_mangle]
pub extern "C" fn obs_rust_estimate_file_size_mb(
    video_kbps: u32,
    audio_kbps: u32,
    duration_sec: u64,
) -> u64 {
    if duration_sec == 0 {
        return 0;
    }
    let total_kbps = (video_kbps as u64).saturating_add(audio_kbps as u64);
    let total_kbits = total_kbps.saturating_mul(duration_sec);
    let total_bytes = total_kbits.saturating_mul(125); // 1000 / 8
    const MIB: u64 = 1024 * 1024;
    total_bytes.saturating_add(MIB - 1) / MIB
}

/// Looks up a value in an INI-formatted null-terminated string.
///
/// Copies the null-terminated value into `out_buf` (up to `out_len` bytes).
/// Returns the byte length written (excluding null terminator), or `-1` if not found
/// or if arguments are invalid / buffer is too small.
///
/// # Safety
/// `ini_ptr`, `section_ptr`, `key_ptr` must be valid null-terminated C strings.
/// `out_buf` must be writable for at least `out_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn obs_rust_parse_ini_value(
    ini_ptr: *const c_char,
    section_ptr: *const c_char,
    key_ptr: *const c_char,
    out_buf: *mut c_char,
    out_len: usize,
) -> i32 {
    if ini_ptr.is_null()
        || section_ptr.is_null()
        || key_ptr.is_null()
        || out_buf.is_null()
        || out_len == 0
    {
        return -1;
    }

    let Ok(ini) = CStr::from_ptr(ini_ptr).to_str() else {
        return -1;
    };
    let Ok(section) = CStr::from_ptr(section_ptr).to_str() else {
        return -1;
    };
    let Ok(key) = CStr::from_ptr(key_ptr).to_str() else {
        return -1;
    };

    let Some(value) = find_ini_value(ini, section.trim(), key.trim()) else {
        return -1;
    };

    let bytes = value.as_bytes();
    if bytes.len() + 1 > out_len {
        return -1;
    }

    std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf as *mut u8, bytes.len());
    *out_buf.add(bytes.len()) = 0;
    bytes.len() as i32
}

fn find_ini_value<'a>(ini: &'a str, target_section: &str, target_key: &str) -> Option<&'a str> {
    let mut in_section = target_section.is_empty();
    for raw_line in ini.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            if let Some(sec) = rest.strip_suffix(']') {
                in_section = sec.trim().eq_ignore_ascii_case(target_section);
            }
            continue;
        }
        if in_section {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == target_key {
                    return Some(v.trim());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_scaled_resolution() {
        let (mut w, mut h) = (0u32, 0u32);
        // Fits already (even)
        assert_eq!(
            unsafe { obs_rust_calc_scaled_resolution(1280, 720, 1920, 1080, &mut w, &mut h) },
            1
        );
        assert_eq!((w, h), (1280, 720));

        // Downscale 4K -> 1080p
        assert_eq!(
            unsafe { obs_rust_calc_scaled_resolution(3840, 2160, 1920, 1080, &mut w, &mut h) },
            1
        );
        assert_eq!((w, h), (1920, 1080));

        // Odd input gets aligned down to even
        assert_eq!(
            unsafe { obs_rust_calc_scaled_resolution(1081, 1921, 2000, 2000, &mut w, &mut h) },
            1
        );
        assert_eq!((w, h), (1080, 1920));
    }

    #[test]
    fn test_estimate_file_size_mb() {
        assert_eq!(obs_rust_estimate_file_size_mb(6000, 160, 0), 0);
        // 6160 kbps * 60s = 46,200,000 bytes ≈ 45 MiB (rounded up)
        assert_eq!(obs_rust_estimate_file_size_mb(6000, 160, 60), 45);
    }

    #[test]
    fn test_parse_ini_value() {
        let ini = CString::new(
            "\
[Video]
BaseCX=1920
BaseCY=1080

[Output]
Mode=Simple
",
        )
        .unwrap();
        let sec = CString::new("Video").unwrap();
        let key = CString::new("BaseCY").unwrap();
        let mut buf = [0i8; 32];

        let n = unsafe {
            obs_rust_parse_ini_value(ini.as_ptr(), sec.as_ptr(), key.as_ptr(), buf.as_mut_ptr(), buf.len())
        };
        assert_eq!(n, 4);
        assert_eq!(unsafe { CStr::from_ptr(buf.as_ptr()).to_str().unwrap() }, "1080");

        let missing = CString::new("MissingKey").unwrap();
        let n2 = unsafe {
            obs_rust_parse_ini_value(
                ini.as_ptr(),
                sec.as_ptr(),
                missing.as_ptr(),
                buf.as_mut_ptr(),
                buf.len(),
            )
        };
        assert_eq!(n2, -1);
    }
}
