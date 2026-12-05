// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "power_on_keys.h"

#include "fm1_input.h"
#include "fm1_sys.h"
#include "panel.h"

static void raw_pins(void) {
    static const uint8_t LEDP[4][2] = {{FM1_PH, 6}, {FM1_PH, 9}, {FM1_PA, 9}, {FM1_PA, 10}};
    const uint32_t rows_a = (1u << 0) | (1u << 5) | (1u << 6) | (1u << 7) | (1u << 8);
    const uint32_t sr = (1u << 1) | (1u << 3) | (1u << 4), row_b = 1u << 7;
    for (uint32_t i = 0; i < 4u; i++) {
        uint32_t p = LEDP[i][0], m = 1u << LEDP[i][1];
        FM1_PR(p, FM1_DIE) |= m;
        FM1_PR(p, FM1_OUT) &= ~m;
        FM1_PR(p, FM1_DIR) &= ~m;
    }
    FM1_PR(FM1_PA, FM1_DIE) |= rows_a;
    FM1_PR(FM1_PA, FM1_DIR) |= rows_a;
    FM1_PR(FM1_PA, FM1_PD) &= ~rows_a;
    FM1_PR(FM1_PA, FM1_PU) |= rows_a;
    FM1_PR(FM1_PB, FM1_DIE) |= row_b;
    FM1_PR(FM1_PB, FM1_DIR) |= row_b;
    FM1_PR(FM1_PB, FM1_PD) &= ~row_b;
    FM1_PR(FM1_PB, FM1_PU) |= row_b;
    FM1_PR(FM1_PA, FM1_DIE) |= sr;
    FM1_PR(FM1_PA, FM1_PU) &= ~sr;
    FM1_PR(FM1_PA, FM1_PD) &= ~sr;
    FM1_PR(FM1_PA, FM1_OUT) &= ~sr;
    FM1_PR(FM1_PA, FM1_DIR) &= ~sr;
}

#define RAW_OE (1u << 2)
#define RAW_NOTES (1u << 31)

static uint32_t raw_keys(void) {
    raw_pins();
    uint32_t out = FM1_PR(FM1_PA, FM1_OUT) & RAW_OE, dir = FM1_PR(FM1_PA, FM1_DIR) & RAW_OE;
    FM1_PR(FM1_PA, FM1_OUT) &= ~RAW_OE;
    FM1_PR(FM1_PA, FM1_DIR) &= ~RAW_OE;
    uint32_t keys = 0;
    for (uint32_t p = 0; p < FM1_NCOL; p++) {
        fm1__sr_word(0xFFFFu ^ (1u << p) ^ (p < 2u ? 1u << (11u + p) : 0u));
        fm1_delay_us(FM1_SETTLE_US);
        uint32_t raw = fm1__rows();
        for (uint32_t r = 1; r < 5u; r++) {
            int32_t id = FM1_KEYMAP[r][p];
            if (id >= 0 && ((raw >> r) & 1u)) {
                keys |= id < 14 ? 1u << id : RAW_NOTES;
            }
        }
    }
    fm1__sr_word(0xFFFFu);
    FM1_PR(FM1_PA, FM1_OUT) = (FM1_PR(FM1_PA, FM1_OUT) & ~RAW_OE) | out;
    FM1_PR(FM1_PA, FM1_DIR) = (FM1_PR(FM1_PA, FM1_DIR) & ~RAW_OE) | dir;
    return keys;
}

static void raw_dark(void) {
    FM1_PR(FM1_PA, FM1_OUT) |= RAW_OE;
    FM1_PR(FM1_PA, FM1_DIR) &= ~RAW_OE;
}

__attribute__((noinline)) void power_on_enter_uboot(void) {
    fm1_wdt_stop();
    fm1_enter_uboot();
}

#if !defined(SIDOU_TEST_DEATH_MS)
#define UBOOT_SAMPLES 21u
#define UBOOT_GAP_MS 50u
#define UBOOT_KEY (1u << PANEL_BTN_OCT_DOWN)

void power_on_uboot_gesture(void) {
    fm1_time_init();
    for (uint32_t i = 0;; i++) {
        if (raw_keys() != UBOOT_KEY) {
            return;
        }
        if (i + 1u == UBOOT_SAMPLES) {
            break;
        }
        fm1_wdt_feed();
        fm1_delay_ms(UBOOT_GAP_MS);
    }
    raw_dark();
    power_on_enter_uboot();
}
#else
void power_on_uboot_gesture(void) {}
#endif
