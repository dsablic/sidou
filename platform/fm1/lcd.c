/* SPDX-FileCopyrightText: 2026 Leo Kuroshita (@kurogedelic), Hügelton Instruments
 * SPDX-FileCopyrightText: 2026 SIDOU contributors
 * SPDX-License-Identifier: GPL-3.0-only */
#include "lcd.h"

#include "fm1_lcd_hw.h"
#include "fm1_time.h"

#define LCD_BAUD 4u
#define LCD_POWER_MS 80u
#define LCD_RESET_TO_WAKE_MS 150u
#define LCD_OFF_TO_WAKE_MS 100u
#define LCD_RESET_TO_OFF_MS (LCD_RESET_TO_WAKE_MS - LCD_OFF_TO_WAKE_MS)
#define LCD_WAKE_MS 120u
#define LCD_PARAMS_MAX 16u

enum {
    LCD_SWRESET = 0x01,
    LCD_SLPOUT = 0x11,
    LCD_NORON = 0x13,
    LCD_INVON = 0x21,
    LCD_DISPOFF = 0x28,
    LCD_DISPON = 0x29,
    LCD_CASET = 0x2A,
    LCD_RASET = 0x2B,
    LCD_RAMWR = 0x2C,
    LCD_MADCTL = 0x36,
    LCD_COLMOD = 0x3A,
    LCD_WRDISBV = 0x51,
    LCD_PORCTRL = 0xB2,
    LCD_GCTRL = 0xB7,
    LCD_VCOMS = 0xBB,
    LCD_LCMCTRL = 0xC0,
    LCD_VDVVRHEN = 0xC2,
    LCD_VRHS = 0xC3,
    LCD_VDVS = 0xC4,
    LCD_FRCTRL2 = 0xC6,
    LCD_PWCTRL1 = 0xD0,
    LCD_PVGAMCTRL = 0xE0,
    LCD_NVGAMCTRL = 0xE1,
    LCD_SPI2EN = 0xE7,
};

#define LCD_GAMMA_BYTES 14u
#define LCD_GAMMA 0xD0, 0x0D, 0x14, 0x0B, 0x0B, 0x07, 0x3A, 0x44, 0x50, 0x08, 0x13, 0x13, 0x2D, 0x32
#define LCD_FRAME_RATE_60_HZ 0x0F
#define LCD_RGB565_PIXELS 0x55
#define LCD_TOP_LEFT_RGB 0x00
#define LCD_SPI2_OFF 0x00
#define LCD_FULL_BRIGHTNESS 0xFF

static const uint8_t panel_setup[] = {
    LCD_PORCTRL,   5,  0x0C, 0x0C, 0x0C, 0x00, 0x33,
    LCD_GCTRL,     1,  0x56,
    LCD_VCOMS,     1,  0x18,
    LCD_LCMCTRL,   1,  0x2C,
    LCD_VDVVRHEN,  1,  0x01,
    LCD_VRHS,      1,  0x1F,
    LCD_VDVS,      1,  0x20,
    LCD_FRCTRL2,   1,  LCD_FRAME_RATE_60_HZ,
    LCD_PWCTRL1,   2,  0xA6, 0xA1,
    LCD_PVGAMCTRL, LCD_GAMMA_BYTES, LCD_GAMMA,
    LCD_NVGAMCTRL, LCD_GAMMA_BYTES, LCD_GAMMA,
    LCD_MADCTL,    1,  LCD_TOP_LEFT_RGB,
    LCD_COLMOD,    1,  LCD_RGB565_PIXELS,
    LCD_SPI2EN,    1,  LCD_SPI2_OFF,
    LCD_WRDISBV,   1,  LCD_FULL_BRIGHTNESS,
    LCD_INVON,     0,
    LCD_NORON,     0,
};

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
    for (uint32_t i = 0; i < sizeof panel_setup; i += 2u + panel_setup[i + 1u]) {
        uint32_t n = panel_setup[i + 1u];
        if (n) {
            cmd_data(panel_setup[i], &panel_setup[i + 2u], n);
        } else {
            cmd(panel_setup[i]);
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
