<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [2.5.0] - 2026-12-25

RSID tunes become songs, samples are heard, and the 6581 has its bass.

### Added
- **RSID tunes into songs, on the site.** The Library page's `.sid` converter takes RSID files as it
  takes PSID ones. It runs a small C64 around SIDOU's 6502 for them: the two timer chips, the raster
  interrupt and the KERNAL's interrupt entry and exits, with no Commodore ROM. A tune that needs
  BASIC or another ROM routine is refused with the reason, and digi samples are left out. The
  firmware does not change, and the FM-1 still plays PSID only.
- **Vibrato in converted tunes.** The `.sid` converter, PSID and RSID, gives a song the tune's vibrato;
  it used to play the note at its centre pitch.

### Fixed
- **Converted tunes sound closer to the original**, PSID and RSID: a long sound played once keeps its own
  instrument, a rhythm that is not a whole number of frames a row stays even, an NTSC tune keeps its
  speed, a hard restart is added only where the tune has one, the filter follows the tune, slow
  arpeggios last the whole note, and notes let go when the tune's do. A tune tuned away from 440 Hz (one
  in four) keeps its tuning, where the song was up to half a semitone off. A bass that rings on
  after its key keeps its octave jumps, vibrato and moving pulse, and two voices detuned against each
  other stay so. Drums keep moving to their end, bends smaller than a semitone and vibratos that grow
  are played as they are, and notes that follow each other have no gap between them.
- **A song tuned away from 440 Hz plays in tune.** GoatTracker's packer can tune a song to another A-4,
  and a `.sng` saved with that setting kept it, but SIDOU played it at 440 Hz and said
  `A-4 PITCH NOT PLAYED`. It now plays the tuning, equal to GoatTracker's.
- **Samples in `.sid` tunes are heard.** A tune that plays drums or voices by writing the SID's volume
  thousands of times a second was all but silent when no voice was playing under them. They now play as
  loud as on the real chip, quieter on an 8580 as there: on the FM-1, and on the site's **Play the original**.

### Changed
- **The 6581's low-pass bass gets louder with resonance, as on the chip.** SIDOU's stayed level, so sounds
  with a lot of resonance were up to 1.5 dB thin in the bass. Sounds without resonance, pure band-pass and
  high-pass sounds and the 8580 are unchanged.

## [2.4.0] - 2026-12-25

Songs on a real SID: ASID out over USB.

### Added
- **ASID OUT, on the MIDI page.** While a song plays, SIDOU sends its SID registers over USB as ASID,
  the SysEx messages Elektron made for the SidStation, so a box with a real SID plays the song: its
  mutes, locks, queued entries and the SLAM, DIVE and STUTTER pads included. SIDOU sounds the same with it on or
  off. OFF at power-on. Tested against the specification and in the emulator, not yet with a real
  box.

### Changed
- **SEQ pressed while a song loads is kept.** After NEW or LOAD, SEQ says `LOADING` and the song view
  opens by itself when the song is ready (about four seconds after NEW), where the press used to be lost. Another
  button, or opening another view, takes it back.
- **The FM-1's board support (felucca-bsp) is brought up to `c29b1693`:** two fixes for USB devices
  that did not connect to the FM-1's own port, and a new key scan. fm1-emu is at 0.6.1.

## [2.3.0] - 2026-12-24

DICE's kick and snare go on as the bass, on one voice.

### Changed
- **DICE's BASS+DRUMS lane keeps its bass under the drums.** Each strong beat is now one instrument
  that opens as the kick or the snare for three frames and goes on as the lane's bass, on the root
  under a kick and on a note of the scale under a snare, where the drum used to cut the bass off.
  The first roll writes the two instruments (`KICK+BASS`, `SNR+BASS`) and later rolls use them;
  with no room for them DICE says `PLAIN KIT` and rolls as before. They are plain GoatTracker
  instruments, and RED MOON RITE hears both the hit and the bass.

## [2.2.0] - 2026-12-24

Hold a note and hear each edit: presets, instruments, the ARP helper and a held step's note, waveform and accent.

### Changed
- **Hold a note and turn PRESETS to hear each sound.** Notes held on the keys or over MIDI play
  again on the new sound with a fresh attack, on LIVE, in LAB and wherever PRESETS picks the
  sound, and EDIT + PRESETS replays them on the sound it puts back. Until now a preset change
  silenced them. In INSTR, TRACKER with REC on and STEP (keys 17-27), with the song stopped,
  PRESETS plays the held key again on each instrument it turns to. The idea is dayowe's
  ([#2](https://github.com/dsablic/sidou/pull/2)).
- **Hold a step in STEP and hear what you change.** With the song stopped, the held step plays
  again on each note PRESETS turns to, on each waveform K4 turns to and when ENV switches its
  ACCENT. Holding a step now sounds its waveform SET and its ACCENT too
  (dayowe, [#2](https://github.com/dsablic/sidou/pull/2)).

### Fixed
- **Every turn in TABLE's ARP helper is heard on a held note.** Once an arpeggio in HOLD had played
  to its end, nothing turned was heard until the next key, and at speeds over 1 the waveform never
  changed on a held note. Now the arpeggio plays on from the step turned, setting a loop sets it
  going again, and the waveform changes at once, all without a new attack
  (dayowe, [#2](https://github.com/dsablic/sidou/pull/2)).

## [2.1.2] - 2026-12-23

A save refused because another firmware's data fills the store now says so, on the FM-1 and on the site.

### Fixed
- **A save refused because of another firmware's data says so.** On an FM-1 that ran another
  firmware, such as SiDJ, SIDOU leaves that firmware's data alone and saves nothing until STORE is
  formatted (SETTINGS, STORE, SAVE, SAVE again). But a song's SAVE AS said only
  `SONG: SAVE FAILED`, and the site showed the whole store as free and then failed with an I/O
  error. Now the FM-1 says `STORE FOREIGN: NOT SAVED`, reports no free space, and the site and
  `sidou-sysex` say what to press
  ([#3](https://github.com/dsablic/sidou/issues/3)).

## [2.1.1] - 2026-12-05

Safer installs: one cut off mid-write comes back in UPDATE MODE and OCT- reaches the rescue over it; a pulled LAB sound keeps its name.

### Fixed
- **An install cut off mid-write no longer leaves a half-written SIDOU.** If an install is cut off
  while it rewrites the firmware, SIDOU's first code hands the FM-1 back to the update loader at
  the next start: the screen shows UPDATE MODE and running the installer again finishes the
  install. 464 bytes of flash.
- **OCT- at power-on reaches the rescue mode even over an unfinished install.** With an install
  cut off, holding OCT- while switching on brought back UPDATE MODE instead of the chip's ROM
  boot mode; now the key is read first.
- **A sound pulled into LAB keeps its name after a power cycle.** The sound came back, but LIVE
  showed the preset's name instead of the instrument's (`I05*`); now the name comes back too.

## [2.1.0] - 2026-12-01

For playing live: the next ORDER entry queued on the bar, copy and paste in STEP, a USB keyboard on the FM-1's own port (experimental), an update progress screen, and clearer FX, SCL, GLO and TRACKER.

### Added
- **The next entry, queued on the bar.** On ORDER, while the song plays, PLAY with the cursor on
  another entry queues it: all three voices go to it at the end of the current bar (16 rows, 4 ×
  the rows a beat, on the shown voice's pattern) or at the end of that pattern if it comes first,
  on the exact call the bar ends on, so the beat does not slip, with an external MIDI clock too.
  ORDER marks the playing entry (▶) and the queued one (NEXT); STEP's and TRACKER's headers say
  `NEXT 05` until it starts. A second PLAY on another entry replaces the queue, PLAY on the
  queued or the playing entry stops, and a stop drops the queue. 1,376 bytes of flash.
- **Copy and paste in STEP.** With no step held, ENV copies the shown lane's page of 16 steps
  (`COPIED 16 STEPS`; a short last page copies the steps it has). LFO pastes it onto the shown
  lane and page (`PASTED`, `PASTED 8 STEPS` where the target pattern ends early, `NOTHING COPIED`
  with nothing copied). A step comes with its locks, its ratchet and its SET. EDIT+LFO right
  after a paste undoes it, rows and locks. One copy is kept until power-off.
- **A USB keyboard on the FM-1's own port (experimental).** SETTINGS' new last row, USB, is COMPUTER or
  KEYBOARD. KEYBOARD hosts a class-compliant USB-MIDI keyboard, controller or synth, plugged in
  through a USB-C OTG adapter (USB-C plug, USB-A socket; one with a charging socket powers the
  keyboard, as the FM-1 does not); it plays as any MIDI input, with MIDI learn and its clock. Toasts name the device when it
  connects and say NO MIDI DEVICE, LOW SPEED USB or USB LOST. While a host there is no computer
  over USB; the row is not saved, so every power-on starts as COMPUTER and installs always find
  the FM-1. Not yet proven with a keyboard on a real FM-1: a USB-C dock or hub over a USB-C to
  USB-C cable does not work (it expects a laptop's USB-C negotiation; hardware-test §47).
  felucca-bsp's host, byte for byte (decision 0014); 4,496 bytes of flash.
- **A progress bar on the FM-1 during an update.** The update loader now draws SIDOU's own
  screen: UPDATE MODE while it waits for the installer (also at power-on after an install was
  cut off: run the installer again and it finishes), CHECKING while it reads and checks the
  package (nothing is erased yet), WRITING with a bar and a percent while it writes, and UPDATE
  FAILED with the error code if the installer has to try again. The loader's core stays Felucca
  1.6.1's; SIDOU's glue and screen replace its board file, and the loader builds smaller (`-Oz`)
  to stay within what stock V15 can stage for a first install (`ota.bin` 7,746 of 7,936 bytes;
  decision 0013).

### Changed
- **FX on LIVE is PUNCH while a song plays.** FX is PUNCH wherever the song is in charge: on a
  song view, and now on LIVE while a song plays; with the song stopped it opens LAB's FX page as
  before.
- **SCL's change of effect slot is a large popup.** On every view that does not show the slot
  itself, SCL brings up the popup with the slot and its effect (`MOD SLOT` over `CHORUS`), not the
  small `SLOT MOD` toast that read as a fault. LIVE's band and LAB's FX page already show the
  slot, so they stay quiet; EDIT + SCL (DICE) is unchanged.
- **GLO shows its layer on STEP, TRACKER and ORDER.** While GLO is held or latched, the foot of
  those views shows LIVE's boxes at 2x, **M1 M2 M3 S1 S2 S3**, lit red for a mute and yellow for a
  solo (LIVE's drawing, shared).
- **TRACKER's command is 2x on the bar.** The current row's command (`422`) is drawn at 2x like
  its note and instrument, the bar growing to hold it (three columns wider on a row that has one);
  the other rows keep it small. The row layout, `PAT 04` and the BPM caption are as before. The
  footer's `ORD xx ROW xx` stays at 1x: at 2x its row digits are one more screen window a bar
  step, which took SIDOU LOOP's playing frame to 26.9k instructions against its 26.6k bound
  (design notes); SIDOU LOOP playing is 25.9k (main 25.8k).
- **felucca-bsp `fdd709fd`** (from `18eadadb`): a computer that stops reading SIDOU's USB MIDI
  (no app has the port open) no longer gets a stale burst of notes, clock and frames when an app
  opens it again: what waits is dropped after 50 ms, as Felucca does (`4649f1e`, `7f86288`); a
  USB request right behind a refused one is answered at once instead of after the computer's
  timeout (`3c80360`, felucca-bsp#28). Everything else new upstream (the sliced erase, real-time
  clock out, the USB audio options, the bigger app area, the loader's extra regions, Wi-Fi, NCM)
  is off or not vendored; the update loader stays Felucca 1.6.1's. The image is 1,552 bytes
  smaller (566,068, 13,448 under the ceiling): the flash driver's split erase, which SIDOU never
  calls, left RAMTEXT (44,304 bytes).
- **The emulator is fm1-emu `3e94cf01`** (was `c7e47c4f`), for the emulator gate and the browser
  demo: its core fixes measured on an FM-1 (shifts, flags, pairs, FPU NaNs, testset, rep, the PC
  limits), a strict mode that faults on misaligned accesses as the chip does, faster JIT dispatch.
  The firmware budgets are unchanged, instruction for instruction, and so is every golden; SIDOU
  runs clean under the strict mode. The emulator now starts the audio PLL as the stock boot leaves
  it, so the gate and the site no longer set it themselves.

## [2.0.1] - 2026-11-28

Newer FM-1 screens get their whole setup and show the right colours; the USB audio input shows up on macOS 13 to 15; M-VAVE's V16 is a way back to stock.

### Fixed
- **Newer FM-1 screens show the right colours.** The panel now gets its whole setup at boot, as
  M-VAVE's own firmware sends it (porch, gate, VCOM, the supplies, the frame rate and both gamma
  curves), where SIDOU sent only the reset, the colour format, the scan direction and the
  inversion and left the rest at the panel's power-on values. Newer units showed washed-out
  colours, no reds or a blank screen that way; the first FM-1s look as before. The boot takes no
  longer (found by Felucca 1.8.4, its #339, #338 and #334).
- **The USB audio input shows up on macOS 13 to 15.** Those versions list an FM-1 as an audio
  input only when its USB MIDI interface comes after the audio streaming one; SIDOU now orders
  them so (audio control, audio streaming, MIDI), with felucca-bsp's own switch for it (Felucca
  #67 and #322; thanks to dhilowitz). The endpoints stay as they were.
- **Back to stock with M-VAVE's V16.** The docs and `tools/preflash` (`--stock`, `--v15` still
  works) know V16 (`FM-1_016`) beside V15: over USB from SIDOU with Felucca's installer from 1.8.3
  on, and from ROM boot with MvaveFM1Unbricker's `full-restore`, since `restore` and
  `tools/fm1-unbrick-mac` write V15 only.

## [2.0.0] - 2026-11-18

Chip B renders on the FM-1's second core by default, halving the audio time; PUNCH puts six held effect pads on a playing song; MULTI and WHOLE A really play for a DAW and keyboards; LAB sets a layer's level; the Library page turns a `.sid` tune's instruments into LAB sounds; aftertouch adds vibrato; and two fixes.

### Added
- **PUNCH**: FX on any song view opens a page whose first six note keys are held effect pads for
  the playing song, several at once: **MUTE** (chip A silent, its voices running on), **FILTER
  SLAM** (cutoff to the bottom, resonance up, every voice through the low pass), **PITCH DIVE**
  (every voice slows like a stopped tape, an octave down in half a second), **STUTTER** (the beat
  from the press repeats; let go, the song is exactly where it would have been), **ECHO THROW**
  (the song sent into a delay; let go, the echoes ring on for 4 s before the FX slot is yours
  again) and **CHIP SWAP** (the song on the other SID model). Each is undone when its key is let
  go and nothing is written into the song; the other keys are inert (`KEYS ARE PADS`), and with
  the song stopped the pads wait (`PLAY TO PUNCH`). HOME goes back, the song playing on; its help
  card is PUNCH. STUTTER needs no audio buffer (the player repeats the beat's frames and is
  fast-forwarded back), and every pad held keeps the player's worst block at 44.1 instructions a
  sample (budget 60).
- **MULTI plays four parts from a DAW.** Channels N, N+1 and N+2 are a monophonic part each on
  chip A's voice 1, 2 and 3, each with its own LAB sound: program change 0..3 the presets, 4 the
  instrument's sound as it is (a DICE roll, an edit), 16..31 USER 1..16. Each part has its own
  velocity, pitch bend (the sound's range until RPN 0 sets the channel's), mod wheel and
  aftertouch, and plays its sound's first layer: waveform, envelope, pulse width and PWM,
  tuning, vibrato and the table. Chip A's one filter is channel N's sound's; each part routes
  its own voice as its sound says, and CC 74 and 71 on any chip A channel move it. N+3 plays the
  instrument on chip B, as before. With a song playing, a held note takes its voice from the
  song until it is released. In MULTI the MIDI page shows `CH1` to `CH4` with each channel's
  sound, and ALGORITHM there picks it, in the big popup. Until now chip A's channels were routed
  but silent. A new manual page, [SIDOU from a DAW](docs/manual/daw.md), sets a sequencer up for
  each mode, the clock, USB audio recording and Bluetooth.
- **WHOLE A sounds.** Channel N plays one LAB sound on all three of chip A's voices, the one
  MULTI gives channel N (SAW LEAD at power-on): POLY plays up to three notes, the oldest giving
  way; CHORD plays the note and CHORD 2 and CHORD 3 above it from one key; ARP steps the held
  notes on voice 1 every ARP RATE frames or every 16th of the MIDI clock. Program change on N
  picks the sound as on a MULTI part (0..3, 4, 16..31), and so does a new `CH` row on the MIDI
  page, in the big popup. Notes 0..127 with velocity; bend, wheel, aftertouch and CC 74 and 71
  as on a MULTI part. MULTI's other parts keep their sounds. Until now WHOLE A was routed but
  silent, and its program changes picked GoatTracker instruments.
- **Program changes 16..31 play USER 1..16** on the instrument's channel too (an empty slot
  does nothing).
- **The first DICE roll after power-on says `LAB KEEPS 16 USER SOUNDS`**, once, unless a USER
  sound is kept already; LAB's manual says it in its first lines.
- **Sounds from a `.sid` tune, on the Library page**: after Convert, the instruments the
  conversion found are listed as LAB sounds, each with its voice, the notes that use it, a short
  description and what LAB could not hold (a table cut to LAB's 16 steps, a pulse sweep as a
  triangle PWM, a filter on all three voices). Listen plays one, Keep lists it in this browser
  (16 at most, all as a bank), Edit as text opens it as `sidou-patch/1`, Send to the FM-1 sends it
  as a one-instrument song, and Copy link makes a `#patch=` link. Site only: the wave table
  becomes LAB's table, the envelope, pulse and filter the patch's fields; nothing is uploaded, and
  the original's copyright applies to the sounds. `web/sidsound.test.mjs` round-trips every
  instrument of the ten starter tunes through the patch converter.
- **A layer's level in LAB**: LAYERS' K4 is LEVEL, the edited layer's level, `0` to `100` %
  (ONE OSC: the whole chord's), its card large as it turns; the page shows each layer's level as a
  bar and a number. The audio interrupt scales each voice by its level in the render, about 8
  instructions a sample per chip, inside every audio budget on one core; a layer at 100 % plays
  bit for bit as before. The level is kept in the sound (3 bytes, a sound is 112): USER sounds,
  the unsaved edit, a song's kept LAB sound and `sidou-patch/1` (`level` at the top and in each of
  `layers`) carry it. An older sound, file or patch reads at full level; NRPN 7/20 turns it.

### Changed
- **FX on INSTR opens PUNCH**, as on every song view; ENV and LFO still pull the instrument into
  LAB (at ENVELOPE and MOD).
- **Aftertouch adds vibrato by default**, as the mod wheel does since 1.20: pressing a key
  harder shakes the note on every sound. NRPN 6/3 still picks OFF, PULSE or CUTOFF; it is kept
  with the settings (record version 11: an older record's OFF reads as VIBRATO, any other choice
  is kept). The factory sounds and a patch without `aftertouch` use VIBRATO.
- **Chip B renders on the FM-1's second core**: core 0's audio time halved on the device (with
  SIDOU LOOP and the keys, AVG 31.4 % to 16.6 % of a block, WORST 41.7 % to 29.4 %). A start-up
  self-test checks core 1 first; a unit whose core 1 fails it, misreads, stops answering or faults
  plays on one core with the same sound until power-off. STATUS's fourth page, CORES, shows core 1
  running or why it is off, its jobs, where chip B renders and core 0's audio time; ALGORITHM
  there moves chip B between the cores to compare, and SAVE, SAVE AGAIN restarts to try two cores
  again after a fallback. `SIDOU_CPU2` is on by default; `-DSIDOU_CPU2=OFF` builds the one-core
  image the emulator gate compares against, never a release.
- **LAYERS' K4 FILT is gone from the panel**: which layers go through the filter is FILTER's K3
  VOICES (layer n is voice n), as it always was underneath. NRPN 7/9 still routes the edited
  layer, so a controller mapped to it keeps working.
- EDIT + ARP on LAYERS leaves the layers' levels as they are.
- **The how-to videos on 2.0:** *What's new in 2.0* shows STATUS's CORES page with chip B on
  core 1, PUNCH's pads over SIDOU LOOP, a layer's level on LAYERS, MULTI and WHOLE A played over
  MIDI, and a card for a `.sid` tune's sounds on the Library page; every video is re-rendered on
  2.0.
- **Measured:** the image is 567,540 bytes, 11,976 under its ceiling of 579,516 (1.21.0:
  554,916); RAMTEXT holds 45,920 bytes of its 48 KB. The site's modules: the core 167,274 bytes
  of its 176 KiB, the patch module 85,842 of its 88 KiB, `sidou-tune.wasm` 78,646 of its 96 KiB.

### Fixed
- **A second knob while a popup shows no longer sends a frame over 200 cells**: another knob's
  popup replaces the open one in three bands (name, value, bar), a frame each, instead of redrawing
  all of it at once (211 cells on STEP's GROOVE page with K2 then K1). The new name shows a frame
  before its value.
- **A text song's first row plays at its tempo**: a `sidou-song/1` at a tempo other than 125.3
  BPM played its first row at speed 6 and the song's speeds only from the second row. The song's
  start speed (instrument slot 63's AD, as GoatTracker reads it) now carries the tempo, so row 0
  is one of the song's speed pair; GoatTracker's own player plays the song the same.

## [1.21.0] - 2026-11-17

STEP's new GROOVE page puts the song's swing, Euclidean hits and ratchets on a knob each, heard while the song plays; the Library page turns a `.sid` tune into a song you can edit.

### Added
- **The GROOVE page in STEP**: ALGORITHM past the pattern's last page (`PAGE 1 2 3 4 G`) opens
  it, with no held keys and every turn in the big popup: K1 the song's SWING, K2 the lane's HITS,
  K3 its ROTATE, K4 the RATCHET of the step picked with a step key (a key there picks and toggles
  nothing; PRESETS moves the pick through the lane). The page shows all four, the lane and the
  picked step; its help card is GROOVE.
- **SWING** (GROOVE's K1): the song's swing, STRAIGHT, LIGHT, SHUFFLE or HARD; the song views'
  header says it under the BPM. A song that plays eighths (SIDOU LOOP) swings its eighths, one
  that plays sixteenths its sixteenths (rows of 7 and 5, 8 and 4, 9 and 3 frames at speed 6). It
  is GoatTracker's funktempo on voice 1's rows, so the song swings the same in GoatTracker and from
  any position, a turn is heard within about two beats while it plays, and the BPM stays; a level
  a speed cannot give is refused in the popup. `sidou-song/1` takes it as `"swing"`.
- **EUCLID lanes** (GROOVE's K2 and K3): HITS spreads that many hits evenly over the selected lane
  (Bjorklund's rhythms: E(3,8) `x..x..x.`, E(7,16)), ROTATE turns them. The hits are written as
  the lane's steps, so its note, locks and slides apply and GoatTracker plays them; there is no
  mode to turn off.
- **Ratchets** (GROOVE's K4): the picked step's RATCHET, OFF, x2, x3 or x4, with ticks under the
  step. The step plays a shared copy of its instrument (one for each instrument and count) whose
  wave table gates the note off and on again, so GoatTracker plays it too; with no free instrument
  slot it is refused with a toast (`INSTRUMENTS FULL`). x4 needs rows of 8 frames. The font has
  three tick glyphs (`DD`-`DF`; Live Link's last font code is `DF`).
- **A `.sid` tune into a song** (the site's Library page): drop a PSID tune, choose the sub-tune
  and a length (60 s by default), and SIDOU's own 6502 and PSID environment run it in the browser
  (`sidou-tune.wasm`, its own module, 78,619 bytes with Apple's clang; its budget proposed at
  96 KiB, which `web/tune.test.mjs` checks). Its SID writes become an editable GoatTracker song:
  the row grid and tempo (swing as funktempo, tempo changes as SET TEMPO), notes (arpeggios as
  looping wave tables, held pitch changes as tie notes), up to six instruments a voice clustered
  from their waveform, ADSR, pulse and filter shapes, and patterns shared with repeats and
  transposes; a 2SID tune becomes a six-voice GoatTracker Stereo song. The original and the
  conversion play side by side; the page lists how many of each voice's notes the FM-1's player
  plays on time and what was simplified (hard restarts, digis, vibrato, which plays at its centre
  pitch). Download, send or edit
  it; nothing is uploaded, and a conversion keeps the original's copyright. The site's wasm core
  gains the player frame by frame and a raw SID render for the comparison (166,338 bytes with
  Apple's clang, of its 176 KiB). `web/sidconv.test.mjs` checks tempo and notes against the
  starter pack's source songs and the conversion as the FM-1's player plays it;
  `web/tune.test.mjs` checks the capture against the host build's PSID environment
  (`web/tune-fixtures.json`, `cargo test -p psid-ref --test web_tune`).

### Changed
- **The how-to videos, polished:** paced by their captions' length, at 60 frames a second, the
  caption in a fixed lower third, only finished screen frames, and one loudness for all
  (-16 LUFS). *What's new in 1.21* shows the GROOVE page on SIDOU LOOP and the `.sid` converter;
  every video is re-rendered on 1.21, the ones that show STEP with the page row's `G`.
- **Measured:** the image is 554,916 bytes, 24,600 under its ceiling of 579,516 (1.20.0:
  548,228); RAMTEXT holds 44,880 bytes of its 48 KB. The site's modules: the core 166,355 bytes
  of its 176 KiB, the patch module 85,576 of its 88 KiB, `sidou-tune.wasm` 78,619 of its 96 KiB.

## [1.20.0] - 2026-11-16

Bluetooth keyboards connect to SIDOU and stay paired; RED MOON RITE's art is a file on the FM-1 you can redraw on the site; SCENE opens on DEMO, with SCOPE new and RED MOON RITE fighting to the keys; the mod wheel adds vibrato.

### Added
- **Bluetooth keyboards**: SETTINGS' BLUETOOTH
  is OFF, ON or KEYBOARD. With KEYBOARD, SAVE opens DEVICES, the Bluetooth MIDI devices nearby
  with signal bars; SAVE connects to the chosen one and remembers it, and SIDOU connects to it
  again after a power cycle or when it comes back in range. Its notes, knobs and clock play as
  from USB. Toasts say when it connects and when it is lost (held notes stop). A keyboard that
  asks to pair is paired (Just Works, or a passkey SIDOU shows large for its user to type), and
  the bond is kept, so it connects again encrypted after LOST or a power cycle; one that forgot
  the bond is paired again once; a failed pairing says NEEDS PAIRING. One link at a time: with
  KEYBOARD a computer cannot connect. A 1.9, 1.10 or 1.11 setting reads as it was (the record is
  version 3, with the bond). With RED MOON RITE's art out of the image (above), the image is
  545,908 bytes, 33,608 under the ceiling; RAMTEXT did not change. `SIDOU_BLE_CENTRAL` is gone
  (the central is always built, with pairing), and `-DSIDOU_BLE_FAKE=ON` builds the emulator
  gate's fake-radio image.
- **RED MOON RITE's art is a file on the FM-1**:
  the Library page's **RED MOON RITE art** button (or `sidou-sysex art`, `sidou-sysex send`) sends
  the pictures SCENE's last piece draws, an [art pack](docs/reference/art-pack.md)
  (`assets/art/red-moon-rite.sidart`, 41,037 bytes), which the FM-1 keeps in its store and draws
  from in place. Without it RED MOON RITE plays SIDOU's logo intro: the logo between two drifting
  starfields at three depths, which speed up while notes sound and with the cutoff, and the logo's
  glow sweeps into the colour of what is played (a kick red, a snare yellow, the bass orange, an
  arp green, a hat cyan) and back to its calm purple in silence, with the hint
  `RED MOON RITE ART: LIBRARY`. A pack
  sent later takes over at once; FORMAT erases it with the rest. The browser demo's store starts
  with it. The image is 39,328 bytes smaller (539,904); RAMTEXT did not change; SCENE's state
  holds 1,196 bytes more RAM. SysEx's new refusal 17 is a pack that is not RED MOON RITE's.
- **Your own RED MOON RITE: the site's art pack builder** ([art.html](https://dsablic.github.io/sidou/art.html),
  [the manual](docs/manual/art-packs.md)). It starts from SIDOU's art and shows the twelve slots
  (the fighters armed and unarmed, the flying and the stuck sword, the three skies, the arena, the
  status bar and the stamina blades); each has a template PNG, its frames side by side, to paint
  over. A replaced slot is checked for its size and frame count, reduced to the screen's 16 colours
  with a before and after, built into a pack with the format's rules (byte for byte the host
  builder's: SIDOU's own art comes out as `red-moon-rite.sidart`), checked by the firmware's own
  loader and played by RED MOON RITE's own code in the page. Name it, download the `.sidart`, or
  send it to the FM-1 over Web MIDI. A pack is too big for a link: share the file.
- **SCENE refreshed: SCOPE and DEMO join FIRE, PLASMA and RED MOON RITE; RULE 30, STARS and ANT
  are gone.** SELECT steps DEMO, FIRE, PLASMA, SCOPE, RED MOON RITE, and SCENE opens on DEMO, the logo between starfields. **SCOPE** draws the three
  voices of the chip the keys play, what the tap hears, as glowing oscilloscope traces (green
  for chip A, amber for chip B, a dimmer halo round each), each triggered at its rising crossing
  so a held note stands still. **DEMO** is RED MOON RITE's logo intro as a piece of its own.
  **RED MOON RITE fights to anything played**: a song with SIDOU's drum kit keeps its beats;
  the keys, MIDI, Bluetooth and songs without the kit play it by their notes (a note on chip A
  the left fighter's attack, on chip B the right's; a second note soon after the other's parry,
  its spark and a screen shake by velocity; a chord flares the torches; high notes chop
  overhead, low notes sweep low; a held note sets the pair circling; a fast run is a flurry, a
  long run the spinning attack and the disarm; the cutoff colours the sky as before).
- **A glow around the LAB card that turns**: for the second the card is lit, a halo in the knob's
  colour (three pixels, solid, then dithered fading) surrounds it as well as the name's reverse
  video, in both themes; it is drawn once when the lit card changes and the lists keep their bar.
- **`-DSIDOU_CPU2=ON`**, a build option off by default: chip B's render on the FM-1's second core,
  for the device check; the default image is unchanged and players see nothing.
- *What's new in 1.20*, and every video re-rendered on 1.20, the ones showing SCENE with RED MOON
  RITE's art in the store (a recipe's `art` prerequisite).

### Changed
- **The mod wheel adds vibrato by default**, audible on every sound (CC 1 set the pulse width,
  which only a pulse sound shows). The MIDI page's new **WHEEL** row picks what it moves, VIBRATO,
  PULSE or CUTOFF, the same setting as NRPN 6/2 (a new target starts the wheel at 0); it is kept
  with the settings (record version 10: an older record's PULSE reads as VIBRATO). The factory
  sounds and a patch without `mod_wheel` use VIBRATO. The pulse width keeps its NRPN 0/2 and
  has CC 1 only while WHEEL says PULSE, where the wheel sweeps 128 to 3968 of 4095 (thin, never
  silent) instead of the SID's whole range, which at the bottom silenced a pulse sound.
- **felucca-bsp `18eadadb`** (from `7e09895c`): USB audio packets are sized by the FM-1's crystal
  alone (`d18879b`), and the key scan's rate is a setting, left at 10 kHz (`e36cb7c`). The image
  grew 400 bytes; RAMTEXT did not change.
- **The flash find:** cold code built at `-Oz` where its timing allows (the radio driver's unit,
  the boot's effect set-up, the DAC tables' build, the chip's character with its cutoff lookup
  left at `-O2`, the grid's boxes, six cold UI files), about 9 KB in all, the room pairing took.
  The radio driver at `-Oz` ran the peripheral on the device (§38).
- `app/views.c` split into the menu, STATUS, SETTINGS, MIDI, SONG and popup files.
- CI (`check.yml`) runs the merge check's stages on every branch push, over GitHub's runners.
- **Measured:** the image is 548,228 bytes, 31,288 under its ceiling of 579,516 (1.10.0: 577,152);
  RAMTEXT holds 44,864 bytes of its 48 KB; the site's patch module is 83,921 bytes of its 88 KiB.
- **The second core's image** fits again (547,796 bytes with pairing): its size gate, deferred to
  2.0 on 2026-11-15, is back.

### Fixed
- **SCENE's toasts over RED MOON RITE read again**: its name and the art hint showed as a yellow
  box with no text (big text over the scene drew blank), and a short second line left a white
  block beside it.

## [1.10.0] - 2026-11-14

Whole songs as text for models and coding agents: a `sidou-song/1` is a song a Library page previews, edits and sends; and the sounds LAB kept read back from the FM-1 as patches.

### Added
- **Whole songs as text (`sidou-song/1`).** A model or a coding agent writes a song as sections of
  step-grid strings (a token a row: a note, `-` hold, `.` rest, `!` accent, `~` slide, drum letters
  with the kit), patches as its instruments, a BPM and a play order; the converter lays it out as
  GoatTracker patterns and orderlists in the FM-1's NEW song, equal patterns stored once. It opens
  as a `#song=` link or a paste on the Library page, which previews it, sends it, or opens it in
  the editor; `sidou-sysex song FILE.json` writes the `.sng` and says the BPM that plays. The BPM
  (60 to 250) plays as the nearest of the FM-1's tempos in half-speed steps, and the page and the
  tool say "asked 120, plays 115.7". The instructions for models gain `llms-song.txt` (in
  `llms-full.txt`) and the schema `song.schema.json`.

- **Read the USER sounds over SysEx (read only).** GET of the name `USER SOUNDS` returns the file
  LAB keeps (DIR still never lists it; PUT and DEL still refuse it; an FM-1 with none answers NOT
  FOUND, 16 bytes of flash). The Library page's **USER sounds** button lists U01 to U16 by name
  (empty slots greyed) and opens one as a patch, with a patch's listen, link, edit as text and
  bank or song; `sidou-sysex user-sounds [--out DIR] [--file PATH]` writes one `U01-NAME.json` per
  used slot. Older files (1.0, 1.1 to 1.5, 1.6) read with the missing bytes at their defaults, as
  the firmware reads them.

### Changed
- **The patch wasm's budget is 88 KiB** (the owner, 2026-11-14), for the song converter: 83,921 bytes.
- *What's new in 1.10*, and every video re-rendered on 1.10.

## [1.9.0] - 2026-11-08

Bluetooth MIDI in the one package, OFF until you turn it on, and USB audio on the FM-1's own clock.

### Added
- **Bluetooth MIDI, in the one package.** SIDOU is a Bluetooth MIDI device a Mac, an iPad or a
  phone connects to (`SIDOU XXXX`, no pairing): notes, CCs and clock in, the panel's CCs and
  program changes out as over USB, and a dropped link releases the held notes. SETTINGS' last item, BLUETOOTH, turns it
  on; it is OFF by default, and the setting and SIDOU's address are kept. Bluetooth is no longer
  a separate test build (`SIDOU_BLE` is on by default; `sidou-pack --verify` and
  `tools/preflash` expect it). With BLUETOOTH OFF the radio never starts and the main loop leaves
  it alone: it costs what it cost without Bluetooth to within 4,000 instructions a second, where
  polling the radio every pass had cost 0.6M. Every boot now sets the FM-1's stock power-up (the
  rails, the DC-DC), and STATUS's READY line shows its record. The image is 577,136 bytes of
  579,516.
- *What's new in 1.9*: SIDOU LOOP playing, BLUETOOTH ON in SETTINGS, and cards for connecting
  from a Mac, an iPad or a phone; every video re-rendered on 1.9.

### Changed
- **USB audio packets keep the FM-1's own clock.** felucca-bsp `7e09895c` (from `f8788009`): the
  packets carry 44 frames a millisecond and one more every 8 or 9, the I2S clock's rate, and are
  steered by at most one frame a render, so a host that follows the device's rate closely (iOS's
  Camera) no longer hears a run of short or long packets as a dropout. The recorded samples are
  the same, bit for bit.
- **Bluetooth fits the release ceiling.** The radio driver builds in its own unit at `-Os`
  (felucca-bsp#31's `FM1_IRQ_DEFS 0`), 2,992 bytes smaller, and the image links against `app.ld`
  itself. The test build's 500-byte exception is gone.

## [1.8.0] - 2026-11-07

A sound from a prompt, live tweaks on playing `.sid` tunes, the ACID lane role, felucca-bsp, and USB audio at 44.1 kHz only.

### Added
- **A sound from a prompt.** SIDOU's instructions for language models
  ([docs/prompt-to-patch.md](docs/prompt-to-patch.md), on the site as `llms.txt`) and a text
  format for one LAB sound, `sidou-patch/1` ([the reference](docs/reference/patch-json.md), a JSON
  Schema beside it): named fields in musical units, everything a LAB sound holds, any field left
  out. The Library page reads a pasted patch or a `#patch=` link, checks it with the FM-1's rules
  (the ranges, `lab_sound_valid`, and playing it on both chips), says what is wrong in one line a model
  can fix from, previews it and sends it as a one-instrument song. An existing sound opens as a patch to
  change: each of the sixteen, and any LAB sound in an open song (Patch beside its instrument; a
  USER sound gets there by LAB's REC); the instructions tell a model to change only what it is
  asked. A bank, `sidou-bank/1`, carries up to sixteen patches and a song name, sent as one song
  (the sixteen as a bank make the site's `SIDOU SOUNDS` byte for byte), pasted or by a `#bank=`
  link; `sidou-sysex bank FILE.json` writes it. A STEP pattern, `sidou-step/1`, is one lane of up
  to four pages: notes, the NEW song's drum kit by name, SLIDE, ACCENT and chance, the lane's role,
  and its instrument as a patch or the kit; it becomes the NEW song with that lane written as
  STEP's keys write it, so it opens on STEP and plays (checked, previewed and sent on the Library
  page, or by a `#step=` link). For coding agents ([docs/ai](docs/ai/README.md)): `sidou-sysex
  patch|bank|step FILE.json --out DIR` writes the song and its `.syx` with the same converter,
  and `sidou-sysex send FILE` (macOS) uploads a song, tune or instrument to the FM-1 with the
  stop-and-wait protocol after checking that the port answers as SIDOU, never a firmware package. The
  instructions are a short `llms.txt` with its depth in linked files and all of it in
  `llms-full.txt`, which the page copies; a model's answer ends with two to four things to turn in
  LAB, by LAB's own page and card names. `send` stores a song under the song's own name. One converter, `platform/web/patch_json.c`, in its own wasm (`tools/wasm-patch`) and in
  the host tests; `sidou-sysex patch FILE.json` writes the song and its `.syx`. The firmware is
  unchanged.
- **Bluetooth MIDI, in a test build** (`SIDOU_BLE`, until the device test passes): SIDOU as a
  Bluetooth MIDI device a Mac, an iPad or a phone connects to (no pairing), notes, CCs and clock
  both ways, SETTINGS BLUETOOTH OFF / ON, the setting and SIDOU's address kept. A dropped link
  releases the held notes. Connecting out to a Bluetooth keyboard is the next release's.
- Bluetooth MIDI's measurement build (`-DSIDOU_BLE=ON`, never released): SIDOU with Optimist's
  open stack linked in, both roles, to measure its flash, RAM and RAMTEXT
  ([the 1.8 plan](https://github.com/dsablic/sidou/blob/v1.9.0/docs/plans/2026-11-05-bluetooth-1.8-plan.md)). The default image is unchanged.
  `sidou-pack --verify` now also fails a package whose option record names an option a release
  never records.
- **Live tweaks on a playing `.sid`.** In NOW PLAYING K1 bends the tune's filter cutoff
  (-1024..+1024, 32 a detent), K2 its resonance (-15..+15), K3 picks a voice and K4 gives it
  another waveform (TRI, SAW, PUL or NOI; TUNE'S is its own), the tune's gate, sync, ring and
  test bits kept. Each turn shows the TWEAK popup; a TWEAKED line says what is bent. Back at 0
  each gives the tune its own value at once, and leaving NOW PLAYING, another song or a stop
  gives everything back. EDIT + a knob is still the effect slot's.
- **An ACID lane for DICE.** A lane's role can be ACID (after BASS+DRUMS): DICE writes a bassline
  as on a melodic lane and rolls 1.7's SLIDE and ACCENT locks with it, a slide on about three in
  ten notes followed by a note, an accent on about a third; a new roll clears them where a note
  went. SCENE hears the lane as the bass; an older SIDOU rolls it as a melodic lane.

### Changed
- **felucca-bsp.** SIDOU builds on felucca-bsp's chip and board code (MPL-2.0) byte for byte, in
  place of the copies of Felucca 1.6.1 it carried; the update loader stays Felucca 1.6.1's, by its
  hash. A firmware update's first request is answered even when it comes right behind one of
  SIDOU's own SysEx frames (it was dropped before).
- **USB audio records at 44.1 kHz only.** The 48 kHz choice and its resampler are gone (about 8 KB
  of flash, the owner's call, for Bluetooth): a DAW records at 44.1 kHz, the rate SIDOU plays at.

### Fixed
- **Five of the site's sixteen sounds filter every voice.** PWM STRINGS, 303 BASS, WOBBLE BASS,
  S&H BLIPS and SWEEP PAD filtered voice 1 only, so the notes LAB played on voices 2 and 3 were
  unfiltered; a patch can no longer do that on a one-oscillator sound.
- **A patch is refused as silent only when it is.** The page and `sidou-sysex` play it through
  the song player on both chips instead of estimating, so a classic acid bass (low cutoff, high
  resonance, the filter envelope doing the work) is taken.
- **STEP's held step shows its chance and nothing after it.** With a chance lock on a held step,
  the `95%` beside HELD STEP could be followed by stray characters (whatever the memory held);
  the text now ends at the percent sign.
- **A step that slides and is accented keeps the accent's sustain.** In 1.7 the slide's held SR
  came after the accent, so such a step played at the song's sustain; the accent's cutoff and
  resonance were right.

## [1.7.1] - 2026-11-07

Newer FM-1s, with a UC25HQ80 flash, save and update.

### Fixed
- **Newer FM-1s.** Units sold since late 2026 carry a UC25HQ80 flash (JEDEC `B3 60 14`) instead
  of the Puya P25Q80 (`85 60 14`): the same 1 MiB and the same commands. SIDOU accepted only the
  Puya, so on a newer unit nothing was saved (songs, LAB sounds and settings lasted until
  power-off) and an update from SIDOU was refused. Both parts are accepted now
  ([Felucca#320](https://github.com/hugelton/Felucca/issues/320)).
- **The site's 1.7 deploy.** The site's song core, built by CI's clang, came to 164,811 bytes, over
  its 160 KiB budget (Apple's clang made 161,337); the budget is 176 KiB, the owner's call, and
  the merge check now builds the core in the image as CI does.

## [1.7.0] - 2026-11-05

A step table and two free LFOs in LAB, SLIDE and ACCENT in STEP, an NRPN for every LAB card, and SIDOU's own sounds on the site.

### Added
- **TABLE in LAB.** A sound carries a step table: up to 16 steps, each a waveform and a pitch
  (relative to the key or a fixed note), so many frames a step, played once or looped from a step,
  on every note (on a layered sound, on one layer). REC sends it as the instrument's GoatTracker
  wave program and ENV on INSTR reads a wave program back as a table. A 1.6 sound loads with its table off.
- **Imported table patches keep their table.** `sidou-sysex import` puts the first playing
  oscillator's SidStation table on the LAB sound; the others still play from their song
  instruments, and the report names them.

- **LFO in LAB.** Two free LFOs on MOD's second page (LFO on MOD goes there): triangle, saw up,
  saw down, square or sample and hold, on the pitch, the pulse width, the cutoff or the chip's
  volume, 0.05 to 12.75 Hz, depth -63..+63, drawn side by side. The import maps a SidStation
  patch's vibrato, PWM and filter LFOs onto them. A sound grows to 109 bytes.
- **SLIDE and ACCENT in STEP.** A held step and FX slides into the next note (the gate held
  through the hard restart, a 4-frame glide); a held step and ENV accents it (cutoff, resonance
  and sustain up for its row). They are LOCKs, saved with the song; the site's sounds include a
  303 BASS for them. A song with either loses its locks in a 1.6 SIDOU.
- **SIDOU's sounds on the site.** The Library page lists sixteen original LAB sounds and sends
  them to the FM-1 as one song, `SIDOU SOUNDS`; ENV on INSTR opens each in LAB as made.
- **An NRPN for every LAB card.** FILTER ENV, LAYERS, TABLE and LFO's cards, which had none, are NRPN
  group 7 (7/0..7/19), one a card, its value the card's position: a DAW can automate each.

### Changed
- GoatTracker's player runs from flash: the song's frame is called once a frame, so 6.3 KB of the
  SRAM kept for code every sample needs is free again.

### Fixed
- **The 1.6 videos.** "What's new in 1.6" (layers, FILTER ENV, the layered sound sent to the song
  and pulled back exactly, the import) replaces 1.5's, every video is re-rendered on 1.6 (LAB's
  eight pages, no title cards), and the v1.6.0 release carries them. `tools/readme-check` fails a
  release whose whats-new video names an earlier one.
- An imported SidStation table played each step a frame too long when a step lasted two frames or
  more (GoatTracker holds a delay row one frame past its value).

## [1.6.0] - 2026-11-04

Layered LAB sounds, a filter envelope, and SidStation and MIDIbox SID patch import; the title cards are gone.

### Added
- **LAYERS in LAB.** A sound plays up to three oscillators on one key, one a voice, each with its
  own waveform, envelope, pulse, transpose and detune. ALGORITHM sets how many; K1 picks the
  layer OSC and ENVELOPE edit (their header says `L2`), K2 and K3 its transpose and detune, K4
  its filter routing. A sound grows from 48 to 68 bytes; a 1.5 sound loads as one layer.
- **FILTER ENV in LAB.** An envelope of its own sweeps the cutoff on every note: depth on
  ALGORITHM, attack, decay, sustain and release on the cards, drawn as it plays.
- **`sidou-sysex import`.** An Elektron SidStation or MIDIbox SID V2 bank becomes songs of
  sixteen patches each, every instrument keeping its layered LAB sound to pull into LAB with ENV
  on INSTR, plus a report of what each patch keeps. A SidStation table plays as a GoatTracker
  wave program on its own instruments.
- **Filter metrics against real chips** (host tests): a band-energy distance and a harmonic
  probe; SIDOU's 6581 filter measures inside the spread between real chips.

### Changed
- The help card shows LAB F ENV and LAB LAYERS; LAB's audibility check counts each layer, its
  pitch, sync source and filter routing, and the filter envelope.
- `POPUP_INPUT` is 256 instructions (was 250), for the filter envelope's check on the cutoff.

### Removed
- **The title cards and SETTINGS' CARDS row.** CHIP and SCENE open at once from the menu and
  HOME from the menu returns to LIVE directly; SETTINGS has nine items (KEYS, SOUNDS, ROWS,
  STORE, THEME, REC, SPREAD, SID MODEL, RESET). The image is about 20 KB smaller. The boot's own
  title screen stays. The settings record's byte 1, CARDS until now, is reserved: written as 0
  and ignored on read, so older records still load; the layout and schema version are unchanged.

### Fixed
- `sidou-sysex sid` and `import` make the `--out` folder when it does not exist yet.

## [1.5.0] - 2026-11-02

LAB's song bridge (send a sound to the song, pull one back); a .sid voice lifted into LAB;
chords and time-shared drums from DICE; a popup for every small-print edit, page jumps and INSTR's
pointer summaries; Live Link (the screen mirrored, the buttons and the computer keyboard from a
browser); the site's library, song editor and preview; MIDI controller maps; 8.5 KB of duplicated
code removed.

### Added
- **The site's song editor** ([editor.html](https://dsablic.github.io/sidou/editor.html)): a song
  from a file, the FM-1's current song or one saved on it (or the Library's new **Edit**), its
  instruments (the 25 bytes as INSTR shows them, the name), its four tables (as TABLE shows them,
  each row's meaning in words), a pattern grid (notes typed or played from the computer keyboard,
  INS and DEL that keep the length, rows inserted and deleted, the length, new and removed
  patterns; parameter locks shown and moved with their rows) and the orderlists (entries edited,
  inserted and deleted, the restart position), with undo and redo. Every edit is one of the FM-1's
  own primitives in SIDOU's wasm core, so what it refuses the FM-1 refuses (`SONG FULL` past the
  song's memory or the 64 KiB save, `INVALID EDIT`), and the song it saves is the one the FM-1
  would. The preview plays an instrument from on-screen or computer keys, a pattern on one voice,
  or the song from an orderlist position with SIDOU's own player in an AudioWorklet, resampled from
  44,118 Hz, with the song's chip setup (profile, character, experts, envelopes) and its effect
  slots; nothing sounds before a press. Save to a named file on the FM-1 (an existing one replaced
  only after you confirm) or **Load now** (PUT target 2; the page explains the FM-1's
  SAVE AS FIRST). A GoatTracker Stereo song's voices 4-6 are shown and kept, not edited. The wasm
  core grows by the effect slots and the chip's character and is now built `-Oz`: 160,375 bytes,
  within its 160 KiB budget. ([the manual](docs/manual/editor.md))
- **The site's Live Link page** ([link.html](https://dsablic.github.io/sidou/link.html)): the
  FM-1's screen in the browser, live and pixel for pixel (SIDOU's own `grid.c` and `font.c` in a
  10 KB wasm, `tools/wasm-link`), with the panel's buttons and encoders (hold, drag, wheel, −/+,
  arrow keys) and an octave of note keys; Connect, Start, Stop and Redraw, frames and bytes a
  second; STOP when the tab is closed or hidden, starting again when it comes back; the font and
  palette fetched only when the FM-1's differ, then kept. **Computer keyboard control** (off by
  default): piano keys on two rows (Z S X D C... and Q 2 W 3 E..., GoatTracker-style), arrow keys
  for SELECT and ALGORITHM encoders, Page Up/Down for paging, Enter/Esc/Backspace/Space for buttons
  (SAVE, HOME, ARP, PLAY), Shift for EDIT layers. The device stays the source of truth (PANEL frames
  and MIDI notes); typing in inputs does not send. A reference card shows the whole keymap.
  ([the manual](docs/manual/live-link.md))
- **MIDI controller maps** (docs/manual/controllers.md): ready-made CC maps for 8-knob controllers
  covering LAB's six pages and LIVE, with a printable reference card. The full CC table from
  docs/reference/midi.md and notes on using MIDI learn.
- **FM-1 Live Link, the device's side: a computer mirrors the screen and presses the buttons over
  the USB cable** ([live-link.md](docs/reference/live-link.md), an open protocol for any FM-1
  firmware; the site's Live Link page is its viewer). SysEx on the USB-MIDI port (`F0 7D 46 4D 31 4C`,
  "FM1L"), started only by the host: START (the FM-1 answers its capabilities: the grid, the
  palette, the font's CRC), a heartbeat every 2 s, STOP, and an end by itself 3 s after the last
  heartbeat. While a session runs the FM-1 shows `LINK` in the bottom-left corner. The mirror
  sends the cells the LCD was sent (code, colour, large text's pieces, the scopes' overlays;
  SCENE's pixel art as 4-bit pixels), the newest state of each, in frames of at most 48 bytes that
  give way to SysEx transfers, MIDI out and clock out and stay within 22 KB/s; the font and
  palette on request. A PANEL frame holds and presses buttons and turns encoders (Felucca's ids),
  all let go 500 ms after the last one; the keys stay MIDI notes. The reference decoder is the
  `fm1-live-link` crate (`host/crates/live-link`), which rebuilds the screen pixel for pixel.
- **The site's Library page** ([library.html](https://dsablic.github.io/sidou/library.html)):
  everything in a connected FM-1's store (songs, `.sid` tunes, instruments) with its type, size
  and CRC, and the free space; download, send (an identical file is left alone, a different one
  replaced only after you confirm), rename (the old file stays until the new one is stored),
  delete, and a backup of the whole store as one `.zip` (with a manifest keeping the FM-1's names
  and types) that restores in one go. Any song, from the FM-1 or a file, exports as a `.sng` with
  SIDOU's trailer, as a plain GoatTracker file (with a warning when GoatTracker would read it with
  another channel count), and each instrument as a GoatTracker `.ins` (GTI5). The FM-1's private
  files are never listed, so never touched. The songs go through SIDOU's own C, compiled to
  WebAssembly (`sidou-core.wasm`, 130 KB, `tools/wasm-core` with the build image's clang and
  Rust's linker): it accepts and refuses what the FM-1 does, with the FM-1's messages, and its
  bytes and player output match the host build's exactly (`web/core.test.mjs`). The Songs and
  Songs to MIDI pages stay, linked from it. ([the manual](docs/manual/library.md))
- **LAB's song bridge: send a sound to the song, pull one back.** **REC** in LAB writes the sound
  into the song's lowest free instrument as a plain GoatTracker 2 instrument, a byte at a time
  through the edit queue, so the song plays on (`SENT AS I06 SAW LEAD`); **EDIT + REC** writes it
  over INSTR's instrument (`REPLACE I05? EDIT+REC` first). The waveform, ring, sync, AD, SR and
  pulse width are exact (GoatTracker's hard restart, gate timer 2; an attack of 0 becomes 1); the
  PWM and the filter LFO become loops, the vibrato a calculated speed, the cutoff 8 bits on the
  voice TRACKER shows; ARP opens TABLE's ARP helper on a default chord; one-voice sync, the fine
  tune, the targets and the effect slots stay behind. LAB's hint line says what was approximated
  or left out. On **INSTR**, **ENV**, **LFO** or **FX** pull the instrument into LAB at that page,
  one undo step: a sent, unedited one exactly, kept in a new trailer chunk per instrument
  (`LB01`..`LB3F`, [song-format.md](docs/reference/song-format.md)), any other decoded, the toast
  naming what was approximated (`I01 ~DRUM`). The ARP helper's SAVE now writes through the same
  batch writer. ([controls](docs/reference/controls.md#send-a-lab-sound-to-the-song),
  [LAB](docs/manual/lab.md#send-it-to-the-song-and-pull-one-back))
- **Lift a sound from a `.sid` into LAB.** In NOW PLAYING, REC asks `LIFT WHICH VOICE? 1 2 3`
  (large, note keys 1-3 lit); a key takes that voice's most recent note from a rolling history of
  the tune's registers (its last 64 play calls, 1,728 bytes) and LAB opens with it as
  `LIFTED V2`: waveform, ADSR, pulse width and PWM, filter and vibrato, the toast naming what
  LAB could only approximate (`LIFTED V2 ~SWEEP`). A voice silent lately says `WAITING FOR V2`
  and its next note is taken; REC again or HOME cancels. SAVE keeps the sound as a new USER sound
  under its name, HOME goes back to the tune still playing. Digis are refused (`DIGI: CAN'T
  LIFT`). The capture reads the 6502's writes in the main loop and converts in passes within the
  slice budget; the audio interrupt is unchanged. LAB's pull keeps a wave row of `00`'s first
  waveform and makes PWM or the filter LFO of a run that swings back and forth. Help: PLAYING's
  REC line and the LIFT card for the question ([controls](docs/reference/controls.md#lift-a-sound),
  [manual](docs/manual/sid-tunes.md#5-lift-a-sound)).

- **Chords and time-shared drums from DICE.** A lane's **role** is set in DICE's frame: hold EDIT
  + SCL and turn **PRESETS** (`PRE ROLE` beside the root; the popup says it large): AUTO, DRUMS,
  BASS, BASS+DRUMS, ARP, LEAD, NONE, kept in the song's `SCNE` chunk. DICE on an **ARP** lane writes
  chords (`NEW CHORDS`): each hit a note, the lane's instrument and GoatTracker's `8XX` at one of
  four shared wavetable chord programs (major, minor, sus4, 7: rows `00` and the semitones, a frame
  each, so the instrument's waveform plays every chord), a chord whose tones are in the lane's scale.
  The programs go after the wavetable's last row the first time (17 rows, through the batch writer)
  and are found by their rows after that; with no room the roll says `TABLE FULL`. TRACKER's command
  line names the chord (`CHORD A MIN`). A **BASS+DRUMS** lane gets the NEW song's kit, its KICK and
  SNARE (found by their bytes, else `NO DRUM KIT`), on the rhythm's strong rows and the lane's
  instrument between as the bass: one voice, time-shared, pattern cells only. RED MOON RITE hears a
  BASS+DRUMS voice's kick and snare as drums and its other notes as the bass. GoatTracker plays both
  as SIDOU does. ([controls](docs/reference/controls.md#step),
  [song format](docs/reference/song-format.md))

### Changed
- **INSTR says what its table pointers point to**: beside the WAVE, PULSE and FILTER pointers'
  hex, small, the program's first two words (`SAW` `+0`, `50%` `PWM`, `LP` `40`), and at the
  foot, at 2x, the whole summary of the pointer under the cursor: the waveform and the first
  notes (`PUL +0 +4 +7`), the start width and whether it sweeps (`50% PWM`), the filter's mode,
  cutoff and slide (`LP 40 SLIDE`), `NO PROGRAM` for 00. No trip to TABLE to know what an
  instrument plays. On ATK/DEC and SUS/REL the foot spells the envelope out in the SID's times
  (`A 2MS D 1.5S`, `S 4 R 0.3S`) instead of the field's name.
- **EDIT + SELECT jumps a page on ORDER and TABLE** (12 entries or rows, a screenful), as it
  jumps 8 rows on TRACKER, and **8 on INSTR** (ATK/DEC to 1ST WAVE, then the same character on
  the name's other line). Their help cards say `E+SELECT PAGE`.
- **8.5 KB of duplicated code is gone** with nothing heard or seen changed: the .sid player's voice
  shadow calls the chip's own voice code instead of a copy of it, EDIT + SCL, EDIT + ARP and
  EDIT + LFO share one either-finger mechanism in LAB, STEP and TRACKER, and the views share their
  note names, number and popup text helpers and one CRC-32.
- **The LAB help cards** list REC (to the song) and EDIT + REC (replace) in place of SAVE + K
  (MIDI learn, the same everywhere: MACRO's card keeps it); ENV, LFO and FX share a line (`ENV LFO
  FX LAB`, as LIVE's). INSTR's card has `ENV LFO FX LAB`. LAB's hint line's last phrase ends
  `REC SEND`.
- **Every confirmation is SAVE, then SAVE AGAIN**: SETTINGS' RESET (`RESET?`, the popup `RESET
  ALL?` over `SAVE AGAIN`), a foreign store's format (`FORMAT?`, `WIPE STORE?`), SONG's
  discard and delete questions (`SAVE AGAIN` in the alert colour where NO and YES were) and SIDS'
  question over an unsaved song (now `DISCARD UNSAVED SONG?` and `SAVE AGAIN`, as SONG's LOAD
  asks; its save-first answer is gone, and SAVE discards where ALGORITHM did) no longer need an
  encoder turn. HOME, or moving SELECT off the item, backs out; no encoder confirms, so a spun one
  cannot reset, format, discard or delete. The RESET, STORE, CONFIRM and UNSAVED help cards say so.

### Fixed
- **No effect switches itself on after a power-on.** The last song comes back at power-on with the
  keys' sound and effect slots left as the settings kept them: a song saved with LO-FI on, then
  LO-FI turned off, no longer turns LO-FI (and its noise floor, a faint hiss at rest) back on a few
  seconds after the boot. SONG's LOAD still brings the song's sound and slots, as before.
- **Two value popups named the wrong control**: EDIT + K1-K4 with ARP held on LIVE turns the
  arpeggio but said the effect slot's control (the knob row lights, as without EDIT), and K1 or
  K2 on ORDER's subtune selector or K2 on its restart marker, which change nothing there, said
  LIVE's cutoff or resonance (no popup now). A host test turns every encoder in every view and
  state and checks each opens the popup or is in one table of views that show the value large.
- **A DICE setting turned while a roll is still writing its cells** says `WAITING`; it said
  `SONG FULL`, and the song had room.
- **A pulled sound takes the instrument's name.** INSTR → ENV / LFO / FX kept LAB's old name
  (`SAW LEAD*`), and a send back renamed the instrument after it. LAB now shows the instrument's
  first 12 characters (`I05` for an unnamed one), and a send writes all 12 (it cut them to 10).
- **SEQ while a song loads** (NEW, LOAD, the song coming back after a tune or ABOUT) painted white
  bands over the SONG page for about a second before STEP appeared. It says `LOADING` and the
  screen stays as it is; the song views open once the song is in.
- **A tune's mutes and solos stay the tune's.** A GLO solo set in NOW PLAYING was still on in the
  song after the tune ended (`SOL` in INSTR's header). A tune now starts with every voice on, and
  the song comes back with its own mutes and solos.
- **SEQ after a send lands INSTR on the instrument sent** (or pulled), through STEP or not; STEP
  had set the lane's instrument on the way. STEP sets it again after that, as before.
- **HOME after a pull goes back once.** INSTR → ENV stacked a second LAB over the one the send came
  from, so HOME went INSTR → LAB → LIVE; it goes INSTR → LIVE now.
- **The unsaved-song question names the built-in loop** `SIDOU LOOP`; it said `NEW SONG`.

## [1.1.0] - 2026-10-30

LAB's filter LFO, ARP RATE, MACRO links and peek; the ARP helper's and a held step's auditions;
generative TRACKER, DICE's range, rhythm and a root and scale per lane; knob curves; the
Distortion slot heard, with a popup; REC timing; uploads that wait for quiet; CLOCK OUT's start
fix.

### Changed
- **An upload waits for quiet while a song plays.** A SysEx upload (the Songs page, a `.sid`, a
  `.syx`) used to mute the music for each packet's flash writes, about ten dips a second. Now,
  while a song or a tune plays or a computer records the FM-1's USB audio, the FM-1 writes
  nothing: it holds the packet's ACK, says `UPLOAD WAITS FOR QUIET`, and goes on once the song
  stops (a minute at most, then BUSY). The protocol gains one reply, WAIT (`7D`), sent every two
  seconds while it waits; the Songs page shows "waiting for the FM-1 to be quiet" and keeps
  waiting ([sysex.md](docs/reference/sysex.md#waiting-for-quiet): older senders time out or
  stop at the first WAIT; a tool on a one-second timer is refused BUSY, so stop the song
  first). With only the keys sounding the dips come 250 ms apart, not 100 (four a second); the
  gap is a build option, `SIDOU_SYSEX_GAP_MS`, for the ear check on the device (BUILDING.md).
- **REC from the keys lands where you played.** A key is placed 6.0 ms before the device reads
  it: what you heard lags the player by the output's double buffer (two audio blocks, 5.8 ms,
  less half a block on average by the time the key is read) and the key's debounce (1.5 scan
  frames, 1.65 ms), computed from those constants and measured in the emulator. Both NEAREST and
  OFF use it, K1's and K2's locks too; in OFF a key just past a row's start goes to the row
  before, at row 0 to the last row of the entry that played before it.
- **The emulator is fm1-emu `93cb7ee3`** (was `c1c045fc`), for the emulator gate and the browser
  demo: it models the watchdog and the reset through P33 (fm1-emu #92, our report #65). The
  boot-guard tests now die and reset as the FM-1 does, RAM kept: two crashes, each reset by the
  fault handler, and the third boot asks for UBOOT; the running firmware feeds the watchdog; and,
  with the checklist's hang build (`SIDOU_FM1_DEATH_BUILD`), a hang resets through the watchdog
  8 s after the last feed. The firmware budgets are unchanged, instruction for instruction.
- **The USB tests run on fm1-emu's own USB controller and host** (new at this revision), in place
  of the test crate's model: an independent check of Felucca's `usb.c`. Enumeration, the update's
  step 1, MIDI both ways, SysEx transfers and USB audio at 44.1 and 48 kHz pass on it; what its
  host cannot do is listed in `docs/upstream-reports.md` (row 11). The USB audio cost test
  measures twice: with the SIE answering at once (the firmware's own cost, held to 2.0
  instructions a sample as before) and with fm1-emu's estimated 1 µs round trip (held to 3.0).
- LAB's MOD K4 was the velocity target; that stays on NRPN 6/1.
- A USER sound is 48 bytes (the filter LFO and the macro links); 1.0's 45-byte sounds and its
  unsaved edit load with them off (docs/reference/sound-format.md). The settings record is
  schema 9: it keeps the learned CCs of 1.1's parameters.
- **Knob curves for every parameter whose ear is a ratio.** LAB's PWM HZ walks 32 detents from
  0.05 to 12.75 Hz even in pitch (shown in hundredths below 1 Hz), PWM's depth 32 on a square law,
  VIB HZ 24 from 0.5 to 12.7 Hz, VIB DEPTH 0 and 31 geometric to +-99 cents, VIB DELAY 0 and 23
  from 40 ms to 1.27 s; each effect slot's Amount, A, B and Mix (EDIT + K1-K4, CHIP's slot line,
  LAB's FX page) takes one of three shapes by algorithm and control, chosen by rendering the
  slots (every Mix and a delay's feedback even in dB, CRUSH's rate fine near the top). Stored
  values keep their meaning: presets, USER sounds and songs sound as before, and a value off a
  curve stays until the knob turns, whose first detent goes the way turned. The vibrato's CCs
  (76-78), the slots' CCs (102-116) and a CC learned for these land on the same positions (the
  map's new `walk` curve, docs/reference/midi.md); their NRPNs still set any value. A DAW's
  automation of those CCs recorded against 1.0 lands on the curves' positions now, so it can
  sound different: re-record it, or send the NRPNs for exact values.
  docs/reference/controls.md "Knob curves" lists every curve.

### Added
- **EDIT + K1-K4 says the effect in the large popup.** Turning the selected effect slot's
  Amount, A, B or Mix with EDIT held on LIVE opens the value popup: the effect's name over the
  control's and its value at 2x, `OVERDRIVE` over `DRIVE 91`, with a bar (a slot that is off:
  `DIST OFF` over `AMT 40`). LIVE's knob row shows the slot's controls small; the popup is
  readable at arm's length. The same text everywhere the EDIT layer opens a popup (CHIP's chip
  focus, STATUS, the menu, SCENE), which said `DIST DRIVE` over `91` before.
- **LAB: the filter LFO on FILTER's K4.** The cutoff swings each way by up to 32 of K1's detents
  (a triangle, up first) at the PWM's rate, which OSC's PWM HZ sets and the card shows on its
  name line (`LFO1.3HZ`); the drawing dots the swept band. The first detent on a sound with no
  rate starts it at 1 Hz. CC 31 and NRPN 0/8 reach it (docs/reference/midi.md); a preset loads
  it off, and DICE's rolls leave it off. It is kept with the sound.
- **LAB: macro links, on a sixth page, MACRO.** RES LNK (`-8` to `+8`) makes the resonance follow
  the cutoff (positive: it rises as the filter closes; negative, a squelch, as it opens) and PWM
  LNK makes the PWM's depth follow the pulse width's distance from a square. They belong to the
  sound and act wherever the cutoff or the width moves (LIVE's knobs, LAB's cards, CC 74, the mod
  wheel, the filter LFO), on top of the parameters, which stay as set. Two graphs show them; the
  RESO and PWM cards and LIVE's K2 show what the chip has, and light when K1 moves them. NRPN 0/10
  and 0/11 (MIDI learn reaches them).
- **LAB: hold EDIT and play to peek at A.** The note keys played while EDIT is held sound the
  sound as kept or loaded, for as long as EDIT is down (the header's `A` outlined); letting go
  gives your edit back. A tap of EDIT still compares; any other control during a peek acts on
  the edit. The hint line has `EDIT+KEY PEEK A`.
- **LAB: the arpeggio's RATE on MOD's K4** (`3FR`, `1/16`: LIVE's ARP + K1), dark while ARP is
  off and set all the same. The rate is a parameter of the MIDI map now: CC 28 goes through its
  row, so MIDI learn can rebind it, it has NRPN 0/9 and MIDI out sends it.
- **TABLE's ARP helper is heard before SAVE.** While the helper is open the keys play the draft
  (`HEARING DRAFT` under its name): the current instrument on the cursor's voice from the helper's
  first row, and every turn of an offset, the speed, the loop or the steps is heard at once on a
  held note. HOME closes it with nothing written; SAVE writes the rows as before. The draft is the
  player's (a song_ctl command at a block's start), on that voice only: a playing song keeps its
  own rows on the others.
- **A held STEP step plays its locks.** Holding a step key sounds its note with the step's cutoff,
  resonance, filter mode, route and pulse LOCKs, and a K1-K3 turn on it is heard at once; the locks
  go when the key is let go, and the song's next rows play their own. Chance does not apply to an
  audition; the character LOCKs stay the row's.
- **DICE's range and rhythm on STEP.** With EDIT + SCL held, K2 sets the range (1 OCT, 2 OCT,
  3 OCT, BASS: the lane's octave and the one below) and K4 the rhythm (STRAIGHT, OFFBEAT, 3-3-2,
  FOUR, BROKEN; a drum lane takes the rhythm and ignores the range). The frame now shows all four
  settings at 2x beside their knobs, and the lane's root under them. 2 OCT and STRAIGHT, the
  defaults, roll exactly what 1.0 rolled. The `DICE` chunk grows from 3 to 5 bytes: SIDOU 1.0 still
  reads a 1.1 song's density and scale, and if its EDIT + SCL turns a knob it writes the chunk back
  without the rhythm and the range, which then return to their defaults.
- **Generative play in TRACKER.** EDIT + ARP is MUTATE and EDIT + SCL is DICE (either finger
  first) on the shown voice's pattern, with STEP's settings frame over the window's lower half;
  the same seed rolls the same pattern as STEP. A row whose step has a chance below 100 % shows a
  yellow `%`. With REC on, EDIT + ARP is now MUTATE: ARP alone still writes the key off, when it
  is let go while the song is stopped, so EDIT may land second.
- **A root and a scale per lane.** With EDIT + SCL held a note key sets the selected lane's root
  (in STEP and TRACKER; the roll still comes when SCL is let go), and K3 sets that lane's scale.
  The `DICE` chunk grows to 7 bytes: lanes 2 and 3's scales follow lane 1's, which 1.0 reads.
- **A filter sweep:** EDIT + ENV in STEP and TRACKER writes GoatTracker `C` commands (FILTER
  CUTOFF) every second row of the lane's pattern, up or down, never over a command; it plays in
  GoatTracker as written, and undo steps back a cell at a time.
- **Songs to MIDI reads from the connected FM-1:** `midi.html` has "From the connected FM-1"
  beside the file picker. Connect (Web MIDI with SysEx, in Chrome or Edge; nothing is opened before
  the button), pick the ports, and it lists the current song (SysEx GET, target 2: the song as it
  is now, edits included) and the songs stored on the FM-1 (DIR, then GET of target 0; the `.sid`
  tunes in the store are not listed). The song is read, checked against the length and CRC the
  FM-1 announced, and converted exactly as a picked file. A refusal (BUSY while the song saves or
  loads, a song deleted since the listing, a transfer that arrives damaged) is shown in a sentence.
  `web/sysex.js`'s client gained `get`, tested in `web/sysex.test.mjs` against the simulated device
  (DIR, GET of both targets, every refusal, a damaged transfer) and in `web/check.mjs`'s fake Web MIDI.
- **Wavetable arpeggios in the MIDI export:** a wavetable step with a note (relative to the row's
  note, or a fixed one) that changes the pitch ends the sounding note and starts the next in the same
  tick, so an arpeggio is a run of tied notes and a noise drum sounds the pitch it plays. Checked
  against GoatTracker's packed player: the fixtures (`host/crates/gt2-ref/tests/midi_walk.rs`) now
  also hold each voice's frequency register as table notes, and `web/songmidi.test.mjs` compares
  the pitch of every note on 123,000 calls of the showcase songs, SIDOU LOOP and GoatTracker's
  examples (27 calls differ, all where a slide or tone portamento ends on a table note). Vibrato,
  slides and tone portamento are still not followed. SIDOU's `TRKB` chunk (a second chip's tracks)
  is reserved and nothing writes it, so there is nothing of it to export.

### Fixed
- **The distortions are heard on a played note.** The Distortion slot's algorithms are made
  for a SID voice at a quarter of full scale, but the chip gives the slot about 12 dB less
  (SAW LEAD's A4 peaks at -23 dBFS). Turned with EDIT + K1 from the bottom to the top on one
  note, TAPE's Amount did nothing you could hear; OVERDRIVE's and FUZZ's were mostly volume
  knobs (+14.5 and +13.3 dB louder, little clipping); CRUSH's top chopped the note into bursts;
  LO-FI's hum and noise drowned it. The slot now lifts its input x4 into the algorithms and
  lowers the wet signal as much again: TAPE saturates, OVERDRIVE and FUZZ clip at +4.0 and
  +1.8 dB, CRUSH's top plays a 4-bit note, the hum and noise sit under it. The same settings
  sound more driven than in 1.0 (a chord or a song through the slot, louder than one note,
  more so). Modulation and FX were heard end to end already, and the knob curves of 1.1 were
  not the cause: 1.0 measured the same (`emu-gate/tests/fx_knobs.rs`).
- **The settings were sometimes not saved after two failed writes in a row.** A flash program
  error while saving the unsaved LAB edit, twice in a row, left the settings record marked as
  saved though it was not on flash; it is now written again at the next debounce.
- TRACKER: EDIT + LFO (undo) works whichever finger lands first, as EDIT + ARP does. With REC on and
  the song stopped, LFO alone now writes its rest when it is let go (or as soon as another control
  is used; at once while REC records), so LFO a few milliseconds before EDIT no longer loses the undo.
- LAB and STEP: EDIT + ARP and EDIT + LFO are their chords whichever finger lands first, as
  EDIT + SCL is. ARP a few milliseconds before EDIT varies LAB's page or MUTATEs STEP's lane (on
  STEP, ARP alone now switches the lane's gate when it is let go, so the chord leaves the gate as
  it was); LFO first undoes (in LAB it shows MOD on the way, which is harmless).
- LAB: EDIT + SCL rolls the voice whichever finger lands first. SCL a few milliseconds before
  EDIT (two fingers pressed together) used to select the next effect slot and lose the roll; SCL
  alone now waits for EDIT and selects the slot when it is let go, or as soon as another control
  is used.
- The Songs page waits and sends again when the FM-1 answers a transfer with NAK BUSY, instead
  of giving up: it shows that the FM-1 is tidying its store, waits 1, 2, 4 and then 5 seconds
  between tries for about a minute, and sends the whole PUT again. Other refusals still stop the
  transfer. `sidou-sysex` only writes `.syx` files, so it has no sender to change.
- CLOCK OUT: PLAY alone after a stop part way through sends a start (`FA`), as the song starts
  again (from the song views' position). It used to send the stopped place's song position and a continue (`F2`, `FB`),
  so a synced sequencer carried on from there while the FM-1 started again, and the FM-1's
  clocks then paused for as long as it had been since the play before. Clock out read the call
  count before the audio interrupt had taken the PLAY; it now asks song control whether the
  last start was a play or a continue, and counts no calls until the play is taken. EDIT + PLAY
  still sends the song position and continue.
- CLOCK OUT: a start, stop or continue that came while a SysEx reply filled the USB ring was
  lost. A reply now leaves the ring's last four packets to clock out, and clock out waits for
  room instead of handing USB a packet it would drop.

## [1.0.0] - 2026-10-29

LAB, a view for shaping one sound and keeping it as one of sixteen USER sounds, DICE's density and
scale, dense `.sid` players on time, the ARP helper's waveform, 2x text on TABLE and STEP, and the
store's health on STATUS.

### Added
- **LAB, a view to shape one sound and keep it**. Five pages, OSC, ENVELOPE,
  FILTER, MOD and FX, each with four cards on K1 to K4 and a drawing of what they do (the pulse's
  width, the envelope, the filter's curve, the modulation, the effect slot); ALGORITHM is the
  page's choice (the waveform, the envelope mode, the filter mode, the arpeggio, the slot's
  algorithm). It opens from the menu (after SONG) and from LIVE with ENV, LFO or FX; HOME goes back
  to LIVE. A slot's algorithm OFF on the FX page bypasses it. SAVE held with a knob learns that
  card's parameter for MIDI; every page has a help card
  ([shape a sound in LAB](docs/manual/lab.md)).
- **Keep it, name it, undo it.** SAVE keeps the sound as one of sixteen **USER sounds** (`LAB 01`
  and on, in the lowest free slot, or in place for a USER sound); EDIT + SAVE opens a name page
  (the keys type A to Z and a space). Tapping EDIT compares the sound as kept (A) with the edit
  (B); EDIT + LFO undoes, sixteen steps; EDIT + PRESETS goes back to the sound as kept. EDIT + ARP
  varies the page and EDIT + SCL rolls the voice, and neither result is ever silent (an estimate of
  a C4 held for 500 ms) or the same as the one before.
- **USER sounds in PRESETS.** PRESETS clockwise from DICE plays the USER sounds (`U01` to `U16`,
  empty slots skipped); a USER sound loads as a preset, with its three effect slots and its name,
  and its edits come back when it is loaded again. A MIDI program change knows the built-ins only.
- **The store and MIDI:** the sixteen sounds are one private store file (`USER SOUNDS`, type 4,
  rewritten whole a keep at a time; a power cut leaves the old file or the new; SAVE AS and SysEx
  refuse its name and no list shows it) and the unsaved edit is one more key. The settings record
  is schema 8; old records load as before. The PWM depth, PWM rate and fine tune are MIDI
  parameters (NRPN, no CC).
- **DICE's settings on STEP:** with EDIT + SCL held, K1 sets the density (SPARSE, LIGHT, MEDIUM,
  BUSY, FULL: how many steps get a note) and K3 the scale (MIN PENT, MAJ PENT, MINOR, MAJOR,
  DORIAN, CHROMATIC); the frame shows both at 2x while SCL is held. Letting go of SCL with no
  knob turned rolls, as before, now at the release; MUTATE keeps to the chosen scale. The
  settings are saved with the song in SIDOU's `DICE` chunk (GoatTracker skips it), and a song
  with none rolls exactly as before (MEDIUM, MIN PENT). STEP's help card gained SCL+K1 and
  SCL+K3 where PLAY and KEYS 17+ were. EDIT + SCL is the same chord whichever finger lands
  first: SCL a few milliseconds before EDIT no longer selects the next effect slot and leaves K1
  to the EDIT layer's effect knob (SCL alone on STEP selects the slot when it is let go).
- **The ARP helper's waveform:** PRESETS in TABLE's ARP helper chooses the waveform the rows
  carry (TRI, SAW, PULSE, NOISE and the combined ones), shown on the helper's page; the rows stay
  plain GoatTracker 2 wavetable rows, and the host test plays each waveform in GoatTracker's own
  player.
- **Store health on STATUS:** the bottom row shows `STORE ERR n` (flash errors since boot) and, when
  the store retired sectors for the session, `RETIRED n ERR n`; nothing while it is healthy.

### Changed
- **ENV, LFO and FX open LAB.** On LIVE, ENV
  toggled the chip model and cycled the effect, FX stepped the next algorithm, and LFO did
  nothing. They open LAB at ENVELOPE, MOD and FX now, and do nothing outside LIVE and LAB. The chip model is ALGORITHM on
  LIVE's TONE page (or CC 25), the next algorithm is ALGORITHM on a slot's page, and an effect is
  bypassed by turning its algorithm to OFF. The first-run tour's `PRESS ENV` now opens LAB.
- **Readable small text on TABLE and STEP:** TABLE's meaning line is at 2x for every table (the
  PULSE, FILTER and SPEED words are shorter), and STEP's step ruler and each lane's note,
  instrument and gate line (`C-3 I01 STAC`) are at 2x. The greyed chip B lane (`CHIP B IN M5`)
  made room for it.

### Fixed
- **A failed background settings save is retried:** a program error after the store took the
  settings (or the unsaved LAB edit) was never noticed; both are now written again at the next
  debounce, and the second failure in a row shows `STORE ERROR: NOT SAVED` once.
- **Dense `.sid` players write on time:** a block of the audio now renders in up to 23 parts, not
  15, so a player that writes 23-26 times within 16-19 samples (Thomkat, Kill Me, The Last Ninja)
  no longer has writes land at the end of their 128-sample block (up to 2.9 ms late). LATE on
  STATUS stays at 0 for them; Sound Test, with a write about every sample for a whole frame, still
  shows some. No memory and no audible change elsewhere.
- **A sound edit no longer asks about the song before a tune:** a PRESETS change or a knob on
  LIVE or in LAB made SIDS ask `SONG NOT SAVED` before playing a tune, even on the built-in loop,
  and its discard lost the sound too (the song's file put its own back when the tune ended). Only
  the song's own edits (patterns, tables, instruments, its settings) ask now, and the keys' sound,
  effect slots, MIDI and chip A's setup stay as they are across the tune.

## [0.5.0] - 2026-10-25

`.sid` playback: SIDOU's own 6502 plays PSID tunes on the chips, each write timed to its cycle,
from the store (SIDS and NOW PLAYING); tunes go on over SysEx, with an openly licensed starter
pack; STATUS, at 2x on three pages, shows the 6502's share of the CPU.

### Added
- **`.sid` playback:** PSID tunes (one or two SID chips, PAL or NTSC, up to 65,536 bytes) play on
  the FM-1 from the store. SIDOU's own 6502 runs a frame ahead of the audio in the main loop and
  stamps each SID write with its cycle; the audio interrupt places it at that cycle, so the timing
  is exact (and the tune never makes the audio wait). OSC3 and ENV3 reads see the chip's real
  voices (a shadow of them), as on a C64. Every GoatTracker 2 example and SIDOU song plays sample for
  sample the same as the host's reference, and the 6502 itself matches Tom Harte's and Klaus
  Dormann's tests. RSID tunes and MUS files are refused by name, never played wrongly
  ([docs/reference/psid.md](docs/reference/psid.md)).
- **SIDS and NOW PLAYING:** the menu's SIDS (after SONG) lists the tunes on the store by name,
  eight a page; ALGORITHM or SAVE plays one and opens NOW PLAYING: title, author, year, the song
  (ALGORITHM changes it), the time, PAL or NTSC, each chip's model and the three voices with envelope
  bars. PLAY stops, EDIT + PLAY pauses; GLO mutes and solos the voices on the chip; MIDI start, stop
  (pauses) and continue follow. A tune takes the song's memory: with unsaved changes SIDS asks first
  (SAVE, discard or cancel), and the song comes back when the tune ends. The keys play chip B under a
  1SID tune.
- **SETTINGS → SID MODEL:** AUTO plays each tune on the chip model its file names, KEYS on the chip
  the keys play, with its profile and character.
- **`.sid` files on the store, over SysEx:** a tune goes in as a SysEx `PUT` of type 2, checked at its
  first data message before anything is written, over USB-MIDI or the TRS jack. `sidou-sysex sid`
  makes the `.syx`, with the same parser as the FM-1 and the same refusals
  ([the manual](docs/manual/sid-tunes.md)); `--pack` makes one upload of a whole set.
- **A starter pack:** eleven openly licensed tunes (five of SIDOU's songs and six of GoatTracker's
  example songs), in `assets/starter`, each with a note on its licence and source
  ([LICENSING.md](LICENSING.md#the-starter-pack)).
- **STATUS shows the 6502:** while a tune is loaded, STATUS's rows are the 6502's state, cycles a
  second, its share of the CPU and the ticks a thousand cycles took (timed with TIMER4), overruns,
  late writes, the voice shadow and a third SID's dropped writes. The flash day's checklist and its
  decision rule are in [docs/hardware-test.md](docs/hardware-test.md), section 21.

### Changed
- **STATUS is readable:** it draws at 2× on three pages that SELECT turns (`1/3` in the title): the
  knobs (the 6502's rows while a `.sid` tune is loaded), the chip, preset, octave and notes, the
  effect slots. Its help card names SELECT.
- MENU: SIDS comes after SONG, so PRE and OCTAVE each move down one item.
- The store holds `.sid` tunes beside songs (file type 2); a tune and the song share the song's
  memory, so the song views say `SID PLAYING: STOP TO EDIT` while one plays.

## [0.4.0] - 2026-10-25

A SID drum kit and digi drums, generative STEP (chance per step, MUTATE, DICE), recording over the
USB cable, the button LEDs in two levels, an ARP helper in TABLE, SETTINGS -> RESET, and songs to
MIDI on the site.

### Added
- **Songs to MIDI, on the site:** `midi.html` turns a GoatTracker 2 `.sng` (dropped or chosen, or
  one of the four showcase songs) into a Standard MIDI File in the browser: a track and a MIDI
  channel a voice (six for a GoatTracker Stereo song), one pass to the orderlist's loop point,
  the notes where GoatTracker's player puts them: speed, funktempo, `F` and `E` commands,
  repeats, transposes, key offs and gate timers, legato and tone portamento as tied notes. One
  constant tempo and a tick that is a twentieth of a player call, so every start and end lands on
  a whole tick. The notes are the rows' (wavetable arpeggios, vibrato and slides are not
  followed), which the page says. `web/songmidi.test.mjs` compares every note's start, end and pitch
  with GoatTracker 2.77's packed player on the showcase songs, SIDOU LOOP and GoatTracker's
  examples (19,853 runs of the gate; fixtures made by `host/crates/gt2-ref/tests/midi_walk.rs`).
- **Generative play in STEP:** a held step plus ALGORITHM sets the step's **chance** to play on each
  pass (100 % down to 0, a lock in the LOCK chunk, parameter 9; GoatTracker plays the step always);
  the roll is seeded and made by the main loop a row ahead, so the audio interrupt only drops the
  note of a step that lost it. **EDIT + ARP is MUTATE** (two small changes to the lane's pattern:
  a note nudged within the scale or taken away, or a ghost step added) and **EDIT + SCL is DICE**
  (a new pattern for the lane, minor pentatonic notes on the eighth grid, or on the sixteenths for
  a SCNE drum lane): ordinary cell edits, plain GoatTracker 2 data.
- **The button LEDs show more, in two levels:** the hardware's dim glow means set or available,
  full light active now. ARP is dim while on and flashes on each arpeggio step (once a cycle at
  1-2 frames a step); PLAY is lit on each beat and dim between while the song plays; REC is dim
  while armed, blinks through the count-in and is lit while recording; SAVE blinks while a
  question waits for it. With GLO held or latched, note keys 1-6 show the voices (lit sounding,
  dark muted, blinking solo), and in STEP the 16 step keys show the page (lit a note, dim an
  empty step) with the playhead's key flicking as it moves.
- **An ARP helper on TABLE's WAVE table:** press ARP on an arpeggio's first row (or a blank one)
  and set its steps as semitone offsets (SELECT, K1 octave, K2 semitone), the number of steps
  (ALGORITHM), the speed (K3) and the loop step or HOLD (K4); SAVE writes plain GoatTracker 2
  wavetable rows, and rows written by it or by hand in the same shape open as the arpeggio. No new
  engine; GoatTracker's own packed player plays the rows as the helper says (a host test).
- **SETTINGS → RESET:** one reset for everything that is not a song. ALGORITHM clockwise asks
  (RESET?), SAVE alone does it: every preset's edits and all the saved settings go back to
  factory and are stored at once (toast RESET AND SAVED). Songs, USER chip profiles and MIDI learn mappings stay;
  HOME or moving away cancels with nothing written. Before, the only whole reset was a STORE
  format, which erased the songs too.
- **A SID drum kit:** a NEW song holds eight drums on the chip's own voices after its lead and
  bass, as instruments 03-0A: KICK, SNARE, CL HAT, OP HAT, CLAP, TOM LO, TOM HI and RIM. They
  are plain GoatTracker 2 instruments and table rows (a falling triangle for the kick and the
  toms, a tonal attack and noise for the snare, short and long noise for the hats, three noise
  bursts for the clap), so a song made with them plays the same in GoatTracker; each was tuned
  by rendering it on both chip models, and the kick keeps its weight on the 8580. Each drum
  sounds one frame (20 ms) after its row, every hit alike (its first frame resets the
  oscillator), with an 8 ms attack, and fades the same held or staccato (at tempo 5 and up);
  its instrument's SR is `00` and a wavetable `F6` row (command 6, sustain/release) sets its
  release in its second or third frame, which keeps the chip's ADSR delay bug from holding the
  hit back 33 ms. STEP's and
  TRACKER's PRESETS popup names the instrument (`03 KICK`), so a lane's drum is picked by name.
  Decision record 0009.
- **Digi drums:** short 4-bit samples (KICK, SNARE, CLAP, HAT) played through chip A's output
  as a C64 tune plays them through the 6581's volume register, at about 8.8 kHz, from the
  sample of their note, one at a time. A new `DIGI` chunk in SIDOU's trailer marks the
  instruments that play them; GoatTracker skips it and plays the instruments' own GT2 content
  instead, so a song with digi drums still opens and plays there. A NEW song has them as
  instruments 0B-0E (`DG KICK`, `DG SNARE`, `DG CLAP`, `DG HAT`), copies of the chip kit's drums;
  while a digi drum plays, its voice's own sound is muted. They sound the same on either chip
  model (an 8580 plays them as one with the "digi boost"). The samples are synthesized by
  SIDOU's table generator, no recorded material.
- **Record SIDOU over the USB cable:** the FM-1 is also a class-compliant USB audio input (UAC1,
  no driver on macOS, Windows, Linux or iPad), beside its USB-MIDI port in one device. A DAW
  records what the line out plays (after the effects, the limiter and MASTER), 16-bit stereo at
  44.1 kHz, or 48 kHz resampled, the host's choice. It is Felucca's USB audio input from the
  same `usb.c`, on as Felucca's firmware has it. The TIMER5 interrupt takes each block from the
  I2S buffer and feeds it, so the audio interrupt and its SRAM code are unchanged; recording costs
  the interrupts about 42 instructions a sample at 44.1 kHz and 335 at 48 (the resampler), and
  nothing while no host records. The installer's updates and SysEx work as before, still over the
  MIDI port.

### Changed
- **The profile's word everywhere:** STATUS names the chip as its model and the profile's word
  (`6581 CLASSIC`, `8580 CLEAN`; both chips on a two-chip setup) and the PROFILE popup says the
  same at 2x, where they said `6581 R4AR`; the ergonomics readability table counts the new names
  as read while playing.
- **The emulator is fm1-emu `c1c045fc`** (was `db8d472e`), for the emulator gate and the browser
  demo: it runs the decrementing block load `{r1, r3} = [-r1]` (fm1-emu #67, our report #64) and
  `psid_load` checks its bounds (#68, our report #63), so the gate's own stand-in for that load,
  `step_block_load_dec`, is gone and with it the `emulated_block_loads` count in the gate's
  reports.
- **About 25 KB of flash and 5.4 KB of the RAM region won back, nothing heard
  differently:** the filter's cutoff codes are delta-coded (11,984 bytes), the combined
  waveforms' blocks overlap and alike rows are stored once (5,976), the noise tables are built
  at boot into POOL (2,980 of flash, 3,140 of the RAM region), the digi drums' codes are two a
  byte (2,412 of both), and the store is built at `-Oz` (1,568). `song_ctl.c` is built at `-Oz`
  (112 bytes of RAMTEXT), so the code that runs from SRAM stays in its 48 KB, below
  Felucca's 8 KB debug area, which is kept free until a device check shows it is the app's
  ([hardware-test.md section 17](docs/hardware-test.md#17-code-in-feluccas-debug-area-v040)).
  The digi drums cost the audio interrupt less than before (9.47 instructions a sample, was
  10.42). [The study](https://github.com/dsablic/sidou/blob/v1.6.0/docs/plans/2026-10-24-flash-space.md) has the numbers.

### Fixed
- **A forced RESET says it reset.** When RESET's save had to be forced (the device was never
  quiet), the toast said SAVED (GAPS); it now says RESET AND SAVED (GAPS).
- **A NEW song's bass differs from its lead.** Both were the same pulse at the same pitch. The
  bass (instrument 02) now plays an octave down (WAVE right column `74`, relative note -12) with
  a thinner pulse, a quarter width (`$400`, its own PULSE row 03 after the kit's); the lead keeps
  the square. Songs saved from NEW before keep their sound.
- **A NEW song's lead and bass sound at their notes.** Their wavetable rows kept the frequency
  unchanged (`$80` on the right, GoatTracker's "keep frequency"), so no note ever set it: STEP's
  and TRACKER's auditions and PLAY gave only a faint thump on a voice stuck at 0 Hz (since NEW
  came in, 0.2.0). The rows now play the note (relative note `00`) and end with `FF 00`
  (the table stops, so the pattern's slides and vibrato still move the pitch). Songs saved
  from NEW before keep their rows: set the lead's and bass's WAVE right column to `00` in TABLE.
- **A NEW song's lead and bass start on their row.** Their attack 0 met the chip's ADSR delay
  bug one time in nine (the envelope's rate counter, compared with the decay's rate for a cycle
  as the gate goes on, ran past attack 0's and waited out its wrap): the note then started
  33 ms late, a flam against the drums, as GoatTracker plays it on reSIDfp too. Their attack is
  now 1 (8 ms to the top: AD `19` for the lead, `12` for the bass). Songs saved from NEW
  before keep `09` and `02`: set the attack to 1 in INSTR for the same fix.
- **The first tap after picking an instrument auditions it in full.** An instrument the song
  does not use yet waits a few calls for the player to take its tables in; a step key let go
  meanwhile released the note right after its first call, so the first tap after PRESETS (or any
  audition of a new instrument) gave a click of its first wave step instead of the instrument,
  and the drums all sounded alike. The note now sounds as long as the key was held.
- **The MASTER popup stays away while the pot is untouched.** The pot's reading wanders by
  more than the 4 counts (0.4 % of the travel) that moved the volume, so the VOLUME popup came
  up on its own. The reading is now the mean of four conversions, the popup needs a turn of
  16 counts (1.6 %) from where the pot rested, and the last 8 counts at either end read as
  that end (0 % and 100 % hold through the noise). The volume still follows a small turn,
  without the popup; once a turn shows it, the popup follows the turn to its last value.
- **PLAY is quiet until the song's first note.** The first PLAY after power-on gave a thud
  (a DC bump that died away over about 150 ms) before the music: chip B, which renders only
  while in use, played the power-on release of its envelopes only when the keys moved to it, at
  their volume and filter (since chip B came in, 0.2.0). Chip B's power-on now plays out where
  the chip is made, silently.

## [0.3.1] - 2026-10-23

An install over Felucca boots straight into SIDOU.

### Fixed
- **The first boot after another firmware no longer detours through UBOOT.** Installed over
  Felucca 1.6.1, SIDOU's first boot went to the chip's USB boot (WL80UBOOT1.00) for 45 s before
  starting, and the installer said "did not come back". Felucca's reset-surviving RAM lies over
  SIDOU's boot-loop guard (its crash record is 4 bytes longer), and its words read as two failed
  boots. The guard now carries a check word, so only counts SIDOU wrote can send a boot to UBOOT.
  On the unit, Felucca → SIDOU is back in under a second.
- **A store full of another firmware's sectors no longer holds up the boot:** the boot does at
  most 100 ms of flash work and starts USB; reclaiming the rest goes on in the background.

### Changed
- The browser demo's site has a [videos page](https://dsablic.github.io/sidou/videos.html) that
  plays the how-to videos in the browser.

## [0.3.0] - 2026-10-23

The first wider public release ([release notes](docs/release-notes/v0.3.0.md)).

### Added
- **Chord arpeggios on LIVE:** ARP switches them on; a chord held is one voice stepping through
  its notes a frame at a time (50 Hz), the C64's signature sound, its gate held so only the
  pitch moves, and the other two voices free. ARP held with K1, K2 and K3 sets the rate (1 to 8
  frames, or a 32nd, 16th or 8th of a MIDI clock), the order (up, down, up-down, as played) and
  the span (1 or 2 octaves); they are kept with the preset's edits. MIDI notes arpeggiate too,
  and CC 27..30 switch it and set the rate, order and span. Row 20 shows `ARP 1F UP 1OCT`; the
  recipe `chord-arpeggio` walks through it.

### Fixed
- **MIDI clock across flash writes:** the clocks that arrive while a flash erase or program
  masks the interrupts are stamped late; they now stay out of the clock follower's fit, and the
  fit keeps the timer's own time line across the audio blocks a hold loses, so a USB upload
  while the song follows a clock no longer throws the song off the beat (review 4.4).
- **USB-MIDI in no longer drops input in a long main-loop pass:** the device NAKs the host
  while SIDOU's MIDI-in ring is nearly full, so a long SysEx dump waits instead of being cut,
  which released every note (review 4.5). An update's first step, which runs in place of the
  main loop, empties that ring itself, so the hold never stalls the installer's answers.
- **CLOCK OUT's song position no longer cuts a SysEx reply:** it waits for the reply's end
  (review 4.2).
- **A MIDI continue (FB) with no song position, for a song never played, starts it** on the
  clock; it used to wait and hijack the next PLAY (review 4.3).
- **A song file's parameter locks are checked when it is read:** a LOCK chunk with a value out
  of range or records out of order is dropped (`SNG: LOCKS DROPPED`); a filter-mode lock of 8
  turned voice 3 off (review 3.6).
- **No `idle` while a USB host is attached, also in the register ring's wait** (review 2.4).
- **LIVE's meters never lose a block's peak** (review 2.5).

### Changed
- **The emulator is fm1-emu `db8d472e`** (0.2.0 and later; was `7ca5b96c`), for the emulator
  gate and the browser demo. Every count the gate measures is the same at both. The browser
  demo now keeps its flash in the browser, one save per build, with Save now, Export…, Import…
  and a reset, so the first-run tour and anything saved there survive a reload.

### Fixed
- **A SysEx PUT or DEL is no longer refused BUSY while the device sounds.** On the unit, with a
  chord held on LIVE (or a song playing, or MIDI notes held), every PUT was refused BUSY although
  INQ reported a full pool: a record the store was writing (a settings save, or a collection's
  copy that quiet maintenance had started) waited for quiet, and the PUT gave up on it. Now the
  transfer waits for that record in its own short hold (at most two seconds), and a collection
  under way waits for the file; nothing is erased meanwhile.

## [0.2.0] - 2026-10-22

The first release to run on a real FM-1.

### Added
- **M2d complete: STEP, TRACKER, the song pages and REC** (Tasks 1-7). Make a song on the FM-1:
  SEQ steps STEP, TRACKER, ORDER, INSTR and TABLE; PLAY plays and stops it; GLO held and a key
  mutes or solos a voice; SAVE saves it, and it opens in GoatTracker. The song views' controls
  are in [controls.md](docs/reference/controls.md#song-views), their costs in
  [the art README](docs/art/README.md#tracker) and the plan's
  [status](https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2d-step-tracker.md#status-m2d-complete-tasks-1-7-2026-10-22).
  The image is 493,840 bytes against M2f's 512,000; the RAM region and POOL have 4,256 and
  4,264 bytes free (8,520 together, against the gate's 7,000; each region keeps 4,096). Nothing
  of M2d has run on a unit yet: [hardware-test.md section 14](docs/hardware-test.md#14-make-a-song-on-the-device-m2d)
  is the check, with the button ids of section 5.
- **REC records the keys and the filter knobs into the playing pattern** (M2d Task 6): with REC
  on and the song playing, a note key in TRACKER writes its note and the current instrument on
  the cursor's voice at the row the voice's player is on (NEAREST rounds a key in a row's second
  half to the next row; OFF keeps the row it falls in; COUNT-IN is NEAREST after one silent
  bar), and in STEP a step key writes the lane's note and, on a staccato lane, its key off.
  K1 and K2 become cutoff and resonance locks on the row they were turned in. The menu's REC
  item chooses the mode (not saved). TRACKER's cursor stays where it is while recording, and a
  key's time is not compensated for latency: both are open for the unit
  ([TODO](https://github.com/dsablic/sidou/blob/v0.5.0/docs/TODO.md)).
- Ergonomics: **DICE**, a place after NOISE PERC on PRESETS: each turn rolls a new sound (waveform,
  envelope, cutoff, resonance, filter, pulse width, now and then a vibrato) and leaves the effect
  slots alone; turning back and forth brings the last roll back. MIDI program changes stay 0..3.
- **STEP, the song made like a drum machine** (M2d Task 5): the 16 leftmost note keys are
  steps 1-16 of the selected voice's pattern (a tap toggles a note, with a key off after it on
  a staccato lane, or none on a legato one: ARP), SELECT picks the lane, ALGORITHM pages,
  PRESETS sets the lane's instrument or a held step's note. A **held step plus a knob** is a
  parameter lock for that row only (K1 cutoff, K2 resonance, K3 pulse width, with EDIT the
  character), and K4 writes GoatTracker's own `7XY` waveform command, which holds as it does
  there: two kinds, one meaning each, shown apart (`LOCK` yellow, `SET` cyan). SEQ now steps
  STEP, TRACKER, ORDER, INSTR, TABLE and round.
- Ergonomics: title cards play once per power-on by default (CARDS: OFF, ONCE, ALWAYS); the
  way back to LIVE never plays one unless ALWAYS. Settings byte 1 holds 0, 1 or 2 (an old
  record's ON reads as ONCE); no schema change.
- Ergonomics: hold HOME for a help card of the view that shows (LIVE, the menu and MIDI, CHIP,
  the song views, SCENE, and one for the rest); HOME now acts when it is let go, so a tap goes
  home as before and a hold of 600 ms opens the card. Any control closes the card and does
  nothing else.
- Ergonomics: a first-run tour after the full boot an install plays: TURN K1, PRESS ENV, HOLD
  HOME FOR HELP, each until you do it or 8 s; not after a boot HOME asked for, and not again.
- Ergonomics: SCENE's FIRE keeps a low flame in silence, the piece's name is toasted on entry,
  and ALGORITHM steps the piece like SELECT.
- Ergonomics: an effect algorithm picked from the panel (ENV, CHIP's ALGORITHM on a slot) starts
  from a musical setting per algorithm, so it is heard at once; MIDI's algorithm CC loads nothing.
- **ORDER, INSTR and TABLE song editors**, using the readable 2x high-contrast style and
  the shared inactive canvas. Edit order entries, restarts and the subtune, the nine
  instrument parameters and the GT2 name, and all four tables with their meanings spelled
  out. EDIT + SEQ on an instrument pointer opens its table. Edits go through the player's
  save-aware queue; value popups name the field being edited.
- The song audition keeps live state: a jam on an unused instrument, an omitted voice, a note
  outside the song's range or a table of another encoding neither restarts nor refuses; it is
  prepared in bounded main-loop slices and converted at a block boundary.
- Ergonomics pass, LIVE (ergo-live): K1 walks a generated cutoff table (64 detents, even in pitch,
  per chip model) and MASTER has an audio taper (-60 dB to 0 dB in even steps of dB) and reads in
  percent; LIVE's knob row says what K1-K4 turn (values of at most 3 characters, the page's
  name, the slot's controls on EDIT or SELECT's pages) and a knob that turns on LIVE or CHIP
  highlights its label instead of opening a popup; **PRESETS** (the big encoder) steps the preset
  in every view, each preset **keeps its edits** (a `*` after its name; EDIT + PRESETS puts it
  back) and MIDI out sends them after the program change; **SELECT** pages LIVE's knob row and
  **ALGORITHM** steps the chip's profile or the slot's algorithm, with no popup; **K3** is the
  sound's own control (the pulse width in 31 positions, the decay, or the sync ratio in
  semitones) and **K4** the release (learnable); **GLO** latches with a double tap, its layer
  shows on LIVE, the keys beyond the leftmost six play under GLO, and LIVE shows the song's play
  mark, tempo and the voices' badges. See [the ergo-live report](https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-18-ergonomics-pass.md#track-ergo-live)
  for the budgets. A toast now closes an open popup.
- M2e Task 5: [version-1 SysEx](docs/reference/sysex.md) for inquiry, streamed
  directory/file GET and PUT, deletion, GTI5 instruments with table relocation,
  and current-song dumps/imports. USB uses per-frame ACK/NAK; TRS accepts paced
  uploads without replies. Nonfinal upload DATA is a multiple of 16 bytes;
  the final packet may contain any 1–256 bytes. All sectors are claimed before
  the first PUT ACK, DATA ACKs wait for programming, and incomplete uploads
  do not replace existing files. No-window PUT/DEL uses explicit program holds
  with SAVE's mute/ramp, released between programs; transfers remain not quiet
  and never authorize maintenance erases. Window-enabled programs are hold-free,
  with hardware timing acceptance still pending section 12 of the checklist.
  Current-song END ACK follows completed, stopped loading; validation failures
  return a refusal instead of an early success. The host-only
  `sidou-sysex` packet library opens no devices and has no CLI. The generated
  MIDI chart includes SysEx commands; checklist 8c covers manual acceptance.
  USB-MIDI output works on hardware since the USB fix below (section 8.1 passed on
  2026-10-21).
- M2c song engine complete (Tasks 1-9): native GoatTracker `.sng` files with SIDOU's
  trailer, the host 6502 reference and register-matched C player, frame-exact interrupt
  playback with bounded live edits, parameter locks, SONG's store actions and About's
  original music. [The M2c status](https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2c-song-engine.md#m2c-status)
  records the remeasured costs, memory, image and coverage. The narrow RAM-region margin
  and the GoatTracker licence-audit findings remain open for the end-of-M2 review.
- **M2b complete** (Tasks 1–8): sliced preparation, two SIDs, keys on B
  during a song, both CHIP tabs, expert controls and off-by-default UI sounds. The
  [M2b status](https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2b-chip-b.md#m2b-status) records the integrated
  image (497,120 bytes), RAMTEXT (46,016), free RAM + POOL (9,852), chip B's marginal
  state (35,216) and two-chip ISR/screen measurements. TESTING documents the
  new coverage; hardware checklist 6.3–6.4 adds two-chip routing, voice-safe sounds,
  expert readability, continuous notes and persistence. Hardware acceptance remains open.
- **The character's expert layer** (M2b Task 6): fourteen independent analogue controls,
  each on NRPN 2/5..18 and available to MIDI learn. CHIP's final **EXPERT** SELECT stop has
  four directly mapped knobs per page, in two readable pairs, with names and unit-bearing
  values at 2×/3× and the theme's K1-K4 colours. The value popup names every expert too.
  Held notes continue through constant changes and sliced filter/DAC rebuilds; no expert
  edit resets the chip. A macro move reclaims only its related expert values.
  USER profiles save the raw overrides (schema 2), and settings save them and their learned
  CCs (schema 5, after M2c's schema-4 last-song filename); older records load with the
  profile/macro defaults. Built-in profile/model
  choices clear overrides, while USER picks recall them. Outgoing MIDI sends explicit
  expert edits after their macros without turning inherited defaults into overrides.
- **A theme for the screens' colours** (docs/art/README.md "Theme"): the views take their colours
  from roles defined once in `app/theme.c`. **HIGH CONTRAST** is the new default (black, white
  values, grey labels, dark grey for the inactive, light red, cyan and light green for voices
  1-3 and yellow, cyan, light green and light red for K1-K4, the same everywhere, the
  popup's bar included); **C64** keeps the old blue look. The menu's **THEME** item chooses, and
  the choice persists (settings schema 3: schema 1 and 2 records load HIGH CONTRAST).
- **TRACKER shows one voice at a time at 2× the font** with the other two as activity strips,
  and **ALGORITHM steps the voice** (1, 2, 3 and round); SELECT moves rows (EDIT: an 8-row page).
  REC enables note entry, key-off/rest/whole-row clear, instrument/command/data editing with
  the value popup, fixed-length row insertion/deletion and one-step undo/redo (EDIT + LFO).
  Edits are queued cell writes or index swaps; locks follow shifted rows, including undo.
- docs/hardware-test.md: a readability check of each redesigned screen on the panel, in both
  themes.
- M2a storage complete (Tasks 1-7; the hardware timing run remains open): a
  log-structured store in `[0x97000, 0xE0000)`, with per-sector guard bands,
  CRCs, power-loss recovery and an erase-ahead pool. Files up to 64 KiB claim
  space before writing and commit whole; torn-operation and faint-bit host
  tests complement the emulator's operation-boundary power cuts.
  [`The M2a status`](https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2a-storage.md#m2a-status) records
  current measured RAM, RAMTEXT, image size and the outstanding hardware checks.
- The flash timing spike (`-DSIDOU_FLASH_SPIKE=ON`, a test firmware, never
  released), confined to the store's last two sectors at 0xDE000; its checklist
  and result fields are in `docs/hardware-test.md` section 12. It has not run on
  a unit. The P25Q80H datasheet's provisional 3 ms program and 20 ms sector-erase
  maxima currently select held programs and erases, not write windows. The
  window path is exercised explicitly in fm1-emu; background saves wait for quiet,
  while an explicit save can force gaps after 2 s.
- Eight USER chip profiles (M2a Task 6). Each is a built-in base profile and the character's
  controls and expert overrides, kept on the store under its own key (`0x101`..`0x108`, apart from
  the settings record: [`docs/reference/profile-format.md`](docs/reference/profile-format.md)).
  On the CHIP view, ALGORITHM on the chip runs the five built-in profiles, then the filled
  USER slots (an empty one is skipped: **USER 4 EMPTY**); picking one is an ordinary profile
  change (the spare chip prepared, then swapped). **EDIT held + ALGORITHM** steps a save
  target, USER 1..8 or OFF, shown yellow in the CHIP frame (**SAVE TO USER 3**) without changing
  the chip; **SAVE** on the chip focus stores the tab's profile and controls into it (or back
  into the slot picked), asking **OVERWRITE USER 3?** first over a profile, and **SAVED TO USER 3**
  when the store commits. On a song's chip A it stores the song's setup. CC 85 and NRPN 2/0
  reach the slots above the built-in profiles (range 0..12; an empty slot does nothing).
- OCT- alone held about a second at power-on enters the chip's ROM boot mode (UBOOT), the
  first thing the firmware does, so a broken firmware or update path is recovered with
  `tools/fm1-unbrick-mac` or MvaveFM1Unbricker, without a Flipper.
- **Large text**, because the 8×8 font on the 1.3-inch panel was almost unreadable at the first
  hardware run: `grid_text_big` draws a string at 2 or 3 times the font from its own glyphs
  (pixel-doubled, each cell drawing its part, no new font data), and `grid_put_top` a cell no
  overlay shows over (`app/grid.c`, docs/art/README.md "Large text").
- **A value popup** over any view when the panel changes a parameter (K1-K4, ALGORITHM,
  MASTER): the name and value at 3 times the font with a bar for a continuous value, opening 3
  rows a frame, gone a second after the last change with the view under it back as it was.
  The names and values are the views' own, from one function (`app/views.c popup_text`).
  MIDI changes do not open it: one switch, `VIEWS_POPUP_MIDI` (`views_popup_midi`).
- docs/hardware-test.md: a readability check of the large text on the panel.

### Changed
- CHIP adopts T1's readable text roles: small control labels use `knob_text`, captions,
  tags and help use `hint`, while bars and large EXPERT names keep knob accents. Inactive
  controls stay dim. Tab rendering and navigation are unchanged; T2 remains separate.
- Expert settings use **schema 5**, retaining M2c Task 8's schema-4 last-song filename
  at offsets 108–123; v1–4 migrate without turning filename bytes into expert overrides.
  CHIP and the song views share their inactive drawing canvas to retain the unchanged
  RAM floors after integration. Song snapshots preserve raw following values and wide
  cutoff/pulse parameters in the existing 160-byte I/O buffer.
- **LIVE, TRACKER, CHIP and STATUS are drawn to be read at the panel's 23 mm**, after the
  screen-readability prototype the user chose (assets/prototypes/screen-readability.html).
  LIVE: the preset's name at 2×; three voice lanes (the voice's number at 2× in its colour, its
  scope 2 pixels thick, dark grey and flat while the voice is silent, the note at 2×); the
  knob row (CUTOFF, RESO, PULSE, PRESET: what K1-K4 turn, each value at 2× with a bar in the
  knob's colour); the filter's mode at 2×, the slots and the VU meters. Dropped from LIVE: the
  envelope bars, each voice's pulse width, the filter's response curve and each slot's Mix
  bar. TRACKER: 12 rows at 2× of one voice. CHIP: one section at a time under the tabs CHIP,
  DIST, MOD, FX, its choice and its four controls at 3× in the knobs' places. STATUS and ABOUT:
  the titles and key numbers larger.
- **The menu has 16 items** (THEME after ROWS, SONG before ABOUT, MIDI last), its title bar,
  values and selected line in the theme's colours; the toast, the popup and MIDI learn's
  frame follow the theme too.
- Settings persist: CARDS, KEYS, SOUNDS, TRACKER ROWS, the preset and its edits,
  the keys' chip model, base profile and character, effect slots, envelope mode
  and MIDI-learn bindings. A background save runs 5 s after the last persisted
  change, without a toast; MASTER, octave, held notes, controllers and the current
  view are not restored. The stored firmware version gives the full boot once
  per version (or when missing), then the short title card; HOME at power-on
  still forces the full sequence. Schema-1 settings load TRACKER ROWS as BAR.
- SAVE saves on a clean **release**, not on press; any encoder turn or other
  button pressed while held cancels that release's save. With CHIP's chip focus
  and a USER target/applied slot it saves the profile; in the song views it saves
  the song; elsewhere it saves settings. SAVE held + a knob opens MIDI learn on
  that parameter without moving it. A fresh SAVE forgets
  its binding; SAVE held + HOME in the frame asks to clear all, then a fresh
  SAVE confirms. HOME or 10 s cancels; outside the frame SAVE held + HOME consumes
  HOME. Explicit saves report completion and forced gaps, with the drive chunk
  when SOUNDS is on.
- STORE after CARDS shows free space outside the reserve pool or FOREIGN.
  Previous ChoralRoot/Felucca data is FOREIGN and is never automatically
  formatted. Only two clockwise ALGORITHM steps on STORE confirm erasing it;
  counter-clockwise or leaving the item cancels the first step. Progress reads
  ERASE n, then STORE FORMATTED. Settings and USER slots cannot persist on a
  foreign store until the user confirms formatting.
- The combined-waveform tables share their 16-entry blocks (`core/sid/gen/pulldown.h`,
  generated by sidou-tablegen in place of `wave_6581.h` and `wave_8580.h`): the firmware's
  122,880 bytes of tables take 39,256, and the image falls from 493,628 to 410,260 bytes.
  Lossless: every row of every profile and model reads back as reSIDfp's table (sidou-tablegen
  and emu-gate's `character.rs` check it), and the audio is bit-exact with before. A pulldown
  lookup reads a row's index, then its block: +12 instructions a sample per chip at worst,
  with every audio gate still met.
- **The menu is drawn at 2× text**: six of the thirteen items at a time, scrolling with the
  cursor, the selected item's line in reverse video (the blinking block cursor is gone, and
  with it the menu's idle redraws), the title bar showing the position and arrows for the items
  out of sight. Labels are shorter to fit a 14-character line: **PRE** (PRESET), **ROWS**
  (TRACKER ROWS); STORE reads `193K`, `FORMAT?` and `ERASE 20` (was `193K FREE`,
  `FORMAT? TURN`, `ERASING 20`).
- **Toasts use the large text** (2×, two lines when they are long), over rows 27-28.
- The minimum Rust version is 1.88 (was 1.87): `gt2-ref`'s 6502 core, mos6502 0.10.1,
  uses let chains.

### Fixed
- TRACKER records the first note after navigation even before its shared canvas is rebuilt,
  and resumes recording after nested MIDI-learn visits. Learn capture/completion no longer
  closes a child view or leaves a stale capture installed.
- A faint tone (about -50 dBFS, the voice DACs' leak) no longer stays after notes: with the
  filter bleed at 0 the output fades to exact silence once every voice has been done for
  46 ms, and comes back at the next note (found on the first real FM-1); a nonzero bleed
  keeps it. The chips are untouched (the stage mutes their block), so every reSIDfp
  comparison holds.
- **USB-MIDI out works on the FM-1.** On v0.2.0-m2-preview almost nothing SIDOU sent reached
  the host (the update protocol's replies, K1's CCs), so a unit could not be updated over USB
  from SIDOU. SIDOU now uses Felucca's `usb.c` byte for byte, built with Felucca's compiler
  flags (at SIDOU's `-O2 -mcpu=r3` its USB register accesses run too close together and the
  controller stops sending), with its endpoint buffers 8-byte aligned and two marked hooks:
  SIDOU's own USB strings and every incoming packet to SIDOU's parser (song position, song
  select, active sensing and reset arrive over USB as before). Without a host, a short check
  replaces Felucca's retry, which stopped the main loop for 28 ms a second. Hardware test 8.1
  passed on a real FM-1 (2026-10-21): installs and updates over USB, SysEx replies, K1's CCs,
  a replug and a cable plugged in after a battery boot. The diagnosis is in
  [usb-out-diagnosis.md](docs/hardware-results/usb-out-diagnosis.md).
- **The unit is "SIDOU FM-1" on USB** (was "SIDOU"): the FM-1 installers (Felucca's and the
  Firmware Hub's) look for "FM-1" in a port's name. macOS keeps a port's old name; delete the
  device in Audio MIDI Setup to see the new one.
- SysEx transfers no longer time out on TRS one packet in: their clock could step backwards
  within a main-loop pass.
- From the end-of-M2 review ([docs/reviews/2026-10-22-m2-review.md](https://github.com/dsablic/sidou/blob/v1.6.0/docs/reviews/2026-10-22-m2-review.md)):
  - With KEYS A over a playing song, the song can no longer overwrite a key's note before the
    voice is handed over, and PLAY no longer silences the notes the keys hold.
  - REC and STEP stop at G#7, GoatTracker's last note; they wrote 93-95 as REST, KEYOFF and
    KEYON. REC above it toasts NOTE OUT OF RANGE, and the key still sounds.
  - A latched GLO only mutes in the song views; it also toggled a step or wrote a note.
  - Four screens deep, holding HOME goes home instead of doing nothing, and MIDI learn says
    NO ROOM FOR LEARN instead of failing silently.
  - Every help card says what its own view does: new cards for STEP, ORDER, INSTR, TABLE, the
    MIDI page and SONG, and LIVE's card corrected.
  - A flash chip the store doesn't know refuses saves at once (SONG: SAVE FAILED) instead of
    freezing the song; a sector that never erases is retired for the session instead of
    stalling the store; SAVE writes again after SysEx deleted or replaced the loaded file;
    settings and profiles say STORE ERROR: NOT SAVED after a flash error instead of SAVED.
  - A gap in incoming MIDI aborts only that port's SysEx transfer, and a reply already being
    sent finishes with its F7.
- The licence labels of the files derived from Felucca (`ota_flash.h`), reSIDfp (`sid_osc.h`,
  `sid_env.h`) and GoatTracker (`gt2_song.h`, `gt2_sng.h`) name their authors and licences.
- MASTER scales a playing song (found on the first real FM-1: a song played at full volume
  whatever the pot said): it is now a digital gain on the final output, after both chips and
  the effect slots, instead of the chip's volume register, which the song's own $D418 writes
  overrode. It covers the keys, songs on either chip and UI sounds; full MASTER is the
  output as before, the song's fades and volume digi trick keep their meaning relative to
  it, and MASTER no longer thumps at thump above 0. Live play differs from the 15-step
  register by at most half a step (1/30 of full scale) between its steps.
- `gt2-ref` on CI: a song one byte short is refused with a fortifying C library too, the
  packer's report no longer takes the test threads' output with it, and a refused pack
  no longer leaks the relocator's buffers.

## [0.2.0-m2-preview] - 2026-10-17
A preview of M2 in progress, from `main` as it stood when the work paused: **untested on
hardware, not for installing on an FM-1**. It is published so the songs can be heard in the
browser demo; the first release proper comes after M3 and the hardware checklist. Where M2
stands: "M2 status (preview)" below and `https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2-overview.md`.

### Added
- `docs/hardware-results/2026-10-17-first-flash.md`: SIDOU's first run on a real FM-1. It
  played; its USB-MIDI output did not work (no update path); the unit was recovered to V15
  through ROM boot with a Flipper Zero and `tools/fm1-unbrick-mac` (MvaveFM1Unbricker on
  macOS through a libusb Bulk-Only-Transport back end). docs/hardware-test.md section 0 lists
  the route.
- Design document, licensing, credits and contribution guidelines.
- SID core in C11 (`core/sid/`): oscillators, noise, hard sync and ring
  modulation, envelope generator with the ADSR delay bug, a
  zero-delay-feedback state-variable filter (its cutoff and resonance fitted
  to reSIDfp's filter since M1b; on the 6581 non-linear since M1b Task 6, its
  cutoff moving with the swing and the DC load, with reSIDfp's mix of the
  outputs and an output low-pass, scaled per chip by
  `sid_set_filter_nonlinearity`, 0 to 2),
  mixer and DC blocker, for the 6581 and the 8580.
- Rust host workspace (`host/`): FFI to the C core, unit and golden-render
  tests, and a criterion benchmark.
- reSIDfp reference harness: pitch and envelope tests, and the
  `sidou-compare` filter comparison tool.
- M1b, the SID core against reSIDfp (decision record 0003):
  - register reads: OSC3 (`$1B`) and ENV3 (`$1C`) bit-exact with reSIDfp,
    the paddles at 0xFF and the last bus value for the rest; the envelopes
    power on at 0xaa, and their timing follows reSIDfp cycle for cycle;
  - combined waveforms from reSIDfp's pulldown tables (AVERAGE by default;
    WEAK and STRONG with `SIDOU_ALL_COMBINED_PROFILES`), and the noise
    register's write-back and lock-up;
  - reSIDfp's kinked waveform and envelope DACs, the 6581's voice DC
    following its envelope DAC, and the output at reSIDfp's level;
  - the filter's cutoff and damping measured from reSIDfp and fitted, one
    row per curve setting (`sid_set_filter_curve`);
  - `sidou-tablegen`, which generates the tables in `core/sid/gen/`, with
    drift tests in CI;
  - tests: register reads against reSIDfp, the level of one voice, the
    filter's transfer functions, passband gain and small-signal, full-scale
    and loud sweeps, each held at its measured value.
- Pinned JieLi pi32v2 toolchain in Docker, and a bare-metal pi32v2 benchmark
  program.
- Emulator benchmark gate: runs the pi32v2 build in fm1-emu, enforces 900
  instructions per sample per chip, and checks the output against the host
  build.
- CI: host tests on Linux and macOS with UBSan; ASan on Linux; MSRV check, REUSE lint,
  and the firmware build with the emulator gate.
- Building and testing guides, and decision records for the host tooling,
  the M0 SID cost and M1b's accuracy results.
- FM-1 platform (`platform/fm1/`): Felucca's HAL (GPL-3.0-only), startup
  code and memory map, and a firmware image that boots, runs the audio
  interrupt and plays a SID test tone; an fm1-emu boot test checks it.
- The firmware plays the live instrument from the FM-1's keys, K1-K4, MASTER,
  OCT-/OCT+ and FX (6581/8580), lights the held keys and the octave, and shows
  a status screen on the LCD. Register writes reach the audio interrupt
  through a ring that never drops; a model change swaps to a chip prepared in
  the main loop. fm1-emu tests play it end to end.
- MIDI in over the TRS jack and USB (Felucca's USB stack, adapted: USB-MIDI
  only): notes on every channel, CC 74/71/1/7, program change; a lock-free
  ring from the 2 kHz polls to the main loop, one parser per source, exact
  recovery from lost input.
- The audio path (the ALNK0 interrupt, the render, the register drain) runs
  from SRAM; tests check that the interrupt runs nowhere else and that no
  call crosses between flash and SRAM code.
- The community SysEx update protocol, step 1 (Felucca's `ota.c`), and
  Felucca's update loader, unmodified and byte-identical to Felucca's own
  build; a boot-loop guard that sends a third early death in a row to UBOOT.
- `sidou-pack`: the `.fwsc` packager (a port of Felucca's), byte-identical to
  Felucca's packer on the same inputs; CI builds `sidou.fwsc`, boots it in
  fm1-emu and uploads it.
- The M1a hardware checklist (`docs/hardware-test.md`), checklist builds that
  die early on purpose while OCT- is held at power-on (`SIDOU_TEST_DEATH`),
  and a package SIDOU refuses (`sidou-pack --test-wrong-size`).
- Post-chip colour chain (`core/fx/`): bit-crush, tape saturation, wow and
  flutter, CRT/TV low-pass with mains hum, and a noise floor, as separate
  blocks with smoothed parameters and an exact bypass; an emulator gate
  scenario with every effect at full.
- Effect slots after the chip mix (`core/fx/fx_slots.h`): Distortion (tape,
  overdrive, fuzz, crush, lo-fi), Modulation (chorus/ensemble, flanger,
  phaser, tremolo, auto-pan, wow and flutter) and FX (delay, ping-pong, a
  light reverb ported from Emilie Gillet's Rings/Clouds reverb (MIT), and
  a Dattorro plate), each with Amount, A, B and Mix, smoothed and with
  crossfaded algorithm switches; stereo output; an emulator gate per
  algorithm and slot.
- The firmware runs the effect slots after the chip with true stereo output.
  Their settings ride the register ring as pseudo-registers; a temporary panel
  layer (EDIT + K1-K4, SCL, ENV) and CC 102-116 control them, and the status
  screen shows them (`docs/reference/controls.md`).
- The art direction (`docs/art/`): palette, 30x30 cell grid, motion rules and
  logo concepts. SIDOU's own 8x8 PETSCII-style font, generated from a glyph
  sheet, replaces the font8x8 placeholder. A cell-grid renderer sends only
  changed cells, in runs; the status screen runs on it, and fm1-emu tests
  compare the screen with golden images and bound what drawing costs.
- A view framework on the cell grid (`app/screen.h`, `app/widget.h`): a
  stack of views with focus, panel events routed to the view on top, PETSCII
  frames, menus with a blinking block cursor, a toast line, and wipe and
  raster transitions inside the SPI budget. HOME opens a menu (chip, preset,
  octave, the glyph sheet); every other control plays as before in every
  view. The overlay pool grows to 255 cells for LIVE's scopes.
- A boot sequence and an About screen (`app/boot.h`, `app/about.h`): the
  logo's title card at power-on, or with HOME held the full
  `LOAD"SIDOU",8,1` sequence with loading stripes; any control skips it
  without its action, and a note skips it and plays. ABOUT in the menu is a
  cracktro with raster bars, stars, a sine scroller and the credits,
  generated from CREDITS.md. The logo is a pluggable asset (`app/logo.h`).
- Cracktro Chrome, chosen by the user, is SIDOU's logo: bevelled chrome
  letters in raster bands with a purple shadow, over stars, raster bars and a
  grid floor (`assets/logo/`, its drawing code and indexed PNGs). The renderer
  gets a pixel region (`grid_region`): cells that take their background from a
  run-length coded bitmap in flash, with text and overlays still drawn over
  it; the scene is 4.5 KB, generated into `app/logo_bitmap.c` from its PNG.
  The title card is the whole scene, revealed under the wipe; About is laid
  out around its lettering band, with the bars behind a white scroller, and
  costs less than with Pulse Train, which stays as the alternative. The
  README carries the lettering, and `docs/art/avatar.png` the avatar.
- Metal Chrome, chosen by the user (replacing Cracktro Chrome), is SIDOU's
  logo: spiked, blade-cut metal letters with a red to white chrome bevel and a
  purple shadow on a dithered purple and red glow, with raster bars, stars, a
  cross-flare glint and a tagline (`assets/logo/metal-chrome.js` and its
  PNGs, pixel for pixel Chromium's drawing of the logo page). It is the boot's
  title card and About's lettering band (9 rows now), the README's lettering
  and the avatar; Cracktro Chrome and Pulse Train stay as alternatives. Its
  scene is 9.8 KB of flash (its glow's dither makes short runs), 14.2 KB with
  Cracktro Chrome's in one generated `app/logo_bitmap.c`; the decoder stores
  a run of one or two pixels without a loop, so the boot's busiest `ui_poll`
  stays at 33.5k instructions.
- LIVE, the screen at power-on (`app/live_view.h`): an oscilloscope per voice,
  envelope bars, the filter's curve, VU meters and the effect slots, after the
  prototype's. The audio interrupt taps the voices every 16 samples into a
  lock-free ring (`app/scope.h`), from inside one render a block
  (`sid_render_tap`), only while LIVE shows (4.44 instructions a sample, which
  the effect gates count), and the scopes fold the points by the oscillator's phase, so a held
  note stands still. LIVE holds itself to 200 cells a frame; the status screen
  moves to the menu (STATUS).
- SCENE, from the menu (`app/scene_view.h`): the prototype's five generative
  pieces, FIRE, PLASMA, RULE 30, STARS and ANT (`app/scene.h`), reacting to
  the voices' note-ons, envelopes (LIVE's tap, which runs while SCENE shows)
  and pitches, and to the cutoff and resonance; SELECT steps between them.
  FIRE and PLASMA are trimmed to the SPI budget (half their rows a frame, a
  smaller fire, a slower plasma), and SCENE holds itself to 200 cells a
  frame, leaving out what a toast or MIDI learn's frame covers (as LIVE
  does). A piece starts in the frame after SELECT, not in the input's call.
- Title cards (`app/title_card.h`): a short card in Metal Chrome's lettering
  on a dithered purple and red glow with stars when a major view is entered
  from the menu: THE SCENE before SCENE, THE OSCILLATOR before LIVE back from
  the menu (not at power-on), and THE CHIP ready for the CHIP view. The glow
  fades in through four dither levels drawn with the font's dither glyphs,
  the title wipes in, it holds a second, and the view cuts in in bands (a new
  transition, `SCREEN_BANDS`); about 2.6 s. Any control skips it and does
  nothing else, a note plays and ends it, and MIDI and the audio are never
  held up. CARDS in the menu turns them off (on by default). The titles are
  pre-rendered (`assets/logo/title-*.png`, from `metal-chrome.js`) and
  converted into `app/title_card_bitmap.c`: 27.1 KB of flash for all three.
  Each frame sends at most 200 cells (17.1 ms of SPI); the busiest `ui_poll`
  is 71.6k instructions, the input and the busiest main-loop pass 73.4k,
  within the 120k poll allowance. A bitmap region grown over the same cells
  sends only what it adds.
- MIDI, M1d: every live, SID and effect-slot parameter in one CC/NRPN map
  (`app/midi_map.c`), with NRPNs at full resolution (11-bit cutoff, 12-bit
  pulse width), running NRPN/RPN state per channel and input, and the
  published chart (`docs/reference/midi.md`) generated from the table, with a
  drift test.
- Expression: velocity (to the sustain level, cutoff or pulse width, per
  preset), pitch bend (+-2 semitones by default, RPN 0 or NRPN 6/0 up to
  +-24), the modulation wheel and channel and polyphonic aftertouch (to
  vibrato depth, pulse width or cutoff), and a per-voice vibrato with rate,
  depth and delay.
- MIDI out over USB: the panel's parameter changes as CCs (or NRPNs), K4 as
  a program change, rate-limited, deduplicated and never echoing MIDI input.
- A note-on-to-sound latency test over emulated TRS MIDI, and decision record
  0005 (notes stay at block starts).
- ENVELOPE: INSTANT / AUTHENTIC (CC 26, NRPN 1/10). The SID core has a gate
  reset option, `sid_set_gate_reset` (off by default, so the core stays
  bit-exact with reSIDfp), that restarts the envelope's rate counter at each
  gate edge and skips the ADSR delay, for the attack at a note-on and the
  release at a note-off. The live instrument turns it on by default: INSTANT.
  AUTHENTIC is the chip's timing.
- MIDI learn: hold SAVE and turn a knob (also hold EDIT for the effect slots), release SAVE, send a
  CC, and the knob's parameter follows that CC on every channel and both ports,
  besides its own; HOME or 10 s cancel, SAVE instead of the CC forgets one,
  SAVE held + HOME in the frame asks to clear all, then a fresh SAVE press and release
  confirms. A learned CC wins over the map's, panel changes go out on it, and a learned CC
  from MIDI is never echoed. Mappings persist with the settings.
- Chip profiles and in-chip character (M1c Task 3): 6581 R2, 6581 R3, 6581 R4AR,
  8580 R5 and an artistic "worn 6581", each a set of reSIDfp settings (filter curve and
  range, combined-waveform strength, DAC ladder, 6581 non-linearity) generated by
  `sidou-tablegen`, and four controls: age/heat, DAC sloppiness, output thump and filter
  bleed, on CC 85, 86, 87, 89, 90 and NRPN 2/0..4 (MIDI only until the CHIP view). Tables
  are made in the main loop and swapped in at a block boundary; a control's change glides
  there over a third of a second, without clicking and without holding the main loop up; a
  profile change resets the chip. The 6581's three combined-waveform profiles are now
  compiled by default (the 8580's one). With thump on, the MASTER pot clicks at each volume
  step, as the chip does. Decision record 0006 has the sources, the measurements and the
  cost.
- The CHIP view (M1c Task 4, `app/chip_view.h`), the menu's first item, behind THE CHIP's
  title card: chip A's profile picker and model, its age/heat, DAC sloppiness, output thump
  and filter bleed as bars, and the three effect slots with their algorithm and four controls,
  named for what each does in that algorithm; chip B's tab greyed until M2. SELECT moves the
  focus between the chip and the slots, ALGORITHM steps the profile or the slot's algorithm,
  K1..K4 turn the focused section's four values. `panel_knob_param` follows the view that
  shows, so MIDI learn binds the knob the CHIP view turns (AGE for K1 on the chip) and MIDI out
  sends its CC. MIDI's changes show at the next frame. While MIDI learn's frame shows over it,
  SELECT and ALGORITHM still move the focus and step its choice, so K1..K4 pick on the page
  the focus gives. The page is built in a canvas and copied within 200 cells a frame (idle
  6.3k instructions a frame, nothing sent; the busiest frame 17.6 ms of SPI).
- M2e: MIDI's modes (`app/midi_route.h`), set on the new MIDI page (HOME, MIDI) and saved
  with a song in its `MIDI` chunk (its options appended): OMNI (the default, M1's), LIVE
  (one channel), MULTITIMBRAL (channels N..N+2 chip A's voices, each a mono jam voice with
  its own GoatTracker instrument, bend and range, LEGATO; N+3 the instrument on chip B),
  WHOLE-CHIP A (one channel on chip A's three voices: POLY, CHORD or ARP, by frames or the
  MIDI clock) and WHOLE-CHIP B. The player-owning modes move the keys to chip B as a song
  does. On chip A's channels CC 74 and 71 lock its filter until CC 121, and the chip-level
  CCs set chip A's setup. Chip A's jam voices sound once song control (M2c) binds the
  router's player interface; until then they are routed and tracked. The setting is in RAM
  until the settings persist.
- M2e: MIDI clock and transport for the song (`app/midi_sync.h`): the song follows a MIDI
  clock from TRS or USB, its rows on the clock's 16ths (0.03 ms worst in fm1-emu at 120 BPM,
  a fixed 8 ms after the clock), with start, stop, continue, song position (sought in the
  background) and song select; or it leads one over USB with CLOCK OUT (24 a beat, start,
  stop, continue). The MIDI page's CLOCK (AUTO, FOLLOW, OFF) and CLOCK OUT, in RAM until the
  settings persist. Song control places a call at any sample (`song_ctl_align`, held starts).
- M2e: program change with bank select (CC 0 and 32, per channel): bank 0 the channel's
  sound (presets, or a GoatTracker instrument on chip A's channels), bank 1 songs (a request
  for the store's n-th song, taken once songs are on the device), bank 2 the chip's profile
  (0-4 built in; 5-12 USER 1-8, a request until user profiles exist). Bank select is no
  longer learnable. MIDI out puts a preset's program change in bank 0 and can send a song's
  in bank 1.

- M2a Tasks 1-4 and the Task 3b spike build were included in this preview;
  see [Unreleased](#unreleased) for the completed M2a results and the provisional timing policy.
- M2c Tasks 1-5b: GoatTracker 2's `.sng` as SIDOU's song file (decision record 0007), read and
  written with SIDOU's trailer; GoatTracker's packed player in a host 6502 as the reference
  (`host/crates/gt2-ref`); the player in C (`core/player/`), matching it register for register
  on every example.
- M2e Task 1: MIDI realtime and system common messages, song position and song select, and a
  clock follower (a least-squares fit over 96 clocks).
- M2f Tasks 1-3: RED MOON RITE's art from its prototype's drawing code, with the disarm and its
  originality review; the art as run-length sprites in flash; a painter region and a tile
  compositor for pixel scenes.
- The browser demo plays songs (Start, then Space or PLAY), and its Start button waits until
  the page is ready.
- M2c Task 7: parameter locks. A pattern row may lock the cutoff, the resonance, the filter
  mode, its voice's routing or pulse width (written over the player's registers for that
  row, in the audio interrupt) and chip A's character (moved with chip_ctl's glide); the song's
  own values return at the next row. Kept sorted in the LOCK chunk, carried by the pattern
  edits that move rows, dropped by the GT2 part's CRC rule.
- M2c Task 6: the song player in the audio interrupt. PLAY (button 12) plays SIDOU's first
  song, SIDOU LOOP (`assets/songs/sidou-loop.sng`, original, GPL-3.0-or-later), on chip A
  until M2d's transport (the keys move to chip B as M2b's keys_route says, and chip A takes
  the song's setup through chip_ctl first); the player's calls fall at their exact samples (gt2reloc's CIA
  period, a block's render split at the call), so the device's audio equals the host's
  render bit for bit. The packer's analysis is the main loop's, in slices
  (`core/player/gt2_shape.c`), and widens the player's shape for each edit; `song_ctl`
  carries play, stop, continue, mute, shape swaps, hand-overs, jams, edits (at most 8 a
  block, O(1) each) and the call period to the interrupt, and row and note events back.
  The song's 64 KiB content region is first in POOL (`__song_region`); the RAM/POOL boundary
  moved 8 KiB down.
- M2f Task 4: RED MOON RITE, SCENE's sixth piece (SELECT counter-clockwise from FIRE), a
  barbarian duel the song plays: kicks chop, snares parry with a spark, hats shift the guards,
  the bass gives the lead, the arp flares the torches, the cutoff darkens the sky, and bar 4's
  fill is a spinning attack that knocks the other's sword into the flagstones until he pulls it
  free. With no song the keys play it. The prototype's logic in C (`app/scene_rmr.h`, checked
  frame for frame against the script), music hooks over the song's events (`app/scene_song.h`;
  the `SCNE` chunk's voice roles and a new instrument-to-drum table, else guesses), drawn on
  the tile compositor in 21 layers: 98.931 cells a frame on average and 170 at most over a
  minute of the demo song, 8.727 ms of SPI a frame, 908.6k instructions. The song's events are
  drained once a pass in `platform/fm1/main.c` and handed to each listener (the song views' places, SCENE's hooks); `ui_poll` runs a
  view's work between frames (`views_idle`) when it has nothing to send. Goldens scene-rmr,
  scene-rmr-song, -disarm and -stuck. On main `084fea9`, the free-RAM gate measures 15,756 bytes against
  the 9,000-byte gate (M2d, M2a and M2f); the image is 479,584 bytes against M2f's 512,000.
- M2f complete: RED MOON RITE's plan marked done with its results against the budgets
  (`https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2f-scene.md`); `TESTING.md` lists its tests.

### Changed
- M2c Task 8: songs load and save on the store in bounded slices. SONG offers LOAD,
  NEW, 16-character SAVE AS and confirmed DELETE; SAVE in a song view saves the song.
  Unchanged saves write nothing, active saves freeze song edits, and settings schema 4
  remembers the last song after schema 3's THEME byte and schema 2's
  TRACKER ROWS. ABOUT plays SIDOU
  LOOP only with a clean, stopped song and restores the loaded song on close.
  Device edits also enforce a 65,536-byte canonical saved-size cap, trailer included:
  SONG FULL refuses an edit without changing the song. Oversized saved forms are
  refused on load; incremental accounting keeps edits from making songs unsaveable.
  Integrated with the large-text menu/popups and M2e: bank 1 recalls songs in name
  order, stopped; song saves and loads preserve MIDI setup and rows per beat. CHIP
  and MIDI USER selections retain explicit control intent under parameter locks.
  SONG follows both themes' colour roles, and TRACKER refreshes same-shaped recalls
  without displaying a partially loaded model. Refused loads preserve held notes,
  RPN ownership and inherited runtime settings; validation precedes runtime changes.
- M2f Task 4: the compositor's caps came down to 4 cells a run and 8 candidates a scan slice
  (RED MOON RITE's own tiles cost up to 5,930 instructions, and a song's analysis slice may
  share the pass); MIDI learn's frame (`SCREEN_OVER`) keeps the grid's pixel region as it keeps
  the overlays, so the view under it keeps its pixels.
- M2b: a profile or model step (the CHIP view's ALGORITHM, the FX button, CC 25, CC 85)
  prepares the new chip in the background, one slice of at most 40,000 instructions a 10 ms
  tick (7 slices, or 11 when the character's DACs are custom, 4 more the first time the 8580
  is asked for after power-on; one slice a main-loop pass at most), while the old chip plays
  on, and swaps it in when it is whole. No main-loop pass is over the poll allowance any more (the
  reset's pass was up to 471.5k), so a note arriving during a step keeps the normal latency.
  The screens show the model asked for at once.
- M2b: the register ring carries two chips, A and B (chip B's registers 0x40..0x58 and
  pseudo-registers 0xC0..0xC8; the effect slots' name no chip), in one ring so their writes
  stay in order; three sids (A, B and one spare they share, one preparation at a time) and
  three DAC tables (one each chip plays, one a ramp builds into, one build at a time). A sink
  is bound to a chip (`reg_ring_out.chip`); live stays chip-agnostic.
- M2b: UI sounds on chip B's spare voice (M1e Task 6), off by default (the menu's new SOUNDS):
  a blip, a confirm, a chime, a buzz and SAVE's drive chunk, in GoatTracker's sound-effect
  format at 50 Hz. They never take a voice the keys use; off, nothing is written. The menu's
  golden changes (the SOUNDS item), and scene-rule30 and scene-stars with the longer way to
  SCENE in the menu (a later moment of the same pieces).
- M2b: the CHIP view's B tab. SELECT moves up from CHIP into the tabs, ALGORITHM there
  switches A and B, KEYS marks the keys' chip. A tab shows the keys' setup and edits it
  (with no song chip B follows it: FOLLOWS KEYS), but chip A's during a song, which shows and
  edits the song's setup. The effect slots show on both tabs as one shared chain. The CHIP
  goldens change on row 2 (the tabs); chip-b, chip-b-keys and chip-a-song are new. The tab's
  note sits on row 3, and the help line keeps SELECT MOVE ALGORITHM STEP; MIDI learn over the
  song's tab says SONG SETUP: NO CC.
- M2b: the keys play chip A, or chip B while a song plays on chip A (the new menu item KEYS:
  AUTO, the default, or A); the keys' setup travels with them, chip B following it in the
  background (`app/keys_route.h`, `app/chip_ctl.h`), and the keys' chip goes first in the
  register ring so it behaves exactly as one chip alone. LIVE says KEYS:B while the keys play
  chip B, the status screen and the boot banner show both chips (their LCD goldens updated).
  Until M2c a song is a test hook, so the keys always play chip A. With the keys on chip A
  during a song, chip A is the song's: only the voices the keys hold are written. Chip B
  stays in use until its envelopes are at 0, so release tails play out on it.
- M2b: chip B renders on the device beside chip A while it is in use, mixed before the
  effect slots and faded in or out over one block; out of use it is not rendered and the
  output is chip A's bit for bit. It is made at boot with the keys' setup, prepared in the
  background. The LIVE view's tap can follow either chip.
- M2d: the song views' frame (`app/song_view.h`). SEQ (button 11) opens the song views from
  any view and steps through them (STEP, TRACKER, ORDER, INSTR, TABLE; for now a TRACKER
  placeholder with the rows' numbers, also the menu's new second item); PLAY (12) plays and
  stops the song, EDIT + PLAY goes on; REC (13) turns record mode on and off; GLO (7) held
  with note keys 1-3 mutes voices 1-3 of the song and with keys 4-6 solos them, in every view,
  the keys sounding nothing under GLO (`app/panel.h`). In a song view the note keys audition
  the song's instrument on the cursor's voice. Row 0 shows the view, the transport, the tempo
  in BPM, the position and REC; row 1 the voices' waveforms, mutes, solos and envelopes; LIVE's
  top line shows the mutes and solos in the preset's place. The transport reaches the player
  through a small binding (`app/song_transport.h`, bound over `song_ctl` in
  `platform/fm1/main.c`; PLAY's LED follows it). `song_ctl` gains a jam release
  (`SONG_JAM_RELEASE`) and the audition (`song_ctl_audition`): jams that sound with the song
  stopped, the calls running with the sequencer held (`gt2_player.frozen`), chip A taken for
  the song as PLAY takes it and given back two seconds after the last jam; continue takes chip A
  again if it went back after a stop. The note keys now pass through the views
  (`views_note_keys`). The free-RAM gate moves to M2d's floor, 16,000 bytes. The menu, SCENE's RULE 30 and STARS
  goldens are redone (the menu's new item; the pieces' moment moves with the menu's longer
  walk), and TRACKER's, its mute and REC, and LIVE's mutes are new.
- M2d: TRACKER (`app/tracker_view.h`), replacing the placeholder: each voice's pattern in
  GoatTracker's layout (C-401308, `---`, `===`, `+++`, `..`, `...`), silent voices in dark
  grey, the bar's place in its pattern, each voice's orderlist from its entry and the bar
  row's command spelled out; the rows follow the player's row events while the song plays and
  the cursor while it is stopped, as a moving bar (the default) or scrolling (the menu's new
  TRACKER ROWS). The song views read the song through the binding (`song_transport.song`) and
  copy only the rows they built. Its costs over 30 s at tempo 6 and 3 in both modes are in
  docs/art/README.md "TRACKER"; goldens tracker, tracker-play, tracker-mute-rec redone and
  tracker-scroll new; the menu, RULE 30 and STARS again.
- The menu's CHIP item opens the CHIP view; the 6581/8580 choice it held is the view's profile
  picker (and the FX button, as before).
- The EDIT layer (EDIT + K1..K4, SCL, ENV) is no longer a stopgap: it stays in every view as a
  shortcut to the selected effect slot, the one the CHIP view's slot focus shows.
- The fm1-emu credit is reworded so that it fits one About page.

### M2 status (preview)
M2 is partway through; see the progress table in `https://github.com/dsablic/sidou/blob/v0.5.0/docs/plans/2026-10-15-m2-overview.md`.
In this preview: chip B, the song player with parameter locks, TRACKER, RED MOON RITE,
the store, settings and song saves from the panel, SONG's file actions and About's music.
MIDI modes, banked program changes and clock/transport are included. Not yet:
TRACKER and STEP editing, SysEx.
The store's flash timings are the datasheet's until the spike runs on a unit.

### M1 status
M1 (design doc section 14: sound) is done on `main`, with these exceptions.
- **Done:** the SID core against reSIDfp and the five chip profiles (M1b, M1c Task 3); the
  character layer and the post-chip effects, as three stereo slots (M1c Tasks 1, 2 and 5), with
  the CHIP view on the panel (Task 4); the live instrument on the device, playable from the
  keys, knobs and MASTER (M1a); MIDI in on TRS and USB, the CC/NRPN map, expression, MIDI out
  and MIDI learn (M1d); and M1e's art direction page, font, widget and transition framework,
  boot, menus, About cracktro, LIVE's scopes, envelopes and VU, the title cards and SCENE's
  first five pieces (ahead of M2's SCENE view).
- **Deferred to M2 with chip B:** chip B was never in the design's M1 list; the CHIP view's B
  half and M1e Task 6's UI sounds on its spare voice wait for it.
- **Moved to M2:** the character's expert layer (every analogue parameter as its own control
  and NRPN); everything that needs storage: user-saved profiles, MIDI learn's mappings, the
  CARDS option, and the full boot once after an install; and About's music on the SID (design
  doc section 7), which M1e's plan left out and M2c Task 8 now supplies.
- **Kept as an exception (retired in M2b, above):** a chip reset (a profile or model step:
  the CHIP view's ALGORITHM, the FX button, CC 25, CC 85) ran in one main-loop pass of up to
  471.5k instructions (worn at full character), about four times the latency gate's poll
  allowance: a note arriving then waited about 5 ms instead of 3.4.
- **On hardware only:** the whole checklist in `docs/hardware-test.md` is still to be run on a
  unit (install and recovery, the printed labels against the ids, SAVE's id among them, the
  LCD, the audio, TRS and USB MIDI, MIDI out, the latency's feel, the boot guard), and the open
  checks in `docs/hardware.md` (the real CPU clock, cycles against fm1-emu's instructions, the
  audio path from SRAM, the combined waveforms read from flash, the USB retry's stall, the
  interrupt latencies, the second core's RAM).
