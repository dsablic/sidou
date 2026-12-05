// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include "install_guard.h"
#include "power_on_keys.h"
#include "fm1_sys.h"
#define used
#include "fm1_flash.h"
#undef used

#define CRC16_POLY 0x1021u
#define CRC16_TOP 0x8000u
#define CRC16_MASK 0xFFFFu
#define BITS_PER_BYTE 8u
#define TRIES_MAGIC_MASK (~INSTALL_GUARD_TRIES_MASK)
#define RECORD_CRC_AT 0u
#define RECORD_MARK_AT 6u
#define RECORD_BODY_AT 2u
#define DATA_AREA 0x93000u
#define FLASH_END 0x100000u
#define XIP_TOP 0x07FFFFFFu
#define PLAIN_WINDOW 2u

static volatile uint32_t* const tries = (volatile uint32_t*)INSTALL_GUARD_TRIES_AT;

static void plain_window(void) {
    SFCENC_CON &= (uint8_t)~PLAIN_WINDOW;
    SFCENC_UNENC_L = FL_XIP(DATA_AREA);
    SFCENC_UNENC_H = XIP_TOP;
    SFCENC_CON |= PLAIN_WINDOW;
    fl_inval(DATA_AREA, FLASH_END - DATA_AREA);
}

static uint32_t crc16(const volatile uint8_t* p, uint32_t n) {
    uint32_t c = 0;
    while (n--) {
        c ^= (uint32_t)*p++ << BITS_PER_BYTE;
        for (uint32_t i = 0; i < BITS_PER_BYTE; i++) {
            c = c & CRC16_TOP ? (c << 1) ^ CRC16_POLY : c << 1;
        }
        c &= CRC16_MASK;
    }
    return c;
}

static uint32_t rd16(const volatile uint8_t* p) {
    return (uint32_t)p[0] | (uint32_t)p[1] << BITS_PER_BYTE;
}

static int unfinished_install(const volatile uint8_t* record) {
    uint32_t crc = rd16(record + RECORD_CRC_AT);
    return rd16(record + RECORD_MARK_AT) == INSTALL_GUARD_RECORD_MARK && crc != 0 &&
           crc == crc16(record + RECORD_BODY_AT, INSTALL_GUARD_RECORD_LEN - RECORD_BODY_AT);
}

static uint32_t tries_so_far(void) {
    uint32_t t = *tries;
    return (t & TRIES_MAGIC_MASK) == INSTALL_GUARD_TRIES_MAGIC ? t & INSTALL_GUARD_TRIES_MASK : 0;
}

void install_guard(void) {
    power_on_uboot_gesture();
    plain_window();
    const volatile uint8_t* record = (const volatile uint8_t*)FL_XIP(INSTALL_GUARD_RECORD);
    uint32_t n = tries_so_far();
    if (n >= INSTALL_GUARD_MAX_TRIES || !unfinished_install(record)) {
        return;
    }
    *tries = INSTALL_GUARD_TRIES_MAGIC | (n + 1u);
    uint8_t parm[FM1_UPDATA_PARM_LEN];
    for (uint32_t i = 0; i < FM1_UPDATA_PARM_LEN; i++) {
        parm[i] = i < INSTALL_GUARD_RECORD_LEN ? record[i] : 0;
    }
    fm1_enter_update(parm);
}
