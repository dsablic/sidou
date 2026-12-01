// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "step_clip.h"

#include <string.h>

#define CLIP_MAGIC 0x434c4950u
#define LOCK_ROW 1u
#define LOCK_PARAM 2u
#define LOCK_VALUE 3u

STEP_CLIP_STATE step_clip step_clip_state;

static const char HEX[] = "0123456789ABCDEF";

static step_clip* clip(void) {
    step_clip* c = &step_clip_state;
    if (c->magic != CLIP_MAGIC) {
        memset(c, 0, sizeof *c);
        c->magic = CLIP_MAGIC;
    }
    return c;
}

static void say(screen* s, const char* text) {
    screen_toast(s, text, SCREEN_TOAST_MS);
    s->popup_ask = 0;
}

static void say_steps(screen* s, const char* verb, uint32_t n) {
    char text[24];
    uint32_t k = 0u;
    for (; verb[k]; k++) {
        text[k] = verb[k];
    }
    k += screen_decimal(text + k, n);
    memcpy(text + k, " STEPS", 7u);
    say(s, text);
}

static const char* capture(const song_view* sv, step_clip_rows* out, uint32_t pattern,
                           uint32_t first, uint32_t rows, int whole) {
    out->pattern = (uint8_t)pattern;
    out->first = (uint8_t)first;
    out->rows = (uint8_t)rows;
    out->whole = (uint8_t)whole;
    out->nlocks = 0u;
    for (uint32_t r = 0; r < rows; r++) {
        uint32_t n;
        if (!song_edit_read_row(sv->editor, pattern, first + r, out->cell[r])) {
            return song_edit_message(sv->editor);
        }
        const uint8_t* rec = song_locks_row(sv->song, pattern, first + r, &n);
        for (uint32_t i = 0; i < n; i++) {
            if (out->nlocks == STEP_CLIP_LOCKS) {
                return "TOO MANY LOCKS";
            }
            uint8_t* to = out->lock[out->nlocks++];
            memcpy(to, rec + i * SONG_LOCK_BYTES, SONG_LOCK_BYTES);
            to[LOCK_ROW] = (uint8_t)r;
        }
    }
    return NULL;
}

void step_clip_copy(screen* s, const song_view* sv, uint32_t pattern, uint32_t first, uint32_t rows,
                    int whole) {
    step_clip* c = clip();
    const char* why = capture(sv, &c->copy, pattern, first, rows, whole);
    c->has_copy = (uint8_t)!why;
    if (why) {
        say(s, why);
    } else if (whole) {
        char text[] = "COPIED PAT 00";
        text[11] = HEX[pattern >> 4 & 15u];
        text[12] = HEX[pattern & 15u];
        say(s, text);
    } else {
        say_steps(s, "COPIED ", rows);
    }
}

static const step_clip_rows* source(const step_clip_job* job) {
    return job->undoing ? &clip()->undo : &clip()->copy;
}

static void start(step_clip_job* job, uint32_t pattern, uint32_t first, uint32_t rows, int undoing) {
    *job = (step_clip_job){1u, (uint8_t)pattern, (uint8_t)first, (uint8_t)rows, 0u, 0u, 0u,
                           (uint8_t)undoing};
    const step_clip_rows* from = source(job);
    job->resize = from->whole ? from->rows : 0u;
}

void step_clip_paste(screen* s, step_clip_job* job, const song_view* sv, uint32_t pattern,
                     uint32_t pattern_rows, uint32_t page_first) {
    step_clip* c = clip();
    if (!c->has_copy) {
        say(s, "NOTHING COPIED");
        return;
    }
    const step_clip_rows* from = &c->copy;
    uint32_t first = from->whole ? 0u : page_first;
    uint32_t rows = from->whole || pattern_rows - first > from->rows ? from->rows : pattern_rows - first;
    const char* why = from->whole ? capture(sv, &c->undo, pattern, 0u, pattern_rows, 1)
                                  : capture(sv, &c->undo, pattern, first, rows, 0);
    c->has_undo = (uint8_t)!why;
    if (why) {
        say(s, why);
        return;
    }
    start(job, pattern, first, rows, 0);
}

int step_clip_undo(step_clip_job* job, const song_view* sv) {
    step_clip* c = clip();
    if (!c->has_undo || c->undo_revision != sv->editor->revision || job->active ||
        sv->editor->pending) {
        return 0;
    }
    start(job, c->undo.pattern, c->undo.first, c->undo.rows, 1);
    return 1;
}

static const char* put_locks(gt2_song* song, const step_clip_job* job) {
    const step_clip_rows* from = source(job);
    uint32_t n;
    for (uint32_t r = job->first; r < (uint32_t)job->first + job->rows; r++) {
        const uint8_t* rec;
        while ((rec = song_locks_row(song, job->pattern, r, &n)) && n) {
            int x = song_lock_remove(song, job->pattern, r, rec[LOCK_PARAM]);
            if (x < 0) {
                return song_view_lock_refusal(x);
            }
            if (!x) {
                break;
            }
        }
    }
    for (uint32_t k = 0; k < from->nlocks; k++) {
        const uint8_t* rec = from->lock[k];
        int x = song_lock_put(song, job->pattern, job->first + rec[LOCK_ROW], rec[LOCK_PARAM],
                              (uint32_t)rec[LOCK_VALUE] | (uint32_t)rec[LOCK_VALUE + 1u] << 8);
        if (x < 0) {
            return song_view_lock_refusal(x);
        }
    }
    return NULL;
}

static void finish(screen* s, step_clip_job* job, song_view* sv, const char* why) {
    step_clip* c = clip();
    job->active = 0u;
    if (job->undoing) {
        c->has_undo = 0u;
        sv->editor->can_undo = 0u;
    } else {
        c->undo_revision = sv->editor->revision;
    }
    if (why) {
        say(s, why);
    } else if (job->undoing) {
        return;
    } else if (job->rows < source(job)->rows) {
        say_steps(s, "PASTED ", job->rows);
    } else {
        say(s, "PASTED");
    }
}

static int next_edit(step_clip_job* job, song_editor* ed, const gt2_song* song, int* ok) {
    if (job->resize && job->resize != gt2_pattern_rows(song, job->pattern) - 1u) {
        *ok = song_edit_resize(ed, job->pattern, job->resize);
        return 1;
    }
    while (job->next < job->rows) {
        uint32_t row = job->first + job->next;
        const uint8_t* want = source(job)->cell[job->next++];
        uint8_t now[GT2_ROW_BYTES];
        if (!song_edit_read_row(ed, job->pattern, row, now) || memcmp(now, want, sizeof now)) {
            *ok = song_edit_row(ed, job->pattern, row, want);
            return 1;
        }
    }
    return 0;
}

void step_clip_step(screen* s, step_clip_job* job, song_view* sv) {
    song_editor* ed = sv->editor;
    int ok = 1;
    if (!next_edit(job, ed, sv->song, &ok)) {
        finish(s, job, sv, put_locks((gt2_song*)sv->song, job));
        return;
    }
    sv->edit_pending = ed->pending;
    job->touched = (uint8_t)(job->touched | ok);
    if (!ok) {
        clip()->has_undo = (uint8_t)(clip()->has_undo && job->touched);
        finish(s, job, sv, song_edit_message(ed));
    }
}
