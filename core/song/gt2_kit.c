// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "gt2_kit.h"

#include <string.h>

#define N(n) (0x80u + (n))
#define END 0xffu

#define DRUM(ad, wave, pulse, name) {{ad, 0x00, wave, pulse, 0, 0, 0, 2, 0x08}, name}

const gt2_kit_drum gt2_kit_instr[GT2_KIT_DRUMS] = {
    DRUM(0x19, 1, 0, "KICK"),
    DRUM(0x16, 9, 1, "SNARE"),
    DRUM(0x12, 15, 0, "CL HAT"),
    DRUM(0x18, 18, 0, "OP HAT"),
    DRUM(0x15, 21, 0, "CLAP"),
    DRUM(0x18, 28, 0, "TOM LO"),
    DRUM(0x17, 35, 0, "TOM HI"),
    DRUM(0x12, 42, 1, "RIM"),
};

#define SR 0xf6u

#define ROWS(...) __VA_ARGS__
const uint8_t gt2_kit_wave[2][GT2_KIT_WAVE_ROWS] = {
    {ROWS(0x11, 0x11, SR, 0x11, 0x11, 0x11, 0x11, END,
          0x41, 0x81, SR, 0x81, 0x81, END,
          0x81, SR, END,
          0x81, SR, END,
          0x81, SR, 0xe1, 0x81, 0xe1, 0x81, END,
          0x11, 0x11, SR, 0x11, 0x11, 0x11, END,
          0x11, 0x11, SR, 0x11, 0x11, 0x11, END,
          0x41, 0x81, SR, END)},
    {ROWS(N(48), N(29), 0x09, N(26), N(24), N(23), N(22), 0,
          N(50), N(90), 0x06, N(82), N(76), 0,
          N(95), 0x02, 0,
          N(92), 0x08, 0,
          N(84), 0x05, N(84), N(84), N(84), N(82), 0,
          N(45), N(42), 0x08, N(40), N(38), N(37), 0,
          N(52), N(49), 0x07, N(47), N(45), N(44), 0,
          N(70), N(88), 0x01, 0)},
};

const uint8_t gt2_kit_pulse[2][GT2_KIT_PULSE_ROWS] = {{0x88, END}, {0x00, 0}};

uint32_t gt2_kit_find(const gt2_song* s, uint32_t drum) {
    for (uint32_t i = 1u; i <= GT2_MAX_INSTR; i++)
        if (!memcmp(s->instr[i - 1u], gt2_kit_instr[drum].head, GT2_INS_NAME))
            return i;
    return 0u;
}

#define WAVE_FIRST 0x10u
#define WAVE_END 0xe0u
#define GATE 0x01u
#define KEEP_NOTE 0x80u
#define TEST_BIT 0x08u
#define DECAY 0x0fu
#define FASTEST_ATTACK 0x10u

static const uint8_t over_wave[GT2_KIT_OVER_DRUMS][2][GT2_KIT_OVER_FRAMES] = {
    {{0x11, 0x11, 0x11}, {N(48), N(29), N(24)}},
    {{0x11, 0x81, 0x81}, {N(50), N(90), N(82)}},
};
static const char over_name[GT2_KIT_OVER_DRUMS][6] = {"KICK+", "SNR+"};

static uint32_t wave_of(const gt2_song* s, uint32_t instr) {
    return instr && instr <= GT2_MAX_INSTR ? s->instr[instr - 1u][GT2_INS_WAVE] : 0u;
}

uint32_t gt2_kit_over_drum(const gt2_song* s, uint32_t instr) {
    uint32_t at = wave_of(s, instr), d = 0u;
    if (!at || at - 1u + GT2_KIT_OVER_ROWS > GT2_TABLE_ROWS)
        return GT2_KIT_DRUMS;
    const uint8_t* left = &s->ltable[GT2_WTBL][at - 1u];
    const uint8_t* right = &s->rtable[GT2_WTBL][at - 1u];
    while (d < GT2_KIT_OVER_DRUMS && (memcmp(left, over_wave[d][0], GT2_KIT_OVER_FRAMES) ||
                                      memcmp(right, over_wave[d][1], GT2_KIT_OVER_FRAMES)))
        d++;
    return d < GT2_KIT_OVER_DRUMS && left[GT2_KIT_OVER_FRAMES] == END && right[GT2_KIT_OVER_FRAMES]
               ? d
               : GT2_KIT_DRUMS;
}

int gt2_kit_over(const gt2_song* s, uint32_t drum, uint32_t bass, uint32_t wave,
                 uint8_t left[GT2_KIT_OVER_ROWS], uint8_t right[GT2_KIT_OVER_ROWS],
                 uint8_t instr[GT2_INSTR_BYTES]) {
    uint32_t at = wave_of(s, bass);
    if (!at || gt2_kit_over_drum(s, bass) != GT2_KIT_DRUMS)
        return 0;
    uint8_t first = s->ltable[GT2_WTBL][at - 1u];
    if (first < WAVE_FIRST || first >= WAVE_END || !(first & GATE) ||
        s->rtable[GT2_WTBL][at - 1u] == KEEP_NOTE)
        return 0;
    memcpy(left, over_wave[drum][0], GT2_KIT_OVER_FRAMES);
    memcpy(right, over_wave[drum][1], GT2_KIT_OVER_FRAMES);
    left[GT2_KIT_OVER_FRAMES] = END;
    right[GT2_KIT_OVER_FRAMES] = (uint8_t)at;
    memcpy(instr, s->instr[bass - 1u], GT2_INS_NAME);
    if (instr[GT2_INS_AD] > (FASTEST_ATTACK | DECAY))
        instr[GT2_INS_AD] = (uint8_t)(FASTEST_ATTACK | (instr[GT2_INS_AD] & DECAY));
    instr[GT2_INS_WAVE] = (uint8_t)wave;
    instr[GT2_INS_FIRSTWAVE] = TEST_BIT;
    memset(instr + GT2_INS_NAME, 0, GT2_INSTR_NAME);
    uint32_t n = 0u;
    for (; over_name[drum][n]; n++)
        instr[GT2_INS_NAME + n] = (uint8_t)over_name[drum][n];
    memcpy(instr + GT2_INS_NAME + n, s->instr[bass - 1u] + GT2_INS_NAME, GT2_INSTR_NAME - 1u - n);
    return 1;
}

static int plays_over(const gt2_song* s, uint32_t instr, uint32_t drum, uint32_t bass) {
    uint8_t left[GT2_KIT_OVER_ROWS], right[GT2_KIT_OVER_ROWS], want[GT2_INSTR_BYTES];
    uint32_t at = wave_of(s, instr);
    return gt2_kit_over_drum(s, instr) == drum &&
           gt2_kit_over(s, drum, bass, at, left, right, want) &&
           s->rtable[GT2_WTBL][at - 1u + GT2_KIT_OVER_FRAMES] == right[GT2_KIT_OVER_FRAMES] &&
           !memcmp(s->instr[instr - 1u], want, GT2_INS_NAME);
}

uint32_t gt2_kit_over_bass(const gt2_song* s, uint32_t instr) {
    uint32_t drum = gt2_kit_over_drum(s, instr);
    for (uint32_t b = 1u; drum != GT2_KIT_DRUMS && b <= GT2_MAX_INSTR; b++)
        if (plays_over(s, instr, drum, b))
            return b;
    return instr;
}

uint32_t gt2_kit_over_find(const gt2_song* s, uint32_t drum, uint32_t bass) {
    for (uint32_t i = 1u; i <= GT2_MAX_INSTR; i++)
        if (plays_over(s, i, drum, bass))
            return i;
    return 0u;
}
