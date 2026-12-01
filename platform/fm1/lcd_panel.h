/* SPDX-FileCopyrightText: 2026 Leo Kuroshita (@kurogedelic), Hügelton Instruments
 * SPDX-FileCopyrightText: 2026 SIDOU contributors
 * SPDX-License-Identifier: GPL-3.0-only */
#ifndef SIDOU_FM1_LCD_PANEL_H
#define SIDOU_FM1_LCD_PANEL_H

#include <stdint.h>

#define LCD_POWER_MS 80u
#define LCD_RESET_TO_WAKE_MS 150u
#define LCD_OFF_TO_WAKE_MS 100u
#define LCD_RESET_TO_OFF_MS (LCD_RESET_TO_WAKE_MS - LCD_OFF_TO_WAKE_MS)
#define LCD_WAKE_MS 120u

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

static const uint8_t lcd_panel_setup[] = {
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

#endif
