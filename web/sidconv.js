// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
const FRAME_CYCLES = { pal: 19656, ntsc: 17095 };
const PAL_CLOCK = 985248;
const LINE_CYCLES = 63, SETTLING_FRAMES = 50, STRAY_WRITES = 0.02, QUIET_SHARE = 0.25, LEAD_LINES = 2;
export const VOICES_A_CHIP = 3;
export const MAX_INSTRUMENTS_A_VOICE = 12;
export const GT2_MAX_INSTRUMENTS = 63;

const REG = { FREQ: 0, PW: 2, CTRL: 4, AD: 5, SR: 6, VOICE: 7, CUT_HI: 22, RES: 23, MODE: 24 };
const MODE_BITS = 0x70;
const CTRL = { GATE: 1, TEST: 8, PULSE: 0x40, NOISE: 0x80, WAVES: 0xf0 };
const NOTE = { FIRST: 0x60, REST: 0xbd, OFF: 0xbe, END: 0xff, HIGHEST: 92 };
const CMD = { TIE: 3, WAVE: 7, CUTOFF: 0xc, FUNK: 0xe, TEMPO: 0xf };
const TIE_SPEED = 0;
const WAVE = { SAME: 0x00, SILENT: 0xe8, KEEP: 0x80, FIRST_COMMAND: 0xe0, JUMP: 0xff, STOP: 0x00, ABS: 0x80, DOWN: 0x80 };
const PULSE_SET = 0x80, FILTER_SET = 0x80, FILTER_CUT = 0x00;
const FIRST_WAVE_DEFAULT = 0x09, GATE_TIMER = 2, NO_RESTART = 0x80, NO_RESTART_TIMER = 1, RELEASE_TIMER_MAX = 4, RESTART_FRAMES = 3, HR_ADSR = "$0F00";
const MIN_TEMPO = 3, MAX_TEMPO = 0x7f, MAX_ROW_FRAMES = 16;
const SWEEP_FRAMES = 96, SWEEP_SPREAD = 3, SWEEP_ODD = 0.2, CUT_STEP = 2;
const REGISTERS_DECODED = 32, DIGI_VOICE_WRITES = 16;
const CENTS_AN_OCTAVE = 1200, CENTS_A_SEMITONE = 100, HELD_FRAMES = 2, TUNING_NOTES = 8, TUNING_EVEN = 0.8, TUNING_HEARD = 8, A4_MILLIHZ = 440_000;
const LONG_SILENCE = 50, SAMPLES_HEARD = 0.01, SAMPLES_THROUGHOUT = 0.75;
const MIN_INSTRUMENTS_A_VOICE = 4;
const CANDIDATES_A_VOICE = 200;
const SLOW_ARP_REPEATS = 1.5, LATE_PERIOD_MAX = 32, LATE_START_MAX = 40, LATE_REPEATS = 1.5;
const BEND_LEAST_CENTS = 20, BEND_MOST_CENTS = 120, SWELL_LEAST_CENTS = 10, SWELL_MOST_CENTS = 400, SWELL_TURNS = 3, SWELL_MAX = 64, TAIL_MAX = 48, TAIL_PERIOD_MAX = 8, TAIL_REPEATS = 2, UNBROKEN = 0.8, BEND_ALIKE_CENTS = 40, BEND_ALIKE = 0.8;
const DETUNE_LEAST = 3, DETUNE_SPREAD = 2, DETUNE_EVEN = 0.8, WAVE_PORTA_UP = 0xf1, WAVE_PORTA_DOWN = 0xf2;
const UNEVEN_DRIFT = 0.3, UNEVEN_SLACK = 0.75, UNEVEN_SHORTEST = 4.5;
const SPEED_CALCULATED = 0x80, SPEED_SLOWEST = 0x40, SPEED_STEP_MAX = 0xff, SPEED_SHIFT_MAX = 15, VIBRATO_FIRST_FRAME = 2, VIBRATO_DELAY_MAX = 0xff;
const GRID_FIT = 0.9, GRID_WINDOW = 12, GRID_SLACK = 0.01, MISS_COST = 200, CHANGE_COST = 16, SEGMENT_HITS = 8, CUT_GAIN = 0.8;
const BASE_FRAMES = 16, GLIDE_STEP = 2, VIBRATO_TURNS = 5, VIBRATO_RANGE = 0.06, VIBRATO_EVEN = 1.5, NEXT_NOTE_FRAMES = 3, PULSE_RUNS = 2, TRANSIENT_FRAMES = 8, ARP_PERIOD_MAX = 8, ARP_FIT = 0.9, LEGATO_MIN_FRAMES = 3;
const PATTERN_LENGTHS = [16, 32, 64], ORDER_ENTRY_COST = 4;
const TRANSPOSE_DOWN = 15, TRANSPOSE_UP = 14, TRANSPOSE_ZERO = 0xf0, REPEAT = 0xd0, REPEAT_MAX = 16;
const DIGI_VOLUME_WRITES = 4;
const TABLE_MAX = 255, PATTERN_MAX = 208, ORDER_MAX = 254;
const SEMITONES = 12, LAG_MAX = 25;
const NAME_BYTES = 32, INSTRUMENT_NAME = 16;

export class ConvertError extends Error {
  constructor(message) {
    super(message);
    this.name = "ConvertError";
  }
}

function frameStart(run, cycles) {
  const lines = Math.ceil(cycles / LINE_CYCLES);
  const heard = new Array(lines).fill(0);
  for (const c of run.calls.slice(SETTLING_FRAMES)) {
    const seen = new Set();
    for (const [cycle, , reg] of c.writes) {
      if (reg !== REG.MODE) seen.add(Math.floor(((c.start + cycle) % cycles) / LINE_CYCLES));
    }
    seen.forEach((line) => heard[line]++);
  }
  const stray = run.calls.length * STRAY_WRITES;
  let quiet = 0, longest = 0, start = 0;
  for (let k = 0; k < lines * 2; k++) {
    if (heard[k % lines] <= stray) { quiet++; continue; }
    if (quiet > longest && quiet < lines) { longest = quiet; start = k % lines; }
    quiet = 0;
  }
  return longest * LINE_CYCLES < cycles * QUIET_SHARE ? 0 : (start - LEAD_LINES) * LINE_CYCLES;
}

export function framesOfCapture(run) {
  const cycles = run.ntsc ? FRAME_CYCLES.ntsc : FRAME_CYCLES.pal;
  const count = Math.round((run.seconds * run.clock) / cycles);
  const start = run.rsid ? frameStart(run, cycles) : 0;
  const chips = Array.from({ length: run.chips }, () => Array.from({ length: count }, () => []));
  for (const c of run.calls) {
    for (const [cycle, chip, reg, value] of c.writes) {
      const f = Math.max(0, Math.floor((c.start + cycle - start) / cycles));
      if (f < count && chip < run.chips) chips[chip][f].push([reg, value]);
    }
  }
  return chips;
}

export function framesOfPlayer(played) {
  return [played.frames.map((f) => f.writes)];
}

export function tracksOf(chipFrames) {
  const regs = new Array(32).fill(0);
  const voices = Array.from({ length: VOICES_A_CHIP }, () => []);
  const chip = [];
  for (const writes of chipFrames) {
    const rose = [false, false, false], fell = [false, false, false];
    let volumeWrites = 0, pass = 0;
    for (const [reg, value] of writes) {
      if (reg < VOICES_A_CHIP * REG.VOICE && reg % REG.VOICE === REG.CTRL) {
        const v = Math.floor(reg / REG.VOICE), was = regs[reg] & CTRL.GATE, now = value & CTRL.GATE;
        if (!was && now) rose[v] = true;
        if (was && !now) fell[v] = true;
      }
      if (reg === REG.MODE) { volumeWrites++; pass = value & MODE_BITS || pass; }
      regs[reg] = value;
    }
    voices.forEach((frames, v) => {
      const o = v * REG.VOICE;
      frames.push({
        freq: regs[o + REG.FREQ] | (regs[o + REG.FREQ + 1] << 8),
        pw: regs[o + REG.PW] | ((regs[o + REG.PW + 1] & 0x0f) << 8),
        ctrl: regs[o + REG.CTRL], ad: regs[o + REG.AD], sr: regs[o + REG.SR],
        rose: rose[v], fell: fell[v] && !(regs[o + REG.CTRL] & CTRL.GATE),
      });
    });
    chip.push({ cut: regs[REG.CUT_HI], res: regs[REG.RES], mode: regs[REG.MODE], pass: pass || regs[REG.MODE] & MODE_BITS, volumeWrites });
  }
  return { voices, chip };
}

export function makePitch(freqTable, clock) {
  const logs = freqTable.map((f) => Math.log2(f * PAL_CLOCK));
  return (freq) => {
    if (freq === 0) return null;
    const l = Math.log2(freq * clock);
    const n = Math.round((l - logs[0]) * SEMITONES);
    return Math.max(0, Math.min(freqTable.length - 1, n));
  };
}

const centsOff = (freq, clock, logs) => {
  const l = Math.log2(freq * clock);
  const near = logs.reduce((best, x) => (Math.abs(l - x) < Math.abs(l - best) ? x : best));
  return (l - near) * CENTS_AN_OCTAVE;
};

function heldFreqs(voice) {
  let same = 0;
  return voice.filter((f, i) => {
    same = i && tonal(f) && f.freq === voice[i - 1].freq ? same + 1 : 0;
    return same === HELD_FRAMES && f.freq > 0;
  }).map((f) => f.freq);
}

export function tuningOf(tracks, clock, freqTable) {
  const logs = freqTable.map((f) => Math.log2(f * PAL_CLOCK));
  const turns = tracks.flatMap((t) => t.voices).flatMap(heldFreqs).map((f) => (centsOff(f, clock, logs) / CENTS_A_SEMITONE) * 2 * Math.PI);
  if (turns.length < TUNING_NOTES) return 0;
  const x = turns.reduce((a, t) => a + Math.cos(t), 0) / turns.length, y = turns.reduce((a, t) => a + Math.sin(t), 0) / turns.length;
  const cents = (Math.atan2(y, x) / 2 / Math.PI) * CENTS_A_SEMITONE;
  return Math.hypot(x, y) < TUNING_EVEN || Math.abs(cents) < TUNING_HEARD ? 0 : cents;
}

const audible = (f) => (f.ctrl & CTRL.WAVES) !== 0 && !(f.ctrl & CTRL.TEST);
const tonal = (f) => audible(f) && !(f.ctrl & CTRL.NOISE);

const baseOf = (pitches) => {
  const heard = pitches.filter((p) => p !== null);
  for (let i = 0; i + 1 < heard.length; i++) {
    if (Math.abs(heard[i + 1] - heard[i]) <= GLIDE_STEP) return heard[i];
  }
  return heard[0] ?? null;
};

const runsOf = (values) => {
  const runs = [];
  for (let i = 1; i < values.length; i++) {
    const d = values[i] - values[i - 1];
    if (d === 0) continue;
    const last = runs[runs.length - 1];
    if (last && Math.sign(last.sum) === Math.sign(d)) {
      last.sum += d;
      last.changes++;
    } else {
      runs.push({ sum: d, changes: 1, at: i });
    }
  }
  return runs;
};

const median = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];

const vibratoOf = (freqs) => {
  const runs = runsOf(freqs);
  if (runs.length < VIBRATO_TURNS) return null;
  const swings = runs.slice(1, -1).map((r) => Math.abs(r.sum));
  if (Math.max(...swings) > Math.min(...swings) * VIBRATO_EVEN) return null;
  const center = median(freqs);
  if (freqs.some((f) => Math.abs(f - center) > center * VIBRATO_RANGE)) return null;
  return { center, swing: median(swings), half: (runs[runs.length - 1].at - runs[1].at) / (runs.length - 2), delay: runs[0].at };
};

const vibratoIn = (body, held) => {
  for (const to of [held, body.length - NEXT_NOTE_FRAMES]) {
    for (const from of [1, TRANSIENT_FRAMES + 1]) {
      const heard = body.slice(from, to);
      const v = heard.every(tonal) ? vibratoOf(heard.map((f) => f.freq)) : null;
      if (v) return { ...v, delay: v.delay + from };
    }
  }
  return vibratoOf(body.slice(TRANSIENT_FRAMES + 1, held).filter(tonal).map((f) => f.freq));
};

const sameEnvelope = (a, b) => a.ad === b.ad && a.sr === b.sr;

const restartsAt = (frames, start) => {
  const at = frames[start], before = frames[start - 1], earlier = frames[start - 1 - RESTART_FRAMES];
  if (!before || !earlier) return null;
  return (at.ctrl & CTRL.TEST) !== 0 || (before.ctrl & CTRL.TEST) !== 0 || (!sameEnvelope(before, earlier) && !sameEnvelope(before, at));
};

function notesOf(frames, pitch) {
  const onsets = [];
  frames.forEach((f, i) => { if (f.rose) onsets.push(i); });
  return onsets.map((start, k) => {
    const next = k + 1 < onsets.length ? onsets[k + 1] : frames.length;
    let end = next;
    for (let i = start + 1; i < next; i++) if (frames[i].fell) { end = i; break; }
    const body = frames.slice(start, next);
    const pitches = body.map((f) => (tonal(f) ? pitch(f.freq) : null));
    const heard = body.map((f) => (audible(f) ? pitch(f.freq) : null));
    const vibrato = vibratoIn(body, end - start);
    const note = vibrato ? pitch(vibrato.center) : baseOf(pitches.slice(1, Math.max(2, Math.min(end - start, BASE_FRAMES)))) ?? heard.find((p) => p !== null);
    return { start, end, next, body, pitches, heard, vibrato, restart: restartsAt(frames, start), note: note ?? null };
  }).filter((n) => n.note !== null);
}

const CANDIDATES = (() => {
  const out = [];
  for (let t = MAX_ROW_FRAMES; t >= MIN_TEMPO; t--) out.push([t]);
  for (let sum = MAX_ROW_FRAMES * 2; sum >= MIN_TEMPO * 2; sum--) {
    for (let a = Math.floor(sum / 2) + 1; sum - a >= MIN_TEMPO && a <= MAX_ROW_FRAMES; a++) out.push([a, sum - a], [sum - a, a]);
  }
  return out;
})();

const walk = (onsets, from, lengths) => {
  let row = onsets[from], r = 0, hits = 0, misses = 0, pending = 0, last = from;
  const recent = [];
  for (let k = from; k < onsets.length; k++) {
    while (row < onsets[k]) row += lengths[r++ % lengths.length];
    const hit = row === onsets[k];
    recent.push(hit);
    if (recent.length > GRID_WINDOW) recent.shift();
    if (recent.filter((x) => !x).length > GRID_WINDOW * (1 - GRID_FIT)) break;
    if (hit) { hits++; misses += pending; pending = 0; last = k; } else pending++;
  }
  return { hits, misses, last, rows: (onsets[last] - onsets[from]) / meanLength(lengths) + 1 };
};

const fitOf = (onsets, lengths) => {
  const pair = lengths.reduce((x, y) => x + y, 0);
  const marks = new Set(lengths.length > 1 ? [0, lengths[0]] : [0]);
  let best = { fit: -1, phase: 0 };
  for (let phase = 0; phase < pair; phase++) {
    const fit = onsets.filter((f) => marks.has((((f - phase) % pair) + pair) % pair)).length / onsets.length;
    if (fit > best.fit) best = { fit, phase };
  }
  return best;
};

const meanLength = (lengths) => lengths.reduce((x, y) => x + y, 0) / lengths.length;

const coarser = (x, y) => {
  const d = meanLength(y.lengths) - meanLength(x.lengths);
  return d > 0 || (d === 0 && y.lengths.length < x.lengths.length) ? y : x;
};

const nearestLengths = (every) => {
  const halves = Math.round(every * 2);
  return halves % 2 ? [(halves + 1) / 2, (halves - 1) / 2] : [halves / 2];
};

const unevenPlan = (all) => {
  const span = all[all.length - 1] - all[0];
  const step = UNEVEN_DRIFT / Math.max(1, span / MIN_TEMPO);
  let best = null;
  for (let every = MAX_ROW_FRAMES; every >= UNEVEN_SHORTEST; every -= step * every / MIN_TEMPO) {
    let x = 0, y = 0;
    for (const f of all) { const turn = (2 * Math.PI * f) / every; x += Math.cos(turn); y += Math.sin(turn); }
    const phase = (Math.atan2(y, x) / (2 * Math.PI)) * every;
    const misses = all.filter((f) => Math.abs(f - phase - Math.round((f - phase) / every) * every) > UNEVEN_SLACK).length;
    const cost = costOf(span / every, misses);
    if (!best || cost < best.cost) best = { cost, every, phase };
  }
  const first = Math.round((all[0] - best.phase) / best.every);
  return { segments: [{ start: best.phase + first * best.every, lengths: nearestLengths(best.every), every: best.every }], cost: best.cost };
};

const costOf = (rows, misses) => rows + MISS_COST * misses;

const wholePlan = (all) => {
  const whole = CANDIDATES.map((lengths) => ({ lengths, ...fitOf(all, lengths) }));
  const top = Math.max(...whole.map((t) => t.fit));
  const pick = whole.filter((t) => t.fit >= top - GRID_SLACK).reduce(coarser);
  const start = all.find((f) => fitOf([f], pick.lengths).phase === pick.phase) ?? all[0];
  const misses = Math.round((1 - pick.fit) * all.length);
  return { segments: [{ start, lengths: pick.lengths }], cost: costOf((all[all.length - 1] - start) / meanLength(pick.lengths), misses) };
};

const segmentedPlan = (all) => {
  const segments = [];
  let cost = 0;
  for (let from = 0; from < all.length;) {
    const tries = CANDIDATES.filter((lengths) => lengths.length === 1).map((lengths) => ({ lengths, ...walk(all, from, lengths) }));
    const enough = Math.min(SEGMENT_HITS, all.length - from);
    const value = (t) => t.hits / costOf(t.rows, t.misses);
    const fit = tries.filter((t) => t.hits >= enough);
    if (fit.length === 0) return { segments, cost: Infinity };
    const pick = fit.reduce((x, y) => (value(y) > value(x) || (value(y) === value(x) && coarser(x, y) === y) ? y : x));
    cost += costOf(pick.rows, pick.misses) + (segments.length ? CHANGE_COST : 0);
    segments.push({ start: all[from], lengths: pick.lengths });
    from = pick.last + 1;
  }
  return { segments, cost };
};

function segmentsOf(onsets) {
  const all = [...new Set(onsets)].sort((a, b) => a - b);
  if (all.length === 0) return [{ start: 0, lengths: [6] }];
  const whole = wholePlan(all), cut = segmentedPlan(all);
  const even = cut.cost < whole.cost * CUT_GAIN ? cut : whole;
  const uneven = unevenPlan(all);
  return (uneven.cost < even.cost * CUT_GAIN ? uneven : even).segments;
}

function atSpeed(segment, speed) {
  if (speed === 1 && !segment.every) return segment;
  const every = segment.every ?? meanLength(segment.lengths);
  const lengths = nearestLengths(Math.max(MIN_TEMPO, every * speed));
  return { ...segment, every, lengths, stretch: meanLength(lengths) / every };
}

function rowStarts(segments, frames) {
  const first = segments[0];
  if (first.every) {
    const rows = [];
    segments.forEach((seg, k) => {
      const until = k + 1 < segments.length ? segments[k + 1].start : frames;
      let first = true;
      for (let at = k === 0 ? seg.start % seg.every : seg.start; at < until; at += seg.every, first = false) rows.push({ at: Math.max(0, Math.round(at)), lengths: seg.lengths, first, steady: true });
    });
    return rows;
  }
  const pair = first.lengths.reduce((x, y) => x + y, 0);
  const rows = [];
  segments.forEach((seg, k) => {
    const until = k + 1 < segments.length ? segments[k + 1].start : frames;
    let at = k === 0 ? first.start % pair : seg.start;
    for (let r = 0; at < until; r++) {
      rows.push({ at, lengths: seg.lengths, first: r === 0 });
      at += seg.lengths[r % seg.lengths.length];
    }
  });
  return rows.filter((row, i) => i + 1 >= rows.length || rows[i + 1].at - row.at >= MIN_TEMPO);
}

function rowIndex(starts) {
  return (frame) => {
    let lo = 0, hi = starts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (starts[mid] <= frame) lo = mid; else hi = mid - 1;
    }
    const next = starts[lo + 1];
    return next !== undefined && next - frame < frame - starts[lo] ? lo + 1 : lo;
  };
}

const periodOf = (offsets, repeats = 2) => {
  for (let p = 1; p <= ARP_PERIOD_MAX; p++) {
    if (offsets.length < p * repeats) break;
    let same = 0;
    for (let i = 0; i + p < offsets.length; i++) if (offsets[i] === offsets[i + p]) same++;
    if (same / (offsets.length - p) >= ARP_FIT) return p;
  }
  return 0;
};

const encodeRelative = (o) => (o >= 0 ? Math.min(o, 0x5f) : Math.max(0x60, WAVE.DOWN + o));
const encodeAbsolute = (n) => WAVE.ABS + Math.max(1, Math.min(n, 0x5f));

const slowLoop = (steady, from) => {
  const period = periodOf(steady, SLOW_ARP_REPEATS);
  const turn = Array.from({ length: period }, (_, i) => steady[from + i - period]);
  return period > 1 && from >= period && steady.length > from && new Set(turn).size > 1 ? turn : null;
};

const lateLoop = (steady, { longest = LATE_PERIOD_MAX, latest = LATE_START_MAX, repeats = LATE_REPEATS } = {}) => {
  let best = null;
  for (let period = 2; period <= longest; period++) {
    let at = steady.length - period;
    while (at > 0 && steady[at - 1] === steady[at - 1 + period]) at--;
    const turn = steady.slice(at, at + period);
    if (at > latest || steady.length - at < period * repeats || new Set(turn).size < 2 || turn.includes(null)) continue;
    if (!best || at + period < best.at + best.turn.length) best = { at, turn };
  }
  return best;
};

const wobble = (n, p) => n.vibrato !== null && Math.abs(p - n.note) <= 1;

const pulseRun = (run, next) => ({ frames: Math.max(1, next ? next.at - run.at : run.changes), sum: run.sum });

function pulseSweep(widths) {
  const runs = runsOf(widths);
  const sweep = runs.slice(0, PULSE_RUNS).map((r, i) => pulseRun(r, runs[i + 1]));
  if (runs.length <= PULSE_RUNS + 1) return { runs: sweep, from: 0 };
  const there = pulseRun(runs[1], runs[2]);
  return { runs: [sweep[0], there, { frames: there.frames, sum: -there.sum }], from: 1 };
}

const stepOf = (n, i, rel) => {
  const f = n.body[i];
  return { ctrl: f.ctrl, pitch: f.ctrl & CTRL.NOISE && n.heard[i] !== null ? encodeAbsolute(n.heard[i]) : null, rel };
};

function tailOf(n, steady, from) {
  const steps = [];
  for (let i = from; i < n.body.length - NEXT_NOTE_FRAMES; i++) steps.push(stepOf(n, i, steady[i - 1] ?? null));
  const seen = steps.map((x) => `${x.ctrl & ~CTRL.GATE}@${x.pitch ?? x.rel}`);
  const changes = steps.some((x, i) => i && (x.pitch !== steps[0].pitch || (x.ctrl ^ steps[0].ctrl) & CTRL.WAVES)) && steps.some((x) => x.pitch !== null);
  if (!changes) return null;
  const turn = lateLoop(seen, { longest: TAIL_PERIOD_MAX, latest: TAIL_MAX, repeats: TAIL_REPEATS });
  if (turn) return { steps: steps.slice(0, turn.at), turn: steps.slice(turn.at, turn.at + turn.turn.length) };
  return { steps: steps.slice(0, Math.min(TAIL_MAX, seen.findLastIndex((x, i) => i && x !== seen[i - 1]) + 1)), turn: null };
}

const deepestBend = (part) => Math.max(...part.map((f) => Math.abs(CENTS_AN_OCTAVE * Math.log2(f.freq / part[0].freq))));
const swingOf = (freqs) => {
  const runs = runsOf(freqs);
  const [from, , to] = runs.slice(-3).map((x) => x.at);
  if (to === undefined) return null;
  const drift = (freqs[to - 1] - freqs[from - 1]) / (to - from);
  return { from, offsets: freqs.slice(from, to).map((f, i) => f - drift * (i + 1)) };
};

function bendsOf(n, frames, { clock, freqTable }) {
  if (n.vibrato || !n.body[1]?.freq) return null;
  const long = n.body.slice(1, n.body.length - NEXT_NOTE_FRAMES);
  const offsets = (part) => part.map((f) => (f.freq * clock) / PAL_CLOCK - freqTable[n.pitches[1]]);
  if (long.length > frames && long.every(tonal) && runsOf(long.map((f) => f.freq)).length >= SWELL_TURNS) {
    const part = long.slice(0, SWELL_MAX), deepest = deepestBend(part);
    if (deepest >= SWELL_LEAST_CENTS && deepest <= SWELL_MOST_CENTS && part.every((f, i) => !i || Math.abs(f.freq - part[i - 1].freq) <= SPEED_STEP_MAX)) return { offsets: offsets(long), swells: true };
  }
  const part = n.body.slice(1, frames + 1);
  if (!part.every(tonal)) return null;
  const deepest = deepestBend(part);
  return deepest < BEND_LEAST_CENTS || deepest > BEND_MOST_CENTS ? null : { offsets: offsets(part), swells: false };
}

function shapeOf(n, { bent, tailed, ...tables }) {
  const len = n.end - n.start;
  const steady = n.pitches.slice(1).map((p) => (p === null ? null : wobble(n, p) ? 0 : p - n.note));
  const moving = bent ? bendsOf(n, Math.min(TRANSIENT_FRAMES, n.body.length - 1), tables) : null;
  const late = n.vibrato || moving?.swells ? null : lateLoop(steady.slice(0, -NEXT_NOTE_FRAMES));
  const transient = Math.min(late ? Math.max(late.at, TRANSIENT_FRAMES) : TRANSIENT_FRAMES, n.body.length - 1);
  const head = [];
  for (let i = 1; i <= transient; i++) {
    head.push(stepOf(n, i, steady[i - 1] ?? null));
  }
  const after = steady.slice(transient).filter((o) => o !== null);
  const period = periodOf(after);
  const own = period > 1 && new Set(after.slice(0, period)).size > 1 ? after.slice(0, period) : null;
  const turned = late && late.turn.map((_, i) => late.turn[(transient - late.at + i) % late.turn.length]);
  const loop = moving?.swells ? null : own ?? turned ?? (n.vibrato || steady.includes(null) ? null : slowLoop(steady, transient));
  const bends = loop ? null : moving;
  const tail = !tailed || loop || n.vibrato || bends ? null : tailOf(n, steady, transient + 1);
  const sounding = n.body.slice(1, Math.max(2, len, n.body.length - NEXT_NOTE_FRAMES));
  const pulsed = sounding.find((f) => f.ctrl & CTRL.PULSE) ?? sounding[0] ?? n.body[0];
  const sweep = pulseSweep(sounding.slice(sounding.indexOf(pulsed)).map((f) => f.pw));
  return { first: n.body[0].ctrl, ad: n.body[0].ad, sr: n.body[0].sr, head, loop, tail, bends, note: n.note, octave: Math.floor(n.note / SEMITONES), pw: pulsed.pw, sweep, len, lasts: n.next - n.start, vibrato: n.vibrato !== null };
}

const bendKey = (s) => `~${s.octave}~${s.bends.swells ? "swell" : ""}~${s.head.map((h, i) => `${h.ctrl}${Math.sign(i ? (s.bends.offsets[i] ?? 0) - (s.bends.offsets[i - 1] ?? 0) : 0)}`).join(" ")}`;

const keyOf = (s) => {
  const head = s.bends ? bendKey(s) : s.head.map((h) => `${h.ctrl.toString(16)}${h.pitch !== null ? `@${h.pitch}` : `+${h.rel ?? "x"}`}`).join(" ");
  return `${s.first}|${s.ad}|${s.sr}|${head}|${s.loop ? s.loop.join(",") : "-"}|${s.pw >> 8}${s.vibrato ? "~" : ""}${s.filtered ? "f" : ""}`;
};

const distance = (a, b) => {
  let d = 0;
  for (const [x, y] of [[a.ad, b.ad], [a.sr, b.sr]]) d += Math.abs((x >> 4) - (y >> 4)) + Math.abs((x & 15) - (y & 15));
  const n = Math.max(a.head.length, b.head.length);
  for (let i = 0; i < n; i++) {
    const p = a.head[i], q = b.head[i];
    if (!p || !q) d += 2; else if ((p.ctrl & CTRL.WAVES) !== (q.ctrl & CTRL.WAVES)) d += 4; else if (p.rel !== q.rel) d += 1;
  }
  return d + (String(a.loop) === String(b.loop) ? 0 : 6) + Math.abs((a.pw >> 8) - (b.pw >> 8)) / 4 + (a.vibrato === b.vibrato ? 0 : 2) + (a.filtered === b.filtered ? 0 : 6);
};

function leastWrong(kinds, cap) {
  if (kinds.length <= cap) return kinds;
  const candidates = kinds.slice(0, CANDIDATES_A_VOICE);
  const wrong = kinds.map(() => Infinity);
  const apart = candidates.map((c) => kinds.map((k) => (c === k ? 0 : (distance(c.shape, k.shape) + 1) * k.frames)));
  const kept = [];
  while (kept.length < cap) {
    const left = apart.map((row) => row.reduce((sum, d, i) => sum + Math.min(d, wrong[i]), 0));
    const best = left.indexOf(Math.min(...left));
    kept.push(kinds[best]);
    apart[best].forEach((d, i) => { wrong[i] = Math.min(wrong[i], d); });
    if (kept.length === candidates.length) break;
  }
  return [...new Set(kept)];
}

const tailLength = (s) => (s.tail ? s.tail.steps.length + (s.tail.turn ? TAIL_MAX : 0) : 0);

function clusterShapes(shapes, cap = MAX_INSTRUMENTS_A_VOICE) {
  const counts = new Map();
  shapes.forEach((s) => {
    const k = keyOf(s);
    const c = counts.get(k) ?? { key: k, shape: s, frames: 0 };
    c.frames += s.lasts;
    if (tailLength(s) > tailLength(c.shape) || (tailLength(s) === tailLength(c.shape) && s.len > c.shape.len)) c.shape = s;
    counts.set(k, c);
  });
  const kept = leastWrong([...counts.values()].sort((a, b) => b.frames - a.frames), cap);
  const pick = (s) => {
    const own = kept.findIndex((c) => c.key === keyOf(s));
    if (own >= 0) return own;
    let best = 0;
    kept.forEach((c, i) => { if (distance(c.shape, s) < distance(kept[best].shape, s)) best = i; });
    return best;
  };
  return { kept: kept.map((c) => c.shape), keys: kept.map((c) => c.key), assign: shapes.map(pick) };
}

class Tables {
  constructor() {
    this.left = [[], [], [], []];
    this.right = [[], [], [], []];
    this.placed = new Map();
  }

  add(t, rows) {
    const key = `${t}|${rows.map(([l, r]) => `${l}.${typeof r === "function" ? `+${r(0)}` : r}`).join(" ")}`;
    if (this.placed.has(key)) return this.placed.get(key);
    const start = this.left[t].length + 1;
    if (start - 1 + rows.length > TABLE_MAX) return 0;
    this.placed.set(key, start);
    rows.forEach(([l, r]) => {
      this.left[t].push(l);
      this.right[t].push(typeof r === "function" ? r(start) : r);
    });
    return start;
  }

  speed(left, right) {
    for (let i = 0; i < this.left[3].length; i++) if (this.left[3][i] === left && this.right[3][i] === right) return i + 1;
    return this.add(3, [[left, right]]);
  }
}

const swingFrames = (() => {
  const halves = [];
  for (let speed = 0; speed <= SPEED_SLOWEST; speed++) {
    const turns = [];
    let time = 0, down = 0;
    for (let i = 0; turns.length < 3; i++) {
      if (time < 0x80 && time > speed) time = ~time & 0xff;
      time = (time + 2) & 0xff;
      if ((time & 1) !== down) { turns.push(i); down = time & 1; }
    }
    halves.push((turns[2] - turns[0]) / 2);
  }
  return halves;
})();

const closestTo = (values, want) => values.reduce((best, v, i) => (Math.abs(v - want) < Math.abs(values[best] - want) ? i : best), 0);
const octavesOff = (xs) => xs.reduce((sum, x) => sum + Math.abs(Math.log2(x)), 0);

const movingShare = (tempo) => Math.max(1, tempo - 1) / Math.max(2, tempo);

function vibratoRow(notes, tempo, freqTable) {
  const moving = movingShare(tempo);
  const speed = closestTo(swingFrames, median(notes.map((n) => n.vibrato.half)) * moving);
  const steps = notes.map((n) => ({ step: n.vibrato.swing / swingFrames[speed], semitone: freqTable[Math.min(n.note + 1, freqTable.length - 1)] - freqTable[n.note] }));
  const even = Math.max(1, Math.min(SPEED_STEP_MAX, Math.round(median(steps.map((x) => x.step)))));
  const shift = Math.max(0, Math.min(SPEED_SHIFT_MAX, Math.round(median(steps.map((x) => Math.log2(Math.max(1, x.semitone) / x.step))))));
  const calculated = octavesOff(steps.map((x) => Math.max(1, x.semitone >> shift) / x.step)) < octavesOff(steps.map((x) => even / x.step));
  const wait = Math.round((median(notes.map((n) => n.vibrato.delay)) - VIBRATO_FIRST_FRAME) * moving);
  return { row: calculated ? [SPEED_CALCULATED | speed, shift] : [speed, even], delay: Math.max(1, Math.min(VIBRATO_DELAY_MAX, 1 + wait)) };
}

const settledRow = (rows) => {
  const [wave, note] = rows[rows.length - 1];
  return wave === WAVE.SAME && (note === WAVE.KEEP || note === rows[rows.length - 2][1]);
};

function detuneOf(notes, clock, freqTable) {
  const off = notes.flatMap((n) => {
    const freq = n.vibrato ? n.vibrato.center : n.body.find((f, i) => i > 1 && tonal(f) && f.freq === n.body[i - 1].freq)?.freq;
    return freq ? [(freq * clock) / PAL_CLOCK - freqTable[n.note]] : [];
  });
  if (!off.length) return 0;
  const by = Math.round(median(off));
  const even = off.filter((d) => Math.abs(d - by) <= DETUNE_SPREAD).length >= off.length * DETUNE_EVEN;
  return even && Math.abs(by) >= DETUNE_LEAST && Math.abs(by) <= SPEED_STEP_MAX ? by : 0;
}

const middleBend = (shapes) => {
  const all = shapes.map((s) => s.bends.offsets);
  return Array.from({ length: Math.max(...all.map((x) => x.length)) }, (_, i) => median(all.filter((x) => x.length > i).map((x) => x[i])));
};

function bendAlike(shapes, freqTable) {
  const middle = middleBend(shapes);
  const off = shapes.flatMap((s) => s.bends.offsets.map((o, i) => Math.abs(CENTS_AN_OCTAVE * Math.log2((freqTable[s.note] + o) / (freqTable[s.note] + middle[i])))));
  return off.filter((c) => c <= BEND_ALIKE_CENTS).length >= off.length * BEND_ALIKE;
}

const stepsTo = (offsets, from) => offsets.map((o, i) => Math.round(o) - Math.round(i ? offsets[i - 1] : from));

function bendProgram(shapes) {
  const offsets = middleBend(shapes), part = offsets.slice(0, SWELL_MAX);
  const swing = offsets.length > SWELL_MAX ? swingOf(part) : null;
  return swing ? { steps: stepsTo(part.slice(0, swing.from), 0), turn: stepsTo(swing.offsets, part[swing.from - 1]) } : { steps: stepsTo(part, 0), turn: null };
}

const waveOf = (ctrl) => ((ctrl & CTRL.WAVES) !== 0 && ctrl < WAVE.FIRST_COMMAND ? ctrl : WAVE.SILENT | (ctrl & 0x0f));

const explicitRow = (h, gate) => [waveOf((h.ctrl & ~CTRL.GATE) | gate), h.pitch ?? (h.rel === null ? WAVE.KEEP : encodeRelative(h.rel))];

const waveRows = (s, { detune, bends, porta }) => {
  const rows = [];
  let owed = bends?.steps[0] ?? 0;
  let wave = -1, held = null;
  for (const [i, h] of s.head.entries()) {
    const w = h.ctrl === wave ? WAVE.SAME : waveOf(h.ctrl);
    wave = h.ctrl;
    const free = s.vibrato && h.pitch === null && h.rel !== null && h.rel === held;
    held = h.pitch === null ? h.rel : null;
    if (bends && i) {
      owed += bends.steps[i] ?? 0;
      if (w === WAVE.SAME) { rows.push(porta(owed)); owed = 0; } else rows.push([w, WAVE.KEEP]);
      continue;
    }
    rows.push([w, h.pitch ?? (h.rel === null || free ? WAVE.KEEP : encodeRelative(h.rel))]);
  }
  if (rows.length === 0) rows.push([s.first & ~CTRL.TEST, 0]);
  if (s.loop) {
    const at = rows.length;
    s.loop.forEach((o) => rows.push([WAVE.SAME, encodeRelative(o)]));
    rows.push([WAVE.JUMP, (start) => start + at]);
  } else if (s.tail) {
    const gate = s.head[s.head.length - 1].ctrl & CTRL.GATE;
    rows.push(...s.tail.steps.map((h) => explicitRow(h, gate)));
    const at = rows.length;
    if (s.tail.turn) rows.push(...s.tail.turn.map((h) => explicitRow(h, gate)));
    rows.push([WAVE.JUMP, s.tail.turn ? (start) => start + at : WAVE.STOP]);
  } else if (bends) {
    bends.steps.slice(s.head.length).forEach((d) => { rows.push(porta(d + owed)); owed = 0; });
    const at = rows.length;
    if (bends.turn) rows.push(...bends.turn.map(porta));
    rows.push([WAVE.JUMP, bends.turn ? (start) => start + at : WAVE.STOP]);
  } else {
    while (rows.length > 1 && settledRow(rows)) rows.pop();
    if (detune) rows.push(detune);
    rows.push([WAVE.JUMP, WAVE.STOP]);
  }
  return rows;
};

const pulseRows = (s, moving) => {
  const rows = [[PULSE_SET | ((s.pw >> 8) & 0x0f), s.pw & 0xff]];
  s.sweep.runs.forEach((r) => {
    const time = Math.max(1, Math.min(0x7f, Math.round(r.frames * moving)));
    rows.push([time, Math.max(-128, Math.min(127, Math.round(r.sum / time))) & 0xff]);
  });
  rows.push([WAVE.JUMP, s.sweep.runs.length ? (start) => start + 1 + s.sweep.from : 0]);
  return rows;
};

const signedByte = (d) => ((d + 0x180) & 0xff) - 0x80;

const cutRuns = (cuts) => {
  const rows = [];
  for (let i = 1; i < cuts.length; i++) {
    const speed = signedByte(cuts[i] - cuts[i - 1]) & 0xff, last = rows[rows.length - 1];
    if (last && last[1] === speed && last[0] < 0x7f) last[0]++; else rows.push([1, speed]);
  }
  while (rows.length && rows[rows.length - 1][1] === 0) rows.pop();
  return rows;
};

const filterRows = (f) => [[FILTER_SET | f.mode, f.res], ...(f.cuts ? [[FILTER_CUT, f.cuts[0]], ...cutRuns(f.cuts)] : []), [WAVE.JUMP, 0]];

const mostOften = (values) => {
  const counts = new Map();
  values.forEach((v) => counts.set(v, (counts.get(v) ?? 0) + 1));
  return [...counts].reduce((x, y) => (y[1] > x[1] ? y : x))[0];
};

function filterOf(notes, chip) {
  const settled = notes.map((n) => chip[Math.min(n.start + 1, n.next - 1)]);
  const [mode, res] = mostOften(settled.map((c) => `${c.pass},${c.res}`)).split(",").map(Number);
  const series = notes.map((n) => chip.slice(n.start, Math.min(n.next, n.start + SWEEP_FRAMES)).map((c) => c.cut));
  const cuts = Array.from({ length: Math.max(...series.map((x) => x.length)) }, (_, i) => median(series.filter((x) => x.length > i).map((x) => x[i])));
  const off = series.flatMap((x) => x.map((c, i) => Math.abs(c - cuts[i])));
  return { mode, res, cuts: median(off) <= SWEEP_SPREAD && off.filter((d) => d > SWEEP_SPREAD).length <= off.length * SWEEP_ODD ? cuts : null };
}

const firstWave = (ctrl) => (ctrl & CTRL.TEST && ctrl & CTRL.GATE ? ctrl : FIRST_WAVE_DEFAULT);

const unbroken = (notes, frames) => {
  const following = notes.filter((n) => n.start);
  const tones = following.filter((n) => tonal(n.body[0]) && n.body[0].ctrl & CTRL.GATE && tonal(frames[n.start - 1]));
  return tones.length > 0 && tones.length >= following.length * UNBROKEN;
};

function analyse(chipFrames, { pitch, voices: wanted }) {
  const tracks = chipFrames.map(tracksOf);
  const voices = [];
  tracks.forEach((t, chip) => t.voices.forEach((frames, v) => voices.push({ chip, v, frames, notes: notesOf(frames, pitch) })));
  const used = wanted ?? (voices.length > VOICES_A_CHIP && voices.slice(VOICES_A_CHIP).some((x) => x.notes.length) ? voices.length : VOICES_A_CHIP);
  return { tracks, voices: voices.slice(0, used) };
}

const filtered = (n, chip, v) => (chip[Math.min(n.start + 1, n.next - 1)].res & (1 << v)) !== 0;

const filterVoice = (a) => {
  let best = { score: 0, index: -1 };
  a.voices.forEach((x, i) => {
    const chip = a.tracks[x.chip].chip;
    const score = x.notes.filter((n) => filtered(n, chip, x.v)).length;
    if (score > best.score) best = { score, index: i };
  });
  return best.index;
};

const legatoOf = (n, rowAt, arpeggio) => {
  const out = [];
  let run = 0, cur = n.note;
  for (let i = TRANSIENT_FRAMES; i < n.end - n.start; i++) {
    const p = n.pitches[i];
    if (p === null || p === cur || wobble(n, p) || arpeggio.has(p - cur)) { run = 0; continue; }
    if (++run >= LEGATO_MIN_FRAMES) {
      const at = n.start + i - run + 1;
      out.push({ row: rowAt(at), note: p });
      cur = p;
      run = 0;
    }
  }
  return out;
};

function followCutoff(cells, starts, chip, notes) {
  let set = null;
  notes.forEach(({ row, free }, k) => {
    if (!free) { set = null; return; }
    const until = k + 1 < notes.length ? notes[k + 1].row : cells.length;
    for (let r = row; r < until; r++) {
      const { cut } = chip[Math.min(starts[r] + 1, chip.length - 1)];
      if (cells[r][2] !== 0 || (set !== null && Math.abs(cut - set) < CUT_STEP)) continue;
      cells[r][2] = CMD.CUTOFF;
      cells[r][3] = cut;
      set = cut;
    }
  });
}

const quietFrom = (n) => {
  const last = n.body.findLastIndex((f) => f.ctrl & CTRL.WAVES);
  return last >= TRANSIENT_FRAMES ? n.start + last + 1 : n.next;
};

const releaseBefore = (notes, shortestRow) => {
  const early = median(notes.map((n) => n.next - n.end));
  return early < shortestRow && early <= RELEASE_TIMER_MAX ? Math.max(NO_RESTART_TIMER, early) : NO_RESTART_TIMER;
};

function buildSong(a, options) {
  let song;
  for (let cap = MAX_INSTRUMENTS_A_VOICE; cap >= MIN_INSTRUMENTS_A_VOICE; cap -= 2) {
    for (const detailed of [true, false]) {
      song = songWith(a, { ...options, cap, detailed });
      if (!song.dropped.length) return song;
    }
  }
  return song;
}

function shapesOf(notes, options) {
  const shapes = notes.map((n) => shapeOf(n, options));
  const groups = new Map();
  shapes.filter((s) => s.bends).forEach((s) => groups.set(bendKey(s), [...(groups.get(bendKey(s)) ?? []), s]));
  const alone = new Set([...groups.values()].filter((g) => !bendAlike(g, options.freqTable)).flat());
  return shapes.map((s, k) => (alone.has(s) ? shapeOf(notes[k], { ...options, bent: false }) : s));
}

function songWith(a, { cap, detailed, timeline, clock, freqTable, name = "", author = "", released = "" }) {
  const starts = timeline.map((r) => r.at);
  const rows = starts.length;
  const rowAt = rowIndex(starts);
  const tempo = Math.round(meanLength(timeline[0].lengths));
  const shortestRow = Math.min(...timeline.flatMap((r) => r.lengths));
  const tables = new Tables();
  const instruments = [];
  const keyIndex = new Map();
  const filterAt = filterVoice(a);
  const dropped = new Set();
  const channels = a.voices.map((x, vi) => {
    const chip = a.tracks[x.chip].chip, leads = vi === filterAt;
    const shapes = shapesOf(x.notes, { tailed: detailed, bent: detailed, clock, freqTable }).map((s, k) => ({ ...s, filtered: leads && filtered(x.notes[k], chip, x.v) }));
    const { kept, keys, assign } = clusterShapes(shapes, Math.min(cap, Math.floor(GT2_MAX_INSTRUMENTS / a.voices.length)));
    const freeCuts = new Set();
    const numbers = kept.map((s, k) => {
      const own = x.notes.filter((_, j) => assign[j] === k);
      const by = s.loop || s.tail || s.bends ? 0 : detuneOf(own, clock, freqTable);
      const key = `${keys[k]}|${vi === filterAt ? "f" : ""}|${by}`;
      if (keyIndex.has(key)) return keyIndex.get(key);
      if (instruments.length >= GT2_MAX_INSTRUMENTS) { dropped.add("instruments past GoatTracker's 63"); return instruments.length; }
      const program = leads ? filterOf(own, chip) : null;
      const porta = (d) => {
        const speed = d ? tables.speed(0, Math.min(SPEED_STEP_MAX, Math.abs(d))) : 0;
        return speed ? [d > 0 ? WAVE_PORTA_UP : WAVE_PORTA_DOWN, speed] : [WAVE.SAME, WAVE.KEEP];
      };
      const bends = s.bends && bendProgram(shapes.filter((t) => t.bends && bendKey(t) === bendKey(s)));
      const wave = tables.add(0, waveRows(s, { detune: by ? porta(by) : null, bends, porta }));
      const pulse = s.head.some((h) => h.ctrl & CTRL.PULSE) || s.first & CTRL.PULSE ? tables.add(1, pulseRows(s, movingShare(tempo))) : 0;
      const filter = program ? tables.add(2, filterRows(program)) : 0;
      if (program && !program.cuts) freeCuts.add(k);
      const wobbling = own.filter((n) => n.vibrato);
      const vibrato = s.vibrato && wobbling.length ? vibratoRow(wobbling, tempo, freqTable) : null;
      const speed = vibrato ? tables.speed(...vibrato.row) : 0;
      const known = own.filter((n) => n.restart !== null);
      const gate = known.filter((n) => n.restart).length * 2 >= known.length && known.length ? GATE_TIMER : NO_RESTART | releaseBefore(own, shortestRow);
      if (!wave) dropped.add("wave table rows past 255");
      const voice = `${String.fromCharCode(65 + x.chip)}${x.v + 1}`;
      instruments.push({ ad: s.ad, sr: s.sr, wave, pulse, filter, vibrato: speed, vibDelay: speed ? vibrato.delay : 0, gate,
        first: unbroken(own, x.frames) ? s.first : firstWave(s.first), name: `${voice} ${instruments.length + 1}`, voice, uses: 0 });
      keyIndex.set(key, instruments.length);
      return instruments.length;
    });
    const cells = Array.from({ length: rows }, () => [NOTE.REST, 0, 0, 0]);
    let last = 0;
    x.notes.forEach((n, k) => {
      const r = rowAt(n.start);
      if (r < 0 || r >= rows) return;
      const ins = numbers[assign[k]];
      if (ins > 0) instruments[ins - 1].uses++;
      cells[r] = [NOTE.FIRST + Math.min(NOTE.HIGHEST, n.note), ins === last ? 0 : ins, 0, 0];
      last = ins;
      const arpeggio = new Set(kept[assign[k]].loop && [...kept[assign[k]].loop, ...(shapes[k].loop ?? [])]);
      if (!shapes[k].bends?.swells) for (const l of legatoOf(n, rowAt, arpeggio)) if (l.row > r && l.row < rows && cells[l.row][0] === NOTE.REST) cells[l.row] = [NOTE.FIRST + Math.min(NOTE.HIGHEST, l.note), 0, CMD.TIE, TIE_SPEED];
      if (n.end < n.next && n.end - n.start > TRANSIENT_FRAMES) {
        const off = rowAt(n.end + GATE_TIMER);
        if (off > r && off < rows && cells[off][0] === NOTE.REST) cells[off] = [NOTE.OFF, 0, 0, 0];
      }
      const quiet = rowAt(quietFrom(n));
      if (quiet > r && quiet < Math.min(rows, rowAt(n.next)) && cells[quiet][2] === 0) cells[quiet].splice(2, 2, CMD.WAVE, 0);
    });
    if (freeCuts.size) followCutoff(cells, starts, chip, x.notes.map((n, k) => ({ row: rowAt(n.start), free: freeCuts.has(assign[k]) })));
    return cells;
  });
  const changes = placeTempo(channels, tempoCells(timeline, tables));
  const song = layout(channels);
  return { name, author, released, channels: channels.length, tempo, swing: timeline[0].lengths.length > 1 ? timeline[0].lengths : null,
    changes, instruments, tables, ...song, dropped: [...dropped] };
}

const tempoCells = (timeline, tables) => {
  let now = null;
  return timeline.map((row, i) => {
    if (row.lengths.length > 1) {
      if (!row.first && now === String(row.lengths)) return null;
      now = String(row.lengths);
      return [CMD.FUNK, tables.speed(row.lengths[0], row.lengths[1])];
    }
    const next = i + 1 < timeline.length ? timeline[i + 1].at : row.at + row.lengths[0];
    const length = Math.max(MIN_TEMPO, Math.min(MAX_TEMPO, row.steady ? row.lengths[0] : next - row.at));
    if (now === length) return null;
    now = length;
    return [CMD.TEMPO, length];
  });
};

const placeTempo = (channels, cells) => {
  let changes = 0;
  cells.forEach((cell, r) => {
    if (!cell) return;
    const free = channels.find((c) => c[r][2] === 0) ?? channels[0];
    free[r][2] = cell[0];
    free[r][3] = cell[1];
    changes++;
  });
  return changes;
};

const cellsKey = (cells) => cells.map((c) => c.join(".")).join(" ");

const shifted = (cells) => {
  const first = cells.find((c) => c[0] >= NOTE.FIRST && c[0] < NOTE.REST);
  if (!first) return { key: cellsKey(cells), base: 0 };
  const base = first[0];
  return { key: cells.map((c) => (c[0] >= NOTE.FIRST && c[0] < NOTE.REST ? [c[0] - base, ...c.slice(1)] : c).join(".")).join(" "), base };
};

const layoutWith = (channels, length) => {
  const patterns = [];
  const index = new Map();
  const orders = channels.map((cells) => {
    const entries = [];
    let transpose = 0, prev = null, repeat = 0;
    const flush = () => {
      if (prev === null) return;
      if (prev.transpose !== transpose) { entries.push(TRANSPOSE_ZERO + prev.transpose); transpose = prev.transpose; }
      if (repeat > 1) entries.push(REPEAT + ((repeat - 1) & 0x0f));
      entries.push(prev.pattern);
    };
    for (let at = 0; at < cells.length; at += length) {
      const chunk = cells.slice(at, at + length);
      const { key, base } = shifted(chunk);
      let hit = index.get(key), t = 0;
      if (hit) {
        t = base - hit.base;
        if (t < -TRANSPOSE_DOWN || t > TRANSPOSE_UP) hit = null;
      }
      if (!hit) {
        hit = { pattern: patterns.length, base };
        if (!index.has(key)) index.set(key, hit);
        patterns.push(chunk);
        t = 0;
      }
      const entry = { pattern: hit.pattern, transpose: t };
      if (prev && prev.pattern === entry.pattern && prev.transpose === entry.transpose && repeat < REPEAT_MAX) {
        repeat++;
      } else {
        flush();
        prev = entry;
        repeat = 1;
      }
    }
    flush();
    return entries;
  });
  const rowsKept = patterns.reduce((s, p) => s + p.length, 0);
  return { patterns, orders, cost: rowsKept + ORDER_ENTRY_COST * orders.reduce((s, o) => s + o.length, 0) };
};

const layout = (channels) => {
  const fits = PATTERN_LENGTHS.map((l) => layoutWith(channels, l))
    .filter((l) => l.patterns.length <= PATTERN_MAX && l.orders.every((o) => o.length <= ORDER_MAX));
  if (fits.length === 0) throw new ConvertError("the tune is too long for a GoatTracker song: choose a shorter length");
  const best = fits.reduce((a, b) => (b.cost < a.cost ? b : a));
  return { patterns: best.patterns, orders: best.orders };
};

const padded = (s, n) => {
  const b = new Uint8Array(n);
  const bytes = new TextEncoder().encode(String(s).replace(/[^\x20-\x7e]/g, "?"));
  b.set(bytes.subarray(0, n));
  return b;
};

function writeSng(song) {
  const out = [];
  const push = (...xs) => xs.forEach((x) => (typeof x === "number" ? out.push(x & 0xff) : out.push(...x)));
  push(..."GTS5".split("").map((c) => c.charCodeAt(0)));
  push(padded(song.name, NAME_BYTES), padded(song.author, NAME_BYTES), padded(song.released, NAME_BYTES), 1);
  for (const o of song.orders) push(o.length + 1, o, 0xff, 0);
  push(song.instruments.length);
  for (const i of song.instruments) push(i.ad, i.sr, i.wave, i.pulse, i.filter, i.vibrato, i.vibDelay, i.gate, i.first, padded(i.name, INSTRUMENT_NAME));
  for (let t = 0; t < 4; t++) push(song.tables.left[t].length, song.tables.left[t], song.tables.right[t]);
  push(song.patterns.length);
  for (const p of song.patterns) {
    push(p.length + 1);
    p.forEach((c) => push(c));
    push(NOTE.END, 0, 0, 0);
  }
  return Uint8Array.from(out);
}

export function previewSong(song) {
  return writeSng({ ...song, channels: VOICES_A_CHIP, orders: song.orders.slice(0, VOICES_A_CHIP) });
}

function playsSamples(writes) {
  const count = new Uint16Array(REGISTERS_DECODED);
  for (const [reg] of writes) count[reg % REGISTERS_DECODED]++;
  return count.some((n, reg) => n >= (reg === REG.MODE ? DIGI_VOLUME_WRITES : DIGI_VOICE_WRITES));
}

function samplesOf(run) {
  const chips = framesOfCapture(run);
  return chips[0].map((_, f) => chips.some((chip) => playsSamples(chip[f])));
}

export const sampleShare = (run) => {
  const frames = samplesOf(run);
  return frames.filter(Boolean).length / frames.length;
};

export function samplesText(run) {
  const share = sampleShare(run);
  if (share < SAMPLES_HEARD) return "";
  const when = share >= SAMPLES_THROUGHOUT ? "all through this tune" : `in ${Math.max(1, Math.round(share * 100))} % of this tune`;
  return `Samples play ${when}. The song will not have them, so drums, voices or a lead may be missing.`;
}

function simplifications(a, song, run) {
  const out = [];
  if (samplesOf(run).some(Boolean)) out.push("samples (a register written many times a frame) are dropped");
  if (song.instruments.some((i) => !(i.gate & NO_RESTART))) out.push(`hard restarts are GoatTracker's own: gate off ${GATE_TIMER} frames before each note, ADSR ${HR_ADSR}`);
  out.push(`${song.swing ? `swing as funktempo ${song.swing.join("/")}` : `tempo ${song.tempo} (frames a row)`}${song.changes > 1 ? `, with ${song.changes - 1} tempo changes` : ""}; notes off the row grid move to the nearest row`);
  out.push(`instruments: at most ${MAX_INSTRUMENTS_A_VOICE} a voice, each note given the closest; ring and sync detail, filter sweeps and pulse sweeps past their first turn are simplified`);
  const vibrato = a.voices.reduce((k, x) => k + x.notes.filter((n) => n.vibrato).length, 0);
  if (vibrato) out.push(`vibrato: ${vibrato} notes play GoatTracker's own, one speed, depth and delay an instrument`);
  if (a.tracks.length > 1 && song.channels === VOICES_A_CHIP) out.push("the second chip is silent in this sub-tune and is left out");
  if (song.channels > VOICES_A_CHIP) out.push("six voices: a GoatTracker Stereo song; the FM-1 plays voices 1-3 (chip A) and keeps 4-6");
  if (run.dropped) out.push(`${run.dropped} SID writes in a single frame past the capture's room were dropped`);
  if (run.stopped) out.push(`the tune stopped early: ${run.stopped}`);
  song.dropped.forEach((d) => out.push(`dropped: ${d}`));
  return out;
}

function fromFirstNote(timeline, first) {
  if (first < LONG_SILENCE) return timeline;
  const pair = timeline[0].lengths.length;
  const silent = timeline.filter((row) => row.at < first - 1).length;
  const drop = silent - (silent % pair);
  const [start, ...rest] = timeline.slice(drop);
  return start ? [{ ...start, first: true, skipped: start.at }, ...rest] : timeline;
}

export function convert(run, { freqTable: builtIn, name, author, released }) {
  const clock = run.clock;
  const chipFrames = framesOfCapture(run);
  const cents = tuningOf(chipFrames.map(tracksOf), clock, builtIn);
  const tuning = 2 ** (cents / CENTS_AN_OCTAVE);
  const freqTable = builtIn.map((f) => f * tuning);
  const pitch = makePitch(freqTable, clock);
  const a = analyse(chipFrames, { pitch });
  const onsets = a.voices.flatMap((x) => x.notes.map((n) => n.start));
  if (onsets.length === 0) throw new ConvertError("no notes found: the tune is silent, or all digi samples");
  const frames = a.tracks[0].voices[0].length;
  const speed = run.ntsc ? (FRAME_CYCLES.ntsc / clock) / (FRAME_CYCLES.pal / PAL_CLOCK) : 1;
  const segments = segmentsOf(onsets).map((s) => atSpeed(s, speed));
  const timeline = fromFirstNote(rowStarts(segments, frames), Math.min(...onsets));
  const stretch = segments[0].stretch ?? 1;
  const song = buildSong(a, { timeline, clock, freqTable, name, author, released });
  return { song, freqTable, a4Millihz: cents ? Math.round(A4_MILLIHZ * tuning) : 0, stretch, skip: timeline[0].skipped ?? 0, analysis: a, bytes: writeSng(song), notes: simplifications(a, song, run) };
}

export function writesOf(run) {
  return run.calls.flatMap((c) => c.writes.map(([cycle, chip, reg, value]) => [c.start + cycle, chip, reg, value]));
}

export function measure(run, played, { freqTable, stretch, skip }) {
  const pitch = makePitch(freqTable, run.clock);
  const frames = framesOfCapture(run);
  const original = noteLists(frames, pitch).slice(0, VOICES_A_CHIP)
    .map((notes) => notes.map((n) => ({ ...n, frame: Math.round((n.frame - skip) * stretch) })));
  const heard = { ...played, frames: played.frames.slice(0, Math.ceil((frames[0].length - skip) * stretch) + LAG_MAX) };
  return closeness(original, noteLists(framesOfPlayer(heard), makePitch(freqTable, PAL_CLOCK), original.length));
}

export function noteLists(chipFrames, pitch, voices) {
  return analyse(chipFrames, { pitch, voices }).voices.map((x) => x.notes.map((n) => ({ frame: n.start, note: n.note, vibrato: n.vibrato })));
}

export function closeness(a, b, tolerance = 2) {
  const diffs = [];
  a.forEach((va, v) => va.forEach((n) => (b[v] ?? []).forEach((m) => { if (m.note === n.note && Math.abs(m.frame - n.frame) <= LAG_MAX) diffs.push(m.frame - n.frame); })));
  diffs.sort((x, y) => x - y);
  const counts = new Map();
  diffs.forEach((d) => counts.set(d, (counts.get(d) ?? 0) + 1));
  let lag = 0, most = 0;
  counts.forEach((c, d) => { if (c > most) { most = c; lag = d; } });
  return a.map((va, v) => {
    const vb = b[v] ?? [];
    const taken = new Set();
    let matched = 0, offset = 0;
    for (const n of va) {
      let hit = -1;
      for (let j = 0; j < vb.length; j++) {
        if (taken.has(j) || vb[j].note !== n.note) continue;
        const d = Math.abs(vb[j].frame - lag - n.frame);
        if (d <= tolerance && (hit < 0 || d < Math.abs(vb[hit].frame - lag - n.frame))) hit = j;
      }
      if (hit >= 0) { taken.add(hit); matched++; offset += Math.abs(vb[hit].frame - lag - n.frame); }
    }
    const total = Math.max(va.length, vb.length);
    return { original: va.length, converted: vb.length, matched, score: total ? matched / total : 1, timing: matched ? offset / matched : 0, lag };
  });
}

export function frameMatch(a, b, lag, pitch) {
  return a.map((fa, v) => {
    const fb = b[v] ?? [];
    let same = 0, total = 0;
    for (let i = 0; i < fa.length; i++) {
      const g = fb[i + lag];
      if (!g) continue;
      const f = fa[i];
      const heard = audible(f) && (f.ctrl & CTRL.GATE || f.ctrl & CTRL.WAVES);
      if (!heard && !audible(g)) continue;
      total++;
      if ((f.ctrl & (CTRL.WAVES | CTRL.GATE)) === (g.ctrl & (CTRL.WAVES | CTRL.GATE)) && pitch(f.freq) === pitch(g.freq)) same++;
    }
    return total ? same / total : 1;
  });
}
