// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { loadCore } from "./core.js";
import {
  ConvertError, GT2_MAX_INSTRUMENTS, MAX_INSTRUMENTS_A_VOICE, closeness, convert, framesOfCapture, framesOfPlayer,
  makePitch, measure, noteLists, previewSong, sampleShare, samplesText, tracksOf, frameMatch,
} from "./sidconv.js";
import { loadTune } from "./tune.js";

const here = fileURLToPath(new URL(".", import.meta.url));
const root = `${here}../`;
const tune = await loadTune(readFileSync(process.argv[2] ?? `${root}build/wasm-tune/sidou-tune.wasm`));
const core = await loadCore(readFileSync(process.argv[3] ?? `${root}build/wasm-core/sidou-core.wasm`));
const freqTable = core.freqTable();
const SECONDS = 30, FRAMES = SECONDS * 50, EV_ROW = 1, EV_NOTE = 2;
let n = 0;
const test = async (name, fn) => { await fn(); n++; console.log(`ok - ${name}`); };

const STARTER = [
  { tune: "sidou-loop", sng: "assets/songs/sidou-loop.sng", melodic: [0, 1] },
  { tune: "chrome-comet", sng: "assets/songs/chrome-comet.sng", melodic: [0, 1] },
  { tune: "iron-rite", sng: "assets/songs/iron-rite.sng", melodic: [0, 1] },
  { tune: "neon-highway", sng: "assets/songs/neon-highway.sng", melodic: [0, 1] },
  { tune: "paper-lanterns", sng: "assets/songs/paper-lanterns.sng", melodic: [1, 2] },
  { tune: "consultant", sng: "third_party/goattracker2/examples/consultant.sng", melodic: [0, 2] },
  { tune: "dojo", sng: "third_party/goattracker2/examples/dojo.sng", melodic: [0, 1, 2] },
  { tune: "sanction", sng: "third_party/goattracker2/examples/sanction.sng", melodic: [0, 1, 2] },
  { tune: "transylvanian", sng: "third_party/goattracker2/examples/transylvanian.sng", melodic: [0, 2] },
  { tune: "unleash", sng: "third_party/goattracker2/examples/unleash.sng", melodic: [0, 1] },
];

const captureOf = (bytes, seconds = SECONDS, song = 0) => {
  tune.read(bytes);
  return tune.capture({ song, seconds });
};
const converted = new Map();
const conversionOf = (name) => {
  if (!converted.has(name)) {
    const run = captureOf(readFileSync(`${root}assets/starter/${name}.sid`));
    converted.set(name, { run, ...convert(run, { freqTable }) });
  }
  return converted.get(name);
};

const sourceOf = (sng) => {
  core.read(readFileSync(`${root}${sng}`));
  const played = core.frames(FRAMES);
  const rowGaps = [];
  let last = null;
  played.frames.forEach((f, i) => {
    if (f.events[0].flags & EV_ROW) { if (last !== null) rowGaps.push(i - last); last = i; }
  });
  const notes = [0, 1, 2].map((ch) => played.frames.flatMap((f, i) => (f.events[ch].flags & EV_NOTE ? [{ frame: i, note: f.events[ch].note }] : [])));
  return { firstRows: rowGaps.slice(0, 2), notes };
};

const rowsOfSong = (song) => (song.swing ? song.swing : [song.tempo, song.tempo]);

const twins = JSON.parse(readFileSync(`${here}rsid-fixtures.json`, "utf8"));
const PAL_FRAME = 19656, GATE = 1, CONTROLS = [4, 11, 18];
const firstGate = (run) => framesOfCapture(run)[0].findIndex((f) => f.some(([reg, v]) => CONTROLS.includes(reg) && v & GATE));
const movedBy = (run, frames) => ({ ...run, calls: run.calls.map((c) => ({ ...c, start: c.start + frames * PAL_FRAME })) });

for (const t of twins.twins) {
  await test(`an RSID driven by ${t.name} converts to the song its PSID gives`, () => {
    const run = captureOf(Buffer.from(t.rsid, "hex"));
    assert.equal(run.stopped, "");
    const psid = captureOf(readFileSync(`${root}${twins.psid}`));
    const want = convert(movedBy(psid, firstGate(run) - firstGate(psid)), { freqTable });
    const got = convert(run, { freqTable });
    for (const part of ["tempo", "patterns", "orders", "instruments", "tables"]) assert.deepEqual(got.song[part], want.song[part], part);
    assert.equal(got.notes.some((x) => /^samples /.test(x)), /samples/.test(t.name));
  });
}

for (const s of STARTER) {
  await test(`${s.tune}: the row length is the source song's`, () => {
    const { song } = conversionOf(s.tune);
    const { firstRows } = sourceOf(s.sng);
    assert.deepEqual([...rowsOfSong(song)].sort(), [...firstRows].sort());
  });
  await test(`${s.tune}: the melodic voices' notes are the source song's`, () => {
    const { run } = conversionOf(s.tune);
    const inferred = noteLists(framesOfCapture(run), makePitch(freqTable, run.clock));
    const truth = sourceOf(s.sng).notes;
    const c = closeness(truth, inferred);
    for (const v of s.melodic) assert.ok(c[v].score >= 0.95, `voice ${v + 1}: ${c[v].matched} of ${c[v].original} notes`);
  });
}

await test("instruments stay bounded: a handful a voice, within GoatTracker's 63", () => {
  for (const s of STARTER) {
    const { song } = conversionOf(s.tune);
    assert.ok(song.instruments.length <= Math.min(GT2_MAX_INSTRUMENTS, MAX_INSTRUMENTS_A_VOICE * song.channels), `${s.tune}: ${song.instruments.length}`);
  }
});

const playedNotes = (bytes, voices, pitch) => {
  core.read(bytes);
  return noteLists(framesOfPlayer(core.frames(FRAMES)), pitch, voices);
};

for (const s of STARTER) {
  await test(`${s.tune}: the .sng loads in the FM-1's reader and its player plays the original's notes on time`, () => {
    const { run, bytes, song } = conversionOf(s.tune);
    const info = core.read(bytes);
    assert.equal(info.channels, song.channels);
    const pitch = makePitch(freqTable, run.clock);
    const original = noteLists(framesOfCapture(run), pitch);
    const c = closeness(original, playedNotes(bytes, original.length, pitch));
    c.forEach((v, k) => {
      assert.ok(v.score >= 0.97, `voice ${k + 1}: ${v.matched} of ${v.original} notes`);
      assert.ok(v.timing <= 0.1, `voice ${k + 1}: ${v.timing} frames off on average`);
    });
  });
}

await test("the conversion keeps most frames' waveform and pitch", () => {
  for (const name of ["sidou-loop", "dojo", "neon-highway"]) {
    const { run, bytes } = conversionOf(name);
    const pitch = makePitch(freqTable, run.clock);
    const original = noteLists(framesOfCapture(run), pitch);
    core.read(bytes);
    const played = framesOfPlayer(core.frames(FRAMES));
    const { lag } = closeness(original, noteLists(played, pitch, original.length))[0];
    const share = frameMatch(tracksOf(framesOfCapture(run)[0]).voices, tracksOf(played[0]).voices, lag, pitch);
    share.forEach((x, v) => assert.ok(x >= 0.9, `${name} voice ${v + 1}: ${(x * 100).toFixed(0)} %`));
  }
});

await test("swing comes out as funktempo, tempo changes as SET TEMPO on their rows", () => {
  const lanterns = conversionOf("paper-lanterns").song;
  assert.deepEqual(lanterns.swing, [9, 7]);
  const funk = lanterns.patterns.flat().filter((c) => c[2] === 0xe);
  assert.equal(funk.length, 1);
  assert.deepEqual([lanterns.tables.left[3][funk[0][3] - 1], lanterns.tables.right[3][funk[0][3] - 1]], [9, 7]);
  const whip = conversionOf("transylvanian").song;
  const tempos = whip.patterns.flat().filter((c) => c[2] === 0xf).map((c) => c[3]);
  assert.deepEqual([...new Set(tempos)].sort(), [6, 7]);
});

const asm = (origin, program) => {
  const labels = {}, out = [];
  const size = (x) => (typeof x === "number" ? 1 : x.word ? 2 : x.rel ? 1 : 0);
  let at = origin;
  for (const x of program) { if (x.label) labels[x.label] = at; at += size(x); }
  at = origin;
  for (const x of program) {
    if (typeof x === "number") out.push(x);
    else if (x.word) { const v = typeof x.word === "string" ? labels[x.word] : x.word; out.push(v & 0xff, v >> 8); }
    else if (x.rel) out.push((labels[x.rel] - (at + 1)) & 0xff);
    at += size(x);
  }
  return out;
};

const LDA_IMM = 0xa9, STA_ABS = 0x8d, STA_ZP = 0x85, INC_ZP = 0xe6, LDA_ZP = 0xa5, AND_IMM = 0x29, BNE = 0xd0,
  LDX_ZP = 0xa6, LDA_ABS_X = 0xbd, INX = 0xe8, TXA = 0x8a, RTS = 0x60, JMP = 0x4c;
const store = (value, ...addresses) => [LDA_IMM, value, ...addresses.flatMap((a) => [STA_ABS, { word: a }])];

const synthetic = ({ notesA, notesB, digi = false }) => {
  const note = (list, k) => freqTable[list[k]];
  const table = (label, list, part) => [{ label }, ...list.map((_, k) => (part ? note(list, k) >> 8 : note(list, k) & 0xff))];
  const gate = (reg, wave) => [...store(wave, reg), ...store(wave | 1, reg)];
  const code = asm(0x1000, [
    JMP, { word: "init" }, JMP, { word: "play" },
    { label: "init" }, ...store(0x0f, 0xd418, 0xd438), ...store(0x09, 0xd405, 0xd425), ...store(0xf0, 0xd406, 0xd426),
    LDA_IMM, 0, STA_ZP, 0xfb, STA_ZP, 0xfc, RTS,
    { label: "play" }, ...(digi ? [...store(0x0f, 0xd418), ...store(0x08, 0xd418), ...store(0x0f, 0xd418), ...store(0x04, 0xd418)] : []),
    INC_ZP, 0xfb, LDA_ZP, 0xfb, AND_IMM, 0x0f, BNE, { rel: "out" },
    LDX_ZP, 0xfc,
    LDA_ABS_X, { word: "aLo" }, STA_ABS, { word: 0xd400 }, LDA_ABS_X, { word: "aHi" }, STA_ABS, { word: 0xd401 },
    LDA_ABS_X, { word: "bLo" }, STA_ABS, { word: 0xd420 }, LDA_ABS_X, { word: "bHi" }, STA_ABS, { word: 0xd421 },
    ...gate(0xd404, 0x20), ...gate(0xd424, 0x10),
    INX, TXA, AND_IMM, notesA.length - 1, STA_ZP, 0xfc,
    { label: "out" }, RTS,
    ...table("aLo", notesA, 0), ...table("aHi", notesA, 1), ...table("bLo", notesB, 0), ...table("bHi", notesB, 1),
  ]);
  const h = new Uint8Array(0x7c);
  h.set([0x50, 0x53, 0x49, 0x44, 0, 3, 0, 0x7c, 0x10, 0x00, 0x10, 0x00, 0x10, 0x03, 0, 1, 0, 1]);
  h.set(new TextEncoder().encode("TWO CHIPS"), 0x16);
  h[0x77] = 0x14;
  h[0x7a] = 0x42;
  const file = new Uint8Array(h.length + code.length);
  file.set(h);
  file.set(code, h.length);
  return file;
};

const SCALE = [48, 50, 52, 53, 55, 57, 59, 60], FIFTHS = SCALE.map((x) => x + 7);

await test("a 2SID tune becomes a six-voice GoatTracker Stereo song, both chips' notes kept", () => {
  const run = captureOf(synthetic({ notesA: SCALE, notesB: FIFTHS }), 10);
  const c = convert(run, { freqTable });
  assert.equal(c.song.channels, 6);
  assert.equal(core.read(c.bytes).channels, 6);
  const notes = c.analysis.voices.map((v) => v.notes.map((x) => x.note));
  assert.deepEqual(notes[0].slice(0, 8), SCALE);
  assert.deepEqual(notes[3].slice(0, 8), FIFTHS);
  assert.ok(c.notes.some((t) => /six voices/.test(t)));
  const chipA = previewSong(c.song);
  assert.equal(core.read(chipA).channels, 3);
  const pitch = makePitch(freqTable, run.clock);
  const played = noteLists(framesOfPlayer(core.frames(500)), pitch, 3);
  assert.deepEqual(played[0].slice(0, 8).map((x) => x.note), SCALE);
});

await test("fast volume writes are named as dropped digi samples, an ordinary tune is not", () => {
  const digi = convert(captureOf(synthetic({ notesA: SCALE, notesB: SCALE, digi: true }), 4), { freqTable });
  assert.ok(digi.notes.some((t) => /^samples /.test(t)));
  assert.ok(!conversionOf("dojo").notes.some((t) => /digi/.test(t)));
});

const wobbling = ({ notes, frames, held, swing, half, delay }) => {
  const wave = (i) => { const k = (i + half / 2) % (2 * half); return (k < half ? k : 2 * half - k) / half - 0.5; };
  const calls = [];
  notes.forEach((note, k) => {
    for (let i = 0; i < frames; i++) {
      const freq = Math.round(freqTable[note] + (i < delay ? 0 : swing(note) * wave(i - delay)));
      const writes = [[0, 0, 0, freq & 0xff], [4, 0, 1, freq >> 8]];
      if (i === 0) writes.push([8, 0, 5, 0x09], [12, 0, 6, 0xaa], [16, 0, 4, 0x20], [20, 0, 4, 0x21], [24, 0, 24, 0x0f]);
      if (i === held) writes.push([28, 0, 4, 0x20]);
      calls.push({ start: (k * frames + i) * PAL_FRAME, writes });
    }
  });
  return { song: 1, seconds: (notes.length * frames) / 50, clock: 985248, chips: 1, ntsc: false, rsid: false, calls, dropped: 0, stopped: "" };
};

for (const [name, tune] of [
  ["in the release of short notes", { notes: SCALE, frames: 24, held: 3, swing: () => 96, half: 4, delay: 1 }],
  ["as deep as the note is high, after a delay", { notes: [36, 48, 60, 72], frames: 96, held: 80, swing: (n) => freqTable[n] * 0.03, half: 6, delay: 20 }],
  ["in a fast song", { notes: SCALE, frames: 48, held: 40, swing: () => 120, half: 5, delay: 9 }],
]) {
  await test(`vibrato is kept ${name}`, () => {
    const run = wobbling(tune);
    const c = convert(run, { freqTable });
    const pitch = makePitch(freqTable, run.clock);
    core.read(c.bytes);
    const [original] = noteLists(framesOfCapture(run), pitch, 3), [played] = noteLists(framesOfPlayer(core.frames(run.seconds * 50)), pitch, 3);
    assert.deepEqual(played.slice(0, 4).map((n) => n.note), tune.notes.slice(0, 4));
    for (let k = 0; k < tune.notes.length - 1; k++) {
      const want = original[k].vibrato, got = played[k].vibrato;
      assert.ok(want, `note ${k}: found in the original`);
      assert.ok(got, `note ${k}: found in the song`);
      assert.ok(Math.abs(got.half / want.half - 1) < 0.25, `note ${k}: ${got.half} frames a swing, ${want.half} in the original`);
      assert.ok(Math.abs(Math.log2(got.swing / want.swing)) < 0.6, `note ${k}: ${got.swing} deep, ${want.swing} in the original`);
    }
  });
}

const phrase = ({ rowFrames, rows, held = 3, chord = null, restart = false, cutAt = null, routed = () => cutAt !== null }) => {
  const frames = Array.from({ length: Math.ceil(rows * rowFrames) + 8 }, () => []);
  for (let r = 0; r < rows; r++) {
    const at = Math.round(r * rowFrames), next = Math.round((r + 1) * rowFrames), freq = freqTable[SCALE[(r * 5) % SCALE.length]];
    frames[at].push([5, 0x0a], [6, 0xd8], [0, freq & 0xff], [1, freq >> 8], [4, 0x20], [4, 0x21]);
    if (r === 0) frames[at].push([24, 0x1f]);
    if (cutAt) for (let i = at; i < next; i++) frames[i].push([23, routed(r) ? 0xf1 : 0xf0], [22, cutAt(i, i - at)]);
    if (chord) for (let i = at; i < next; i++) { const f = Math.round(freq * 2 ** ((Math.floor((i - at) / 4) % 2 ? chord : 0) / 12)); frames[i].push([0, f & 0xff], [1, f >> 8]); }
    frames[at + held].push([4, 0x20]);
    if (restart) frames[next - 2].push([5, 0x0f], [6, 0x00]);
  }
  const calls = frames.map((f, i) => ({ start: i * PAL_FRAME, writes: f.map(([reg, value], k) => [k * 4, 0, reg, value]) }));
  return { song: 1, seconds: frames.length / 50, clock: 985248, chips: 1, ntsc: false, rsid: false, calls, dropped: 0, stopped: "" };
};
const playedTracks = (c, run) => {
  core.read(c.bytes);
  return tracksOf(framesOfPlayer(core.frames(Math.round(run.seconds * 50)))[0]);
};

await test("a player whose row is not a whole number of frames keeps an even rhythm", () => {
  for (const rowFrames of [5.545, 6.2]) {
    const run = phrase({ rowFrames, rows: 128 });
    const c = convert(run, { freqTable });
    assert.equal(c.song.changes, 1, "one tempo, not a change every few rows");
    core.read(c.bytes);
    const pitch = makePitch(freqTable, run.clock);
    const at = noteLists(framesOfPlayer(core.frames(run.seconds * 50)), pitch, 3)[0].slice(0, 128).map((n) => n.frame);
    const gaps = at.slice(1).map((x, i) => x - at[i]);
    assert.ok(Math.max(...gaps) - Math.min(...gaps) <= 1, `${rowFrames}: gaps ${[...new Set(gaps)]}`);
    assert.ok(Math.abs(gaps.reduce((x, y) => x + y, 0) / gaps.length / rowFrames - 1) < 0.05);
    assert.ok(measure(run, core.frames(Math.round(run.seconds * 50)), c)[0].score > 0.95);
  }
});

await test("a hard restart is written only where the tune has one", () => {
  const releasing = (restart) => {
    const run = phrase({ rowFrames: 6, rows: 64, restart });
    const [voice] = playedTracks(convert(run, { freqTable }), run).voices;
    return voice.slice(60, 300).filter((f) => f.ad === 0x0a && f.sr === 0xd8).length / 240;
  };
  assert.ok(releasing(false) > 0.95, `${releasing(false)} of the frames keep the note's envelope`);
  assert.ok(releasing(true) < 0.8, `${releasing(true)}`);
});

await test("a long sound heard once keeps its own instrument among many short ones", () => {
  const run = phrase({ rowFrames: 6, rows: 200 });
  const at = (r) => run.calls[r * 6].writes;
  const envelope = (r, value) => { at(r).find(([, , reg]) => reg === 5)[3] = value; };
  for (let r = 0; r < 200; r++) envelope(r, (r % 40) * 5);
  const CRASH = 100, CRASH_ROWS = 10;
  for (let r = CRASH; r < CRASH + CRASH_ROWS; r++) for (let i = 0; i < 6; i++) run.calls[r * 6 + i].writes = [];
  run.calls[CRASH * 6].writes = [[0, 0, 5, 0x0c], [4, 0, 6, 0x9f], [8, 0, 1, 0x70], [12, 0, 4, 0x80], [16, 0, 4, 0x81]];
  const [voice] = playedTracks(convert(run, { freqTable }), run).voices;
  const noise = voice.filter((f) => f.ctrl & 0x80).length;
  assert.ok(noise >= 50 && noise <= 70, `${noise} frames of noise`);
});

await test("an NTSC tune plays at its own speed on the FM-1's 50 Hz", () => {
  const NTSC_FRAME = 17095, NTSC_CLOCK = 1022727;
  const pal = phrase({ rowFrames: 6, rows: 128 });
  const run = { ...pal, ntsc: true, clock: NTSC_CLOCK, seconds: (pal.calls.length * NTSC_FRAME) / NTSC_CLOCK, calls: pal.calls.map((c, i) => ({ ...c, start: i * NTSC_FRAME })) };
  const c = convert(run, { freqTable });
  core.read(c.bytes);
  const pitch = makePitch(freqTable, run.clock);
  const at = noteLists(framesOfPlayer(core.frames(Math.round(run.seconds * 50))), pitch, 3)[0].slice(0, 120).map((n) => n.frame);
  const second = (at[at.length - 1] - at[0]) / (at.length - 1) / 50;
  assert.ok(Math.abs(second / ((6 * NTSC_FRAME) / NTSC_CLOCK) - 1) < 0.05, `${second} s a row`);
  assert.ok(measure(run, core.frames(Math.round(run.seconds * 50)), c)[0].score > 0.95);
});

await test("every instrument keeps its waveform when the wave table is short of room", () => {
  for (const name of ["unleash", "neon-highway", "transylvanian"]) {
    const { song } = conversionOf(name);
    song.instruments.forEach((i) => assert.ok(i.wave > 0, `${name}: ${i.name}`));
    assert.ok(!song.dropped.length, `${name}: ${song.dropped}`);
  }
});

await test("a voice the tune switches off falls silent, at once or later in the note", () => {
  for (const off of [5, 20]) {
    const run = phrase({ rowFrames: 32, rows: 24 });
    for (let r = 0; r < 24; r++) run.calls[r * 32 + off].writes.push([32, 0, 4, 0x00]);
    const [voice] = playedTracks(convert(run, { freqTable }), run).voices;
    const heard = voice.slice(64, 704).filter((f) => f.ctrl & 0xf0 && !(f.ctrl & 8)).length / 20;
    assert.ok(Math.abs(heard - off) <= (off < 8 ? 1 : 8), `${heard} frames a note, ${off} in the tune`);
  }
});

await test("a song starts at the first note, not with the tune's silence before it", () => {
  for (const rowFrames of [6, 5.545]) {
    const run = phrase({ rowFrames, rows: 96 }), WAIT = 470;
    const late = { ...run, seconds: run.seconds + WAIT / 50, calls: [...Array.from({ length: WAIT }, (_, i) => ({ start: i * PAL_FRAME, writes: [] })), ...run.calls.map((c) => ({ ...c, start: c.start + WAIT * PAL_FRAME }))] };
    const c = convert(late, { freqTable });
    core.read(c.bytes);
    const played = core.frames(Math.round(late.seconds * 50));
    const [notes] = noteLists(framesOfPlayer(played), makePitch(freqTable, late.clock), 3);
    assert.ok(notes[0].frame < 25, `the first note is at frame ${notes[0].frame}`);
    assert.ok(measure(late, played, c)[0].score > 0.95);
  }
});

const heldPitches = (chipFrames, clock) => tracksOf(chipFrames[0]).voices[0].filter((f, i, v) => i && f.freq && f.ctrl & GATE && f.freq === v[i - 1].freq).map((f) => 1200 * Math.log2(f.freq * clock));

const ringing = ({ freqAt = (f) => f, pulseAt = () => 0x800, cutAt = () => 0x40, voices = [0], rows = 24, frames = 96, held = 2, waveAt = () => 0x40 }) => {
  const all = Array.from({ length: rows * frames }, () => []);
  for (let r = 0; r < rows; r++) for (let i = 0; i < frames; i++) for (const v of voices) {
    const f = Math.round(freqAt(freqTable[SCALE[(r * 5) % SCALE.length] - 12], i, v)), pw = pulseAt(i), at = v * 7, out = all[r * frames + i];
    if (i === 0) out.push([at + 5, 0x00], [at + 6, 0xcf], [at + 4, waveAt(0)]);
    out.push([at, f & 0xff], [at + 1, f >> 8], [at + 2, pw & 0xff], [at + 3, pw >> 8], [22, cutAt(i)], [23, 0xf1], [24, 0x1f]);
    out.push([at + 4, waveAt(i) | (i < held ? GATE : 0)]);
  }
  return { song: 1, seconds: all.length / 50, clock: 985248, chips: 1, ntsc: false, rsid: false, dropped: 0, stopped: "",
    calls: all.map((f, i) => ({ start: i * PAL_FRAME, writes: f.map(([reg, value], k) => [k * 4, 0, reg, value]) })) };
};

const alongside = (run) => {
  const c = convert(run, { freqTable });
  const a = tracksOf(framesOfCapture(run)[0]), b = playedTracks(c, run);
  const starts = (t) => t.voices[0].findIndex((f) => f.rose), lag = starts(b) - starts(a);
  return a.voices.map((v, k) => v.map((x, i) => [x, b.voices[k][i + lag], a.chip[i], b.chip[i + lag]]).slice(8, -40));
};
const shareOf = (pairs, same) => pairs.filter((x) => same(...x)).length / pairs.length;

await test("a note that rings on after its gate keeps its octave jumps and vibrato to the end", () => {
  const swing = [0, 1, 0, -1].flatMap((x) => [x, x]);
  const [bass] = alongside(ringing({ freqAt: (f, i) => f * 2 ** ((i % 12 < 4 ? 1 : 0) + (i > 23 ? swing[i % 8] / 12 : 0)) }));
  const cents = (x, y) => Math.abs(1200 * Math.log2(x.freq / y.freq));
  assert.ok(shareOf(bass, (x, y) => cents(x, y) < 60) > 0.85, `${shareOf(bass, (x, y) => cents(x, y) < 60)}`);
});

await test("a held note's slow arpeggio plays the tune's three notes and no others", () => {
  const semitones = (i) => (i ? [0, 3, 7][Math.floor((i - 1) / 3) % 3] : 0);
  const [bass] = alongside(ringing({ freqAt: (f, i) => f * 2 ** (semitones(i) / 12), held: 93 }));
  const same = shareOf(bass, (x, y) => Math.abs(1200 * Math.log2(x.freq / y.freq)) < 30);
  assert.ok(same > 0.85, `${same}`);
});

const sameWave = (x, y) => (x.ctrl & 0xf0) === (y.ctrl & 0xf0);
const centsApart = (x, y) => Math.abs(1200 * Math.log2(x.freq / y.freq));

await test("a drum's noise goes on falling, and its waveforms go on alternating, to the drum's end", () => {
  const falling = ringing({ frames: 28, rows: 60, waveAt: (i) => (i < 2 ? 0x40 : 0x80), freqAt: (f, i) => (i < 2 ? 0x500 : 0x2000 * 2 ** (-i / 8)) });
  const buzzing = ringing({ frames: 28, rows: 60, waveAt: (i) => (i % 2 ? 0x80 : 0x10), freqAt: (f, i) => (i % 2 ? 0x22d0 : 0x0dd1) });
  for (const [name, run] of Object.entries({ falling, buzzing })) {
    const [drum] = alongside(run);
    const same = shareOf(drum, (x, y) => sameWave(x, y) && centsApart(x, y) < 60);
    assert.ok(same > 0.8, `${name}: ${same}`);
  }
});

await test("a bend of less than a semitone in a short note is played as deep as it is", () => {
  const bend = [0, 0, 20, 42, 18, -8, -36];
  const [bass] = alongside(ringing({ frames: 7, held: 7, rows: 200, freqAt: (f, i) => f / 4 + bend[i] }));
  assert.ok(shareOf(bass, (x, y) => centsApart(x, y) < 12) > 0.7, `${shareOf(bass, (x, y) => centsApart(x, y) < 12)}`);
});

await test("a vibrato that grows through a note grows in the song, and keeps swinging past the program's end", () => {
  const swell = [0];
  for (let i = 1, step = 8; i < 96; i++, step += 2) swell.push(swell[i - 1] + ((i + 2) % 10 < 5 ? 1 : -1) * Math.min(step, 60));
  for (const frames of [42, 96]) {
    const [lead] = alongside(ringing({ frames, held: 7, freqAt: (f, i) => f + swell[i] }));
    const close = shareOf(lead, (x, y) => centsApart(x, y) < 25);
    assert.ok(close > 0.8, `${frames} frames: ${close}`);
  }
});

await test("a control byte GoatTracker reads as a jump does not derail the song", () => {
  const run = ringing({ frames: 12, held: 4, rows: 100, waveAt: () => 0x40 });
  for (let i = 1; i < 12; i++) run.calls[48 * 12 + i].writes = [[0, 0, 4, 0xff]];
  const { instruments, tables } = convert(run, { freqTable }).song;
  assert.ok(instruments.every((x) => tables.left[0][x.wave - 1] !== 0xff), "no wave program opens with a jump");
});

await test("notes that bend each in their own way are not given one bend", () => {
  const ways = [[0, 0, 4, 8, 12, 16, 40], [0, 0, 110, 114, 118, 120, 122], [0, 0, 112, 116, 120, 122, 124]];
  let k = -1;
  const [voice] = alongside(ringing({ frames: 7, held: 7, rows: 210, freqAt: (f, i) => { if (i === 0) k++; return f + ways[k % 3][i]; } }));
  assert.ok(shareOf(voice, (x, y) => centsApart(x, y) < 55) > 0.8, `${shareOf(voice, (x, y) => centsApart(x, y) < 55)}`);
});

await test("a note that swings around a pitch between two notes stays between them", () => {
  const swing = [0, 14, 28, 14, 0, -14, -28, -14];
  const [voice] = alongside(ringing({ frames: 48, held: 7, rows: 40, voices: [0, 1, 2], freqAt: (f, i, v) => (v ? f : f * 2 ** (40 / 1200) + swing[i % 8] * (0.4 + i / 24)) }));
  assert.ok(shareOf(voice, (x, y) => centsApart(x, y) < 15) > 0.7, `${shareOf(voice, (x, y) => centsApart(x, y) < 15)}`);
});

await test("notes that follow each other without a break are not silent between", () => {
  const [bass] = alongside(ringing({ frames: 7, held: 7, rows: 200 }));
  assert.equal(shareOf(bass, (x, y) => (y.ctrl & 0xf0) !== 0 && !(y.ctrl & 8)), 1);
});

await test("the pulse goes on turning between its two ends while a note rings", () => {
  const turn = (i) => { const t = (i + 8) % 32; return 0x600 + 0x40 * (t < 16 ? 16 - t : t - 16); };
  const [bass] = alongside(ringing({ pulseAt: turn }));
  const off = bass.map(([x, y]) => Math.abs(x.pw - y.pw)).sort((x, y) => x - y);
  assert.ok(off[Math.floor(off.length * 0.9)] <= 0x100, `${off[Math.floor(off.length * 0.9)]} off`);
});

await test("a long filter sweep reaches its end", () => {
  const [bass] = alongside(ringing({ cutAt: (i) => Math.max(0, 0x90 - 2 * i) }));
  assert.ok(shareOf(bass, (x, y, f, g) => Math.abs(f.cut - g.cut) <= 6) > 0.9);
});

await test("a voice detuned against another stays detuned", () => {
  const [plain, detuned] = alongside(ringing({ voices: [0, 1], freqAt: (f, i, v) => f + 8 * v }));
  assert.ok(shareOf(plain, (x, y) => Math.abs(x.freq - y.freq) <= 1) > 0.9);
  assert.ok(shareOf(detuned, (x, y) => Math.abs(x.freq - y.freq) <= 1) > 0.9, `${shareOf(detuned, (x, y) => Math.abs(x.freq - y.freq) <= 1)}`);
});

await test("a tune tuned away from 440 Hz converts to a song in the tune's tuning", () => {
  for (const cents of [-36, 35, 48]) {
    const straight = phrase({ rowFrames: 6, rows: 64 });
    const run = { ...straight, clock: straight.clock * 2 ** (cents / 1200) };
    const c = convert(run, { freqTable });
    core.read(c.bytes);
    core.tune(c.a4Millihz);
    core.read(core.write().bytes);
    const played = core.frames(Math.round(run.seconds * 50));
    const want = heldPitches(framesOfCapture(run), run.clock), got = heldPitches(framesOfPlayer(played), 985248);
    const mean = (xs) => xs.reduce((x, y) => x + y, 0) / xs.length;
    assert.ok(Math.abs(mean(want) - mean(got)) < 6, `${cents} cents: ${mean(got) - mean(want)} off`);
    assert.ok(measure(run, played, c)[0].score > 0.95);
  }
  assert.equal(convert(phrase({ rowFrames: 6, rows: 64 }), { freqTable }).a4Millihz, 0);
});

await test("how much of a tune is samples is measured and said in words", () => {
  const quiet = phrase({ rowFrames: 6, rows: 50 });
  assert.equal(sampleShare(quiet), 0);
  assert.equal(samplesText(quiet), "");
  const share = (part) => ({ ...quiet, calls: quiet.calls.map((c, i) => (i < quiet.calls.length * part ? { ...c, writes: [...c.writes, ...[1, 2, 3, 4].map((v) => [60 + v, 0, 24, v])] } : c)) });
  assert.ok(Math.abs(sampleShare(share(0.5)) - 0.5) < 0.05);
  assert.match(samplesText(share(1)), /all through/);
  const throughAVoice = { ...quiet, calls: quiet.calls.map((c) => ({ ...c, writes: [...c.writes, ...Array.from({ length: 40 }, (_, i) => [60 + i * 100, 0, 18, i & 1 ? 0x11 : 0x09])] })) };
  assert.ok(sampleShare(throughAVoice) > 0.95);
  assert.ok(convert(throughAVoice, { freqTable }).notes.some((n) => /samples/.test(n)));
  assert.match(samplesText(share(0.5)), /50 %/);
});

await test("a slow arpeggio goes on to the note's end, and the note lets go when the tune's does", () => {
  const run = phrase({ rowFrames: 16, rows: 48, held: 12, chord: 7 });
  const c = convert(run, { freqTable });
  const pitch = makePitch(freqTable, run.clock);
  const original = tracksOf(framesOfCapture(run)[0]).voices[0], played = playedTracks(c, run).voices[0];
  const { lag } = closeness(noteLists(framesOfCapture(run), pitch), noteLists(framesOfPlayer(core.frames(original.length)), pitch))[0];
  const both = original.map((x, i) => [x, played[i + lag]]).slice(32, 700);
  const share = (same) => both.filter(([x, y]) => same(x, y)).length / both.length;
  assert.ok(share((x, y) => pitch(x.freq) === pitch(y.freq)) > 0.9, `pitch ${share((x, y) => pitch(x.freq) === pitch(y.freq))}`);
  assert.ok(share((x, y) => (x.ctrl & 1) === (y.ctrl & 1)) > 0.9, `gate ${share((x, y) => (x.ctrl & 1) === (y.ctrl & 1))}`);
});

const cutError = (run) => {
  const c = convert(run, { freqTable });
  const a = tracksOf(framesOfCapture(run)[0]).chip, b = playedTracks(c, run).chip;
  const pitch = makePitch(freqTable, run.clock);
  const { lag } = closeness(noteLists(framesOfCapture(run), pitch), noteLists(framesOfPlayer(core.frames(a.length)), pitch))[0];
  const both = a.map((x, i) => [x, b[i + lag]]).slice(30, a.length - 30);
  const off = both.filter(([x]) => x.res & 1).map(([x, y]) => Math.abs(x.cut - y.cut)).sort((x, y) => x - y);
  return { cut: off[Math.floor(off.length * 0.8)], routed: both.filter(([x, y]) => (x.res & 1) === (y.res & 1)).length / both.length };
};

await test("the filter follows the tune: a sweep in each note, a slow sweep across the notes, and notes left unfiltered", () => {
  const sweep = cutError(phrase({ rowFrames: 8, rows: 96, cutAt: (_, k) => 90 - 8 * k }));
  assert.ok(sweep.cut <= 8 && sweep.routed > 0.95, JSON.stringify(sweep));
  const slow = cutError(phrase({ rowFrames: 8, rows: 96, cutAt: (i) => Math.round(60 + 40 * Math.sin(i / 70)) }));
  assert.ok(slow.cut <= 6 && slow.routed > 0.95, JSON.stringify(slow));
  const half = cutError(phrase({ rowFrames: 8, rows: 96, cutAt: () => 50, routed: (r) => r >= 48 }));
  assert.ok(half.cut <= 1 && half.routed > 0.9, JSON.stringify(half));
});

await test("a steady tune gets no vibrato", () => {
  const { song } = convert(wobbling({ notes: SCALE, frames: 24, held: 3, swing: () => 0, half: 4, delay: 1 }), { freqTable });
  assert.ok(song.instruments.every((i) => i.vibrato === 0));
});

await test("a silent tune is refused in words", () => {
  const silent = synthetic({ notesA: SCALE, notesB: SCALE });
  const patched = silent.slice();
  patched.set([JMP, 0x06, 0x10], 0x7c + 3);
  assert.throws(() => convert(captureOf(patched, 2), { freqTable }), (e) => e instanceof ConvertError && /no notes/.test(e.message));
});

await test("the simplifications are listed in words", () => {
  const { notes } = conversionOf("transylvanian");
  assert.ok(notes.some((t) => /hard restart/.test(t)));
  assert.ok(notes.some((t) => /tempo change/.test(t)));
});

console.log(`sidconv: ${n} tests passed`);
