<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Shape sounds from a MIDI controller

SIDOU answers a fixed set of CCs on every channel, from the TRS jack, USB or a Bluetooth MIDI
keyboard, and any knob's
parameter can also learn a CC of your choice. A controller with eight knobs is enough to shape a
sound without reaching for the FM-1's encoders. The full map, with every range and curve, is
[docs/reference/midi.md](../reference/midi.md); the CCs below are taken from it.

## An eight-knob map

Set your controller's knobs to these CCs (its own editor or learn mode does it once):

| Knob | CC | Parameter | On the FM-1 |
|---|---|---|---|
| 1 | 74 | Cutoff | K1 on LIVE and LAB's FILTER |
| 2 | 71 | Resonance | K2 on LIVE and FILTER |
| 3 | 73 | Attack | LAB's ENVELOPE K1 |
| 4 | 75 | Decay | ENVELOPE K2 |
| 5 | 79 | Sustain | ENVELOPE K3 |
| 6 | 72 | Release | ENVELOPE K4 |
| 7 | 1 | Mod wheel | vibrato depth; PULSE or CUTOFF with MIDI's WHEEL row |
| 8 | 31 | Filter LFO | FILTER's K4 |

A second bank, for movement and character:

| Knob | CC | Parameter |
|---|---|---|
| 1 | 76 | Vibrato rate |
| 2 | 77 | Vibrato depth |
| 3 | 78 | Vibrato delay |
| 4 | 28 | ARP rate |
| 5 | 86 | Age/heat |
| 6 | 87 | DAC sloppiness |
| 7 | 106 | Distortion Mix |
| 8 | 116 | FX Mix |

Switches and steps, if the controller has buttons or a second row: 20 waveform, 21 ring
modulation, 22 sync, 23 filter mode, 24 filter routing, 25 chip model, 27 the chord arpeggio
on or off, 29 its order, 30 its span. The effect slots answer 102 to 116 (each slot's
algorithm, Amount, A, B and Mix) and 117 the chip spread.

## A Bluetooth keyboard

A Bluetooth MIDI keyboard or controller (the Korg microKEY Air, for one) plays SIDOU without a
cable:

1. Switch the keyboard on. On the FM-1, **HOME**, **SETTINGS**, SELECT to **BLUETOOTH** (the last
   item) and turn ALGORITHM clockwise until the popup says **KEYBOARD**.
2. Press **SAVE**: **DEVICES** lists the Bluetooth MIDI devices nearby with their signal bars.
   SELECT to yours and press **SAVE**. A keyboard that asks to pair is paired on the spot (nothing
   to confirm on most); one that needs a passkey has it shown large on the FM-1 (**PASSKEY** and
   six digits): type it on the keyboard. The toast says **KEYBOARD** and its name, and the
   BLUETOOTH row shows the name.
3. Play: its notes, knobs and clock reach SIDOU as from USB. The map above and MIDI learn work
   the same.

SIDOU remembers the keyboard: after a power cycle it connects again by itself, and if the
keyboard goes off or out of range the toast says **KEYBOARD LOST** (held notes stop) and SIDOU
connects again when it is back. While KEYBOARD is chosen a computer cannot connect to SIDOU over
Bluetooth; turn BLUETOOTH back to ON for that. SIDOU keeps the pairing with the keyboard, so it
connects again without pairing after a power cycle; a keyboard that has forgotten it is paired
again once. **NEEDS PAIRING** means the pairing failed (a passkey typed wrong, or the keyboard
refused): pick the keyboard in DEVICES again to try again. The details: [docs/reference/controls.md](../reference/controls.md),
SETTINGS.

## A USB keyboard

A class-compliant USB-MIDI keyboard or controller plugs into the FM-1's USB port itself:

1. On the FM-1, **HOME**, **SETTINGS**, SELECT to **USB** (the last item) and turn ALGORITHM
   clockwise: the popup says **KEYBOARD**. The computer loses the FM-1 meanwhile.
2. Plug a USB-C OTG adapter (USB-C plug, USB-A socket) into the FM-1 and the keyboard into it;
   the FM-1 does not power the port, so use one with a charging socket unless the keyboard has
   batteries. A USB-C dock or hub on a USB-C to USB-C cable does not work: it waits for a
   laptop's USB-C negotiation. This is experimental, not yet proven with a keyboard on a real
   FM-1. The toast says **USB** and the keyboard's name.
3. Play: its notes, knobs and clock reach SIDOU as from a computer over USB. The map above and
   MIDI learn work the same.

Unplugged, the toast says **USB LOST** and held notes stop; plugged back, it connects again.
**NO MIDI DEVICE** means what is plugged in is not USB-MIDI. Turn USB back to **COMPUTER** for the
computer, the Library or an install; every power-on starts as COMPUTER anyway. The details:
[docs/reference/controls.md](../reference/controls.md), SETTINGS.

## Parameters with no CC of their own

PWM depth, PWM rate, fine tune and MACRO's two links have an NRPN (0/5, 0/6, 0/7, 0/10, 0/11)
and no CC. Give them one with MIDI learn: then a controller knob reaches them like the others.
The pulse width is in the same case (NRPN 0/2) while CC 1 is the mod wheel's, which moves the
vibrato depth unless the MIDI page's WHEEL row says PULSE.

## MIDI learn

1. Hold **SAVE** and turn the FM-1's knob for the parameter (for an effect slot's control,
   EDIT held too). The learn frame names the parameter.
2. Turn the controller's knob. The binding is made, and a learned CC wins over the map's own.
3. **Forget one:** hold SAVE and turn the knob, release SAVE, then press and release SAVE again.
4. **Clear all:** in the learn frame, hold SAVE and press HOME, release SAVE, then press and
   release it again to confirm (`MIDI LEARN CLEARED`).

Learned CCs are omni (any channel, either port), last across power cycles, and go out on MIDI
when the panel changes the parameter, so a DAW records them and plays them back. The rules in
full: [docs/reference/midi.md](../reference/midi.md), MIDI learn.

## Presets for a controller

There is no preset format shared across controller makers, so set the CCs in your controller's
own editor once and save it there. Print the tables above and keep them beside it.
