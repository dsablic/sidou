// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "asid_out.h"

#define SYSEX 0xf0u
#define SYSEX_END 0xf7u
#define ELEKTRON_ASID 0x2du
#define ASID_START 0x4cu
#define ASID_STOP 0x4du
#define ASID_REGISTERS 0x4eu
#define MASK_AT 3u
#define MSB_AT 7u
#define DATA_AT 11u
#define IDS_PER_MASK 7u
#define VOICE_REGISTERS 7u
#define CONTROL 4u
#define MODE_VOLUME 24u
#define FRAME_MASK (ASID_OUT_FRAMES - 1u)

_Static_assert((ASID_OUT_FRAMES & FRAME_MASK) == 0u, "the frame ring is a power of two");
_Static_assert(ASID_OUT_MESSAGE_MAX == DATA_AT + SID_REGISTERS + 1u,
               "the longest message has every register");

enum { STAGE_IDLE, STAGE_PLAYING, STAGE_ENDING };

static const uint8_t REGISTER_OF_ID[SID_REGISTERS] = {0,  1,  2,  3,  5,  6,  7,  8,  9,
                                                      10, 12, 13, 14, 15, 16, 17, 19, 20,
                                                      21, 22, 23, 24, 4,  11, 18};

void asid_out_take(asid_out* o, const sid* chip) {
    uint8_t head = o->head;
    if ((uint8_t)(head - o->tail) >= ASID_OUT_FRAMES) {
        return;
    }
    sid_registers(chip, o->frame[head & FRAME_MASK]);
    __asm__ volatile("" ::: "memory");
    o->head = (uint8_t)(head + 1u);
}

static uint32_t command(uint8_t* msg, uint8_t which) {
    msg[0] = SYSEX;
    msg[1] = ELEKTRON_ASID;
    msg[2] = which;
    msg[3] = SYSEX_END;
    return MASK_AT + 1u;
}

static uint32_t registers(asid_out* o, const uint8_t* now, uint8_t* msg) {
    uint32_t n = DATA_AT;
    int full = o->until_full == 0u;
    o->until_full = (uint8_t)(full ? ASID_OUT_FULL_EVERY - 1u : o->until_full - 1u);
    (void)command(msg, ASID_REGISTERS);
    for (uint32_t i = MASK_AT; i < DATA_AT; i++) {
        msg[i] = 0u;
    }
    for (uint32_t id = 0u; id < SID_REGISTERS; id++) {
        uint32_t reg = REGISTER_OF_ID[id];
        uint8_t value = now[reg];
        if (!full && value == o->sent[reg]) {
            continue;
        }
        uint32_t group = id / IDS_PER_MASK, bit = id % IDS_PER_MASK;
        o->sent[reg] = value;
        msg[MASK_AT + group] |= (uint8_t)(1u << bit);
        msg[MSB_AT + group] |= (uint8_t)((value >> 7) << bit);
        msg[n++] = value & 0x7fu;
    }
    if (n == DATA_AT) {
        return 0u;
    }
    msg[n] = SYSEX_END;
    return n + 1u;
}

static uint32_t silence(asid_out* o, uint8_t* msg) {
    uint8_t quiet[SID_REGISTERS];
    for (uint32_t r = 0u; r < SID_REGISTERS; r++) {
        quiet[r] = o->sent[r];
    }
    for (uint32_t r = CONTROL; r < MODE_VOLUME; r += VOICE_REGISTERS) {
        quiet[r] &= 0xfeu;
    }
    quiet[MODE_VOLUME] &= 0xf0u;
    o->until_full = 0u;
    return registers(o, quiet, msg);
}

uint32_t asid_out_message(asid_out* o, int playing, uint8_t msg[ASID_OUT_MESSAGE_MAX]) {
    if (!playing) {
        o->tail = o->head;
        if (o->stage == STAGE_PLAYING) {
            o->stage = STAGE_ENDING;
            return silence(o, msg);
        }
        if (o->stage == STAGE_ENDING) {
            o->stage = STAGE_IDLE;
            return command(msg, ASID_STOP);
        }
        return 0u;
    }
    while (o->tail != o->head) {
        if (o->stage != STAGE_PLAYING) {
            o->stage = STAGE_PLAYING;
            o->until_full = 0u;
            return command(msg, ASID_START);
        }
        uint8_t tail = o->tail;
        uint32_t n = registers(o, o->frame[tail & FRAME_MASK], msg);
        __asm__ volatile("" ::: "memory");
        o->tail = (uint8_t)(tail + 1u);
        if (n) {
            return n;
        }
    }
    return 0u;
}

void asid_out_unplugged(asid_out* o) {
    o->tail = o->head;
    o->stage = STAGE_IDLE;
}
