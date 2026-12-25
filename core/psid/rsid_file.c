// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "psid/rsid_file.h"

#include <string.h>

#define MAGIC_LEN 4u
#define VERSION_LO 5u
#define LOAD_OFF 8u
#define INIT_OFF 10u
#define PLAY_OFF 12u
#define SPEED_OFF 18u
#define FLAG_BASIC 2u
#define LOWEST 0x07E8u
#define BASIC_ROM 0xA000u
#define BASIC_ROM_END 0xC000u
#define IO_FIRST 0xD000u

static int all_zero(const uint8_t* b, uint32_t n) {
    for (uint32_t i = 0; i < n; i++) {
        if (b[i]) {
            return 0;
        }
    }
    return 1;
}

int rsid_is(const uint8_t* b, uint32_t n) {
    return n >= MAGIC_LEN && memcmp(b, "RSID", MAGIC_LEN) == 0;
}

static int in_ram(uint32_t addr) {
    return addr >= LOWEST && addr < IO_FIRST && (addr < BASIC_ROM || addr >= BASIC_ROM_END);
}

static int parse_as_psid(uint8_t* b, uint32_t n, psid_header* h) {
    b[0] = 'P';
    int r = psid_parse(b, n, h);
    b[0] = 'R';
    return r;
}

int rsid_parse(uint8_t* b, uint32_t n, psid_header* h) {
    if (!rsid_is(b, n)) {
        memset(h, 0, sizeof *h);
        return PSID_E_NOT_SID;
    }
    int r = parse_as_psid(b, n, h);
    if (r != PSID_OK) {
        return r;
    }
    if (h->version < 2u || !all_zero(b + LOAD_OFF, 2u) || !all_zero(b + PLAY_OFF, 2u) ||
        !all_zero(b + SPEED_OFF, 4u)) {
        r = PSID_E_HEADER;
    } else if (h->flags & FLAG_BASIC) {
        r = RSID_E_BASIC;
    } else if (h->load < LOWEST) {
        r = PSID_E_LOAD;
    } else if (!in_ram(h->init) || h->init - (uint32_t)h->load >= h->data_len) {
        r = PSID_E_HEADER;
    }
    if (r != PSID_OK) {
        memset(h, 0, sizeof *h);
    }
    return r;
}
