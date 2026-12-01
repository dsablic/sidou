// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "ldr_screen.h"

#define PERCENT_FULL 100u
#define DECIMAL 10u

static uint32_t bar_shown;
static uint32_t percent_shown;
static uint8_t writing;

static uint32_t length(const char* t) {
    uint32_t n = 0;
    while (t[n]) {
        n++;
    }
    return n;
}

static void text(uint32_t y, uint32_t scale, uint16_t colour, const char* t) {
    uint32_t x = (LDR_SCREEN_W - (length(t) * LDR_SCREEN_ADVANCE - 1u) * scale) / 2u;
    for (; *t; t++, x += LDR_SCREEN_ADVANCE * scale) {
        uint32_t g = 0;
        while (ldr_screen_glyphs[g] && ldr_screen_glyphs[g] != *t) {
            g++;
        }
        for (uint32_t c = 0; ldr_screen_glyphs[g] && c < LDR_SCREEN_GLYPH_W; c++) {
            for (uint32_t r = 0; r < LDR_SCREEN_GLYPH_H; r++) {
                if (ldr_screen_font[g][c] >> r & 1u) {
                    ldr_fill(x + c * scale, y + r * scale, scale, scale, colour);
                }
            }
        }
    }
}

static char* digits_before(char* end, uint32_t v) {
    do {
        *--end = (char)('0' + v % DECIMAL);
        v /= DECIMAL;
    } while (v);
    return end;
}

static char* text_before(char* end, const char* t) {
    uint32_t n = length(t);
    end -= n;
    for (uint32_t i = 0; i < n; i++) {
        end[i] = t[i];
    }
    return end;
}

static void status(const char* headline, uint16_t colour, const char* first, const char* second) {
    ldr_fill(0, LDR_SCREEN_STATUS_Y, LDR_SCREEN_W, LDR_SCREEN_H - LDR_SCREEN_STATUS_Y,
             LDR_SCREEN_BACKGROUND);
    text(LDR_SCREEN_HEADLINE_Y, LDR_SCREEN_HEADLINE_SCALE, colour, headline);
    text(LDR_SCREEN_FIRST_LINE_Y, LDR_SCREEN_LINE_SCALE, LDR_SCREEN_INK, first);
    text(LDR_SCREEN_SECOND_LINE_Y, LDR_SCREEN_LINE_SCALE, LDR_SCREEN_INK, second);
    writing = 0;
}

static void show_percent(uint32_t percent) {
    char shown[sizeof "100%"];
    char* end = &shown[sizeof shown - 2u];
    end[0] = '%';
    end[1] = 0;
    ldr_fill(0, LDR_SCREEN_PERCENT_Y, LDR_SCREEN_W, LDR_SCREEN_GLYPH_H * LDR_SCREEN_LINE_SCALE,
             LDR_SCREEN_BACKGROUND);
    text(LDR_SCREEN_PERCENT_Y, LDR_SCREEN_LINE_SCALE, LDR_SCREEN_INK, digits_before(end, percent));
    percent_shown = percent;
}

void ldr_screen_waiting(void) {
    ldr_fill(0, 0, LDR_SCREEN_W, LDR_SCREEN_STATUS_Y, LDR_SCREEN_BACKGROUND);
    text(LDR_SCREEN_TITLE_Y, LDR_SCREEN_TITLE_SCALE, LDR_SCREEN_THEME, "SIDOU");
    status("UPDATE MODE", LDR_SCREEN_INK, "CONNECT USB", "RUN THE INSTALLER");
}

void ldr_screen_checking(void) {
    status("CHECKING", LDR_SCREEN_INK, "", "");
}

void ldr_screen_progress(uint32_t done, uint32_t total) {
    if (!writing) {
        status("WRITING", LDR_SCREEN_INK, "DO NOT SWITCH OFF", "");
        ldr_fill(LDR_SCREEN_BAR_X, LDR_SCREEN_BAR_Y, LDR_SCREEN_BAR_W, LDR_SCREEN_BAR_H,
                 LDR_SCREEN_TRACK);
        bar_shown = 0;
        show_percent(0);
        writing = 1;
    }
    uint32_t bar = done * LDR_SCREEN_BAR_W / total;
    if (bar > bar_shown) {
        ldr_fill(LDR_SCREEN_BAR_X + bar_shown, LDR_SCREEN_BAR_Y, bar - bar_shown, LDR_SCREEN_BAR_H,
                 LDR_SCREEN_THEME);
        bar_shown = bar;
    }
    uint32_t percent = done * PERCENT_FULL / total;
    if (percent > percent_shown) {
        show_percent(percent);
    }
}

void ldr_screen_failed(int32_t code) {
    char line[sizeof "ERROR -2147483648"];
    char* end = &line[sizeof line - 1u];
    *end = 0;
    char* shown = digits_before(end, code < 0 ? 0u - (uint32_t)code : (uint32_t)code);
    if (code < 0) {
        *--shown = '-';
    }
    status("UPDATE FAILED", LDR_SCREEN_ALERT, text_before(shown, "ERROR "), "RUN THE INSTALLER");
}
