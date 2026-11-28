/* SPDX-FileCopyrightText: 2026 Leo Kuroshita (@kurogedelic), Hügelton Instruments
 * SPDX-FileCopyrightText: 2026 SIDOU contributors
 * SPDX-License-Identifier: GPL-3.0-only */
#include "lcd.h"

#include "fm1_lcd_hw.h"
#include "lcd_panel.h"
#include "fm1_time.h"

#define LCD_BAUD 4u
#define LCD_PARAMS_MAX 16u

static uint16_t buffers[2][LCD_BUFFER_PIXELS] __attribute__((aligned(4)));
static uint8_t next_buffer;
_Static_assert(LCD_GAMMA_BYTES <= LCD_PARAMS_MAX, "a gamma curve fits the parameter buffer");

static uint8_t small[LCD_PARAMS_MAX] __attribute__((aligned(4)));
static uint8_t busy;
lcd_counters lcd_count;

void lcd_sync(void) {
    if (!busy) {
        return;
    }
    fm1_lcd_wait();
    fm1_lcd_deselect();
    busy = 0;
}

int lcd_busy(void) {
    return busy && !(FM1_LCD_SPI_CON & 0x8000u);
}

static void cmd(uint8_t c) {
    lcd_sync();
    fm1_lcd_send_cmd(c);
    lcd_count.bytes++;
    fm1_lcd_wait();
    fm1_lcd_deselect();
}

static void data(const void* p, uint32_t n) {
    lcd_sync();
    fm1_lcd_send_data(p, n);
    lcd_count.bytes += n;
    busy = 1;
}

static void cmd_data(uint8_t c, const uint8_t* bytes, uint32_t n) {
    cmd(c);
    lcd_sync();
    for (uint32_t i = 0; i < n; i++) {
        small[i] = bytes[i];
    }
    data(small, n);
}

static void window(uint32_t x0, uint32_t y0, uint32_t x1, uint32_t y1) {
    const uint8_t cols[4] = {(uint8_t)(x0 >> 8), (uint8_t)x0, (uint8_t)(x1 >> 8), (uint8_t)x1};
    const uint8_t rows[4] = {(uint8_t)(y0 >> 8), (uint8_t)y0, (uint8_t)(y1 >> 8), (uint8_t)y1};
    cmd_data(LCD_CASET, cols, 4);
    cmd_data(LCD_RASET, rows, 4);
    cmd(LCD_RAMWR);
}

static void wait_since(uint32_t start, uint32_t ms) {
    while ((uint32_t)(fm1_ticks() - start) < ms * 1000u * FM1_TICKS_PER_US) {
    }
}

static uint32_t command_then(uint8_t c, void (*work)(void)) {
    cmd(c);
    uint32_t sent = fm1_ticks();
    if (work) {
        work();
    }
    return sent;
}

static void send_setup(void) {
    for (uint32_t i = 0; i < sizeof lcd_panel_setup; i += 2u + lcd_panel_setup[i + 1u]) {
        uint32_t n = lcd_panel_setup[i + 1u];
        if (n) {
            cmd_data(lcd_panel_setup[i], &lcd_panel_setup[i + 2u], n);
        } else {
            cmd(lcd_panel_setup[i]);
        }
    }
}

void lcd_init(void (*during)(void), void (*while_waking)(void)) {
    fm1_lcd_hw_init();
    fm1_delay_ms(LCD_POWER_MS);
    wait_since(command_then(LCD_SWRESET, 0), LCD_RESET_TO_OFF_MS);
    wait_since(command_then(LCD_DISPOFF, during), LCD_OFF_TO_WAKE_MS);
    wait_since(command_then(LCD_SLPOUT, while_waking), LCD_WAKE_MS);
    send_setup();
    fm1_lcd_baud(LCD_BAUD);
}

void lcd_on(void) {
    cmd(LCD_DISPON);
}

uint16_t* lcd_buffer(void) {
    return buffers[next_buffer];
}

void lcd_send(uint32_t x, uint32_t y, uint32_t w, uint32_t h) {
    window(x, y, x + w - 1u, y + h - 1u);
    data(buffers[next_buffer], w * h * 2u);
    next_buffer ^= 1u;
    lcd_count.windows++;
}
