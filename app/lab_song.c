// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "lab_song.h"

#include <string.h>

#include "live.h"
#include "song/song_ext.h"
#include "song_pages.h"

_Static_assert(LAB_SONG_ROWS >= SONG_PAGES_ARP_ROWS, "an arpeggio's rows fit a program");
_Static_assert(LAB_TABLE_RATE_MAX - 2u <= 0x0fu, "a step's wait is one delay row of its frames less two");

#define JUMP 0xffu
#define WAVE_SILENT 0xe0u
#define WAVE_DELAY_MAX 0x0fu
#define GATE_TIMER 2u
#define KEPT_VERSION 1u
#define KEPT_HEAD (1u + GT2_TABLES + 4u)

static uint32_t u16_at(const uint8_t* s, uint32_t at) {
    return (uint32_t)s[at] | (uint32_t)s[at + 1u] << 8;
}

static void put16(uint8_t* s, uint32_t at, uint32_t v) {
    s[at] = (uint8_t)v;
    s[at + 1u] = (uint8_t)(v >> 8);
}

static int32_t clampi(int32_t v, int32_t lo, int32_t hi) {
    return v < lo ? lo : v > hi ? hi : v;
}

static int32_t ratio(int32_t a, int32_t b) {
    return (a + b / 2) / b;
}

typedef struct {
    lab_song_instr* o;
    uint32_t t, first;
} prog;

static void row(prog* p, uint32_t left, uint32_t right) {
    uint32_t n = p->o->rows[p->t]++;
    p->o->left[p->t][n] = (uint8_t)left;
    p->o->right[p->t][n] = (uint8_t)right;
}

static void loop(prog* p, int32_t at, int32_t lo, int32_t hi, int32_t period, int32_t top_max) {
    int32_t span = hi - lo, half = period / 2;
    int32_t s = clampi(ratio(span, half > 0 ? half : 1), 1, 127);
    int32_t q = clampi(ratio(hi - at, s), 0, 127);
    if (at + q * s > top_max)
        q = (top_max - at) / s;
    int32_t top = at + q * s;
    int32_t t = clampi(ratio(span, s), 1, 254);
    if (top - t * s < 0)
        t = top / s;
    if (t < 1)
        return;
    if (q)
        row(p, (uint32_t)q, (uint32_t)s);
    uint32_t down = p->first + p->o->rows[p->t];
    for (int32_t dir = -1; dir <= 1; dir += 2) {
        int32_t left = t;
        while (left > 0) {
            int32_t n = left > 127 ? 127 : left;
            row(p, (uint32_t)n, (uint32_t)(uint8_t)(s * dir));
            left -= n;
        }
    }
    row(p, JUMP, down);
}

static int32_t place(uint32_t model, uint32_t c) {
    const uint16_t* w = live_cutoff_steps[model & 1u];
    int32_t i = 0;
    while (i + 1 < (int32_t)LIVE_CUTOFF_STEPS && w[i + 1] <= c)
        i++;
    return i;
}

static int32_t frames(uint32_t rate) {
    return (int32_t)(32768u / rate);
}

#define RUNS(f) ((f) * 5 / 6)

static void arp_chord(const uint8_t* sound, uint8_t wave, prog* p) {
    static const int8_t CHORDS[3][6] = {{0, 4, 7, 12}, {12, 7, 4, 0}, {0, 4, 7, 12, 7, 4}};
    const uint8_t* a = sound + LAB_SOUND_ARP;
    uint32_t order = a[LIVE_ARP_ORDER] == LIVE_ARP_DOWN ? 1u : a[LIVE_ARP_ORDER] == LIVE_ARP_UP_DOWN ? 2u : 0u;
    song_pages_arp arp;
    song_pages_arp_default(&arp);
    memcpy(arp.off, CHORDS[order], 6u);
    arp.steps = (uint8_t)(order == 2u ? 6u : 4u);
    arp.speed = (uint8_t)clampi(live_arp_steps[a[LIVE_ARP_RATE] % LIVE_ARP_RATES], 1, SONG_PAGES_ARP_SPEED_MAX);
    arp.wave = wave;
    p->o->rows[GT2_WTBL] = (uint8_t)song_pages_arp_encode(&arp, p->first, p->o->left[GT2_WTBL],
                                                          p->o->right[GT2_WTBL]);
}

static uint32_t table_head(const uint8_t* sound) {
    return sound[LAB_SOUND_TABLE] & LAB_TABLE_ON ? sound[LAB_SOUND_TABLE] : 0u;
}

static uint32_t wave_left(uint32_t ctrl, uint32_t* notes) {
    if (ctrl >= WAVE_SILENT) {
        ctrl &= 0x7fu;
        *notes |= LAB_SONG_WAVE;
    }
    return ctrl & 0xf0u ? ctrl | 1u : WAVE_SILENT | ctrl;
}

static void table_program(const uint8_t* sound, prog* p, uint32_t* notes) {
    uint32_t steps = sound[LAB_SOUND_TABLE] & LAB_TABLE_COUNT_MASK;
    uint32_t wait = sound[LAB_SOUND_TABLE_RATE];
    for (uint32_t i = 0u; i < steps; i++) {
        const uint8_t* st = &sound[LAB_SOUND_TABLE_STEPS + 2u * i];
        row(p, wave_left(st[0], notes), st[1] == LAB_TABLE_NOTE_NONE ? 0u : st[1]);
        if (wait)
            row(p, wait - 1u, LAB_TABLE_NOTE_NONE);
    }
    uint32_t loop = sound[LAB_SOUND_TABLE_LOOP];
    row(p, JUMP, loop ? p->first + (loop - 1u) * (wait ? 2u : 1u) : 0u);
}

void lab_song_encode(const uint8_t sound[LAB_SOUND_BYTES], const char* name, uint32_t voice, uint32_t model,
                     const uint8_t first[GT2_TABLES], lab_song_instr* o) {
    memset(o, 0, sizeof *o);
    uint8_t* ins = o->instr;
    prog p = {o, GT2_WTBL, first[GT2_WTBL]};
    uint32_t notes = 0u;
    uint32_t ctrl = sound[LAB_SOUND_CONTROL];
    if (ctrl >= 0xe0u) {
        ctrl &= 0x7fu;
        notes |= LAB_SONG_WAVE;
    }
    uint8_t wave = (uint8_t)(ctrl | 1u);
    uint32_t head = table_head(sound);
    if (head && (sound[LAB_SOUND_ARP + LIVE_ARP_ON] || (head & LAB_TABLE_LAYER_MASK)))
        notes |= LAB_SONG_TABLE;
    if (sound[LAB_SOUND_ARP + LIVE_ARP_ON]) {
        arp_chord(sound, wave, &p);
        notes |= LAB_SONG_ARP;
    } else if (head && !(head & LAB_TABLE_LAYER_MASK)) {
        table_program(sound, &p, &notes);
        wave = o->left[GT2_WTBL][0] < WAVE_SILENT ? o->left[GT2_WTBL][0] : wave;
    } else {
        row(&p, wave < 0x10u ? wave | 0xe0u : wave, 0u);
        row(&p, JUMP, 0u);
    }
    ins[GT2_INS_WAVE] = (uint8_t)p.first;
    ins[GT2_INS_FIRSTWAVE] = wave;
    ins[GT2_INS_GATETIMER] = GATE_TIMER;
    ins[GT2_INS_AD] = sound[LAB_SOUND_AD];
    ins[GT2_INS_SR] = sound[LAB_SOUND_SR];
    if (!(ins[GT2_INS_AD] & 0xf0u)) {
        ins[GT2_INS_AD] |= 0x10u;
        notes |= LAB_SONG_ATTACK;
    }
    uint32_t rate = u16_at(sound, LAB_SOUND_PWM_RATE);
    if (ctrl & 0x40u) {
        p = (prog){o, GT2_PTBL, first[GT2_PTBL]};
        int32_t pw = (int32_t)u16_at(sound, LAB_SOUND_PULSE);
        int32_t depth = (int32_t)u16_at(sound, LAB_SOUND_PWM_DEPTH);
        int8_t link = (int8_t)sound[LAB_SOUND_PWM_LINK];
        depth += link * (pw > 2048 ? pw - 2048 : 2048 - pw) / 8;
        int32_t room = pw - LIVE_PULSE_FIRST, top = (int32_t)LIVE_PULSE_WIDTH_MAX + 1 - LIVE_PULSE_FIRST - pw;
        depth = clampi(depth, 0, clampi(room < top ? room : top, 0, LIVE_PWM_DEPTH_MAX));
        row(&p, 0x80u | (uint32_t)pw >> 8, (uint32_t)pw & 0xffu);
        if (depth && rate) {
            loop(&p, pw, pw - depth, pw + depth, RUNS(frames(rate)), (int32_t)LIVE_PULSE_WIDTH_MAX);
            notes |= LAB_SONG_PWM;
        }
        if (p.o->left[GT2_PTBL][o->rows[GT2_PTBL] - 1u] != JUMP)
            row(&p, JUMP, 0u);
        ins[GT2_INS_PULSE] = (uint8_t)p.first;
    }
    if (sound[LAB_SOUND_FILTER_VOICES]) {
        p = (prog){o, GT2_FTBL, first[GT2_FTBL]};
        int32_t c = (int32_t)u16_at(sound, LAB_SOUND_CUTOFF);
        int32_t at = place(model, (uint32_t)c);
        int32_t res = sound[LAB_SOUND_RESONANCE] + (int8_t)sound[LAB_SOUND_RESO_LINK] * (32 - at) / 8;
        row(&p, 0x80u | sound[LAB_SOUND_FILTER_MODE], (uint32_t)clampi(res, 0, 15) << 4 | 1u << (voice % 3u));
        row(&p, 0u, (uint32_t)c >> 3);
        int32_t d = sound[LAB_SOUND_FILTER_LFO];
        notes |= LAB_SONG_FILTER;
        if (d && rate) {
            const uint16_t* w = live_cutoff_steps[model & 1u];
            int32_t hi = clampi(c + w[clampi(at + d, 0, 64)] - w[at], 0, LIVE_CUTOFF_MAX);
            int32_t lo = clampi(c + w[clampi(at - d, 0, 64)] - w[at], 0, LIVE_CUTOFF_MAX);
            uint8_t n = o->rows[GT2_FTBL];
            loop(&p, c >> 3, lo >> 3, hi >> 3, frames(rate), 255);
            notes |= o->rows[GT2_FTBL] != n ? LAB_SONG_LFO : 0u;
        }
        if (p.o->left[GT2_FTBL][o->rows[GT2_FTBL] - 1u] != JUMP)
            row(&p, JUMP, 0u);
        ins[GT2_INS_FILTER] = (uint8_t)p.first;
    }
    uint32_t vr = sound[LAB_SOUND_VIBRATO_RATE], vd = sound[LAB_SOUND_VIBRATO_DEPTH];
    if (vr && vd) {
        p = (prog){o, GT2_STBL, first[GT2_STBL]};
        int32_t s = clampi(ratio(625, 3 * (int32_t)vr) - 2, 0, 127);
        uint32_t x = (uint32_t)(s + 2) * 64u * 1024u / vd, shift = 0u;
        while (shift < 15u && x >= 1448u << shift)
            shift++;
        row(&p, 0x80u | (uint32_t)s, shift);
        ins[GT2_INS_VIBPARAM] = (uint8_t)p.first;
        ins[GT2_INS_VIBDELAY] = (uint8_t)(1u + sound[LAB_SOUND_VIBRATO_DELAY] / 2u);
        notes |= LAB_SONG_VIB;
    }
    for (uint32_t i = 0u; i < GT2_INSTR_NAME && name && name[i]; i++)
        ins[GT2_INS_NAME + i] = (uint8_t)name[i];
    notes |= sound[LAB_SOUND_MONO_SYNC] ? LAB_SONG_SYNC : 0u;
    notes |= sound[LAB_SOUND_TUNE] ? LAB_SONG_TUNE : 0u;
    notes |= sound[LAB_SOUND_VELOCITY] | sound[LAB_SOUND_MOD] | sound[LAB_SOUND_PRESSURE] ? LAB_SONG_PLAY : 0u;
    for (uint32_t k = 0u; k < LIVE_SLOTS; k++)
        notes |= sound[LAB_SOUND_SLOTS + k * LIVE_SLOT_FIELDS] ? LAB_SONG_FX : 0u;
    o->notes = (uint16_t)notes;
}

uint32_t lab_song_tag(uint32_t instr) {
    static const char HEX[] = "0123456789ABCDEF";
    return SONG_TAG('L', 'B', HEX[instr >> 4 & 15u], HEX[instr & 15u]);
}

static const uint8_t PTR[GT2_TABLES] = {GT2_INS_WAVE, GT2_INS_PULSE, GT2_INS_FILTER, GT2_INS_VIBPARAM};

static uint32_t crc_rows(const uint8_t* ins, const uint8_t rows[GT2_TABLES],
                         const uint8_t* (*get)(const void*, uint32_t, uint32_t, uint32_t), const void* ctx) {
    uint32_t crc = song_crc32(0u, ins, GT2_INSTR_BYTES);
    for (uint32_t t = 0u; t < GT2_TABLES; t++) {
        for (uint32_t i = 0u; ins[PTR[t]] && i < rows[t] && ins[PTR[t]] + i <= GT2_TABLE_ROWS; i++) {
            crc = song_crc32(crc, get(ctx, t, i, 0u), 1u);
            crc = song_crc32(crc, get(ctx, t, i, 1u), 1u);
        }
    }
    return crc;
}

typedef struct {
    const gt2_song* s;
    uint32_t base[GT2_TABLES];
} song_rows;

static const uint8_t* song_byte(const void* ctx, uint32_t t, uint32_t i, uint32_t side) {
    const song_rows* r = ctx;
    const uint8_t* table = side ? r->s->rtable[t] : r->s->ltable[t];
    return table + r->base[t] + i - 1u;
}

static const uint8_t* instr_byte(const void* ctx, uint32_t t, uint32_t i, uint32_t side) {
    const lab_song_instr* in = ctx;
    return side ? &in->right[t][i] : &in->left[t][i];
}

uint32_t lab_song_crc(const gt2_song* s, uint32_t instr, const uint8_t rows[GT2_TABLES]) {
    const uint8_t* ins = s->instr[instr - 1u];
    song_rows r = {s, {ins[PTR[0]], ins[PTR[1]], ins[PTR[2]], ins[PTR[3]]}};
    return crc_rows(ins, rows, song_byte, &r);
}

uint32_t lab_song_crc_of(const lab_song_instr* in) {
    return crc_rows(in->instr, in->rows, instr_byte, in);
}

static uint32_t rd32(const uint8_t* p) {
    return (uint32_t)p[0] | (uint32_t)p[1] << 8 | (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24;
}

int lab_song_kept(const gt2_song* s, uint32_t instr, uint8_t rows[GT2_TABLES],
                  uint8_t sound[LAB_SOUND_BYTES]) {
    uint32_t len = 0u;
    const uint8_t* d = song_ext_find(s, lab_song_tag(instr), &len);
    if (!d || len < KEPT_HEAD + LAB_SOUND_BYTES_1_0 || d[0] != KEPT_VERSION ||
        lab_song_crc(s, instr, d + 1) != rd32(d + 1u + GT2_TABLES))
        return 0;
    uint8_t snd[LAB_SOUND_BYTES] = {0};
    uint32_t n = len - KEPT_HEAD < LAB_SOUND_BYTES ? len - KEPT_HEAD : LAB_SOUND_BYTES;
    memcpy(snd, d + KEPT_HEAD, n);
    if (!lab_sound_valid(snd))
        return 0;
    memcpy(rows, d + 1, GT2_TABLES);
    memcpy(sound, snd, LAB_SOUND_BYTES);
    return 1;
}

int lab_song_keep(gt2_song* s, uint32_t instr, const lab_song_instr* in,
                  const uint8_t sound[LAB_SOUND_BYTES]) {
    uint32_t len = 0u, kept = 0u;
    uint8_t rows[GT2_TABLES], snd[LAB_SOUND_BYTES];
    if (!song_ext_find(s, lab_song_tag(instr), &len)) {
        for (uint32_t i = 1u; i <= GT2_MAX_INSTR; i++)
            kept += song_ext_find(s, lab_song_tag(i), &len) != NULL;
        for (uint32_t i = 1u; kept >= LAB_SONG_KEPT_MAX && i <= GT2_MAX_INSTR; i++) {
            if (song_ext_find(s, lab_song_tag(i), &len) && !lab_song_kept(s, i, rows, snd) &&
                song_ext_remove(s, lab_song_tag(i)) == 1)
                kept--;
        }
        if (kept >= LAB_SONG_KEPT_MAX)
            return -1;
    }
    uint8_t d[KEPT_HEAD + LAB_SOUND_BYTES];
    d[0] = KEPT_VERSION;
    memcpy(d + 1, in->rows, GT2_TABLES);
    uint32_t crc = lab_song_crc_of(in);
    for (uint32_t i = 0u; i < 4u; i++)
        d[1u + GT2_TABLES + i] = (uint8_t)(crc >> (8u * i));
    memcpy(d + KEPT_HEAD, sound, LAB_SOUND_BYTES);
    return song_ext_set(s, lab_song_tag(instr), d, KEPT_HEAD + lab_sound_used_bytes(sound)) ? -1 : 0;
}

typedef struct {
    const uint8_t* ins;
    const uint8_t* left[GT2_TABLES];
    const uint8_t* right[GT2_TABLES];
    uint32_t rows[GT2_TABLES];
} source;

typedef struct {
    int32_t set, lo, hi, loop;
    uint32_t moves, sets, swings;
} run;

#define RUN_FRAMES 1200u
#define RUN_ROWS 24u

typedef struct {
    int32_t dir;
    uint32_t from, longest;
} turns;

static void turn(run* r, turns* w, int32_t step, uint32_t frame) {
    int32_t dir = step > 0 ? 1 : step < 0 ? -1 : 0;
    if (!dir || dir == w->dir)
        return;
    if (w->dir) {
        r->swings++;
        w->longest = frame - w->from > w->longest ? frame - w->from : w->longest;
    }
    w->dir = dir;
    w->from = frame;
}

static void swing(run* r, const turns* w, uint32_t frame) {
    if (r->loop || !r->swings)
        return;
    uint32_t last = frame - w->from;
    r->loop = 2 * (int32_t)(last > w->longest ? last : w->longest);
    r->set = (r->lo + r->hi) / 2;
}

static void play(const source* s, uint32_t t, uint32_t ptr, run* r) {
    uint16_t seen[RUN_ROWS] = {0};
    uint32_t at = ptr, frame = 0u;
    int32_t v = 0;
    turns w = {0, 0u, 0u};
    memset(r, 0, sizeof *r);
    r->lo = 0x7fffffff;
    r->hi = -1;
    while (at && at <= s->rows[t] && frame < RUN_FRAMES) {
        uint8_t l = s->left[t][at - 1u], rt = s->right[t][at - 1u];
        if (at >= ptr && at - ptr < RUN_ROWS && !seen[at - ptr])
            seen[at - ptr] = (uint16_t)(frame + 1u);
        if (l == JUMP) {
            if (rt >= ptr && rt - ptr < RUN_ROWS && seen[rt - ptr] && rt <= at) {
                r->loop = (int32_t)(frame - (seen[rt - ptr] - 1u));
                return;
            }
            at = rt;
            continue;
        }
        if (t == GT2_PTBL && (l & 0x80u)) {
            v = (int32_t)((l & 0x0fu) << 8 | rt);
            r->set = r->sets++ ? r->set : v;
            frame++;
        } else if (t == GT2_FTBL && (l & 0x80u || !l)) {
            if (l) {
                if (at < s->rows[t] && !s->left[t][at]) {
                    at++;
                    rt = s->right[t][at - 1u];
                } else {
                    at++;
                    continue;
                }
            }
            v = rt;
            r->set = r->sets++ ? r->set : v;
            frame++;
        } else {
            turn(r, &w, (int8_t)rt, frame);
            for (uint32_t k = 0u; k < l; k++, frame++) {
                v = t == GT2_PTBL ? (v + (int8_t)rt) & 0xfff : (v + rt) & 0xff;
                r->lo = v < r->lo ? v : r->lo;
                r->hi = v > r->hi ? v : r->hi;
            }
            r->moves = 1u;
        }
        at++;
    }
    swing(r, &w, frame);
}

void lab_song_name(const gt2_song* s, uint32_t instr, char out[LAB_SOUND_NAME + 1u]) {
    static const char HEX[] = "0123456789ABCDEF";
    const uint8_t* name = s->instr[instr - 1u] + GT2_INS_NAME;
    uint32_t n = 0u;
    for (; n < LAB_SOUND_NAME && name[n]; n++)
        out[n] = name[n] >= ' ' && name[n] <= '~' ? (char)name[n] : ' ';
    while (n && out[n - 1u] == ' ')
        n--;
    if (!n) {
        out[n++] = 'I';
        out[n++] = HEX[instr >> 4 & 15u];
        out[n++] = HEX[instr & 15u];
    }
    out[n] = 0;
}

static uint32_t step_frames(uint32_t steps, uint32_t frames, uint32_t* rate, uint32_t* notes) {
    if (steps == 1u)
        *rate = frames;
    else if (frames != *rate)
        *notes |= LAB_SONG_WAVE;
    return 0u;
}

static int table_fit(const uint8_t* l, const uint8_t* r, uint32_t first, uint32_t n, uint32_t ctrl,
                     uint8_t sound[LAB_SOUND_BYTES], uint32_t* notes) {
    uint8_t start[LAB_TABLE_STEPS_MAX];
    uint8_t* t = &sound[LAB_SOUND_TABLE];
    uint32_t steps = 0u, frames = 0u, rate = 1u, note = 0u, i = 0u, found = *notes;
    for (; i < n && l[i] != JUMP; i++) {
        uint32_t a = l[i];
        if (a >= 0xf0u || r[i] > LAB_TABLE_NOTE_LAST || (a && a <= WAVE_DELAY_MAX && !steps))
            return 0;
        if ((a && a <= WAVE_DELAY_MAX) || (!a && r[i] == LAB_TABLE_NOTE_NONE && steps)) {
            frames += a + 1u;
            continue;
        }
        if (steps == LAB_TABLE_STEPS_MAX) {
            found |= LAB_SONG_WAVE;
            break;
        }
        frames = steps ? step_frames(steps, frames, &rate, &found) : 0u;
        ctrl = !a ? ctrl : a >= WAVE_SILENT ? a & 0x0fu : a & 0xfeu;
        note = r[i] == LAB_TABLE_NOTE_NONE ? note : r[i];
        start[steps] = (uint8_t)i;
        t[3u + 2u * steps] = (uint8_t)(ctrl & 0xfeu);
        t[4u + 2u * steps++] = (uint8_t)note;
        frames++;
    }
    if (!steps)
        return 0;
    (void)step_frames(steps, frames, &rate, &found);
    uint32_t loop = 0u;
    if (i < n && l[i] == JUMP && r[i]) {
        for (uint32_t k = 0u; k < steps; k++)
            loop = r[i] == first + start[k] ? k + 1u : loop;
        found |= loop ? 0u : LAB_SONG_WAVE;
    }
    if (steps == 1u && !note && !loop) {
        memset(t, 0, LAB_SOUND_TABLE_BYTES);
        return 0;
    }
    if (rate > LAB_TABLE_RATE_MAX) {
        rate = LAB_TABLE_RATE_MAX;
        found |= LAB_SONG_WAVE;
    }
    t[0] = (uint8_t)(LAB_TABLE_ON | steps);
    t[1] = (uint8_t)loop;
    t[2] = (uint8_t)(rate - 1u);
    *notes = found;
    return 1;
}

static uint32_t fit(const source* s, uint32_t model, uint8_t sound[LAB_SOUND_BYTES]) {
    const uint8_t* ins = s->ins;
    uint32_t notes = 0u;
    sound[LAB_SOUND_AD] = ins[GT2_INS_AD];
    sound[LAB_SOUND_SR] = ins[GT2_INS_SR];
    notes |= ins[GT2_INS_GATETIMER] != GATE_TIMER ? LAB_SONG_GATE : 0u;
    sound[LAB_SOUND_MONO_SYNC] = 0u;
    sound[LAB_SOUND_TUNE] = 0u;
    sound[LAB_SOUND_RESO_LINK] = sound[LAB_SOUND_PWM_LINK] = 0u;
    for (uint32_t k = 0u; k < LIVE_SLOTS; k++)
        sound[LAB_SOUND_SLOTS + k * LIVE_SLOT_FIELDS] = 0u;
    uint32_t w = ins[GT2_INS_WAVE];
    uint32_t ctrl = ins[GT2_INS_FIRSTWAVE];
    memset(&sound[LAB_SOUND_TABLE], 0, LAB_SOUND_TABLE_BYTES);
    sound[LAB_SOUND_ARP + LIVE_ARP_ON] = 0u;
    if (w && w <= s->rows[GT2_WTBL]) {
        const uint8_t* l = s->left[GT2_WTBL] + w - 1u;
        const uint8_t* r = s->right[GT2_WTBL] + w - 1u;
        song_pages_arp a;
        uint32_t used = 0u;
        if (song_pages_arp_decode(l, r, w, s->rows[GT2_WTBL] + 1u - w, &a, &used) && a.steps > 1u) {
            uint32_t k = 0u;
            while (k + 1u < LIVE_ARP_RATE_CLOCK && live_arp_steps[k] < a.speed)
                k++;
            sound[LAB_SOUND_ARP + LIVE_ARP_ON] = 1u;
            sound[LAB_SOUND_ARP + LIVE_ARP_RATE] = (uint8_t)k;
            ctrl = a.wave;
            notes |= LAB_SONG_ARP;
        } else if (table_fit(l, r, w, s->rows[GT2_WTBL] + 1u - w, ctrl, sound, &notes)) {
            ctrl = sound[LAB_SOUND_TABLE_STEPS];
        } else {
            ctrl = !l[0] ? ctrl : l[0] >= 0xe0u && l[0] < 0xf0u ? l[0] & 0x0fu : l[0];
            if ((l[0] && l[0] < 0x10u) || l[0] >= 0xf0u || (r[0] && r[0] != 0x80u) ||
                (w < s->rows[GT2_WTBL] && l[1] != JUMP))
                notes |= LAB_SONG_DRUM;
        }
    }
    if ((ctrl & 0xf0u) && ctrl < 0xf0u)
        sound[LAB_SOUND_CONTROL] = (uint8_t)(ctrl & 0xf6u);
    run pr, fr;
    uint32_t p = ins[GT2_INS_PULSE], rate = 0u, depth = 0u;
    if (p) {
        play(s, GT2_PTBL, p, &pr);
        if (pr.sets)
            put16(sound, LAB_SOUND_PULSE, (uint32_t)pr.set);
        if (pr.loop && pr.moves) {
            depth = (uint32_t)(pr.hi - pr.lo) / 2u;
            rate = (uint32_t)clampi(ratio(163840, 6 * pr.loop), 1, LIVE_PWM_STEP_MAX);
        } else if (pr.moves) {
            notes |= LAB_SONG_SWEEP;
        }
    }
    put16(sound, LAB_SOUND_PWM_DEPTH, depth > LIVE_PWM_DEPTH_MAX ? LIVE_PWM_DEPTH_MAX : depth);
    uint32_t f = ins[GT2_INS_FILTER];
    sound[LAB_SOUND_FILTER_VOICES] = 0u;
    sound[LAB_SOUND_FILTER_LFO] = 0u;
    if (f && f <= s->rows[GT2_FTBL]) {
        uint8_t l = s->left[GT2_FTBL][f - 1u], r = s->right[GT2_FTBL][f - 1u];
        if ((l & 0x80u) && l != JUMP) {
            sound[LAB_SOUND_FILTER_MODE] = l & 0x70u;
            sound[LAB_SOUND_RESONANCE] = r >> 4;
            sound[LAB_SOUND_FILTER_VOICES] = r & 7u ? 7u : 0u;
        }
        play(s, GT2_FTBL, f, &fr);
        if (fr.sets)
            put16(sound, LAB_SOUND_CUTOFF, (uint32_t)fr.set << 3);
        if (fr.loop && fr.moves) {
            int32_t d = (place(model, (uint32_t)fr.hi << 3) - place(model, (uint32_t)fr.lo << 3) + 1) / 2;
            sound[LAB_SOUND_FILTER_LFO] = (uint8_t)clampi(d, 1, LIVE_FILTER_LFO_MAX);
            uint32_t frate = (uint32_t)clampi(ratio(32768, fr.loop), 1, LIVE_PWM_STEP_MAX);
            if (rate && (rate > frate ? rate - frate : frate - rate) * 8u > rate)
                notes |= LAB_SONG_LFO;
            rate = rate ? rate : frate;
        } else if (fr.moves) {
            notes |= LAB_SONG_SWEEP;
        }
    }
    put16(sound, LAB_SOUND_PWM_RATE, rate ? rate : u16_at(sound, LAB_SOUND_PWM_RATE));
    uint32_t v = ins[GT2_INS_VIBDELAY] ? ins[GT2_INS_VIBPARAM] : 0u;
    sound[LAB_SOUND_VIBRATO_DEPTH] = 0u;
    if (v && v <= s->rows[GT2_STBL]) {
        uint8_t l = s->left[GT2_STBL][v - 1u], r = s->right[GT2_STBL][v - 1u];
        int32_t sp = l & 0x7f;
        int32_t d = l & 0x80u ? (r < 16u ? ((sp + 2) * 64) >> r : 0) : (sp + 2) * r * 64 / 265;
        notes |= l & 0x80u ? 0u : LAB_SONG_VIB;
        sound[LAB_SOUND_VIBRATO_RATE] = (uint8_t)clampi(ratio(1250, 3 * (2 * sp + 4)), 1, LIVE_EXPRESSION_MAX);
        sound[LAB_SOUND_VIBRATO_DEPTH] = (uint8_t)clampi(d, 1, LIVE_EXPRESSION_MAX);
        sound[LAB_SOUND_VIBRATO_DELAY] = (uint8_t)clampi((ins[GT2_INS_VIBDELAY] - 1) * 2, 0, LIVE_EXPRESSION_MAX);
    }
    return notes;
}

uint32_t lab_song_pull(const gt2_song* s, uint32_t instr, uint32_t model,
                       uint8_t sound[LAB_SOUND_BYTES]) {
    uint8_t rows[GT2_TABLES];
    if (lab_song_kept(s, instr, rows, sound))
        return LAB_SONG_EXACT;
    source src = {s->instr[instr - 1u], {0}, {0}, {0}};
    for (uint32_t t = 0u; t < GT2_TABLES; t++) {
        src.left[t] = s->ltable[t];
        src.right[t] = s->rtable[t];
        src.rows[t] = GT2_TABLE_ROWS;
    }
    return fit(&src, model, sound);
}

#define GTI_HEAD 4u

int lab_song_pull_gti(const uint8_t* gti, uint32_t len, uint32_t model,
                      uint8_t sound[LAB_SOUND_BYTES], uint32_t* notes) {
    uint32_t at = GTI_HEAD + GT2_INSTR_BYTES;
    if (len < at || memcmp(gti, "GTI5", GTI_HEAD))
        return 0;
    source src = {gti + GTI_HEAD, {0}, {0}, {0}};
    for (uint32_t t = 0u; t < GT2_TABLES; t++) {
        uint32_t n = at < len ? gti[at++] : len;
        if (at + 2u * n > len)
            return 0;
        src.left[t] = gti + at;
        src.right[t] = gti + at + n;
        src.rows[t] = n;
        at += 2u * n;
    }
    *notes = fit(&src, model, sound);
    return 1;
}

void lab_song_words(uint32_t notes, int dropped, char* out, uint32_t max) {
    static const char* const WORDS[] = {"ATTACK", "PWM",  "FILTER", "LFO",  "VIB", "ARP", "WAVE",
                                        "DRUM",   "SWEEP", "GATE",  "SYNC", "TUNE", "PLAY", "FX",  "TABLE"};
    uint32_t n = 0u;
    for (uint32_t b = dropped ? 10u : 0u; b < (dropped ? 15u : 10u); b++) {
        const char* w = WORDS[b];
        uint32_t k = 0u;
        while (w[k])
            k++;
        if (!(notes >> b & 1u) || n + k + (n ? 1u : 0u) >= max)
            continue;
        if (n)
            out[n++] = ' ';
        memcpy(out + n, w, k);
        n += k;
    }
    out[n] = 0;
}

uint32_t lab_song_free(const gt2_song* s) {
    return lab_song_free_after(s, 0u);
}

uint32_t lab_song_free_after(const gt2_song* s, uint32_t instr) {
    for (uint32_t i = instr; i < GT2_MAX_INSTR; i++) {
        uint32_t any = 0u;
        for (uint32_t k = 0u; k < GT2_INSTR_BYTES; k++)
            any |= s->instr[i][k];
        if (!any)
            return i + 1u;
    }
    return 0u;
}

uint32_t lab_song_table_end(const gt2_song* s, uint32_t t) {
    uint32_t n = GT2_TABLE_ROWS;
    while (n && !(s->ltable[t][n - 1u] | s->rtable[t][n - 1u]))
        n--;
    return n;
}

int lab_song_shared(const gt2_song* s, uint32_t instr, uint32_t t, uint32_t first, uint32_t n) {
    for (uint32_t i = 1u; i <= GT2_MAX_INSTR; i++) {
        uint32_t at = s->instr[i - 1u][PTR[t]];
        if (i != instr && at >= first && at < first + n)
            return 1;
    }
    return 0;
}
