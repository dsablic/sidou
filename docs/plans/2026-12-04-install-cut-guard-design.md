<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# An install cut off brings the loader back: SIDOU's boot guard

**Status:** agreed with the owner, 2026-12-04. Roadmap: "An install cut off can't leave a
half-written SIDOU".

## The problem

An install writes SIDOU's app area in place, sector by sector from 0x4000 up (Felucca 1.6.1's
`ldr_core.c`). Every FM-1 loader (Felucca's, Skiff's, felucca-bsp's) relies on the update record
in flash (0xE4F00) for a cut-off install: the SPL is meant to run the staged loader again at the
next power-on. On the owner's FM-1 (hardware-test §46, 2026-12-01) an install cut off at 45 %
came back running SIDOU, not the loader. fm1-emu's cut test boots the loader directly, so it takes
that resume on trust.

SIDOU then erases what would bring the loader back: `ota_boot_cleanup` (Felucca's `src/ota.c`,
called from `update_boot`) assumes that a running app means the update finished or never started,
and erases the staged loader with its record. A cut inside the write pass would leave a
half-written app that boots, with no way back but the OCT- rescue.

Looked at and not taken:

- **The first sector written last** (the app's head stays the old one until the end): a fork of
  the vendored `ldr_core.c`, inside the loader's 190 bytes of headroom, and it still needs the SPL
  to do something useful with a half-written app.
- **A second slot switched over at the end:** felucca-bsp's `LDR_SLOT_SWITCH` is not one. It
  clears what an app of another size left above its area; felucca-bsp's loader writes in place
  too (and is 14.9 KB at `-Oz`, decision 0013).

## The design

**The app guards the install itself.** The step the SPL demonstrably honours is the RAM record:
step 1 writes it at 0x01C7FD88 and resets, and the SPL runs the staged loader.

1. `crt0.S` calls `install_guard()` before `fm1_cstart`: before the watchdog, the bootguard,
   the copies into RAM and any code outside the app's first sector.
2. The guard and everything it calls live in `.entry`: the plain flash window (set up as
   `fl_plain_window_init` does), a CRC16, the inline `fm1_enter_update`. An `app.ld` assert fails
   the build if `.entry` reaches past the app's first 4 KiB sector. The loader writes that sector
   first, so once any later sector has changed, the new package's guard is in place.
3. It reads the record at 0xE4F00 (the mark `AT` at +6, its CRC16 over bytes 2..79).
4. Valid: the install did not finish. The guard copies the record into the RAM record (80 bytes,
   then step 1's zeros) and resets the core; the SPL runs the loader, which shows UPDATE MODE, and the installer resumes
   (sectors already written are skipped).
5. Otherwise it returns and SIDOU boots as today; `ota_boot_cleanup` still clears a staged loader
   without a record.

**No reset loop.** A try counter at 0x01C7FDF8 (the boot mailbox's first word past the RAM
record) counts the hand-overs; after three with no SIDOU boot between them the guard lets SIDOU
start (a half-written one ends in the bootguard's UBOOT, the rescue route). `fm1_cstart` zeroes
the mailbox, so every boot past the guard resets the count, and a cold power-on has none. (The
first idea, giving up when the guard's own record is still in RAM, rested on the SPL leaving the
RAM record alone when it does not run the loader, which nothing shows.)

**Cost.** A few hundred bytes of flash. The loader, its 7,936-byte budget and every vendored file
stay as they are.

**What it does not cover.** A cut inside the first sector's own erase or program (tens of
milliseconds): the OCT- rescue.

## Tests

Test first, in fm1-emu (`emu-gate` `update.rs`):

- After a cut mid-write, power on as the owner's FM-1 did: the app boots from the cut flash. It
  hands over before its main loop (the RAM record written, a core reset); the loader then resumes
  and finishes; SIDOU boots and plays A4.
- A damaged record (its CRC, its mark, its body): SIDOU boots. Three hand-overs counted: the
  guard gives up, SIDOU boots.
- The existing cut test (the SPL resuming the loader itself) stays.

## On the device

Hardware-test §46's cut step again, each step with the owner's yes and the rescue kit ready: a
different package, cut inside the write pass by a real power-off (the battery too, not only the
cable). Pass: UPDATE MODE at power-on, the same install finishes, SIDOU boots.

The staged loader's own head is not checked: a record without a loader the SPL can run costs
three resets, then SIDOU starts and `ota_boot_cleanup` clears the staging.
