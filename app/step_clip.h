// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_STEP_CLIP_H
#define SIDOU_STEP_CLIP_H

#include <stdint.h>

#include "screen.h"
#include "song_view.h"

#ifdef __cplusplus
extern "C" {
#endif

#define STEP_CLIP_ROWS 16u
#define STEP_CLIP_LOCKS 64u

#ifdef __PI32V2__
#define STEP_CLIP_STATE __attribute__((section(".noinit.step_clip")))
#else
#define STEP_CLIP_STATE _Thread_local
#endif

typedef struct {
    uint8_t pattern, first, rows, nlocks;
    uint8_t cell[STEP_CLIP_ROWS][GT2_ROW_BYTES];
    uint8_t lock[STEP_CLIP_LOCKS][SONG_LOCK_BYTES];
} step_clip_rows;

typedef struct {
    uint32_t magic, undo_revision;
    uint8_t has_copy, has_undo;
    step_clip_rows copy, undo;
} step_clip;

typedef struct {
    uint8_t active, pattern, first, rows, next, touched, undoing;
} step_clip_job;

extern STEP_CLIP_STATE step_clip step_clip_state;

void step_clip_copy(screen* s, const song_view* sv, uint32_t pattern, uint32_t first, uint32_t rows);
void step_clip_paste(screen* s, step_clip_job* job, const song_view* sv, uint32_t pattern,
                     uint32_t pattern_rows, uint32_t page_first);
int step_clip_undo(step_clip_job* job, const song_view* sv);
void step_clip_step(screen* s, step_clip_job* job, song_view* sv);

#ifdef __cplusplus
}
#endif

#endif
