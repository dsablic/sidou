// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "ldr_panel.h"

#include "fm1_lcd_hw.h"
#include "fm1_time.h"
#include "lcd_panel.h"
#include "ldr_screen.h"

#define SPI_PENDING_CLEAR 0x4000u
#define WAKE_STEPS 3u

static const uint8_t wake[WAKE_STEPS][2] = {
    {LCD_SWRESET, LCD_RESET_TO_OFF_MS},
    {LCD_DISPOFF, LCD_OFF_TO_WAKE_MS},
    {LCD_SLPOUT, LCD_WAKE_MS},
};

static void command(uint32_t code) {
    fm1_lcd_send_cmd((uint8_t)code);
    fm1_lcd_wait();
}

static void param(uint32_t byte) {
    FM1_LCD_PC_OUT |= FM1_LCD_DC;
    FM1_LCD_SPI_CON |= SPI_PENDING_CLEAR;
    FM1_LCD_SPI_BUF = byte & 0xFFu;
    fm1_lcd_wait();
}

static void range(uint32_t code, uint32_t first, uint32_t count) {
    uint32_t last = first + count - 1u;
    command(code);
    param(first >> 8);
    param(first);
    param(last >> 8);
    param(last);
}

void ldr_fill(uint32_t x, uint32_t y, uint32_t w, uint32_t h, uint16_t rgb565) {
    range(LCD_CASET, x, w);
    range(LCD_RASET, y, h);
    command(LCD_RAMWR);
    for (uint32_t n = w * h; n; n--) {
        param(rgb565 >> 8);
        param(rgb565);
    }
}

void ldr_panel_start(void) {
    fm1_lcd_hw_init();
    fm1_delay_ms(LCD_POWER_MS);
    for (uint32_t i = 0; i < WAKE_STEPS; i++) {
        command(wake[i][0]);
        fm1_delay_ms(wake[i][1]);
    }
    for (uint32_t i = 0; i < sizeof lcd_panel_setup; i += 2u + lcd_panel_setup[i + 1u]) {
        command(lcd_panel_setup[i]);
        for (uint32_t k = 0; k < lcd_panel_setup[i + 1u]; k++) {
            param(lcd_panel_setup[i + 2u + k]);
        }
    }
}

void ldr_panel_on(void) {
    command(LCD_DISPON);
}
