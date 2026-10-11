#pragma once
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
void *fr_create(const char *directory, uint32_t mode);
int32_t fr_frame(void *engine, uint8_t mask, uint8_t *pixels, size_t length);
void fr_destroy(void *engine);
#define FR_FRAME_BYTES (240 * 160 * 4)
#ifdef __cplusplus
}
#endif
