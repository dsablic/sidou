<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0014: The USB port hosts keyboards, chosen per power-on

**Status:** accepted, 2026-12-01 (the owner, in the 2.1 design,
[plan section 4](../plans/2026-12-01-live-2.1-design.md#4-usb-host-for-keyboards)). The device
round is [hardware-test section 47](../hardware-test.md#47-usb-host-for-keyboards).

## Context

The FM-1's one USB port is a device: a computer's MIDI, audio input and the only way an install
reaches the unit. Players asked to plug a USB-MIDI keyboard straight in. felucca-bsp has a USB
MIDI host (`usb_host.c`, ported from Melodee, off by default) that turns the same port into the
host of a class-compliant device, alone or behind one hub; while it hosts, there is no computer.

## Decision

1. **felucca-bsp's host, byte for byte** (`FELUCCA_USB_HOST` 1, `FELUCCA_USB_HOST_NAME` 1). SIDOU
   adds only what `docs/USB_HOST.md` asks of the application: `fm1_ms` advanced in the USB poll,
   `usb_host_task` in the main loop, the BSP's MIDI ring poured into SIDOU's as USB input, and
   `midi_usb_lost` consumed.
2. **A SETTINGS row, USB: COMPUTER or KEYBOARD, never saved.** Every power-on is COMPUTER, so a
   unit left on KEYBOARD is found by the installer after a power cycle, and the recovery routes
   stay as they are.
3. **A keyboard is one more MIDI input**: its messages enter SIDOU's ring as `MIDI_SRC_USB`, the
   same parser, learning, routing and clock as USB from a computer.

## Consequences

- While KEYBOARD, no USB audio, no USB-MIDI to a computer, no Live Link, no Library or install
  over USB. The row's name says which side the port is on.
- The port is not powered by the FM-1, and its USB-C port only ever says it is a device: a USB-C
  OTG adapter (ideally with a charging socket) makes the FM-1's side the host. A USB-C dock or hub
  on a USB-C to USB-C cable stays silent even powered (it is the source, so the host side, until a
  laptop's PD swaps roles; owner's FM-1, 2026-12-01). Shipped as experimental in 2.1 until a
  keyboard is proven on a unit.
- Enumeration blocks the main loop for up to seconds on a plug-in: the screen and the panel
  pause, the sound and the song player (interrupts) do not.
- 4,496 bytes of flash, of the 13,448 bytes 2.1 started with; 736 bytes of RAM, made up by
  moving the clock follower's state to NOINIT.
- Output to a hosted synth, SysEx to a device, low-speed devices and nested hubs are not part of
  it (the BSP's host does not do the last three; the first is left for later).
