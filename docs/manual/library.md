<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# The Library page: the FM-1's files from a browser

The site's [Library](https://dsablic.github.io/sidou/library.html) page looks after everything
in the FM-1's store, the flash it keeps songs, `.sid` tunes and instruments in: it lists the
files, downloads them, sends your own, renames and deletes them, and backs the whole store up to
one `.zip` and restores it. It also exports any song, from the FM-1 or from a file on your
computer, for GoatTracker 2, and each of its instruments as a GoatTracker `.ins`.

It talks to the FM-1 over USB-MIDI with SIDOU's SysEx protocol
([docs/reference/sysex.md](../reference/sysex.md)), which needs **Chrome or Edge** (Web MIDI with
SysEx; Safari has none, and Firefox is not supported). Exporting a song from a file works in any
browser. The songs are read and written by SIDOU's own song code, the same C the FM-1 runs,
compiled to WebAssembly, so a song the page accepts is one the FM-1 loads, and a song it refuses
is refused with the message the FM-1's screen would show (`SNG: TOO BIG (70K OF 64K)`,
`SNG: MULTISPEED 8`, ...). Nothing is uploaded anywhere: the page works in your browser.

Run locally, `tools/web-demo` serves it at `http://localhost:8642/library.html`
([BUILDING.md](../../BUILDING.md#browser-demo-toolsweb-demo)).

## 1. Connect

Plug in the FM-1 with its USB cable, running SIDOU (not in the updater), and press **Connect**.
The browser asks to use your MIDI devices with SysEx: allow it. The page picks the ports named
`SIDOU FM-1`; if it finds none, pick the FM-1's output and input and press **Check this pair**.
Nothing is sent to any port before Connect, and then only to the pair shown.

The line under the buttons names the firmware and says how many files the store holds and how
much room is free. Free space is a guide: the FM-1 says when a file does not fit.

## 2. The files on the FM-1

Each file has its name (as the FM-1's menus show it), its type (song, `.sid` tune,
instrument or RED MOON RITE art; a `LIFTED SOUND` file from a 1.5 preview build is an instrument), its size and its CRC-32 (the same number `crc32` or
zlib gives for the downloaded file). For each:

- **Download** saves it: a song as `.sng`, a tune as `.sid`, an instrument as `.ins`.
- **Rename** asks for the new name (1 to 16 characters: A-Z, 0-9, space and most punctuation).
  The page reads the file, sends it under the new name and deletes the old one only once the new
  one is stored, so a failure on the way leaves the old file as it was. A name the FM-1 already
  has is replaced only after you confirm.
- **Delete** removes it, after you confirm. Back it up first if you may want it again.
- **Open** (songs) reads the song into the export panel below.

**Send files…** picks files from your computer: `.sng` songs, `.sid` tunes and GoatTracker
`.ins` instruments (the page tells them apart by their contents). It asks for each one's name on
the FM-1, from the file's name (uppercase, characters it cannot hold shown as `?`). A song the
FM-1 could not load is not sent, and the page says why. When the FM-1 already has a file of that
name, an identical one is left alone and a different one is replaced only after you confirm. A
sent song is loaded on the FM-1 from the menu: **SONG, LOAD**. A sent tune plays from **SIDS**
([sid-tunes.md](sid-tunes.md#4-play-it)).

**RED MOON RITE art** sends the pictures SCENE's last piece draws (an
[art pack](../reference/art-pack.md), about 40 KB). An FM-1 without them plays SIDOU's logo intro
in RED MOON RITE's place, and its toast says `RED MOON RITE ART: LIBRARY`; once they are sent,
the duel is drawn: **SCENE**, then SELECT to RED MOON RITE. A store FORMAT erases them with the
rest. **Send files…** takes another pack (`.sidart`) too, and sends it under the piece's name
after checking it is RED MOON RITE's. To make your own pack from PNGs, use the
[art pack builder](art-packs.md).

While a song (or a tune) plays on the FM-1, or a computer records its USB audio, the FM-1 writes
nothing, so the music never dips: the page says it is waiting for the FM-1 to be quiet until you
stop the song. When the store is tidying itself the page waits and tries again on its own.

## 3. Back up and restore

**Back up all** reads every file and saves one `.zip`, named for the day
(`fm1-backup-2026-10-30.zip`). It holds each file under its name (`IRON RITE.sng`,
`SANCTION.sid`) and a `sidou-backup.json` that keeps the FM-1's exact names and types, so a name
with a character your computer's files cannot have comes back as it was.

**Restore a backup…** sends a backup's files back. Files the FM-1 holds identically are left
alone; when some are there with different content the page asks once whether to replace them
(Cancel keeps the FM-1's). A restore deletes nothing. A `.zip` you made yourself works too: its
`.sng`, `.sid` and `.ins` files are named from their file names, and anything else is left out
and listed.

The FM-1's private files are never listed by the FM-1, so the page never reads, backs up or
touches them: a song or an instrument it is importing over USB (`MIDI SONG`,
`MIDI INSTRUMENT`), and the copy of an imported song it keeps until you SAVE AS.

## 4. SIDOU's sounds

The section **3. SIDOU's sounds** lists sixteen LAB sounds made with SIDOU's own pages (they use
the step table, the LFOs, the layers and the filter envelope; none comes from another synth's
bank). **Send to FM-1** sends them as one song, `SIDOU SOUNDS`, as any song is sent (an identical
one is left alone). On the FM-1: menu, SONG, LOAD it, SEQ to INSTR, PRESETS to a sound and **ENV**:
LAB opens with the sound exactly as made (`PULLED I03`), and SAVE keeps it as a USER sound. The
song is also there to download. The sounds are defined in `host/crates/sidou-patch/src/sounds.rs`,
and the song in `assets/sounds` is written from them (its test, `SIDOU_SOUNDS_UPDATE=1`).

## 5. A sound from a prompt

Any language model can design a LAB sound for you: ChatGPT, Claude, Gemini or one on your own
computer. **Copy instructions** puts SIDOU's instructions for it on the clipboard (they are also at
[dsablic.github.io/sidou/llms.txt](https://dsablic.github.io/sidou/llms.txt), so you can tell a
model that reads the web "read dsablic.github.io/sidou/llms.txt and make me a squelchy acid
bass"). Paste them into a chat and ask for a sound. The model answers with a patch, a short JSON
text ([the format](../reference/patch-json.md)), and a link.

Paste the answer in the box (all of it: the page finds the patch in it) and press **Check**, or
open the link. The page checks the patch with the FM-1's own rules: every field's range, a sound
LAB can hold, and heard when played. A refusal is one line naming the field,
what is wrong and what is allowed (`filter.resonance: 20 is too high. Allowed: 0 to 15.`): paste
it back to the model and it fixes the patch. The page plays every sound on both chip models before
taking it: one neither makes heard is refused, one only one chip hears is taken with a warning.

- **Preview** plays it here, as the song player plays it (LAB plays all of it, its effects too).
- **Send to FM-1** sends it as a one-instrument song named after the sound. On the FM-1: menu,
  SONG, LOAD it, SEQ to INSTR, PRESETS to instrument 01 and **ENV**: it opens in LAB; SAVE keeps
  it as a USER sound.
- **Copy link** gives the patch as a link to share; **Download .sng** saves the song.

Ask for several sounds at once ("a drum kit") and the model answers with a **bank**, up to sixteen
patches and a song name: the page checks each (a refusal names the patch, `patches[2].…`), the
menu beside Preview picks the one to hear, and Send to FM-1 sends them as one song, an instrument
each. **All sixteen as a bank (JSON)** above shows SIDOU's sounds that way.

Ask for a pattern ("a 16-step acid line", "a breakbeat") and the model answers with a **STEP
pattern**: one lane of up to four pages, its notes or drums, slides, accents and chances, and its
instrument (a patch, or the NEW song's kit). Preview plays it (press again to stop); Send to FM-1
sends it as a song, the NEW song with that lane written: on the FM-1, SONG, LOAD it, and SEQ
opens STEP on it.

A patch link carries the patch after its `#`, which the browser never sends to a server. Opening
one fills the box, checks and previews the patch, and sends nothing until you press Send to FM-1.
Each of SIDOU's sixteen sounds above has a **JSON** button that opens it here as a patch, to see
the format or to change it, and an instrument of an open song that holds a LAB sound (one LAB's
REC sent, or one of the sixteen) has **Patch** beside it. Give the patch to the model with the
change you want ("darker"): the instructions tell it to keep everything else. For one of your
USER sounds, press **USER sounds** beside Refresh in section 2: the page reads the sixteen sounds
LAB kept (read only; the FM-1 never lists that file) and lists U01 to U16 by name, empty slots
greyed; pressing one opens it here as a patch, with Preview, Copy link and the text to edit or give
to the model. With none kept it says "No USER sounds yet: keep one with SAVE in LAB."
`sidou-sysex user-sounds [--out DIR]` writes them as one `.json` patch per used slot
(`--file PATH` reads a saved file instead); `sidou-sysex patch FILE.json --out DIR` makes the same song (and its
`.syx`) on a computer.

## 6. Export a song

Drop a `.sng` on the page, choose one, press **Open** next to a song on the FM-1, or **Open the
FM-1's current song** (what it has loaded now, with the changes you have not saved). The panel
shows the song's name, author, format and contents, and three ways to take it away:

- **Download .sng**: the song as the FM-1 saves it, SIDOU's settings (the chips' setup, the
  effect slots, parameter locks, MIDI, SCENE and the rest) kept in a trailer that GoatTracker 2
  skips over. This is the one to keep, and to send back to an FM-1.
- **Plain GoatTracker .sng**: the song without SIDOU's trailer, for tools that refuse anything
  after the song. GoatTracker reads a plain file's channel count from the file itself, and a few
  songs read as the other count (a 3-channel song as a 6-channel GoatTracker Stereo one, or the
  other way): only SIDOU's trailer tells them apart. The page checks the plain file as GoatTracker
  would read it and warns before saving such a file (`SNG: READS BACK AS STEREO`).
- **Send to the FM-1…**: the song, with its trailer, under a name you give.

Each instrument has a **GTI5** button: GoatTracker's instrument file (`.ins`, the GTI5 format),
with the rows of its wavetable, pulse, filter and speed tables, from the row the instrument starts
at. An instrument whose tables reach back before that row, or into a table it has no start in,
cannot be cut out on its own: its button says it cannot be exported. The FM-1's own export (SysEx
GET of an instrument) uses the same code.

6-channel GoatTracker Stereo songs are read and kept as they are.

## 7. Convert a .sid tune into a song

Drop a PSID or RSID `.sid` on **A .sid tune: convert it to a song**. The page reads its header (title,
author, chips, clock, sub-tunes), and **Convert** runs the chosen sub-tune for the length chosen
(30 s to 2 minutes, 60 s by default) and writes a song you can edit. What it does, what it
leaves out and how close it comes: [Convert a tune into a song](sid-tunes.md#6-convert-a-tune-into-a-song).

- **Play the original** and **Play the conversion**: the tune as SIDOU's SID plays its writes, and
  the song as the FM-1's player plays it, one after the other to compare.
- **Download .sng**, **Send to the FM-1…** and **Edit**: as for any song (section 6).

The panel lists the tempo, the instruments and patterns, how many of each voice's notes the FM-1's
player plays on time, and what the conversion simplifies. Nothing leaves the browser.

### The tune's sounds

Below the notes, **Sounds in this tune** lists the instruments the conversion found as LAB sounds,
voice by voice: a name (`A1.3 PUL`: the voice, the instrument's number, its last wave), how many
notes use it, and a short description (the waves in order, a pulse sweep, a filter, an arpeggio,
pitch steps). Each says what LAB could not hold of it, for instance that the wave table was cut
to LAB's 16 steps, that the pulse sweep became a triangle PWM, or that the tune filtered one voice
and LAB filters all three. A sound that LAB's rules refuse is listed with the reason, and can be
opened as text but not played.

- **Listen** plays a note on the sound, as the FM-1 plays it.
- **Keep** adds it to **Sounds you kept**, up to 16, in this browser only (it stays across visits;
  nothing is uploaded). **All as a bank (JSON)** opens the kept sounds as one bank in section 5,
  to preview, send as one song or copy.
- **Edit as text** opens it in section 5 as a `sidou-patch/1` patch, to change by hand or by
  asking a model.
- **Send to the FM-1…** sends it as a one-instrument song, as a patch is sent: on the FM-1, SONG,
  LOAD it, SEQ to INSTR, then ENV opens it in LAB, and SAVE keeps it as a USER sound.
- **Copy link** copies a `#patch=` link that opens it on this page.

The sounds are the original's music: the copyright note below applies to them as to the song.
