<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# RSID tunes into songs on the site

Agreed by the owner on 2026-12-25, with both recommendations at the end.

## What it does

The Library page's `.sid` converter takes RSID tunes as it takes PSID ones: drop the file, listen
to the original, convert, listen to the song, take its sounds, send it to the FM-1.

- **Nothing new to learn.** The same section, buttons and notes. Only the sentence that says RSID
  is not converted goes.
- **Site only.** The firmware does not change and still refuses to play an RSID file.
- **The music converts, digi samples do not.** A tune with samples gives its three voices, and the
  page says the samples are left out, as it does for PSID.

## Why RSID needs more

A PSID file names a play routine, and SIDOU calls it once a frame. An RSID file names only a start
address. The tune then sets up the C64's timers and interrupts itself, as it did in its game or
demo, and may never return. So the page must run a small C64: the processor all the time, and the
chips that interrupt it.

## What is emulated

| Part | How far |
|---|---|
| 6502 | SIDOU's own (`core/cpu6502`), unchanged, run one instruction at a time |
| CIA 1 and 2 | timers A and B, one-shot and continuous, B counting A, the interrupt flags and masks; CIA 1 to IRQ, CIA 2 to NMI |
| VIC | the raster line, the raster compare and its interrupt |
| KERNAL | its interrupt entry and exits (`$0314`, `$0318`, `$EA31` and the exits after it, `$FEBC`), done by our code; no Commodore ROM is used or shipped |
| Start state | as the format's specification says: bank `$37`, CIA 1 timer A running at 60 Hz with its IRQ on, raster `$137` with its IRQ off, `$02A6` for PAL or NTSC |
| SID | as for PSID: the writes captured, `$D41B` and `$D41C` answered, a second SID kept |

**Left out:** the cycles the VIC takes from the processor, sprites, time of day, and the serial and
tape lines. A tune that times itself by counting those can drift, which matters for samples and
rarely for notes.

**Refused, each with its reason on the page:** a C64 BASIC tune, which needs Commodore's BASIC; a
tune that calls another KERNAL routine, naming the address; and a tune that jams the processor.

## How

1. **`core/psid/rsid_env.c`**, built for the site and the host tests, not for the FM-1. After each
   instruction it moves the timers and the raster on, and takes a pending IRQ or NMI. Measured on a
   Mac, native code: a minute of a C64 in 0.13 s, against 0.06 s in one run.
2. **The parser** (`core/psid/rsid_file.c`) adds the RSID header's rules around `psid_parse`.
   `psid_parse` itself, which the FM-1 uses, still answers "RSID".
3. **The capture** hands the converter one entry for each video frame, in the form PSID calls have
   now, so `sidconv.js` keeps its analysis.
4. **Where a frame starts.** A tune's interrupt can fall late in the frame, and its writes would then
   be split between two frames. The frame's start is moved into the tune's longest silence between
   writes, found once over the whole capture.

## How it is tested

- **Tunes of our own, the same music twice.** SIDOU's songs are packed as PSID and again as RSID, with
  small drivers of our own: a raster IRQ, a CIA timer, the hardware vectors with the KERNAL
  switched off, a loop that polls the raster, and music with an NMI writing samples. Each RSID must
  convert to the same song as its PSID, row for row.
- **The chips on their own:** timer periods, one-shot, B counting A, masks and flags, and an
  interrupt held off by `SEI`, each to the cycle.
- **The refusals,** each with its message; and `psid_parse` still refusing RSID.
- **Real tunes, on this computer only.** A set from the High Voltage SID Collection, run here and
  against libsidplayfp's register writes. The files are other people's work, so none goes in the
  repository; the results do, by title.

## What it costs

- **The FM-1:** nothing. The firmware must come out byte for byte the same.
- **The site:** 4 KB on the tune module: 83 KB of its 96 KB budget. It loads only when
  a tune is dropped.

## What the owner decided

1. **Real tunes for the test:** about 20 RSID files from HVSC, on this computer only.
   Our own tunes cannot show what thirty years of other people's players do.
2. **What is good enough to publish:** most of those 20 converting to a song recognisably theirs, by
   ear, with the rest refused or noted honestly. The owner listens to a few before it goes live.
