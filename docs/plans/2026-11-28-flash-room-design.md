<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Flash room: felucca-bsp's bigger app area and extra regions

A plan for the owner, not a decision. Written 2026-11-28 with the move to felucca-bsp `fdd709fd`,
which brings the update loader's bigger app area (`13e4c44`, `03ba4de`) and its extra regions
(`d5e5d90`). Nothing here is built; SIDOU's loader is still Felucca 1.6.1's.

## Where SIDOU stands

- **The image:** 566,068 bytes after the bump (567,620 at 2.0.1), 13,448 under the ceiling of
  579,516. The ceiling is the loader's fixed app area `[0x4000, 0x93000)` less the 2,048-byte
  reserve (design notes, "Flash budget and ceiling"); no build setting raises it.
- **The flash map today** (`docs/hardware.md`, "Flash map"):

  | Range | Size | Today |
  |---|---|---|
  | `[0x004000, 0x093000)` | 572 KiB | the app area: SIDOU's image |
  | `[0x093000, 0x097000)` | 16 KiB | unused by SIDOU and Felucca; in the loaders' update-record scan; the stock firmware's VM data may live there |
  | `[0x097000, 0x0E0000)` | 292 KiB, 73 sectors | **the store**: songs, sounds (USER profiles, LAB's kept sounds), settings, the Bluetooth bond, `.sid` tunes, RED MOON RITE's art pack (41,037 bytes, a store file since 1.20) |
  | `[0x0E0000, 0x0E5000)` | 20 KiB | the update protocol's staging area and its record |
  | `[0x0E5000, 0x0E9000)` | 16 KiB | Felucca's autosave and voice bank; the stock OTA's VM backup (0xE8000) |
  | `[0x0E9000, 0x0FC000)` | 76 KiB | nobody's that SIDOU knows of |
  | `[0x0FC000, 0x100000)` | 16 KiB | Felucca's globals and the rest |

  Everything the player keeps is in the store. Nothing of SIDOU's lives outside the app area and
  the store but the staging area, which an update writes.

## What felucca-bsp's loader offers

Both features are the **loader's** (felucca-bsp `loader/ldr_core.c`), set when the loader is
built; the app only follows them (`FL_APP_END` in `fm1_flash_policy.h` moves the plain window and
the write regions). Felucca 1.6.1's loader, which SIDOU ships, and Felucca 1.8.4's own
(`firmware/loader/`, still `LDR_APP_HI 0x93000`, no extra regions) have neither. Using either one
means shipping felucca-bsp's loader instead of 1.6.1's: a new pinned SHA-256, a new hardware proof
of the install (decision 0011 kept 1.6.1's for exactly that), and `sidou-pack` taught to write
what it needs.

### The bigger app area (`FL_APP_END`)

- The loader writes `[0x4000, FL_APP_END)`, any 4 KiB boundary up to 0xE0000; flash.bin is that
  long (a 1.6.1 loader refuses it, -14, before erasing). The plain window, `FL_DATA_LO` and XDATA0
  start at `FL_APP_END`.
- `LDR_SLOT_SWITCH` erases what a change of slot leaves behind: over an app whose area ended
  lower, `[FL_APP_END, LDR_CLEAR_END)` (that app's data where the new code now is); over one that
  ended higher, the old code's tail. `LDR_STEPS` lists the ends a firmware may have been installed
  with. Upstream tests 0xB0000 and 0xC0000 (`tests/ldr_bounds_test.c`).
- **For SIDOU the store starts at 0x97000**, so:
  - `FL_APP_END = 0x97000` takes only the unused 16 KiB: **+16,384 bytes of image, the store
    untouched, songs kept.** XDATA0 is then empty.
  - `FL_APP_END = 0xB0000` (+118,784) or `0xC0000` (+184,320) takes 25 or 41 of the store's 73
    sectors. The store would have to start at `FL_APP_END` (48 or 32 sectors left: two thirds or
    less of today's room for songs, tunes and the art pack), and the slot switch erases what was
    there. **An update loses whatever the store kept in those sectors**: the store has no fixed
    place for a song, so in practice any song, sound, tune or setting may be among them. A
    migration needs a full backup over USB before the update and a restore after (the Library or
    `sidou-sysex`; nothing does a whole-store backup today), or a one-off firmware that compacts
    the store below the new end first. Neither is something a player should have to get right.

### The extra regions (`ldr_xres`, type-102 entries)

- A package may carry up to 4 entries of type 102 (fm1-base `tools/fm1pkg_make.py --extra`),
  each with its flash address. The loader writes each, after the app and the resource region, into
  whole sectors of one window: **XDATA0** `[FL_APP_END, LDR_DATA_LO)` (16 KiB at today's end) or
  **XDATA1** `[0xE5000, 0xFC000)` (92 KiB, from the staging area's end to Felucca's globals). A
  region is written only where the package's bytes differ, its first sector last; a failure there
  never fails the install (the app does without). The loader keeps no record there: the app must
  check what it reads.
- The app reads them through the plain XIP window (from `FL_APP_END` up), which SIDOU already maps
  at boot for the store: a read is a pointer.
- **The store is untouched.** XDATA0 lies below it, XDATA1 above the staging area. Songs are kept.
- **But XDATA1 is not empty on every FM-1**: `[0xE5000, 0xE9000)` holds Felucca's autosave and
  voice bank and the stock firmware's VM backup. SIDOU would use `[0xE9000, 0xFC000)` (76 KiB),
  whose use by the stock firmware is not known (below). A player going back to Felucca or to
  stock finds SIDOU's bytes there; going to SIDOU, the loader writes over theirs.
- **Type 101** (the resource region, `res.bin`, the one looked at for SCENE's art on 2026-11-14)
  stays unusable: it is written inside `[LDR_DATA_LO, 0xE0000)`, SIDOU's store, and keeps only
  sectors that start with Melodee's `X0X0` record.

## What could move to XDATA

Read-only data the image holds, by size (symbols of the 2026-11-28 build; read-only data is in
`.text`):

| Data | Bytes | Read where | If missing or stale |
|---|---|---|---|
| `SID_PD`, the combined waveforms' pulldown rows (all three strengths, both models) | 52,408 | the audio interrupt, through `SID_PD_ROWS` pointers set outside it | wrong sound: must not play |
| `SID_CUTOFF_RUN_6581`/`_8580` and `SID_CUTOFF_AT_*` | 15,978 | the filter's cutoff lookup | wrong sound |
| `SID_EXPERT_HZ_6581`/`_8580` | 3,036 | the expert filter rows | wrong numbers |
| `METAL_CHROME_RUNS` and `METAL_CHROME`, the logo intro shown when RED MOON RITE's art is absent | 9,730 | SCENE | the plain logo |
| `ble_rf_prog` and the radio's other tables | about 6,800 | the radio's start (BLUETOOTH ON) | Bluetooth unavailable |
| `credits_pages`, `help_cards`, `demo_song_sng` | 2,431 | ABOUT, help, the demo song | text or the demo missing |

- **About 90 KB could move** with every row; about 19 KB with only those that can fail softly
  (the logo intro, the radio's tables, the text). The tables the sound depends on (about 71 KB)
  free the most and are the ones a stale or missing region breaks.
- **Not candidates:** the GoatTracker player and the 6502 (`gt2_*`, `cpu6502_run`) are code.
  Code in XDATA would be a second app area with its own addresses, kept in step with the image by
  hand; the bigger app area does that properly. The presets are 160 bytes. RED MOON RITE's art is
  already out of the image (a store file); in XDATA1 it would come with every install instead of
  from the Library, and give the store its 41 KB back, but no image room.
- **What the app must add:** a header per region (a magic, the build's identity, a CRC-32), checked
  at boot; for the sound's tables a refusal to start the audio with a screen that says to install
  again, since there is no right sound without them. The audio interrupt already reads `SID_PD`
  from flash through the cache; from the plain window that should cost the same, but it is a
  measurement on the device (the emulator has no cache).

## Compatibility, by way of installing

The installer on the computer only serves the loader the package's bytes it asks for (felucca-bsp
`tools/fm1_install.py`: reads by address, the sector table for the fast install). The loader in
the package decides what is written. So:

| Path | XDATA (option A) | `FL_APP_END = 0x97000` (B1) | 0xB0000 / 0xC0000 (B2) |
|---|---|---|---|
| Felucca's installer 1.6.1, 1.8.x (USB, step 1 then the package's loader) | works if it serves every read the loader makes; type-102 entries are read like the rest (to be checked on 1.6.1's tool) | works the same way | works; the store is cut |
| The Firmware Hub's web installer | the same question: does it serve reads outside flash.bin? fm1-base's packages with extras are the test | likely, it installs fm1-base's bigger slots (to be checked) | the same |
| OCT- rescue (ROM boot, `fm1_unbrick_mac.py restore`) | writes flash.bin only, as far as known: XDATA stays as it was, maybe stale; the app must notice | must write a 0x97000-long flash.bin; whether the unbricker takes it is open | the same, and the store is not migrated |
| Back to V15 or V16 (M-VAVE's package, its own loader) | stock writes its app; SIDOU's XDATA stays in `[0xE9000, 0xFC000)`; whether stock reads there is open | the code tail stays in `[0x93000, 0x97000)`, inside the stock VM descriptor's range | the tail lies over the store's old range; V15 has tolerated SIDOU's store there |
| Back to SIDOU 2.0.x or older (1.6.1's loader) | XDATA stays, unused, harmless | the tail stays in `[0x93000, 0x97000)`; the loaders' record scan reads it: no 256-byte band there may look like an update record (a build-time check) | the old SIDOU finds code in its store: STORE reads FOREIGN, a format loses everything |
| Felucca (its own loader, 0x93000) | its autosave is below 0xE9000, untouched; XDATA stays | as for older SIDOU | Felucca's store, same range as SIDOU's, finds code |
| fm1-emu | emu-gate writes the flash image directly (`Machine::boot_with_flash`, as `put_file` does the store): XDATA is bytes at their address, read through the plain window as the store is. `boot_package` goes through `fm1_soc::stock_from_package`, which would need the type-102 entries (or a slot longer than 0x93000) unless the fm1-emu being vendored now already knows them | the image is placed at `APP_BASE` as now, only longer | the same, and a store at its new place |

## Options for the owner

- **A. XDATA for read-only data, the store untouched.** Ship felucca-bsp's loader; `sidou-pack`
  writes type-102 entries; the logo intro, the radio's tables and the text first (about 19 KB that
  fail softly), the sound's tables only with the boot check and the "install again" screen. Songs
  are kept. Costs: the loader's swap and its proof on hardware, the rescue path that may leave a
  stale region, and SIDOU's first bytes outside the store on a player's FM-1 (`[0xE9000, 0xFC000)`).
- **B1. A bigger app area to 0x97000.** Ship felucca-bsp's loader built with `FL_APP_END =
  0x97000`; the ceiling grows by 16,384 bytes, no data is split from the code, the store is
  untouched, songs are kept. Costs: the loader's swap and proof, `sidou-pack`'s longer flash.bin
  and encrypted slot, the unbricker's acceptance, and the code tail a downgrade leaves (harmless,
  checked at build time). The simplest of the three for the player: nothing changes for them.
- **B2. A bigger app area into the store** (0xB0000 or 0xC0000). Far more room, at the price of
  the store's size and of every player's songs on the update unless a backup and restore are built
  and done. Not recommended.
- **C. Wait.** 13,448 bytes are left after this bump; 2.1's "live" work may fit. Other levers stay
  open without any loader change: the `-Oz` pass on more cold code, `SID_PD` stored packed and
  unpacked into POOL at boot if RAM allows, the logo intro as a store file like RED MOON RITE's art.

**Recommendation: C now, B1 when the room runs out.** B1 is the one move that leaves the player's
FM-1 exactly as it is today (store, songs, settings) and needs no new failure mode in the app; A
adds a check and a screen for a region that installs and rescues may leave stale, for about the
same room unless the sound's own tables move. Both need the same loader swap, so whichever comes
first pays for it once.

## Open questions for the owner

1. Is replacing Felucca 1.6.1's loader with felucca-bsp's acceptable now (decision 0011 kept 1.6.1's
   for its hardware record)? It is the gate for A and B1 alike.
2. B1: is +16 KB worth a hardware install test (new SIDOU over 2.0.1, back to 2.0.1, to V15/V16,
   the OCT- rescue with the longer flash.bin)?
3. A: may SIDOU write `[0xE9000, 0xFC000)`, outside its store, on a player's FM-1? Does stock V15
   or V16 use that range (a test: SIDOU's bytes there, back to stock, stock's behaviour and the
   bytes after)?
4. A: may the sound's tables depend on a region a rescue does not rewrite, with an "install again"
   screen when it is stale, or only data that fails softly?
5. Does the Firmware Hub's web installer serve the loader's reads of type-102 entries and of a
   flash.bin longer than 0x93000 (fm1-base's packages are the reference)?
