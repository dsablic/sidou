// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_LIVE_INT_H
#define SIDOU_LIVE_INT_H

#include "live.h"

#define CTRL_GATE 0x01u
#define CTRL_SYNC 0x02u
#define CTRL_RING 0x04u
#define CTRL_WAVEFORM 0xf0u
#define LFO_CENTRE LIVE_LFO_CENTRE

static inline void put(live* l, uint8_t reg, uint8_t value) {
    l->sink(l->sink_ctx, reg, value);
}

static inline uint8_t voice_count(const live* l) {
    return l->mono_sync || l->layers ? 1 : LIVE_VOICES;
}

static inline int voice_source(const live* l, int v) {
    return l->mono_sync || l->layers ? 0 : v;
}

static inline uint8_t layer_control(const live* l, int v) {
    return l->layers && v ? l->layer[v - 1].control : l->control;
}

static inline uint8_t layer_attack_decay(const live* l, int v) {
    return l->layers && v ? l->layer[v - 1].attack_decay : l->attack_decay;
}

static inline uint8_t layer_sustain_release(const live* l, int v) {
    return l->layers && v ? l->layer[v - 1].sustain_release : l->sustain_release;
}

static inline uint16_t layer_pulse_width(const live* l, int v) {
    return l->layers && v ? l->layer[v - 1].pulse_width : l->pulse_width;
}

static inline uint8_t layer_level(const live* l, int v) {
    return (uint8_t)(LIVE_LEVEL_FULL - l->level_cut[l->layers ? v : 0]);
}

static inline int layer_tuning(const live* l, int v) {
    return l->layers ? v : 0;
}

static inline int older(uint32_t a, uint32_t b) {
    return (int32_t)(a - b) < 0;
}

void li_write_res_filt(live* l);
void li_write_mode_vol(live* l);
void li_write_envelopes(live* l);
void li_write_controls(live* l);
void li_write_gate_reset(live* l);
void li_write_levels(live* l);
void li_reset_chip(live* l);
void li_write_all(live* l);
void li_update_freq(live* l, int v);
void li_update_pws(live* l);
void li_update_cutoff(live* l);
void li_set_cutoff(live* l, uint16_t value);
void li_set_resonance(live* l, uint8_t value);
void li_set_pulse_width(live* l, uint16_t value);
void li_release(live* l, int v);
void li_release_all(live* l);
void li_arp_rewind(live* l);
void li_arp_sound(live* l);
void li_arp_resync(live* l);
void li_arp_hold(live* l, uint8_t note);
void li_request_profile(live* l, uint32_t profile);
uint32_t li_model_profile(const live* l, sid_model model);
void li_set_model(live* l, sid_model model);

#endif
