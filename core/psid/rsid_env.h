// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_RSID_ENV_H
#define SIDOU_RSID_ENV_H

#include "psid/psid_env.h"

#ifdef __cplusplus
extern "C" {
#endif

enum { RSID_RUN_OK = 0, RSID_RUN_JAM, RSID_RUN_ROM, RSID_RUN_BRK };

typedef struct {
    uint16_t latch;
    uint16_t count;
    uint8_t ctrl;
    uint8_t delay;
} rsid_timer;

typedef struct {
    rsid_timer a, b;
    uint8_t flags;
    uint8_t mask;
    uint8_t serial;
    uint8_t port[4];
} rsid_cia;

typedef struct {
    cpu6502 cpu;
    const psid_header* h;
    psid_sink sink;
    void* sink_ctx;
    sid_shadow* shadow[2];
    uint32_t clock;
    uint32_t frame;
    uint32_t line;
    uint32_t synced;
    uint32_t compare;
    uint16_t stop_pc;
    uint8_t stop;
    uint8_t nmi_was;
    uint8_t nmi_due;
    uint8_t vic_flags;
    uint8_t vic_mask;
    uint8_t vic[64];
    rsid_cia cia[2];
} rsid_env;

void rsid_env_load(rsid_env* e, uint8_t* mem, const psid_header* h, const uint8_t* file);

int rsid_env_start(rsid_env* e, uint32_t song);

int rsid_env_run(rsid_env* e, uint32_t until);

#ifdef __cplusplus
}
#endif

#endif
