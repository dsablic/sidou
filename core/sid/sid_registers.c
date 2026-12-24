// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "sid.h"

void sid_registers(const sid* s, uint8_t r[SID_REGISTERS]) {
    for (uint32_t v = 0; v < 3u; v++) {
        const sid_osc* o = &s->osc[v];
        const sid_env* e = &s->env[v];
        uint8_t* q = &r[7u * v];
        q[0] = (uint8_t)o->freq;
        q[1] = (uint8_t)(o->freq >> 8);
        q[2] = (uint8_t)o->pw;
        q[3] = (uint8_t)(o->pw >> 8);
        q[4] = o->control;
        q[5] = (uint8_t)(e->attack << 4 | e->decay);
        q[6] = (uint8_t)((e->sustain & 0xf0u) | e->release);
    }
    r[21] = (uint8_t)(s->fc & 7u);
    r[22] = (uint8_t)(s->fc >> 3);
    r[23] = (uint8_t)(s->res << 4 | s->routing);
    r[24] = s->mode_vol;
}
