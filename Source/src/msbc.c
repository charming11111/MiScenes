// SPDX-License-Identifier: LGPL-2.1-or-later
// MiScenes Windows wrapper, 2026-12-22. See App/libsbc-LICENSE.txt.
// Thin ABI for BlueZ libsbc 2.2. A separate decoder lives for each hold.
#include <stdlib.h>
#include <stdint.h>
#include "sbc.h"

__declspec(dllexport) sbc_t *mi_open(void) {
    sbc_t *s = calloc(1, sizeof(*s));
    if (!s) return NULL;
    if (sbc_init_msbc(s, 0) < 0) { free(s); return NULL; }
    s->endian = SBC_LE;
    return s;
}
__declspec(dllexport) int mi_frame(sbc_t *s, const uint8_t *src, int n, uint8_t *dst, int capacity) {
    if (!s || !src || !dst || n != 57 || capacity < 240 ||
        src[0] != 0xad || src[1] || src[2]) return -1;
    size_t written = 0;
    ssize_t used = sbc_decode(s, src, 57, dst, 240, &written);
    return (used == 57 && written == 240) ? 240 : -2;
}
__declspec(dllexport) void mi_close(sbc_t *s) {
    if (s) { sbc_finish(s); free(s); }
}
