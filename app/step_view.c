// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "step_view.h"

#include <stddef.h>
#include <string.h>

#include "font.h"
#include "live_view.h"
#include "song_gen.h"
#include "song_ratchet.h"
#include "lab_song.h"
#include "song_pages.h"
#include "song_tempo.h"
#include "step_clip.h"
#include "song/gt2_song.h"
#include "song/song_ext.h"

#define HEAD_AT 0u
#define HEAD_N 12u
#define LANES_AT (HEAD_AT + HEAD_N)
#define LANES_N 24u
#define LOWER_AT (LANES_AT + LANES_N)
#define LOWER_N (15u + SONG_GEN_LOOK)
_Static_assert(LOWER_AT + LOWER_N <= STEP_VIEW_LOOK, "the looks fit");
#define HEAD_ROWS 0x0000001Fu
#define LANES_ROWS 0x0001FFE0u
#define LOWER_ROWS 0x3FFE0000u

static const uint16_t LOCK_STEP[SONG_LOCK_PARAMS] = {32, 1, 1, 1, 64, 2, 2, 2, 2, 5, 1, 1};
static const uint16_t LOCK_START[SONG_LOCK_PARAMS] = {1024, 8, 0, 0, 2048, 64, 64, 64, 64, 100, 0, 0};
static const uint8_t WAVES[STEP_VIEW_WAVES] = {0u, 0x11u, 0x21u, 0x41u, 0x81u};
static const char* const WAVE_NAMES[STEP_VIEW_WAVES] = {"OFF", "TRI", "SAW", "PULSE", "NOISE"};
static const char* const WAVE_SHORT[STEP_VIEW_WAVES] = {"OFF", "TRI", "SAW", "PUL", "NOI"};
static const char* const KNOB_NAMES[4] = {"CUTOFF", "RESONANCE", "PULSE WIDTH", "WAVEFORM"};
static const char* const KNOB_SHORT[4] = {"CUTOFF", "RESO", "PULSE", "WAVE"};
static const char* const CHAR_NAMES[4] = {"AGE", "DAC", "THUMP", "BLEED"};
static const char HEX[] = "0123456789ABCDEF";
static const char* const GROOVE_NAMES[4] = {"SWING", "HITS", "ROTATE", "RATCHET"};
static const char* const RATCHETS[SONG_RATCHET_MAX + 1u] = {"---", "OFF", "x2", "x3", "x4"};
#define GROOVE_SWING 0u
#define GROOVE_RATCHET 3u
#define PAGES_SHOWN 8u

void step_view_init(step_view* st, song_view* sv) {
    memset(st, 0, sizeof *st);
    st->sv = sv;
    st->held = STEP_VIEW_NONE;
    st->preview_pattern = STEP_VIEW_NONE;
    for (uint32_t v = 0; v < SONG_T_VOICES; v++) {
        st->instr[v] = 1u;
    }
    song_gen_init(&sv->gen, &st->gate);
}

typedef struct {
    uint8_t pattern;
    uint8_t rows;
    uint8_t play;
    uint8_t silent;
} lane;

static lane lane_of(const song_view* sv, uint32_t v) {
    lane ln = {0xffu, 0u, 0xffu, (uint8_t)(song_view_mute_mask(sv) >> v & 1u)};
    const gt2_song* s = sv->song;
    if (!s) {
        return ln;
    }
    uint32_t entry = sv->order_pos, sub = sv->subtune;
    if (song_view_playing(sv) && sv->st.row[v] != SONG_T_NOWHERE) {
        entry = sv->st.order_pos[v];
        sub = sv->st.subtune;
        ln.play = sv->st.row[v];
    }
    const uint8_t* o = gt2_order_data(s, sub, v);
    uint32_t n = gt2_order_entries(s, sub, v);
    for (uint32_t i = entry; o && i < n; i++) {
        if (o[i] < GT2_REPEAT) {
            ln.pattern = o[i];
            ln.rows = (uint8_t)(gt2_pattern_rows(s, o[i]) - 1u);
            break;
        }
    }
    return ln;
}

static uint32_t pages_of(uint32_t rows) {
    return rows ? (rows + STEP_VIEW_STEPS - 1u) / STEP_VIEW_STEPS : 1u;
}

static uint32_t page_of(const step_view* st, const lane lanes[SONG_T_VOICES]) {
    const lane* ln = &lanes[st->sv->voice];
    uint32_t page = ln->play != 0xffu ? ln->play / STEP_VIEW_STEPS : st->page;
    uint32_t pages = pages_of(ln->rows);
    return page >= pages ? pages - 1u : page;
}

static uint32_t pick_of(const step_view* st, const lane* ln) {
    return ln->rows && st->pick >= ln->rows ? ln->rows - 1u : st->pick;
}

static uint32_t shown_page(const step_view* st, const lane lanes[SONG_T_VOICES]) {
    return st->groove ? pick_of(st, &lanes[st->sv->voice]) / STEP_VIEW_STEPS : page_of(st, lanes);
}

static uint32_t marked(const step_view* st, const lane lanes[SONG_T_VOICES]) {
    return st->groove ? pick_of(st, &lanes[st->sv->voice]) % STEP_VIEW_STEPS : st->held;
}

static void lanes_of(const song_view* sv, lane lanes[SONG_T_VOICES]) {
    for (uint32_t v = 0; v < SONG_T_VOICES; v++) {
        lanes[v] = lane_of(sv, v);
    }
}

static int is_note(uint32_t n) {
    return n >= GT2_FIRSTNOTE && n <= GT2_LASTNOTE;
}

static const uint8_t* cell_in(const uint8_t* d, uint32_t row) {
    static const uint8_t REST[4] = {GT2_REST, 0, 0, 0};
    return d ? d + row * GT2_ROW_BYTES : REST;
}

static const uint8_t* cell_of(const gt2_song* s, const lane* ln, uint32_t row) {
    return cell_in(gt2_pattern_data(s, ln->pattern), row);
}

static const uint8_t* lock_records(const gt2_song* s, uint32_t* n) {
    uint32_t len = 0u;
    const uint8_t* d = song_ext_find(s, SONG_TAG_LOCK, &len);
    *n = 0u;
    if (!d || len < 3u || d[0] != 1u) {
        return NULL;
    }
    uint32_t count = (uint32_t)d[1] | (uint32_t)d[2] << 8;
    if (3u + count * SONG_LOCK_BYTES > len) {
        return NULL;
    }
    *n = count;
    return d + 3;
}

static uint32_t lock_at(const uint8_t* recs, uint32_t i) {
    return (uint32_t)recs[i * SONG_LOCK_BYTES] << 8 | recs[i * SONG_LOCK_BYTES + 1u];
}

static uint32_t lock_first(const uint8_t* recs, uint32_t n, uint32_t pattern, uint32_t row) {
    uint32_t lo = 0u, hi = n, key = pattern << 8 | row;
    while (lo < hi) {
        uint32_t mid = (lo + hi) / 2u;
        if (lock_at(recs, mid) < key) {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    return lo;
}

static void put32(uint8_t* out, uint32_t v) {
    out[0] = (uint8_t)v;
    out[1] = (uint8_t)(v >> 8);
    out[2] = (uint8_t)(v >> 16);
    out[3] = (uint8_t)(v >> 24);
}

static void look(const step_view* st, uint8_t out[STEP_VIEW_LOOK]) {
    const song_view* sv = st->sv;
    lane lanes[SONG_T_VOICES];
    lanes_of(sv, lanes);
    memset(out, 0, STEP_VIEW_LOOK);
    uint32_t v = sv->voice, page = shown_page(st, lanes), mark = marked(st, lanes);
    uint32_t bpm = song_view_shown_bpm(sv);
    uint8_t* h = out + HEAD_AT;
    h[0] = (uint8_t)song_view_playing(sv);
    h[1] = (uint8_t)bpm;
    h[2] = (uint8_t)(bpm >> 8);
    h[3] = (uint8_t)(sv->rec | (sv->io && song_io_saving(sv->io) ? 2u : 0u) | sv->swing << 2);
    h[4] = (uint8_t)v;
    h[5] = (uint8_t)(sv->mute | sv->solo << 3);
    h[6] = lanes[v].pattern;
    h[7] = sv->l->theme;
    h[8] = (uint8_t)(page | (uint32_t)st->groove << 7);
    h[9] = (uint8_t)pages_of(lanes[v].rows);
    h[10] = lanes[v].rows;
    h[11] = (uint8_t)song_view_queued(sv);
    uint8_t* a = out + LANES_AT;
    put32(a, sv->song_edits);
    a[4] = sv->editor ? (uint8_t)sv->editor->revision : 0u;
    a[5] = st->rev;
    a[6] = (uint8_t)page;
    a[7] = (uint8_t)v;
    for (uint32_t k = 0; k < SONG_T_VOICES; k++) {
        a[8 + k] = lanes[k].pattern;
        a[11 + k] = lanes[k].play != 0xffu && lanes[k].play / STEP_VIEW_STEPS == page
                        ? (uint8_t)(lanes[k].play % STEP_VIEW_STEPS) : 0xffu;
        a[14] = (uint8_t)(a[14] | lanes[k].silent << k);
        a[16 + k] = sv->gen.root[k];
        a[19 + k] = st->instr[k];
    }
    a[15] = (uint8_t)mark;
    a[22] = st->gate;
    a[23] = sv->l->theme;
    uint8_t* l = out + LOWER_AT;
    put32(l, sv->song_edits);
    l[4] = a[4];
    l[5] = st->rev;
    l[6] = (uint8_t)page;
    l[7] = (uint8_t)v;
    l[8] = lanes[v].pattern;
    l[9] = (uint8_t)mark;
    l[10] = sv->l->theme;
    l[11] = (uint8_t)(st->groove | sv->swing << 1);
    l[12] = sv->gen.euclid_hits[v];
    l[13] = sv->gen.euclid_rotate[v];
    l[14] = sv->glo;
    (void)song_gen_look(sv, l + 15);
}

typedef song_view_canvas canvas;

static void big(canvas* c, uint32_t col, uint32_t row, const char* s, uint8_t a) {
    (void)grid_canvas_text_big(c, col, row, 2, s, a);
}

static void blank(canvas* c, uint32_t row, uint32_t rows, uint8_t a) {
    for (uint32_t r = row; r < row + rows; r++) {
        memset(c->ch[r], ' ', GRID_COLS);
        memset(c->attr[r], a, GRID_COLS);
    }
}

static void put(canvas* c, uint32_t col, uint32_t row, uint8_t ch, uint8_t a) {
    c->ch[row][col] = ch;
    c->attr[row][col] = a;
}

static uint32_t step_col(uint32_t i) {
    return STEP_VIEW_STEP_COL + i + i / 4u;
}

static void build_head(step_view* st, const lane lanes[SONG_T_VOICES], uint32_t page) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const theme* th = theme_get(sv->l->theme);
    const uint8_t base = THEME_ATTR(th, value);
    uint32_t v = sv->voice;
    blank(c, 0, 5u, base);
    char vn[3] = {'V', (char)('1' + v), 0};
    big(c, 0, 0, vn, GRID_ATTR(lanes[v].silent ? th->dim : th->voice[v], th->bg));
    char title[SONG_VIEW_TITLE];
    uint8_t ta = song_view_title(sv, lanes[v].pattern, title) ? THEME_ATTR(th, hot) : base;
    big(c, 5, 0, sv->io && song_io_saving(sv->io) ? "SAVING" : title, ta);
    if (sv->solo >> v & 1u) {
        grid_canvas_text(c, 18, 0, "SOL", base);
    } else if (sv->mute >> v & 1u) {
        grid_canvas_text(c, 18, 0, "MUT", THEME_ATTR(th, alert));
    }
    put(c, 22, 0, song_view_playing(sv) ? FONT_PLAY : FONT_SQUARE, base);
    song_view_tempo(sv, c);
    if (sv->rec) {
        grid_canvas_text(c, 22, 1, "REC", THEME_ATTR(th, alert));
    }
    grid_canvas_text(c, 0, STEP_VIEW_PAGE_ROW, "PAGE", THEME_ATTR(th, hint));
    uint32_t pages = pages_of(lanes[v].rows);
    pages = pages < PAGES_SHOWN ? pages : PAGES_SHOWN;
    for (uint32_t p = 0; p <= pages; p++) {
        int on = p == pages ? st->groove : !st->groove && p == page;
        put(c, 5u + 2u * p, STEP_VIEW_PAGE_ROW, p == pages ? (uint8_t)'G' : (uint8_t)('1' + p),
            on ? GRID_ATTR(th->bg, th->hot) : THEME_ATTR(th, label));
    }
    char len[5];
    uint32_t n = screen_decimal(len, lanes[v].rows), at = 7u + 2u * pages;
    at = at > 21u ? at : 21u;
    grid_canvas_text(c, at, STEP_VIEW_PAGE_ROW, len, THEME_ATTR(th, value));
    if (at + n + 6u <= GRID_COLS) {
        grid_canvas_text(c, at + n, STEP_VIEW_PAGE_ROW, " STEPS", THEME_ATTR(th, hint));
    }
    for (uint32_t g = 0; g < 4u; g++) {
        screen_decimal(len, page * STEP_VIEW_STEPS + g * 4u + 1u);
        big(c, step_col(g * 4u), STEP_VIEW_RULER_ROW, len, THEME_ATTR(th, label));
    }
    sv->dirty |= HEAD_ROWS;
}

static uint32_t ratchet_of(const gt2_song* s, uint8_t ratchets[GT2_MAX_INSTR + 1u], uint32_t instr) {
    if (!ratchets[instr]) {
        ratchets[instr] = (uint8_t)song_ratchet_count(s, instr);
    }
    return ratchets[instr];
}

static void build_lane(step_view* st, const lane lanes[SONG_T_VOICES], uint32_t l, uint32_t page,
                       uint32_t mark, uint8_t ratchets[GT2_MAX_INSTR + 1u]) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const gt2_song* s = sv->song;
    const theme* th = theme_get(sv->l->theme);
    uint32_t r = STEP_VIEW_LANES_ROW + STEP_VIEW_LANE_ROWS * l;
    blank(c, r, STEP_VIEW_LANE_ROWS, THEME_ATTR(th, value));
    const lane* ln = &lanes[l];
    int selected = l == sv->voice;
    char vn[3] = {'V', (char)('1' + l), 0};
    big(c, 0, r, vn, GRID_ATTR(ln->silent ? th->dim : th->voice[l], th->bg));
    if (selected) {
        put(c, 4, r, FONT_ARROW_RIGHT, THEME_ATTR(th, hot));
    }
    const uint8_t* d = s && ln->pattern != 0xffu ? gt2_pattern_data(s, ln->pattern) : NULL;
    uint32_t nlocks = 0u, next = 0u;
    const uint8_t* recs = s ? lock_records(s, &nlocks) : NULL;
    if (recs) {
        next = lock_first(recs, nlocks, ln->pattern, page * STEP_VIEW_STEPS);
    }
    for (uint32_t i = 0; s && ln->pattern != 0xffu && i < STEP_VIEW_STEPS; i++) {
        uint32_t row = page * STEP_VIEW_STEPS + i;
        if (row >= ln->rows) {
            break;
        }
        const uint8_t* cell = cell_in(d, row);
        int note = is_note(cell[0]);
        uint32_t col = step_col(i);
        int held = selected && mark == i;
        int playing = ln->play == row;
        uint8_t pip = note ? FONT_BALL : FONT_PIP;
        uint8_t color = playing ? th->value : note ? th->voice[l] : th->dim;
        if (held) {
            put(c, col, r, pip, GRID_ATTR(th->bg, th->hot));
            put(c, col, r + 1u, ' ', GRID_ATTR(th->bg, th->hot));
        } else {
            put(c, col, r, pip, GRID_ATTR(color, th->bg));
        }
        uint32_t locks = 0u;
        if (recs) {
            while (next < nlocks && lock_at(recs, next) < (ln->pattern << 8 | row)) {
                next++;
            }
            locks = next < nlocks && lock_at(recs, next) == (ln->pattern << 8 | row);
        }
        uint32_t ratchet = note && cell[1] ? ratchet_of(s, ratchets, cell[1]) : SONG_RATCHET_OFF;
        if (!held && ratchet > SONG_RATCHET_OFF) {
            put(c, col, r + 1u, (uint8_t)(FONT_TICK2 + ratchet - 2u), GRID_ATTR(th->hot, th->bg));
        } else if (!held && (locks || cell[2] == 7u)) {
            put(c, col, r + 1u, locks ? FONT_V4 : FONT_V2,
                GRID_ATTR(locks ? th->hot : th->knob[1], th->bg));
        }
    }
    char text[24];
    uint32_t n = 0;
    screen_note_text(sv->gen.root[l], text);
    n = 3u;
    text[n++] = ' ';
    text[n++] = 'I';
    text[n++] = HEX[st->instr[l] >> 4];
    text[n++] = HEX[st->instr[l] & 15u];
    text[n++] = ' ';
    const char* gate = st->gate >> l & 1u ? "LEG" : "STAC";
    while (*gate) {
        text[n++] = *gate++;
    }
    text[n] = 0;
    big(c, STEP_VIEW_STEP_COL, r + 2u, text,
        selected ? THEME_ATTR(th, value) : THEME_ATTR(th, hint));
}

static void build_lanes(step_view* st, const lane lanes[SONG_T_VOICES], uint32_t page) {
    uint8_t ratchets[GT2_MAX_INSTR + 1u] = {0};
    uint32_t mark = marked(st, lanes);
    for (uint32_t l = 0; l < STEP_VIEW_LANES; l++) {
        build_lane(st, lanes, l, page, mark, ratchets);
    }
    st->sv->dirty |= LANES_ROWS;
}

static void bar(canvas* c, uint32_t col, uint32_t row, uint32_t fill, uint32_t max,
                uint8_t color, uint8_t track) {
    uint32_t px = max ? fill * 64u / max : 0u;
    for (uint32_t k = 0; k < 8u; k++) {
        uint32_t here = px > 8u * k ? px - 8u * k : 0u;
        put(c, col + k, row, (uint8_t)(FONT_BAR0 + (here > 8u ? 8u : here)),
            GRID_ATTR(color, track));
    }
}

static uint32_t knob_col(uint32_t k) {
    return k & 1u ? 17u : 2u;
}

static uint32_t knob_row(uint32_t k) {
    return 18u + 2u * (k >> 1);
}

static void knob_top(canvas* c, const theme* th, uint32_t k, const char* name, int lit) {
    char tag[3] = {'K', (char)('1' + k), 0};
    grid_canvas_text(c, knob_col(k), knob_row(k), tag, THEME_ATTR(th, hint));
    grid_canvas_text(c, knob_col(k) + 3u, knob_row(k), name,
                     GRID_ATTR(lit ? th->knob_text[k] : th->hint, th->bg));
}

static void knob_foot(canvas* c, const theme* th, uint32_t k, uint32_t value, uint32_t max,
                      const char* text, uint8_t color) {
    bar(c, knob_col(k), knob_row(k) + 1u, value, max, th->knob[k], th->dim);
    grid_canvas_text(c, knob_col(k) + 9u, knob_row(k) + 1u, text, GRID_ATTR(color, th->bg));
}

static void knob_cell(step_view* st, const lane* ln, uint32_t at, int held, uint32_t k) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const gt2_song* s = sv->song;
    const theme* th = theme_get(sv->l->theme);
    uint32_t col = knob_col(k), row = knob_row(k);
    knob_top(c, th, k, KNOB_SHORT[k], held);
    uint32_t value = 0u, max = 0u;
    int tagged = 0;
    char text[8] = "---";
    if (held) {
        if (k < 3u) {
            uint32_t p = k == 0u ? SONG_LOCK_CUTOFF : k == 1u ? SONG_LOCK_RESONANCE : SONG_LOCK_PULSE;
            tagged = song_lock_get(s, ln->pattern, at, p, &value);
            max = song_lock_max(p);
            if (tagged) {
                screen_decimal(text, k == 1u ? value : (value * 100u + max / 2u) / max);
            }
        } else {
            const uint8_t* cell = cell_of(s, ln, at);
            uint32_t choice = 0u;
            for (uint32_t w = 1; cell[2] == 7u && w < STEP_VIEW_WAVES; w++) {
                choice = cell[3] == WAVES[w] ? w : choice;
            }
            tagged = cell[2] == 7u;
            value = choice;
            max = STEP_VIEW_WAVES - 1u;
            if (tagged) {
                memcpy(text, choice ? WAVE_SHORT[choice] : "7XY", 4u);
            }
        }
    }
    knob_foot(c, th, k, value, max, text, tagged ? th->value : th->dim);
    if (tagged) {
        grid_canvas_text(c, col + (k & 1u ? 8u : 10u), row, k == 3u ? "SET" : "LOCK",
                         GRID_ATTR(k == 3u ? th->knob[1] : th->hot, th->bg));
    }
}

static void build_pads(step_view* st, const lane* ln, uint32_t page, uint32_t mark) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const gt2_song* s = sv->song;
    const theme* th = theme_get(sv->l->theme);
    uint32_t v = sv->voice;
    const uint8_t* pd = s && ln->pattern != 0xffu ? gt2_pattern_data(s, ln->pattern) : NULL;
    for (uint32_t i = 0; i < STEP_VIEW_STEPS; i++) {
        uint32_t row = page * STEP_VIEW_STEPS + i;
        uint32_t j = i & 7u;
        uint32_t r = STEP_VIEW_PADS_ROW + (i >> 3) * 3u, col = STEP_VIEW_PAD_COL + 3u * j + (j >> 2) * 2u;
        if (row >= ln->rows || !s || ln->pattern == 0xffu) {
            continue;
        }
        const uint8_t* cell = cell_in(pd, row);
        uint8_t a = GRID_ATTR(i & 3u ? th->label : th->value, i & 4u ? th->cursor : th->bg);
        if (is_note(cell[0])) {
            a = GRID_ATTR(th->bg, th->voice[v]);
        }
        if (mark == i) {
            a = GRID_ATTR(th->bg, th->hot);
        }
        char num[2] = {(char)('1' + (i & 3u)), 0};
        big(c, col, r, num, a);
    }
    sv->dirty |= LOWER_ROWS;
}

static void frame_box(canvas* c, uint32_t top, uint32_t bottom, uint8_t a) {
    put(c, 0, top, FONT_ROUND_TL, a);
    put(c, GRID_COLS - 1u, top, FONT_ROUND_TR, a);
    put(c, 0, bottom, FONT_ROUND_BL, a);
    put(c, GRID_COLS - 1u, bottom, FONT_ROUND_BR, a);
    memset(&c->ch[top][1], FONT_BOX_H, GRID_COLS - 2u);
    memset(&c->attr[top][1], a, GRID_COLS - 2u);
    memset(&c->ch[bottom][1], FONT_BOX_H, GRID_COLS - 2u);
    memset(&c->attr[bottom][1], a, GRID_COLS - 2u);
    for (uint32_t r = top + 1u; r < bottom; r++) {
        put(c, 0, r, FONT_BOX_V, a);
        put(c, GRID_COLS - 1u, r, FONT_BOX_V, a);
    }
}

static uint32_t ratchet_at(const gt2_song* s, const lane* ln, uint32_t at) {
    const uint8_t* c = s && ln->pattern != 0xffu && at < ln->rows ? cell_of(s, ln, at) : NULL;
    return c && is_note(c[0]) && c[1] ? song_ratchet_count(s, c[1]) : 0u;
}

static void build_groove(step_view* st, const lane* ln) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const theme* th = theme_get(sv->l->theme);
    uint32_t v = sv->voice, at = pick_of(st, ln);
    grid_canvas_text(c, 2, 17u, " GROOVE ", THEME_ATTR(th, hot));
    char t[16] = " V1 STEP ";
    t[2] = (char)('1' + v);
    uint32_t n = 9u + screen_decimal(t + 9, at + 1u);
    t[n++] = ' ';
    t[n] = 0;
    grid_canvas_text(c, 12, 17u, t, THEME_ATTR(th, value));
    uint32_t rows = ln->rows, ratchet = ratchet_at(sv->song, ln, at);
    uint32_t values[4] = {sv->swing, sv->gen.euclid_hits[v], sv->gen.euclid_rotate[v],
                          ratchet ? ratchet - SONG_RATCHET_OFF : 0u};
    const uint32_t tops[4] = {SONG_SWING_LEVELS - 1u, rows, rows ? rows - 1u : 0u,
                              SONG_RATCHET_MAX - SONG_RATCHET_OFF};
    for (uint32_t k = 0; k < 4u; k++) {
        char num[4];
        screen_decimal(num, values[k]);
        const char* text = k == GROOVE_SWING     ? song_view_swing_tag(values[k])
                           : k == GROOVE_RATCHET ? RATCHETS[ratchet]
                                                 : num;
        knob_top(c, th, k, GROOVE_NAMES[k], 1);
        knob_foot(c, th, k, values[k], tops[k], text, th->value);
    }
}

static void build_lower_body(step_view* st, const lane lanes[SONG_T_VOICES], uint32_t page) {
    song_view* sv = st->sv;
    canvas* c = &sv->cv;
    const gt2_song* s = sv->song;
    const theme* th = theme_get(sv->l->theme);
    uint32_t v = sv->voice;
    const lane* ln = &lanes[v];
    const uint8_t frame = THEME_ATTR(th, dim);
    blank(c, 17u, GRID_ROWS - 17u, THEME_ATTR(th, value));
    sv->dirty |= LOWER_ROWS;
    if (sv->gen.scl_down) {
        song_gen_frame(sv, STEP_VIEW_HELD_ROW);
        return;
    }
    frame_box(c, 17u, 22u, frame);
    if (st->groove) {
        build_groove(st, ln);
        build_pads(st, ln, page, pick_of(st, ln) % STEP_VIEW_STEPS);
        return;
    }
    uint32_t at = page * STEP_VIEW_STEPS + st->held;
    int held = st->held != STEP_VIEW_NONE && s && ln->pattern != 0xffu && at < ln->rows;
    char title[16] = " HELD STEP ";
    uint32_t n = 11u;
    if (held) {
        n += screen_decimal(title + n, at + 1u);
    } else {
        title[n++] = '-';
        title[n++] = '-';
    }
    title[n++] = ' ';
    title[n] = 0;
    grid_canvas_text(c, 2, 17u, title, held ? THEME_ATTR(th, hot) : THEME_ATTR(th, hint));
    if (held) {
        const uint8_t* cell = cell_of(s, ln, at);
        if (is_note(cell[0])) {
            char nn[4];
            screen_note_text(cell[0] - GT2_FIRSTNOTE, nn);
            grid_canvas_text(c, 17, 17u, nn, THEME_ATTR(th, value));
        }
        char pc[6] = {0};
        uint32_t chance = 100u;
        if (song_lock_get(s, ln->pattern, at, SONG_LOCK_CHANCE, &chance)) {
            pc[screen_decimal(pc, chance)] = '%';
            grid_canvas_text(c, 22, 17u, pc, THEME_ATTR(th, hot));
        }
    }
    for (uint32_t k = 0; k < 4u; k++) {
        knob_cell(st, ln, at, held, k);
    }
    build_pads(st, ln, page, st->held);
}

static void build_lower(step_view* st, const lane lanes[SONG_T_VOICES], uint32_t page) {
    build_lower_body(st, lanes, page);
    if (st->sv->glo) {
        song_view_glo_foot(st->sv, STEP_VIEW_GLO_ROW);
    }
}

__attribute__((noinline, unused)) static void feedback(screen* s, const song_view* sv) {
    const char* msg = sv->editor && sv->song ? song_edit_message(sv->editor) : "NO SONG";
    if (msg && *msg) {
        screen_toast(s, msg, SCREEN_TOAST_MS);
        s->popup_ask = 0;
    }
}

__attribute__((noinline, unused)) static void refuse(screen* s, const char* msg) {
    screen_toast(s, msg, SCREEN_TOAST_MS);
    s->popup_ask = 0;
}

__attribute__((noinline, unused)) static void finish_ready_edit(song_view* sv) {
    if (sv->edit_pending && sv->editor->sent) {
        (void)song_edit_poll(sv->editor);
        sv->edit_pending = sv->editor->pending;
    }
}

typedef struct {
    uint8_t pattern, rows, voice, row;
} target;

void step_view_leds(const step_view* st, uint32_t* set, uint32_t* rows, uint32_t* head) {
    const song_view* sv = st->sv;
    lane lanes[SONG_T_VOICES];
    lanes_of(sv, lanes);
    const lane* ln = &lanes[sv->voice];
    uint32_t page = shown_page(st, lanes);
    const uint8_t* d = sv->song && ln->pattern != 0xffu ? gt2_pattern_data(sv->song, ln->pattern) : NULL;
    *set = *rows = 0u;
    *head = STEP_VIEW_NONE;
    for (uint32_t i = 0; ln->pattern != 0xffu && i < STEP_VIEW_STEPS; i++) {
        uint32_t row = page * STEP_VIEW_STEPS + i;
        if (row >= ln->rows) {
            break;
        }
        *rows |= 1u << i;
        if (is_note(cell_in(d, row)[0])) {
            *set |= 1u << i;
        }
    }
    if (ln->play != 0xffu && ln->play / STEP_VIEW_STEPS == page) {
        *head = ln->play % STEP_VIEW_STEPS;
    }
}

__attribute__((noinline, unused)) static int target_of(const step_view* st, uint32_t i, target* t) {
    const song_view* sv = st->sv;
    lane lanes[SONG_T_VOICES];
    lanes_of(sv, lanes);
    t->voice = sv->voice;
    t->pattern = lanes[t->voice].pattern;
    t->rows = lanes[t->voice].rows;
    t->row = (uint8_t)(shown_page(st, lanes) * STEP_VIEW_STEPS + i);
    return sv->song && t->pattern != 0xffu && t->row < t->rows;
}

__attribute__((noinline, unused)) static int read_cell(const step_view* st, const target* t,
                                                   uint32_t row, uint8_t cell[4]) {
    return st->sv->editor && song_edit_read_row(st->sv->editor, t->pattern, row, cell);
}

static void hear_step(step_view* st);

static void refresh_step(step_view* st, uint32_t pattern, uint32_t row) {
    const song_view* sv = st->sv;
    if (pattern == st->preview_pattern && row == st->preview_row && !sv->jam_off &&
        sv->jam_voice == st->preview_voice && sv->jam_key == SONG_VIEW_NO_KEY) {
        hear_step(st);
    }
}

__attribute__((noinline, unused)) static int write_cell(screen* s, step_view* st, const target* t,
                                                    uint32_t row, const uint8_t cell[4]) {
    song_view* sv = st->sv;
    song_editor* editor = sv->editor;
    int ok = song_edit_row(editor, t->pattern, row, cell);
    sv->edit_pending = editor->pending;
    if (!ok || editor->status == SONG_EDIT_TIDYING) {
        feedback(s, sv);
    } else if (editor->sent || !editor->pending) {
        refresh_step(st, t->pattern, row);
    }
    return ok;
}

static void toggle_now(screen* s, step_view* st, const target* t, uint32_t note) {
    song_view* sv = st->sv;
    uint8_t cell[4], other[4];
    if (!read_cell(st, t, t->row, cell)) {
        feedback(s, sv);
        return;
    }
    int staccato = !(st->gate >> t->voice & 1u);
    int note_on = !is_note(cell[0]);
    int has_next;
    if (note_on) {
        cell[0] = (uint8_t)(GT2_FIRSTNOTE + note);
        cell[1] = st->instr[t->voice];
    } else {
        int after_note = t->row && read_cell(st, t, t->row - 1u, other) && is_note(other[0]);
        cell[0] = staccato && after_note ? GT2_KEYOFF : GT2_REST;
        cell[1] = 0u;
    }
    has_next = t->row + 1u < t->rows && read_cell(st, t, t->row + 1u, other);
    if (!write_cell(s, st, t, t->row, cell)) {
        return;
    }
    if (staccato && has_next) {
        if (note_on && other[0] == GT2_REST) {
            other[0] = GT2_KEYOFF;
            st->follow = 1u;
        } else if (!note_on && other[0] == GT2_KEYOFF && !other[1] && !other[2]) {
            other[0] = GT2_REST;
            st->follow = 1u;
        }
        if (st->follow) {
            st->follow_pattern = t->pattern;
            st->follow_row = (uint8_t)(t->row + 1u);
            memcpy(st->follow_cell, other, 4u);
        }
    }
}

static uint32_t wave_choice(const uint8_t cell[4]) {
    for (uint32_t w = 1u; cell[2] == 7u && w < STEP_VIEW_WAVES; w++) {
        if (cell[3] == WAVES[w]) {
            return w;
        }
    }
    return 0u;
}

static void wave_now(screen* s, step_view* st, const target* t, int32_t steps) {
    uint8_t cell[4];
    if (!read_cell(st, t, t->row, cell)) {
        feedback(s, st->sv);
        return;
    }
    if (cell[2] && cell[2] != 7u) {
        refuse(s, "ROW HAS A COMMAND");
        return;
    }
    int32_t choice = (int32_t)wave_choice(cell) + steps;
    choice = choice < 0 ? 0 : choice > (int32_t)(STEP_VIEW_WAVES - 1u) ? (int32_t)(STEP_VIEW_WAVES - 1u) : choice;
    cell[2] = choice ? 7u : 0u;
    cell[3] = WAVES[choice];
    (void)write_cell(s, st, t, t->row, cell);
}

static void note_now(screen* s, step_view* st, const target* t, int32_t steps) {
    song_view* sv = st->sv;
    uint8_t cell[4];
    if (!read_cell(st, t, t->row, cell)) {
        feedback(s, sv);
        return;
    }
    int32_t base = is_note(cell[0]) ? (int32_t)cell[0] - (int32_t)GT2_FIRSTNOTE
                                    : (int32_t)sv->gen.root[t->voice];
    base += steps;
    base = base < 0 ? 0 : base > (int32_t)GT2_NOTE_MAX ? (int32_t)GT2_NOTE_MAX : base;
    cell[0] = (uint8_t)(GT2_FIRSTNOTE + (uint32_t)base);
    cell[1] = cell[1] ? cell[1] : st->instr[t->voice];
    sv->gen.root[t->voice] = (uint8_t)base;
    (void)write_cell(s, st, t, t->row, cell);
}

static void unset_now(screen* s, step_view* st, const target* t) {
    uint8_t cell[4];
    if (!read_cell(st, t, t->row, cell)) {
        return;
    }
    uint8_t base = (uint8_t)song_ratchet_base(st->sv->song, cell[1]);
    if (cell[2] == 7u || base != cell[1]) {
        cell[1] = base;
        cell[2] = cell[2] == 7u ? 0u : cell[2];
        cell[3] = cell[2] ? cell[3] : 0u;
        (void)write_cell(s, st, t, t->row, cell);
    }
}

static void ratchet_apply(screen* s, step_view* st) {
    song_view* sv = st->sv;
    const gt2_song* song = sv->song;
    target t = {st->ratchet_pattern, 0u, sv->voice, st->ratchet_row};
    uint8_t cell[4];
    if (!read_cell(st, &t, t.row, cell) || !is_note(cell[0]) || !cell[1]) {
        return;
    }
    uint32_t base = song_ratchet_base(song, cell[1]), frames = song_gen_row_frames(sv);
    uint32_t count = st->ratchet_given;
    uint32_t to = count == SONG_RATCHET_OFF ? base : song_ratchet_copy(song, base, count, frames);
    if (!to) {
        uint8_t left[SONG_RATCHET_ROWS], right[SONG_RATCHET_ROWS], bytes[GT2_INSTR_BYTES];
        uint32_t n = song_ratchet_rows(song, base, count, frames, left, right);
        uint32_t at = lab_song_table_end(song, GT2_WTBL);
        song_pages* pg = sv->gen.pages;
        to = lab_song_free(song);
        song_ratchet_instr(song, base, count, at + 1u, bytes);
        const char* why = !to ? "INSTRUMENTS FULL"
                          : at + n > GT2_TABLE_ROWS ? "TABLE FULL"
                          : !pg || pg->pending || !song_pages_batch_begin(pg)
                              ? "WAITING"
                              : song_pages_batch_rows(pg, GT2_WTBL, at, n, 0u, left, right);
        why = why ? why : song_pages_batch_instr(pg, to, bytes);
        if (!why && !song_pages_batch_go(pg)) {
            why = song_pages_message(pg);
        }
        if (why) {
            if (pg) {
                pg->batch_runs = pg->batch_end = pg->batch_used = 0u;
            }
            refuse(s, why);
            return;
        }
        st->ratchet_wait = 1u;
    }
    if (to == cell[1]) {
        return;
    }
    cell[1] = (uint8_t)to;
    st->follow_pattern = t.pattern;
    st->follow_row = t.row;
    memcpy(st->follow_cell, cell, sizeof cell);
    st->follow = 1u;
}

static void ratchet_turn(screen* s, step_view* st, const target* t, int32_t steps) {
    const gt2_song* song = st->sv->song;
    uint8_t cell[4];
    if (!read_cell(st, t, t->row, cell) || !is_note(cell[0]) || !cell[1]) {
        return;
    }
    int turned = st->ratchet_turned && st->ratchet_pattern == t->pattern &&
                 st->ratchet_row == t->row;
    int32_t want = (int32_t)(turned ? st->ratchet : song_ratchet_count(song, cell[1])) + steps;
    want = want < (int32_t)SONG_RATCHET_OFF ? (int32_t)SONG_RATCHET_OFF
           : want > (int32_t)SONG_RATCHET_MAX ? (int32_t)SONG_RATCHET_MAX : want;
    uint8_t left[SONG_RATCHET_ROWS], right[SONG_RATCHET_ROWS];
    st->ratchet = (uint8_t)want;
    st->ratchet_turned = 1u;
    st->ratchet_pattern = t->pattern;
    st->ratchet_row = t->row;
    st->ratchet_refused = (uint8_t)(want > (int32_t)SONG_RATCHET_OFF &&
                                    !song_ratchet_rows(song, song_ratchet_base(song, cell[1]),
                                                       (uint32_t)want, song_gen_row_frames(st->sv),
                                                       left, right));
    if (st->ratchet_refused) {
        return;
    }
    st->ratchet_given = (uint8_t)want;
    if (st->ratchet_wait || st->follow || st->sv->editor->pending) {
        st->ratchet_due = 1u;
    } else {
        ratchet_apply(s, st);
    }
}

enum { ACT_TOGGLE = 1, ACT_WAVE, ACT_NOTE, ACT_UNSET };

static void drain_with(screen* s, step_view* st, int gen);

static void drain(screen* s, step_view* st) {
    drain_with(s, st, 1);
}

__attribute__((noinline, unused)) static void drain_with(screen* s, step_view* st, int gen) {
    song_view* sv = st->sv;
    if (!sv->editor) {
        return;
    }
    finish_ready_edit(sv);
    if (sv->editor->pending) {
        return;
    }
    if (st->ratchet_wait) {
        const song_pages* pg = sv->gen.pages;
        if (pg->pending || song_pages_batch_busy(pg)) {
            return;
        }
        st->ratchet_wait = 0u;
        if (!sv->song->instr[st->follow_cell[1] - 1u][GT2_INS_WAVE]) {
            st->follow = 0u;
            refuse(s, *song_pages_message(pg) ? song_pages_message(pg) : "INSTRUMENTS FULL");
            return;
        }
    }
    if (st->follow) {
        st->follow = 0u;
        int ok = song_edit_row(sv->editor, st->follow_pattern, st->follow_row, st->follow_cell);
        sv->edit_pending = sv->editor->pending;
        if (!ok) {
            feedback(s, sv);
        }
        return;
    }
    if (st->ratchet_due) {
        st->ratchet_due = 0u;
        ratchet_apply(s, st);
        return;
    }
    if (st->job.active) {
        step_clip_step(s, &st->job, sv);
        return;
    }
    if (!st->qn) {
        if (gen) {
            song_gen_drain(sv, s);
        }
        return;
    }
    step_act a = st->q[0];
    for (uint32_t i = 1; i < st->qn; i++) {
        st->q[i - 1u] = st->q[i];
    }
    st->qn--;
    target t = {a.pattern, 0u, a.voice, a.row};
    t.rows = sv->song ? (uint8_t)(gt2_pattern_rows(sv->song, a.pattern) - 1u) : 0u;
    if (a.kind == ACT_TOGGLE) {
        toggle_now(s, st, &t, sv->gen.root[t.voice]);
    } else if (a.kind == ACT_WAVE) {
        wave_now(s, st, &t, a.steps);
    } else if (a.kind == ACT_NOTE) {
        note_now(s, st, &t, a.steps);
    } else {
        unset_now(s, st, &t);
    }
}

static void act(screen* s, step_view* st, uint32_t kind, const target* t, int32_t steps) {
    step_act* last = st->qn ? &st->q[st->qn - 1u] : NULL;
    if (last && last->kind == kind && last->pattern == t->pattern && last->row == t->row &&
        last->voice == t->voice && (kind == ACT_WAVE || kind == ACT_NOTE)) {
        last->steps = (int16_t)(last->steps + steps);
    } else if (st->qn == STEP_VIEW_QUEUE) {
        refuse(s, "WAITING");
        return;
    } else {
        st->q[st->qn++] = (step_act){(uint8_t)kind, t->voice, t->pattern, t->row, (int16_t)steps};
    }
    drain(s, st);
}

static void hear_step(step_view* st) {
    song_view* sv = st->sv;
    uint32_t pattern = st->preview_pattern, row = st->preview_row, voice = st->preview_voice;
    st->heard_edit_rev = sv->editor ? sv->editor->revision : 0u;
    st->heard_lock_rev = st->rev;
    const uint8_t* cell = cell_in(gt2_pattern_data(sv->song, pattern), row);
    uint8_t pending[4];
    if (sv->editor && sv->editor->sent && !sv->editor->compacting &&
        song_edit_read_row(sv->editor, pattern, row, pending)) {
        cell = pending;
    }
    if (is_note(cell[0]) && sv->t && sv->t->retune) {
        uint32_t note = cell[0] - GT2_FIRSTNOTE;
        if (note != st->preview_note) {
            sv->t->retune(sv->t->ctx, voice, note);
            st->preview_note = (uint8_t)note;
        }
    }
    if (!sv->t || !sv->t->held) {
        return;
    }
    uint8_t locks[3u * SONG_HELD_LOCKS];
    uint32_t n = 0u, count = 0u;
    const uint8_t* r = song_locks_row(sv->song, pattern, row, &count);
    for (uint32_t i = 0; r && i < count && n < SONG_HELD_LOCKS; i++, r += SONG_LOCK_BYTES) {
        if (song_lock_in_preview(r[2])) {
            memcpy(locks + 3u * n++, r + 2, 3u);
        }
    }
    if (st->heard && st->heard != voice + 1u &&
        !sv->t->held(sv->t->ctx, st->heard - 1u, NULL, 0u, 0u)) {
        st->heard_off = 1u;
        return;
    }
    st->heard_off = (uint8_t)!sv->t->held(sv->t->ctx, voice, locks, n, WAVES[wave_choice(cell)]);
    st->heard = (uint8_t)(voice + 1u);
}

static void heard_end(step_view* st) {
    song_view* sv = st->sv;
    if (st->heard && (!sv->t || !sv->t->held || sv->t->held(sv->t->ctx, st->heard - 1u, NULL, 0u, 0u))) {
        st->heard = st->heard_off = 0u;
    } else {
        st->heard_off = (uint8_t)(st->heard != 0u);
    }
}

static void key_down(step_view* st, screen* s, uint32_t k) {
    song_view* sv = st->sv;
    st->held = (uint8_t)k;
    st->preview_pattern = STEP_VIEW_NONE;
    st->ratchet_turned = 0u;
    target t;
    if (sv->t && song_view_rec_playing(sv)) {
        uint32_t v = sv->voice;
        (void)song_view_record_note(sv, s, sv->gen.root[v], st->instr[v], !(st->gate >> v & 1u));
        if (sv->jam_off && sv->jam_voice != v) {
            (void)sv->t->jam(sv->t->ctx, sv->jam_voice, SONG_T_RELEASE, sv->instr);
        }
        sv->jam_off = 0;
        (void)sv->t->jam(sv->t->ctx, v, sv->gen.root[v], st->instr[v]);
        sv->jam_voice = (uint8_t)v;
        st->touched = (uint16_t)(st->touched | 1u << k);
        return;
    }
    if (!sv->t || !target_of(st, k, &t)) {
        return;
    }
    if (sv->jam_off && sv->jam_voice != t.voice) {
        (void)sv->t->jam(sv->t->ctx, sv->jam_voice, SONG_T_RELEASE, sv->instr);
    }
    sv->jam_off = 0;
    const uint8_t* c = cell_in(gt2_pattern_data(sv->song, t.pattern), t.row);
    uint32_t instr = is_note(c[0]) && c[1] ? c[1] : st->instr[t.voice];
    uint32_t note = is_note(c[0]) ? c[0] - GT2_FIRSTNOTE : sv->gen.root[t.voice];
    uint32_t jam = note, accent;
    if (!song_view_playing(sv) && song_lock_get(sv->song, t.pattern, t.row, SONG_LOCK_ACCENT, &accent) && accent)
        jam |= SONG_T_JAM_ACCENT;
    if (sv->t->jam(sv->t->ctx, t.voice, jam, instr)) {
        sv->jam_voice = t.voice;
        sv->jam_key = SONG_VIEW_NO_KEY;
        st->preview_pattern = t.pattern;
        st->preview_row = t.row;
        st->preview_voice = t.voice;
        st->preview_note = (uint8_t)note;
        hear_step(st);
    }
}

static void pick_keys(step_view* st, uint32_t pressed) {
    lane lanes[SONG_T_VOICES];
    lanes_of(st->sv, lanes);
    uint32_t first = shown_page(st, lanes) * STEP_VIEW_STEPS;
    for (uint32_t k = 0; pressed >> k; k++) {
        if (pressed >> k & 1u && first + k < lanes[st->sv->voice].rows) {
            st->pick = (uint8_t)(first + k);
            st->ratchet_turned = 0u;
        }
    }
}

uint32_t step_view_keys(step_view* st, screen* s, uint32_t down, uint32_t pressed, int take) {
    song_view* sv = st->sv;
    uint32_t mask = (1u << STEP_VIEW_STEPS) - 1u;
    uint32_t now = take ? down & mask : 0u;
    uint32_t pressed16 = take ? pressed & mask : 0u;
    if (st->groove) {
        pick_keys(st, pressed16);
        return pressed16 | now;
    }
    uint32_t gone = st->down & (~now | pressed16);
    if (gone) {
        st->preview_pattern = STEP_VIEW_NONE;
    }
    for (uint32_t k = 0; gone >> k; k++) {
        if (!(gone >> k & 1u)) {
            continue;
        }
        target t;
        if (take && !(st->touched >> k & 1u)) {
            if (target_of(st, k, &t)) {
                act(s, st, ACT_TOGGLE, &t, 0);
            } else {
                feedback(s, sv);
            }
        }
        st->touched = (uint16_t)(st->touched & ~(1u << k));
        st->down = (uint16_t)(st->down & ~(1u << k));
        if (sv->t) {
            sv->jam_off = 1;
        }
    }
    for (uint32_t k = 0; pressed16 >> k; k++) {
        if (pressed16 >> k & 1u) {
            st->down = (uint16_t)(st->down | 1u << k);
            key_down(st, s, k);
        }
    }
    if (st->preview_pattern == STEP_VIEW_NONE && st->heard) {
        heard_end(st);
    }
    if (!st->down || (take && song_view_rec_playing(sv))) {
        st->held = STEP_VIEW_NONE;
    } else if (st->held >= STEP_VIEW_STEPS || !(st->down >> st->held & 1u)) {
        st->held = 0u;
        while (!(st->down >> st->held & 1u)) {
            st->held++;
        }
    }
    return pressed16 | now;
}

static void set_lock(screen* s, step_view* st, const target* t, uint32_t param, int32_t steps) {
    uint32_t value;
    gt2_song* song = (gt2_song*)st->sv->song;
    if (!song_lock_get(song, t->pattern, t->row, param, &value)) {
        value = LOCK_START[param];
    }
    int32_t v = (int32_t)value + steps * (int32_t)LOCK_STEP[param];
    int32_t max = (int32_t)song_lock_max(param);
    v = v < 0 ? 0 : v > max ? max : v;
    int r = param == SONG_LOCK_CHANCE && v == 100 ? song_lock_remove(song, t->pattern, t->row, param)
                                                  : song_lock_put(song, t->pattern, t->row, param, (uint32_t)v);
    if (r >= 0) {
        st->rev++;
        refresh_step(st, t->pattern, t->row);
    } else {
        refuse(s, song_view_lock_refusal(r));
    }
}

static void toggle_lock(screen* s, step_view* st, const target* t, uint32_t param) {
    static const char* const SAYS[2][2] = {{"SLIDE OFF", "SLIDE ON"}, {"ACCENT OFF", "ACCENT ON"}};
    gt2_song* song = (gt2_song*)st->sv->song;
    uint32_t value;
    int on = !song_lock_get(song, t->pattern, t->row, param, &value);
    int r = on ? song_lock_put(song, t->pattern, t->row, param, 1u)
               : song_lock_remove(song, t->pattern, t->row, param);
    if (r < 0) {
        refuse(s, song_view_lock_refusal(r));
        return;
    }
    st->rev++;
    refresh_step(st, t->pattern, t->row);
    screen_toast(s, SAYS[param == SONG_LOCK_ACCENT][on], SCREEN_TOAST_MS);
}

static void clear_step(screen* s, step_view* st, const target* t) {
    gt2_song* song = (gt2_song*)st->sv->song;
    for (uint32_t p = 0; p < SONG_LOCK_PARAMS; p++) {
        int r = song_lock_remove(song, t->pattern, t->row, p);
        if (r < 0) {
            refuse(s, r == -(int)GT2_ERR_SAVING ? "SAVING" : "WAITING");
            return;
        }
        st->rev = (uint8_t)(st->rev + (r > 0));
    }
    refresh_step(st, t->pattern, t->row);
    act(s, st, ACT_UNSET, t, 0);
}

static void gen_start(screen* s, step_view* st, uint32_t kind) {
    target t;
    if (!target_of(st, 0u, &t)) {
        feedback(s, st->sv);
        return;
    }
    song_gen_start(st->sv, s, kind, t.pattern, t.voice, st->instr[t.voice]);
    drain(s, st);
}

static void clip_copy(screen* s, step_view* st) {
    target t;
    if (!st->sv->editor || !target_of(st, 0u, &t)) {
        feedback(s, st->sv);
        return;
    }
    uint32_t left = t.rows - t.row;
    step_clip_copy(s, st->sv, t.pattern, t.row, left < STEP_VIEW_STEPS ? left : STEP_VIEW_STEPS);
}

static void clip_paste(screen* s, step_view* st) {
    target t;
    if (!st->sv->editor || !target_of(st, 0u, &t)) {
        feedback(s, st->sv);
        return;
    }
    step_clip_paste(s, &st->job, st->sv, t.pattern, t.rows, t.row);
    drain(s, st);
}

static void lone_due(screen* s, step_view* st, uint32_t button) {
    if (button == PANEL_BTN_SCL) {
        live_fx_select_next(st->sv->l);
    } else if (button == PANEL_BTN_ARP) {
        st->gate ^= (uint8_t)(1u << st->sv->voice);
    } else if (button == PANEL_BTN_ENV) {
        clip_copy(s, st);
    } else if (button == PANEL_BTN_LFO) {
        clip_paste(s, st);
    }
}

static void undo(screen* s, step_view* st) {
    song_view* sv = st->sv;
    if (sv->editor && step_clip_undo(&st->job, sv)) {
        drain(s, st);
    } else if (sv->editor) {
        (void)song_edit_undo(sv->editor);
        sv->edit_pending = sv->editor->pending;
    }
    feedback(s, sv);
}

void step_view_run(step_view* st, screen* s) {
    song_view* sv = st->sv;
    if (st->preview_pattern != STEP_VIEW_NONE &&
        (!sv->song || st->preview_row + 1u >= gt2_pattern_rows(sv->song, st->preview_pattern) ||
         sv->jam_voice != st->preview_voice || sv->jam_key != SONG_VIEW_NO_KEY)) {
        st->preview_pattern = STEP_VIEW_NONE;
    }
    if (st->preview_pattern == STEP_VIEW_NONE) {
        if (st->heard) {
            heard_end(st);
        }
    } else if (st->heard_off || st->heard_lock_rev != st->rev ||
               (sv->editor && st->heard_edit_rev != sv->editor->revision)) {
        // Both row edits and direct lock edits refresh the step that started the audition.
        hear_step(st);
    }
    if (st->job.active) {
        drain_with(s, st, 0);
    }
}

void step_view_buttons(step_view* st, screen* s, uint32_t held) {
    lone_due(s, st, screen_lone_released(&st->sv->gen.lone, held));
    if (song_gen_release(st->sv, held) && screen_top(s) == &step_view_view) {
        gen_start(s, st, SONG_GEN_DICE);
    }
}

static void release_steps(step_view* st) {
    if (st->down && st->sv->t) {
        st->sv->jam_off = 1;
    }
    st->down = st->touched = 0u;
    st->held = STEP_VIEW_NONE;
    st->preview_pattern = STEP_VIEW_NONE;
    heard_end(st);
}

static void groove_enter(step_view* st, uint32_t from) {
    st->groove = 1u;
    st->pick = (uint8_t)(from * STEP_VIEW_STEPS + st->pick % STEP_VIEW_STEPS);
    st->ratchet_turned = 0u;
    st->sv->gen.swing_turned = 0u;
    release_steps(st);
}

static void page_turn(step_view* st, int32_t steps) {
    lane lanes[SONG_T_VOICES];
    lanes_of(st->sv, lanes);
    const lane* ln = &lanes[st->sv->voice];
    int32_t last = (int32_t)pages_of(ln->rows) - 1;
    int32_t p = (int32_t)page_of(st, lanes) + steps;
    if (st->groove) {
        if (steps >= 0) {
            return;
        }
        st->groove = 0u;
        p = (int32_t)(pick_of(st, ln) / STEP_VIEW_STEPS) + 1 + steps;
    } else if (ln->play != 0xffu || p > last) {
        if (steps > 0) {
            groove_enter(st, page_of(st, lanes));
        }
        return;
    }
    st->page = (uint8_t)(p < 0 ? 0 : p > last ? last : p);
}

static int groove_turn(screen* s, step_view* st, uint32_t enc, int32_t steps) {
    song_view* sv = st->sv;
    lane lanes[SONG_T_VOICES];
    lanes_of(sv, lanes);
    const lane* ln = &lanes[sv->voice];
    target t = {ln->pattern, ln->rows, sv->voice, (uint8_t)pick_of(st, ln)};
    if (enc == PANEL_ENC_PRESETS) {
        int32_t r = (int32_t)t.row + steps, last = ln->rows ? (int32_t)ln->rows - 1 : 0;
        st->pick = (uint8_t)(r < 0 ? 0 : r > last ? last : r);
        st->ratchet_turned = 0u;
        return 1;
    }
    if (enc < PANEL_ENC_K1 || enc > PANEL_ENC_K4) {
        return 0;
    }
    uint32_t k = enc - PANEL_ENC_K1;
    if (k == GROOVE_SWING) {
        song_gen_swing_turn(sv, s, steps);
    } else if (k != GROOVE_RATCHET) {
        song_gen_euclid(sv, s, k - 1u, steps, ln->pattern, ln->rows, st->instr[sv->voice]);
    } else if (sv->song && ln->pattern != 0xffu && t.row < ln->rows) {
        ratchet_turn(s, st, &t, steps);
        drain(s, st);
    }
    return 1;
}

static int input(screen* s, void* state, const screen_event* e) {
    step_view* st = state;
    song_view* sv = st->sv;
    if (sv->away) {
        return song_view_away_input(s, e);
    }
    int edit = (int)(e->held >> PANEL_BTN_EDIT & 1u);
    drain_with(s, st, 0);
    target t;
    if (e->kind == SCREEN_PRESS) {
        int free = st->held == STEP_VIEW_NONE && !song_view_recording(sv) && sv->editor;
        int pages = free && !st->groove;
        uint32_t chord = song_gen_lone_chord(sv, e);
        if (chord == PANEL_BTN_ARP && free) {
            gen_start(s, st, SONG_GEN_MUTATE);
        } else if (chord == PANEL_BTN_LFO) {
            undo(s, st);
        }
        if (chord != SCREEN_LONE_NO_BUTTON) {
            return 1;
        }
        lone_due(s, st, screen_lone_take(&sv->gen.lone));
        if (song_gen_press(sv, e->id, edit, free)) {
            return 1;
        }
        if (edit && free && e->id == PANEL_BTN_ENV) {
            gen_start(s, st, SONG_GEN_SWEEP);
            return 1;
        }
        if (e->id == PANEL_BTN_LFO && edit) {
            undo(s, st);
            return 1;
        }
        if (edit && st->held == STEP_VIEW_NONE && !song_view_recording(sv) &&
            e->id == PANEL_BTN_ARP) {
            gen_start(s, st, SONG_GEN_MUTATE);
            return 1;
        }
        if ((e->id == PANEL_BTN_FX || e->id == PANEL_BTN_ENV) && !edit && st->held != STEP_VIEW_NONE) {
            st->touched = st->down;
            if (target_of(st, st->held, &t)) {
                toggle_lock(s, st, &t, e->id == PANEL_BTN_FX ? SONG_LOCK_SLIDE : SONG_LOCK_ACCENT);
            }
            return 1;
        }
        if (e->id == PANEL_BTN_LFO && st->held != STEP_VIEW_NONE) {
            st->touched = st->down;
            if (target_of(st, st->held, &t)) {
                clear_step(s, st, &t);
            }
            return 1;
        }
        if (e->id == PANEL_BTN_ARP) {
            screen_lone_wait(&sv->gen.lone, PANEL_BTN_ARP, SCREEN_LONE_HELD_BACK);
            return 1;
        }
        if (e->id == PANEL_BTN_ENV && !edit && pages) {
            screen_lone_wait(&sv->gen.lone, PANEL_BTN_ENV, SCREEN_LONE_HELD_BACK);
        }
        if (e->id == PANEL_BTN_LFO && !edit) {
            screen_lone_wait(&sv->gen.lone, PANEL_BTN_LFO,
                             pages ? SCREEN_LONE_HELD_BACK : SCREEN_LONE_DONE);
        }
        return 0;
    }
    if (e->kind != SCREEN_TURN) {
        return 0;
    }
    lone_due(s, st, screen_lone_take(&sv->gen.lone));
    if (song_gen_turn(sv, s, e->id, e->steps)) {
        return 1;
    }
    if (e->id == PANEL_ENC_SELECT) {
        int32_t v = ((int32_t)sv->voice + e->steps) % (int32_t)SONG_T_VOICES;
        sv->voice = (uint8_t)(v < 0 ? v + (int32_t)SONG_T_VOICES : v);
        sv->instr = st->instr[sv->voice];
        sv->instr_from_lab = 0;
        return 1;
    }
    if (e->id == PANEL_ENC_ALGORITHM && st->held != STEP_VIEW_NONE && target_of(st, st->held, &t)) {
        st->touched = st->down;
        set_lock(s, st, &t, SONG_LOCK_CHANCE, e->steps);
        return 1;
    }
    if (e->id == PANEL_ENC_ALGORITHM) {
        page_turn(st, e->steps);
        return 1;
    }
    if (st->groove) {
        return groove_turn(s, st, e->id, e->steps);
    }
    int held = st->held != STEP_VIEW_NONE;
    if (e->id == PANEL_ENC_PRESETS) {
        if (held && target_of(st, st->held, &t)) {
            st->touched = st->down;
            act(s, st, ACT_NOTE, &t, e->steps);
        } else if (!held) {
            int32_t i = (int32_t)st->instr[sv->voice] + e->steps;
            st->instr[sv->voice] = (uint8_t)(i < 1 ? 1 : i > (int32_t)GT2_MAX_INSTR ? (int32_t)GT2_MAX_INSTR : i);
            sv->instr = st->instr[sv->voice];
            sv->instr_from_lab = 0;
        }
        return 1;
    }
    if (!held && !edit && (e->id == PANEL_ENC_K1 || e->id == PANEL_ENC_K1 + 1u) &&
        song_view_recording(sv)) {
        st->rev = (uint8_t)(st->rev + song_view_record_knob(sv, s, e->id - PANEL_ENC_K1, e->steps));
        return 1;
    }
    if (e->id < PANEL_ENC_K1 || e->id > PANEL_ENC_K4 || !held) {
        return 0;
    }
    uint32_t k = e->id - PANEL_ENC_K1;
    st->touched = st->down;
    if (!target_of(st, st->held, &t)) {
        feedback(s, sv);
        return 1;
    }
    if (edit) {
        set_lock(s, st, &t, SONG_LOCK_AGE + k, e->steps);
    } else if (k == 3u) {
        act(s, st, ACT_WAVE, &t, e->steps);
    } else {
        set_lock(s, st, &t, k == 0u ? SONG_LOCK_CUTOFF : k == 1u ? SONG_LOCK_RESONANCE :
                 SONG_LOCK_PULSE, e->steps);
    }
    return 1;
}

static void fraction(char* text, uint32_t a, uint32_t b) {
    uint32_t n = screen_decimal(text, a);
    text[n++] = '/';
    screen_decimal(text + n, b);
}

static void groove_popup(const step_view* st, const lane* ln, uint32_t k, char* text,
                         uint32_t* cur, uint32_t* top) {
    const song_view* sv = st->sv;
    uint32_t v = sv->voice, at = pick_of(st, ln);
    if (k == GROOVE_SWING) {
        *cur = song_gen_swing_popup(sv, text);
        *top = SONG_SWING_LEVELS - 1u;
    } else if (k != GROOVE_RATCHET) {
        int hits = k == SONG_GEN_EUCLID_HITS + 1u;
        *cur = hits ? sv->gen.euclid_hits[v] : sv->gen.euclid_rotate[v];
        *top = hits || !ln->rows ? ln->rows : ln->rows - 1u;
        if (hits) {
            fraction(text, *cur, ln->rows);
        } else {
            screen_decimal(text, *cur);
        }
    } else {
        int turned = st->ratchet_turned && st->ratchet_pattern == ln->pattern &&
                     st->ratchet_row == at;
        uint32_t count = ratchet_at(sv->song, ln, at);
        *cur = turned ? st->ratchet : count ? count : SONG_RATCHET_OFF;
        *top = SONG_RATCHET_MAX;
        if (!count) {
            int note = sv->song && ln->pattern != 0xffu && at < ln->rows &&
                       is_note(cell_of(sv->song, ln, at)[0]);
            screen_popup_copy(text, note ? "NO INSTR" : "NO NOTE");
            return;
        }
        uint32_t no = turned && st->ratchet_refused ? 3u : 0u;
        memcpy(text, "NO ", no);
        screen_popup_copy(text + no, RATCHETS[*cur]);
    }
}

int step_view_popup(const step_view* st, uint32_t encoder, int edit, char name[SCREEN_POPUP_TEXT],
                    char value[SCREEN_POPUP_TEXT], uint32_t* fill, uint32_t* max) {
    const song_view* sv = st->sv;
    lane lanes[SONG_T_VOICES];
    lanes_of(sv, lanes);
    uint32_t v = sv->voice, page = shown_page(st, lanes);
    const lane* ln = &lanes[v];
    char text[SCREEN_POPUP_TEXT] = {0};
    const char* label;
    uint32_t cur = 0u, top = 0u;
    int held = st->held != STEP_VIEW_NONE;
    uint32_t at = page * STEP_VIEW_STEPS + st->held;
    if (song_gen_popup(sv, encoder, name, value, fill, max)) {
        return 1;
    } else if (st->groove && encoder >= PANEL_ENC_K1 && encoder <= PANEL_ENC_K4) {
        label = GROOVE_NAMES[encoder - PANEL_ENC_K1];
        groove_popup(st, ln, encoder - PANEL_ENC_K1, text, &cur, &top);
    } else if (st->groove && encoder == PANEL_ENC_PRESETS) {
        label = "STEP";
        cur = pick_of(st, ln);
        top = ln->rows ? ln->rows - 1u : 0u;
        fraction(text, cur + 1u, ln->rows);
    } else if (encoder == PANEL_ENC_ALGORITHM && held && sv->song && ln->pattern != 0xffu && at < ln->rows) {
        label = "CHANCE";
        cur = 100u;
        (void)song_lock_get(sv->song, ln->pattern, at, SONG_LOCK_CHANCE, &cur);
        top = 100u;
        text[screen_decimal(text, cur)] = '%';
    } else if (encoder == PANEL_ENC_ALGORITHM) {
        label = "PAGE";
        uint32_t pages = pages_of(ln->rows);
        cur = st->groove ? pages : page;
        top = pages;
        if (st->groove) {
            screen_popup_copy(text, "GROOVE");
        } else {
            fraction(text, page + 1u, pages);
        }
    } else if (encoder == PANEL_ENC_PRESETS) {
        if (held) {
            label = "NOTE";
            const uint8_t* c = sv->song && ln->pattern != 0xffu && at < ln->rows ?
                               cell_of(sv->song, ln, at) : NULL;
            cur = c && is_note(c[0]) ? c[0] - GT2_FIRSTNOTE : sv->gen.root[v];
            top = 95u;
            screen_note_text(cur, text);
        } else {
            label = "INSTRUMENT";
            cur = st->instr[v];
            top = GT2_MAX_INSTR;
            song_view_instr_text(sv, cur, text);
        }
    } else if ((encoder == PANEL_ENC_K1 || encoder == PANEL_ENC_K1 + 1u) && !held && !edit &&
               song_view_recording(sv)) {
        uint32_t k = encoder - PANEL_ENC_K1;
        label = k == 0u ? "CUTOFF" : "RESONANCE";
        cur = song_view_rec_value(sv, k);
        top = k == 0u ? 2047u : 15u;
        if (k == 0u) {
            live_view_fc_text(sv->l, cur, text);
        } else {
            screen_decimal(text, cur);
        }
    } else if (encoder >= PANEL_ENC_K1 && encoder <= PANEL_ENC_K4 && held && sv->song &&
               ln->pattern != 0xffu && at < ln->rows) {
        uint32_t k = encoder - PANEL_ENC_K1;
        if (edit) {
            label = CHAR_NAMES[k];
            uint32_t p = SONG_LOCK_AGE + k;
            if (!song_lock_get(sv->song, ln->pattern, at, p, &cur)) {
                cur = LOCK_START[p];
            }
            top = song_lock_max(p);
            screen_decimal(text, cur);
        } else if (k == 3u) {
            label = KNOB_NAMES[3];
            const uint8_t* c = cell_of(sv->song, ln, at);
            for (uint32_t w = 1; c[2] == 7u && w < STEP_VIEW_WAVES; w++) {
                cur = c[3] == WAVES[w] ? w : cur;
            }
            top = STEP_VIEW_WAVES - 1u;
            screen_popup_copy(text, WAVE_NAMES[cur]);
        } else {
            label = KNOB_NAMES[k];
            uint32_t p = k == 0u ? SONG_LOCK_CUTOFF : k == 1u ? SONG_LOCK_RESONANCE : SONG_LOCK_PULSE;
            if (!song_lock_get(sv->song, ln->pattern, at, p, &cur)) {
                cur = LOCK_START[p];
            }
            top = song_lock_max(p);
            screen_decimal(text, cur);
        }
    } else {
        return 0;
    }
    screen_popup_copy(name, label);
    screen_popup_copy(value, text);
    *fill = cur;
    *max = top;
    return 1;
}

static void enter(screen* s, void* state) {
    step_view* st = state;
    st->sv->built = 0;
    st->sv->edit_screen = s;
    st->held = STEP_VIEW_NONE;
    st->groove = 0u;
    st->zones = 0u;
    song_gen_stop(st->sv);
    st->down = st->touched = 0u;
    if (!st->sv->instr_from_lab) {
        st->sv->instr = st->instr[st->sv->voice];
    }
}

static void leave(screen* s, void* state) {
    step_view* st = state;
    lone_due(s, st, screen_lone_take(&st->sv->gen.lone));
    if (st->follow | st->qn | st->sv->gen.follow) {
        drain(s, st);
    }
    st->qn = 0u;
    song_gen_stop(st->sv);
    st->sv->built = 0;
    release_steps(st);
}

#define ZONE_HEAD 1u
#define ZONE_LANES 2u
#define ZONE_LOWER 4u
#define ZONES_ALL (ZONE_HEAD | ZONE_LANES | ZONE_LOWER)

static int changed(screen* s, void* state) {
    step_view* st = state;
    song_view* sv = st->sv;
    if (sv->away) {
        return song_view_away_changed(sv);
    }
    if (st->follow | st->qn | st->ratchet_due | st->job.active | song_gen_busy(sv)) {
        drain(s, st);
    }
    if (song_view_loading(sv)) {
        return sv->which == SONG_VIEW_STEP && sv->dirty != 0;
    }
    uint8_t now[STEP_VIEW_LOOK];
    look(st, now);
    return !sv->built || sv->dirty || sv->which != SONG_VIEW_STEP || st->zones != ZONES_ALL ||
           memcmp(now, st->drawn, LOWER_AT + LOWER_N) != 0;
}

static void zone(step_view* st, uint32_t bit, uint32_t first_row, uint32_t reach,
                 const uint8_t* now, uint32_t at, uint32_t n, int force) {
    if (first_row >= reach ||
        (!force && (st->zones & bit) && memcmp(now + at, st->drawn + at, n) == 0)) {
        return;
    }
    lane lanes[SONG_T_VOICES];
    lanes_of(st->sv, lanes);
    uint32_t page = shown_page(st, lanes);
    if (!st->groove) {
        st->page = (uint8_t)page;
    }
    if (bit == ZONE_HEAD) {
        build_head(st, lanes, page);
    } else if (bit == ZONE_LANES) {
        build_lanes(st, lanes, page);
    } else {
        build_lower(st, lanes, page);
    }
    memcpy(st->drawn + at, now + at, n);
    st->zones |= (uint8_t)bit;
}

static void compose(screen* s, void* state, grid* g) {
    step_view* st = state;
    song_view* sv = st->sv;
    if (sv->away) {
        song_view_away_compose(sv, s, g);
        return;
    }
    if (song_view_loading(sv)) {
        if (sv->which == SONG_VIEW_STEP) {
            song_view_copy(sv, s, g);
        }
        return;
    }
    song_view_acquire_canvas(sv, SONG_VIEW_STEP);
    if (!sv->built) {
        st->zones = 0u;
    }
    uint8_t now[STEP_VIEW_LOOK];
    look(st, now);
    uint32_t reach = screen_animating(s) ? screen_reach(s) : GRID_ROWS;
    zone(st, ZONE_HEAD, 0u, reach, now, HEAD_AT, HEAD_N, 0);
    zone(st, ZONE_LANES, STEP_VIEW_LANES_ROW, reach, now, LANES_AT, LANES_N, 0);
    zone(st, ZONE_LOWER, STEP_VIEW_HELD_ROW, reach, now, LOWER_AT, LOWER_N, 0);
    sv->built = 1;
    song_view_copy(sv, s, g);
}

const view step_view_view = {"STEP", enter, leave, input, compose, changed};
