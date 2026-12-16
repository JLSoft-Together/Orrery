#ifndef ORRERY_TERM_H
#define ORRERY_TERM_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*orrery_term_byte_cb)(void *ctx, uint64_t pane, const uint8_t *ptr, size_t len);

void orrery_term_set_byte_cb(void *ctx, orrery_term_byte_cb cb);
void orrery_term_clear_byte_cb(void);
void orrery_term_pause_read(uint64_t pane);
void orrery_term_resume_read(uint64_t pane);

#ifdef __cplusplus
}
#endif

#endif
