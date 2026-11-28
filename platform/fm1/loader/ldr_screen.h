// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_LDR_SCREEN_H
#define SIDOU_LDR_SCREEN_H

#include <stdint.h>

#define LDR_SCREEN_W 240u
#define LDR_SCREEN_H 240u
#define LDR_SCREEN_GLYPH_W 5u
#define LDR_SCREEN_GLYPH_H 7u
#define LDR_SCREEN_GLYPHS 32u
#define LDR_SCREEN_ADVANCE (LDR_SCREEN_GLYPH_W + 1u)

#define LDR_SCREEN_TITLE_Y 28u
#define LDR_SCREEN_TITLE_SCALE 6u
#define LDR_SCREEN_STATUS_Y 90u
#define LDR_SCREEN_HEADLINE_Y 98u
#define LDR_SCREEN_HEADLINE_SCALE 3u
#define LDR_SCREEN_FIRST_LINE_Y 134u
#define LDR_SCREEN_SECOND_LINE_Y 154u
#define LDR_SCREEN_LINE_SCALE 2u
#define LDR_SCREEN_BAR_X 20u
#define LDR_SCREEN_BAR_Y 186u
#define LDR_SCREEN_BAR_W 200u
#define LDR_SCREEN_BAR_H 10u
#define LDR_SCREEN_PERCENT_Y 206u
#define LDR_SCREEN_TOTAL_MAX (0xFFFFFFFFu / LDR_SCREEN_BAR_W)

#define LDR_SCREEN_BACKGROUND 0x0000u
#define LDR_SCREEN_INK 0xFFFFu
#define LDR_SCREEN_THEME 0x7536u
#define LDR_SCREEN_ALERT 0x9B2Bu
#define LDR_SCREEN_TRACK 0x4228u

extern const char ldr_screen_glyphs[LDR_SCREEN_GLYPHS + 1u];
extern const uint8_t ldr_screen_font[LDR_SCREEN_GLYPHS][LDR_SCREEN_GLYPH_W];

void ldr_fill(uint32_t x, uint32_t y, uint32_t w, uint32_t h, uint16_t rgb565);

void ldr_screen_waiting(void);
void ldr_screen_checking(void);
void ldr_screen_progress(uint32_t done, uint32_t total);
void ldr_screen_failed(int32_t code);

#endif
