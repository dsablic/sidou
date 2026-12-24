<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# ASID out: SIDOU's songs on a real SID

Agreed by the owner and built on 2026-12-24. No real box was at hand to test it.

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

1. **The tap** (`song_frame` in `platform/fm1/audio.c`): after a player call, the audio interrupt
   copies the 25 registers chip A holds into a ring of four frames. It reads the chip, not the
   player's `shadow`, which also holds muted voices.
2. **The sender** (`app/asid_out.c`, main loop): a frame is compared with what was last sent, and
   the changes become one `0x4E` message, 37 bytes or 13 USB-MIDI events at most. It is queued only
   when all 13 fit, so notes never cut into it; clock may, as MIDI allows.
3. **Start:** `0x4C`, then all 25 registers. **Stop:** every gate off, volume 0, `0x4D`.
4. **Behind:** a full ring skips the frame. The next one is compared with what was sent, so it
   carries what the skipped one had. All 25 registers go out every 64 calls, for a listener that
   came late or a queue USB emptied.

The traffic is small: a song at 4x multispeed is 200 frames, at most 2,600 events, a second of the
32,000 the 2 kHz poll carries.

## What it costs

- **Memory:** 129 bytes in POOL and a flag in RAM; the reserves are kept.
- **Flash:** 848 bytes; 3,336 are left under the image's ceiling.
- **The audio interrupt:** at most 148 instructions in a block with a player call.

## Left out of the first version

- **`.sid` tunes.** Their writes are timed to the cycle within a frame, and ASID sends one state a
  frame: hard restarts would change and digis would be lost. A later step, for plain 50 Hz tunes.
- **LIVE, LAB, SCENE and MIDI playing** with the song stopped. A voice they take from a playing song
  goes out as chip A has it, once a call.
- **Chip B, FX, the MUTE pad and the digi drums:** not registers of chip A, so the real chip does
  not get them. SLAM, DIVE and STUTTER are, and it does.
- **The extended messages** (`0x30` to `0x32`): the original ones are what every box reads.

## Proof

- **Host tests** (`sidou-tests/tests/asid_out.rs`): a second chip given only the messages sounds
  every GoatTracker example song sample for sample; mutes, skipped frames, a late listener, stop,
  going on, a link that was gone.
- **The emulator** (`emu-gate/tests/usb.rs`): the stream equals the emulated chip's registers frame
  by frame over USB with knobs turning, a SysEx transfer and the stream leave each other whole, and
  the audio is bit-exact with ASID off and on.
- **A real SID:** needs somebody's box. Without one, 2.4 says it is untested on hardware.
