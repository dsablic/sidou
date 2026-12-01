// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "ldr_panel.h"

#include "fm1_lcd_hw.h"
#include "lcd.h"
#include "lcd_panel.h"
#include "ldr_screen.h"

#define SPINS_PER_MS 90000u
#define WAKE_STEPS 3u
#define WINDOW_PARAMS 4u

static const uint8_t wake[WAKE_STEPS][2] = {
    {LCD_SWRESET, LCD_RESET_TO_OFF_MS},
    {LCD_DISPOFF, LCD_OFF_TO_WAKE_MS},
    {LCD_SLPOUT, LCD_WAKE_MS},
};

static uint16_t row[LDR_SCREEN_W] __attribute__((aligned(4)));

static void spin_ms(uint32_t ms) {
    uint32_t spins = ms * SPINS_PER_MS;
    for (volatile uint32_t i = 0; i < spins; i++) {
    }
}

static void send(const void* bytes, uint32_t n) {
    fm1_lcd_send_data(bytes, n);
    fm1_lcd_wait();
}

static void command(uint32_t code, const uint8_t* params, uint32_t n) {
    fm1_lcd_send_cmd((uint8_t)code);
    fm1_lcd_wait();
    fm1_lcd_deselect();
    if (n) {
        uint8_t* aligned = (uint8_t*)row;
        for (uint32_t i = 0; i < n; i++) {
            aligned[i] = params[i];
        }
        send(aligned, n);
        fm1_lcd_deselect();
    }
}

static void range(uint32_t code, uint32_t first, uint32_t count) {
    uint32_t last = first + count - 1u;
    const uint8_t ends[WINDOW_PARAMS] = {(uint8_t)(first >> 8), (uint8_t)first, (uint8_t)(last >> 8),
                                         (uint8_t)last};
    command(code, ends, WINDOW_PARAMS);
}

void ldr_fill(uint32_t x, uint32_t y, uint32_t w, uint32_t h, uint16_t rgb565) {
    range(LCD_CASET, x, w);
    range(LCD_RASET, y, h);
    command(LCD_RAMWR, 0, 0);
    for (uint32_t i = 0; i < w; i++) {
        row[i] = LCD_SWAP(rgb565);
    }
    for (uint32_t r = 0; r < h; r++) {
        send(row, w * sizeof row[0]);
    }
    fm1_lcd_deselect();
}

void ldr_panel_start(void) {
    fm1_lcd_hw_init();
    spin_ms(LCD_POWER_MS);
    for (uint32_t i = 0; i < WAKE_STEPS; i++) {
        command(wake[i][0], 0, 0);
        spin_ms(wake[i][1]);
    }
    for (uint32_t i = 0; i < sizeof lcd_panel_setup; i += 2u + lcd_panel_setup[i + 1u]) {
        command(lcd_panel_setup[i], &lcd_panel_setup[i + 2u], lcd_panel_setup[i + 1u]);
    }
}

void ldr_panel_on(void) {
    command(LCD_DISPON, 0, 0);
}
