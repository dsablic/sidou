// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include <string.h>

#include "psid/psid_env.h"
#include "psid/psid_file.h"
#include "psid/rsid_env.h"
#include "psid/rsid_file.h"
#include "sid/sid.h"
#include "sid/sid_shadow.h"

#define EXPORT(name) __attribute__((export_name(#name)))
#define FILE_MAX (PSID_HEADER_SIZE_V2 + 0x10000u + 2u)
#define WRITES_MAX 8192u
#define SHADOW_RATE 44100u
#define FOREVER (1u << 30)
#define MODEL_8580 2u

enum { TUNE_CALLS_ROM = PSID_RUN_NOT_STARTED + 1, TUNE_BRK };

typedef struct {
    int32_t result;
    uint32_t version, load, init, play, songs, start, flags, speed, sid2, sid3, clock, model1,
        model2, sids;
    char name[PSID_STRING_MAX];
    char author[PSID_STRING_MAX];
    char released[PSID_STRING_MAX];
} tune_info_t;

typedef struct {
    uint32_t cycle;
    uint8_t chip, reg, value, pad;
} tune_write_t;

static uint8_t file[FILE_MAX];
static uint32_t file_len;
static uint8_t mem[0x10000];
static psid_header header;
static psid_env env;
static rsid_env c64;
static int real_c64;
static uint32_t frame_start;
static sid chips[2];
static sid_shadow shadows[2];
static tune_info_t info;
static tune_write_t writes[WRITES_MAX];
static uint32_t write_count;
static uint32_t dropped;

EXPORT(tune_in) uint8_t* tune_in(void) {
    return file;
}
EXPORT(tune_in_max) uint32_t tune_in_max(void) {
    return FILE_MAX;
}
EXPORT(tune_info) tune_info_t* tune_info(void) {
    return &info;
}
EXPORT(tune_writes) tune_write_t* tune_writes(void) {
    return writes;
}
EXPORT(tune_write_count) uint32_t tune_write_count(void) {
    return write_count;
}
EXPORT(tune_dropped) uint32_t tune_dropped(void) {
    return dropped;
}
EXPORT(tune_call_start) uint32_t tune_call_start(void) {
    return real_c64 ? frame_start : env.call_start;
}
EXPORT(tune_now) uint32_t tune_now(void) {
    return real_c64 ? c64.cpu.cycles : env.cpu.cycles;
}
EXPORT(tune_clock) uint32_t tune_clock(void) {
    return real_c64 ? c64.clock : env.clock;
}
EXPORT(tune_next_due) uint32_t tune_next_due(void) {
    return real_c64 ? frame_start + c64.frame : env.next_due;
}
EXPORT(tune_stop_pc) uint32_t tune_stop_pc(void) {
    return c64.stop_pc;
}
EXPORT(tune_is_rsid) uint32_t tune_is_rsid(void) {
    return (uint32_t)real_c64;
}

static void sink(void* ctx, uint32_t cycle, uint32_t chip, uint32_t reg, uint32_t value) {
    (void)ctx;
    if (write_count == WRITES_MAX) {
        dropped++;
        return;
    }
    writes[write_count++] = (tune_write_t){cycle, (uint8_t)chip, (uint8_t)reg, (uint8_t)value, 0};
}

static void keep_info(int32_t result) {
    memset(&info, 0, sizeof info);
    info.result = result;
    if (result != PSID_OK) {
        return;
    }
    info.version = header.version;
    info.load = header.load;
    info.init = header.init;
    info.play = header.play;
    info.songs = header.songs;
    info.start = header.start;
    info.flags = header.flags;
    info.speed = header.speed;
    info.sid2 = header.sid2;
    info.sid3 = header.sid3;
    info.clock = header.clock;
    info.model1 = header.model1;
    info.model2 = header.model2;
    info.sids = header.sids;
    memcpy(info.name, header.name, sizeof info.name);
    memcpy(info.author, header.author, sizeof info.author);
    memcpy(info.released, header.released, sizeof info.released);
}

EXPORT(tune_load) int32_t tune_load(uint32_t len) {
    file_len = len > FILE_MAX ? FILE_MAX : len;
    memset(&header, 0, sizeof header);
    real_c64 = rsid_is(file, file_len);
    int32_t r = real_c64 ? rsid_parse(file, file_len, &header)
                         : psid_parse(file, file_len, &header);
    keep_info(r);
    return r;
}

static sid_model model(uint32_t code) {
    return code == MODEL_8580 ? SID_MODEL_8580 : SID_MODEL_6581;
}

static void forget_writes(void) {
    write_count = 0;
    dropped = 0;
}

static int32_t run(uint32_t cycles) {
    forget_writes();
    return psid_env_run(&env, cycles);
}

static int32_t run_frame(void) {
    static const int32_t STOPPED[] = {[RSID_RUN_JAM] = PSID_RUN_JAM,
                                      [RSID_RUN_ROM] = TUNE_CALLS_ROM,
                                      [RSID_RUN_BRK] = TUNE_BRK};
    forget_writes();
    int why = rsid_env_run(&c64, frame_start + c64.frame);
    return why == RSID_RUN_OK ? PSID_RUN_CALL_DONE : STOPPED[why];
}

static void fresh_chips(uint32_t clock) {
    sid_init_begin(&chips[0], model(header.model1), clock, SHADOW_RATE);
    sid_init_begin(&chips[1], model(header.model2), clock, SHADOW_RATE);
}

static void fresh_shadows(void) {
    sid_shadow_init(&shadows[0], &chips[0], 0);
    sid_shadow_init(&shadows[1], &chips[1], 0);
}

static int32_t start_c64(uint32_t song) {
    rsid_env_load(&c64, mem, &header, file);
    c64.sink = sink;
    c64.shadow[0] = &shadows[0];
    c64.shadow[1] = header.sid2 ? &shadows[1] : NULL;
    fresh_chips(c64.clock);
    fresh_shadows();
    frame_start = 0;
    return rsid_env_start(&c64, song) == 0 ? run_frame() : -1;
}

EXPORT(tune_start) int32_t tune_start(uint32_t song) {
    if (info.result != PSID_OK) {
        return -1;
    }
    if (real_c64) {
        return start_c64(song);
    }
    psid_env_load(&env, mem, &header, file);
    psid_env_set_sink(&env, sink, NULL);
    fresh_chips(env.clock);
    psid_env_set_shadows(&env, &shadows[0], header.sid2 ? &shadows[1] : NULL);
    if (psid_env_start(&env, song) != 0) {
        return -1;
    }
    fresh_shadows();
    return run(FOREVER);
}

EXPORT(tune_call) int32_t tune_call(void) {
    if (real_c64) {
        frame_start += c64.frame;
        return run_frame();
    }
    int32_t begun = run(env.next_due - env.cpu.cycles);
    return begun == PSID_RUN_MORE ? psid_env_run(&env, FOREVER) : begun;
}
