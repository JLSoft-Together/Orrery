#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

typedef void (*orrery_term_bytes_cb)(void *ctx, uint64_t pane, const uint8_t *ptr, size_t len);
void orrery_term_set_byte_cb(void *ctx, orrery_term_bytes_cb cb);
void orrery_term_clear_byte_cb(void);
void orrery_spike_start_stream(uint64_t pane, uint64_t total, size_t chunk, uint64_t bytes_per_sec);
void orrery_spike_stop_stream(uint64_t pane);
bool orrery_spike_stream_running(uint64_t pane);
void orrery_term_write(uint64_t pane, const uint8_t *ptr, size_t len);
void orrery_bench_c_push(uint64_t pane, uint64_t n, size_t len);
