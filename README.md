<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<p align="center"><img src="assets/logo/metal-chrome-lettering-2x.png" alt="SIDOU, in spiked metal letters with a red to white chrome bevel and a purple shadow" width="452" height="126"></p>

# SIDOU

[![CI](https://github.com/dsablic/sidou/actions/workflows/ci.yml/badge.svg)](https://github.com/dsablic/sidou/actions/workflows/ci.yml)

SIDOU is free firmware that turns the M-VAVE FM-1 into a C64 SID music machine. It has two
SID chips, each with its own character: age, DAC sloppiness, thump and filter bleed. It
plays and saves GoatTracker 2 songs, so a song made on the panel opens in GoatTracker and a
GoatTracker song plays on the device. You write songs on the panel with STEP and a tracker,
and you can play the chip live from the keys or over MIDI.

<p align="center"><img src="docs/media/sidou-screens.png" alt="Eight screens of SIDOU on the FM-1's LCD: the boot title, LIVE playing a song with the keys on chip B, the TRACKER, STEP, the CHIP view, the RED MOON RITE scene, an ORDER list and an instrument page" width="1002"></p>

*The boot title, LIVE, TRACKER, STEP, CHIP, the RED MOON RITE scene, ORDER and INSTR, from the
screenshots the tests check.*


[![SIDOU in 80 seconds](docs/media/videos/sidou-intro.webp)](https://dsablic.github.io/sidou/videos.html#sidou-intro)

**Watch:** [SIDOU in 80 seconds](https://dsablic.github.io/sidou/videos.html#sidou-intro) · [What's new](https://dsablic.github.io/sidou/videos.html#whats-new) · [all the how-to videos](https://dsablic.github.io/sidou/videos.html) · [the cheat sheet](https://dsablic.github.io/sidou/cheatsheet.html)

## What's new

Every release and what it brought is in [CHANGELOG.md](CHANGELOG.md), with each release's notes and
package on the [releases page](https://github.com/dsablic/sidou/releases); what comes next is in
[docs/ROADMAP.md](docs/ROADMAP.md).

## What you can do

- **Play the SID live.** Four presets (SAW LEAD, PWM BASS, SYNC LEAD, NOISE PERC) and DICE,
  which rolls a new sound at each turn. Cutoff, resonance, the sound's own control and the
  release are on K1 to K4. Like a roll? Open LAB and press SAVE: it keeps up to 16 USER sounds.
- **Shape the chip.** The CHIP view picks the model (6581 or 8580) and a profile, and sets
  its character: age, DAC, thump and bleed. Three effect slots (distortion, modulation, FX)
  follow the chip in stereo.
- **Shape a sound and keep it (LAB).** ENV, LFO and FX on LIVE open LAB: ten
  pages (OSC, ENVELOPE, FILTER, FILTER ENV, MOD, LFO, FX, MACRO, LAYERS, TABLE) draw what their four cards do,
  so you turn K1 to K4 and see it: a filter LFO on FILTER, a filter envelope that sweeps the cutoff
  on every note, the arpeggio's rate on MOD, two free LFOs on LFO (triangle, saws, square or sample and hold, on
  the pitch, pulse width, cutoff or volume), links on MACRO that make the resonance follow the
  cutoff and the PWM follow the width, and on LAYERS up to three oscillators on one key, each with
  its own waveform, envelope, pulse, transpose, detune and level, and on TABLE a step table of up to 16
  waveform and pitch steps that plays on every note. EDIT's tap compares A and B, holding
  EDIT while you play peeks at A, EDIT + LFO undoes (16 steps), EDIT + ARP varies a page and
  EDIT + SCL rolls the voice (neither is ever silent). One SAVE keeps the sound as one of 16 USER
  sounds, which PRESETS plays after DICE; EDIT + SAVE names it on the keys. A slot turned to OFF
  on the FX page bypasses the effect ([shape a sound in LAB](docs/manual/lab.md)). REC in LAB
  sends the sound to the song as a GoatTracker instrument while it plays, and ENV on INSTR pulls
  one back into LAB.
- **Bring SidStation and MIDIbox SID patches.** `sidou-sysex import` turns an Elektron
  SidStation or MIDIbox SID V2 bank into songs of sixteen patches each, and a report of what
  each keeps. On the FM-1, ENV on INSTR pulls a patch into LAB as a layered sound, filter
  envelope and step table and all, and SAVE keeps it ([import patches](docs/manual/import.md)).
- **Use two SIDs.** Songs play on one chip while the keys play the other, on top of the song.
- **Make songs on the panel.** STEP is a drum-machine view of a pattern, and a NEW song comes
  with a SID drum kit (kick, snare, hats, clap, toms, rim) and C64-style digi drums to put on
  its lanes. TRACKER is GoatTracker's layout, one voice at a time. ORDER, INSTR and TABLE edit
  the rest, and INSTR says what each table pointer plays (`PUL +0 +4 +7`). REC records the keys and the filter knobs while the song plays, each note where you
  played it against what you heard, and parameter locks are on STEP, with a chance for each step;
  a held step sounds with its locks and plays again on each new note and waveform, and a held step and FX slides it into the next note, a held
  step and ENV accents it. ENV copies a page of steps and LFO pastes it onto any lane and page, locks and all, and EDIT+LFO undoes the paste. TABLE's ARP helper writes arpeggios as wavetable rows, and the
  keys play the draft before you save it. MUTATE, DICE (density, range, scale, rhythm and a root
  for each lane) and a filter sweep write patterns in STEP and TRACKER; a lane given the ARP role
  rolls chords (shared wavetable chord programs, C64 style), an ACID lane a bassline with
  slides and accents, and a BASS+DRUMS lane a kick and snare that each
  turn into the bass, on one voice. STEP's GROOVE page, the page after the
  pattern's last, has a knob each and no held keys: SWING shuffles the song's eighths or
  sixteenths, whichever it plays (light, shuffle or hard, heard as you turn), as GoatTracker's
  funktempo, so it swings the same in GoatTracker, a lane's HITS and ROTATE
  spread a number of hits evenly over it (Bjorklund's rhythms) as real steps, and RATCHET plays a
  picked step two to four times in its row (a shared copy of its instrument that GoatTracker
  plays too).
- **Punch a playing song.** FX on any song view, or on LIVE while a song plays, opens PUNCH, whose first six note keys are held
  pads, several at once: MUTE, FILTER SLAM (the filter shut at full resonance), PITCH DIVE (a
  tape stop, an octave down in half a second), STUTTER (the beat repeats; let go, the song is
  where it would have been), ECHO THROW (sent into a delay whose echoes ring on after) and CHIP
  SWAP (the song on the other SID model). Each is undone the moment its key is let go, and
  nothing is written into the song ([punch a playing song](docs/manual/punch.md)).
- **Queue the next part on the bar.** On ORDER, while the song plays, PLAY on another entry
  queues it: every voice goes there at the end of the bar (or of the pattern, if sooner), on the
  beat, with an external clock too. ORDER marks it NEXT and STEP and TRACKER say `NEXT 05` until
  it starts; PLAY on it again, or on the playing entry, stops.
- **Keep GoatTracker 2 songs.** SAVE writes a `.sng` to the device's flash. Power loss does not
  corrupt it.
- **Play `.sid` tunes.** SIDOU's own 6502 plays PSID tunes (one or two SIDs, PAL or NTSC) from
  the device's flash: the menu's SIDS lists them, NOW PLAYING shows the tune, its songs and its
  voices, with mute and solo, pause and stop, and MIDI start, stop and continue
  ([put a tune on the FM-1 and play it](docs/manual/sid-tunes.md)). K1-K4 bend a playing tune
  live: its cutoff, its resonance, and a voice's waveform. Press REC and a voice's key
  to lift its last note into LAB, where SAVE keeps it as a sound of your own
  ([lift a sound](docs/manual/sid-tunes.md#5-lift-a-sound)).
- **Keep the FM-1's store from a browser.** The site's [Library](https://dsablic.github.io/sidou/library.html)
  page lists everything on a connected FM-1 (songs, `.sid` tunes, instruments) with its size and
  CRC and the free space, downloads, sends (an identical file is left alone, a different one
  replaced only after you confirm), renames and deletes files, and backs the whole store up to one
  `.zip` and restores it. It exports any song, from the FM-1 or a file, as a `.sng` with SIDOU's
  settings or as a plain GoatTracker file, and each instrument as a GoatTracker `.ins`, with SIDOU's
  own song code compiled to WebAssembly, so it accepts and refuses what the FM-1 does
  ([the manual](docs/manual/library.md)). It also offers SIDOU's own sixteen LAB sounds (a table
  kick and snare, a chip chord, wobble and acid basses, LFO strings, layered saws and more) as one
  song to send: ENV on INSTR opens each in LAB. Its USER sounds button reads the sixteen sounds LAB
  kept on the FM-1 (read only) and opens each as a patch to listen to, link, edit as text or put in
  a bank or a song; `sidou-sysex user-sounds` writes them as one patch file each.
- **Turn a `.sid` tune into a song.** The Library page runs a PSID or RSID tune with SIDOU's own 6502
  and writes it out as an editable GoatTracker song: rows at the tune's tempo (swing as
  funktempo), notes, a handful of instruments a voice with their wave, pulse and filter tables,
  and patterns that repeat where the tune does; six-voice tunes use both chips. The original and
  the conversion play side by side, the page says how many notes come back on time and what it
  simplified, and the song downloads, opens in the editor or goes to the FM-1; the tune's
  instruments come as LAB sounds to listen to, keep, edit as text, send or link; nothing is
  uploaded, and a conversion keeps the original's copyright
  ([convert a tune](docs/manual/sid-tunes.md#6-convert-a-tune-into-a-song)).
- **A sound from a prompt.** Any language model (ChatGPT, Claude, Gemini or a local one) designs
  a LAB sound from a few words with SIDOU's [instructions](docs/prompt-to-patch.md) (served as
  [llms.txt](https://dsablic.github.io/sidou/llms.txt)): it answers with a short JSON patch in
  musical units ([the format](docs/reference/patch-json.md)) and a patch link. The Library page
  checks it with the FM-1's own rules (each refusal one line naming the field, to paste back),
  plays it, and sends it as a one-instrument song LAB opens with ENV; no sign-in, nothing stored.
  Any of the sixteen sounds, or a LAB sound in a song, shows as a patch to change; several at once
  come as a bank of up to sixteen, sent as one song; and a STEP pattern (a bassline or a beat with
  slides, accents and chances) comes as a song that opens on STEP and plays; and a whole song (sections
  of notes and drums on a step grid, patches as its instruments and a play order, from
  [llms-song.txt](https://dsablic.github.io/sidou/llms-song.txt)) comes as a song the page previews,
  opens in the editor and sends. `sidou-sysex` does
  the same on a computer and sends to the FM-1, for coding agents too ([docs/ai](docs/ai/README.md)).
- **Edit a song in the browser.** The site's [editor](https://dsablic.github.io/sidou/editor.html)
  opens a song from a file or the connected FM-1 and edits its instruments, tables, patterns and
  orderlists with the FM-1's own song code (an edit the FM-1 would refuse is refused, parameter
  locks move with their rows), with undo; it previews an instrument from the keys, a pattern or
  the song with SIDOU's own player, its chip setup and effect slots, and saves the song to the
  FM-1 under a name or loads it there at once ([the manual](docs/manual/editor.md)).
- **See and play the FM-1 from a computer.** The site's [Live Link](https://dsablic.github.io/sidou/link.html)
  page shows the FM-1's screen live, pixel for pixel, and presses its buttons and turns its
  encoders over the USB cable, with the mouse or the computer keyboard (piano keys on two rows,
  arrow keys for navigation, Enter/Esc/Space for buttons; Chrome or Edge; [the manual](docs/manual/live-link.md)).
- **Take a song into a DAW.** The site's [Songs to MIDI](https://dsablic.github.io/sidou/midi.html)
  page turns any GoatTracker 2 `.sng`, from a file or read straight from the connected FM-1 (the
  current song, or one stored on it), into a `.mid`, a MIDI channel a SID voice, with the notes where
  GoatTracker's player puts them, wavetable arpeggios included.
- **Your songs on a real SID (ASID).** ASID OUT on the MIDI page sends a playing song's SID registers
  over USB, frame by frame, for a box with a real chip that takes ASID; a computer passes them on.
  Tested against the ASID specification and in the emulator, not yet with a real box
  ([midi.md](docs/reference/midi.md#asid-out)).
- **Play from MIDI.** Notes on every channel, CCs for the main controls, program change for
  presets, USER sounds and songs, and an NRPN for every LAB card, so a DAW can automate each
  ([midi.md](docs/reference/midi.md)). The wheel and aftertouch add vibrato.
- **Four parts from a DAW (MULTI).** Three tracks play chip A, a monophonic part each with its
  own LAB sound (a preset, a USER sound, the keys' sound), picked by program change, with its
  own bend, wheel and aftertouch; a fourth plays the polyphonic instrument on chip B. The MIDI
  page names each channel's sound ([SIDOU from a DAW](docs/manual/daw.md)).
- **One sound on chip A's three voices (WHOLE A).** One track plays a LAB sound on all three
  of chip A's voices: as chords (POLY), a whole chord from one key (CHORD) or an arpeggio at a
  rate or the DAW's clock (ARP), the sound picked by program change or on the MIDI page; a
  second track plays the instrument on chip B.
- **Play over Bluetooth.** Turn BLUETOOTH on in SETTINGS and a Mac, an iPad or a phone finds
  SIDOU as a Bluetooth MIDI device, no pairing: notes, CCs and clock in, the panel out, as over
  USB ([controls](docs/reference/controls.md)). Or set it to KEYBOARD and SIDOU connects to a
  Bluetooth MIDI keyboard you pick on DEVICES: it pairs when the keyboard asks, keeps the bond and
  connects again after a power cycle or when the keyboard comes back in range. It is off by
  default, and while it is off the radio never starts.
- **Plug in a USB keyboard (experimental).** Set SETTINGS' USB to KEYBOARD and the FM-1's port
  hosts a class-compliant USB-MIDI keyboard, controller or synth through a USB-C OTG adapter
  (one with a charging socket powers it: the FM-1 does not); the toast names it, and it plays
  like any MIDI input. USB-C docks and hubs on a USB-C cable do not work; not yet proven with a
  keyboard on a real FM-1. Every power-on starts as COMPUTER, so installs always find the FM-1.
- **Record over USB.** The FM-1 is also a USB audio input, with no driver, on a computer or an
  iPad: a DAW records what the line out plays, in stereo at 44.1 kHz, over the same cable
  as USB-MIDI.
- **Look at it.** SCENE plays along: DEMO (the logo between starfields), FIRE, PLASMA, SCOPE (the chip's
  voices as glowing oscilloscope traces) and RED MOON RITE, a barbarian duel
  that fights to a song's drums or to the notes you play. Its art is a file the Library page sends to the FM-1, and until it arrives SIDOU's logo intro
  plays in its place; the [art pack builder](https://dsablic.github.io/sidou/art.html) makes your
  own from PNGs.
- **Learn it from the device.** A first-run tour, and a help card on every screen.

Eleven openly licensed tunes for the store, a starter pack, are in [assets/starter](assets/starter),
and one `sidou-sysex sid --pack` command makes them a single upload
([the manual](docs/manual/sid-tunes.md#the-starter-pack)). STATUS shows how much of the CPU the
6502 takes, and on its CORES page the FM-1's second core, which renders chip B and halves the
audio's load on the first.

## Try it in your browser

**<https://dsablic.github.io/sidou/>** runs the newest build in an emulated FM-1 (it follows the main branch, so it can be ahead of the latest release)
([fm1-emu](https://github.com/joakimeriksson/fm1-emu)). Play it from the computer keyboard,
the mouse, touch or a MIDI keyboard (Web MIDI). The emulated FM-1 keeps its flash in the
browser, so your settings and songs survive a reload. The page can export and import that
flash.

## Install

Installing is at your own risk, and SIDOU comes with no warranty; the official firmware is one
install away, and holding OCT- at power-on is a rescue ([docs/flash-day.md](docs/flash-day.md)).
SIDOU runs on every FM-1, including newer units with the UC25HQ80 flash ([Felucca#320](https://github.com/hugelton/Felucca/issues/320)).

1. Download the `sidou-<version>.fwsc` file from the [latest release](https://github.com/dsablic/sidou/releases/latest).
2. Install it with Felucca's installer (`fm1_install.py sidou-<version>.fwsc`). While it writes,
   the FM-1 shows a bar and a percent; if an install is cut off, even while it writes, the unit
   starts in UPDATE MODE: run the installer again and it finishes. The unit then shows up on USB as "SIDOU FM-1", and
   later versions install over it the same way. **Coming from another firmware?** If a save says
   STORE FOREIGN, its data still fills the area where SIDOU keeps songs: in SETTINGS, go to STORE,
   press SAVE, then SAVE again. That erases the other firmware's data, so back it up first.
3. **Back to stock:** install M-VAVE's official `FM-1.fwsc` the same way: V15, or V16, the one
   M-VAVE offers now (with a Felucca installer that knows V16, [flash-day.md](docs/flash-day.md#the-way-back-to-stock)).
   V16 also writes over the area where SIDOU keeps its songs.
4. **Recovery:** if the unit does not boot, hold OCT- alone while switching on, for about a
   second (this works over an unfinished install too). That enters the chip's ROM boot mode, and the unbricker (`tools/fm1-unbrick-mac`, or
   MvaveFM1Unbricker) can restore a package. It needs nothing of SIDOU.

The installer has no backup, so save your songs first (see below). The
[hardware checklist](docs/hardware-test.md) says what has passed on a real unit and what has
not.

## Controls

On LIVE:

| Control | Does |
|---|---|
| Note keys | play the chip (F3 to G5 at the current octave) |
| OCT- / OCT+ | octave down and up |
| K1, K2 | cutoff, resonance |
| K3 | the sound's own control: pulse width, decay or sync ratio |
| K4 | release |
| PRESETS | the preset (DICE after the fourth); held notes play again on it |
| SELECT / ALGORITHM | the knob page (TONE, DIST, MOD, FX) / the chip profile (the 6581s and the 8580) or the effect's algorithm |
| EDIT held + K1 to K4 | the selected effect slot's amount, A, B and mix |
| SCL | the next effect slot (a popup names it and its effect where the slot is not on screen) |
| ENV / LFO / FX | open LAB at its envelope, modulation or effects page (FX on a song view, or on LIVE while a song plays: PUNCH, six held effect pads on the first six keys) |
| MASTER | volume |
| SEQ | the song views, back to the one you used last; again: STEP, TRACKER, ORDER, INSTR, TABLE |
| PLAY / REC | play and stop the song (with a `.sid` tune loaded, the tune; EDIT held pauses it; on ORDER while it plays, another entry is queued for the bar's end) / record mode |
| SAVE | in the menu: opens the highlighted item; in a song view: saves the song |
| HOME | the menu from LIVE, back one view elsewhere (settings are under SETTINGS in the menu) |

**In LAB**: K1 to K4 are the page's four cards and ALGORITHM its choice; SELECT, or
ENV, LFO and FX, change the page; SAVE keeps the sound as a USER sound; tap EDIT for A/B, hold it
and play to peek at A; EDIT + LFO undoes, EDIT + ARP varies, EDIT + SCL rolls, EDIT + SAVE names;
REC sends the sound to the song (EDIT + REC over INSTR's instrument); HOME goes back to LIVE
([shape a sound in LAB](docs/manual/lab.md)).

**Hold HOME on any screen for its help card**: it says what each control does there, for what the screen is doing (SELECT turns a two-page card). Every control, every screen and every MIDI
message is in [docs/reference/controls.md](docs/reference/controls.md) and
[docs/reference/midi.md](docs/reference/midi.md).

## Songs and GoatTracker

SIDOU's songs are GoatTracker 2 `.sng` files ([format notes](docs/reference/song-format.md)).

- **On the device:** SAVE in a song view stores the song in the FM-1's flash. The menu's SONG
  item loads, creates, saves under a name and deletes songs.
- **Over USB:** SysEx GET reads a song from the device and PUT writes one to it
  ([protocol](docs/reference/sysex.md)); while a song plays, an upload waits for quiet so the
  music never dips.
- **Screen mirror (FM-1 Live Link):** a computer can show the FM-1's screen and press its
  buttons over the same USB-MIDI port ([protocol](docs/reference/live-link.md), open to the other
  FM-1 firmwares); the site's [Live Link](https://dsablic.github.io/sidou/link.html) page is the
  viewer.
- **The showcase songs:** a fresh install lists only the built-in SIDOU LOOP. The
  [Songs page](https://dsablic.github.io/sidou/songs.html) of the browser demo sends
  CHROME COMET, IRON RITE, NEON HIGHWAY and PAPER LANTERNS ([`assets/songs`](assets/songs/)) to a
  connected FM-1 in one click (Chrome or Edge: Web MIDI with SysEx; Safari has none). Run locally,
  `tools/web-demo` serves it at `http://localhost:8642/songs.html`.
- **Your own files:** the [Library](https://dsablic.github.io/sidou/library.html) page lists,
  downloads, sends, renames, deletes, backs up and restores the FM-1's files, and exports a song
  for GoatTracker 2 with its instruments, and converts a `.sid` tune into a song
  ([docs/manual/library.md](docs/manual/library.md)); the
  [editor](https://dsablic.github.io/sidou/editor.html) edits a song and saves it back
  ([docs/manual/editor.md](docs/manual/editor.md)).
- **Your own RED MOON RITE:** the [art pack builder](https://dsablic.github.io/sidou/art.html)
  replaces the duel's fighters, swords, skies, arena and status bar with your PNGs (a template
  per slot to paint over), previews them with the firmware's own drawing code, and downloads the
  `.sidart` or sends it to the FM-1 ([docs/manual/art-packs.md](docs/manual/art-packs.md)).
- **On your computer:** the `.sng` opens in GoatTracker 2, and a GoatTracker 2 song put on the
  device plays there if it fits the device's limits. The device refuses one it cannot play, with
  a message.

## For developers

- [BUILDING.md](BUILDING.md): building the host tools, the firmware and the package.
- [TESTING.md](TESTING.md): the test layers, and what a failure means.
- [docs/videos.md](docs/videos.md): the how-to videos, made from the recipes in the emulator
  (`tools/make-videos`).
- [docs/decisions/](docs/decisions/): decision records, starting with
  [0001](docs/decisions/0001-test-and-benchmark-harness.md) (C on the device, Rust for host
  tooling) and [0002](docs/decisions/0002-m0-sid-cost.md) (M0 SID cost).
- [docs/hardware.md](docs/hardware.md) and [docs/hardware-test.md](docs/hardware-test.md):
  the FM-1, and the checklist for a real unit.
- [CONTRIBUTING.md](CONTRIBUTING.md): how to report bugs and send changes.

**In the emulator** (no hardware needed). Build the firmware and the package
([BUILDING.md](BUILDING.md)), then, from `host/`:

```sh
SIDOU_FM1_BUILD=$PWD/../build/fm1 cargo nextest run --release -p emu-gate
```

(`cargo install --locked cargo-nextest` once; plain `cargo test --release -p emu-gate` also works, more slowly.)

The tests boot the firmware and the package in fm1-emu, play the keys,
knobs and MIDI, and check the sound and the screen
([TESTING.md](TESTING.md)). `build/fm1/sidou_package.wav` is what the
package plays with the A4 key held from power-on. fm1-emu's own command
line runs the package too (`fm1-emu --fwsc build/fm1/sidou.fwsc --ms 10000`).

To run your working tree's firmware in the browser (Docker, Rust and Python 3 needed;
[BUILDING.md](BUILDING.md), "Browser demo"):

```sh
tools/web-demo          # builds everything, then serves http://localhost:8642/
```

## Status and roadmap

The releases and what each brought: [CHANGELOG.md](CHANGELOG.md). What comes next:
[docs/ROADMAP.md](docs/ROADMAP.md).

Installs, updates, the way back to stock, the OCT- recovery, MIDI and SysEx over USB, the song views, REC and `.sid` playback ([its flash day](docs/hardware-results/2026-10-25-m3-flash-day.md)) have run on a real unit, and so has Bluetooth MIDI (notes in and CCs out, a link dropped with a note held, an hour of two SIDs with saves during the link) and a Bluetooth keyboard (a Korg microKEY Air paired, played, lost and found again, and reconnected after a power cycle); the first-run tour is still to be checked there. See the
[roadmap](docs/ROADMAP.md) and the
[design document](docs/plans/2026-10-14-sidou-design.md).

## Credits and licence

SIDOU stands on [Felucca](https://github.com/hugelton/Felucca) (the FM-1 platform code and
installer), reSID and reSIDfp (the SID models), [GoatTracker 2](https://sourceforge.net/projects/goattracker2/)
(the song format), and [fm1-emu](https://github.com/joakimeriksson/fm1-emu) (the emulator the
tests and the browser demo run on). The full list is in [CREDITS.md](CREDITS.md).

SIDOU is an independent community project. It is not affiliated with
M-VAVE or with Commodore trademark holders.

SIDOU is free software under the GNU General Public License v3.0 or later.
Third-party components keep their own licences. See [LICENSING.md](LICENSING.md)
and [CREDITS.md](CREDITS.md).
