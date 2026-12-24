// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_ASID_OUT_H
#define SIDOU_ASID_OUT_H

#include <stdint.h>

#include "sid/sid.h"

#ifdef __cplusplus
extern "C" {
#endif

#define ASID_OUT_FRAMES 4u
#define ASID_OUT_MESSAGE_MAX 37u
#define ASID_OUT_FULL_EVERY 64u

typedef struct {
    volatile uint8_t head, tail;
    uint8_t stage;
    uint8_t until_full;
    uint8_t sent[SID_REGISTERS];
    uint8_t frame[ASID_OUT_FRAMES][SID_REGISTERS];
} asid_out;

void asid_out_take(asid_out* o, const sid* chip);
uint32_t asid_out_message(asid_out* o, int playing, uint8_t msg[ASID_OUT_MESSAGE_MAX]);
void asid_out_unplugged(asid_out* o);

#ifdef __cplusplus
}
#endif

#endif
