#ifndef OBS_RUST_CORE_H
#define OBS_RUST_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct ObsRustFrameStats ObsRustFrameStats;

uint32_t obs_rust_recommend_bitrate_kbps(uint32_t width, uint32_t height,
                                         uint32_t fps, uint32_t bpp_milli);

int32_t obs_rust_is_valid_stream_url(const char *url_ptr);

ObsRustFrameStats *obs_rust_frame_stats_new(void);
void obs_rust_frame_stats_free(ObsRustFrameStats *stats);
void obs_rust_frame_stats_record(ObsRustFrameStats *stats, int32_t dropped);
uint32_t obs_rust_frame_stats_drop_rate_permille(const ObsRustFrameStats *stats);
void obs_rust_frame_stats_reset(ObsRustFrameStats *stats);

int32_t obs_rust_calc_scaled_resolution(uint32_t src_w, uint32_t src_h,
                                        uint32_t max_w, uint32_t max_h,
                                        uint32_t *out_w, uint32_t *out_h);

uint64_t obs_rust_estimate_file_size_mb(uint32_t video_kbps,
                                        uint32_t audio_kbps,
                                        uint64_t duration_sec);

int32_t obs_rust_parse_ini_value(const char *ini_ptr, const char *section_ptr,
                                 const char *key_ptr, char *out_buf,
                                 size_t out_len);

float obs_rust_linear_to_db(float amplitude);
float obs_rust_db_to_linear(float db);
float obs_rust_compute_rms_i16(const int16_t *samples, size_t count);

int32_t obs_rust_classify_bitrate_state(uint32_t bitrate_kbps, uint32_t rtt_ms,
                                        uint32_t low_bitrate_kbps,
                                        uint32_t offline_bitrate_kbps,
                                        uint32_t rtt_low_ms,
                                        uint32_t rtt_offline_ms);

#ifdef __cplusplus
}
#endif

#endif /* OBS_RUST_CORE_H */
