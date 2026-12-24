<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# ASID out: SIDOU's songs on a real SID

A design for the owner's yes, written 2026-12-24. Nothing here is built.

## What it does

While a song plays, SIDOU also sends what its player writes to the SID's registers, once a player
call, as ASID: the SysEx messages Elektron made for the SidStation
([the specification](https://github.com/thomasj/asid-protocol)). A box with a real SID plays the song.

- **SETTINGS, MIDI: `ASID OUT` OFF (default) or ON.** Nothing else to set up.
- **The FM-1 keeps sounding.** MASTER turns it down when only the real chip should be heard.
- **What is heard on the real chip:** the song, with its mutes, locks and a queued pattern, since
  all of them end in the player's writes.

## Where it goes

| Way out | Reaches | State |
|---|---|---|
| USB to a computer | any ASID box or program, the computer passing the MIDI on (DIN boxes too) | the port SIDOU has |
| USB from the FM-1 (`KEYBOARD` mode) | a USB MIDI box such as a USBSID-Pico, no computer | the host sends the same queue to its device; unproven with a real one |
| A MIDI cable from the FM-1 | nothing | the FM-1 has MIDI IN only |

A SidStation or a TherapSID on DIN therefore needs a computer or a USB MIDI host in between. A DIN
link carries about 75 updates a second, so a multispeed song is for USB boxes.

## How

1. **The tap** (`core/player/song_ctl.c`): after a player call, the audio interrupt compares the 25
   registers the chip was given with those last sent and puts the changes, as one frame, in a small
   ring. It takes what `song_sink` wrote to the chip, not `shadow`, which also holds muted voices.
2. **The sender** (main loop): one frame becomes one `0x4E` message, 37 bytes or 13 USB-MIDI events
   at most. It is queued only when all 13 fit, so notes never cut into it; clock may, as MIDI allows.
3. **Start:** `0x4C`, then all 25 registers. **Stop:** every gate off, volume 0, `0x4D`.
4. **Behind:** a full ring drops the frame and marks the next one full, so a slow or absent reader
   costs a moment, never a wrong register that stays.

The traffic is small: a song at 4x multispeed is 200 frames, at most 2,600 events, a second of the
32,000 the 2 kHz poll carries.

## What it costs

- **Memory is the tight part:** 220 bytes are left over the reserves (76 in the RAM region, 144 in
  POOL). The 25 last-sent registers and a ring of four frames take about 150. A larger ring would
  need memory from somewhere else; the reserves are not lowered for it.
- **Flash:** an estimate of 1 to 1.5 KB of the 4,184 bytes left under the image's ceiling.
- **The audio interrupt:** one 25-byte compare a player call, inside today's budget or not built.

## Left out of the first version

- **`.sid` tunes.** Their writes are timed to the cycle within a frame, and ASID sends one state a
  frame: hard restarts would change and digis would be lost. A later step, for plain 50 Hz tunes.
- **LIVE, LAB, SCENE and MIDI playing.** The song only.
- **Chip B, FX and the punch effects made after the player** (DIVE, the MUTE pad, digi drums): not
  register writes of the player, so the real chip does not get them.
- **The extended messages** (`0x30` to `0x32`): the original ones are what every box reads.

## Proof

- **Host tests, first:** the messages decode to the registers the chip was given, for every demo
  song; a mute sends a gate off; a dropped frame is followed by a full one.
- **The emulator:** a song plays over USB, the decoded stream equals the emulated chip's registers
  frame by frame, notes and SysEx answers are never cut, and the audio is bit-exact with ASID off
  and on.
- **A real SID:** needs somebody's box. Without one, 2.4 says it is untested on hardware.
