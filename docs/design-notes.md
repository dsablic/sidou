<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Design notes

Why SIDOU's code is the way it is, by area. The code carries no explanatory comments: the
decisions behind it live here, each with its reason. Cross-cutting decisions also have records
in [decisions/](decisions/); history lives in git and [CHANGELOG.md](../CHANGELOG.md). A budget
(flash, RAMTEXT, instruction counts) or the image ceiling is raised only by the owner's decision.

- [Hardware](#hardware)
- [Flash and build flags](#flash-and-build-flags)
- [SID emulation](#sid-emulation)
- [Effects](#effects)
- [Chip character and CHIP](#chip-character-and-chip)
- [Audio output](#audio-output)
- [6502](#6502)
- [PSID player](#psid-player)
- [Songs: model and files](#songs-model-and-files)
- [Song player](#song-player)
- [Song views (STEP, TRACKER, SONG)](#song-views-step-tracker-song)
- [LIVE](#live)
- [LAB](#lab)
- [Views, screen, panel and ergonomics](#views-screen-panel-and-ergonomics)
- [MIDI, SysEx, USB and Live Link](#midi-sysex-usb-and-live-link)
- [Store and settings](#store-and-settings)
- [SCENE and art](#scene-and-art)
- [Boot, help and about](#boot-help-and-about)
- [Tests and budgets](#tests-and-budgets)
- [Tools and the site](#tools-and-the-site)

## Hardware

### FM-1 device quirks

- The FM-1's CPU faults on any misaligned 16- or 32-bit RAM access; fm1-emu models it only in its
  strict mode (`Soc::strict_align`, fm1-live's `FM1_STRICT`, interpreter only, since `3e94cf01`).
  Structures copied word by word, especially in the audio interrupt, are aligned to 4 bytes with a
  static assertion. Genuinely packed data is read and written with byte copies (`memcpy`), never
  through a wider pointer.
- Every emu-gate test enforces the rule: `common::step`, which `Machine::run_cycles` and the bench
  runners use, steps through a bus that panics on a misaligned 16- or 32-bit RAM access, naming
  the PC, the address and the width. The check is one mask and branch per access; the `lab` binary
  ran as fast with it as without (under load, within noise). The JIT runs (`run_ms_jit`: the
  settled first boot) and `decode_gate`'s scratch steps are not checked; the first boot is also
  run stepped in `boot.rs`. With the draft copy's alignment removed, the gate fails at once on
  its word store (`song_draft`).

### Board support (felucca-bsp)

- Since 1.8 the app builds from felucca-bsp (`c29b1693` since 2026-12-24, `fdd709fd` from 2026-11-28, `18eadadb` from 2026-11-15, `7e09895c` from 2026-11-08, `f8788009` in 1.8.0;
  MPL-2.0) byte for byte, in
  `platform/fm1/bsp/` (`chip/`, `boards/fm1/`); Felucca 1.6.1's copies stay for the update loader
  alone, whose SHA-256 is pinned (decision 0011, the owner, 2026-11-05). `platform/fm1/VENDORED.md`
  lists the files and who includes what.
- SIDOU's two hooks in 1.6.1's `usb.c` are upstream settings now (`FELUCCA_MIDI_IN_RAW`, PR #21;
  the USB strings as ASCII). The interface order is `FELUCCA_UAC_MIDI_LAST` 1 since 2.0.1 (USB
  configuration, below).
- **felucca-bsp `d18879ba`: the USB audio packets are sized by the crystal alone** (vendored
  2026-11-15 with the move to `18eadadb`). Upstream's packets ran +0.39 % fast when a render ran
  long and landed late: the ring's fill, read at a render's start, read high and added a frame
  every render. SIDOU was not hit (checked 2026-11-14 on 1.10.0: `usb_audio.c` copies a finished
  block in the audio interrupt, and the main loop taps it into the ring, starting the render's
  pattern (`uac_render_start`) when it takes the block; in fm1-emu a 6 s recording got packets
  within 4 ppm of the I2S clock, 44.1178 frames a ms against 44.1176, with no underrun, under a
  chord, a song and a .sid tune), and takes the new `usb.c` to stay in sync. The size of a
  packet is now the whole I2S frames that TIMER4 (the crystal, `fm1_ticks`, 544 ticks a frame)
  counted since the last packet; the ring's fill steers nothing but a short window's correction
  loop, and `uac_render_start`, `uac_tap` and `uac_service` keep their signatures, so the hooks
  needed nothing. `FELUCCA_UAC_CLOCK` stays at its default, `fm1_ticks()`, which `midi.c` has
  from `fm1_time.h`; the host harness (`uac_harness.c`) sets it to a clock the test drives. In
  fm1-emu a ten-second recording with a chord held is 441,176 frames against the crystal's
  441,176.5 (`usb.rs::a_long_recording_gets_the_crystals_frames_whatever_the_rings_fill`); the
  ring's fill moves over 118 to 242 frames meanwhile, which no longer moves the packets. The
  image grew 400 bytes (577,152 to 577,552, 1,964 under the 579,516 ceiling); RAMTEXT did not
  (44,864 of 49,152). emu-gate reads `uac`'s counters at new offsets (the struct gained the
  loop's state).
- **`fdd709fd` to `c29b1693`** (2026-12-23, vendored 2026-12-24). What reaches SIDOU's build:
  - **USB devices that did not connect to the FM-1's own port** (`e8258822`, `3c723e77`): the host
    resets the bus again when no frames go out after a reset, or when SET_ADDRESS goes unanswered.
    The emulator has no such device: a real keyboard proves it.
  - **The key scan** (`fm1_input.h`): a column is one shifted bit in 9 ticks of 11 instead of 16, and
    the keys are debounced inside the LEDs' dim pulse. Keys and LED brightness are worth a look on a
    real unit.
  - **The flash gate** (`e522f0f4`) reads the second core's hold from `C1_CON` bit 1, since bit 3 reads
    0 on an FM-1. SIDOU's flash unit is built without `FM1_CPU1`, so its gate is as before.
  - **A second-core fault** (`90fca9d`) is waited for up to 200 us before it is blamed on core 0.
  - **The host's raw input** is off (`FELUCCA_USB_HOST_RAW` 0): SIDOU never reads it, and its 256-byte
    ring left the RAM region 4,924 bytes free, under the 5,120 each region keeps.
  - **SysEx streaming** (`usb_sx_stream` and its `usb_sx_*`) is there and not called yet.
- **`18eadadb` to `fdd709fd`** (2026-11-26, vendored 2026-11-28). What reaches SIDOU's build, found
  by preprocessing `midi.c`'s unit with the old and the new files and comparing:
  - **A host that stops reading** (`4649f1e`, `7f86288`, upstream's default, kept): after 100
    `ep1_tx` polls (50 ms at SIDOU's 2 kHz) with the packet still in EP1's FIFO, `usb.c` drops
    `midi_out_q` at every poll until the host takes that packet; the FIFO is not flushed. SIDOU had
    neither the drop nor the flush: with no app reading (macOS polls EP1 IN only while a port is
    open), the queue filled, SIDOU's senders saw no room, and the next app to open the port got up
    to 64 stale packets (notes, clock, Live Link frames) first. Now it gets the one packet in the
    FIFO, then fresh ones. SIDOU's own SysEx answers go through `midi_out_q` too (`sidou_send`), not
    through `usb.c`'s SysEx queue, which `7f86288` keeps: an answer to a host that is not reading is
    dropped, as the rest. Such a host is gone (a closed port; the Library's Web MIDI port stays open
    while the page is), and a host that asks reads. Nothing is dropped while the host reads, so the
    Library and `sidou-sysex` see no change (emu-gate `usb.rs`, `sysex.rs`, `link.rs`).
  - **A SETUP that arrives with SentStall is answered in the same pass** (`3c80360`, felucca-bsp#28):
    `ep0_service` returned after clearing the stall, and a request right behind a STALL waited for
    the host's timeout (196 of 1,800 on macOS upstream). `usb.c` stalls the requests it does not answer
    (an endpoint's halt other than EP1/EP4, an unknown audio control), so its enumeration gains it.
  - **`RAMFN_LDR`** (`13e4c44`): the split erase `fl_erase4k_begin_ram`/`_end_ram` and
    `fl_status_ram` are `used` only in the loader now. SIDOU never calls them (its store erases
    with `fl_erase4k_ram`), so the 1,760 bytes of RAMTEXT the move to felucca-bsp cost
    (`f8788009`, above) mostly come back: RAMTEXT 45,920 to 44,304 bytes, the image 567,620 to
    566,068 (13,448 under the ceiling), `.text` +64 (the drop and `ep1_tx`'s wrapper).
  - The rest is behind settings SIDOU leaves off or at defaults that change nothing: `FL_APP_END`
    (0x93000), `FL_ERASE_SLICED`, `FM1_FLASH_ENTER`/`_LEAVE`, `OTA_AREA`/`OTA_REC_NAME` (the update
    record written is the same), `FELUCCA_MIDI_RT`, `usb_mirror_pump`, the USB audio options, NCM,
    the USB host's fixes, the Wi-Fi IQ entries, `isr_spi1` (a wrapper no vector names), the UI's
    LED levels. The descriptors are the same bytes (`FELUCCA_UAC_MIDI_LAST` 1 kept); the update
    loader is Felucca 1.6.1's, same SHA-256.
- **`7e09895c` to `18eadadb`'s other commits** (2026-11-13): `fm1_input.h` makes the scan's rate
  `FM1_INPUT_HZ` (`e36cb7c`; every count of ticks derives from it, and `fm1_timer.h`'s
  `FM1_T5_PERIOD` from it); SIDOU leaves it at the default 10000, at which every value is what it
  was, and drives the tick from TIMER5 at 10 kHz as before; `power_on_keys.c`'s raw scan still
  matches `fm1_input_init`'s pin set-up, which that commit left alone. `fm1_clock.h`'s
  `fm1_clock_pll1` (`d61bfcb`), `fm1_rescue`'s message (`e79a1f8`) and the loader's resource
  region (`18eadad`) are files SIDOU does not vendor: its loader stays Felucca 1.6.1's.
  `fm1_cpu1.h`, `fm1_cpu1.S` and `fm1_guard.h` (the spike's bench image) did not change.
- **SysEx frames are queued** (felucca-bsp#20, 648 bytes, back-pressure on EP1). `update_poll`
  frees every SIDOU frame at the queue's head and, in a pass where it took one, leaves the updater
  alone: `ota_service` would take the next frame and drop it if it were not its own (#20's rule,
  as fm1-base#15). SIDOU's parser gets SysEx from the raw stream, so the queue only feeds the
  updater; what matters is that it drains, or the host is NAKed.
- **The updater's 2,176 bytes of buffers** (`ota_dec`, `ota_stage`'s two) lost 1.6.1's `.pool`
  attribute upstream; `app.ld` puts them in POOL by section name, so the RAM region keeps its room
  without a local change.
- **The audio start checks the PLL** the stock boot leaves (`fm1_audio_init_checked`); fm1-emu
  starts PLL0 with those values itself (since `d2bcc33`, upstream report 19), so neither emu-gate
  nor the site's player writes them any more: without them the demo is silent and stops at the
  title card. The sample format is the same: Q23 in the low 24 bits, SIDOU's 16-bit
  samples times 256, and `usb_audio.c` hands those words to `uac_tap` as they are.
- **Step 1 takes another board's package now** (felucca-bsp's `ota.c` checks a foreign writer's
  boot area instead of the size); SIDOU's writer, Felucca 1.6.1's loader, still refuses it before
  erasing anything (-14). Host-tested in `ota_step1.rs`.
- **The updater's look at the queue** costs a pass two loads when nothing waits: `update_poll`
  checks `sx_made != sx_taken` before it calls `ota_frame_get`, which is not inlined; calling it
  every pass cost the idle main loop 150,000 instructions a second and broke four of `midi.rs`'s
  main-loop budgets.
- **Timing moved a little** (and again with 1.8's room): the BSP's key scan does more in TIMER5 (`input_tick_isr` +514 bytes)
  and the audio start zeroes both halves, so three golden screens whose content follows the clock
  (LIVE's meters with a song on chip A, SCENE's stars and rule 30) were taken again, and
  `fx_live.rs`'s overdrive test compares the drive with the slot at no drive (the dry chord's
  highs moved with its timing; the drive's own rise is what the test is about).
- **The flash driver's own polls** take a few microseconds in fm1-emu, whose flash is
  instantaneous: the flash spike's timings are bounded at 20 us instead of 0.
- The move costs 4,128 bytes of flash (+2,368 `.text`, +1,760 RAMTEXT: the flash driver's split
  erase, `fl_erase4k_begin_ram`/`_end_ram`, which upstream marks `used`), 112 bytes of the RAM
  region and 320 of NOINIT (`fm1_crash_ctx`, the fault record).
- **`f8788009` to `7e09895c`** (2026-11-08) changed two of the files SIDOU vendors, and none of
  SIDOU's hooks: `fm1_irq.h` gained `FM1_IRQ_DEFS` (our #31; the default, 1, is the header as it
  was) and `usb.c` three things. `FELUCCA_UAC_CH` (#32) and `FELUCCA_UAC_STALL_POLLS` (#33) keep
  their defaults: SIDOU's input is the stereo master, and it services the stream at 2 kHz, where
  40 polls are upstream's 20 ms. `5b0879b` cuts the packets on the I2S clock's own pattern and
  steers at most one frame a render, instead of 44.1 kHz's pattern steered every packet: a host
  records the same samples, bit for bit, in packets that no longer come three long in a row
  (`usb.rs`; `VENDORED.md`, "USB audio out"). The hand-over (`usb_audio.c`), the update path
  (`ota.c`, unchanged) and `midi.c` needed nothing; emu-gate reads `uac`'s counters 4 bytes
  further on (the new `fresh` byte). The default image grew 32 bytes (548,320 to 548,352), RAMTEXT,
  the RAM region and NOINIT not at all.

### Image layout

- The FM-1's app slot is 581,564 bytes (0x8DFBC). `platform/fm1/app.ld` maps RAMTEXT to 48 KB
  (0x01C00000–0x01C0C000), double Felucca's 24 KB, to fit the entire audio path in fast SRAM. The
  RAM and debug areas move up to accommodate this. The RAM/POOL boundary sits 8 KiB lower than
  Felucca's 0x01C20000 to reserve 64 KiB for the song's content region. Code stays below
  0x01C0C000 until a device check proves SRAM above that address belongs to the app, not Felucca's
  debug area; a static assertion (`_rt_end <= 0x01C0C000`) enforces this limit.
- `app.ld` lists the `.ram_text` input section pattern before `.text`: the linker's first matching
  rule places a section, so `.text`'s wildcard cannot capture the audio functions first. The entry
  point (crt0) sits alone in `.entry` as the image's first section, because the SPL jumps to the
  image's first byte. A static assertion verifies `_start == ORIGIN(XIP)`.
- The firmware image (`sidou_app.bin`) concatenates four sections extracted from the ELF: `.entry`,
  `.ram_text`, `.text` and `.data`, in that order. `fm1_cstart` copies `.ram_text` into RAMTEXT and
  `.data` into RAM from their XIP image positions at boot. The link enforces
  `--orphan-handling=error` so no section lands in the image without an explicit rule.
- Stacks in `app.ld` carry 256-byte guard bands. The user stack is 8 KiB, three times the deepest
  measured use (2,700 bytes; every test's machine checks both stacks stay within half their size).
  The system stack is 7,936 bytes; deepest measured use is 1,820 bytes.
- POOL begins with the song's content region: `__song_region`, 65,536 bytes, 4 KiB aligned. This
  region overlays with the C64's 64 KiB address space when a `.sid` tune plays, so both the song
  and the 6502 emulator use the same memory.
- `core/sid/sid_dac.c` places the DAC tables (17,408 bytes per chip model, two models) in POOL
  rather than RAM. A static assertion guards against the tables falling back
  into `.bss` if the linker fails to place them: `_pool_dac_end - _pool_dac_start >= 2 * 17408`.
- `app.ld` aligns `usb.c`'s USB DMA buffers, which `midi.c`'s `-fdata-sections` puts in their own
  sections: `usb.c` declares them `aligned(4)`, and on the FM-1 an EP1 IN buffer at 4 mod 8 sends
  nothing (`docs/hardware-results/usb-out-diagnosis.md`). EP1 IN's sits on a 64-byte boundary, as
  on the device test, the other two right after it on 8-byte ones, packed: RAM is tight. The EP4 IN
  buffer (USB audio, `ep4tx`) sits in the compiler's merged globals: emu-gate `tests/usb.rs`
  checks its 8-byte alignment. The USB audio ring (2 KiB) is zeroed with the rest of POOL.
- `platform/fm1/audio.c` keeps the song transport's state out of the boot's zeroed ranges
  (`.song_noinit`, placed by `app.ld`): `audio_song_boot` sets it up in the LCD's reset wait, so
  the song costs the boot's timeline nothing. A `.sid` tune's state (the write ring, the
  environment, the voice shadows, the header) is a union with it, so a tune takes no RAM of its
  own.

### Boot

- `platform/fm1/main.c` initialises hardware in order: watchdog, fatal vectors, memory, LCD, live
  instrument, key matrix, MIDI (TRS UART, USB), audio (ALNK0 IRQ), 10 kHz tick (TIMER5 IRQ, which
  polls MIDI), interrupts on, then the screen's first frame.
- `platform/fm1/main.c` (`fm1_cstart`) runs the boot-loop guard (`bootguard_boot`) before anything
  that may crash: only the second-core hold, `fm1_time_init`, the watchdog's arming and the power-on
  UBOOT gesture come before it.
  `fm1_cpu1_halt` (the HAL's second-core hold) runs at every boot and before every reset, because
  SIDOU starts the second core only after the RAM copy ("Second core", below), and one left
  running from a previous boot would execute whatever its PC points at during RAM clear and fill. The HAL builds the hold function only when
  `FM1_CPU1_USED` is set: `main.c` sets it to 1 for `fm1_sys.h` (the hold) and to 0 for
  `fm1_irq.h`, whose second-core fault paths need Felucca's `fm1_cpu1.S`.
- Interrupt priorities in `main.c`: TIMER5 (4) sits above ALNK0 (3), so the tick keeps pace even
  during the half-buffer render. Watchdog timeout is `WDT_TIMEOUT 0x0Du` (0x0A is 1 s; each step
  doubles). `TICK_MS` is `1000u / LIVE_TICK_HZ`. `live_tick` catches up at most `TICK_CATCH_UP`
  (2) ticks per pass. A pass runs at most one preparation slice regardless of how many ticks it
  caught up, because two slices (2×40k instructions) on top of the view's 68k would exceed the
  120k poll allowance.
- `platform/fm1/crt0.S` saves the boot words to the debug area before anything else: `icfg`, `psr`,
  `r0` (the boot-parameter pointer), `sp`, `ssp` at 0x1C0DF00 + 0x20/0x24/0x28/0x2C/0x30. It sets
  the stacks to `_ustack_top` and `_sstack_top`, then calls `fm1_cstart`. A final `goto .` freezes
  the CPU if `fm1_cstart` ever returns.
- `platform/fm1/build_options.c` puts `SIDOU_BUILD_OPTIONS` in the `.sidou_options` section: the
  build options that change the image, as text in the image ("SIDOU-OPTIONS 1 NAME=VALUE ...";
  `platform/fm1/CMakeLists.txt` makes it, `app.ld` keeps it). `sidou-pack --verify` and
  `tools/preflash` read it from a package and fail one built with options off their defaults, as a
  stale or hand-changed CMake cache builds.
- `platform/fm1/hal_check.c` includes every `fm1_*.h` HAL header in one translation unit, as the
  firmware includes them; it is built as an object library and never linked. `fm1_irq.h` needs the
  including file to define `fm1_fault`, and `fm1_sys.h` first (its `FM1_RESET_PREP`).

### Update loader screen

Decision [0013](decisions/0013-update-loader-screen.md). The loader (step 2 of an install, and
every power-on after a cut-off one) draws its own screen; its core is Felucca 1.6.1's.

- **Size is the constraint.** Stock V15 stages `ota.bin` in 7,936 bytes (0xE6000 to its record at
  0xE7F00), and `sidou-pack` refuses a bigger one. The whole loader builds at `-Oz`, and a
  `#define used` around 1.6.1's `fm1_flash.h` lets two RAM entry points it never calls drop out
  (they share one section, so the linker cannot). `ota.bin` is 7,746 bytes, 190 under; the screen
  and its panel driver are about 1 KB, which LZ4 hardly shrinks.
- **The panel driver follows the loaders that draw on devices** (Dinghy's, Skiff's): commands
  through SPI1's buffer register, their parameters and the pixels by DMA from RAM (a row buffer
  sent once per row), chip select raised after each, the same setup as the app (`lcd_panel.h`,
  shared with `lcd.c`, whose image is unchanged by the move). The first version wrote every
  parameter and pixel byte through the buffer register and timed the waits with TIMER4; on the
  owner's FM-1 it installed but the screen stayed blank (hardware-test.md section 46).
- **The panel's waits are CPU spins, and the panel is set up before TIMER4 starts.** After the
  boot stage TIMER4's rate in the loader is not known to be the app's, so the waits cannot rest
  on it. `SPINS_PER_MS` is 90,000 iterations: fm1-emu runs about 80,000 an emulated millisecond,
  Dinghy measured about 25,000 on a device, so the waits hold in both and on the device run up
  to about 3.5 times the panel's minimums (about 1.2 s in all, before USB starts). `update.rs`
  checks the waits in emulated time and that TIMER4 is started only after the panel is on; the
  device's real clock in the loader is beyond the emulator.
- **Drawn before USB starts.** USB is polled; the panel's setup takes over a second of waits,
  and a host enumerating meanwhile would get no answers. The waiting screen is up before
  `usb_start`; later redraws are short and the poll follows each.
- **Text is 5x7 dots, scaled**, each dot one filled square, centred; only the 32 glyphs the
  screens use (`ldr_font.c`). Colours are the app's palette (the title is the C64 cyan, the
  site's accent; FAILED light red; the track dark grey), so the loader looks like SIDOU.
- **CHECKING** is shown from the session's start until the first sector: the core reads and
  checks the whole package before it erases anything (half the install's time), and the
  waiting screen's "RUN THE INSTALLER" would be wrong while the installer runs.
- **The bar and percent only move forward:** each is drawn only when it grows; a session that
  fails shows UPDATE FAILED, and the next one starts WRITING at 0 again. Both come from
  `ldr_progress(done, total)` in 32-bit arithmetic: `done * 200` fits for a total below
  2^32 / 200 (the app area is 0x8F000).
- **In fm1-emu** the tests run the package's own loader from RAM with the emulator's USB host as
  the installer, under the JIT once enumerated (about ten times faster; the panel's commands
  are noted before). fm1-soc has no core reset through PWR_CON (docs/upstream-reports.md, 10),
  so a finished install is the reset's request, and the installed flash then boots on a new
  machine.
- **Failure codes** are `ldr_session`'s own (-3 to -14, -41 to -44; the core's header comment),
  shown as "ERROR -14"; the loader stays in its loop for the installer to try again.

### Install cut guard

[The plan's design](plans/2026-12-04-install-cut-guard-design.md). An install writes the app area
in place, from 0x4000 up; every FM-1 loader counts on the SPL running the staged loader again at
power-on while the update record (0xE4F00) is in flash. On the owner's FM-1 (hardware-test.md
section 46) an install cut off came back running SIDOU, and SIDOU's boot then erased the staging
and its record (`ota_boot_cleanup`, Felucca's: a running app means the update finished or never
started). A cut inside the write pass would have left a half-written app that boots.

- **The app guards the install** (`install_guard.c`), from `crt0.S` before `fm1_cstart`: with a
  valid record in flash (the mark `AT`, its CRC16 over bytes 2..79, non-zero) it copies it into
  the RAM record (80 bytes, then step 1's zeros to 112) and resets the core. The RAM record is the
  hand-over the SPL is known to honour: step 1 uses it for every install. The loader, its budget
  and every vendored file are unchanged.
- **It runs from the app's first flash sector alone**, the one the loader writes first: once any
  later sector has changed, the new package's guard is there. `app.ld` puts the whole object in
  `.entry` and fails the build if `.entry` ends past 0x02001000 (the sector at 0x4000); it builds
  at `-Oz` with `-fno-builtin`, so no copy loop becomes a `memcpy` outside it. `update.rs` boots
  an app whose sectors past the first are garbage: the guard must hand over before any of them
  runs. 528 bytes of `.entry`, 464 more in the image.
- **Its own copies of three helpers.** The window is `fl_plain_window_init` without its closing
  `sti` (the guard runs with interrupts off, before their setup; `fm1_cstart` sets the window up
  again); the CRC16 is `ota_crc16`'s (poly 0x1021, init 0), which lives in `src/ota.c`'s unit,
  outside the sector. `#define used` around `fm1_flash.h` is the loader's hook (decision 0013):
  the header's `RAMFN` functions would otherwise be kept in this unit as second copies.
- **No reset loop.** A word at 0x01C7FDF8, the boot mailbox's first byte past the RAM record,
  counts the hand-overs (`INSTALL_GUARD_TRIES_MAGIC` in its upper bits). After three with no
  SIDOU boot between them (a loader the SPL does not run) the guard lets SIDOU start: a
  half-written one ends in the bootguard's UBOOT, the rescue route. `fm1_cstart`'s
  `fm1_mailbox_clear` zeroes the count at every boot past the guard; a cold power-on has none.
- **OCT- comes first** (`power_on_keys.c`, in `.entry` too): the guard's first call is the
  power-on OCT- gesture, so a unit left with an unfinished install still reaches UBOOT. With the
  guard ahead of it in `fm1_cstart`, OCT- at power-on gave UPDATE MODE on the owner's FM-1
  (hardware-test section 46, 2026-12-05). The raw key scan moved with it, and the bootguard's own
  UBOOT path calls the same `power_on_enter_uboot`, so the image has one copy (208 bytes less).
  The gesture starts TIMER4 itself; the watchdog is not armed yet, which costs nothing, as
  the gesture disarms it before UBOOT anyway. TIMER4 now starts before the guard, so every later
  time moves by the guard's microseconds: two SCENE goldens (`scene-rmr-song`,
  `scene-scope-keys-b`) caught their animation a step apart and were rewritten. 1,392 bytes of
  `.entry`.
- **Not covered:** a cut inside the first sector's own erase or program (tens of milliseconds):
  the OCT- rescue.
- **Looked at and not taken:** the first sector written last (a fork of the vendored
  `ldr_core.c`, inside its 190 bytes of headroom, still needing the SPL to act on a half-written
  app); felucca-bsp's `LDR_SLOT_SWITCH`, which is not a second slot (it clears what an app of
  another size left above its area).

### Audio

- `platform/fm1/audio.h` sets `AUDIO_SAMPLE_RATE` to 44118 Hz (not 44100): the I2S frame rate,
  24 MHz / 544 = 44117.6 Hz. `AUDIO_HALF_FRAMES` is 128: each half of the double buffer holds 128
  stereo frames. The ALNK0 interrupt fills each free half of the I2S DMA buffer.
- `SLOTS_SEED` (0x51D0) seeds the effect slots' noise and drift generators (`sid_slots_init`).
- `reg_ring_drain` runs from SRAM, beyond the direct call range of `audio.c`'s main-loop code in
  flash, so those calls go through `far_drain`, a volatile function pointer the compiler cannot
  fold back into a direct call (as Felucca's `FL_FAR`). `audio_fill`, in SRAM too, calls it
  directly.
- `audio.c` declares `song_region` as 64 KiB, 4 KiB aligned, in `.pool.song_region`. This region
  overlays with the C64's address space when a `.sid` tune plays. A static assertion verifies
  `SONG_REGION_BYTES == 0x10000u`.
- The `player_isr` union in `audio.c` holds either the song transport/shapes state or the psid
  ctl/work/header state: both players' interrupt-side state, but never both live at once. The
  union sits in `.song_noinit` (not zeroed at boot). The `song_space` union holds `song_work` or
  `psid_lift`; a static assertion checks `sizeof(psid_lift) <= sizeof(song_work)`. The lift's
  history ring (`psid_lift_past`, 1,728 bytes) is `lift_past` in `.bss`, not in the union: POOL,
  where `song_space` lives, had 5,328 bytes free against `REGION_FREE_MIN` (5,120), the RAM region
  9,804.
- `audio.c` exports `song_transport` as a symbol with `__asm__(".set song_transport,
  player_isr")`: emu-gate's tests read the transport there, at the union's start.
- `audio_ramp` in `audio.c` fades over one block (128 samples). A static assertion checks
  `AUDIO_HALF_FRAMES == 128u`, because the ramp shifts by 7 (k / 128 as the gain multiplier).
  `AUDIO_QUIET_PEAK` (128) is the threshold for the peak scanner: samples below this for many
  blocks count as silence.

### Input

- `platform/fm1/input.c` sets the scan frame time to `INPUT_FRAME_US` (1100 µs); a static
  assertion checks this matches `FM1_NCOL * FM1_LED_TICK_US`. The debounce count is
  `INPUT_PRESS_FRAMES` (2); another assertion verifies it matches `FM1_DEB_PRESS`.
- `input.c` reads MASTER as the mean of `INPUT_MASTER_READS` (4) conversions, which halves the
  pot's noise before `panel_master`'s thresholds see it. The LEDs follow the panel at most every
  `LEDS_PERIOD_MS` (10 ms): the blinks and the beat move at tens of ms.
- `power_on_keys.c` holds the raw scan for the power-on UBOOT gesture, which runs from the app's
  first sector before memory is set up (the install cut guard's first call): it touches no
  variable, only GPIO and TIMER4. One whole matrix scan
  with the LED lines dark returns the 14 buttons' bits and one bit for any note key,
  undebounced. PA2 (the 595's /OE and the backlight, active low) is driven low for the scan's
  ~0.3 ms, then put back as it was.
- `input.c` sets the LEDs in two layers, lit (`fm1_led_key`) and dim, for the buttons and the note
  keys alike: dim is the HAL's glow (`fm1_led_dim`), which its scan pulses, a thirtieth of lit.

### LCD

- `platform/fm1/lcd.c` sets the SPI baud divider to `LCD_BAUD` (4) after wakeup: SPI1's clock is
  60 MHz / (BAUD + 1), 12 MHz. The screen is 240×240 pixels (`LCD_W` and `LCD_H`). There is no
  framebuffer: windows of at most `LCD_BUFFER_PIXELS` (240 × 8, a full-width row of 8 × 8 cells)
  go out from two RAM buffers, because the SPI DMA reads RAM only.
- The panel takes RGB565 in its byte order, the high byte first: `lcd.h`'s `LCD_RGB` byte-swaps
  the colour for it with `LCD_SWAP`.
- `lcd_init` in `lcd.c` sends the ST7789V's whole setup, as M-VAVE's own firmware sends it:
  hardware set-up, 80 ms, software reset (0x01), display off (0x28), sleep out (0x11), 120 ms,
  then porch (B2 `0C 0C 0C 00 33`), gate (B7 `56`), VCOM (BB `18`), LCM (C0 `2C`), the supplies
  (C2 `01`, C3 `1F`, C4 `20`, D0 `A6 A1`), the frame rate (C6 `0F`), both gamma curves (E0 and E1,
  the same 14 bytes), then MADCTL `00`, COLMOD `55` (RGB565), SPI2EN `00`, brightness 51 `FF`,
  INVON (the IPS panel) and NORON. Before 2.0.1 it sent only the reset, sleep out, COLMOD, MADCTL,
  INVON and NORON, leaving voltages and gamma at the panel's power-on defaults: the first FM-1s look
  right that way, newer panels showed washed-out colours, no reds or a blank screen. The values are
  the panel's facts as Felucca 1.8.4 found them in M-VAVE's firmware (hugelton/Felucca `c614d5a3`,
  its issues #339, #338 and #334); `lcd.c`'s table is SIDOU's own code. emu-gate's
  `boot.rs::the_panel_gets_its_whole_setup_in_order_after_its_waits` reads the commands off SPI1
  (the harness notes each command byte and its DMA'd parameters, `Machine::lcd_commands`) and
  checks the sequence byte for byte and its waits.
- The waits: Felucca waits 150 ms after the reset and 100 ms after display off, 370 ms in all with
  the wake-up. SIDOU sends display off 50 ms after the reset (`LCD_RESET_TO_OFF_MS`; the datasheet
  asks 5 ms after a reset before any command) and keeps the 100 ms from display off to sleep out,
  so sleep out still comes 150 ms after the reset (the datasheet's minimum is 120 ms) and the boot
  is as long as before: the audio starts at 396 ms in fm1-emu, within `boot.rs`'s 400 ms. After a
  reset the panel is already off and asleep, so display off changes nothing on the screen; only
  the gap before it is shorter than M-VAVE's. The `during` callback runs in the 100 ms after
  display off (`main.c`'s `while_lcd_resets`: the noise tables, the second core's self-test and the
  song's region, 27 ms in fm1-emu), and `while_waking` in the 120 ms wake-up wait
  (`while_lcd_wakes`: the store, 9 ms), each with interrupts off: a wait takes as long as before if
  its work is shorter, so boot work that fits costs the boot no time.
- The frame rate setting is the panel's own default: FRCTRL2 `0F` is 60 Hz with the porches above,
  what the panel ran at before. SIDOU does not pace frames by the panel: there is no tearing-effect
  line, and the UI's frame (20 ms) and its 200-cell limit are about SPI time (200 cells and their
  windows are about 17.5 ms at 12 MHz), which the setup does not change.
- fm1-emu's panel model knows the parameters of 0x2A, 0x2B, 0x36 and 0x3A only, and takes the
  bytes after any other command for pixels in the current window ([upstream
  reports](upstream-reports.md)). The setup's bytes land at the top left before the first frame,
  which draws the whole screen over them, so the screen goldens do not change.
- SPI DMA is asynchronous, so `lcd.c` uses a `busy` flag and `lcd_sync` to prevent starting a new
  transfer before the last finishes. `busy` is set after `data()` and cleared after `lcd_sync`.
  The `window` command sequence (0x2A for column range, 0x2B for row range, 0x2C to stream pixels)
  is 11 bytes total (`LCD_WINDOW_COMMAND_BYTES`).

### libc

- `platform/fm1/libc_min.c` is the libc the compiler calls on its own (struct zeroing and copies)
  and the song reader's `memcmp`; there is no libc. It runs in flash: the audio interrupt calls
  none of it. From 8 bytes, `memcpy` and `memset` align to a 4-byte boundary first, then go a word
  at a time. `memcpy` checks that both pointers align the same way before switching to words
  (`!(((uintptr_t)d ^ (uintptr_t)s) & 3u)`); otherwise it copies bytes. The `may_alias` attribute on
  the `word` type tells the compiler that aliasing is allowed.

## Flash and build flags

### Flash budget and ceiling

- The image ceiling is 579,516 bytes since 1.8 (`IMAGE_CEILING` in emu-gate's
  `tests/flash_plan/mod.rs`), checked by `flash_budget.rs` and `psid_budget.rs`. It was 568,000,
  with 13,564 bytes of the app slot (581,564, the loader's fixed `[0, 0x93000)` flash.bin) kept
  above it; the owner released that reserve for the felucca-bsp move and Bluetooth (decision 0011,
  2026-11-05) but for 2,048 bytes, which a compile-time assertion keeps under the slot. The ceiling
  sits at that limit because both ways needed all of it: the plan measured both ways 1.2-2.7 KB short
  of the room with every listed win. A raise beyond it is not possible without a smaller loader.
- **felucca-bsp's resource region (`18eadadb`) is not used** (looked at 2026-11-14, for SCENE's
  art as room for Bluetooth connecting out). The loader writes a package's `res.bin` in whole
  sectors of `[0x97000, 0xE0000)`, which is SIDOU's whole store: 42 KB of art would take 11 of its
  73 sectors (a fifth of the songs' room), and the loader keeps a sector only if it starts with
  Melodee's commit record (`X0X0`), so on an FM-1 already holding SIDOU's songs an install would
  overwrite them. It would also replace Felucca 1.6.1's pinned loader. The art is already
  run-length coded (34,538 bytes of runs).
  felucca-bsp `fdd709fd`'s loader adds a bigger app area (`FL_APP_END`) and extra read-only
  regions outside the store (`ldr_xres`); what they would give SIDOU and cost is in
  [the flash room plan](plans/2026-11-28-flash-room-design.md), for the owner.
- **RED MOON RITE's art is a file in the store** (1.20, the owner, 2026-11-15: room for
  Bluetooth pairing): `assets/art/red-moon-rite.sidart`, sent from the Library, 41,037 bytes. It
  left the image 39,328 bytes smaller (579,232 to 539,904) with its loader and the logo intro that
  replaces it when there is none; [the pack's notes](#red-moon-rites-art-pack) say how.

### SRAM audio path

- The audio path runs from SRAM (`.ram_text`, placed by `app.ld`'s name rules): the boot copies it
  there and the ALNK0 interrupt executes nothing else, also while a song or a `.sid` tune plays.
  fm1-emu does not model the I-cache, so the timing benefit is left to hardware
  (`docs/hardware.md`, open checks).
- No direct `call` or `goto` crosses between flash (XIP, 0x02000000 up) and SRAM code: SRAM is
  about 4 MB below XIP, the edge of a branch's reach, so such a branch either fails the link
  ("relocation truncated to fit", `R_PI32V2_LONG_JUMP_23M2`) or links only while the code happens
  to lie close enough. The firmware links with `--emit-relocs` and `ram_audio.rs` requires every
  branch relocation's site and target in the same region. Address loads (`MOV_ABS32`, type 5, and
  `ABS32`, type 8, in JieLi's binutils) may cross: that is how flash code calls SRAM code through
  a pointer (`audio.c` `far_drain`) and how the vector table reaches `isr_alnk0`. Any other
  relocation type fails the test until it is classified.
- The audio path reads no data from flash: every address the `.ram_text` code loads lies in SRAM
  (RAM, POOL), where a read in the interrupt cannot miss the cache and wait on the flash. A
  constant table the audio path reads goes to `.data` on the device
  (`__attribute__((section(".data.<name>")))` under `__PI32V2__`, as `SID_NOISE_WB`). Data reached
  through a pointer set up outside the audio path (the combined waveforms' pulldown rows in flash
  by design, the DAC tables in POOL) is not checked.
- The voice shadow (`core/sid/sid_shadow.c`, the .sid player's main-loop copy of the voices) runs
  from flash but calls the chip's own out-of-line voice helpers (`sid_osc_run_combined`,
  `sid_osc_advance_slow`, `sid_noise_clock`, `sid_noise_settle_deferred`, `sid_env_run`,
  `sid_env_advance_slow`) in SRAM through the `*_far` pointers `sid.c` exports (`SID_VOICE_FAR`):
  a direct call cannot reach SRAM from flash (`docs/hardware.md`, "Call range"). Sharing
  them avoids 7.3 KB of flash copies and leaves `sid.c`'s SRAM code untouched. The shadow reads
  its envelope tables from flash (`SID_ENV_TABLES_IN_FLASH`), and builds with
  `-fno-function-sections` so that none of the helpers it does instantiate is taken into SRAM by
  `app.ld`'s name patterns.

### Toolchain and sections

- The pi32v2 toolchain is JieLi's clang 4.0.1 with a separate `ld` (`cmake/pi32v2.cmake`); it is
  run only through `tools/fm1-docker`. clang searches only its own resource headers, so newlib's
  headers beside it are added as standard include directories.
- `-mcpu=r3` turns on the single-precision FPU (the default CPU calls soft-float helpers, which
  SIDOU does not link); `-mfprev1` lets the compiler dual-issue FPU ops (fm1-emu's
  `docs/isa-notes.md`). Release is `-O2`, set as a cache entry because CMake would otherwise
  append its Clang default `-O3` to an `_INIT` value.
- The firmware builds with `-ffunction-sections -fdata-sections`: one section per function lets
  `app.ld` place single functions (the audio path in SRAM) with input-section rules instead of
  attributes in the portable C, and one per object lets `--gc-sections` drop constants nothing
  reads (retired art, host-only tables).
- The link uses `--gc-sections` (an unused call between flash and SRAM code would otherwise have
  to link, besides the size), `--orphan-handling=error`, and `--emit-relocs`, which keeps the
  relocations in the ELF (not the image) for emu-gate `ram_audio.rs`'s check that no branch
  crosses between flash and SRAM.
- JieLi's `objcopy` takes one `-j` per run, so `sidou_app.bin` is `.entry`, `.ram_text`, `.text`
  and `.data` extracted one by one and concatenated, the order `app.ld` loads them from XIP and
  `fm1_cstart` copies `.ram_text` and `.data` from.
- `-ffp-contract=off` on `sidou_core`: float results must be identical on the host and the pi32v2
  so their outputs can be compared bit for bit.
- The vendored HAL is a `SYSTEM` include, so its headers' unused static helpers do not warn in the
  files that include them; `fm1_hal_check` includes it directly with `-Wall -Werror
  -Wno-unused-function`, because warnings in SYSTEM headers are hidden and that check is about
  them.

### Per-file optimisation

- A file builds at `-Os`/`-Oz` only while every emulator budget gate that bounds it holds with
  room; the files that stay at `-O2` were each measured.
- `core/player/gt2_play.c` (`-Os`) and `song_ctl.c` (`-Oz`) run once a frame, not once a sample:
  size keeps their SRAM small. `song_ctl.c` at `-Oz` is 112 bytes less than `-Os`, which RAMTEXT
  needs to stay below Felucca's debug area. The player at `-Oz` would save 336 bytes but puts a
  fast-forward's slice over `SONG_SLICE_INSTRUCTIONS` (emu-gate `song.rs`).
- No jump tables (`-fno-jump-tables`) in code the audio interrupt runs from SRAM: a switch's table
  would be read from flash (`.rodata`). That holds for `gt2_play.c`, `song_ctl.c`, `gt2_song.c`
  (its `gt2_edit_apply` is in `.ram_text`) and `psid_ctl_isr.c`; `song_ext.c` and `gt2_shape.c`
  take the flag too. `cpu6502.c` keeps
  its jump table: the 6502 never runs in the interrupt.
- Main-loop and boot work at `-Oz`: `gt2_stream.c` (240 bytes), `song_ext.c` (416), `psid_file.c`
  (1,344), `psid_lift.c`, `gt2_sng.c` (since 1.8). At `-Os`: `gt2_ins.c`, `gt2_sng.c` until 1.8 (the boot reads its song in the
  LCD's reset wait), `psid_env.c`, `psid_ctl.c` (its main half; its interrupt half,
  `psid_ctl_isr.c`, is `-O2` as the render's callers are).
- `gt2_shape.c` is `-Oz -fno-inline-functions` (`-Os` until 1.8): bounded main-loop analysis; the size build costs
  more per analysis unit, which `SONG_SLICE_UNITS` (`song_ctl.h`) accounts for.
- `cpu6502.c` is `-Os` with `CPU6502_SMALL` (the I/O page's accesses out of line): about 7 % more
  instructions per 6502 cycle than `-O2` with them inline, and about 2,900 bytes smaller.
- `sid_shadow.c` is `-Os -fno-function-sections`: in one section, none of the voice code it
  instantiates from `sid_osc.h` and `sid_env.h` has a name `app.ld`'s `.ram_text` patterns take
  into SRAM.
- `platform/fm1/main.c` is `-Os -mllvm -inline-threshold=225` (-O2's inlining threshold): plain
  `-Os` saved 4,256 bytes but the main loop ran 8.5 % more instructions in a CC flood (5.009M/s
  against `midi.rs`'s 5.0M bound); with the threshold it saves 2,208 bytes at +4.2 % (4.81M/s;
  LIVE's full-speed flood 6.05M/s of 6.3M). `fm1_alnk0_irq`, main.c's one SRAM function, comes
  out byte for byte the same.
- `midi.c` builds with Felucca's flags (`-mcpu=generic -mno-fprev1 -Os`, plus `-fdata-sections`),
  `SIDOU_USB_FIX`: see `platform/fm1/VENDORED.md`, "How `midi.c` is built".
- In `app/`: the store (`store.c`) at `-Oz` (about a third smaller than `-O2` at `-Os`, another
  1,562 bytes at `-Oz`): its polls are bounded by work (`STORE_POLL_WORK`), not time. Settings,
  profiles, song and tune loading, SysEx, routing, the cold view code, LAB, Live Link and SCENE's
  pieces are size-built within their gates (POLL_INSTRUCTIONS, the scene budgets). `song_pages.c`
  (at `-Os`) and `step_view.c` and `song_gen.c` (both at `-Oz`) also take `-fno-inline-functions
  -fno-jump-tables`, so their rendering and edit helpers stay outlined.
- **`sid_character.c`'s cold half** (1.8, for the Bluetooth build's room): `sid_character_cold.c`
  at `-Oz` holds the DAC-table builders (`sid_character_dac_custom`, `_dac_job`, `_build_dac`
  and their parameter helpers) and `sid_character_macro_changed`; everything that a tick, a
  slice or the audio path runs stays in `sid_character.c` at `-O2`. 784 bytes (the default image
  549,056 -> 548,272). The expert filter's `sid_character_expert_cutoff_hz` was tried in the cold
  half too and went back: it runs inside the filter build's slices, which grew from 27,409 to
  45,840 instructions against `REG_RING_PREPARE_SLICE` 40,000 (`character.rs`). With the split
  the slices are the same as before to the instruction (the busiest, 34,130 of 40,000); a chip
  reset's busiest pass 64,563 -> 64,636.
  Since 1.11 the whole of `sid_character.c` is `-Oz` and the lookup is its own unit at `-O2`
  (below).
- Measured and left at `-O2`: `live.c` (`ui_encoder` over `CHIP_PICK_INPUT` 400, K1 over
  `POPUP_INPUT`), `views.c`
  at `-Oz` (880 bytes, but K1's popup input reaches 250 of 250; it stays `-Os`), `chip_view.c` at
  `-Oz` (240 bytes; CHIP K1 on DIST reaches 245 of `CHIP_INPUT` 245), `grid.c` (3,360 bytes, but
  the tile renderer's frame grows 15 %), `live_view.c`
  (the instrument's frame, nearest its noise-chord gate) and `reg_ring.c` (the audio interrupt's
  pops). `boot.c` and `sid_dac.c` stay at `-O2`: at `-Os` they moved the thump stage over its 31
  instructions a sample, the boot timeline (LIVE chip B's golden) and a tune's pause (`sid_dac.c`
  again in 1.11, below).

- **1.8, room for Bluetooth** (the plan's R4 and R5), measured one file at a time on the image
  (16-byte steps). Taken: to `-Os` from `-O2` `lab_table.c` 496, `ui_sound.c` 112; to `-Oz` from
  `-Os` `lab_song.c` 416, `gt2_shape.c` 176, `screen.c` 128, `gt2_sng.c` 112: 1,440 bytes
  together (the image 546,768). Measured and left: `platform/fm1/lcd.c` (352) and `ui.c` (176) at
  `-Os` and `chip_ctl.c` (144) at `-Oz` put the main loop over `midi.rs`'s CC flood bound (5.009M/s
  of 5.0M) and LIVE's full-speed flood (6.33M/s of 6.3M); `scene.c` at `-Oz` (128) put SCENE's
  fire over its frame budget (109,591 instructions); `core/fx/fx.c` at `-Os` saved nothing.

- **1.11, room for connecting out** (2026-11-15), measured one change at a time on the default
  image (577,536 before), each through the emulator gates that bound it and CI. Taken: the radio
  driver's unit `ble_radio.c` `-Os` to `-Oz` 880 (no emulator gate sees the radio: its interrupts
  shrink too, `ble_wl82_rx_irq` 670 to 554 bytes, `ble_wl82_event_irq` 592 to 512, so it
  needs a device check with BLUETOOTH ON, a link and notes both ways, before a release ships
  it); `fx_slots_init.c` `-O2` to `-Oz` 1,856 (the boot's effect templates; no gate moved); `sid_character.c` to `-Oz` with
  `sid_character_expert_cutoff_hz` and its interpolation moved to their own unit,
  `sid_expert_hz.c`, at `-O2` 3,728 (the filter build's busiest slice 32,918 of 40,000; the whole
  file at `-Oz` puts it at 45,205; the thump's costliest block stays 5,845, the grit 19.13 a
  sample of 19.2); `grid_box` out of `grid.c` into `grid_cold.c` at `-Oz` 640 (the tile renderer
  stays `-O2`); `views_midi.c`, `settings.c`, `lab_edit.c`, `lab_table.c`, `ui_sound.c` and
  `user_sound.c` from `-Os` to `-Oz` 672. Together the image is 569,744 bytes, 9,772 under the
  ceiling; `midi.rs`'s map CC flood ends at 4.9996M/s of 5.0M (4.9987M/s before).
- Measured and refused in 1.11: `sid_dac.c` at `-Oz` (1,392): the default tables built at boot
  move the audio's phase against the firmware's clock, and two gates that sit at that phase fail
  with nothing else changed: `midi.rs`'s map CC flood 5.0017M/s of 5.0M (4.9987M/s without it)
  and `link.rs`'s clock jitter with a session, 3 ms against 1. `live_view.c` at `-Oz` (2,224):
  LIVE's frame costs the main loop 8,000 instructions a second more, the CC flood 5.007M/s of 5.0
  and LIVE's full-speed flood 6.34M/s of 6.3; its savings are in `live_compose`, the frame
  itself, so no cold half is left to split off. `live.c`'s cold writers (`li_write_all`,
  `li_reset_chip`, the slot pick and turn, about 550 bytes) and the effect inits of
  `fx_plate.c` and `fx_reverb.c` (658, the latter MIT-licensed) were not split: small for the
  churn. The remaining `-O2` files have nothing cold to speak of (`reg_ring.c`'s prepare helpers
  run in the gated slices, `input.c`'s LEDs every 10 ms of the main loop; `lcd.c` and `input.c`
  are adapted from Felucca). Those two MIDI gates are the thin spot of any change that moves the
  boot's length: `fx_slots_init.c` passed them, `sid_dac.c` did not.
- `sid_dac.c` at `-Oz` since the quality pass (2026-12-04): 1,376 bytes. With MIDI out's looks
  cheaper (below, MIDI out) the map CC flood has 4 % to spare (4.79M/s of 5.0M) and both gates
  pass, `link.rs`'s clock jitter included.

### Bluetooth MIDI (`SIDOU_BLE`)

- **One package** (the owner, 2026-11-08, decision 0011): `SIDOU_BLE` is on in the default and
  release build, and SETTINGS' BLUETOOTH is OFF by default. The image is 577,136 bytes, 2,380
  under the ceiling; RAMTEXT 44,864. `-DSIDOU_BLE=OFF` still builds SIDOU without the radio, which
  no release is and no gate builds. A build directory configured before the change keeps OFF in
  its cache (`option()` never overrides a cached value): configure warns, and the merge check
  configures with `-USIDOU_BLE`.

- The stack's host side (fm1-base `bt/ble`: link layer, host, ATT, BLE-MIDI, the central's scan
  and client) is its own unit, `platform/fm1/ble_stack_unit.c`, at `-Oz` (below), with
  `BLE_API` left empty (extern) as fm1-base's host tests build it. Inside `main.c`'s unit the stack
  came out 6,784 bytes larger at `main.c`'s `-mllvm -inline-threshold=225`, and clang's global
  merge mixed its state with `main.c`'s, so no `app.ld` rule could place it.
- **The radio driver is its own unit** (2026-11-08): SIDOU's glue `ble_radio.c`, which includes
  the driver (`ble_hw_wl82.c` with felucca-bsp's `fm1_ble.h`), is compiled alone (at `-Os` until 1.11)
  with `FM1_IRQ_DEFS 0` (felucca-bsp#31, vendored with `7e09895c`): its `fm1_irq.h` declares the
  fault record and `fm1_fault_c` instead of defining them, and `main.c`, the HAL's unit, still
  defines them once. Until then the driver had to sit in `main.c`'s unit, whose
  `-mllvm -inline-threshold=225` made it 3,264 bytes larger (the 1.8 plan's R6). The move saved
  2,992 bytes (580,000 to 577,008, 93 % of the plan's 3.2 KB). Since 1.11 it is `-Oz` (880 bytes
  more; untried on the device, above). `main.c` now includes only `ble_radio.h`, and the stack's include path
  and `BLE_*` settings go to `ble_radio.c` and `ble_stack_unit.c` alone. `fm1_irq.h` holds no
  state of its own (registers only), so the second unit's copy of its helpers is safe.
- Since the felucca-bsp move the stack is vendored (`third_party/fm1-base-ble`, fm1-base `698e2cb`,
  whose felucca-bsp pin is SIDOU's) and the radio headers sit in `platform/fm1/bsp/chip` beside the
  `fm1_irq.h` they include, so nothing is fetched or copied at build time. `fm1_ble_rf.h` includes
  `ble_rf_tables.h`; SIDOU's `platform/fm1/ble_rf_tables.h` includes the v15 table.
- **Bluetooth is a MIDI port of its own** (`MIDI_SRC_BLE`, 4): its packets go into `midi.c`'s
  input ring like USB's, but through their own parser and map (`midi_rx.ble`, `ble_map`), so a
  SysEx or NRPN cut on one port never mixes with another's. The packet ports are found by a table indexed by source
  (`midi_rx.packet_port`): two compares in `midi_rx_entry` instead of one put `midi.rs`'s TRS CC
  flood at 5.002M/s of its 5.0M bound and a USB drain pass at 8,006 of 8,000; with the table they
  are 4.996M/s and 7,974, as before the port. The Bluetooth parser's fields sit at the struct's
  end, so the others keep their offsets. A link that drops leaves a break in
  the ring for its source (`midi_ring_break`: a new epoch, nothing counted lost), so the receiver
  releases every held note and restarts only the Bluetooth parser; SIDOU's SysEx protocol stays on
  USB and TRS, and a Bluetooth break aborts neither. The port costs the default image 160 bytes
  and the RAM region 128.
- **1.8 is the peripheral** (the owner, decision 0011): `SIDOU_BLE_CENTRAL` was 0, so the central's
  scan table, client and DEVICES code are not built. The image with Bluetooth and its SETTINGS row
  is 578,016 bytes, 1,500 under the ceiling.
- **What connecting out costs** (measured 2026-11-15 on the 1.11 room's image, 569,744 bytes):
  `SIDOU_BLE_CENTRAL` 3 (no pairing) adds 7,408 bytes and 1 (with pairing) 12,920, with
  `ble_radio_scan` kept by the linker (`-u`) as the DEVICES page will keep it; the page itself is
  not in that (about 1-2 KB). RAMTEXT does not move.
- **Connecting out (1.11, `connect-out`)**, built from [the design](plans/2026-11-15-bluetooth-connect-out-design.md)
  the owner agreed: the central at level 3 (no pairing) in the one build; `SIDOU_BLE_CENTRAL` is
  no longer an option, as level 1 cannot fit and 0 would be a second product. The default image
  is 579,232 bytes, 284 under the ceiling: the stack 7,408, SIDOU's side (the glue, the record,
  the row, DEVICES, the toasts) 2,080. The first draft was 579,536, 20 over; 224 bytes came from
  the record written as the setting's bytes as they lie (a version byte, then
  `ble_setting_kept`, all bytes) instead of field by field, the page composed every frame it
  shows instead of comparing its lines (the menu's own cell diff sends only what changed) and a
  static peer for the connect, and 80 more from one setting struct for the mode, the address and
  the keyboard. The signal bars (about 190 bytes with the stack's `ble_scan_bars`)
  were the next to go and stayed. RAMTEXT is 44,864, unchanged; the RAM region has 6,932 bytes
  free (the views' DEVICES menu and lines, 260 bytes), NOINIT 7,632 (the scan table, the listed
  keyboards and the peer, beside the rings, zeroed with them at the radio's start).
- **The mode** is one byte, OFF / ON / KEYBOARD, followed with one sequence whenever it changes:
  the central let go (`ble_central_cancel`), the scan wish set for KEYBOARD, the radio off and on
  (`ble_enable(0)` then `(1)` unless OFF). The stack's link layer scans instead of advertising
  whenever the wish is on and no link is up, and goes back to it after a link ends, so KEYBOARD
  never advertises and a computer's link drops when KEYBOARD comes. The radio's first enable
  stays inside the start's guarded part (the start mark), as before.
- **Looking for the keyboard is initiating to its address** (`ble_central_connect` while the
  central is idle, KEYBOARD, a keyboard kept, not refused, DEVICES not open). The stack's
  initiator waits for that address's advertisement for as long as it takes and connects on it,
  which is what scanning for it and then connecting would do, in one step and without feeding the
  scan table; no pairing means no resolvable private address to resolve, so the address it
  advertised when picked is the one waited for. A device check (§38) shows whether the microKEY
  Air keeps its address.
- **Events from the central's state**: the glue compares `ble_central_state` each poll with the
  last it saw. READY is `KEYBOARD <name>`; IDLE after READY is `KEYBOARD LOST` (held notes are
  released by the link watch as for the peripheral); IDLE with `ble_central_fail` NEED_PAIR is
  `NEEDS PAIRING`, and the keyboard is not tried again until it is picked, the mode changes or
  the power is cycled, so a keyboard that refuses never loops. A link SIDOU lets go (DEVICES
  opened, the mode changed) clears the "was up" flag first, so it is not called lost. Toasts go
  from the glue to `ui.c` (`ble_radio_tell`) and the views' `views_keyboard_event`, so
  `views_frame` gains nothing.
- **DEVICES browses while it reads**: the page asks the radio for its list each frame it is
  composed; the radio counts itself browsing for 500 ms after the last read, feeds the scan
  table only then (the reports are drained and dropped otherwise), and does not look for the
  keyboard while browsing. The page's first read clears the table and lets a connected keyboard
  go, as the stack cannot scan with a link up. No exit hook is needed: HOME, a pick or anything
  that covers the page ends the reads. The page scans for as long as it is open, not 8 s as
  first written: with KEYBOARD a stopped scan would advertise; after 8 s with nothing heard it
  says `NO KEYBOARDS FOUND`, and a keyboard switched on later still appears.
- **The row** has 14 large characters, so `BLUETOOTH` (9) leaves 4 for a value: OFF and ON fit,
  KEYBOARD's states do not. In KEYBOARD the row's whole text is the state: `KEYBOARD NONE`,
  `LOOKING`, the keyboard's name (cut to 14) or `NEEDS PAIRING`; the popup always says BLUETOOTH
  and the mode (OFF, ON, KEYBOARD) as a detent changes it. The design's `KEYBOARD LOOKING` and
  `KEYBOARD <name>` (16 and up to 25) cannot fit a row. DEVICES' lines are the name cut to 10, a
  space and three bars (`FONT_V2`, `V5`, `V8` lit, `V1` unlit); a device that advertises no name
  shows `MIDI` and its address's last four hex digits.
- **The fake radio** (`-DSIDOU_BLE_FAKE=ON`, `ble_radio_fake.c`) replaces only what fm1-emu
  cannot run: the driver and the link layer, host and client. It answers the calls the glue
  makes (`ble_init`, `ble_enable`, `ble_ll_scan`, `ble_ll_scan_take`, the central's connect,
  cancel, state and fail, `ble_connected`, `ble_midi_ready`) with the link layer's rules (scan
  instead of advertising while wished, a link's end asynchronous, the central's LOST and
  NEED_PAIR as `ble_central.c` sets them) and calls the glue's callbacks as the stack does
  (`ble_app_state` on every link change, `ble_app_midi_in` through the vendored BLE-MIDI decoder
  as `ble_att.c` does). The scan table and its listing are the vendored `ble_scan.c`. emu-gate
  writes the air into symbols: advertising PDUs, a keyboard gone, one asking for Just Works
  pairing or a passkey, the passkey typed, a bond forgotten, a computer, a BLE-MIDI packet. The glue's own code is the same in both builds.
- **Pairing (1.20, `BLE_CENTRAL` 1)**, on the room RED MOON RITE's art left (the owner,
  2026-11-15, after §38: the microKEY Air answered `NEEDS PAIRING`). The stack's FULL level pairs
  as initiator, Just Works or a passkey SIDOU displays, encrypts with a bond and pairs again with
  MITM on the link when a Just Works key is refused. It cost 5,972 bytes with SIDOU's side (the
  default image 539,936 to 545,908, 33,608 under the ceiling; the measure on 1.11's image was
  5,512 for the stack); RAMTEXT did not move; the RAM region keeps 5,560 bytes free, NOINIT 8,248.
  - **The bond** is the keyboard's: the keys `ble_app_central_keys` hands over (in the BLE
    interrupts' context, copied and flagged; the main loop keeps them) go into record `0x10A`
    version 3, after the keyboard: what it holds (`BLE_KEYS_LTK`, `BLE_KEYS_AUTH`), LTK, Rand,
    EDIV. Each connect hands the stack the bond (`bonded`, `BLE_PEER_AUTH` for a passkey's), so a
    link after LOST or a power cycle is encrypted at once, as Apple's peripherals want (QA1831).
    The identity (IRK) is not kept: a keyboard behind a resolvable private address would not be
    found again (the initiator waits for the address it was picked at, as before); none is known
    to SIDOU's users.
  - **What is tried again**: `BLE_CF_KEY` (the keyboard left while the bond's encryption started:
    it lost the bond) drops the bond and connects once more, to pair afresh; `BLE_CF_NEED_MITM`
    (Just Works refused, a passkey needed) connects once more with `BLE_PEER_MITM`. Anything else
    that ends a link before READY (a pairing failed, a passkey typed wrong, authentication
    refused) is `NEEDS PAIRING`, not tried again until the keyboard is picked, the mode changes or
    the power is cycled, as before: NEEDS PAIRING's "not tried again" stays where pairing cannot
    help. A connection that reaches READY resets the "once". A pick forgets the bond.
  - **The passkey** is shown as a toast, `PASSKEY` and six digits on two large lines, for up to
    30 s (SMP's own timeout), from the first poll that sees `ble_central_passkey` while
    `ble_central_pairing`; the connection's toast, or `NEEDS PAIRING`, replaces it. A toast and not
    a popup: it is what the screen already shows large, without a new view.
  - **The peripheral** gets LL encryption and SMP as responder with the level (the stack's
    `BLE_SMP_LEGACY`): a Mac that asks to pair is paired; its bond is not kept (`ble_app_bond`
    stays empty), as BLE-MIDI to a computer needs none.
  - **What the fake radio proves**: the glue's whole pairing logic on the stack's API, with the
    keys made by the stack's own primitives (`ble_aes.c` is built into the fake image: the fake
    keyboard checks the confirm values with `ble_smp_c1`, so a wrong passkey fails as it would on
    the air, derives the STK with `ble_smp_s1` and the TK with `ble_smp_passkey_tk`). What it
    cannot: the stack's SMP state machine (`ble_smp_init.c`), the LL's encryption start and
    AES-CCM on the link, the timing over the air and a real keyboard's choices; those are
    hardware-test §38's.
- **BLUETOOTH in SETTINGS** is the menu's last item, after RESET, and only in a build with the
  radio: `views_radio_bind` hands the views the radio's hooks and adds the item. The setting and
  SIDOU's random static address are their own store record (key `0x10A`), not the settings
  record, so the settings schema stays 9; a unit whose BLUETOOTH never changes never writes it. It is saved two seconds after a change,
  from a static buffer (the store writes from the caller's memory over later polls).
- **The stock power setup before the radio** (2026-11-07, after the first device test reset at
  BLUETOOTH ON): SIDOU runs fm1-base's boot sequence first thing in `sidou_main`,
  interrupts off, before anything can start the radio (`ble_setting.c`, `-Oz`): VDC14 up to 7
  (1.60 V) and SYSVDD to 15 (1.38 V) with a read-back and up to three tries, then
  `fm1_power_stock` (the 1.3 V supply on its DC-DC, VDDIO 3.2 V, WiFi's regulator automatic). At the
  boot loader's levels flash fetches can come back wrong under the radio trim's current, which
  resets the chip with no fault screen (fm1-base's note; CTL-1 0.6 s into a start). The always-on
  P33 keeps whatever ran last, and an FM-1 that has run SIDOU for weeks has none of V15's setup.
  Every boot runs it, BLUETOOTH ON or OFF (`ble.rs` checks the rails and the record). Until
  Bluetooth was in the default build, the default left the boot loader's rails alone and a test
  pinned that; with one build that test had nothing left to prove, and the one that replaced it
  pins what OFF must leave alone: the radio and the main loop's time. `fm1_clock_stock` is not copied:
  SIDOU sets no clock of its own and is always started by the SDK's SPL, which leaves M-VAVE's
  360 MHz; the system clock's source byte is recorded so the device test can confirm it (6).
  STATUS shows the record on its READY line: `P` (or `!` after a start
  that reset), then VDC14 and SYSVDD at boot, after, the tries, whether the DC-DC was moved, the
  clock byte, in hex.
- **The image with Bluetooth is held to the release ceiling** (579,516, `flash_budget.rs`) and
  links against `app.ld` itself. From 2026-11-07 to 2026-11-08 the owner allowed
  the test build 500 bytes of the slot's 2 KB reserve (580,016) for the device test, after the
  power setup put it 500 over; the radio driver's own unit (above) brought it to 577,008, 2,508
  under, and the exception is gone.
- **BLUETOOTH ON is saved only after the radio started cleanly**, and a start that resets cannot
  loop: a word in NOINIT marks the start's dangerous part; found set at the next boot, the radio
  is not started, BLUETOOTH is saved OFF and STATUS shows `!`. A kept ON that fails at a later
  boot therefore costs one reset and comes back OFF; nothing has to be held at power-on. NOINIT
  survives a reset, not a power cut, so a power cut in the middle of a start leaves ON (the next
  start is tried again). `ble.rs` pins both orders.
- **With the radio off the main loop leaves it alone** (2026-11-08, the owner: no MIDI budget is
  raised for Bluetooth). Polling the radio every pass, pumping its input ring in every
  `midi_drain` and offering every outgoing packet to it cost the main loop about 0.6M
  instructions a second with BLUETOOTH OFF (`midi.rs`: idle 2.40 to 3.00M/s, the CC flood 4.98 to
  5.73M/s of 5.0, LIVE's full-speed TRS flood 6.24 to 7.00M/s of 6.3). Now one byte,
  `ble_radio_awake`, gates all three: the poll clears it once the setting is loaded and saved, the
  radio is neither wanted nor started and no link is left to drop; BLUETOOTH set ON sets it. The
  poll and the input pump run once an input frame (about 1.1 ms, `play`), not every pass: three
  instructions a frame when off, and Bluetooth's notes wait at most a frame, well inside a BLE
  connection interval (7.5 ms or more). The outgoing packets are offered once a tick, after the
  USB ones. Off, the loop costs what the build without Bluetooth costs to within 4,000
  instructions a second (idle 2.401M/s against 2.397). `ble.rs` pins it: with BLUETOOTH OFF, 3 s
  past the radio's start time, the main loop never calls `ble_radio_poll`.
- **Starting the radio:** never before 3 s after power-on (the boot's waits; in fm1-emu, where
  the start's waits time out, it holds the main loop 2.2 ms, `ble.rs` bounds it at 600 ms), then
  whenever BLUETOOTH is ON. OFF stops advertising and drops a link (`ble_enable(0)`), and ON again
  advertises without a second start. The address is drawn once and kept, so a Mac finds the same
  SIDOU after a power cycle.
- **The emulator gate** (`emu-gate/tests/ble.rs`, on the default build since 2026-11-08; before,
  on a second build named by `SIDOU_FM1_BLE_BUILD`): notes written into
  `ble_radio_in` by symbol play, and a link set down (`ble_radio_role`) releases them; the stack's
  state and the rings lie in NOINIT and the RAM region keeps `REGION_FREE_MIN` (7,348 bytes free);
  the setting is saved with an address and kept across a power cycle; the start comes after the
  boot's waits; with BLUETOOTH OFF the main loop never polls the radio. While there were two
  builds, the audio interrupt with the radio off was shown to be the default build's: a chord pressed at a block's end, then 1,000 blocks
  counted at the audio interrupt's own level in both builds, must come out less than one
  instruction in ten blocks apart (49,806,293 and 49,806,306, 389.11 a sample each). Block by
  block they differ: a 78-instruction item lands a block earlier or later with the main loop's
  timing (the Bluetooth build polled the radio each pass then, and `fm1_rf_burst_run` moves
  RAMTEXT 36 bytes), so equal totals over the same blocks are the strict statement. One instruction added
  to every block would be 1,000 apart. With one build the audio interrupt's own budgets
  (`ram_audio.rs`, `sid_budget.rs`) hold the build that carries the radio.
- The stack's unit builds at `-Oz` (fm1-base's `unity_opt = "z"`): 912 bytes less than `-Os`
  both ways.
- RAM placement: the stack's unit's `.bss` and the glue's rings and scan table (section
  `.noinit.ble_radio`) go to NOINIT, which `ble_radio_start` zeroes before `ble_init`. The radio's
  DMA reads `bb` (1,508 bytes) and the PLL table (972; its address goes into a register), so the
  driver's state stays in the RAM region. `fm1_crash` and felucca-bsp's `fm1_ble_bc` keep their
  `.noinit` places and are not zeroed. A `-DSIDOU_BLE=OFF` build has nothing they match.
- **The emulator gate's boot is anchored to the audio** (2026-11-08). `common::run_past_boot`
  steps 40 ms frames from reset until the boot screen is gone, and every test that boots through
  it measures from there. The stock power-up's waits (`ble_power_boot`: the rails a step per
  100 us, the DC-DC's three 1 ms waits) cost 5,063 instructions but start the audio 5.23 ms later
  (95,673,454 cycles against 94,419,091), so six tests moved by phase alone. A build without the
  radio and a 5 ms delay at boot reproduced four of them to the digit, so neither the radio nor its
  code was the cause. The Machine now records the cycle its first audio block ends, and
  `run_past_boot` catches up once with the audio, onto the frame grid the gate has always had:
  1,580,909 cycles after the first block, where the build without Bluetooth has it. A build whose
  audio starts on time steps exactly as before, to the cycle; one that starts later reaches LIVE
  at the same audio phase. Fixed this way: the USER profile's render match and `midi.rs`'s map
  CC flood (4.9985M/s of 5.0, 4.9957 before Bluetooth). Not fixable this way: the firmware's own
  clock (`uptime_ms`, the input scan, the ticks) counts from reset, so a later audio start moves
  the audio against the firmware's own timers, and no anchor lines up both. Four tests depend on
  that phase, and fail the same on the Bluetooth build and on a build without the radio delayed
  5 ms at boot: the thump stage (32.14 instructions a sample of 31; 30.86 before), a sounding USB
  PUT (247.4 ms a packet, under the 250 ms gap; 263.2 before), Live Link's MIDI out (8 CCs with a
  session against 12 alone; the test allows one fewer) and its clock out (a transport message
  2 ms later with a session). They wait for the owner's decision; no bound is raised.
- **The four predate Bluetooth** (2026-11-08): 1.8.0's own image (main `348a77c7`, no radio)
  with 0 to 13 ms of delay at boot fails each of them at some offsets; it passes all four only at
  0 ms, the offset their bounds were set at.

  | Boot delay, ms | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | Thump, a sample (31.0) | 30.86 | 35.53 | 34.52 | 34.52 | 35.53 | 31.76 | 31.76 | 31.76 | 30.86 | 31.76 | 33.07 | 32.14 | 33.07 | 34.52 |
  | PUT, ms a packet (250) | 263.2 | 263.4 | 246.8 | 263.2 | 262.4 | 247.5 | 262.7 | 247.5 | 247.5 | 262.9 | 247.6 | 262.5 | 263.1 | 246.7 |
  | MIDI out CCs, alone / with (with + 1 >= alone) | 8/12 | 8/9 | 11/8 | 12/8 | 12/8 | 12/11 | 12/12 | 12/12 | 10/12 | 8/12 | 8/12 | 8/9 | 11/8 | 12/8 |
  | Clock out, worst ms late with / alone (+1) | -1/1 | 0/0 | 0/0 | 0/0 | 0/0 | 0/0 | 2/0 | 2/0 | 3/1 | 3/1 | 2/1 | 2/1 | 2/1 | 2/1 |

  - *The thump*: the stage's cost per block peaks at 5,845 instructions (45.7 a sample) at every
    offset; a note's thump runs 27 to 30 blocks at about 5,000-5,850, then 48 a block idle. The
    phase moves how many blocks pay the first-block cost (1 or 3) and how many blocks the 100 ms
    window holds (34 or 35), so the average over the window runs from 30.86 to 35.53 (a note's
    total from 138,256 to 154,620 instructions). The audio interrupt pays it, but no block is
    heavier than at the bound's phase. A budget set at one phase: the honest worst over the sweep
    is 35.53 a sample over the window; a phase-free measure is the per-block peak (5,845) or a
    note's total until the stage idles. **The budget is per block since 2026-11-08** (the owner):
    `character.rs` bounds the stage's costliest audio block during a note's thump at 5,845
    instructions, 1.8.0's, the same at every boot offset. What the audio interrupt must fit is a
    block, so a block is the unit; an average over a fixed window depended on where the window cut
    the thump, and could pass a heavier block or fail a lighter one.
  - *The PUT gap*: every packet-to-packet interval is 257 to 270 ms at every offset; the store's
    hold gap (`hold_ready`: 250 ms since the last hold's program, on the firmware's millisecond)
    is kept. `up` divides 16 packets by a window that holds 15 full gaps plus the first packet,
    which comes 17-18 ms or 275 ms after the metadata depending on when the last hold was, so it
    reads 246.7 or 263. A host never sees packets closer than 250 ms. The test measures the
    window: the smallest interval between consecutive packets' ACKs measures the gap itself, and
    `usb.rs` asserts it is 250 ms or more since 2026-11-08 (259 on the default build).
  - *MIDI out*: nothing is lost. A three-detent turn glides the cutoff in steps about 8 ms apart;
    MIDI out sends the current value once a 10 ms tick, so some steps fall between ticks, with or
    without a session. Every CC sent is a value the parameter held, within a tick, and the last
    (0x7F) always goes. The count (8 to 12) is that aliasing. Phase-free: every sent CC is a value
    held at its tick, within one tick of the change, and the last value arrives, in both runs.
    `link.rs` asserts that since 2026-11-08: each CC the host gets is a value the cutoff held, at
    most 12 ms after the cutoff took it (the 10 ms tick, the USB frame it waits for, and the
    millisecond the trace resolves), and the last is 0x7F; the count is no longer compared.
  - *Clock out*: nothing is lost; with a Live Link session a start, song position or continue
    reaches the host up to 3 ms later. Transport packets and Live Link's cell frames share
    `usb.c`'s FIFO (`mo`); Live Link leaves `MIDI_SYNC_OUT_MAX` packets of room, so a transport
    packet is never refused, but it queues behind a frame's packets already there, and the host
    takes 16 a 1 ms frame. The bound is (MQ - `MIDI_SYNC_OUT_MAX`) / 16, 4 ms. A firmware change
    could keep Live Link's frames to one USB frame of the ring (at most 1 ms ahead of a transport
    message; fewer cell frames a second), without touching the vendored `usb.c`; or the test
    takes the queue's bound.
    *Corrected 2026-11-08, measured from the ring:* `link.rs`'s
    `transport_out_goes_as_without_a_session_at_most_a_usb_frame_later` times each of 101
    transport messages (2 s of a song with CLOCK OUT) from the moment it enters `usb.c`'s ring to
    the host: at most 2 ms alone (the millisecond the test resolves and the USB frame), 3 with a
    session, at every boot offset from 0 to 13 ms. A Live Link frame already holds its packets
    back unless the ring has room for them and `LINK_RING_KEEP` (at most 10 waiting), and the
    queue adds one USB frame at most. The 2 to 3 ms the older test reports come from its
    reference: it times arrival from the millisecond it sees `song_transport`'s call count move,
    which lands a millisecond before or after the packet is queued depending on the run (alone,
    queued at 19 ms and seen at 20; with a session, queued and seen at 15). No firmware change is
    needed for "at most 1 ms later". The older test's timing is retired (the owner, 2026-11-08);
    the one test now also checks what it guarded besides: start, stop, song position and
    continue reach the host in that order with a session as without, and the clocks' jitter
    grows by a millisecond at most.
- Started at boot in fm1-emu, which models no radio, SIDOU still boots and plays, but the start-up
  holds the main loop past `boot.rs`'s 900 ms window: a real start comes after the boot's waits.
- The image links against `app.ld` itself since it fits (2026-11-08). Before, over the app slot,
  the Bluetooth build linked against a copy with a larger XIP region, written at configure time.
- The option record names `SIDOU_BLE=ON` as it names every default (`DEFAULT_OPTIONS`,
  `sidou_option_defaults`). `SIDOU_BLE_CENTRAL` is recorded only when it is not 0
  (`ABSENT_WHEN_OFF`), and `sidou-pack` fails any record that names an option outside
  `DEFAULT_OPTIONS`.

### Second core (`SIDOU_CPU2`)

- **On by default since 2.0** (the owner, 2026-11-18, after the device day:
  [hardware-test §42](hardware-test.md#42-20-the-second-core-on-the-device),
  [decision 0010](decisions/0010-second-core-reopened.md), [the spike](plans/2026-11-15-second-core-spike.md)).
  On the owner's FM-1 core 1 has an FPU and runs SIDOU's float render; with SIDOU LOOP and the
  keys, core 0's audio time is AVG 16.6 %, WORST 29.4 % with chip B on core 1 against AVG 31.4 %,
  WORST 41.7 % with chip B on core 0 (the average 47 % lower, the worst 30 % lower; about twice
  fm1-emu's 7.5 % and 14.3 %, which counts instructions and models neither the cache nor flash
  waits); a 30-minute soak heard nothing wrong and SAVE, SAVE AGAIN restarted on two cores. Every
  fallback stays: the self-test, one core until power-off with the same sound, the bar in NOINIT,
  SAVE, SAVE AGAIN on CORES to lift it. The option record names `SIDOU_CPU2=ON` in every release
  (`DEFAULT_OPTIONS`), so `sidou-pack --verify` and `tools/preflash` fail an OFF package.
- **The OFF build is kept as the emulator gate's reference, never shipped.** `-DSIDOU_CPU2=OFF`
  builds the image with no second core at all (no worker, no hand-over, no meter, no CORES page),
  555,908 bytes. CI and `tools/merge-check` build it into `build/fm1-cpu1` and `cpu2.rs` holds the
  default image to it: chip B on core 1 and every fallback play its samples, core 0's worst block
  drops by chip B against its own, and the layout test finds none of core 1's code in it. A
  reference that has no hand-over can catch a fault common to both of the default image's paths,
  which the default image fallen back to one core cannot, and it keeps the option buildable for a
  unit whose core 1 the fallbacks do not catch. Its size needs no gate of its own: it is the
  default image less the second core's code. Dropping the option would have cost no tests but this
  reference; the build costs CI nothing new, as it takes the old two-core build's place.
- **Every gate runs on the default, two-core image**, so core 0's budgets measure with chip B on
  core 1 wherever chip B plays beside a one-chip player. A unit that falls back renders chip B on
  core 0 inside the same block, so the two-chip worst case with every slot's heaviest effect is
  held to the audio target twice (`chip_b.rs`, `..._on_one_core_or_two`): on two cores and on the
  same image with core 1 retired by a fault at its first FPU instruction
  (`booted_fallen_back_to_one_core`). The emulator steps core 1 beside core 0, so the gate's
  run takes longer in time, not in what it checks; the `cpu2` shard, which ran a subset of the
  gates on the ON image, is gone. Moving every gate over found timing the subset never met: the
  self-test before `sidou_main` (now in the LCD's wait, below), and a SysEx sent within 10 ms of a
  bus left idle for 100 ms (`usb.c` marks it suspended until its 10 ms frame check sees the frame
  number move, and `midi_sysex_service` drops a USB frame while it is). A plugged host sends a
  frame every millisecond, so `usb.rs`'s `keep_sounds` keeps its frames going through the settle;
  a host that sleeps and wakes waits out USB's 10 ms resume recovery before it sends.
- **STATUS's input stays within the popup's 256 instructions** with the CORES page in every image:
  `status_input` tests the event for ALGORITHM before anything else and the flip
  (`cores_chip_b_flip`, which reads the report on the stack) is kept out of line, so a knob over
  STATUS costs 255 (the OFF build 249; inlined, the report's frame made it 260). The RED MOON
  RITE song frame, the fire's and the scopes' goldens moved by a frame's phase with the main loop's
  new time.
- **Sizes at the switch:** the default image 559,796 bytes (19,720 under the 579,516 ceiling;
  +3,888 against the OFF image), RAMTEXT 45,728 of 49,152 (+704), the RAM region 5,128 bytes free
  (the floor is 5,120), NOINIT 11,384 of 15,696 bytes. The two-chip worst block with every slot's
  heaviest effect: 1,672.2 instructions a sample on two cores, 2,491.4 fallen back to one, against
  the target of 2,700.
- **felucca-bsp's worker byte for byte**: `chip/fm1_cpu1.{h,S}` with `FM1_CPU1_FALLBACK 1` (one
  core until power-off after a failure, never a restart) and `FM1_CPU1_TIMEOUT_US 1000` (2.6 times
  chip B's worst job at 240 MHz, and the block still has room to render chip B on core 0).
  `fm1_cpu1.h`'s state is static and the fault handler (`fm1_irq.h`'s `fm1_fault_c`, which calls
  `fm1_cpu1_fault_c` with `FM1_CPU1 1`) is `main.c`'s, so `main.c` includes it and gives three
  wrappers, `cpu2_core1_run`, `_wait`, `_retire`; `cpu2.c` holds the job and the self-test.
- **Started in `fm1_cstart`**, after the RAM copy and the constructors, before `sidou_main`:
  interrupts off, no audio and no timers running, felucca-bsp's start that works. The bar
  (`.noinit`) carries a build id, the first 32 bits of SHA-1 of the version, the product and the
  option, so a new version lifts a bar an older one set; a rebuilt image of the same version keeps
  it until power-off, as long as any bar lasts.
- **What core 1 renders:** chip B in `audio_fill` whenever it plays beside a one-chip player (the
  song or LIVE's keys on chip B, a one-SID tune), with the scope's tap on it or not
  (`scope_render`). Core 0 hands it over, renders chip A, then waits (`cpu2_chip_b_back`); a job
  refused or failed renders on core 0 from the same state (felucca-bsp drops a job before it runs,
  never twice). A 2SID tune's chip B stays on core 0: `psid_ctl_block` renders both chips between
  the 6502's writes.
- **Layout:** `.c1_text` and the hand-over (`fm1_cpu1_run`, `_wait`, `_retire`, `_check`, the
  wrappers, `cpu2_chip_b_*`, `cpu2_render*`) in `.ram_text`; the self-test in flash calls them
  through `SIDOU_FAR` (no direct branch crosses, `ram_audio.rs`). `fm1_cpu1.S`'s stacks (3,072
  bytes) go to `.noinit`, not `.bss`: in `.bss` the RAM region keeps under `REGION_FREE_MIN`, and
  the start marks them anyway.
- **Cost:** image 579,424 bytes (+1,888, 92 under the 1.8 ceiling of 579,516), RAMTEXT 45,488
  (+624), the RAM region 7,172 bytes free (+160: the mailbox, the fault record, the job), NOINIT
  +3,072 (6,408 left). Core 0's worst block with two chips at their worst (`chip_b.rs`'s patch):
  788.5 instructions a sample on one core, 417.9 with chip B on core 1, whose job is 366.3.
- **The flash gate: the interrupt-only rule, units unchanged.** felucca-bsp wants `fm1_cpu1.h` in
  the flash driver's unit, so the gate sees core 1's idle word. SIDOU's driver is in `midi.c`, built
  with Felucca's `usb.c` flags, and `ble_setting.c` and the flash spike have their own copies of
  the gate; moving the worker and the fault handler there would build the worker under `usb.c`'s
  flags and still leave the copies. So `midi.c` builds the gate without `FM1_CPU1`: it lets only
  core 0 with its interrupts masked into a flash transaction. That is safe because a job is
  outstanding only inside `audio_fill` (the audio interrupt) or the boot's self-test (before any
  interrupt is on), and both wait for it or retire core 1 before they return; no interrupt writes
  the flash (the store, the update and the settings write from the main loop). So whenever the
  flash's chip select is low, core 1 polls in its RAM loop or is held. The render core 1 runs is
  `.ram_text` and reads no flash data either (`the_audio_path_reads_no_data_from_flash`, run on the
  two-core image). Proven in fm1-emu (`cpu2.rs`, `a_flash_write_never_runs_while_core_1_has_a_job`):
  a song saved while chip B plays on core 1 holds the chip select low for 36,092 instructions,
  none of them with core 1 outside its loop, and core 1 runs 349 jobs meanwhile.
- **The start-up self-test** (the spike's mitigation): after the start, core 1 renders a fixed
  patch (pulse, noise and a ring-modulated triangle through the resonant filter: the FPU, the
  noise and the filter) for 100 blocks while core 0 renders its twin, compared block by block. A
  difference retires core 1 (`gave_up` 0x10, barred until power-off); a refused or late job retires
  it as the hand-over does. The two chips borrow the effect pool (128 KB, before `audio_init`; two
  chips are 70 KB) and leave it zeroed. About 25 ms (6.1 M instructions on core 0) and about 370
  bytes of flash. It runs inside the LCD's 150 ms reset wait (`while_lcd_resets`, beside the
  noise tables and the song's load), not before `sidou_main`: there it pushed the audio's start
  from 397 to 422 ms after power-on in fm1-emu, past `boot.rs`'s 400 ms; in the wait the boot
  keeps its time (396 ms) and the interrupts are still off. It closes the spike's gap: a misread inside the render, which the
  mailbox's check word cannot see. Measured in fm1-emu (`SIDOU_CPU2_SWEEP`, 40 units each): misreads only in core 1's
  render at 1e-5 a load reached the sound unseen on 18 units without the self-test, damaged it on
  20 more before the timeout retired them, and left 2 clean; with it all 40 were retired at power-on
  and played one core's samples. Misreads on any load (1e-5, 3e-6, 1e-6) were caught clean on all
  40 units with and without it: in the app core 1 polls its mailbox most of each block, so a
  unit's first misread almost always lands in the loop (the spike's bench, core 1 busy throughout,
  overstated the gap).
- **The fallbacks play one core's samples** in fm1-emu (`cpu2.rs`): a core 1 that misreads from
  power-on, that misreads its mailbox as chip B plays, that stops answering after 250 jobs, and
  one that faults at its first FPU instruction (the debug unit's error raised on core 0, through
  `fm1_vec.S` and `fm1_cpu1_fault_c`, as felucca-bsp describes the chip). A core 1 that stops in
  the middle of a job leaves chip B's state part-advanced: one wrong block, then on (inferred).
- **In emu-gate** the app's runner steps core 1 one instruction after each of core 0's in
  `run_ms` and through fm1-emu's `run_dual` in `run_ms_jit` (`common/dual.rs`'s `Core1`), holds it
  while `C1_CON` says so (upstream report 20) and raises a core-1 fault on core 0 itself (report
  21). Comparisons with the default build drive both chips through the register ring at cues on
  the audio's block grid: the main loop's own timing differs between the builds (a song's first
  note or a UI frame can land a block apart), so the song and the tunes are held to the host's
  render on the default, two-core image instead.
- **Device-only:** answered on the owner's unit on 2026-11-18 (§42, the first bullet): core 1 has
  an FPU, it did not misread in 30 minutes of SIDOU's load, and the hand-over's gain is above.
  Whether the watchdog resets core 1 was not run (it needs §10's hang build); SIDOU holds core 1
  first thing at every boot either way.
- **STATUS's fourth page, CORES, for every player since 2.0** (built for the device day,
  hardware-test §42). The app's code for it is under `SIDOU_CPU2` (`sidou_live` gets the define
  with the option), so the OFF reference has three STATUS pages. The platform hands the page a report
  (`views_cores`, bound in `ui.c` as the radio is): core 1 RUNNING or OFF, the reason, its jobs,
  where chip B renders, core 0's audio time and the small print. Big text for what the owner reads
  off the device; the register words are small print, read once and photographed.
- **Core 0's audio time is the audio interrupt's own TIMER4 span**, from its entry to
  `audio_block_end`, summed over 345 blocks (about a second: `AVG`) and its largest since the
  last switch or the boot (`WORST`), shown as a percentage of a block (69,631 ticks at 24 MHz). The
  sum runs in `cpu2_meter_block` in RAMTEXT, no division in the interrupt; the main loop divides.
  In fm1-emu the page's AVG matches the emulator's own instruction count of the interrupt (7.5 %
  with both chips at their worst on two cores, 14.3 % with chip B on core 0, at 240 MHz and one
  instruction a cycle); on the device it is the real time, caches and `csync` included.
- **One core against two on the same image.** The OFF build has no meter, so ALGORITHM on CORES
  switches chip B between core 1 and core 0 (`cpu2_chip_b_away` refuses the hand-over); core 1
  idles in its RAM loop meanwhile and takes jobs again on the way back. Chip B on core 0 is the
  default build's render path plus one byte's test, so the difference between the two AVGs is the
  hand-over's real gain. The switch resets WORST, so each side's worst is its own.
- **ALGORITHM stays on CORES for players (2.0).** It is one turn on the page that shows its result
  at 2× (`CHIP B CORE 1` or `CORE 0`, and AVG and WORST moving with it), so the popup rule is met
  without a popup, and it is the one way a player can hear for themselves that the two cores sound
  alike and see what the second core gives back. It changes no sound and nothing kept: chip B goes
  back to core 1 at the next start (`chip_b_on_core0` is in `.bss`). Hiding it behind a held key
  or a setting would add a gesture for a diagnostic that does no harm.
- **Lifting the bar: SAVE, then SAVE AGAIN on CORES** (the confirmation every irreversible step
  takes; HOME backs out). It clears the bar's word and restarts through `fm1_reboot` (the audio
  stopped, the boot guard told it is on purpose, core 1 held), because core 1 can only be started
  at power-on, before the audio and the timers. Without a fallback it is a plain restart, which the
  device day also uses as its reset check.
- **`C1_CON AT BOOT`:** `fm1_cstart` reads core 1's control register before it holds core 1. After
  a cold boot it shows the chip's reset value; after a watchdog reset (§10's hang build with the
  option) bit 3 set and bit 1 clear would mean core 1 kept running through the reset. SIDOU holds
  it first thing either way. fm1-emu drops core 1 and resets the register at every reset, so only
  the device tells.
- **WHY says FAULT whenever core 1's fault record is set.** In fm1-emu, core 1's first FPU
  instruction raises the debug unit's error, but core 0 takes it only after the self-test's wait
  has timed out (fm1-emu raises it as interrupt 1, which core 0 takes only once the boot turns interrupts on), so `fm1_cpu1_gave_up` says LATE; the fault
  record (PC, DBG bit 10) is there all the same. The page names the cause, and shows the record
  in small print. Whether the chip raises it sooner is the device's to tell.
- **SILENT** (core 1 never reports in at the start) has no injection in fm1-emu's core-1 model, so
  the page's word for it is untested; the other five reasons are (`cpu2.rs`).

### `gt2_song.c` at `-Oz`: timing only

- At `-Oz`, `gt2_song.c` is 384 bytes smaller and four LCD goldens move (`live-c64`, `live-keys-b`,
  `scene-rule30`, `scene-stars`). The cause is timing: in fm1-emu, pressing the key 0.1 to 1.9 ms
  later on the `-Oz` build gives audio bit-identical to the `-Os` build's, and the screen
  identical to the golden.
- Measured in fm1-emu (2026-10-31): both builds reach LIVE at the same millisecond (1,880 ms) with
  identical audio; at `-Oz` more small helpers go out of line and the main loop runs about 39,000
  more instructions during boot, so the test's key press is handled later and the note starts one
  128-frame block earlier: the scope shows another phase of the wave and the meters move a few
  pixels. Of the six SCENE goldens at `-Oz`, fire, plasma, ant and RED MOON RITE match.
- No undefined behaviour shows: the host's 419 song tests pass under clang's UBSan with the C at the
  default level, `-Os` and `-Oz`; under GCC 13's sanitizer at `-O2` and `-Oz`, five song test
  binaries pass (104 tests; `song_snapshot` does not link against GCC's sanitized runtime).
- `gt2_song.c` stays at `-Os`: at `-Oz` four goldens would have to be regenerated for 384 bytes.
- Looked at again in the quality pass (2026-12-04), with RULE 30 and STARS gone (two goldens
  left, `live-c64` and `live-keys-b`): a test press that stays put whatever the boot's length would
  have to line up the key, the audio's 128-frame blocks and the UI's 40 ms frames to the block. Not
  worth 384 bytes; `gt2_song.c` stays at `-Os`.

## SID emulation

### Instruction budgets and SRAM placement

- The audio path's functions in `sid.c`, `sid_osc.h` and `sid_env.h` (those `app.ld` names) run in
  the audio interrupt from SRAM; `sid_init` runs from flash. `sid_clock`'s step is 16 cycles: no
  longer than `sid_render`'s step at any PAL rate up to 61.5 kHz, so `sid_clock` is never coarser
  than rendering. The loop's cost does not matter: `sid_clock` is for tests and register-accurate
  seeking, not the audio path.
- Deferred noise shifts repeat with the register's period (2^23 - 1): fold the count before it can
  wrap (after about 19 hours at the top pitch). A call adds at most one rise per 16 cycles, well
  inside the 2^31 left.
- The power-up envelope: each counter at 0xaa, releasing at rate 0 to 0 (the first step on the third
  cycle, then every 9 cycles, through the exponential divider: about 6 ms), cycle-exact with
  reSIDfp.

### Output levels and headroom

- `OUTPUT_GAIN` leaves headroom for the 6581 DC offset and filter peaks. reSIDfp's output level
  relative to `OUTPUT_GAIN`: the RMS of one unfiltered voice at volume 15 (sawtooth, triangle and
  50% pulse), measured through its mixer and output stages: 3.37 dB louder on the 6581, 1.05 dB on
  the 8580. At this level three voices at maximum resonance clip the 8580 by up to about 1.1 dB, as
  they clip reSIDfp; the 6581 passes full scale by 0.36 dB at worst.
- The thump at a note's start: the peak a DC rising linearly over the attack (2 ms to 8 s) reaches
  through the 16 Hz DC blocker, tau / T (1 - e^-T/tau), so a slow attack hardly thumps. The voice
  DC's rise is the louder transient (at thump 1, two voice DAC units for a fast attack's note from
  silence). Neither needs headroom in the chip: the output stage plays both after the effect slots.

### 6581 filter and output path

- Fitted to reSIDfp's 6581 at 44.1 kHz: filter sweeps at small and full scale, cutoffs and damping
  measured from reSIDfp.
- The non-linearity at amount 1: `NL_LEVEL` 0.055f (g per unit |hp|), `NL_LEVEL_REF` 0.13875f,
  `NL_LOAD` 0.13125f, `NL_LOAD_REF` 1.7375f, `NL_FLOOR_HZ` 240.7f.
- reSIDfp's 6581 filter outputs against its unfiltered voices: the low-pass and high-pass inverted
  (inverting op-amps), the band-pass not; each mode's passband gain (`MIX_GAIN_LP` 0.6875f,
  `MIX_GAIN_BP` 0.8125f, `MIX_GAIN_HP` 0.5f); and its op-amps' finite gain A, which makes the
  integrators leak: the band-pass carries `MIX_LEAK` (1 / A, 1.0f / 3.375f) of the low-pass, the
  high-pass 2 `MIX_LEAK` of the band-pass and `MIX_LEAK`^2 of the low-pass.
- With the low-pass on, everything the mix takes from it gets louder with the resonance (`MIX_LP_RISE`
  0.185f a unit of damping below `MIX_LP_NO_RESONANCE_K`): in reSIDfp the finite gain of the op-amps lets
  the damping lower the passband, so at 65 Hz a sawtooth is 0.24, 0.51, 0.82, 1.16 and 1.55 dB louder at
  resonance 3, 6, 9, 12 and 15 than at 0, the same at every cutoff above the note, level and mix with the
  low-pass in it. SIDOU's stayed flat. A line in the damping is within 0.1 dB. `update_mix` works it out
  when `$D417` or `$D418` is written, from the resonance table's first curve: following the damping at
  every cutoff change too put the worst block at 552.2 instructions a sample of 550 and the `.sid` path
  at 120.1 of 120, for at most 0.13 dB while LAB blends two curves. Pure band-pass and high-pass are
  left alone: their leak of the low-pass matches worse with the rise (band-pass sweep 0.78 dB RMS, 0.67
  without).
  - The low-pass's passband error spans 2.4 dB instead of 3.5, but its upper end went from 1.79 to
    2.10 dB: near FC 256 the low-pass was 1.8 dB loud at resonance 0, and the missing rise hid it above.
  - Three voices of the same pulse with all three modes on at resonance 15, volume 15 and the cutoff open
    pass full scale by 0.36 dB, where they kept 0.5 dB; reSIDfp's loudest such mixes reach 0.35 dB.
- The DC each input routed into the filter brings at the operating point: `DC_FILTER_INPUT`
  1.15625f. It moves the cutoff only (it enters the load term, not the signal: as a step through a
  resonant low-pass it would ring past full scale where reSIDfp's saturating op-amps do not).
- The external filter's low-pass with reSIDfp's resampling: one pole, fitted to reSIDfp's output at
  44.1 kHz (`OUT_LP_HZ` 13154.0f), not the external filter's 15.9 kHz nominal pole, which leaves out
  the resampler's roll-off.

### Volume steps (samples through `$D418`)

- A silent chip still puts a DC through its volume, so a tune that writes `$D418` thousands of times a
  second plays samples. SIDOU had only the voices' own DC, which follows the envelope: with the voices
  silent a full step was 0.008 of a sawtooth's RMS, against reSIDfp's 4.27 (6581) and 0.95 (8580).
- `VOLUME_DC` is reSIDfp's step from volume 0 to 15 on a silent chip, in 1/25 of the sawtooth's RMS, by
  filter mode (`$D418` bits 4-6) and the count of inputs routed to the filter (`$D417` bits 0-3; EXT IN
  counts as a voice does). `VOLUME_DC_UNIT` turns it into the mixer's units. Within 1 dB of reSIDfp in
  all 80 cases (`volume_steps.rs`). Bit 7 (voice 3 off) is left out: 1.7 dB on the 6581.
- No cost a sample: between writes the DC is constant and the output stages after it are linear, so a
  write moves their state (`out_lp`, `dc_x1`) by the change instead of the loop adding the DC.
- Only a `.sid` tune hears it (`sid_hear_volume`: the FM-1's `.sid` player and the site's original). The
  keys, LAB and songs would gain a thump whenever a volume is set. A tune starts hearing it at the end
  of the first block with the volume up, so its first `$D418` write does not thump, and a stop clears
  the output stage (`sid_rest_output`).
- `VOLUME_DC` and the two functions are read and run in the audio interrupt, so `app.ld` puts them in
  RAMTEXT: the table there costs no data RAM.
- The emulator's USB tests count an SIE access as nested in the audio interrupt only when more than 32
  instructions of the interrupt follow it. The interrupt clears `in_audio` a few instructions before it
  returns, the poll may land there with the render over, and this change's timing made it.
- Checked with HVSC tunes rendered from the same writes (spectra, 24 s, against reSIDfp): Dragon, which
  opens with samples alone, 0.65 before and 0.96 now; Careless Whisper 0.99 both times.
- The 6581 filter at the bottom of its cutoff with full resonance (Myth, LP+BP, FC under 1024) is about 4 dB
  under reSIDfp below 500 Hz; libsidplayfp's SIDLite is 2 dB over it.
- Still too quiet: samples played through a voice's registers with writes a few cycles apart (La Mer,
  8580, voice 3's test bit), about 10 dB under reSIDfp. SIDOU takes one point of the waveform a sample.

### exp_neg approximation

- exp(-x) for x >= 0, without libm: (Taylor series of exp(-x / 16))^16. For `sid_init`'s output
  pole, x = 2 pi `OUT_LP_HZ` / fs: within 5e-6 relative from 22.05 kHz up, 3e-5 at 16 kHz, 0.3% at 8
  kHz, and 27% low at `sid_init`'s lowest rate, 4 kHz, where exp(-x) is 1e-9. `out_c = 1 - exp_neg`
  is within 5 ULP of exact at every rate `sid_init` accepts.

- The 6581's loud chord (three voices, resonance 0, cutoff swept above the chord): reSIDfp's
  band-pass stays about 4.5 dB louder than SIDOU's and its low-pass about 3 dB quieter, a steady
  offset over the sweep. Tried on 2026-11-03, each against the whole `filter` test, none kept:
  - `SID_NL_M_MIN` 0.30, 0.25, 0.20: the chord band-pass only moves 4.37 to 4.25, 4.18, 4.13 dB,
    and the noise3 high-pass and the chord high-pass leave their ceilings. The lower bound on the
    load is not the cause.
  - A soft saturation `x / (1 + K |x|)` on both integrator states: K 0.02 brings the chord
    band-pass to 0.88 dB and the chord low-pass to 7.1 dB; the small-signal low-pass is 6.7 dB.
  - The same on the band-pass state alone: K 0.08 gives chord band-pass 1.04 dB, low-pass 5.0 dB.
    K 0.02 gives 2.71 and 4.75.
  - On the filter's input (K 0.01, 0.03, 0.1): the chord band-pass does not improve (4.47, 4.66,
    5.20 dB) and the chord high-pass leaves its ceiling.
  Every cheap saturation moves the band-pass and low-pass errors in opposite directions. A fit
  that holds all three modes needs the op-amp's transfer curve itself (reSIDfp's `opamp_rev`
  table) and the integrator's gate-voltage dependence. Measured against reSIDfp's source and the
  1.5 image on 2026-11-03, a port does not fit: the 6581 model's tables are about 11 MB (`mixer`
  about 3.7 MB, `summer` 2.6 MB, `volume` and `resonance` 2 MB each, `vcr_n_Ids_term` 512 KB,
  `opamp_rev` and `vcr_nVg` 128 KB each) against 10,080 bytes free below the image ceiling; reSIDfp clocks
  the filter every SID cycle, about 22 times SIDOU's per-sample step; and the filter runs in the
  audio path, whose RAMTEXT had 16 of 49,152 bytes free then (4,288 since 1.7 moved the song player out). Only a fitted curve could stand in, as the
  present model does.

### Oscillator

- Noise tables the audio path reads: built once before anything runs instead of loaded from the
  image. On the device the boot calls `sid_noise_tables_init` in the LCD's reset wait; on the host
  it is a constructor. On the device they lie in POOL (SRAM), not in `.data`'s copy in flash and in
  the RAM region.
- `SID_NOISE_JUMP[k][i]` is the register after 2^k plain shifts of bit i alone: row 0 is one shift,
  each further row the one before applied to itself. `SID_NOISE_WB_BYTE[h]` is `SID_NOISE_WB`'s two
  halves for the output's bits 4..11 at once.
- Each compiled row's index row in `SID_PD`: `sid_osc_update_mode` reads it in the audio path, so
  RAM on the device.
- The waveform output of the last cycle: what the voice's DAC sees, and OSC3 on the 6581. `src_acc`
  is the ring source's accumulator as this voice's output sees it (after the source's own MSB pull
  for voices 2 and 3, before it for voice 1: reSIDfp computes the outputs in voice order).

### Waveforms and noise

- The oscillator follows reSIDfp's WaveformGenerator closely enough that OSC3 reads the same values
  at the same cycles, for every waveform. Combined waveforms: the AND of the selected waveforms goes
  through a pulldown table generated from reSIDfp, one per combined-waveform profile (reSIDfp's
  AVERAGE by default). On the 6581, a combination with sawtooth whose output has its top bit low
  pulls the accumulator's MSB low too.
- Noise: a 23-bit LFSR, kept in reSIDfp's bit order. It shifts in two phases, one and two cycles
  after accumulator bit 19 rises. Combined with other waveforms, the output pulls the register's
  output bits down every cycle (write-back), which can lock it at 0; TEST does not clear it but lets
  it fade to all ones, after a delay that depends on the model.
- Fade delays for the register's fade whilst TEST is set (6581R3, 8580R5): `SID_NOISE_RESET_6581`
  50000u, `SID_NOISE_FADE_6581` 15000u, `SID_NOISE_RESET_8580` 986000u, `SID_NOISE_FADE_8580`
  314300u.
- `SID_NOISE_WB`: the register bits an output pulls down. On the device in `.data` (RAM), not with
  the other constant tables in flash: the audio path reads it every cycle whilst noise is combined,
  which makes the SID's most expensive block.
- With noise not selected, or the register locked up at 0, `sid_osc_advance` only counts bit-19
  rises. `sid_noise_settle_deferred` applies them: every counted rise is a shift, except one in the
  last two cycles, which is still in the pipeline. Exact, because nothing writes back into the
  register meanwhile.
- The 8580's triangle/saw latch for OSC3: every cycle with triangle or saw selected it takes that
  cycle's value, and it holds otherwise.
- 6581, sawtooth combined with another waveform: cycles from an accumulator, pulling its MSB low
  whenever the output's top bit is low in a cycle where the MSB is high. Entering the upper half
  from below, the output's top bit is always low, so the MSB never survives its rise and only the
  accumulator's low 23 bits move on.
- Noise combined with other waveforms, TEST clear: runs cycles at once, a window in which nothing
  changes but the accumulator (and, locked up, the shift pipeline). Noise combined with other
  waveforms, TEST set: the accumulator stands still and the pulse is high, so the output feeds back
  into the noise until it settles at a fixed point, and from there only the register's fade changes
  anything.
- `sid_osc_advance` advances cycles (at most 256, and freq * cycles < 2^24). `src_acc` and
  `src_freq` are the ring modulation source's accumulator at the start and its frequency; only noise
  combined with other waveforms uses them, cycle by cycle: wrong for up to the rest of the step if,
  within it, the source had TEST set, was hard-synced, or for voice 1, had its MSB pulled low. A
  6581 MSB pulled low cycle by cycle also clears `msb_rose`, so a hard sync from a rise earlier in
  the same step is dropped.
- Hard sync: restart o as if it had been reset at the moment src's MSB rose. Known simplifications,
  deliberate (inaudible): o's own noise clocks and `msb_rose` from the discarded part of the step
  are not recomputed, and reSID's special case of a sync source that is itself being synced is not
  modelled.

### Envelope

- The rate counter is a 15-bit LFSR that starts at 0x7fff and shifts once a cycle until it equals
  the rate's table value; the next cycle reloads it. Its period is 32767, so the LFSR is kept as a
  position, the number of shifts since 0x7fff, and each table value as its position (period - 1). A
  rate lowered below the position has to wait for the LFSR to come round (the ADSR delay bug).
- After the reload come pipelines of one to four cycles: the exponential divider, then the counter
  step (two cycles after the reload in attack or at divider period 1, three otherwise). Gate changes
  go through a two- or three-cycle state pipeline whose first cycle briefly selects the decay rate.
  ENV3 is the counter latched at the start of the cycle.
- `sid_env_advance` is cheap at rest: between matches (`idle`), in a steady state where nothing
  visible changes (`dormant`: frozen at 0, or holding sustain) and in a run of ordinary steps
  (`linear`). Waking from dormant costs a division, at most once per write.
- Gate reset (not the chip's): each gate edge, rising or falling, also restarts the rate LFSR from
  0x7fff, so the attack's or the release's first step comes one rate period and 3 cycles after the
  edge (12 cycles at attack 0) instead of after the ADSR delay. Below a sustain level of 0x5d the
  release's first step still waits for the exponential divider. Off by default (reSIDfp's
  behaviour).

### Filter

- On silence the state decays into subnormals, which may be slow or trap on the pi32v2 FPU. Flush
  explicitly rather than relying on an FPU flush-to-zero mode.
- The 6581 filter's non-linearity, a phenomenological fit to reSIDfp's 6581, whose integrators are
  MOSFET resistors (VCRs) and op-amps working around an operating point: in the threshold region (FC
  up to about 600) the cutoff rises with the signal's swing, nearly doubling at full scale; the
  filter's DC load lowers the cutoff everywhere and widens it, to half the cutoff and twice the
  damping with three loud voices, whilst the band-pass keeps its peak level.
- The step's error is the load-damping model, not an approximation of it: the step underestimates
  a1, more the further the load pulls the cutoff down, which raises the damping the filter runs at
  above the table's k as reSIDfp's damping grows under the load, and keeps it stable. The clamp t >=
  0.1 holds a1 at 0.1 a10. `SID_NL_M_MIN` bounds how far the load goes, as reSIDfp's saturating
  op-amps bound its output.
- The 6581's tick sets bpn: the band-pass times the damping the shifted coefficients have (over the
  table's damping: the mix divides by k), which keeps the band-pass peak where reSIDfp's stays as
  the load widens the band.
- The clamps as fmax and fmin, which the pi32v2's FPU has as instructions: the same values as
  comparisons but for a tie of +0 and -0, which returns either. In the emulator gate they make the
  worst blocks 5.7 instructions a sample cheaper with one chip, 12.2 with two, and the default
  render 1.0 dearer; a fabs for the swing made it 17 dearer.
- Filter tables delta-coded in blocks of 32. `sid_cutoff_seq` reader keeps its place and the next FC
  value costs one step. A code's cutoff in Hz: float bits, the code's 16 bits above an 11-bit
  mantissa tail, the exponent rebased by `SID_CUTOFF_CODE_BIAS`.

### DAC

- Voice DAC model: a port of reSIDfp's Dac to float. The R-2R ladder's 2R/R ratio, the "kink": the
  6581's is non-linear (`SID_DAC_KINK_6581` 2.20f), the 8580's not (`SID_DAC_KINK_8580` 2.00f).
  MOSFET leakage: an off bit still adds this fraction of its weight (`SID_DAC_LEAKAGE_6581` 0.0075f,
  `SID_DAC_LEAKAGE_8580` 0.0035f).
- The waveform DAC input reSIDfp takes as the voice's zero: `ZERO_6581` 0x380u, `ZERO_8580` 0x800u.
  The 6581's voice DC that follows the envelope DAC (0.2143 V per unit), over its voice voltage
  range (1.5 V): `VOICE_DC_6581` (0.2143f / 1.5f). The 8580's is constant, and the output's DC
  blocker removes it.
- Bit mismatch pattern: at mismatch m, bit b's weight is scaled by 1 + m *
  `SID_DAC_MISMATCH_WAVE[b]` (the waveform DAC) or `SID_DAC_MISMATCH_ENV[b]` (the envelope DAC),
  each between -1 and 1. One fixed pattern, as one chip's resistors would have: alternating signs,
  so codes on either side of a carry land too high and too low; on the envelope DAC the low bits err
  the most, so a quiet voice's level steps unevenly as its envelope moves whilst a loud one's barely
  shifts. At 0 the ladders are reSIDfp's exactly.
- `sid_dac_build` is about 13k float operations (94k instructions on the pi32v2). Split into
  `SID_DAC_BUILD_STEPS` calls of about equal cost.

### Voice shadow

- The voice shadow: a copy of a chip's three voices that the main loop clocks with a tune's 6502, so
  that the tune's reads of the SID are real. The 6502 runs up to two frames ahead of the audio chip
  (the look-ahead), which therefore cannot answer them; the shadow sees the same writes at the same
  cycles and answers at the read's cycle. The shadow has no filter and no output stage.
- The voices run `sid.c`'s own code, in steps of at most `SID_SHADOW_STEP` 128u cycles, so with the
  same writes at the same cycles they reach the chip's state exactly, however each side splits its
  cycles, except with hard sync: a synced voice's own noise clocks and MSB rise earlier in a step
  are not recomputed, so with sync on the shadow and the chip can differ in what the synced voice
  did before the restart.
- reSIDfp's bus value lifetimes, in chip cycles: `SID_SHADOW_TTL_6581` 0x1d00u,
  `SID_SHADOW_TTL_8580` 0xa2000u. Each write and each read of $19-$1C leaves its value with a fresh
  time to live; a read of any other register halves what is left of it; once it runs out, the bus
  reads 0. A time to live halved to 0 (from 1) never runs out until the next write or read of
  $19-$1C.
- Whilst a voice has SYNC set it steps at most `SID_SHADOW_SYNC_STEP` 16u, `sid_clock`'s step, never
  coarser than the chip's own render at any PAL rate up to 61.5 kHz: hard sync's stepping difference
  is then no larger than the chip's own against reSIDfp.
- Main context only, from flash on the device; it calls the chip's own out-of-line voice helpers in
  SRAM (Flash and build flags). The struct is 704 bytes on the device.
  The cost, measured on fm1-emu: about 45,000 instructions a PAL frame for a GoatTracker tune (under
  1% of the core), and up to about 26 an idle cycle whilst every voice runs a combined waveform
  with noise cycle by cycle.

### Voice template

- OSC3 as reSIDfp latches it. On the 6581 that is the waveform output of the last cycle. On the 8580
  the triangle and sawtooth reach it a cycle late: it combines the previous cycle's triangle/saw
  with the pulse and noise of the last one (whose pulse comparison is itself a cycle late on both
  models).
- A read right after a write to voice 2 or 3, before any cycle, returns the value latched before the
  write. A read a cycle or two later is wrong after: a frequency or pulse width write; a control
  write; or a hard sync of voice 3 or voice 2 (with ring modulation).
- With no waveform selected OSC3 reads 0. reSIDfp instead holds the last output on its floating DAC
  input and fades it; SIDOU keeps 0 because programmes rarely read OSC3 with the waveform off, and
  holding the value would cost state on the audio path.

### Math

- SIDOU needs host and pi32v2 float results to be bit-identical; build without `-ffast-math`.
- `sidou_tanf`: tan for 0 <= x < ~1.4 without libm. Taylor series of sin and cos; error < 1e-6
  relative. Pure float ops, so host and target agree.
- `sidou_tanf_fast`: tan for 0 <= x <= 0.45 pi (the filter tables' range) without a series: its Pade
  approximant of order [7/6], within 4e-9 relative there in exact arithmetic (float rounding
  dominates). One divide, for where `sidou_tanf`'s
  twelve are too dear (the age/heat blend after each filter write).
- `sidou_atanf`: atan for g >= 0, within 3e-9 relative in exact arithmetic: reduced to [0, 2 - sqrt
  3], then the Pade approximant of order [5/4]. Three divides at most.
- `sidou_soft_clip`: cubic soft clip: identity near 0, flat at ±1 beyond ±1.5.

### Tests: Tolerances against reSIDfp

- Tolerances are tightened over time and never loosened to make a failure pass without the reason
  written down; a ceiling set from a measurement is the measured value rounded up to 0.01 dB (the
  measurement is deterministic; the margin covers last-digit libm differences in reSIDfp between
  platforms).
- `MAX_PITCH_CENTS` (0.1): with both engines powering up alike, SIDOU is 0.0002 cents from theory
  and from reSIDfp; reSIDfp is under 0.0001 cents from theory.
- `MAX_ENVELOPE_DB_8580` (0.2 dB) is coupled to `ENVELOPE_FLOOR_DB`: the 8580's worst window sat at
  the floor, where the release-slope difference grows largest, so a new floor means re-checking it.
  Measured 0.030 with reSIDfp's DACs (0.40 without them).
  `MAX_ENVELOPE_DB_6581` (0.5 dB): measured 0.31 with reSIDfp's DACs and the envelope-following
  voice DC (2.07 without the 6581's kinked envelope DAC).
- `ENVELOPE_FLOOR_DB` (-20 dB): the 8580's release fell about 5.5% steeper than reSIDfp's (55.9
  against 53.0 dB/s) with both envelope counters releasing alike, so the difference was in the
  output path: the envelope DAC's leakage, which keeps an off bit conducting (0.35% of its weight on
  the 8580). With it, 53.2 against 52.8 dB/s and 0.14 dB apart at -30 dB. Below that both engines
  near the leakage floor and drift apart (1.5 dB at -40 dB), so the floor stays at -20 dB.
- `MAX_LEVEL_DB` (0.2 dB): one unfiltered voice's RMS against reSIDfp's (saw, triangle and 50%
  pulse at A4, 0x1d45, and A2, 0x08d6) is within 0.12 dB on both models once the output is scaled to
  reSIDfp's level. The margin covers waveforms and pitches: reSIDfp's output stage rolls off the top
  harmonics a little (0.25 dB less for a bright wave at 0x4000) and its 6581 mixer compresses louder
  mixes (three voices: 0.5-2 dB), so only one voice is compared.
- `SAW_A4_HZ` is A4 from the register value 0x1d45, not 440 Hz; `ENVELOPE_WINDOW` (401 samples) is
  four of its periods (400.9 samples at 44.1 kHz), so a window's RMS does not ripple with the phase
  it starts at.
- `SKIP_WINDOWS` (1): the first 9.1 ms is the start-up transient (in window 0 the 6581s are 0.29 dB
  apart, the 8580s 0.25 dB). `SUSTAIN_FIRST`/`SUSTAIN_LAST` (17/43) are the sustain plateau, 154.6
  to 391.0 ms; the gate goes off at 400 ms. `PAST_THE_ATTACK_AND_DC_SETTLING` (samples
  17,640..52,920) starts at 0.4 s, past the attack and the DC blockers' settling.

### Tests: Register reads (register_reads.rs)

- ENV3 ($1C) and OSC3 ($1B) must read back reSIDfp's values at the same chip cycles on both models.
  Each case runs a script of writes on both engines and reads once a PAL frame, or every 100 (ENV3)
  or 7 (OSC3) cycles where the timing inside a frame matters; a read at the start of frame N comes
  after frame N's writes. Cases that stay off by decision are `#[ignore]`d with the reason, so
  `cargo test -- --ignored` shows where they stand.
- `RESID_RATE_PERIODS` only size the scripts long enough for the slowest phase.
  `RATE_PERIODS_FROM_FF_DOWN_TO_0` is 756: the exponential divider takes 162 x 1 + 39 x 2 + 28 x 4
  + 12 x 8 + 8 x 16 + 6 x 30 rate periods from 0xff to 0.
- The ENV3 scripts write only the gate bit to voice 3's control register: ENV3 does not depend on
  the waveform. Frame 0 of every script is the power-on release from 0xaa to 0.
- OSC3 within a frame is read every 7 cycles: 7 is prime to every frequency's step pattern, so reads
  land on every phase of the one- and two-cycle OSC3 delays.
- The noise scripts run voice 3 at `NOISE_SCRIPT_FREQ` (0x7531), which clocks the LFSR every 35 or
  36 cycles: accumulator bit 19 rises at cycles 6, 41, 76, ... from power-on, and 18 cycles after a
  TEST release.
- OSC3 with no waveform selected: SIDOU reads 0; reSIDfp holds the last waveform output on its
  floating DAC input and fades it bit by bit only after 54,000 (6581) or 800,000 (8580) cycles.
  Programmes rarely read OSC3 with the waveform off, so SIDOU keeps 0
  (`osc3_with_no_waveform_reads_0_where_residfp_holds_the_last_value` pins both).
- OSC3 after hard sync stays off by one or two reads a sync: `read_osc3` rebuilds the previous cycle
  from the current state, which the restarted accumulator has lost. On the 6581 reSIDfp still reads
  the last value before the sync for one cycle where SIDOU already reads 0; on the 8580 two reads
  differ, as its triangle/saw reach OSC3 a cycle late. Read-only and inaudible; pinned by the
  ignored `hard_sync_while_deferring_reads_osc3_exactly`.
- OSC3 after a pulse width write stays off too: on the chip the write lands on OSC3 a cycle late,
  while `read_osc3` recomputes the comparison from the current width and ignores `pulse_held`.
  Read-only and inaudible; pinned by the ignored `pulse_width_write_reads_osc3_exactly`.

### Tests: Filter (filter.rs, profiles.rs, sidou-compare)

- The filter is compared with reSIDfp's at the small-signal level the tables were fitted at
  (sidou-tablegen fit-filter), where SIDOU's linear filter should match: the transfer functions
  (noise through the filter against the same noise unfiltered, measured alike on both engines,
  LP/BP/HP around the cutoff) and each mode's passband gain; and the sweeps as RMS envelopes, at the
  small-signal level and at full scale, there with ceilings at the measured values.
  `below_and_not_nan` makes a NaN measurement fail.
- `TOP_HZ` (7 kHz): transfer functions are compared from half to twice reSIDfp's cutoff and below 7
  kHz. Higher up SIDOU's trapezoidal filter, exact at its cutoff, departs from the analogue response
  it is fitted to (frequency warping: 1.6 dB at 8 kHz for a 3.5 kHz low-pass). Each transfer
  function is relative to its own engine's unfiltered output, so the levels are matched.
  `TransferErrors` covers FC values whose reSIDfp cutoff is up to about 3.5 kHz, at resonance 0, 8
  and 15.
- `filter_limits` holds the filter's tolerances; profiles.rs holds each chip profile to them where
  it meets them. `MAX_TRANSFER_DB_*` (largest error around the cutoff, LP, BP, HP), measured: 8580
  0.97, 0.49, 0.22 (the low-pass's at 7 kHz, warping); 6581 3.31, 3.12, 2.88, the largest at FC 64
  and resonance 15, in the threshold region (FC up to about 600) where reSIDfp's 6581 damping drifts
  with FC and one value per resonance cannot follow it. Elsewhere about 2 dB: reSIDfp's 6581 filter
  is no state-variable filter, and away from the cutoff its band-pass and high-pass level off.
- `PASSBAND_GAIN_DB_*` (SIDOU minus reSIDfp, LP from f0/8 to f0/3, BP within 1.2x of f0, HP from 3
  f0 to 9 f0 where 3 f0 is below `TOP_HZ`), measured: 8580 -0.11 to 0.00, -0.17 to -0.05, -0.05 to
  0.03; 6581, with reSIDfp's mix of the filter's outputs (each mode's gain, the integrators'
  leakage), -1.74 to 1.78, -2.01 to 2.06, -0.40 to 0.52 (6.5 dB louder before that mix); what is
  left follows the threshold region's damping drift.
- `filter_sweeps::sweep`: one voice of noise (frequency 0x4000) at resonance 8, the cutoff's high
  byte rising by 4 every frame for `FRAMES` (64 frames, 1.28 s), compared as RMS envelopes in
  `WINDOW` (882 samples, 20 ms; noise has no period to align to), each normalised to its loudest
  compared window. The first three windows are not compared: window 0 holds the click of the 0 -> 15
  volume step and is the loudest of all, so normalising to the loudest compared window keeps the
  baseline on the filtered noise.
- `SMALL` (sustain 4) is the small-signal level the tables were fitted at (envelope 0x44, about a
  quarter of full scale); `FULL` (15) is full scale, where the 6581's filter is level-dependent. The
  reference tests assert both; sidou-compare writes both as WAV files.
- `SWEEP_SMALL_*`, largest window LP/BP/HP: 8580 1.62, 2.02, 1.70; 6581 4.84, 2.46, 1.01, RMS 1.07,
  0.68, 0.43. The 8580's 1.0 dB target is missed while the near-cutoff transfer functions are within
  1 dB: the low-pass's largest window is a normalisation artefact at low FC, the band-pass's
  frequency warping near Nyquist, and the high-pass lacks reSIDfp's 15.9 kHz output low-pass (adding
  it helps the 8580's LP and HP but worsens its BP and the 6581, so it is not the fix).
- The 6581's sweep band-pass is furthest off at the top of the sweep, where its cutoff passes 20
  kHz: reSIDfp's band-pass levels off while SIDOU's falls away. Its low-pass's largest window is the
  fourth, where reSIDfp's output still carries the volume write's DC step through its 1.6 Hz
  high-pass (SIDOU's DC blocker is at 16 Hz).
- `SWEEP_FULL_*`, ceilings at the measured values (SIDOU's filter is linear and fitted at the
  small-signal level): the 6581's met their targets (LP and BP 2.0, HP 2.1) at 1.88, 1.89, 1.49, RMS
  0.52, 0.58, 0.84.
- `LOUD_6581` (`loud_filter_sweeps_mos6581`, `loud_writes`): three voices at full sustain into the
  filter, three noise voices or a C major chord (saw, 50% pulse, triangle), where reSIDfp's 6581
  filter is furthest from linear (its cutoff halves and its damping doubles under the voices' DC
  load). Target 3 dB; measured noise 2.44, 1.91, 2.81, chord 2.33, 4.37, 2.84. The chord's
  band-pass misses: reSIDfp's saturating op-amps keep it louder, which the bound on the load,
  `SID_NL_M_MIN`, stands in for at the headroom the 6581 must keep.

### Tests: Real chips (filter-metrics)

`band_energy.rs`, `alignment.rs` and `harmonics.rs` are tested in `tests/unit/filter_metrics.rs`.
Results are in [the feasibility plan](https://github.com/dsablic/sidou/blob/v1.9.0/docs/plans/2026-11-03-filter-model-feasibility.md), "Measured".

- **Why bands, not the envelope.** The sweeps' broadband RMS sees only the level contour. Real
  chips differ in spectral shape (cutoff, resonance, distortion), so `band_energy` compares 26
  1/3-octave bands, 49.6 Hz to 15.9 kHz, centred on 1 kHz.
  - Windows are 8192 samples (186 ms) with a 4096-sample hop. That is long enough that the lowest
    band has its own FFT bin, and short enough to follow the notes.
  - Each window of the test is shifted to the reference's total level. Shape (the mean absolute
    band difference) is therefore separate from level, and level is reported as the RMS of those
    shifts around their mean. The mean is the least-squares gain in dB.
  - Bands more than 60 dB below the window's total are clamped to that floor, so the recordings'
    hiss and MP3 holes do not count.
  - Windows more than 40 dB below the reference's loudest are skipped.
- **Output stage.** The C64's output stage and the recording chain are unknown, so the test gets
  a one-pole high-pass (0 to 160 Hz) and a one-pole low-pass (6 kHz to none). The fit runs on a
  grid, in the band domain. It stops at 6 kHz so that it cannot absorb a filter's brightness
  wholesale. Chip pairs get the same fit, so the chip spread and the emulator's distance are
  measured alike.
- **Alignment by spectrogram.** Envelope and onset cross-correlation locked onto the wrong bar of
  repetitive music, and that moved a tune by up to 3 dB. `alignment` instead correlates the log
  band energies: 2048-sample frames with a 256-sample hop, clamped to 70 dB below the loudest. It
  then refines by waveform correlation within one hop and keeps the polarity (the 6581's filter
  inverts).
- **Harmonic probe.** A triangle has no even harmonics, so H2 and H4 show distortion alone, and
  the DAC's kink sets the floor. Each tone is measured routed through the filter and also past it
  ("direct"): the probe then tells the filter's distortion from the mixer's. The tone is placed
  from reSIDfp's measured f0: f0/5 for the LP (H5 at the cutoff) and f0 for the BP. The probe
  steps the level from one voice at sustain 4, 8 and 15 up to three voices in unison.
- **`$D418` at cycle 0.** The harness writes `$0F` before the tune starts, as the recordings'
  player did: a tune that never sets the volume (Parallax) is otherwise silent on SIDOU.

### Tests: Chip profiles (profiles.rs)

- Each profile at zero character is compared with reSIDfp at its settings: the filter as filter.rs
  measures the default (reSIDfp's curve and range set to the profile's), and the combined waveforms,
  OSC3 read once a frame and every 7 cycles, equal read for read. Some combinations are silent on
  some chips (a weak pulldown), so a profile only has to be heard somewhere; `told_apart` proves the
  comparison distinguishes the strengths.
- "worn 6581" goes beyond reSIDfp (a DAC it cannot build, more non-linearity): its filter and
  combined waveforms are compared, its DACs are SIDOU's (sid_character.rs). Its filter is reSIDfp's
  curve 0.35 at range 0.4, which SIDOU's model, fitted at the default range, follows less closely
  (4.2, 4.0, 3.7 dB at non-linearity 1); its non-linearity of 1.5 departs from reSIDfp by design.
- `limits`: `filter_limits`, except where a profile away from reSIDfp's default curve misses them;
  then the measured value, only ever tightened. The 6581's output mix and non-linearity were fitted
  at the default setting, so the passband gain spreads further from it: R2 (curve 0.58)
  2.62/2.38/2.81 dB, gain -1.52..1.80, -2.24..1.18, -0.29..0.49; R3 (0.42) 3.324/3.130/2.888,
  -1.64..2.26, -2.60..2.18, -0.39..0.54 (its shape errors equal the R4AR's within 0.01 dB, from the
  threshold region the two share); worn 5.92/5.68/5.16, -1.67..2.00, -1.66..2.21, -0.42..0.10.
- `the_age_rows_against_residfp_recorded`: age/heat's two rows (the 6581's curve 0.25 at range 0.3,
  the 8580's curve 0.75) are recorded, not held to a bound: they are artistic targets, and age 127
  doubles the 6581's non-linearity besides. Decision record 0006 has the numbers.

### Tests: Cutoff table (cutoff_codes.rs)

- Every measured cutoff survives the flash encoding and the C decoder within `MAX_RELATIVE_ERROR`
  (2.5e-4).
- All 14,336 codes go through `sid_cutoff_hz` and the sequential reader (in order, then with gaps,
  repeats and steps back). The codes are the fit's (the drift test re-measures them), so this holds
  the C decoder to the table without the half-minute fit.

### Tests: Chip (sid.rs)

- Voice 3 off is compared against the same chip with voice 3 silent, not against zero: silent voices
  are not exactly 0, the DACs leak, as reSIDfp's do.
- `write_voice_3_control_unlatched` forgets the OSC3 latched before the write: the OSC3 tests poke
  the accumulators directly instead of running cycles.
- Power-on: release rate 0 from 0xaa reaches 0 well under 10,000 cycles (reSIDfp: about 7 ms).
  reSIDfp latches ENV3 at the start of each cycle; nothing is latched before the first, and the
  first power-on release step lands in the third cycle. From power-on the 8580's triangle/saw latch
  holds 0x555 (reSIDfp's initial value).
- A read of a readable register drives the bus too, as in reSIDfp.
- `three_resonant_voices_leave_the_6581_headroom_and_clip_the_8580_like_residfp`: three voices in
  phase at maximum resonance, every mode and unfiltered, swept over the cutoff, pulse and saw at two
  pitches, at reSIDfp's level (`LEVEL_6581`/`LEVEL_8580`). The volume scales the output after the
  filter, so volume 7's peak times 15/7 is volume 15's before the int16 clamp. The 6581 keeps 0.53
  dB of headroom (bound -0.2 dB); the 8580 clips by design, about 1.07 dB over full scale, where
  reSIDfp's own output saturates too (checked in the same test): bound 1.2 dB.
- The gate-reset tests use SAW LEAD's voice 3 (attack 0, decay 9, sustain 10, release 6; decay 9's
  period 977 cycles, release 6's 267). ENV3 shows a step a cycle after the counter takes it
  (`ENV3_ONE_CYCLE_LATE`), so with the gate reset ENV3 rises within 9 + 3 + 1 cycles of a gate
  (`RISE_MAX`) and falls within 267 + 3 + 1 of a note-off (`FALL_MAX`) at every phase. Without it,
  as reSIDfp has the ADSR delay, 8 of release 6's 267 phases start at once; on release the 267 that
  find the LFSR at or before release 6's position start at once and the 710 past it wait.
- `sid_render_tap` renders exactly `sid_render`'s samples on both models and runs the tap after
  every `every` samples and after the last short chunk, with the voices as those samples left them.
- `sid_set_filter_nonlinearity` scales the 6581's non-linearity: 1 is `sid_init`'s default
  (reSIDfp's), 0 a linear filter. A profile can blend it while the chip plays, so each call writes
  one float at a time; the 8580 stays linear. It is clamped to 0..2: below -0.5 the filter runs to
  inf and NaN at low cutoffs (and NaN to int16 is undefined), and from about 3 the band-pass
  saturates at FC 0.
- As in reSIDfp, the 6581's low-pass and high-pass come out inverted against the unfiltered voices
  and its band-pass does not (the summer and the integrators are inverting op-amps); a mixed mode
  such as LP+BP depends on it. The 8580 keeps all three in phase.
- The 6581's band-pass mix is over the damping (`sid_svf_tick_6581`'s bpn), so a $15/$16 write after
  new tables (`sid_set_filter_curve`) takes the new damping and the mix with it. Its lowest cutoff
  follows the cutoff table at FC 0 as a curve or a blend moves it (darker settings reach lower, as
  reSIDfp's do); an amount above 1 does not raise it, and at the default curve and amounts up to 1
  it is the fitted floor bit for bit.

### Tests: Envelope (sid_env.rs)

- reSIDfp: "counter is not changed on reset". Reset sets the rate LFSR to reload on the next cycle,
  so the first release step comes 3 cycles in (LFSR reload, exponential pipeline, envelope
  pipeline), then one every 9 cycles. Reset enables the counter whatever its value, so a counter at
  0 steps down to 0xff and releases from there.
- From period 2 on the exponential pipeline takes two cycles instead of one, so the first step at
  period 2 comes a cycle later still.
- The ADSR delay bug: attack 15's period is 31,251; 1,000 cycles in, the period drops to 9, but the
  LFSR is already past that position and runs through all 32,767 states before it matches again.
- `rate_period` is a rate's LFSR position plus one (`RELEASE_6_PERIOD`, 267). `ATTACK_0_FROM_RELOAD`
  (9 + 3): attack 0's first step from a rate counter reloaded at the gate, one period then the LFSR
  reload and the envelope pipeline. `RELEASE_FROM_RELOAD` (3): a release's first step after one
  release period from a counter reloaded at the falling edge, the divider at period 1.
- Authentic, the default, is the ADSR delay bug as reSIDfp has it: attack 0 matches at LFSR position
  8, which the attack rate takes two cycles after the gate, so a gate that finds the LFSR too far on
  (259 of release 6's 267 phases) waits for it to come round, about 32,767 cycles. With the gate
  reset the rate counter restarts at the gate and every phase starts at once.
- `RELEASE_FASTER_THAN_DECAY` (SAW LEAD, SYNC LEAD, PWM BASS at velocity 127; their sustain keeps
  the divider at period 1): without the gate reset the release rate matches only once the LFSR
  reaches its position, so an edge that finds it past (held at the decay rate it runs up to the
  decay's position) waits; one release period of phases starts at once.
- Below 0x5d the divider counts rate periods before a step (2, 4 or 8). The gate reset restarts only
  the LFSR; the divider's count carries on, so the first step comes at its next firing, then the
  reload and the exponential (2) and envelope (1) pipelines. A counter frozen at 0 by sustain 0
  stays frozen on release, with or without the reset.
- `RefEnv` is an independent per-cycle port of reSIDfp's EnvelopeGenerator (libresidfp at c1791383)
  with the real 15-bit rate LFSR, plus SIDOU's gate reset (`sid_set_gate_reset`: the LFSR back to
  0x7fff on each gate edge, rising and falling), which is not reSIDfp's. `ADSRTABLE` is reSIDfp's
  rate table; `lfsr_positions` counts the shifts from 0x7fff to each LFSR value, the positions
  `sid_env` counts in.
- `assert_settled_copy_matches_reference` compares a settled copy so the envelope may stay at rest
  across steps; the counter and ENV3 must be current even at rest, because the audio path and $1C
  read them directly.
- `jump_ahead_matches_per_cycle_reference`: `sid_env_advance` jumps over quiet stretches; reSIDfp
  clocks every cycle. Random writes, some within a few cycles of each other so they land in the
  pipelines, and resets half the time right after a gate change, must leave both in the same state,
  with the gate reset too. `FallingEdges` counts what the reset's falling edges meet (a pipeline in
  flight, a divider past period 1, a counter frozen at 0); the test requires enough of each.
- Steady states rest across calls; waking them must land where the per-cycle clock does, at every
  divider period a held sustain can have (1, 2, 4, 8) and when frozen. Rests longer than `idle` can
  count (2^32 cycles) equal the state after T mod (rate period x divider period).

### Tests: Filter (sid_filter.rs)

- `PI` is `SIDOU_PI`, a float literal in C that bindgen exposes as f64; both round to the same f32
  (a const assertion).
- The 6581 tick without non-linearity is the linear filter, up to the rounding of its Newton step
  and of the band-pass it rebuilds.
- In the threshold region the 6581's cutoff rises with the swing and a DC load lowers it, as
  reSIDfp's; neither moves the 8580's. The cutoff follows the kinked cutoff DAC (reSIDfp's), not FC:
  ordered by the DAC's output it never falls, and where a high bit turns on it drops with the DAC.
- The coefficients come from one Newton step for 1 / (1 + g (g + k)), and the step's error is the
  model: under load the step underestimates a1, which raises the damping the filter runs at above
  the table's k, as reSIDfp's damping grows under load. An exact divide would keep k and change the
  sound (`the_6581_newton_step_is_the_load_damping`). Any 0 < a1 <= 1 / (1 + g (g + k)) is stable.
- The curve settings of the chip profiles (`FILTER_CURVES`, gen/filter.h): five on the 6581
  (reSIDfp's default, R2, R3, worn, age/heat's) and two on the 8580 (the default, age/heat's); a
  curve out of range is the default, row 0. The tables are rebuilt outside the audio path and apply
  at the next filter register write, as `sid_init`'s do.
- `sid_set_filter_blend`: the first setting's tables are `sid_set_filter_curve`'s g bit for bit, the
  second's their angles (whose tangents are another chip's g); at each filter write the cutoff's
  angle and the damping are (1 - t) of the first's plus t of the second's, so the blend is of the
  cutoff in Hz (within 1e-5 over every profile's curve and hot row). t is clamped, a curve the model
  lacks changes nothing, and `sid_set_filter_toward` builds the second tables alone.

### Tests: DACs (sid_dac.rs)

- `ZERO_6581`, `ZERO_8580` and `VOICE_DC_6581` are reSIDfp's constants. The envelope DAC is
  reSIDfp's envDAC as floats; the waveform DAC is reSIDfp's oscDAC minus its value at the zero, at
  twice its scale, with the 6581's voice DC added.
- An off bit still conducts: at envelope 0 a voice is quieter, not silent. Every chip of a model
  shares one default table. The 8580's terminated ladder at 2R/R = 2 has equal steps; the kink moves
  the 6581's midscale step.
- `the_default_tables_keep_their_pinned_crcs`: CRC-32 (zlib's) of the floats' IEEE-754 bit patterns,
  little-endian, `wave` then `env`, as the device holds `sid_dac`, so a device-side CRC over the
  struct gives the same value (docs/hardware-test.md). `sid_dac_build` runs in float on both, but
  the device's division need not round as the host's or fm1-emu's soft FPU do, so a change shows
  here first.
- `sid_dac_job` builds `sid_dac_build`'s table in `SID_DAC_BUILD_STEPS` steps for a main loop that
  must not stall (the character ramp): the same table bit for bit whatever was in it before, done
  only after the last step, and a step after the last does nothing.

### Tests: Oscillator and noise (sid_osc.rs, sid_noise.rs, sid_sync.rs, sid_osc_fuzz.rs)

- reSIDfp's triangle table is the top 12 bits folded, shifted up one, so bit 0 is always 0 (all 4 x
  4096 entries checked). Ring modulation is reSIDfp's index = acc ^ (~source & 0x800000); with
  sawtooth selected too it does not touch the index. "Accumulator is not changed on reset."
- Every combination, in every profile and on both models, goes through reSIDfp's pulldown table: the
  AND of the waveforms, then the table. A locked-up noise register relies on row[0] == 0: an output
  of 0 stays 0.
- The noise register is in reSIDfp's bit order (bit 22 is where the new bit enters);
  `residfp_shift` is one shift outside TEST: up one, new bit = bit 0 ^ bit 5. It shifts two cycles
  after bit 19 rises, whatever the step sizes.
- `sid_osc_pull_msb` relies on the 6581's sawtooth combinations having their top bit low in the
  cycle the accumulator enters its upper half (top 12 bits 0x800 to 0x80f), pulse high or low, in
  every profile.
- `assert_same_osc` applies deferred shifts (a locked-up register) before comparing; osc3 and pulse
  are kept only while running cycle by cycle (locked up, OSC3 is computed instead); `tri_saw` is the
  8580's OSC3 latch, which the 6581 does not use.
- The boot-built noise tables (`sid_noise_tables_init`, a constructor) are the generated ones:
  `SID_NOISE_JUMP` is sidou-tablegen's 2^k-shift matrices and `SID_NOISE_WB_BYTE[h]` the writeback
  of the output's bits 4..11; every byte is an output bit's writeback, so no two agree. 2^23 - 1
  shifts bring every nonzero register back; without noise selected the shifts are only counted, and
  settling applies them exactly.
- A noise-combined sync source runs cycle by cycle; its overshoot must still count to the end of the
  step, as `sid_osc_sync` expects.
- `bulk_steps_match_strictly_cycle_by_cycle_under_adversarial_fuzz`: `sid_osc_advance`'s bulk steps
  against strictly cycle by cycle, every field after every step: long TEST holds through fade
  events, long stretches without noise then whatever the next write selects, register refills, every
  waveform, random hard syncs and ring sources that leave their linear course. `FUZZ_OPS` and
  `FUZZ_SEEDS` scale it up.
- Control writes in the fuzz go as `sid_write` does them: latch the 8580's triangle/saw, then write.
  A refill pokes the state behind the core's back, so it first applies any deferred shifts, then
  recomputes what the core derives from the register, as a write would.
- `a_pulse_width_written_above_a_still_accumulator_ends_the_bulk_window_after_one_cycle` is directed
  because the fuzz missed it: with the accumulator standing still, a width written above it turns
  the pulse off after the first cycle, so the bulk window for pulse combined with noise must end
  there (`sid_osc_bulk_limit`'s `lim = 1`). Only registers whose noise survives the pulldown reach
  the window (0xff0, 0xf80, 0xfe0, 0x3f0).

### Tests: Stamped writes and the voice mute (sid_advance.rs)

- `sid_advance` clocks the voices into the next sample so a write lands at its cycle; `sid_set_mute`
  takes a voice out of the mix and leaves everything else alone. The placement is checked against
  `sid_clock` with the write at the same cycle, and the mute against the `SID_TEST_ZERO_VOICE`
  build, whose muted voices output 0.
- `render_then_advance_to` places a write as the audio interrupt does: whole samples up to the
  write's cycle, then `sid_advance` into the next sample. Sample n ends at cycle n * step >> 16
  because `sid_init`'s cycle fraction starts at 0 (`SID_INIT_CYCLE_FRAC_Q16`).
- `observable_voices` compares what the voices show of themselves (accumulator, registers, waveform
  output, envelope, OSC3 and ENV3 as a read returns them), leaving out bookkeeping that depends on
  how the cycles were stepped (idle counts, deferred noise shifts).
- `random_write` mostly keeps TEST off so the voices play a waveform with the gate in both states,
  and sets the volume to full so every voice is heard. Voice 1 at frequency 1 with no waveform
  counts the cycles the voices have run, which checks the Q16 arithmetic across a million advances.
- An advance of 0 is not even the end of a step: a write's pulse latch and OSC3's held value last
  until the next cycle.
- Mutes act on the output only: a muted chip's voices, hard sync and ring modulation included, stay
  those of the same chip unmuted, write by write, and so do its reads; the 6581's filter load
  (`dc_in`) follows the routing register, not the mute. Bits 3-7 of the mute are ignored.

### Tests: Voice shadow (sid_shadow.rs)

- The voice shadow (core/sid/sid_shadow.h) is a copy of a chip's voices that the main loop clocks
  with a tune's 6502, for real OSC3, ENV3 and bus reads. It is checked against reSIDfp (random
  writes and reads, every model and combined-waveform profile), against a rendering chip fed the
  GoatTracker examples' write streams as the PSID environment stamps them, and at the bus's
  lifetimes, the paddles, the filter registers and wrapping cycles.
- `every_read_is_residfps_but_the_listed_gaps`: the `Gap` cases are what SIDOU's OSC3 does not keep:
  `FloatingDac` (no waveform: reSIDfp holds its floating DAC's last output, SIDOU reads 0);
  `AfterWrite` (one or two cycles after a write to voice 3's frequency, pulse width or control or to
  voice 2's frequency, where the old values drove those cycles); `OnTheBus` (the bus holding an OSC3
  value that was not reSIDfp's). Each gap is counted and printed; any other difference fails.
- OSC3 is latched before the first write to voice 2 or 3 in a cycle, with voice 3's control as it
  was then; a read until the next cycle returns that value, so its gap is judged at the latch.
- The random streams must reach what they are for: every waveform and combination in OSC3's reads,
  and the envelope through most of its range in ENV3's (more than 200 distinct values in release, 80
  in debug). `random_accesses` sends a gap past the bus lifetime now and then.
- With hard sync, SIDOU's OSC3 parts from reSIDfp's on more cycles than right after a restart (a
  synced voice's own noise clocks and MSB rise earlier in a step are not recomputed). The shadow
  must add nothing: its OSC3 misses are no more than the audio chip's own on the same accesses.
- The bus starts empty, as after reSIDfp's reset. A read of a write-only register halves the
  lifetime left; a read of $19-$1C refreshes it; halved to 0 it never fades, as in reSIDfp.
- `settled_voices` compares the noise register settled: how many shifts are owed depends on how the
  cycles were stepped, what they come to does not.
- Two shadows live in the main loop's overlay; as the pi32v2 lays one out (ILP32) it is 704 bytes:
  the voices 564, the noise write-back table's copy 128, the rest 12.

## Effects

### Post-chip effect chain

- The post-chip colour chain runs in fixed order: crush → tape → wow and flutter → CRT → noise. Each
  block has its own state, reset and tick function so other chains can reuse and reorder them.
- CRT's amount is smoothed on every sample; the others on every other sample with the coefficient
  for two steps `1 - (1 - k)^2`, which halves the smoothing work and the coefficient updates while
  parameters move.
- Each parameter snaps onto its target on a 32-sample grid that restarts whenever the chain starts
  from rest, so block sizes never change the result.
- Exact bypass: when every target and smoothed value is 0 (and wow has glided back to no delay),
  `sid_fx_process` returns at once without touching samples or state. A block whose smoothed
  parameter is 0 is out of the signal path. A block entering the path starts from its rest state.
- Different RNG seeds for wow's drift vs noise's hiss (`seed * 0x9e3779b9u + 1u` vs `seed`).

### ADAA (Antiderivative anti-aliasing)

- First-order ADAA for the drives' waveshapers: output the mean of f over the segment from previous
  input to current, `(F(u) - F(p)) / (u - p)` (Parker, Zavalishin and Le Bivic, DAFx-16; Bilbao et
  al., IEEE SPL 2017). Every shaper is piecewise polynomial, so each piece's mean has a closed form.
- Two ways to use a clip. Residual `r(u) = clip(u) - u`, with u added back undelayed (tape): small
  signals stay flat to Nyquist, but far past the knee the half-sample lag means the output
  approaches `1 + (u - p) / 2`, which a high-gain drive at high frequencies turns into garbage.
  Whole clip (overdrive, fuzz): the output is the mean of a bounded function so it stays bounded at
  any gain, at the cost of ADAA's `(1 + z^-1) / 2` droop on small signals (-1.6 dB at 8 kHz, -7.7 dB
  at 16 kHz), which the drives' pre-filters and gain make moot.
- Soft clip: `c(u) = u - (4/27) u^3` for `|u| ≤ 1.5`, ±1 beyond. Hard clip: `h(u) = clamp(u, -1,
  1)`. Rectified hard clip: `|h(u)|` for the octave-up of a fuzz.

### Chorus

- Topology: string-machine ensemble (Dattorro, "Effect Design" part 2, with Plaits' ensemble
  topology as reference). One delay line read by three taps per side, modulated by slow (~0.6 Hz)
  and fast (~6 Hz) sines, the taps 120 degrees apart and the right side's offset by 60. The
  phase-shifted sines come from one sin/cos pair per LFO by rotation, so six taps cost two sine
  evaluations per LFO.
- Amount: depth, the excursion around centre delay. Param A: rate, 0.25× to 2× the base rates (log).
  Param B: ensemble, how much of the fast LFO is in (0 gives plain slow chorus).
- LFOs, depth and rate are evaluated every 16 samples, at the segment's end, and the tap delays move
  linearly between. The depth goes through one more one-pole per segment, so even a smoothed jump
  changes the taps' read speed (their pitch) a little per segment rather than all at once.
- The two LFOs start out of step: `fast_phase = 0x2aaaaaabu` (1/6 of a turn).

### CRT / TV speaker

- Tone: two cascaded one-pole low-passes into a one-pole high-pass, each at log-frequency (equal
  knob travel, equal musical interval). Each pole is matched: `a = 1 - e^-w` (low-pass) and `r =
  e^-w` (high-pass).
- The filtered signal is mixed in over the first portion of travel (a smoothstep), so the tone is
  the identity at zero although the filters are not. Pulling the coefficients to 1 instead does not
  work: the high-pass then integrates and holds an offset that steps out when the block leaves.
- Hum: 50 Hz with 2nd and 3rd harmonics, read from a one-period wavetable built at init. Harmonic
  formulas: `sin 2t = 2 s c`, `sin 3t = 3 s - 4 s^3`.
- Coefficients come from tables over tone on 32 log-spaced intervals, interpolated linearly. Reset:
  filters start settled on current input x, so nothing jumps.

### Crush / bit-crush

- Sample-and-hold decimation plus coarser quantiser, each continuous in its own amount. Both at 1
  leave 4 bits at 4,410 Hz; both at 0 is the identity on int16 input.
- No anti-alias filter: the aliasing is the sound.
- Step inverse from exact power of two of integer part and second fit for `2^-f`, so no division.
- Phase initialised to 1.0 so capture happens on the first sample.

### Delay lines

- Two buffer types: float, and int16 (half memory for long delays; samples are normalised floats at
  interface, stored truncated towards zero).
- Two reads: linear interpolation (cheap; gentle low-pass at fractional delays) and 4-point
  3rd-order Hermite (Catmull-Rom; flat to much higher frequency, for chorus and flanger sweeps).
- int16 stored with truncation towards zero, not rounding: in a feedback loop each pass shrinks
  small values, so a decaying loop reaches exact silence instead of settling into a limit cycle of a
  few LSB.

### Echo / delay

- Mono in, stereo out. Mono: one tap at T on both sides. Ping-pong: taps at T (left) and 2T (right)
  with feedback from 2T, so echoes alternate left, right, left at T apart from a single line.
- Feedback goes through one-pole damping low-pass, and what is written (input plus feedback) through
  soft clip, so loop saturates smoothly.
- Time glides instead of jumping: speed eases up to at most half a sample per sample and eases off
  approaching the target (tape-style pitch bend of at most an octave down or fifth up, which itself
  starts and ends smoothly). A fresh start takes the asked time at once.
- Log2 of max/min time ratio by halving (no libm), then `log2(r)` for r in [1, 2) by atanh series.

### Flanger

- Reimplemented from Dattorro, "Effect Design" part 2. Short delay swept by sine, read with Hermite
  interpolation (sweeps fast and far), mixed with input, with feedback through soft clip. Right side
  reads same line with LFO 90 degrees on.
- LFO, depth and rate evaluated every 16 samples, read delays move linearly between; depth gets one
  more one-pole per segment.
- Min delay clamped to at least 1.0 sample because Hermite needs one newer sample.

### Fuzz

- Pre low-pass (~7 kHz, which also tames SID's saw and pulse highs), up to +40 dB gain into hard
  clip, and octave-up blend from rectified clip; both shapers through closed-form ADAA of whole
  function. Then DC blocker. Reimplemented from Parker et al. (DAFx-16), Bilbao et al. (IEEE SPL
  2017) and Zolzer, DAFX.
- Amount: gain `1 + 99 a^2`. Makeup `max(REF, 1 / gain)`: unity whilst gain is low, then clipped
  output held at `REF = 0.18`, a clipped square this high has the RMS of a SID voice.
- Starved bias (up to 0.5 into clip), gated by envelope follower so it only acts whilst there is
  signal, as in a fuzz with sagging supply: silence stays silent, notes come out sputtery and
  asymmetric.

### Limiter

- The output's soft limiter runs once where effect slots convert output to int16. A level passes
  unchanged up to -2.5 dBFS either way; past the knee, slope 1 at knee (no corner), rising ever
  slower towards the ceiling (one inside the rails), which it never reaches.
- A soft knee is not idempotent, so nothing before it limits.
- No setting puts a sample on a rail. A signal that never passes the knee is the same bit for bit.
- Below knee a sample costs the two compares the clamp it replaces cost; past it, a call and a
  divide (out of line: one copy in SRAM). No libm; host and pi32v2 compute same bits.

### Noise floor

- Tape-like hiss. White noise from seeded xorshift32 (so host and target agree) through `1 - 0.6
  z^-1`, which tilts it towards highs (-8 dB at DC, +4 dB at Nyquist relative to white).
- RMS `SID_FX_NOISE_RMS` (0.0158, -36 dBFS) at amount 1, linear in the amount: uniform [-1, 1) has
  RMS 1/sqrt(3) and the tilt filter multiplies it by sqrt(1 + 0.36), which `SID_FX_NOISE_GAIN`
  divides out.

### Overdrive

- Mid-hump pre-filter (x + hump × high-pass at ~700 Hz), gain, tape's soft clip through ADAA of
  whole clip (residual form breaks down at this much gain), post tone low-pass and DC blocker.
- Amount: drive, after gain law of Plaits' Overdrive (Emilie Gillet, MIT): most of rise in top half,
  1 at zero rising to 25 (+28 dB) at 1. Hump grows with it (0 to +8 dB at 1.4 kHz).
- Makeup keeps reference level of 0.25 full scale at about same loudness: `makeup = REF / clip(REF ×
  drive)`.
- Bias into clip (up to 0.4) for even harmonics; its static output is removed and DC blocker takes
  what rectification leaves. Bias at most 0.4 is below knee: clip there is the cubic.

### Phaser

- Reimplemented from Zolzer, DAFX (phaser) and Zavalishin, The Art of VA Filter Design (first-order
  allpass). Per side: six first-order allpasses sharing one coefficient, swept by sine over
  log-frequency table, with feedback from chain's output to its input. Output is input plus chain,
  which puts notches where chain turns phase by odd multiples of 180 degrees. Right side's LFO runs
  90 degrees on.
- LFO and rate evaluated every 16 samples, coefficients move linearly between.

### Plate reverb

- Dattorro's plate (J. Dattorro, "Effect Design, Part 1: Reverberator and Other Filters", JAES
  45(9), 1997, figure 1 and table 2), reimplemented from paper: bandwidth low-pass, four input
  diffusers, then figure-8 tank of two halves, each a modulated allpass, delay, damping low-pass,
  decay gain, second allpass and second delay, crossing into other half. Seven taps per side.
- Every line is float in one ring of 32768 floats (128 KiB FX pool) with one write pointer. Float so
  reads and writes need no conversion.
- Paper's lengths at 29,761 Hz scaled to sample rate then by scale factor so they fill but not
  exceed ring (0.98 at 44.1 kHz). Margin calculation: a margin of 16 samples for rounding each line
  up to whole sample.
- Values written are flushed so tank never decays into denormals.
- Modulated allpasses swing by 16 samples (scaled) at 1 Hz, two halves in quadrature (sin vs cos),
  LFO evaluated every 16 samples and read offsets moving linearly between.
- No pre-delay: at 0.98 the tank fills the ring.

### Light reverb

- C port of reverb in pichenettes/eurorack (rings/dsp/fx/reverb.h at f4cfa76, MIT). Griesinger
  topology from Dattorro's paper: four allpass diffusers on input, then loop of two branches, each a
  modulated delay read, damping one-pole, two allpasses and delay; two branches feed each other and
  give left/right outputs. Every line lives in one 16-bit ring (32768 samples) with one write
  pointer that moves back a sample at a time.
- Changes from original: C instead of C++ templates; delay lengths and modulation offsets scaled
  from 48 kHz to sample rate (rounded), up to what ring holds (above ~70 kHz they stop growing);
  LFOs are this project's phase-accumulator cosine instead of stmlib's, still updated every 32
  samples; input is mono (FX slot: (L + R) / 2), so input gain doubled to match original's L + R;
  values clamped into int16 range before conversion via explicit comparison (original converts then
  clips; results same in range, nothing undefined out of it).
- Reverb time capped at 0.82 (RT60 about 8 s) where Clouds goes to 0.98 (minutes): SIDOU's reverb is
  a song's tail, not a freeze.
- Lines scaled to sample rate, but never past ring: above ~70 kHz lines keep their length in samples
  (shorter in time, smaller room).
- Compression: truncation as original's `static_cast<int32_t>`, not rounding.

### Tape saturation

- Pre-emphasis shelf lifts highs, biased soft clip saturates (bias makes it asymmetric, so even
  harmonics appear), exact inverse of shelf brings highs back down: high end hits clip harder, so it
  compresses first. Drive and makeup tied (`makeup = 1 / (drive × clip's slope at bias)`), so small
  signals keep unity gain (within 0.001 dB: reciprocal Newton-tracked). Clip's own DC (bias,
  rectification) removed by DC blocker on wet difference only.
- Clip is `u + a r(u)`, with `r(u) = c(u) - u`. So smooth (no corner) at every amount, identity at a
  = 0, full soft clip at a = 1. Only residual r goes through first-order ADAA; u passes undelayed,
  so small signals, where r is negligible, stay flat to Nyquist. Price: residual lags u by half
  sample: when high tone is driven far past knee the two no longer cancel cleanly, and such tones
  clip less hard than without ADAA.
- At amount a: drive `1 + 2a`, shelf boost `1 + 2a` above ~3 kHz, bias `0.15 a`. Bias at most 0.15
  is below knee: clip there is cubic.
- One reciprocal serves both gains. De-emphasis inverts the shelf.

### Tremolo and auto-pan

- Mono in, stereo out, from one sine LFO shaped from sine towards square by driving soft clip and
  renormalising its peak to 1.
- Tremolo: gain `1 - depth (1 - lfo) / 2` on both sides.
- Auto-pan: equal power, so a side panned fully peaks at `sqrt 2` times input (+3 dB): full-scale
  input can clip there. Kept for constant loudness and unchanged centre; slot's Mix or lower Amount
  leaves headroom.

### Utility functions

- Denormal flush: adding and removing 1e-18 rounds x to multiple of `ulp(1e-18) = 2^-83` when `|x|`
  below ~1e-18, so anything under ~5e-26 becomes exactly 0 and recursive filters never decay into
  denormals (slow, possibly flushed on target but not host). Audio-range values (`|x| > 1e-7`) pass
  unchanged.
- Newton tracking for `1/x`: one Newton step whilst x moved by under 1% since (each squares relative
  error, smoothed values move far less per sample), division on larger jump.
- sin(2 pi phase / 2^32): within 0.1% of full scale. Parabola refined with one more term.
- Smoothstep: `p^2 (3 - 2p)` for p in [0, 1]: crossfade curve with zero slope at both ends, so fade
  has no corner in envelope.
- `sid_fx_exp2(e)` for 0 ≤ e ≤ 30, continuous in e: exact at integers, within 0.3% between.
- Smoothing snap threshold chosen above the gap where one-pole step rounds to nothing near 1 (6e-5
  at 96 kHz), or it would stall short of target.

### Wow and flutter

- Delay line read at fixed centre delay plus modulated excursion. A delay changing at rate D' shifts
  pitch by ratio `1 - D'`, so excursion `A sin(wt)` deviates by at most `A w`; depths set from cents
  that way.
- Wow: ~0.5 Hz sine plus random drift (new random target in [-1, 1] every 0.25 s through two
  cascaded one-poles at ~0.5 Hz, so pitch moves smoothly). Flutter: ~8 Hz sine.
- Only excursion moves; centre delay (half line's worth of excursion) stays put whilst block active,
  so average pitch never shifts.
- Entering: block fills line with centre samples whilst passing input dry, then crossfades from dry
  to delayed signal over 10 ms (smoothstep of position whose speed itself ramps over 32 samples, so
  envelope has no corner, not even when direction reverses mid-fade). Leaving (both depths at 0):
  crossfades back to dry.
- Depths may jump: block slews its own copies, wow over 1 s per full range (deck settling: bounded
  pitch disturbance, about 12 cents at most) and flutter over 50 ms.
- Stale read prevention: after reset line holds old samples, read must never reach them. Fade starts
  once centre samples are in, from then depths start at 0 and grow by at most their slew per sample,
  so m samples later delay is at most centre + 0.0085 m at 44.1 kHz, always short of centre + m
  samples written.
- Linear interpolation used instead of Hermite because Hermite costs ~34 instructions per sample
  more (measured).

### Effect slots

- Three slots after chip mix: Distortion → Modulation → FX → stereo out. Each slot runs one
  algorithm with same five controls: algorithm, Amount, Param A, Param B and Mix (dry/wet).
- Mono up to Modulation; Modulation makes stereo; FX feeds its wet path (L + R) / 2 and keeps dry
  path stereo.
- Amount, A, B and Mix smoothed on every sample: one-pole evaluated every 16 samples (on slots' own
  clock) and followed as straight line between; each snaps onto target on 32-sample grid. Clock
  restarts whenever slots start from rest, so block sizes never change result.
- Switching algorithm fades old wet path out, starts new one from rest (FX slot first clears its
  share of pool, a little per sample), runs it silently until its delay line holds its longest delay
  (so no tap reads cleared part whilst audible), and fades it in: dry path never stops, so no click.
  Slots switch one at a time (in slot order), so preset change costs at most one switching slot's
  overhead at once.
- Exact bypass: a slot whose Mix is 0 and settled, with no switch pending, is out of path and its
  state not touched. With every slot out, `sid_slots_process` writes input to both channels
  unchanged and touches no state.
- A slot coming back from rest starts its algorithm from rest too (no stale tails), in turn with
  switches (until then passes dry signal).
- Distortions made for SID voice at 0.25 of full scale (their drives' knees, makeups and
  quantisers). A voice as chip renders it on device is about 12 dB lower, so slot lifts its input by
  4.0× (power of two, exact) and lowers wet signal by as much again: algorithms hear voice at their
  level, slot's output is at chip's.
- Switch turns: a preset change that switches every slot would run three switches at once. Taking
  turns bounds extra cost to one slot's; full preset change takes up to three switch times. Only
  slot with switch pending may start one, only whilst no other mid-switch. Decided per chunk on
  slots' clock, so where calls end cannot change it.
- Steady path: per-algorithm loops kept small so fm1-emu decodes them (long-range conditional
  branches clang emits for one loop holding every algorithm do not decode). Kept out of line via
  `__attribute__((noinline))` for switching path functions.
- Warm-up samples: an algorithm must run before it is heard, for its longest tap delay + 4.
- Templates: every algorithm's initial state, initialised once by `sid_slots_init` (pure function of
  sample rate and seed). Starting one copies its template, so audio context never runs an init (on
  device inits stay out of SRAM). Delay-line algorithms keep only what follows their line: start
  clears line and copies rest.
- `fx_slots_init.c` holds the slots' start-up, run once at boot from flash, in its own file apart
  from `fx_slots.c`, whose render is SRAM code. `fx_slots.c` builds at the default `-O2`,
  `fx_slots_init.c` at `-Oz` since 1.11.
- STARTS table and ALGORITHMS array marked for RAM on device (`__attribute__((section(".data.*")))`)
  because read by audio path.
- Slot leaving path only on snap grid (32-sample boundaries), so where calls end cannot move that
  point.

### Effect slots protocol

- LIVE keeps each slot's settings (algorithm, Amount, A, B, Mix; the controls 0..127 as MIDI) and
  sends every change down its sink as a pseudo-register, LIVE_REG_SLOT(slot, field), value
  (0xA0..0xB4: the base 0xA0 has no bit in slot << 3 | field, and bit 7 marks a pseudo-register). On
  the device that is the register ring, so a slot change reaches the audio interrupt in order with
  the SID writes of the same pass and is applied at the start of a block, like them. The slots are
  one chain on the mix of both chips, so their pseudo-registers name no chip: a sink bound to chip B
  sends them as they are. On the host `fx_live_sid_sink` applies everything at once.
- Each slot's defaults (Amount, A, B, Mix): what an algorithm picked from the panel starts from,
  each one audible at once. NONE's row is zeros.

### Effect slot knob shapes

- The effect slots' knob shapes (`live_walk_fx` in `app/live_walk.c`, 32 positions over 0..127):
  LIN is even, 4 a detent (5 mid-way, clear of the steeper ends); LOG is 0, then geometric over
  5..127 (+1 steps where geometric is finer); EQP is equal power, 127 sin(π/2 i/31), dense at the
  top (+1 at the top where finer). A slot's control's shape is chosen per algorithm and field
  (`live_walk_shapes`) by its rendered response (sidou-tests `knob_curves.rs`).
- Effect slot controls take the most even of three shapes (LIN, LOG, EQP), measured by the
  algorithm's own law (core/fx headers) or by rendering through the slots: `AddedLevelDb` (what
  the control adds over the sound at 0), `SecondEchoOverFirstDb`, `LogRt60`. A frequency or time
  the algorithm already maps logarithmically is measured by its value.
- Laws: CRUSH's bits are 6 dB of noise floor each and its hold rate's log Hz is linear in Hz;
  modulation depths are their swing logarithmically (Weber); reverb damping is the loop low-pass's
  log Hz; diffusion and bandwidth are blends.
- Two controls stay linear by exception: OVERDRIVE's drive (Plaits' law, made for a linear knob)
  and FUZZ's (1 + 99 a^2, whose clip starts abruptly at a SID voice's level). No shape of the three
  makes them even; the ear check in docs/hardware-test.md decides.
- The rendered measures warm the slots up for 70,000 samples (the FX pool's longest delay line,
  1.49 s, plus the fade-in) and fork each value from a copy of that state; 4,410 samples after a
  change let the smoothing settle. Slots are measured at Mix 127 unless Mix is the control.
- The test voice is a SID voice's level: a 441 Hz sine for the drives, a 220 Hz saw of 20 harmonics
  otherwise, 0.25 of full scale; the distortion slot lifts its input by `SID_SLOT_DIST_GAIN`, so
  its voice comes in that much lower. Echo: a 5 ms 1 kHz burst; the feedback's echo is read at 2T
  (DELAY) or 3T (PING-PONG, whose 2T echo is the other side's tap). Decay: RT60 from the Schroeder
  integral's fall from -5 to -20 dB, times 4.

### Click metric

- `max_second_diff` is the click detector: a step of h shows as h, a one-sample spike of h as 2h,
  while a tone of amplitude A at f only reaches A (2 pi f / fs)^2.
- The click tests run a control that jumps at T_ON and back at T_OFF (J) against a reference that
  ramps it over `RAMP`, 0.2 s (R). Both trace the same path at different speeds, so J - R is a
  slowly changing difference of two smooth outputs; a 110 Hz input keeps its second difference to a
  few LSB while a click in either run shows at full size. Each test adds a synthetic `CLICK` (100
  LSB) step to J and requires the metric to see it above `RESIDUAL_MAX` (30 LSB), so it cannot go
  blind. In slots.rs the step goes on J's left channel only; the residual is the worse of the two.
- `assert_click_free_at` takes the input level: the drives are tested below their hard-clipping
  level, where J and R are smooth; clipped near-squares at slightly different gains differ by whole
  edges, which no click metric can see past.
- `worst_second_diff_at_and_between_switches` holds each algorithm 0.5 s on a 110 Hz tone; a switch
  may not step more than `RESIDUAL_MAX` above the steady signal's own.
- Crush and the noise (Lo-fi B) are steppy or random by nature: their blocks have exact-model click
  tests (`noise_jumps_leave_no_click`, `crush_jumps_leave_no_click`). `crush_model` is
  `crush_tick`'s quantiser operation for operation in f32; `to_i16_like_sid_fx` rounds half away
  from zero and clamps, as `sid_fx_to_i16`.

### Tests: colour chain (fx.rs)

- Noise alone on silence is only the hiss; on a signal it is signal + hiss. Rounding the sum may
  differ by one LSB from summing the rounded parts, on under 1 % of samples.
- Tape: up to SID-like levels (the chip peaks well below 0.3 full scale) loudness holds within 1.5
  dB; louder input is compressed, which is the point. It is asymmetric: even harmonics too.
- Tape compresses highs before lows at SID-like levels; far hotter high tones clip less, because the
  residual ADAA lags the linear part by half a sample: at 0.7 full scale the 8 kHz gain is about
  that of 200 Hz. The test pins that inversion too.
- Tape aliasing: an 8 kHz half-scale tone folds back every harmonic from the 3rd; the test measures
  the alias at 4.1 kHz, the worst of all, the worst below 15 kHz and all together. Without ADAA,
  full drive would give 4.1 kHz -16.8, worst -10.9, total -9.7 dBc. ADAA acts on the clip's residual
  only, so a tiny tone passes at unity up to 16 kHz.
- A tape reset straight into full drive can produce NaN with Newton-tracked reciprocals if not
  guarded; the reciprocals stay within the square of a 1 % step (1e-4).
  `blocks_accept_any_amount_on_any_sample` draws mostly the extremes, which jump the furthest.
- Wow is about 0.5 Hz, 4 to 5 cycles in the 9.5 s window (the test accepts 3 to 8). Switched off or
  changed, the block slews the depth over `SID_FX_WOW_DEPTH_S` (at most 20 cycles over 15 cents
  switching off, dry within 0.25 s). A ramp input makes delayed - dry a constant, so the crossfade
  envelope reads off the output: a linear fade reversed mid-way bends by about 7e-3 in a sample, a
  corner-free one about 1e-4; the bound is 3e-4.
- CRT: the 150 Hz high-pass is far below the corner (under 0.05 dB of the -3 dB there); at full tone
  the two leave a band, and fc/4, where they overlap least, must pass within 1 dB. The cascade is
  measured against matched poles at the log-mapped frequencies, f_lp = LP_MIN (LP_MAX / LP_MIN)^(1 -
  t), f_hp = HP_MIN (HP_MAX / HP_MIN)^t.
- The hiss is tilted up, so its lag-1 correlation is clearly negative (-0.35 to -0.5) and every
  other lag is white (under 0.02). Crush's fast ramp (500 LSB a sample) moves more than one level
  between captures, so every capture shows.
- Out-of-range and NaN targets are clamped; everything but the additive noise and hum at full gives
  silence out of silence. The one-pole smoother is at 63.2 % after 10 ms, then lands on the target
  exactly. A block off long enough to go idle (the bypass) restarts independently of where the
  earlier blocks fell.
- Hermite delay reads are exact on a ramp and at integer delays; a 3 kHz half-scale tone at
  fractional delays measures each kind of line.

### Tests: effect slots (slots.rs, slots_dist.rs, slots_fx.rs, slots_mod.rs)

- `Slots` boxes the slots and the pool they borrow so the pointer the C side keeps is stable;
  `Slots::new` fills the pool with garbage (`POOL_GARBAGE`, 0x5a5a): the FX slot must clear it
  before use.
- NONE at full mix is the identity up to the output's soft limiter (`sid_fx_to_i16_limited`), which
  shapes only what passes its knee. The settings that clipped before the limiter (the modulations
  with feedback or gain, every FX at full feedback) on two chips at their loudest in phase (29,990
  out of the mix, `LOUDEST_TWO_CHIPS_IN_PHASE`) put no sample on a rail, and each still reaches the
  limiter, so the test sees it work.
- `sid_slots_dry` (the share the chip spread's side takes) is 1 with every slot off or at NONE, the
  product of 1 - Mix of those in the path once their Mix has settled, 0 with a slot fully wet, and
  moves smoothly while a slot switches. `sid_slots_process_float` is `sid_slots_process_wide` before
  its conversion: its floats through `sid_fx_to_i16_limited` are the int16 output bit for bit.
- Drives: THD rises until the clip saturates (a square's, about 48 %, is the ceiling); makeup keeps
  a 0.25 full-scale tone within a few dB at any drive. The fuzz's bias needs signal: silence stays
  silent at full bias and gain. `a_without_character` is A with no effect on the drive's character
  (overdrive's tone fully open, fuzz without the octave).
- Drive aliasing, an 8 kHz sine and a band-limited 5 kHz saw at half scale (folds onto a true
  harmonic skipped): overdrive -28.9 / -27.7, fuzz -28.5 / -31.0 dBc. An f64 model of the hard clip
  at these gains gives -14 to -22 dBc without ADAA and only -36 to -54 even with 2x oversampling on
  top: -60 dB is out of reach at full drive within the budget.
- Drive jumps run below hard clipping: 0.03 full scale as the algorithms hear it (the input lifted
  by `SID_SLOT_DIST_GAIN`); switches at full level are `switching_between_drives_is_click_free`. The
  fuzz octave's rectified cusp at every zero crossing is real signal (a second difference of about
  60 LSB at 0.03), so the octave's controls run at 0.01; the fuzz's gain spans 40 dB and its Amount
  jump is checked up to where it clips.
- FX: a 5 ms burst at 300 Hz peaks about 55 samples in; echoes follow at T, 2T, ... with nothing
  between. Full feedback on full-scale noise saturates smoothly, then dies away (0.95 a repeat).
  Switching clears the pool first: a loud delay tail, then lush (which fills the pool), then the
  delay on silence replays nothing.
- `rt60` is Schroeder integration of the (L, R) energy decay over -5 to -25 dB; `brightness` is the
  first difference's RMS over the RMS. FX jumps run the delays at 0.02 full scale (at 0.95 feedback
  a 110 Hz tone builds up 20x where its echoes line up, and a saturating loop is no click test) and
  the reverbs at 0.1 (their broadband tail's second difference grows with level; a click does not).
- A delay time jump on a 0.5 full-scale tone glides with its speed easing in and out, so the read
  position never turns a corner. Algorithm switches at Mix 0, cut into odd block sizes at random,
  must not change the output: a fade can end off the snap grid with Mix 0. Each reverb line's last
  sample is within its ring at any sample rate.
- Modulation: three chorus taps of white noise sum incoherently (-4.8 dB) and linear interpolation
  at random fractions loses about 1.8 dB more, hence -6.5 +- 1 dB; on a tone three taps 120 degrees
  apart, each phase-modulated by beta = 2 pi f D, average to J0(beta). The chorus's right first tap
  runs 60 degrees on; the flanger's right side 90 (A = 0.5 is the geometric middle of its rate
  range); the phaser's two sides are in quadrature. Autopan is equal power: L^2 + R^2 against 2 x^2
  per 10 ms.

### Tests: effect slots through the ring (sidou-tests tests/app/fx_live.rs)

- Slot settings travel as pseudo-registers through the device's own path: live -> reg_ring_sink ->
  ring -> drain -> pseudo handler -> slots, interleaved with SID writes in the order live sent them.
  The drain has no SID-write hook, so the test's Recorder sees SID writes as changes of the active
  chip's cutoff and resonance.
- A slot pseudo-register such as 0xA1 would alias to SID register 0x01 if a sink masked it; the host
  sink never writes a slot register to the chip.
- Every slot algorithm's defaults are audible: on a 220 Hz saw, the RMS of wet minus dry over the
  last 0.4 s is at least 0.1 of the dry RMS.
- Every distortion's Amount is heard on a SAW LEAD A4 at the level the chip gives it on the device
  (-23 dBFS at its peak, a 6581 at 44.1 kHz), not only at the algorithms' reference level (0.25 full
  scale): bottom to top the wave's shape changes by at least -15 dB of itself, the note never
  vanishes, and its level moves by 6 dB at most (Amount is a drive, not a volume knob). Fed the
  chip's samples unscaled, TAPE's shape changed by -31 dB, OVERDRIVE's and FUZZ's mostly the level.

### Tests: effect slots on the device (emu-gate tests/fx_live.rs, tests/fx_knobs.rs)

- A CC or a key press may reach the audio interrupt up to 8 blocks after it was sent, and a later CC
  of the same burst up to 3 blocks after the first: over TRS a CC takes about 1 ms at 31,250 baud
  and a block 2.9 ms, and the main loop commits what has arrived, so a burst spreads over a few
  blocks. The sample-exact comparison tries every way a burst can land. The chip plays before the
  note (its silent voices leak, as reSIDfp's), so the slots' output before the note shows which
  block each CC reached.
- The overdrive test plays a chord (A4, C#5, E5), so the slot's input is loud enough to clip: one
  SAW LEAD note at the 6581 filter's reSIDfp level clips only to 0.82 of its undriven crest factor,
  short of the 0.8 the test asks. The driven take is compared with the slot on at no drive and the
  same tone and mix, so the drive alone counts; the drive's makeup keeps the level within 6 dB.
- A dim LED glows a thirtieth as bright as a lit one (the HAL's dim pulse through `fm1_led_dim`);
  fm1-emu's LEDs are multiplexed, so lit is any level above 0.
- Every distortion's Amount, bottom of the knob against the top on one SAW LEAD note at the DAC,
  changes the sound's shape (the spectrum's difference with the level taken out) by at least 1 dB
  and its level by at most 6 dB: measured 1.5 (CRUSH) to 4.1 dB (LO-FI), TAPE 2.0. The slot lifts
  its input to the algorithms' level; without it the Amount was mostly a volume knob.

## Chip character and CHIP

### Character controls

- Controls, each 0..127: age/heat: the filter's cutoff and damping drift towards a darker curve and
  the 6581's non-linearity rises to twice the profile's (clamped to 2); DAC sloppiness: the voice
  DACs' 2R/R ratio up, their leakage up, and their bits' weights off; output thump: a DC step at
  each note's start and at each volume write; filter bleed: the voice routing's switches leak: up to
  `SID_CHARACTER_BLEED` of the voices routed into the filter also reaches the output unfiltered.
- DAC, thump and bleed follow the control on a perceptual curve: at 127 the full amount, at 64 about
  29 % of it, the first detents a few %; age is linear.
- Changes are ramped, so a jump does not click: every 10 ms tick the age and the thump move
  `SID_CHARACTER_RAMP` towards what was asked (0 to 127 in 32 ticks), the bleed
  `SID_CHARACTER_BLEED_RAMP` (in 127), and the DACs `SID_CHARACTER_DAC_RAMP` a table, each table
  built over `SID_DAC_BUILD_STEPS` ticks (0 to 127 in 172). Each step is as large as the click test
  allows.
- The DACs' grit as 0..1 for the control's 0..1: its square root (Newton's from above, converged to
  a float's precision for every detent), so the grit's level rises fastest at the first detents,
  where a little of it is already heard, and keeps rising to the top.
- Bilinear curve/range interpolation adds work to each cutoff; use smaller pieces (`EXPERT_ROW_G`
  128u, `EXPERT_ROW_X` 192u) than the profile-only preparer.
- The profile's plain word, for the screens: BRIGHT (6581 R2), DARK (R3), CLASSIC (R4AR, reSIDfp's
  default), CLEAN (8580 R5), GRITTY (worn 6581).

### Character profiles

- The device compiles all three pulldown strengths for both models, used by the built-in
  profiles and the expert selector as `SID_PD`'s shared blocks: each profile reads back as
  reSIDfp's table, its blocks are the ones sidou-tablegen lays out, and the pool holds no
  unused block. Each compiled row's pointer (`SID_PD_ROWS`, in RAM because
  `sid_osc_update_mode` reads it in the audio path) is its index row's in `SID_PD`.
- The profile CC resets the chip into the worn 6581; the four controls ramp it there without a
  reset, a tick at a time, and the spare gets them before the swap.
- A profile step (ALGORITHM on the chip, as LIVE's ALGORITHM, CC 25 and CC 85 do) prepares the
  spare chip a slice a tick (app/reg_ring.h `reg_ring_prepare_step`; decision record 0006,
  "Cost") and swaps it in once it is whole, so its passes are the others' plus one slice
  (`REG_RING_PREPARE_SLICE`, the most one slice may take, measured at full character onto every
  profile), within the poll allowance like every pass. A pass runs one slice however many ticks
  it catches up (`reg_ring_pass_end`, platform/fm1/main.c `TICK_CATCH_UP`), and no ramp table
  step in it, so the busiest view's pass and a slice fit together.
- The chip reset test sets the character to full (age, DAC, thump and bleed at 127) and waits
  2.5 s: the DACs' ramp, the longest, takes 1.72 s. It counts the slices of each reset against
  the host's `sid_character_prep_slices`; the first preparation onto the 8580 spends
  `SID_DAC_BUILD_STEPS` more on its default DACs (`default_8580_spent`). CC 85 spans 0..12 over
  0..127 (the profiles, then USER 1..8). Only live_init's reset is unprepared.
- The DAC sweep test moves CC 87 every 10 ms while CC 85 steps R4AR to WORN and back on LIVE with
  a chord of noise held (its busiest view), at several phases of the sweep against the step:
  no pass runs a slice and a ramp table step together.

### Character implementation

- A character CC takes effect up to 8 blocks after it was sent (the MIDI drain, then
  `live_tick` every 10 ms, about 3.4 blocks), and a later CC of a burst in the same block as the
  one before it or up to 5 blocks after (the next tick). The device's ticks are counted from each
  block's `REG_RING_CHARACTER` entries, so the host render ticks where the device did.
- The thump's output stage (the decay of both chips' levels and, per side, the room left, the
  soft limit's test and the rounding) measured 30.86 instructions a stereo frame while a thump
  sounds; the bound is 31. Idle, the stage is a take and one test a block. DAC's grit (the
  noise, the bow and the slew) measured 19.13 a sample on one chip while DAC is not 0; the
  bound is 19.2, and at DAC 0 the render tests two halfwords. Both are outside the SID's worst
  blocks and take their share from the 6502's headroom while they run.
- The grit is the formula's value exactly for every int16 sample and amount (it never wraps), and
  slews by `SID_GRIT_SLEW` a sample (a second from 0 to full) on the same path however the renders
  split (blocks of 128, 441 or a sample).

### CHIP view

- A frame sends at most `CHIP_VIEW_FRAME_CELLS` cells (200: about 17.5 ms of SPI with their windows,
  inside the 20 ms budget). The page is built off the grid in a canvas, then its changed cells are
  copied onto the grid within the budget less what the toast, the raster and a cover take; what does
  not fit goes on from that cell the next frame. Cells covered this frame (MIDI learn's frame, a
  toast) are left alone; the border's cells while the raster runs too. Under a wipe or a banded cut,
  the rows it reveals are copied whole. The tabs: chip A during a song is the song's, so its tab
  shows the song's setup and edits it (K1-K4 turned by the view itself, `PANEL_PAGE_NONE`, which
  MIDI learn binds nothing to); every other tab shows the keys' setup, live's. When a knob just
  turned (`SCREEN_POPUP_MS`), its label is shown reversed in the knob's readable colour (a dim label
  stays dim): the canvas after the page is built.

### Tests: sid_character.rs (sidou-tests tests/unit/sid_character.rs)

- `sid_character`'s profile is 1 + the id. `chord_with_character` applies the character after
  `sid_init`, as a reset gives it, then plays `LOW_PASSED_CHORD`: saws (voice 3 a pulse) through
  the low-pass at FC 1024, resonance 8, so the filter, the DACs and the output stage are all in
  play. `brightness` (the first difference's RMS against the signal's) is a crude high-pass,
  enough to rank brightness.
- The default profiles at zero character are `sid_init` exactly, bit for bit, so the golden hashes
  and reSIDfp accuracy are untouched; so is the zero-initialised character (profile 0, the
  model's default).
- The macro at 127 applies the kink, the leakage and the bit errors at their full amounts
  (`SID_DAC_KINK_6581 + SID_CHARACTER_KINK`, `SID_DAC_LEAKAGE_6581 * SID_CHARACTER_LEAK`,
  `SID_CHARACTER_MISMATCH`).
- Thump: the output stage fits it into the room the output leaves (app/thump_out.h), so the
  chip's gain is `sid_init`'s at any thump and its render carries no thump (the steps wait in
  `thump_pending`). At 0 the 8580 barely steps at a volume write (no voice DC); the 6581's own step
  at 0 points the other way, so its size first falls. Measured as the step's signed area.
- The jump test's timing: `BEFORE`/`AFTER` cover the longest ramp (the DACs': 64 tables, each over
  `SID_DAC_BUILD_STEPS` ticks) and some. The reference ramps the control over 0.2 s (`RAMP`, as the
  effect slots' click tests).
- `held_triangle_routed_for`: one triangle at 110 Hz at full sustain, with the filter as each
  control needs it to be heard. Age/heat moves the cutoff of the voice through the low-pass at
  resonance 15 at FC 1536 (lower, where the coefficients' step is small, a jump at once is 10 to 20
  LSB: no click to see); the bleed sends the unrouted voice into the high-pass at FC 384.
- `Jump`: `Ramped` goes to the host's sink, which ramps it a tick at a time
  (`sid_character_ramp_tick`); `AtOnce` applies it at once (`sid_character_change`); `Smooth` is the
  reference, the control at its value every sample, the DAC tables every 16 samples. The DACs'
  grit goes to the asked-for setting at the tick it is asked for and the chip slews it.
- The jump test meets the triangle at ten phases (its 401-sample period against a 441-sample tick
  puts the jump a tenth of a period apart each time). The measure sees a CLICK-sized step, and the
  same jump taken at once for every control but the thump, which moves a held note not at all: it
  acts at the next note's start or volume write, on the output stage.
- From every control at 127 back to 0 gives the profile's own chip again: age moves only the
  stage's `filter_t` (the tables stay), so the first row's tables are `sid_init`'s throughout.
- `character_wavs` and `dac_wavs` (ignored) are listening files, not checks: `cargo test --release
  -p sidou-tests --test unit -- --ignored character_wavs` writes build/character/, 12 dB louder
  than the chip, at 0, 25, 50, 75 and 100 % of each control's travel.
- `dac_is_heard_on_every_sound`: the v0.3.0 device session heard no DAC on PWM BASS, NOISE PERC or
  soft notes. What DAC adds beyond a change of level (`added_beyond_a_gain_db`) must grow with
  every step and reach -25 dB of the sound from a quarter of its travel and -17 dB at the top, on
  SAW LEAD, PWM BASS, a soft decaying note and NOISE PERC alike. Before the grit PWM BASS had -33
  and -27 dB, almost all a change of its harmonics' levels.
- `dac_sounds` measure DAC as live plays them on the 6581 R4AR (live's chip). The grit is
  measured from half a second into the note: the power between the note's harmonics (more than
  6 Hz from any, above 20 Hz) against the whole's over 32,768 samples (a Hann window).

### Tests: character.rs (emu-gate tests/character.rs)

- Character test notes in emu-gate tests/character.rs cover the device's tick timing and DAC ramp
  behaviour.

### Tests: CHIP budgets (emu-gate tests/screen.rs)

- CHIP's bounds are about 10 % over the measurement (docs/art/README.md, "CHIP"): idle 6.3k
  instructions a frame (it composes nothing), a knob's detent 7.7k (it builds the page in its
  canvas and copies the two cells that changed; its busiest `ui_poll`, 34.2k, is the build and
  the scan of 900 cells), the busiest 37.4k: a burst of every control over MIDI with a focus
  move and a chip change (its raster and toast), whose first frame fills the frame's cells
  and the rest goes out in the frames after (26.9 cells a frame, 17.62 ms of SPI at worst).
  Bounds: `CHIP_IDLE_PER_FRAME` 7,000, `CHIP_KNOB_PER_FRAME` 8,500 (a tab switch shares it),
  `CHIP_BUSY_PER_FRAME` 41,000; `CHIP_WORST_POLL` 38,000.
- SELECT, ALGORITHM and a knob on CHIP: the input's call (`ui_encoder`) within `CHIP_INPUT`,
  245, and the busiest pass after it within `CHIP_PASS`, 49,000. Measured: the input 240 at
  most (K1 on DIST, which stores the popup's ask and finds the control's place on its knob
  curve by halves), the busiest pass 44.5k (SELECT from FX back to the chip: three frames
  change colour).
- ALGORITHM on a slot that has never been touched: `live_slot_pick` loads the algorithm's start
  (up to four registers sent from the input, each about 70 instructions through the ring's
  sink), so it has its own bound, `CHIP_PICK_INPUT` 400 (measured 301, 360 and 389 at most; an
  edited slot's, 202).

## Audio output

### Chip control

- A reset is never sent unprepared: the chip's first one included (chip B's at boot). When
  following, the controls are sent first: the sink keeps them for the preparation and the ramp, then
  the profile just before the reset so the prepared spare chip is for it.

### Chip mix

- The fade is `CHIP_MIX_FADE` samples (128: one audio block). Chip B going in or out of use fades
  linearly over that block, so the level a silent chip has of its own (DC, thump, output filter
  settling) never steps: sample i of a fade-in takes (i + 1) / 128 of B, of a fade-out (127 - i) /
  128. Integer-only: b × w >> 7, an arithmetic shift, so the host mixes bit for bit as the device
  does. Headroom: two chips at full scale do not fit int16, so the sum is kept whole — in a[i] (the
  sum itself when it fits, bit for bit as ever) and, in a block where some sum does not fit, a[i]
  saturated to int16 and over[i] what saturating took off — so the slots' soft limiter is the one
  place the sum is limited. One chip's loudest steady sample on the bench scenarios is 20,274: two
  that loud and in phase reach the limiter, one never does.

### Chip spread

- SPREAD separates the chips, so it acts only while both sound: a chip sounding alone stays in the
  centre as mono at any SPREAD. With phi = SPREAD / 100 × π / 4, the mid (A + B) takes cos phi and
  the side (A - B) sin phi: L = mid cos phi + side sin phi, R = mid cos phi - side sin phi. Equal
  power at every SPREAD (cos² + sin² = 1 for each chip), and at 100 % chip A is on the left alone, B
  on the right, each √2 (+3 dB) where mono gave it 1 on both sides. The gains are computed by Taylor
  series to phi^9 and phi^8 (the terms left under 3×10⁻⁸ there). The separation glides in as the
  second chip starts sounding and out as one goes quiet: phi is SPREAD's angle times the glide's
  share (`share`), 0 to 1 over `CHIP_SPREAD_GLIDE` blocks (32: about 0.1 s), and the gains move
  linearly between the mono pair and SPREAD's (within 0.7 dB of equal power half way). At a share of
  0 the stage does not run: mono, bit for bit. A chip sounds while one of its envelopes is at
  `CHIP_SPREAD_ON` or more (16: -24 dB); both stay sounding until one has had all three under
  `CHIP_SPREAD_OFF` (4: -36 dB) for `CHIP_SPREAD_HOLD` blocks (16: 46 ms): the hysteresis keeps the
  gaps between a phrase's notes from fluttering the image. The thresholds are powers of two so one
  test runs on the counters' OR. Every slot's wet path takes the mono mix (the FX slot's always took
  (L + R) / 2), so the side passes the slots' dry paths only: a reverb or a delay keeps the dry
  spread and adds its own stereo tail; a slot fully wet hears the chips as one. Each slot taking a
  stereo input would run Distortion and Modulation twice (about 300 instructions a sample at their
  heaviest): over the slots' budget.
  - CHIP SPREAD's stage (the side, the stage, which converts the slots' output in their place,
  and the slots' dry gain) measured 50.56 a stereo frame with two chips at their worst, every
  slot's heaviest and SPREAD 100; the bound is 51 (emu-gate `chip_b.rs`, `SPREAD_PER_SAMPLE`).
  The interrupt's mean rises by only about 33 to 35: the slots' own conversion, about 17, does not
  run then. At SPREAD 100 a chip sounding alone stays centred (the stage does not run: mono's
  output bit for bit); with both sounding, each chip's fundamental is more than 30 dB under on the
  other side.

### MASTER gain

- The MASTER pot's volume (0..1023) is a digital gain on the final stereo output
  (platform/fm1/audio.c): after the chips, the effect slots and chip B's mix, so it scales
  everything the instrument plays (the keys, a song on either chip, UI sounds) and the chips' own
  volume registers keep their musical meaning (a song's fades and its 6581 volume digi trick play
  relative to MASTER). The live instrument's volume register is always 15.
- The pot's 0..1023 maps through an audio taper, −60 dB to 0 dB in even steps of dB (a pot's travel
  feels even), so full is exactly unity (`MASTER_UNITY`, 1.0) and the stage does nothing at all
  there (the output is the chips' bit for bit); 0 is silence. A change ramps linearly over the block
  it lands in, so the pot never zippers.
  - MASTER's gain stage at a constant gain (the pot's power-on reading, so every block of the
  gates runs it) measured 12.04 instructions a stereo frame, a little over 5 an audio sample
  (a load, a multiply, the rounding add, a shift, a store, unrolled by four); a ramping block
  measures the same. The bound is 12.5 (emu-gate `chip_b.rs`, `MASTER_PER_SAMPLE`).

### Tail gate

- With every envelope at 0 and its gate off a SID chip still puts out the waveform's leak through
  the voice DACs' envelope zero: a faint tone, about −50 dBFS, which never decays. The chips are
  left exactly as they are; this stage mutes the block they produce instead. Once the chip (or both,
  with chip B rendering) has had every envelope at 0 with its gate off, and a filter bleed of 0,
  for `TAIL_HOLD_BLOCKS` blocks (16, 2048 samples, about 46 ms), the next block fades to 0 linearly
  (`TAIL_BLOCK` samples) and the output stays exactly 0 until a voice gates on or a bleed is set. A
  bleed keeps the leak: it is a deliberate effect of the character. The hold is longer than the
  gaps between the notes of a phrase, so they play untouched.

### Output thump

- The character's thump is a step at each note's start and volume write that the chip's DC blocker
  turns into a decaying bump. The chips leave it out of their render; here each chip's steps are
  taken (at its output gain) and played as its blocker would have played them, a step that decays by
  the chip's dc_r a sample. Played last (after the chips, chip B's mix and the effect slots, before
  MASTER), the thump is fitted into the room the output leaves: a sample of the stereo output s gets
  the thump x where |s + x| stays within `THUMP_OUT_CEILING` (one inside the rails) with room to
  spare, and the part of x beyond half the room left is softly limited (x′ = h + d h / (d + h), h
  half the room, d the excess), so the output nears the ceiling but never reaches it. A signal
  without a thump passes bit for bit, a sample already on a rail stays as it is, and no thump clips:
  not on two chips at once, not after an effect's gain, at no setting. The thump does not pass
  through the slots (an echo or a reverb does not repeat it, a distortion does not shape it): it is
  a low bump under the note's start, not part of the voice. Nothing runs while no thump sounds (the
  stage is idle once a bump has decayed under half an LSB, which no longer changes a sample).

### Tests: chip_mix.rs (sidou-tests tests/app/chip_mix.rs)

- One chip's largest sample after the power-on transient is 20,274 (gate_every_frame on the
  6581), measured on every bench scenario on both models over the run's second half; the first
  half has the DC blocker settling, up to 23,834, still under the limiter's knee. Two chips that
  loud and in phase reach the limiter at the mix by up to 4.3 dB; under 12,288 each they never
  do. Recorded in decision record 0004; the 20,300 bound holds the figure.
- The two chips' sum is kept whole past int16: saturated into A (the sum itself whenever it fits)
  and the rest in `over`, so the slots' soft limiter (core/fx/fx_limit.h) sees the whole sum and
  never a clamp. Two chips at 20,274 in phase come out at about 29,990, limited, not clipped.
- The fades are linear over a 128-sample block: a fade-in takes (i + 1) / 128 of B at sample i,
  ending at all of it; a fade-out (127 - i) / 128, ending at none, so a DC level of B moves by at
  most 1/128 of itself a sample.

### Tests: chip_spread.rs (sidou-tests tests/app/chip_spread.rs)

- At unity (mid 1, side 0) the stage converts the slots' float output exactly as the slots do
  (`sid_fx_to_i16_limited`, past the knee too), so switching the stage in or out makes no step.
- SPREAD 100: chip A alone is all left at sqrt 2 (+3 dB); with chip B in use, A left and B right,
  each at sqrt 2, within the side's halving (1 LSB). The side's fades are chip_mix's, so A + B and
  A - B agree on how much of B there is.
- Separation only while both chips sound: it glides in over `CHIP_SPREAD_GLIDE` blocks (about
  0.1 s, held to 0.08-0.12 s at 44.1 kHz) and back after `CHIP_SPREAD_HOLD` blocks of quiet.
  Hysteresis: a level between `CHIP_SPREAD_OFF` and `CHIP_SPREAD_ON` does not make a quiet chip
  sound but keeps a sounding one sounding, so a phrase's gaps never move the image. Any one voice
  counts (the envelope counters are ORed).
- audio_fill glides the mid from 1 to cos phi and the side from 0 to sin phi by the glide's share,
  each block's gains ramping from the last block's: no step over a few LSB on the loudest side.
- SPREAD is CC 117 on the steps curve (0..127 over 0..100) and NRPN 0/4 in percent, clamped, saved
  with the settings; it is not a live parameter, so MIDI learn and MIDI out leave it alone.

### Tests: master_gain.rs (sidou-tests tests/app/master_gain.rs)

- MASTER is a digital gain after the chips (app/master_gain.h), not the chip's volume register:
  $D418's volume stays at 15 (`LIVE_CHIP_VOLUME`) so a song's own $D418 writes keep their meaning,
  and a song's volume fade composes multiplicatively with MASTER. The displayed volume is the
  pot's travel in percent.
- The taper's table is 0, then round(32768 * 10^(-3 (1 - i / 64))) for i = 1..64: -60 dB at 1,
  0 dB at 64; pots whose x = (p * 1024 + 511) / 1023 is 16 i sit on entry i. From -40 dB up,
  every 16 pot steps rise between 0.8 and 1.1 dB.
- At unity the stage does not run: the output is the chip's bit for bit. 0 stays 0 at every gain,
  so a silent tail stays exactly silent. A change ramps over the 128-sample block, sample i at
  from + (to - from) (i + 1) / 128, ending on `to`.

### Tests: tail_gate.rs (sidou-tests tests/app/tail_gate.rs)

- Once the chip's voices are all done, the tail gate fades out the leak the voice DACs put out
  through the envelope's zero, and the output becomes exactly silent with no click. A bleed keeps
  the leak (a deliberate effect of the character), and a later note is the chip's own output.
- Against the chip's own output the fade is a ramp (steps of at most 8 LSB); a hard mute would
  step by the output's value at that sample: the leak (about 100 LSB on a triangle) plus the DC
  blocker's tail. Notes closer than the hold (`TAIL_HOLD_BLOCKS`) play untouched; the gate lifts at
  gate-on.
- `RELEASE_TO_ZERO_MS` is the release from sustain 15 to 0 by release nibble; `SETTLE_SAMPLES`
  adds the hold, the one fade block and one block of slack.

### Tests: thump_out.rs (sidou-tests tests/app/thump_out.rs)

- The thump moved from the chips to the output stage because, played by the chips on top of
  full-scale chords, both chips and chip B's mix clipped at every start.
- A step on silence plays as the DC blocker's step response: the step at the chip's output gain on
  the first sample, then times dc_r each sample, rounded half away from zero, until under half an
  LSB, where the stage goes idle. A song's write after n samples of the block starts at sample n.
- On a sample at s, a thump x is untouched up to half the room s leaves below
  `THUMP_OUT_CEILING`, and soft-limited beyond it (growing with x, never reaching the ceiling). A
  sample already on a rail stays there; against the signal's sign the room is the whole way to the
  far rail.
- `chords`: a song on chip A and the keys on chip B (6581 R4AR), three pulse voices each at full
  sustain and volume 15 through an open low-pass, both starting in the same block (A's from the
  song's call at `SONG_CALL_SAMPLE`, mid-block), every `CHORD_EVERY_BLOCKS` (28), released after
  `RELEASE_AFTER_BLOCKS` (21): a fast release, so each start thumps fully. `effects` puts each
  effect at the corner of its controls that measured loudest on these chords (gains 1 to about 3).
- The chords are 88 % of full scale together at the mix, which the soft limiter takes to 27,327.
  With THUMP 100 % on both chips no stage reaches a rail with no effect or the worst clean effect,
  though the thump adds thousands of LSB at each start; with any effect the thump puts no sample on
  a rail.

## 6502

### Accuracy model

- SIDOU's 6502 (decision record 0008) is an NMOS 6510 for PSID tunes, stepped an instruction at
  a time with exact cycle counts (page crossings and taken branches included). All 256 opcodes: the
  documented ones, NMOS decimal mode, and the undocumented ones as Tom Harte's SingleStepTests
  define them.
- The unstable stores (SHA, SHX, SHY, TAS) store `value & (high byte of the base + 1)`, and a page
  crossing puts that value in the address's high byte. ANE and LXA use the magic constant 0xEE. The
  twelve JAM opcodes stop the CPU with the PC on the opcode, so a call again stops again.

### Implementation

- `core/cpu6502/cpu6502.c` implements the 6502 with one switch over the opcodes, the registers in
  locals, and the flags unpacked (N and Z kept as the last result's byte). The cycle count is added
  from a table before an instruction runs so its accesses can be stamped back from the end. Each
  opcode has its base cycle count (NMOS); page crossings and taken branches add their own cycles.
  JAM opcodes cost 0 cycles.

### I/O hooks

- The 64 KiB memory is the caller's. While `io` is set and the 6510's port at $01 maps I/O in
  (bit 2 and either of bits 0-1), reads and writes of $D000-$DFFF go to the hooks instead. Each
  hook gets the access's cycle on the running count: a load's or a store's last cycle; a
  read-modify-write reads on its third last and writes twice, the old value on its second last and
  the new on its last, as the real CPU does. Fetches, pointers and the stack are never I/O and go
  to memory.
- An operand access to $D000-$DFFF goes to a hook while `io` is set and $01 maps I/O in; the zero
  page and the stack never are I/O. The stamps count back from the instruction's end: `cyc` already
  holds its last cycle + 1. RDK: a read k cycles from the end; WR: a write on the last; WR2: a
  read-modify-write's two writes, the old value, then the new one.

### Cycle counting

- `cycles` is the tune's running count: the core adds to it and never resets it, and the limit is
  compared with wrapping arithmetic, so a count that wraps past 2^32 keeps working.
- `cpu6502_run` runs whole instructions until the running count reaches `limit`
  ((int32_t)(cycles - limit) >= 0), a JAM, or, when `stops` is set, a jump, return or RTI to
  $0000-$0001 (the sentinel a call pushes) or a KERNAL interrupt exit. Returns the state, which it
  also stores.
- The KERNAL's interrupt exits a PSID play routine may end in (with `stops`): IRQ exits at 0xEA31u
  and 0xEA81u, NMI exit at 0xFEBCu.
- `cpu6502_reset_regs` sets the registers a call starts from: A, X and Y 0, S $FF, P $24
  (interrupts off), state RUN. The memory, the PC, the hooks, `io` and the count are left alone.

### Build variants

- `CPU6502_SMALL` is the device's build variant, built at -Os. It calls out of line for an access to
  the I/O page, with one compare inline. Without this variant the accesses are inline (larger, about
  7% fewer instructions).
- `CPU6502_HOOK_ALL` is for the tests only. It makes every operand access go through the hooks with
  the same stamps, whatever the address and $01, including the zero page and the stack's pushes, so
  Tom Harte's tests can check each one's cycle. It makes the address and bank tests true and sends
  the zero page's and the stack's writes through the hooks too.

### Build

- The 6502 core is portable C11 with no allocation; the device runs it from flash in the main loop.

### Tests: Tom Harte's and Dormann's

- With `CPU6502_HOOK_ALL` every operand access goes through the hooks, so each one's cycle stamp is
  checked against Tom Harte's per-cycle bus log, and every write is one of the test's.
- `host/crates/sidou-tests/src/harte.rs` reads SingleStepTests' `6502/v1` (MIT): one JSON file per
  opcode, each test an initial and final state and the bus cycles. The committed subset
  (`third_party/6502-tests/harte/`, VENDORED.md) is the first 100 tests of each file in a
  little-endian binary, the layout of `harte2bin.py`: a `u32` count, then per test the initial and
  final state (`pc: u16, s, a, x, y, p: u8, n: u16`, then n times `address: u16, value: u8`) and
  the cycles (`n: u16`, then n times `address: u16, value: u8, read: u8`). The names are not kept.
  The JSON reader handles only what the tests use: no escapes in strings, no fractions.
- `harte_full_set` (ignored) runs the full set from `SIDOU_HARTE_DIR`. On the committed subset 169
  opcodes have a memory operand or a push, so 16,900 tests are stamped under HOOK_ALL. Half the
  tests start at 0xffff_fffc so the stamps and the limit wrap.
- A JAM leaves the PC on its opcode; Harte's final PC is the byte after it.
- $01 is $37 (PORT_IO_MAPPED_IN) unless the test sets it, so the device variant hooks the I/O page
  too; $34 (all RAM) and $31 (bit 2 clear: the character ROM) map no I/O.
- An INC of an I/O register is read on its third-last cycle, then the old value is written, then
  the new (the 6502's read-modify-write).
- Dormann's functional test (`host/crates/sidou-tests/tests/cpu6502.rs`) succeeds at its "jmp *" at
  $3469 (6502_functional_test.lst); a trap is an instruction that leaves the PC where it is.

## PSID player

### Design

- Design follows FM-1 SID's player (psid.c, fm1-emu, BSD-2-Clause, Joakim Eriksson). SIDOU runs
  init in slices, honours CIA periods under 1,000 cycles, schedules late calls as C64's pending
  interrupt does.
- Time is the 6502's running cycle count, where 0 is the init's first cycle. Comparisons use
  wrapping arithmetic `((int32_t)(a - b))`.
- The init limit is 5 seconds; a play call's limit is 1 second.
- The memory layout places STACK at 0x100, KERNAL_IRQ_VECTOR at 0x0314, and HW_IRQ_VECTOR at 0xFFFE.
  Call end detection uses a sentinel at $0000/$0001 and the KERNAL's interrupt exits.
- The bank register ($01) holds $37 below $A000, $36 from $A000 up to $CFFF, $34 for $D000-$DFFF,
  and $35 from $E000.
- The CIA 1 timer A counter counts down from the latch; its period is the latch value plus 1.

### File format and header parser

- Design follows FM-1 SID's player. SIDOU checks data offset and load address (FM-1's loader uses
  them unchecked, docs/upstream-reports.md item 1).
- Every file is built by the test; none is a tune. `parse` takes an exact-size heap copy, so a
  sanitizer sees any read past the end. The fuzz must reach acceptance (`a > 10 && m > 100`), or
  the invariants prove nothing.
- Too short is "not a SID" before the magic is looked at, so a short RSID is too; an RSID is
  refused with its own code even when otherwise malformed (the magic is what the user needs).
- A v1 header has no flags; the bytes after it are data. Load address 0 reads the effective one
  from the data's first two bytes, as psid_ctl_load does.
- v3/v4 model bits 6-7 and 8-9 are SID 2 and 3's, 0 meaning "as the first"; v2 has none, and v5
  ignores them. Every string's last byte is a NUL whatever the file holds. v5 packs the strings,
  and a 32-byte name with no NUL falls back to three fixed fields (the format's own example).
- v5 multi-SID: the schemes' address lists and largest counts as the format lists them (scheme 3
  from $DE00 reaches $DF00 and no further); an invalid start is the scheme's own; reserved schemes
  are refused; past three chips the rest are dropped with a warning. $DF00 holds a chip, so FM/OPL
  there is refused. The embedded song-lengths table (bit 10, v5 only) is not data.
- FM-1 SID's loader mishandles crafted files (docs/upstream-reports.md, 1): a data offset at or
  past the file's end, or the old loader's length wrapping with a nonzero load address. The parser,
  sid_io ("PAST", refused as BROKEN .SID before anything loads) and the SysEx engine ("CRAFTED", a
  header and one 16-byte packet) all refuse them.

### Controller and slicing

- The main loop runs the 6502 ahead of audio. The audio interrupt places each SID write at the cycle
  the 6502 made it.
- A slice bounds the pass's work to at most PSID_SLICE_CYCLES (1000) of 6502 time, or less when the
  estimated work reaches PSID_SLICE_WORK (20000). Sub-slices run PSID_SUB_CYCLES (32) cycles at a
  time. Work estimates are PSID_WORK_CYCLE (12) per cycle, PSID_WORK_ACCESS (480) per SID access,
  and PSID_WORK_NOISY (80) per cycle of a voice combining noise with another waveform.
- Cycles alone cannot bound work: on fm1-emu the 6502 costs about 9.3 instructions per cycle, but
  each SID access costs about 480 more (the shadow's step, the I/O page, and the ring). A voice
  combining noise costs the shadow up to 80 instructions per cycle until noise locks (31,000
  instructions for the first 130 cycles of three such voices).
- The look-ahead limit is PSID_AHEAD_CYCLES (39312, two PAL frames) ahead of chip A's clock.
- The write ring holds PSID_RING (1024) entries, 6,144 bytes. Each ring entry is 16 bits: chip << 13
  | register << 8 | value.
- The interrupt renders each block with at most PSID_SPLITS (24) renders per block and
  PSID_BLOCK_ENTRIES (80) ring entries per block. These bounds are set from the device's costs
  (`host/crates/emu-gate/tests/psid_budget.rs`) so the worst blocks hold PSID_ISR_WORST
  (`tests/common/budgets.rs`). The corpus'
  tunes need at most 15 renders and 18 entries per block. 24 renders clear dense players' bursts
  (Thomkat, Kill Me, Last Ninja) with 80 entries.
- The controller's two halves order their shared stores with `COMPILER_FENCE`, an empty `asm` with
  a memory clobber: pi32v2's clang lowers `atomic_signal_fence` to a `__sync_synchronize` call
  that has no implementation there.
- `platform/fm1/app.ld` places the interrupt half's functions in SRAM, built at -O2 without jump
  tables. The main half runs from flash at -Os.

### Transport and placement

- The device makes about 29 main-loop passes a block (a TIMER5 tick each, 10 kHz, against 345
  blocks a second); the main loop runs the 6502 until it is ahead of chip A by at most the
  look-ahead, a slice and one instruction's overshoot of the slice's budget.
- In each block the first PSID_SPLITS - 1 renders end at writes (those with a sample before them
  since the last); the remaining writes go in order at the block's end, as late writes.
- The flash day's dense players (docs/hardware-results/2026-10-25-m3-flash-day.md): Thomkat writes
  23 to 26 times in 16 to 19 samples, Kill Me about as many; the test's writes, 15 and 18 cycles
  apart (a sample is 22.3, so some share one), need more than the 15 renders a PSID_SPLITS of 16
  allows.
- The ring's worst case is STA abs unrolled, a write every four cycles: the 6502 waits for room and
  nothing is dropped; each block takes PSID_BLOCK_ENTRIES entries. A write every 240 cycles for 3 s
  wraps the ring 12 times and its indexes cross 2^32.
- A mute is the chip's own fader on its output, so a stop is compared with a run muted at that
  block; a play after a stop loads the tune again and starts at init.
- `psid_ctl` is 6,256 bytes ILP32 (laid over the song's overlay), with the lift's pointer;
  `psid_env` is 200 bytes, its share of the main loop's overlay with the I/O page's shadows.

### Environment and behaviour

- FM-1 SID replaces CIA periods under 1,000 cycles with the frame; the C64 does not, and neither
  does SIDOU (`short_cia_periods_are_honoured`).
- The speed bits: bit n-1 for song n; above 32 a v2+ file with the PlaySID flag clear keeps using
  bit 31; with the PlaySID flag, or in v1, the 32 bits repeat.
- Play address 0 goes through the KERNAL's $0314 vector with its stack (S after the sentinel, P and
  the KERNAL entry's A, X, Y), leaving $01 as the tune set it; with the KERNAL out it goes through
  $FFFE and RTI. With $0314 never set it goes to $0000, the sentinel, and returns at once.
- An init that never returns stops after 5 s (5 s of either clock is a multiple of JMP's 3 cycles);
  a play call that never returns stops after a second, at the first JMP boundary past it. An
  overrun's missed interrupts are one pending interrupt, taken at the return. A budget that ends on
  the due cycle starts the call and runs none of it.
- The SID windows are $D400-$D7FF every 32 bytes; a second SID at $D420 takes priority and chip A's
  mirrors resume at $D440; at $DE00 it is outside the SID range. A third SID's writes are dropped
  and counted, its reads are 0. The VIC's registers mirror every 64 bytes, a CIA's every 16.
- FM-1 SID's raster reads 0 from each call's start and its CIA timer read returns the latch; SIDOU's
  raster comes from the absolute cycle and its timer counts down from the latch from its underflow.
  A write-only SID register reads the bus until its lifetime is up: 0x1d00 cycles on a 6581,
  0xa2000 on an 8580.

### Live tweaks (1.8)

- K1-K4 in NOW PLAYING bend the tune as it plays ([the design](https://github.com/dsablic/sidou/blob/v1.7.1/docs/plans/2026-11-05-sid-tweaks.md)):
  the cutoff, the resonance and a voice's waveform. The audio interrupt keeps each chip's raw
  register bytes (`psid_ctl.raw`, every ring write stores its byte) and, while a tweak is on,
  writes the bent value; a tweak's change (`tweak_seq`, bumped by `psid_ctl_tweak` in the main
  loop) rewrites the five tweakable registers from the raw bytes at the next block, so a turn is
  heard within a block (2.9 ms) even when the tune never writes them again.
- The cutoff bend moves the high byte only (`$D416`, a detent of 32 on the 11 bits being 4 of
  it) and the tune's low three bits pass: one register in, one register out, with no carry
  between two writes to keep right. It clamps at 0 and 255, so the ends keep the tune's low bits.
- The interrupt reads the tweak where the main loop writes it, with no copy: each field is one
  store, so a block that sees half a change bends with old and new fields alike, and the
  rewrite at the next block makes it whole. `tweaking` goes on before the fields change and off
  after they are zero, so a write never misses a bend nor bends with a stale one.
- The raw bytes are zeroed by `begin` (the interrupt is off then), not by the interrupt's stop:
  a new tune's first tweak never rewrites the last tune's gate on a voice it does not use.
- A song change (`begin`) and a stop (`halt`) forget the tweak; the view gives it back when it
  is popped (HOME). LAB or a help card over NOW PLAYING keeps it. The lift takes the tune's own
  writes from the ring, unbent.
- The rewrite runs only when a tweak is on or was on (`bent`): the tweak a new song forgets
  costs a fresh tune's first block nothing (five rewrites at block 0 put 11.7 instructions a
  sample on the dearest synthetic block before this).
- Cost: 326 bytes of RAMTEXT (the interrupt's write path 38, the block's check 66, the bend and
  the rewrite 222), against the design's estimate of 200; the .sid player's share
  (`M3_RAMTEXT`, 1,536 since M3, 1,402 used) grows by the design's 200 to 1,736 (1,728 used),
  the owner's decision (2026-11-05).
  The dearest .sid block with no tweak: 100.6 instructions a sample, was 94.9, of
  `PSID_ISR_WORST`'s 120 (the raw byte and the test on every write); a turn adds the five
  rewrites to one block. 84 bytes of RAM in `psid_ctl` (the raw bytes of two chips, the tweak).
- The popup's name is TWEAK for all four knobs, in one accent: a knob's popup in its own colour
  repaints the whole box when another knob turns (229 cells, over the 200 a frame), while one
  name and accent repaints only the value.
- TWEAKED (1×) and the words CUT RES WAVE (2×) each have their place on the line, so turning one
  more tweak on draws one word, not the line.

### Instrument lift

- Lifting a sound is taking a voice into LAB (the owner, 2026-11-02, after the first device try of
  1.5's lift found it "complicated... everything about it"). One gesture, REC then the voice's
  key, and LAB is the one place sounds are shaped and kept; the solo, the arming, the store file
  and the import into the song are gone. A song gets the sound through LAB's send, as any sound.
- The lift (`core/psid/psid_lift.h`) keeps a history: at each play call's return a record a chip
  of the 25 registers and two flag bytes (gates on, gates changed; a voice's or the shared
  registers written more than `PSID_LIFT_DIGI` times). The ring is `PSID_LIFT_PAST` (64) records:
  64 calls of a 1SID tune, 32 of a 2SID tune. 64 covers the longest note a lift keeps
  (`PSID_LIFT_FRAMES`, 50 calls) and a quarter second after it ends on a PAL 1SID tune; 1,728
  bytes was what the RAM region could give without touching POOL. Records and not register deltas:
  a fixed size a call keeps the newest record and the walk back simple.
- A take finds the voice's most recent gate-on in the ring (the gate bit on at the call's end, so
  a hard restart's off-on in one call counts and an on-off does not); newest call first, in the
  same call chip A's. It keeps frames from there to the gate's next change (that call not kept),
  the next gate-on (a hard restart inside a call) or 50 calls; a note not yet ended goes on live.
  No gate-on in the ring arms the lift: each new record is checked as it is kept, so the armed,
  live and history captures are one path. The tune's history is forgotten at each start or
  restart (`psid_lift_forget`).
- The base note is the nearest note of the first frame that sets the pitch: frame 0, unless its
  frequency is the call before's, as GoatTracker's players leave it; then frame 1 (with no call
  before in the ring, frame 0). An SR change becomes a $F6 wave row; a filter-routed voice gets
  filter rows.
- A register written on and on within a call is a digi and is refused; eight writes of a register
  in a call are a player's business, not a digi.
- The conversion runs in passes: the wave table, the vibrato fit one speed a pass (eight shifts
  each), then the pulse, filter and speed tables. The fit was one pass of up to 67,000
  instructions on a note of The Consultant's voice 2, over `LIFT_CONVERT_WORST`; a pass now takes
  at most about 21,000 (emu-gate `psid_views.rs`), and the result is the one-pass result.
- LAB reads the converted GTI5 file as a song's instrument (`lab_song_pull_gti`: the same fit,
  over the file's tables). A lifted wave table starts with a row of 00 (no waveform change), so
  a 00 row keeps the instrument's first waveform. A lifted pulse or filter table is runs, never a
  loop: a run that turns back and forth becomes PWM or the filter LFO, its period twice its
  longest swing and its centre between the extremes; a run one way stays a dropped SWEEP.
- The lifted sound detaches from a USER sound playing before (`live_sound_detach`), so SAVE keeps
  a new one, named as LAB shows it (`LIFTED V2`) while that name is the base's.
- LAB opens over NOW PLAYING; the screen's stack is four deep (LIVE, the menu, SIDS, NOW
  PLAYING), so the menu leaves the stack as it does when LAB opens from the menu.
- GoatTracker's pulse and realtime optimisations skip table steps and effects at the song's own row
  ticks, so they are off when a lift plays back. Under a fitted vibrato the frequency is approximate
  (GoatTracker's calculated vibrato steps by the note's step >> a shift): its mean difference is at
  most half of what holding the centre note would leave. GoatTracker's simple pulse writes the
  middle byte to both registers, so the low nybble is the high one's.
- Vibrato fit keeps speeds about the turns' spacing at every shift, kept when they at least halve
  what holding the centre would leave.

### Loading and SIDS views

- Each `sid_io_poll` pass's part is within the store's share of a pass (STORE_POLL_WORST: 30,000
  instructions); the caller gives `sid_io_poll` only passes the store does no work in
  (`audio_work_slice` on the device). The emulator test `psid_store.rs` measures it.
- A song change of a tune loaded so (`psid_ctl_load`'s file NULL: `psid_ctl_subtune` refuses) is
  the caller's: `psid_ctl_stop`, and once the stop has played out, `sid_io_load` again and the
  parts, then `psid_ctl_play` with the song. The file is opened again by name for each load, so a
  file replaced or deleted meanwhile (a SysEx PUT or DEL) is read as it is then, or refused.
- With no tune loaded and the song edited since its last save (`song_io_edited`: its patterns,
  tables, instruments, settings; a sound edit on LIVE or in LAB is not the song's, and the tune
  leaves it as it is), a tune asks first: SAVE saves the song and the tune loads once it is saved;
  the question waits for an unnamed song's SAVE AS.
- The browser's list never shows SysEx's own staging files, MIDI INSTRUMENT and MIDI SONG
  (`sid_io.c`'s `reserved`): a store can hold MIDI INSTRUMENT's staging as type 2, the .sid files'
  type, and it is never a tune.
- A tune loads in parts: the 64 KiB cleared SID_IO_CLEAR_BYTES (16384) a poll, then the data read
  straight into it SID_IO_PASS_BYTES (2048) a poll; memory and writes then equal psid_ctl_load of
  the whole file, for STORE_FILE_MAX (65536) too. The memory starts with garbage, the song's bytes
  on the device.
- A tune loaded in parts has no file to reload a subtune from: a song change loads the tune again
  from the store once it is quiet (stopped and its stop acknowledged by the interrupt's half). A
  playing tune is not quiet, so sid_io_load refuses.
- The views are tested against a fake of the tune's player (`Tune`, `app/sid_transport.h`) standing
  for main.c's binding. Every frame stays within SONG_VIEW_FRAME_CELLS (200);
  `sid_view::settle` asserts it.
- The LCD goldens (`tests/golden/lcd/`, `SIDOU_LCD_GOLDEN_UPDATE=1`) are 4-bit indexed PNGs in the
  art palette in sRGB, the palette emu-gate's goldens use (`sidou_tests::logo::PALETTE`).
- STATUS's 6502 rows replace the sound's parameters on page 1 while a tune is loaded: the state,
  cycles a second, the main loop's share ("--" before the first reading), overruns, late writes,
  the shadow and a third SID's dropped writes.

### On the host: psid-ref and the player

- `host/crates/sidou-tests/src/psid.rs` provides `psid::Player`, which runs `psid_ctl`'s main and
  interrupt halves as the device does. The mute hook goes straight into the chip because the host's
  pass runs between blocks, where the device's REG_RING_MUTE reaches the chip; the render hook is
  the plain render.
- `as_applied` places each logged write where the interrupt applied it: in the first block that had
  it published, at its cycle, or at the block's start if the chip had passed it (late). With no
  split budget spent, `reference_render` of these is the player's output sample for sample.
- DEVICE_SAMPLE_RATE is 24 MHz / 544 rounded to 44,118 Hz; FILE_MAX is STORE_FILE_MAX (64 KiB).
  `model_of` plays a header's model as the oracle does: the 8580 for "8580", else the 6581.
  `full_size` fills a tune out to the largest file (zero page above $7C zero, the rest a pattern, as
  a C64's RAM holds something there too) and it plays as the original does.
- `host/crates/psid-ref/c/psid_oracle.c` is a derived copy of FM-1 SID's `player/psid.c` (fm1-emu,
  BSD-2-Clause) with SIDOU's additions between `/* psid-ref: begin */` and `/* psid-ref: end */`;
  `host/crates/psid-ref/tests/oracle.rs` proves that removing the marked blocks gives the vendored
  original byte for byte. It keeps all its comments, upstream's and SIDOU's, for that fidelity.
- `packed` builds the oracle's corpus with GoatTracker's own packer: PSID v2, PAL, VBI; at $D420 a
  v3 header naming it the second SID.

### Tests: fixtures

- Every tune is a fixture built at test time with gt2-ref's assembler in strict mode (illegal
  opcodes through `.BYTE`); none is music, each shows one behaviour through its writes, with its
  cycles as named constants. INIT_RECORD takes 12 cycles and writes A, X, Y; BANK_RECORD takes 12
  cycles and maps I/O in so the write lands whatever the bank; IRQ_BANK_RECORD takes 7 cycles and
  leaves the bank alone, since the next call's vector depends on it; COUNT takes 12 cycles.
- Timing fixtures rely on exact cycle counts. The `delay(n)` function takes n * 1286 + 1 cycles;
  `exact(n)` takes exactly n cycles (0, or 2 and up: no instruction takes 1 cycle), never leaving 1
  cycle for the last part. Read fixtures fix the read-to-write distance the tests assert: OSC3 uses
  4 cycles, ENV3 uses 6, $D012 uses 8 or 4, and CIA counter reads use 4. The `bus_read(d)` function
  needs d of 4 or more, not 5.

### Tests: .sid tunes against the host

- The DMA plays the zeroed buffer before the first half the audio interrupt fills, so a comparison
  with a host render tries up to four leading silent halves.
- Under a 1SID tune the keys' registers reach chip B in the block it goes in use or one either side;
  the comparison tries the three.
- A CIA tune is made from a GoatTracker example by setting song 1's speed bit: the KERNAL's CIA 1
  latch, which the tune's init leaves as it is, times it.
- The tests read the song back from `__song_region` byte for byte into a host `Song`: the model
  holds offsets, not pointers, laid out alike on the device and the host. Its file leaves out the
  free arena, as the store keeps it.
- A tune whose play call never returns stops after one second of 6502 time with PLAY HUNG; the keys
  go on playing on chip B.

### Tests: .sid files into the store

- The tests send `sidou-sysex`'s frames into the emulated TRS jack, a second after each frame's last
  byte on the wire (320 us a byte), as docs/reference/sysex.md asks of a sender over TRS. The 64
  KiB tune goes faster, each frame once the last is programmed (the transfer back in UPLOAD with the
  next sequence and the store's staging empty, or idle once END commits): the fastest a sender may
  go.
- The crafted refusal is FM-1 SID's bounds bug (docs/upstream-reports.md, row 1): a data offset past
  the file's end.
- Loading a 64 KiB tune, `sid_io_poll` clears the tune's memory in four passes of 16 KiB, then
  copies the data 2 KiB a pass; each stays within STORE_POLL_WORST.
- The starter pack takes at most a quarter of the store's bytes and leaves at least 20 of its keys
  free.

### Tests: the SID views

- SIDS_WORST_POLL (39,500 instructions): the SID views' busiest `ui_poll`, measured 35,909 (the
  browser's first frames as it opens from the menu, its canvas built whole and copied; a page read
  35,489; NOW PLAYING as a tune plays 18,048) plus 10 %. A compile-time assertion ties it to
  POLL_INSTRUCTIONS, as every view's is (emu-gate `tests/screen.rs`).
- LIFT_CONVERT_WORST (40,000): each call of `psid_lift_convert` runs in a main-loop pass of its own
  (`lift_pass`), so it stays within the slice budget a tune's pass may take (PSID_SLICE_WORST,
  40,000).
- A frame's cells come from `lcd_count` between two composes: each LCD window costs 11 bytes and a
  cell 128; the song views' frames stay within 200 cells.
- GLO pressed again within 450 ms latches its layer (a double tap), so the test waits that long
  after each GLO chord.
- With voice 2 muted, a solo of voice 3 wins: voices 1 and 2 are muted on the chip.
- PLAY on any view stops a playing tune; STATUS's meter (the last four bytes of its look: the CPU
  share in tenths of a percent and the ticks a thousand cycles) then reads 0.
- A sound edit on the built-in loop (PRESETS, a knob) lives in the song's trailer (KEYS, SLOT), so
  the test compares the loop's GoatTracker part alone after a tune.

## Songs: model and files

### Song model and its region

- The song lives in one region (decision record 0007, docs/reference/song-format.md): a header (the
  `gt2_song` struct), a bitmap and an arena. The units are calculated from the bytes left after the
  header as `rest * 8 / 33`, since each unit costs 4 bytes of arena (`GT2_UNIT`) and 1 bit of
  bitmap.
- The arena keeps `SONG_ARENA_SPARE` (1,040 bytes) free when every edit is released. Its top
  `GT2_SCRATCH_UNITS` (one largest pattern, `GT2_PATTERN_MAX_BYTES`, 516 bytes) is compaction's
  scratch; the rest of the spare (524 bytes) holds a rebuild's new copy (at most 516 bytes) while it
  waits for its swap.
- Each compaction move slides the lowest block above the lowest gap down, so at most 2 × blocks
  moves leave one hole.
- `GT2_SAVED_MAX == STORE_FILE_MAX` (a static assertion in app/song_io.c): device song edits keep
  within the store's file capacity.

### Deferred edits

- An edit goes in two steps so the player never reads half of one: a cell write (one store of at
  most 4 bytes) or a rebuild (the new copy is built in free arena, and the edit is an index-entry
  swap, one aligned 32-bit store). The old space stays allocated until the swap is applied.
- The deferred contract: an edit is pending from the primitive's return until `gt2_edit_release`.
  Every primitive reads the index as the player does and refuses with `GT2_ERR_PENDING` any edit a
  pending one would make wrong. A pattern has at most one pending swap, and no swap while any cell
  write to it is pending; cell writes to a pattern with no pending swap may queue (up to 127,
  `pend_pattern` below `0x7f`). An orderlist has at most one pending edit. A pattern's removal waits
  for every pending orderlist edit.
- The player reads the index entry again each tick and never holds an arena pointer, so an edit's
  release may free, and the next edit reuse, any byte the index no longer names.
- `gt2_edit_apply` (in RAMTEXT) puts a compiler barrier, an empty `__asm__ volatile` with a `memory`
  clobber, before the swap's store, which is one 32-bit `st`. On one core a compiler barrier is all
  the ordering needed; `atomic_signal_fence` would become a `__sync_synchronize` call on pi32v2's
  clang.

### Save accounting

- What a save counts transliterates GoatTracker 2.77's gsong.c `savesong` (decision record 0007).
- Pending edits reserve their growth conservatively; a cancellation gives the reservation back.
- The interrupt changes only the cell deltas and the per-pattern row counts
  (`saved_pattern_nonempty`, `saved_instr_delta`). The `uint16_t` sums work modulo 65,536; at most
  208 × 128 rows can contribute to any instrument.
- A cell's application increments and decrements from the row actually there before it, so
  overlapping queued writes need no shadow copy.

### .sng reader and writer

- The reader takes the file through a callback (`gt2_read_fn`), so the file is never held twice in
  RAM.
- Two passes: the first checks everything and changes nothing; only then does the second load. A
  refused file leaves the song unchanged.
- The writer writes what GoatTracker's `savesong` writes (decision record 0007, rule 1), then the
  trailer if asked.
- Orderlists are kept as GoatTracker loads them: one breaking readme 3.1's rules loads unchanged,
  because GoatTracker plays it.
- core/song builds at `-Os` (`gt2_sng.c`, `gt2_ins.c`; `gt2_song.c` also `-fno-jump-tables`, as its
  `gt2_edit_apply` runs from SRAM) and `-Oz` (`gt2_stream.c`, `song_ext.c`, the latter also
  `-fno-jump-tables`): core/CMakeLists.txt.

### Streaming reader and writer

- Each step of `gt2_stream` handles at most one pattern (516 bytes) or about 256 bytes.
- Loading appends the packed objects to an empty arena in order, without first-fit's O(file) search
  through the bitmap.
- Song reads and writes share one `gt2_stream` workspace (`song_io.work`); an instrument import may
  reuse it too.

### The channel count: GoatTracker Stereo's guess

- GoatTracker Stereo's `determinechannels` is a guess (decision record 0007): the GT2 part can pass
  or fail it by chance. SIDOU reads the file with both channel counts, and the reading that ends
  better wins. The trailer records the channel count (at offset 14, `SONG_TRAILER_CHANNELS`), so
  SIDOU always reads its own files correctly.
- Instrument 1's bytes can read as three more orderlists (`$FF` end marks, restarts 0), so a
  one-subtune mono song passes all six trial reads. Without a trailer the six-channel reading does
  not end at the file's end and the three-channel one does, so SIDOU reads it as mono, as
  GoatTracker 2.77 does; with a trailer, the trailer settles it (sidou-tests `tests/song.rs`
  `reviewers_mono_file`, a 405-byte case).
- Whatever SIDOU writes without a trailer reads back as the same song, unless the file is also the
  canonical save of a song with the other channel count, which no reader can tell apart; with the
  trailer, always. Such a file ends both readings at the same byte, so the shared trailer settles it
  only through the channel count it records (`the_trailer_records_the_channel_count`).
- sidou-tests' `song::determinechannels` (src/song.rs) is GoatTracker Stereo 2.77's
  `determinechannels` transcribed on its own, not from SIDOU's C: 6 if every trial read passes, else
  3; a length of 0 (`songbuffer[-1]`) counts as a fail, as SIDOU defines it, and bytes past the end
  read as 0.

### Extension area

- docs/reference/song-format.md. The trailer frame: magic (`SIDOU-X`), version, length, lead-in
  (channel count at offset 14), the GT2 part's CRC, chunks, the trailer's CRC. The fixed header and
  lead-in (bytes 0-254, `SONG_TRAILER_FF_FREE`) hold no `$FF`; the writer pads (a `PAD ` chunk)
  where the length would hold `$FF`, and the reader drops the PAD again.
- CRC-32 is zlib's (reflected 0x04C11DB7), computed a nibble at a time from a 16-entry table
  (`song_crc32`).
- A chunk changing size moves the chunks after it forwards when it shrinks and backwards when it
  grows, byte by byte (no `memmove` on the device).
- An unknown chunk between known ones is kept in its place (`ext_set` replaces in place). A flipped
  byte in the GT2 part fails its CRC and drops LOCK, keeping the rest; a flipped byte in the trailer
  drops the whole trailer and the song still loads. Bytes after a plain GT2 part that are not a
  trailer are ignored, as GoatTracker does.
- The LOCK chunk holds the parameter locks sorted by pattern, row and parameter, so the row search
  finds them (`SONG_LOCK_BYTES`, 5 a record, at most `SONG_LOCKS_MAX`, 512). Generative play's
  random is `song_mix`, a 32-bit multiply-xorshift mix: seedable and deterministic.
- OPTS values gt2reloc clamps are clamped as it clamps them (-S above 16, -O and -R above 1, -F
  below 100, -V above 1); multispeed 8 and 0 (25 Hz) are kept; values with no meaning (the NTSC byte
  above 1, a SID model above 1, an unknown player flag past `GT2_PLAYER_KNOWN`) make the chunk
  invalid and the defaults stand.
- The DICE chunk (`SONG_DICE_BYTES`, 7) holds the version, density, lane 1's scale, rhythm, range,
  and lanes 2 and 3's scales. A three-byte chunk (version, density, scale) reads with rhythm and
  range at their defaults; lanes 2 and 3 fall back to lane 1's scale when the chunk is short or the
  byte out of range (`song_ext_get_dice`; sidou-tests `tests/dice.rs`).

### GTI5 instrument export and import

- A GTI5 instrument's commands use the same operands in patterns and in wavetable rows `$F0`-`$FE`.
- Export expands contiguous snapshots through the referenced sequences without a bitmap: a table's
  deterministic next-row graph needs at most 255 steps per root.
- Import keeps references even into table data no row reaches now, and keeps every original base
  intact until all table operands are replayed, so no operand is rewritten from an already moved
  base.

### SID drum kit

- Decision record 0009: eight drums (`GT2_KIT_DRUMS`: kick, snare, closed and open hat, clap, low
  and high tom, rim) as plain GoatTracker 2 instruments and table rows that open and play in
  GoatTracker unchanged. The kit's rows start at row 1 of the wavetable and the pulse table
  (`GT2_KIT_WAVE_ROWS` 45, `GT2_KIT_PULSE_ROWS` 2).
- Every drum's first-frame waveform is `$08` (test bit, gate off), which resets the oscillator and
  the noise register, so every hit is identical.
- Two ADSR delay bugs, found as every chip drum sounding about 53 ms after its row in GoatTracker's
  own packed player on reSIDfp as on SIDOU's chip (decision record 0009), are designed out:
  - The release in the gate-off first frame: with the drum's own SR written there, the rate
    counter runs at the release's period and passes attack 0's period 9. So every drum's SR is
    `$00` until a wavetable SR row sets its release at frame 2 or 3.
  - For one cycle at the gate the chip compares the rate counter with the decay's period: one
    phase in nine the counter steps past attack 0's 9 and the attack waits out the counter's
    wrap (32,767 cycles, 33 ms). So every attack is 1 (period 32, 8 ms to the top), which a
    counter below 10 always reaches. NEW's lead and bass share this.
- At tempo 5 and up a key off on the next row (STEP's staccato) leaves a drum's envelope as without
  it, since its release is its decay and its SR row comes first. RIM is excluded: its release is
  shorter than its decay, so its key off is heard.
- `gt2_kit_find` finds the kit in a song by its bytes (DICE's BASS+DRUMS lane needs it).

### Tests: the drum kit (sidou-tests `tests/kit.rs`)

- `every_new_instrument_starts_on_time` plays every kit drum and NEW's lead and bass through
  GoatTracker's player on reSIDfp and through SIDOU at nine frame lengths (rate 0's period is 9
  cycles, so every phase of the rate counter at the gate is hit). It guards both ADSR delay bugs.
- The kick falls from its click to a body near 58 Hz with most weight below 120 Hz, the toms by a
  third or more, the high tom a fifth above the low; the clap's three bursts are in its first 120
  ms. NEW's bass is the lead an octave down (`$74` in its wavetable row) with a quarter-width pulse
  row of its own.

### Song files and the song's memory (song_io)

- Unchanged SAVE is skipped only while `target` names the same store file the model came from
  (`io->fid`): a SysEx DEL or a replacing PUT may have deleted or replaced it meanwhile, and then
  SAVE writes again.
- LOAD's built-in song (SIDOU LOOP, in the image) loads like a file but is unnamed, unchanged and
  replaces no stored file: SAVE writes a store copy.
- ABOUT's tune and the song coming back at its close are returning reads (the song views keep their
  places); a load, NEW and a lost file's built-in stand-in are not.
- A .sid tune takes the song's memory (`song_io_away`): every song action is refused and nothing is
  read; when the tune is done the song comes back from its file by name, as saved, its edits gone. A
  sound edit is no edit a tune would lose: `song_io_edited` says 0 while `song_io_changed` says 1.
- LAB's USER sounds' file is no song: SAVE AS, a load and a delete refuse its name, and SONG's list
  leaves it out.
- A CHPA whose profile is unknown or of another model than the chunk's own is refused (SNG: BAD
  CHIP SETUP).

### Showcase songs and the starter pack

- Showcase songs use only GoatTracker's own sounds so they play the same in GoatTracker (row-by-row
  filter moves are its `C` command and filter table, not parameter locks) and play on chip A only.
  The `CHPA` trailer chunk adds the chip: a 6581 song takes the 6581 R2 (`PROFILE_6581_R2`) with the
  AUTHENTIC envelope, a song's default (decision record 0005).
- Each showcase song is a canonical GoatTracker file whose every write of a pass equals GoatTracker
  2.77's packed player in gt2-ref at gt2reloc's defaults, and renders one pass of 60-90 s on both
  models with no silent second and no sample at full scale (sidou-tests `tests/showcase.rs`).
  `SIDOU_SHOWCASE_WAV` writes the renders (`SIDOU_SHOWCASE_STEMS` one per voice); stems leave the
  other voices unwritten, so a voice synced by a silent one loses that.
- `Kit` notation (sidou-tests src/showcase): a row is `.`/`.N` rest(s), `^` key off, `+` key on, a
  note (`C-4`, `C#4`, `Eb4`) or an alias, then optionally `/instrument` and `@X` with two hex digits
  or `=` and a speedtable name; `|` is ignored. An orderlist is pattern names, `+N`/`-N` transposes,
  `xN` repeats and `|` the restart. Table jumps are relative to the program (`jump(k)`, 1-based;
  `jump(0)` stops).
- Starter pack (sidou-tests `tests/starter.rs`): every tune has its `.md` with an allowlisted
  licence (`LICENCES`; a written permission needs a file in docs/permissions/) and the file's
  SHA-256, is not RSID, and plays 10 s on its own model with no late write, clipping or silence.
  `SIDOU_STARTER_UPDATE=1` rewrites the files from their sources.
- A multispeed tune gets the ten-byte stub GoatTracker's own `.sid` writer (greloc.c) puts before
  the player, `LDX #lo / STX $DC04 / LDX #hi / STX $DC05`, setting CIA 1's timer to a frame over the
  multiple; the tune loads and inits ten bytes lower and the stub falls through into the init. A
  song without a `CHPA` is GoatTracker's default, a 6581.

### Tests: song model and .sng files (sidou-tests `tests/song.rs`)

- `empty_song_is_goattrackers_cleared_song`: clearsong then savesong gives one subtune where channel
  c plays pattern c, patterns 0-2 empty at 64 rows, all three written because they are named. Unused
  instruments after the last used are dropped on save; one in the middle is kept, and an instrument
  a pattern names counts as used.
- Counts are trimmed as savesong trims them: a trailing zero table row, a trailing empty unnamed
  pattern, a trailing subtune with an empty channel and an orderlist length byte past its `$FF`;
  rows after a pattern's end row are dropped; a pattern named but not in the file is an empty 64-row
  pattern.
- Older idents are converted and saved as GTS5: GTS4's old legato (first-frame wave `$00`) and
  no-hard-restart (`$89`) are converted, GTS3's pulse modulation speeds doubled. GTS2's vibrato,
  portamento and funktempo parameters become speedtable entries (fine vibrato `$34` is left 3, right
  `$40`; portamento 8 is `$0020`; funktempo `$96` is 9, 6).
- A song over the device's arena is refused with the sizes while the host's region loads it;
  multispeed 8 is refused by the device's caps and read on the host's, and the refusal names the
  file's multispeed, not gt2reloc's clamp of it.
- The smallest valid song grows a byte at a time: an orderlist entry adds one byte, a table row two,
  a pattern row four.
- The edit primitives refuse what GoatTracker would not save: orderlists take a transpose before a
  repeat and a pattern last; a pattern in use is not removed; 208 patterns and 254 orderlist entries
  at most; a song's content may not eat into the spare (FULL). The arena bitmap is exactly the union
  of the index's blocks, which never overlap, and the spare is kept
  (`assert_bitmap_is_the_index_blocks_union`).
- `random_edits`: whatever the edits, the song saves and reads back the same. A trailing subtune
  with an empty channel is dropped, but savesong still counts the patterns only it names (0007): the
  next save drops them too, then the file holds.
- The reader fuzz (`fuzz_reader`, `fuzz_reader_long`, run under UBSan and ASan in the sanitizer
  builds): random bytes and mutated songs never crash it, and whatever it accepts it writes and
  reads back.
- Compaction never dead-ends: a counterexample of full-size patterns each followed by a 2-unit hole
  leaves free space well above the spare but no hole for a 128-row pattern and no single helpful
  move. `compaction_random` fragments with mostly near-full patterns and must reach one hole within
  2 × `arena_blocks` steps.
- Deferred edits (`deferred_edits`): the main loop makes and queues edits; the simulated audio
  interrupt applies up to 3 a step, in order, and acknowledges each; the main loop releases each
  after its acknowledgement. A compaction step is refused while an edit holding a slot is pending;
  instrument and table cells hold no slot. FULL is judged on the song at rest: only when the largest
  rebuild would not fit it.
- The deferred contract's refusals (gt2_song.h): one pending swap per pattern and no cell write
  behind it (it would hold the old copy's offset); no compaction while anything is pending; an
  orderlist edit naming the pattern waits for its swap; a pattern being removed is not reused until
  released; instruments and tables are never refused. A waiting rebuild never makes a shrinking one
  FULL: it waits (PENDING) or goes ahead.
- Orderlists GoatTracker loads and plays though they break readme 3.1 are kept as they are and saved
  as GoatTracker saves them; the C player plays them as player.s does. The edit primitives never
  make one, an entry write on one is refused, and an edit that writes the restart position sets it
  back in range.
- `random_canonical` makes songs GoatTracker's load and save leave unchanged (the last pattern
  named, the last instrument's AD non-zero, `USED_INSTRUMENT_AD_BIT`). `set_mono_from_spec` builds a
  mono song through the edit primitives because the reader would take an ambiguous file as stereo.
  `Song::copy_from` copies the region byte for byte: it holds no pointers.

### Tests: song files in the store (emu-gate `tests/song_store.rs`, `tests/song_bank.rs`)

- The tests drive song I/O through `song_io_test_hook` (platform/fm1/main.c: op, a 17-byte name, the
  result after padding) and row edits through `song_test_hook`, both written in emulated RAM; the
  main loop takes a request and clears its op.
- A broken file is the song with its last 17 bytes cut: its headers are valid, so the load fails
  only after the reader has overwritten RAM, and the previous song must be restored.
- A byte flipped in a stored song's GoatTracker title after the mount is store corruption (FILE CRC
  on the next load), not an edit.
- A song SAVE during playback forces held programs; LIVE's SAVE meanwhile is a separate settings
  transaction with its own force permission, and neither stops the song.
- On a flash part the store does not know, `store_fm1_boot` leaves the store unmounted (the test
  unmounts it after the boot): SAVE fails within 500 ms (`SAVE_FAILS_WITHIN_MS`) and leaves no
  freeze, hold or force.
- A pitched note crosses zero hundreds of times a second; an envelope on an oscillator whose
  frequency is never set only thumps, so the NEW song's audition and playback are checked by zero
  crossings and RMS.

## Song player

### GoatTracker 2 equivalence

- Decision record 0007: for each frame, each call's SID writes from SIDOU's C player equal those of
  GoatTracker 2.77's packed player, packed by gt2reloc with the same options and run in gt2-ref's
  host 6502 (sidou-tests `tests/gt2_match.rs`).
- The player follows GoatTracker 2.77's player.s and altplayer.s routine for routine; the frequency
  table is gplay.c's. gplay.c is GPL-2.0-or-later, whose "any later version" lets the file stay
  GPL-3.0-or-later; player.s carries its own permissive notice. Where a 6502 flag decides a branch,
  the C keeps the flag as a variable.
- Shape analysis (`gt2_shape.c`) transliterates the parts of greloc.c's `relocator()` and gtable.c's
  `exectable()` that decide the packed player's shape and packing.
- Orderlists breaking readme 3.1's rules (a transpose after a repeat or last, two transposes or two
  repeats in a row, R0 before the restart position) stop GoatTracker's editor, but the packer packs
  them (dropping R0, `$D0`) and player.s plays the bytes, so SIDOU plays them as packed.
- With delays and commands in the wavetable the packer moves waveforms `$D0`-`$DF` to `$E0`-`$EF`,
  and player.s runs them as commands too. A command no row uses has no handler in the packed player:
  its label is the next assembled handler's, so `$D5` (AD, unused) runs SR's handler, `$DD` the
  master volume's, `$DF` the tempo's.
- The packer packs long runs of rests 64 rows at a time; with no pattern commands it leaves the
  effect code out, and the instrument vibrato then follows the current instrument, also between a
  row's fetch and its tick 0.
- An A-4 pitch (gt2reloc's -G, SIDOU's OPTS `a4_millihz`) makes another frequency table. SIDOU keeps
  one number for it in the shape (`tuning`) and works out each note as it is played: the top octave's
  frequency with 14 fraction bits, from `TOP_OCTAVE_PER_MILLIHZ` (2^24 / 985248 x 2^(1/4) / 32 x
  2^(7 + n/12) / 1000, 34 fraction bits), shifted down to the note's octave, rounded and capped at
  `$FFFF` as gt2reloc does. Frame by frame the same as gt2reloc's player from 415.3 to 880 Hz; an A-4
  over 1,048 Hz plays as 1,048 Hz. 0 is the built-in table, untouched. The 12 constants are in RAMTEXT
  (`app.ld`), because the RAM region is at its floor: 12 values in each of the two shapes did not fit.
  `note_freq` looks both bytes up at once, where the player read them one by one. The budget test's
  songs full of locks are tuned too, so the worst block includes this.
  NTSC and a custom SID clock change nothing in the packed player. gt2reloc
  reads -F but never uses it, so it raises no warning.
- The device plays multispeed up to 4 (`SONG_MULTISPEED_MAX`); the host any multispeed gt2reloc
  packs (8 in the full option matrix). A note's row event holds the note transposed by -16..14.

### Tests: the GoatTracker match (sidou-tests `tests/gt2_match.rs`)

- `equal_but_for_unknown_freqs`: calls are tolerated only where the sole difference is the frequency
  of a channel `gt2_player::freq_unknown` marks: the 6502 read bytes past the packed frequency table
  there, which only the packed layout knows. Fixtures never do; among the examples only
  `everlasting.sng` (a drum on an absolute wavetable note `$F0`, note 112) and `hyperspace.sng`
  (note 85 arpeggiated an octave up, after about 9 minutes) play notes past B-7, whose frequency
  high byte comes from the song table after the frequency table.
- Full buffering outside the zero page writes the previous call's registers, so the tolerated
  channels are the previous call's (`writes_lag_a_call`), and its events lead the writes.
- Regressions found by generated songs: an orderlist opening with a repeat replays pattern number 0
  before reading any, the packer's first pattern in use (`repeat_first_song`); before a channel's
  first note its last note is 0, and a note-independent vibrato reads the frequencies of notes 0 and
  1, below the packed table, where the 6502 reads its own channel variables
  (`before_the_first_note_song`). A failing generated seed becomes a fixture.
- `the_players_cost_on_the_host` only reports; the device's instructions a sample are gated in
  fm1-emu. The worst call on the host is mostly the host's own interruptions.

### The gt2-ref crate

- gt2-ref compiles GoatTracker 2.77's code with `fopen`, `fread`, `exit`, `malloc`, `free` and
  `stdout` renamed to the shim's (`gt2ref_rename.h`); GoatTracker's warnings are silenced, as they
  are not ours to fix. GoatTracker and the shim are one library because they call each other, which
  a one-pass linker resolves only within an archive (build.rs: `compile_intermediates`, then
  `objects`).
- The `mos6502` crate (0.10.1) takes 8 cycles for RMW absolute,X when the index crosses a page (ASL,
  ROL, LSR, ROR, DEC, INC); the NMOS 6502 always takes 7 (the dummy read happens either way; Tom
  Harte's tests agree). The `Mos6502` wrapper takes the extra cycle back (`RMW_ABSOLUTE_X`,
  src/cpu.rs).
- `Access` sets how SIDOU's cpu6502 (`Sidou6502`) reaches the SID: `HookAll` (every operand through
  the hooks, any -L works), `Device` (only the I/O page through the hooks, as the `CPU6502_SMALL`
  firmware build does, so the SID must be at `$D000`-`$D7FF`), `HookInline` (as HookAll with the I/O
  inline).
- The assembler's strict mode is the true 6502 (ldy abs,x is `$BC`, ldy abs,y an error, BVS `$70`,
  and BIT, BRK, CLD, CLV, RTI, SED); non-strict is GoatTracker's dialect with its quirks (ldy abs,y
  assembles as LDY abs,X, BVS as `$B0`).

### Placement and build

- The player is frame path: it runs in the audio interrupt at sample-exact frame boundaries, from
  SRAM on the device (platform/fm1/app.ld puts all of `gt2_play.c` and the interrupt's functions of
  `song_ctl.c` in RAMTEXT, one section a function). It calls nothing in flash and reads only O(1)
  state each step. Portable C11, no allocation, no libm, no libc calls.
- `gt2_play.c` builds at `-Os -fno-jump-tables` (it runs once a frame, not a sample); `song_ctl.c`
  at `-Oz -fno-jump-tables`, with the interrupt's functions first in the file; `gt2_shape.c` at `-Os
  -fno-inline-functions -fno-jump-tables` (core/CMakeLists.txt).
- Shape analysis is the main loop's, runs from flash, in slices within budget.
- The frame path is beyond direct call range of flash code, so main-loop code reaches it through
  pointers the compiler cannot fold into direct calls (`void (*volatile fn)(...)`).
- `gt2_freq_lo` and `gt2_freq_hi` are in RAM: the audio path's tables must be on the device
  (docs/hardware.md). pi32v2's clang puts a static never written in flash `.rodata`, so the section
  is named (`.data.gt2_play`), as sid_env.h does.
- `muldiv` computes a × b / d and its remainder by shifts: the device has no 64-bit division helper.
  It builds a `uint64_t` numerator and divides bit by bit, returning the quotient and the
  remainder as 32-bit values.

### What the player reads: packed data rewritten on the fly

- The packer rewrites the song's data: it reorders the instruments (hard restart first), packs the
  patterns, remaps the tables, recodes the wavetable bytes and stores tempos less one. The player
  reads the model's .sng bytes and applies the same rewrite where it reads them, so a cell edit
  plays at once with no repacking. An orderlist edit plays through the shape's streams, which the
  main loop rebuilds and swaps in together with the edit.
- player.s steps through the packed orderlist bytes with an 8-bit index, so the shape holds 256
  bytes a channel (`GT2_ORDER_STREAM`): the entries (repeat after pattern, R0 dropped), `$FF`, the
  restart byte, then the next orderlists the packer wrote, then `$00`s. A byte marked raw
  (`GT2_ORD_RAW`: the restart byte, or anything past every orderlist) is in the packer's pattern
  numbering, which the shape maps back to the model's. An orderlist that breaks readme 3.1's rules
  and reads past its restart therefore costs a read like any other.
- The pattern numbering search returns the model pattern the packer numbers q, or `$FF` past the
  packed patterns. Only a raw orderlist byte and the start need it, and the search is bounded (208
  steps), so the shape keeps one table, not two.
- A table read returns the table's left or right byte at a 1-based position, and 0 past the table
  and at position 0, which is the speedtable's extra zero entry. A pattern read returns NULL for a
  pattern the song does not hold (it plays as 64 empty rows) or a number past the patterns.
- The packer sorts the instruments into three classes: normal (hard restart), no hard restart and
  legato. With multispeed it adds one to the no-hard-restart count for multispeed stability, which
  moves the legato class's start past its first instrument, so that instrument plays as no hard
  restart; the player numbers them the same way.
- The wavetable's left bytes are recoded as the packer recodes them: the inaudible waveforms
  `$E0`-`$EF` become `$00`-`$0F`, and with wave delays in the song every waveform moves up by `$10`.
- With simple pulse the width's high nybble goes into the low byte's low nybble, so one byte is
  written to both pulse registers, and the modulation speed becomes the same rotated step.
- The packer masks the gate-off timer's low 6 bits, and keeps a vibrato only with a delay, storing
  the delay less one (d - 1 if d is nonzero, else 0); the player reads the instrument bytes so.
- player.s keeps its variables below the frequency table in blocks of seven a channel, NUMCHANNELS
  channels a block, followed by the ghost registers of full buffering. The shape's var table
  describes this layout, because a note outside the frequency table reads these bytes.
- The packed frequency table holds the notes `first_note` to `last_note`, lows then highs. A note
  outside it reads the 6502 memory around it: past the lows it reads the highs; past the highs, the
  packed song table, whose addresses depend on the player's size (`GT2_VAR_UNKNOWN`); below the
  lows, the player's variables. A byte the player cannot know reads 0, as GoatTracker's editor reads
  past B-7, and the channel's frequency is marked unknown (`freq_unknown`), so the equivalence test
  can tolerate exactly that channel.

### Player options, commands and writes

- The player follows every packer option: hard restart ADSR (altplayer.s from `$F000`), multispeed
  (the caller makes N calls a frame; 0 is 25 Hz), the pulse and realtime optimisations, buffered
  writes, sound-effect support, author info, no optimisation and ghost registers.
- A write player.s makes at once goes out unbuffered; when buffered it is kept in a channel variable
  for the register load. player.s loads AD, SR, pulse, frequency, wave in that order, and
  altplayer.s loads wave, frequency, pulse, AD, SR; the C player keeps each order, because the
  writes must match call for call. With simple pulse both pulse registers get the low byte. With
  ghost registers the values go to the ghost registers only. player.s's full buffering copies the
  last call's registers before play; with zero-page ghost registers the main program copies them
  after the call.
- On tick 0, commands 0-4 set a continuous effect that the following ticks run, and commands 5-F act
  once. Command 0 is the instrument vibrato, 1-2 the portamentos (they restart the vibrato phase), 3
  the toneportamento and 4 the vibrato. Commands 5-F set AD, SR, the wave, the wavetable start, the
  pulsetable start, the filter table start and control, the cutoff, the master volume and timing
  mark, the funktempo and the tempo.
- A continuous effect runs one tick at a time with its speedtable entry. A speed whose left byte is
  `$80` or more is note-independent: the step is the distance between the last note and the next,
  shifted right by the right byte.
- The default tempo is instrument 63's AD less one when that AD is 2 or more and the instrument has
  no wavetable (readme 3.6); otherwise it is 6 ticks a row times the multispeed, less one (5 for 25
  Hz, multispeed 0). `gt2_shape.c` computes it as `default_tempo`.

### The frame clock in the audio interrupt

- Audio renders chip A up to the sample where a call falls, makes the call (writing straight into
  chip A) and renders the rest of the block (the split render, decision record 0005). The host
  renders a song with the same calls at the same samples, so the two are equal bit for bit.
- A call comes every CIA period, gt2reloc's .sid speed: `0x4cc7 / N + 1` cycles at PAL 985,248 Hz,
  `0x42c6 / N + 1` at NTSC 1,022,727 Hz (1x is a video frame; 25 Hz is `2 × 0x4cc7 + 1`), at 24 MHz
  / 544 samples a second (`song_period_of`). The next call's position is kept in whole samples and a
  remainder, so calls never drift.
- Multispeed is capped at 4 (`SONG_MULTISPEED_MAX`): calls then come at least 184 samples apart
  (NTSC), more than a block (`SONG_BLOCK`, 128), so a block holds at most one call. A higher
  multispeed would put two calls in a block and is refused (`SONG_ERR_MULTISPEED`).
- While PLAY or CONTINUE is held, the next call is placed far ahead (`SONG_NEXT_HELD`, hours of
  blocks), so nothing plays until the align. The align puts the next call at the sample of the
  interrupt's count, or at the next block's start if that sample has passed, and the frame clock
  goes on from there.

### Rings between main loop and interrupt

- The command ring carries the main loop's commands to the interrupt: one producer, one consumer,
  one core, `SONG_CMD_RING` (32) entries, a power of two. The commands are play, stop (the voices'
  gate goes off, so their releases ring), continue, the mute mask, a shape swap, the hand-over of a
  fast-forwarded player, jam notes, song edits and the call period. A pass's commands become visible
  together, and the interrupt applies them at a block's start, after the register ring's drain, so
  they fall between two calls.
- The interrupt does only O(1) edit work: a cell write of at most 4 bytes or an index swap. It
  applies at most `SONG_EDITS_PER_BLOCK` (8) in a block, and the rest wait for the next. Each
  command carries a sequence number and the interrupt publishes the last it applied; that is every
  edit's acknowledgement, after which the main loop releases what a swap replaced. At most
  `SONG_INFLIGHT` (12) edits are in flight.
- The event ring carries each call's row and note events, with the call's number, from the interrupt
  to the main loop. It is sized for a second, `SONG_EVENT_RING` (256), a power of two, since three
  channels at speed 1 make 150 events a second and more. When the main loop falls behind, the oldest
  events are dropped and counted.
- `song_ctl.c`'s `COMPILER_FENCE` keeps the stores before it ahead of the ones after it. That is
  enough on one core: the interrupt runs either before a store or after it, never beside it, so no
  hardware barrier is needed.

### The shape and its analysis

- The shape is what the analysis makes of the song for the player to follow: everything that decides
  the writes, and the numberings as tables. There are two shape buffers, the one the player follows
  and the one the main loop builds, so the player never reads a shape being written. The main loop
  builds in the free buffer and swaps; a buffer is written again only once the interrupt has applied
  the command that let it go.
- The analysis keeps what it found as it walks (the base: the patterns and instruments in use, the
  table rows reached, the commands, notes and transposes, and which channels hold anything) and
  derives the shape from it. The base only grows (OR-only); the shape narrows only through a fresh
  analysis, sliced in the background, and a swap.
- A live edit can change the shape the packer would give: a new note range, a command class's first
  use, a wave delay or command, a pulse low nybble, or a channel's first non-rest. Widening adds
  what one edit brings in O(1) and says whether the shape must be derived again. The main loop sends
  the wider shape in the same batch as the edit, so the player never plays an edit with a shape that
  lacks it.
- The analysis reads the model with the caller's pending edits on top (a view), because the audio
  interrupt applies them later: widening or derivation must read what the song will be once they are
  applied.
- Once edits stop for `SONG_QUIET_POLLS` (50) polls, a fresh analysis of the song as it is narrows a
  widened shape again. It costs about 70k instructions at worst, more than a main-loop pass has to
  spare, so it runs in slices.
- A derivation runs in slices for an edit that widened the shape, a hand-over that needs the true
  shape, or jam instruments, notes or a draft that need a wider shape; a finished one waits as
  `SONG_DERIVE_DONE` until its shape can go.
- The derivation's phases are instrument (the class, table programs and features), wavecmd (a
  wavetable row that starts another table), wtable, ptable, final (the final numbers, numberings and
  layout), streams (each channel's packed orderlist stream) and end.
- One slice does at most about `SONG_SLICE_UNITS` (200) units of work. A unit is an orderlist entry,
  a pattern row, a table row or step, an instrument (besides its four table walks), a numbering
  entry or a stream byte. 200 was measured in fm1-emu against the main loop's allowance,
  `SONG_SLICE_INSTRUCTIONS` (39,000): 200, not 300, because the shape code is built for size and
  costs more a unit.
- Walking a table program marks the rows it reaches from its pointer and returns the rows it took. A
  pointer onto a jump makes the packer refuse the song; the walk then marks nothing and returns 0.
  The speedtable walk stops at once; the others walk until a row already seen or past the table's
  end.
- With one song packed, init ignores the subtune; with more, the packed subtune index is the song's
  index among the first songs' subtunes, or -1 if the subtune is not packed.
- Two shapes are compatible when they have the same channels, subtune and songs and the same
  encodings (simple pulse, wave delay, wave command): the player's state then reads the same under
  both. Otherwise the main loop hands the player over to one fast-forwarded with the new shape.

### Fast-forward and hand-over

- A fast-forwarded player serves a shape change the player's state cannot follow (the channel count,
  the state encodings) and seeks. The main loop fast-forwards it from the play's start,
  `SONG_FF_CALLS` (6) calls a slice, to a call `SONG_HANDOVER_LEAD` (4) calls ahead of the
  interrupt's, and the interrupt hands over at that call. An armed hand-over waits for its call, or
  is refused when it comes too late.
- The interrupt copies the player word by word, not by a struct assignment, which may become a
  `memcpy` call in flash; chip A then gets the fast-forwarded player's registers. The draft stays
  the interrupt's.
- A wave delay forces a hand-over, because the packer recodes the waveforms and the player's
  wavetable state then reads differently; so does a channel's first note where it held only rests,
  since the packer played two channels (sidou-tests `tests/song_ctl.rs`).

### The next entry queued on the bar

- ORDER's queue is a hand-over armed on a row, not on a call. The main loop starts `song_work.ff`
  at the queued entry, as PLAY from it would (its start bytes from the analysis), and runs it until
  the cursor voice has fetched its row 0 (`FF_QUEUE`, `SONG_FF_CALLS` a slice, given up after
  `SONG_QUEUE_CALLS`). The copy's lead is then the calls to that row's tick 0 (its counter). The
  `SONG_CMD_HANDOVER` carries the bar's rows, the voice and the lead; the interrupt, at each call
  while armed, looks at the playing voice: the calls to its next row's tick 0 (the counter, or the
  reload plus one right after a tick 0) and that row's number (the fetched row, or the row to be
  fetched: after a pattern's last row that is the next pattern's row 0). When the next row starts a
  bar (`row % (4 × rows a beat) == 0`, the end of a pattern included, as LIVE's beat counts) and
  its tick 0 is the lead's calls away, it hands over: the copy's row 0 starts on the very call the
  bar's first row would have, so the beat does not slip. Both players' last calls before the row
  are the gate-off of a hard restart, so the hand-over falls where the song changes notes anyway.
  A lead longer than the playing row (a fast tempo against a long first gate time) hands over
  right after the last tick 0 and starts late by the difference: the one case that slips. It is
  all in calls, so an external MIDI clock, which sets the call period, keeps the timing.
- The interrupt's cost is one test while nothing is armed (as before) and a few loads and a modulo
  a call while a queue waits; the check (`bar_due`) and the copy live in flash, called from
  `song_ctl_call` as the other hand-overs are. RAMTEXT is unchanged; `song_ctl` grows 20 bytes.
- After the jump, the play's start is the queued entry's start bytes and `ff_from` the call its
  copy would have started on, so a later fast-forward (a seek, a widening's hand-over) replays from
  the queued entry and lands where the song is (sidou-tests `tests/song_queue.rs`).
- A second queue while the first is armed sends an empty `SONG_CMD_HANDOVER`, which disarms it
  (or finds it already landed), and the copy is prepared again for the new entry. STOP disarms it
  with the play. While a queue holds the fast-forward player, edits wait (`WAITING`), as they do
  during any fast-forward, and each voice's lock set includes the queued pattern's row 0, so its
  locks apply on the jump's first row.
- ORDER's PLAY decides in `song_view_play` (the screen's top is ORDER), not in `views.c`'s
  `global`: any change to `global` moved its register allocation and added an instruction to every
  input's path, which took the popup's input over its bound (emu-gate `screen.rs`, 256 against
  256).
- Proven in sidou-tests `tests/song_queue.rs` (the landing call against a plain twin, every voice
  equal to PLAY from the entry for 300 calls, the pattern's end first, a second queue, a changed
  call period, STOP, a seek after the jump) and emu-gate `tests/song.rs` (through ORDER's panel on
  the device: the landing call against the host's plain song, the channels against the host's
  PLAY from the entry); the jump by ear is hardware-test §50.

### Voices, audition and load states

- A muted voice's gate goes off, and then its writes are dropped. A voice the keys take gets nothing
  of the song's and the keys' writes stand, with no gate-off written over the keys' note. Back from
  either, the voice gets the song's registers again at the next block. A song starts from a silent
  chip, less the voices the keys hold, whose notes sound on.
- A take holds from the interrupt's next block with no command behind it, so no pass, full ring or
  edit leaves the song a call in which to write over the keys' first note.
- An audition plays jams with the song stopped. Calls run on the frame clock with the sequencer
  held: the voices play instruments, tables and jams, and no row is read. Starting one takes chip A
  as PLAY does. With no song played yet the analysis runs first, then a paused start; an audition
  after a stop, with chip A handed back meanwhile, takes chip A again and leaves the song where it
  stopped.
- An audition of another instrument on a voice still sounding (PRESETS with a key held) waits one
  call with the gate off. Its first call would otherwise open the gate in the call that closed it,
  and the chip would never see the edge that starts the attack. A key let go in that call drops the
  waiting note. An instrument whose notes start legato keeps the gate, as in a song.
- `SONG_LOADING` ends in one of four states: a PLAY command (the song plays), a paused PLAY (an
  audition, no song played yet), chip A taken again for an audition of a stopped song, or chip A
  taken again and then CONTINUE.
- A chip swapped in by a profile change gets the player's registers before it renders, and on a
  locked row also the row's locked cutoff and pulse.

### Wavetable draft

- TABLE's ARP helper is heard before it is written: on one channel the wavetable rows read as the
  draft's (`GT2_DRAFT_ROWS`, 10), and a jammed note starts the wave program. The draft is word
  aligned wherever it lives, because the interrupt copies it in words and the FM-1 faults on a
  misaligned word access. The shape widens for the draft's delays and notes before the next jam.
- The draft's needs are tracked in bits: a delay, a relative note, a note of 20 or more (the shape's
  notes count from 0) and the highest relative note. A fresh analysis reads the draft's rows and
  covers what they need; a draft wider than the shape sets a flag, and the shape is derived again
  before the next jam.
- A turn is heard on a note the draft started (`gt2_channel.drafted`) while its gate is on. In HOLD
  the wave program has ended, so nothing would read the new rows: the voice goes back to the row
  the turn changed, its delay already spent, and the player's own code plays on from there. With no
  pitch changed that is the last row, which also leads into a loop just set. The main loop finds
  the changed row, the interrupt only takes it. The waveform is set directly, because only the
  first row carries it at speeds over 1.

### Parameter locks and chance

- The interrupt never reads the extension area. Instead, at each row a channel starts, the main loop
  resolves the filter and pulse locks the channel's next row may have (the pattern's next row, or at
  its end row 0 of the pattern again and of the orderlist's next) into a small table and publishes
  it by an index flip.
- At a row's start the interrupt takes the entries whose row it is, and after each of the row's
  calls writes the locked registers over the player's, leaving the player's own state and shadow
  untouched, until a row without locks starts.
- The table holds `SONG_ROW_LOCKS` (12) entries: at a pattern's last row the look-ahead holds row 0
  of the pattern and of the next, each with up to one lock of each of the five filter and pulse
  parameters and its chance. A row holds one lock a parameter; undo's restored locks are the cut
  row's, which the model then has none of.
- A held STEP step plays n locks (`SONG_HELD_LOCKS`, 5 at most) over the player's after each call,
  whatever its rows lock, until a call with n 0. The locks are pinned while held.
- Per-step chance (`SONG_LOCK_CHANCE`) is rolled by the main loop for the steps a channel may read
  next, as it resolves the locks, and it tells the player the ones that lose; a pattern's end may
  lead to two rows. The seed is the app's (the time at PLAY), and the roll's count restarts at each
  PLAY.

### Digi drums

- A note whose instrument the DIGI chunk marks starts a built-in sample at the call's sample
  (decision record 0009). One sample plays at a time, as the C64's one volume register allows, so a
  hit cuts the last. A muted voice, or one the keys hold, plays none.
- The codes play as the 6581's volume DAC makes them: `(code - 8) * SONG_DIGI_LEVEL` (875 int16 LSBs
  a code step), each held `SONG_DIGI_SPAN` (5) samples (about 8,824 Hz), added to the output after
  the tail gate and clamped to int16. The 8580 gets the 6581's level.
- The main loop mutes the voices whose instrument is a digi drum, so the instrument's own sound
  stays off the chip while its sample plays; a note of another instrument unmutes. GoatTracker keeps
  the GT2 part and drops the DIGI chunk, so it plays the instrument's chip sound.
- The built-in samples (core/player/gen/digi.h, `SONG_DIGI_SAMPLES` 4, `SONG_DIGI_BYTES` 2,431) are
  4-bit codes ending at rest (8), under 5,000 codes together (sidou-tests `tests/digi.rs`
  `MAX_SAMPLE_CODES`).
- The DIGI map is the chunk's map for the interrupt, written by the bytes that changed only, so an
  entry the interrupt reads is never 0 on its way to a new value. It is built when play, continue or
  an audition starts and when the extension area's size changes, not every pass, which a MIDI flood
  makes many. It holds 256 entries so any instrument byte indexes it without a test in the
  interrupt. A song with no digi drum skips the events: a few loads a pass.

### The player's budgets

- emu-gate `tests/song.rs` `the_players_worst_block_fits_its_budget` gates the worst block against
  `PLAYER_WORST_BLOCK` (60 instructions a sample, common/budgets.rs). Its benches run each in its
  own fm1-emu: every example song and subtune at multispeed 1 and 4 for `BUDGET_CALLS` (3,000) calls
  (a call every 880 / multispeed samples), each first subtune locked (five locks a row, filter and
  pulse, up to `SONG_LOCKS_MAX`) and chanced (a 50 % chance on as many rows), and the
  `GENERATED_SEEDS` (40) generated songs that are within the device's caps; `SONG_EDITS_PER_BLOCK`
  name-cell edits every block, swaps on a quarter of the runs (`SWAPS_EVERY`; they cost less). A
  measured run was 193 benches.
- The benches spread over every core and their results are taken in order, so the maxima and the
  worst's name are a sequential run's: 14 minutes on one core, under 4 on ten (measured).
- The isolated row-apply cost (eight row-delta applies,
  `real_row_delta_accounting_is_included_in_the_interrupt_cost`) is added to the worst block.
  `SONG_FF_CALLS` calls at the worst must fit `SONG_SLICE_INSTRUCTIONS`.
- The song player and the 6502 never run together, so the 6502's headroom is what `AUDIO_TARGET`
  leaves after two chips at their worst, the tap, the ISR, the slots' worst switching block and the
  player.
- A pass that runs a slice of the song's analysis or fast-forward (`song_ctl_poll`, never in a pass
  that ran a chip preparation's slice: platform/fm1/audio.c `audio_song_poll`) and the busiest
  view's work still fit `POLL_INSTRUCTIONS`; emu-gate `tests/song.rs` measures the slices against
  `SONG_SLICE_INSTRUCTIONS`.

### Tests: the player in the audio interrupt (sidou-tests `tests/song_ctl.rs`)

- song_ctl.rs runs the player in the audio interrupt on the host: the shape's analysis in slices
  (the same shape as at once, for every example and a hundred generated songs), the frame clock, the
  transport's commands, and edits while a song plays.
- The call period is gt2reloc's CIA timer, exact: q + r / den == cycles × 24e6 / (clock × 544). The
  transport plays what `gt2_play_init`'s player plays, call for call, every call at floor(k ×
  samples a call) from the play's block.
- `edit_case`: from the call after every edit has reached the interrupt (and, when the shape's
  change is one the state cannot follow, from the hand-over), the reference is a player started on
  the edited song and fast-forwarded to the same call; once quiet, a fresh analysis of the edited
  song is the shape the player ends on. `edit_song`'s pattern 1 is read by nothing before call 90.
- The widening cases are AD and tempo commands never used before, a new instrument's wavetable
  program with a calculated speed, a new orderlist entry naming a new pattern.
- More edits than the ring and the edits in flight hold each wait and go later; none is lost, and no
  block applies more than `SONG_EDITS_PER_BLOCK`. A rebuild's old copy stays allocated until the
  interrupt has applied its swap.
- The events are the player's, with the call's number; when the main loop does not read them for
  long, the ring keeps the newest and counts the dropped. A multispeed the device cannot play in one
  call a block (past 4) is refused.
- The ARP helper's draft: a jam with the draft sounds call for call as the same jam once the rows
  are in the table, the song's own rows untouched; a turn while the jam holds plays the new step
  within a few calls with no new note; with the song playing, only the draft's channel plays it. The
  note's first call holds the voice's last frequency (the hard restart's).
- `transport::Transport` (sidou-tests src/transport.rs) runs `song_ctl`'s two sides as the device
  does, adding the digi drums after the tail gate as `audio_fill` does. `player_state` compares
  players by their bytes up to the last field (the tail padding is not data), pointers left out.

### Tests: parameter locks (sidou-tests `tests/song_locks.rs`)

- A locked row's register holds the lock's value after each of its calls, the player itself plays as
  without locks, and the song's own value is back at the next row. A put on an existing
  pattern/row/param is a new value, not a new lock. A changed GT2 part fails its CRC, so the locks
  go.
- A LOCK chunk whose CRCs hold but whose records are out of range or out of order is dropped when
  read, by both readers (the block reader and the streamed `gt2_stream` the device loads from the
  store): a filter-mode lock of 8 would set `$D418`'s bit 7 (voice 3 off), and unsorted records hide
  locks from the row search.
- With all five filter and pulse locks on a pattern's last row's look-ahead, row 0 of the pattern
  and of the next, the next pattern's row 0 plays all five (eight slots would drop ROUTE and PULSE).
- Changing a lock in place while a row edit is pending is refused as adding one is, so the value
  never lands on rows about to move. A row that starts while an edit's look-ahead is in flight
  (`lock_edit_seq`) is resolved once it lands, not marked seen and skipped.
- Per-step chance: the roll is seedable, a chance of c plays about c in 100, and streaks that read
  as a pattern are checked (a run of 12 equal rolls is rare at 50 %).
- A held STEP step plays its locks: its audition gives the same registers call for call as the
  sequencer playing the row; while held its locks stay over the rows the song plays, and at its
  release they go from the next call.

### Tests: the player on the device (emu-gate `tests/song.rs`)

- At PLAY the device puts chip B in use at once and the keys' writes reach it at the main-loop
  pass's end, so a host comparison tries the rewrite in the block chip B goes in use and one either
  side.
- A song's own `$D418` writes (volume 15) would override a chip-volume MASTER; MASTER is a gain
  stage after the chips, so the song scales with the pot along the audio taper and at full MASTER is
  the song's own output, which the bit-exact tests compare with.
- The darker-bar checks measure the power above 1.5 kHz (`BRIGHTNESS_HZ`) over 8,192 samples
  (`SPECTRUM_WINDOW`) of the whole mix (the bass and drums are not filtered) in the locked bar's
  middle and two bars on: the locked bar under 0.85 (`DARKER_THAN`) of the unlocked, two bars on
  within 5 %.
- The song-view mute (GLO and the first key) reaches the interrupt within a UI frame (40 ms).

## Song views (STEP, TRACKER, SONG)

### Song editing

- Main-loop edits: completion means applied and released, including the main-loop lock move, not
  just a command acknowledgement. A save must not start while accepted edits await completion; guard
  refusals cannot revoke an edit after ownership has passed to the player.
- A shift's inverse (undo) records only the row it discarded and that row's locks; shift previews
  wait for completion before showing. Row writes may be prepared at once.
- A shift publishes its post-edit lock cache in the same block as the pattern swap: the interrupt
  may start row 1 then and must never see the old row 1's lock.

### Tests: the song editor's races (sidou-tests `tests/app/song_edit.rs`)

- `interrupt_starts_row` provokes the interrupt starting the next row (or another channel's locked
  row) after the editor sent its command but before the commit is visible; the reserved cache is
  rebuilt and another channel's character locks are not delayed.
- Ordinary row shifts may move or discard lock records but never consume the restore capacity
  (`check_restore_serialization`). An order edit waits for the row-sequence refresh even when an
  unrelated voice advances meanwhile and a preceding shape command acknowledges
  (`tests/app/song_order_locks.rs`).
- The pages' fake queue (`tests/app/song_pages.rs`) holds every edit until an explicit
  audio-boundary acknowledgement, which catches any write to the live song that bypasses the
  queue.

### NEW's template

- NEW's song is produced byte by byte (no buffer held): a plain GTS5 stream with one subtune, three
  64-row patterns, a pulse lead and a bass (instruments 1-2), then the SID drum kit (3-10,
  `SONG_IO_KIT`, its table rows first), and the digi drums (11-14, `SONG_IO_DIGI`: kick, snare, clap
  and hat, each a copy of its chip drum). The DIGI chunk marks them.
- The lead and the bass attack at 1 (8 ms), not 0, for the ADSR delay bug at the gate (see "SID drum
  kit"): AD `19` and `12`.

### Generative play (DICE, MUTATE, sweep)

- Each run is ordinary cell writes through the song's editor (`song_edit.h`), one a turn of
  `song_gen_drain`, so each is an edit as any other: the pattern stays plain GT2 data and undo steps
  back a cell at a time.
- What "random" means: `song_mix` of the seed and the row, so the same seed makes the same pattern.
  DICE rolls from a seed mixed with the press's time; `roll_with_seed_at_a_fixed_time` fixes the
  clock so two sessions roll alike.
- DICE by the lane's role (app/song_gen.c). On an ARP lane it writes chords: each hit a note, the
  lane's instrument and GoatTracker's 8XX (wavetable pointer) at one of the song's shared chord
  programs (MAJ, MIN, SUS4, dominant seventh), a chord whose tones are in the lane's scale, the
  seed's pick. The missing programs are written first, once, after the table's last row, through the
  batch writer (TABLE FULL with nothing written when there is no room).
- On a BASS+DRUMS lane: a kick and a snare on the rhythm's strong rows, each going on as the lane's
  instrument (the bass), and the bass between. STRAIGHT and OFFBEAT have a backbeat, 3-3-2 the
  tresillo's kicks, FOUR a kick on every beat, BROKEN a breakbeat. The kit is found by its bytes, NO
  DRUM KIT without it. The role is kept in the SCNE chunk, which firmware without roles reads as
  written.
- A drum over the bass (`gt2_kit_over`, `core/song/gt2_kit.c`) is a plain GoatTracker instrument:
  three wavetable rows of the drum at absolute notes (`GT2_KIT_OVER_FRAMES`), then a jump into the
  bass's own program, so a waveform edit to the bass reaches its drums. Three frames leave half of a
  tempo 6 row to the bass. The rest of the head is the bass's, with two changes: the first frame is
  the test bit, as the kit's, so the drum never sounds the last note's pitch, and an attack
  over 1 is 1, or a pad's drums would be silent. The snare opens on a triangle and not the kit's
  pulse, which a bass without a pulse table would leave silent.
- The pair is found by its bytes, not its name, so it survives a rename and a save, and a lane set to
  one of the pair rolls on the bass under it, not on a drum over a drum. Both instruments go
  through the batch writer in one batch or not at all; with no room the roll uses the plain kit
  (PLAIN KIT) because a full song rolled before the pair existed.
- On an ACID lane (1.8): the notes as on a melodic lane, and on each a SLIDE lock
  (`ACID_SLIDE_PERCENT`, 30, only when the next row is a hit: a slide into a rest glides nowhere)
  and an ACCENT lock (`ACID_ACCENT_PERCENT`, 35), each from its own hash of the row's, so they do
  not follow the note picked. The 303's accent comes on fewer than half its notes and the slide
  on fewer; more and nothing stands out. A row without a hit loses both, so a roll replaces the
  last roll's. The locks are written before the cell, while the editor has nothing pending, and a
  refusal (WAITING, LOCKS FULL) stops the roll as a cell's does. The role comes after BASS+DRUMS
  on PRESETS, the bass roles together.
- The filter sweep writes a C command (FILTER CUTOFF) every `SONG_GEN_SWEEP_EVERY` (2) rows from
  `SONG_GEN_SWEEP_LOW` (0x10) to `SONG_GEN_SWEEP_HIGH` (0xF0) or back, where the row has no command.
- `FROZEN_MELODIC` and `FROZEN_DRUMS` (sidou-tests `tests/app/step_view.rs`) are DICE's rolls with
  seed 7 at the default settings: a song with no DICE chunk, or with the defaults, must keep rolling
  exactly them. `RHYTHM_HIT_PERCENT_AT_MEDIUM` is each place's chance of a hit for the rhythms past
  STRAIGHT (docs/reference/controls.md, "STEP").
- In TRACKER with REC on and the song stopped, ARP alone writes a key off and LFO alone a rest, so
  each waits for EDIT: landing a few ms before EDIT is the same MUTATE (ARP) or undo (LFO) as EDIT
  first, with nothing written. Alone they write when let go, when another control is used, and at
  once while REC records.

### Swing (1.21)

- **The song's swing is GoatTracker's funktempo** (`EXY` speed-table pairs on voice 1's rows),
  not a SIDOU chunk or a live nudge (the owner, 2026-11-17): it is saved in the `.sng` and plays
  the same in GoatTracker, and costs the audio interrupt nothing.
- **The pair's order, measured** (the owner heard nothing on SIDOU LOOP, 2026-11-17): an `E` on
  row r plays row r at the pair's left speed and row r + 1 at its right one (the player's row
  events: `E` with (3, 5) on row 4 of a speed 6 song gives rows of 6, 6, 6, 6, 3, 5, 3, 5 ...).
  The first SWING wrote (short, long) on row 0 from row lengths read off pitch changes, whose first
  change is the player's own `$00` write before row 0; the count was one row off, so the long row
  was taken for row 0 when it was row 1. SHUFFLE at speed 6 played every second sixteenth 4
  frames after the beat instead of 8 (early: a push, not a swing). The pair is (long, short).
- **The song's grid decides what swings** (`song_swing.c`, `song_swing_eighths`): funktempo only
  alternates rows, so on a song whose notes sit on every other row each pair of rows adds up to
  the same and the notes do not move. Measured on SIDOU LOOP (fm1-emu and the host player, the
  bass's onsets from a beat): HARD as the first SWING wrote it moved only row 13's note (6 to 3
  frames after row 12), the offbeat eighth stayed 12 frames after the beat at every level. Swing
  is per subdivision, so SIDOU swings eighths when a song plays eighths: rows 0 and 1 of each
  beat long, 2 and 3 short, so the offbeat eighth is 2 x the long speed after the beat (12, 14,
  16, 18 frames at speed 6) and the sixteenths in between move with it. GoatTracker cannot
  alternate every two rows, so the eighths are written as an `E` on rows 1 (long, short) and 3
  (short, long) of each beat; each pair still adds up to the tempo's two speeds, so the BPM shown
  (the playing pair's average) and the MIDI clock stay. The song plays eighths when its odd rows
  hold fewer than half as many notes as the beats' offbeat rows (rows 2, 6, 10 ...), counted over
  the patterns its order lists play: SIDOU LOOP has 7 against 35 (16th fills at bar ends), the
  sidou-song/1 example GROOVE 3 against 7, a line of sixteenth hats 8 or more against 4. A
  sixteenth song swings its sixteenths: an `E` (long, short) on every even row.
- **On every row it needs, in every voice-1 pattern**, not only the first row: a change is heard
  within two rows wherever the song plays, and a song started from a later order position
  swings (one `E` on the first row is read only when voice 1 passes it, once a loop: 7.7 s on
  SIDOU LOOP, and never from another position). An even row with another command, or with an
  `E` whose pair adds up to another tempo (a per-pattern swing of TRACKER's own), keeps it and is
  skipped: the rows around it still swing. Row 0 of voice 1's first pattern carries the
  (long, short) pair in both grids, so it still holds the song's tempo and level as before (a
  first row with another command refuses: `ROW HAS A COMMAND`; `FXX` there becomes the
  funktempo at its speed); STRAIGHT clears the swing's commands and leaves that row's even pair,
  or no command at speed 6.
- **Live**: the cells are written through the editor one a step from the playing order position
  and row on, so the next beats swing first (40 ms a cell in fm1-emu, the speed table's new rows
  first: the first cell lands about 340 ms after the turn; the offbeat moves within two beats at
  SIDOU LOOP's 125 BPM). A cleared `E` cannot undo the funktempo the player already took, so
  STRAIGHT also sends the even pair to the playing song (`SONG_CMD_FUNKTEMPO`, two bytes in the
  interrupt's command switch), at the start and again once the cells are clear. The writes have
  their own state (`swing_writing`), beside DICE's and EUCLID's runs, so a HITS turn while the
  swing is written lands, and leaving STEP does not cut it short.
- **The levels** (`app/song_tempo.h`): the long row is the sum of the pair times 7, 8 or 9
  twelfths, rounded to the nearest frame with a half rounded down (towards straight: speed 3's
  LIGHT would be 3.5 frames and is 3, STRAIGHT's own, so it is refused rather than written as
  SHUFFLE's 4); STRAIGHT is the pair's halves, the larger one right (the converter's `a, a + 1`).
  A level is given when its long row is longer than the level below's and its short row at least
  2 frames: a funktempo speed of 1 reloads the row counter at once in the player (`exec_channel`,
  `funktempo - 1` is 0) and is not a row of one frame. The popup says `NO LIGHT` for one that is
  not given and the song keeps the last given level; the wanted level is kept while SCL is held,
  so a turn goes past a refused level.
- **Writing it**: the speed table's missing pairs first through the batch writer after the
  table's last row, then the cells (a failed row writes no cell). A turn only keeps the wanted
  level (`swing_due`) and the frame's drain writes it, so the detents of one quick turn are one
  level and the knob's input stays at about 1,000 instructions. The rows a slower turn passes
  through stay in the speed table unused: finding whether a row is referenced (instrument
  vibrato, `1`-`4` commands in any pattern) would cost flash for 3 rows of 255 at most per tempo.
  The image grew 1,168 bytes (554,916 of the 579,516 ceiling).
- **The control** is K1 on STEP's [GROOVE page](#the-groove-page-121) (it was EDIT + SCL held +
  ALGORITHM in STEP and TRACKER, which the owner found tedious on the device, 2026-11-17).
  TRACKER has no swing control; its header shows the level, as STEP's does, in the song views'
  shared `song_view_tempo`.

### Ratchets (1.21)

- **A copy of the instrument, not a player feature** (the owner, 2026-11-17): the cell's
  instrument becomes a copy whose wave table retriggers, so the song is GoatTracker data and
  plays the same there; nothing in the audio interrupt. `app/song_ratchet.c` holds the song-data
  side (the program, recognising a copy and its base, finding a shared one), `step_view.c` the
  edits (the copy's rows and bytes through the batch writer, then the cell once they landed, as
  swing's row and cell).
- **The frames**: a retrigger is a frame with the gate off then one with it on, so a hit is at
  least 2 frames: hits `row frames / count` apart. A ratchet the row cannot give is refused in the
  popup (`NO x4`); at speed 6 that is x4, so x4 needs speed 8. The row is the song's shorter
  speed (`song_gen_row_frames`: the first row's funktempo, or speed 6), so a swung song's short
  rows hold every hit. Measured on the player: the instrument's own first frame (`firstwave`) is
  frame 0 and the wave program starts at frame 1, and GoatTracker clears the gate `gatetimer`
  frames before the next note (or key off, which a staccato lane writes). With the base's
  firstwave (often `09`, the test bit) and its gatetimer of 2, x3 at speed 6 lost its last hit; so
  the copy's firstwave is the program's first waveform (the first hit sounds at frame 0) and its
  gatetimer is at most 1 (the high bits, no hard restart and no gate-off, kept). Then the last
  hit, `(count - 1) * hit` frames in, always has a frame before the gate clears.
- **The program**: before each later hit, a delay row (`hit - 3`, which holds `hit - 2` frames:
  a delay row `n` takes `n + 1` frames in the player), the waveform with the gate bit cleared and
  the waveform again, each with the first row's note; then a jump to the instrument's own
  program, which the last hit plays from its start (a drum's sweep plays on the last hit; the
  earlier hits are its first waveform). At most 3 rows a hit, 10 in all.
- **Shared and recognised by their bytes**: a copy is an instrument with the base's envelope,
  pulse, filter and vibrato bytes whose program is the one the base, count and row length make
  (`song_ratchet_copy`); a step's count is read from its instrument's program
  (`song_ratchet_count`: gate-off, gate-on pairs then a jump that is not 0, so a sound whose
  program gates off and stops is not a ratchet) and its base is the instrument the jump goes to
  with the same sound. No chunk: GoatTracker and the site see an ordinary instrument, named
  after the base (`LEAD x2`). A copy no step uses is left in the song (finding every reference
  costs a scan of the patterns each edit), ready to be shared again.
- **The ticks** are three glyphs (`TICK2`-`TICK4`, `DD`-`DF`) on the step's notch row, yellow,
  over the lock notch: a ratchet is the step's most visible lock.

### Euclid lanes (1.21)

- **The hits are written as real steps** (`SONG_GEN_EUCLID`, a run of `song_gen.c` as DICE's):
  row by row, a row whose note state differs from the rhythm's is toggled as a step key toggles it
  (the lane's root and instrument, the gate's key offs); a hit that has a note keeps it. So locks
  stay on their rows and apply when a hit lands there, the pattern stays GoatTracker data, and
  undo steps back a cell. Not a play-time mask: that would put SIDOU-only behaviour in the player
  and GoatTracker would play another rhythm.
- **Bjorklund** (`song_gen_bjorklund`): the groups algorithm, `1` and `0` groups paired while
  more than one remainder group is left. Its rhythms start on a hit and are Toussaint's for
  E(3,8), E(5,8), E(7,16), E(5,12), E(5,16); where an implementation differs only by rotation
  (E(4,7) `x.x.x.x` here), Bjorklund's own grouping is kept and ROTATE turns it. Three 128-byte
  buffers on the main loop's stack (8 KiB, half its deepest use).
- **Over the lane's whole length** (its pattern's rows, as the spec's "0 to the lane's length"),
  not a 16-step page: an 8- or 16-row pattern gives the classic rhythms, a 64-row one a sparse
  spread. HITS clamps to 0 and the length, ROTATE wraps.
- **Controls**: K2 and K3 on the GROOVE page (they were FX held + K1 / K2, off FX + LFO). HITS and
  ROTATE live in RAM per lane like the DICE roots, so a song needs no new chunk; the steps carry
  the rhythm. **No on and off**: the old off only hid the `EUCLID h/n ROT r` line under the HELD
  STEP frame, since a lane was never played differently; the GROOVE page always shows HITS and
  ROTATE, so the mode, its flag and its line went. HITS turned to 0 is E(0, n), the lane's notes
  taken away, not an off.

### The GROOVE page (1.21)

- **Why a page** (the owner, 2026-11-17): on the device, "holding EDIT + SCL (or any two buttons)
  and turning ALGORITHM is incredibly tedious". Swing, HITS, ROTATE and RATCHET each moved to a
  knob of their own on a STEP page with no held keys, and the chords went (EDIT + SCL held +
  ALGORITHM in STEP and TRACKER, FX held + K1 / K2, FX + LFO, a held step + EDIT + ALGORITHM), so
  each control has one meaning: a held step + ALGORITHM is its chance, EDIT or not, as before 1.21.
- **Reached as STEP's pages are**: ALGORITHM, one more page after the pattern's last, `G` on the
  header's PAGE row (no new gesture). A turn that would go past the last page opens it from the
  page shown, so a 4-page pattern reaches it from page 4 or with a big turn from anywhere. While
  the song plays the pages follow the playing step and ALGORITHM did nothing; there a clockwise
  turn opens GROOVE on the playing page and counter-clockwise goes back to following. STEP's
  `enter` closes it, so SEQ or HOME and back is the pattern's pages again.
- **Keys pick, they toggle nothing**: on GROOVE a step key picks the step K4 ratchets (shown in
  the frame's title, `V1 STEP 5`, lit on the lanes and the pads) and neither toggles nor sounds:
  tapping round to compare ratchets must not change the pattern, and a key there is not a held
  step either (no locks, no chance). The lanes show the picked step's page; the page opens with
  the pick on the page it came from, keeping its place in the 16, and **PRESETS moves the pick
  through the whole lane** (`STEP 22/64`): with ALGORITHM taken by the pages, it is the one free
  encoder that reaches a step on another page without a chord (the lane's instrument, PRESETS'
  meaning on the other pages, matters to the pattern's pages' toggles, not to GROOVE). Back on the
  pattern's pages, ALGORITHM lands on the picked step's page.
- **K1-K4 are the page's with EDIT held too**, as TRACKER's with REC: a page whose four knobs each
  have one job does not hand them to the effect slot when EDIT is down. SCL held is still DICE's
  frame (its K1-K4 and roll), as on the other pages.
- **The frame**: the four knob cells of the HELD STEP frame's layout (`knob_top`, `knob_foot`
  shared), each name lit, a bar and the value (`STRT`/`LITE`/`SHUF`/`HARD`, the header's short
  tags; HITS and ROTATE as numbers, the length is the header's `STEPS`; the ratchet `OFF`, `x2`,
  or `---` on a rest). The look's existing bytes carry it (the groove flag beside the swing in
  the lower zone's, the page's top bit in the head's, the picked step in the held step's), so
  `STEP_VIEW_LOOK` stays 56. A pattern of 113-128 rows has eight page digits, so `G` takes the
  length's column and the length loses its ` STEPS` word.
- **Costs** (fm1-emu, `screen.rs`): opening the page 17.7k instructions a frame and 132 cells at
  most, a pick 16.3k and 84, back to the pattern 18.2k, all under STEP's change budget of 19.9k;
  playing tempo 3 on GROOVE 11.1k a frame. The inputs: K1 989, K2 1,975, K3 1,537, K4 3,433 (the
  ratchet's copy batched in the input when the editor is free),
  PRESETS 581, a key 84 (STEP's 3,900). Swing and Euclid write in the frame's drain, not the
  input: STEP's `input` drains only its own queue on entry (`drain_with(..., 0)`), so a second
  detent of HITS no longer runs the first's row writes inside `ui_encoder`. A HITS turn rewrites
  the lane over the next frames as DICE does (a run of `song_gen.c`, one row a step); its frames
  are not held to the per-frame change budget, which the page's own drawing is.
- **A knob after another within the popup's second** redraws the whole popup (a new name, a new
  scale) in the frame the page changes too: K2 then K1 measured 229 cells in one frame. The
  popup's cover reserves its rows, not its big glyphs; a held step's K4 then K2 (one of 1.20's
  paths) already reaches 193. Measured, not changed here: the screen's popup accounting is
  shared by every view.

### SONG pages (ORDER, INSTR, TABLE)

- Prospective `edit_guard` requests: `pattern` = subtune/instrument/table, `row` = entry/field/row,
  `cell[0]` = value, `cell[1]` = voice (ORDER) or side (TABLE). RST uses `row == entries`. Storage
  guards must handle these kinds as well as pattern-row requests.
- An empty pattern is published first; only a later acknowledged step can name it (the `auxiliary`
  flag).
- The batch writer (the ARP helper's and LAB's send): runs of instrument bytes and table rows, table
  rows first, then the instrument, so the instrument's pointers never name rows not written yet. It
  writes one differing byte per acknowledged edit through the edit queue; a byte the song already
  has is skipped, and a write the guard refuses ends the batch (the status says why).
- TABLE's ARP helper: an arpeggio as semitone offsets over the played note, written as plain GT2
  wavetable rows. The draft goes to the player (the keys play it) while the helper is open, on the
  voice the keys play; once closed and its rows written, the draft is taken off.
- The ARP helper's rows play in GoatTracker's packed player as the helper says: each step's pitch
  for `speed` ticks, repeating from the loop step or the last held. At 1 tick every row carries the
  waveform and the program ends with a jump to the loop step; slower, the later rows are delays of
  `speed - 1`. Offsets below the note are 7-bit two's complement. One step, and a loop of one, sound
  as a hold, so they need not decode to the same steps (sidou-tests `tests/arp_helper.rs`,
  `tests/app/song_pages.rs`).
- LAB's send: the sound as an instrument, named, its filter on the song views' voice, through the
  batch writer (it works while the song plays). It takes the lowest free instrument. Each program
  goes after its table's last row, or, with EDIT held, over the rows an unedited sent instrument's
  own kept programs had (rows no other instrument points into), the rows they no longer need
  blanked; over one edited since, the programs go after the tables' last rows and its old rows stay.
  A speed row the table has already is shared.

### REC while the song plays

- REC records the note keys and K1/K2 knobs (cutoff and resonance locks) through the editor's cell
  writes and the lock table, as the views' own edits. "SONG FULL" and other refusals toast.
- REC's clock (`song_status`): the call each voice's row began on (`row_call`) and the last call
  made (`now_call`), in the play's count (low 16 bits), and how far toward the next call it is now,
  in 256ths (`now_frac`): where in its row a key pressed now falls.
- The lag: what the player heard lags the render by the output's double buffer, and the key reaches
  the main loop after its debounce: `REC_LAG_SAMPLES` (265 samples, 6.0 ms, platform/fm1/main.c),
  passed in 256ths of a call (`rec_lag`). REC places a key that much earlier: in OFF a key less than
  the lag into a row was played in the row before; in NEAREST the half-way point moves on by the
  lag. A key the lag puts before row 0 goes to the last row of the entry that played before it,
  unless what played before is not certain (the first entry, a play started on this row, a repeat
  between).
- Quantising: `SONG_VIEW_QUANT_NEAREST` (the default) places a key at the nearest row (halfway
  rounds up); `SONG_VIEW_QUANT_OFF` at the row it is in; `SONG_VIEW_QUANT_COUNT` with a bar's
  count-in (four times rows-per-beat), which starts only when a song view shows.
- REC subtracts the entry's transpose so the pattern plays back the pitch heard; a note the
  transpose takes out of C-0..G#7 is refused with NOTE OUT OF RANGE (0xBD..0xBF are REST, KEYOFF and
  KEYON). A key past a repeated pattern's last row goes to row 0 while the player repeats it
  (`song_status.again`), to the next entry on the last pass.
- REC timing on the device (emu-gate `tests/song.rs`): a play starts from a fast-forwarded
  hand-over, so the song's call count does not begin at its first row; the test counts calls from
  the first row the player starts after PLAY. A key lands on the nearest row: a quarter or less
  into a row on that row, three quarters or more on the next (tempo 6: six calls a row).

### STEP

- Two kinds of parameter lock: LOCK (K1 cutoff, K2 resonance, K3 pulse width; with EDIT held K1-K4
  the character, `SONG_LOCK_AGE` to `SONG_LOCK_BLEED`) holds for that row only and lives in the LOCK
  chunk; SET (K4's waveform) is GoatTracker's own `7XY` command on that row, which holds until the
  next waveform change, and is refused where the row's command column is taken.
- A step that needs two rows written (the note and the key off after it) sends the second once the
  first is applied (`follow`).
- K1 turns STEP's cutoff lock 32 a detent (`LOCK_STEP`) from the middle, 1024 (`LOCK_START`): 30
  detents down is 64.
- A STEP-made song plays as GoatTracker's player does, call for call; a SET persists from its row to
  the next bar's note (sidou-tests `tests/app/step_view.rs`).

### TRACKER

- Two modes (`song_view.scroll`, kept with the settings): BAR (default) the rows stand still and the
  bar (dark grey) moves down them; the window is the 8-row page (`TRACKER_VIEW_PAGE`) the bar's row
  is in, with 4 rows of context above it (`TRACKER_VIEW_CONTEXT`), and moves a page at a time.
  SCROLL (GoatTracker's) keeps the bar's row on the window's row 5 (`TRACKER_VIEW_SCROLL_ROW`) and
  moves the rows under it. Every row step can change every row, so at fast tempos the copy lags.
- The row drawing takes the cursor row, the voice's colour and a field to highlight
  (`TRACKER_VIEW_FIELD_*`): an edit cursor on a note, an instrument or a command is the same drawing
  with a field named.
- TRACKER's row 0 is window row 4 (the page starts at row -4): its note and instrument are 2x from
  cell row 11 (each character's top left piece, its character in the grid's `src`), the command
  small on row 12, except on the bar's row, where a command is 2x too (the bar grows from 18 to 21
  columns to hold it; an empty command stays three small dots).
- The quality pass (2.1) asked for the command column, the header's BPM and the footer's
  `ORD xx ROW xx` at 2x; the owner kept the old row layout (gaps between the number, note,
  instrument and command, `PAT 04`, the BPM caption) and asked for the command at 2x on the bar
  only. What the screen costs decided the rest. The playing frame's instructions follow the screen
  windows (one per run of changed cells in a row, about 3.5k instructions each a frame), more than
  the cells: the step of the bar is 4 rows of runs (the old bar's two cell rows, the new one's)
  and the footer's ROW digits. Measured, SIDOU LOOP playing in BAR (bound 26,600): main 25,841; the
  command on the bar 25,866; with the ROW digits at 2x as well 26,911, over the bound, the 2x digits
  being two rows of runs where 1x is one. So the footer keeps `ORD xx ROW xx` at 1x; at 2x it needs
  the bound raised, the owner's call. Tried and dropped: a layout with the fields touching (26.5k:
  windows fewer because the gaps no longer split a page turn's runs, but the fields read as one
  blob), and a bar of three pills (fewer cells a step, but its gaps split every row
  into runs: 6.7 windows a frame).
- `song_view_bpm10` is checked against the formula (sidou-tests `tests/app/song_view.rs`): the CIA
  period for multispeed N is `0x4cc7 / N + 1` on PAL (`0x42c6` on NTSC), 25 Hz is `2 × 0x4cc7 + 1`;
  funktempo's two speeds are summed, so 5 and 7 play as 6. The fake binding (`Fake` in that file)
  plays only once the keys left chip A.

### Transport and keys

- The song views send their mutes to the song's player, or, while a tune has the song's memory, to
  the tune's (`song_view.tune`). GLO's mutes and solos reach the tune while away: voice v of both
  chips for a 2SID tune.
- The mutes and solos belong to the session: `song_view_away` keeps the song's
  (`song_view.song_mutes`) and starts the tune with every voice on, and gives the song its own back
  when the tune ends for good. A tune's GLO edits are about that tune; carried into the song they
  silence voices nobody muted there, as the other state a tune borrows (the transport, the views)
  comes back as it was.
- A song view does not open while the song loads (`song_view_loading`: song_io's STOP, READ and
  VERIFY). The views keep the canvas they had through a streaming load, so a view switched to then
  draws nothing, and the wipe's white edge row stays on each row it passes (white bands for about
  a second of NEW). SEQ and the menu's TRACKER say `LOADING` instead, as over ABOUT's
  tune.
- The keys' notes are live's MIDI notes: GoatTracker's C-0 is MIDI's 12 (`GT2_NOTE0`). A jam note
  that cannot go now is dropped, as a late note is worse than none.

### GLO's boxes on the song views

- LIVE's boxes (M1 M2 M3 S1 S2 S3 at 2x, `live_view_glo_box`, `live_view_glo_attr`) are drawn by
  LIVE into the grid and by STEP, TRACKER and ORDER into the song views' canvas
  (`song_view_glo_foot`): one set of names, colours and column step, two small loops, since the
  two surfaces are not one type. `song_view.glo` is the panel's GLO held or latched, set each
  frame whatever the top view is; each view puts it with the mutes in its look
  (`song_view_glo_look`), so a press or a mute redraws only the foot (TRACKER's
  `ROWS_GLO_BIT` lets the one-bar step do it).
- The foot: rows 27-28 on STEP (the second row of pads: GLO + a key is a mute, no pad), rows 28-29
  on TRACKER and ORDER (TRACKER's command line and position, ORDER's line, give way). INSTR and
  TABLE do not show the mutes and are not changed; the layer works there as everywhere.
- A latch's toast (`GLO LATCHED`) covers the boxes for its 1.5 s: the toast is the louder news.

### The song views' budgets

- A row step in TRACKER sends at most 80 cells (`ROW_STEP_CELLS_MAX`, 73 measured; sidou-tests
  `tests/app/song_view.rs`) and a bar step 104 (`BAR_STEP_CELLS_MAX`, 95 measured: its two rows at
  2x, the strips and the position; `tests/app/tracker_view.rs`), each about 10 % above the
  measurement. A page turn is spread over frames, each within `SONG_VIEW_FRAME_CELLS` (200).
- TRACKER idle composes nothing. The header and the heads are built again when they change (REC, the
  meters), the rows when the window, the bar, a pattern or a mute does (a row step: the build reads
  25 rows of three patterns), and only the rows built are compared and copied.
- Measured with SIDOU LOOP and bounded at most 10 % over (emu-gate `tests/screen.rs`): idle 7.2k
  instructions a frame (the song pages' idle frames, 6.7k, share the bound), REC on 9.2k (26 cells
  at most), playing in BAR 24.2k (158 cells, 13.8 ms of SPI), GLO and a key 9.0k:
  `TRACKER_IDLE_PER_FRAME` 7,900, `TRACKER_CHANGE_PER_FRAME` 10,100, `TRACKER_PLAYING_PER_FRAME`
  26,600. `TRACKER_WORST_POLL`, 33,000, is 7 % over its busiest user, the song pages' encoder
  redraws (INSTR's PRESETS, 30,744).
- The playing measurement turns REC off first. The song plays on under REC (its calls go on).
- The inputs (`ui_buttons` for SEQ, REC and PLAY; GLO's key goes through the note keys' pass,
  `ui_note_keys` being inlined into `input_poll`'s caller, so only its pass is measured) and the
  busiest pass after each: SEQ from LIVE 3.5k (the push: the wipe's set-up over LIVE's overlays) and
  a pass of 45.1k (the wipe's first frame: the whole canvas built and copied); PLAY 2.0k
  (`song_ctl_play`) and 24.1k; SEQ in TRACKER and REC 0.4k and 22.8k to 34.9k; GLO's key 26.5k.
  `TRACKER_INPUT` 4,600, `TRACKER_PASS` 55,000.
- STEP is bounded about 10 % over its measurement (docs/art/README.md, "STEP"). The step keys go
  through the note keys' pass, so only their pass is measured.
- The playing runs, 30 s each, use SIDOU LOOP (tempo 6) and a tempo 3 song (a row every 3 calls, 251
  BPM: every voice a note on every row of a 64-row pattern), in BAR and SCROLL (the views' TRACKER
  ROWS, set in RAM; the menu's path is the host tests'). Measured (docs/art/README.md, "TRACKER"):
  SIDOU LOOP in BAR 27.6k instructions a frame, 129 cells at most, no frame at the cap; in SCROLL
  51.0k, 256 frames at the cap; the tempo 3 song in BAR 49.8k (38 frames at the cap: page turns), in
  SCROLL 89.9k; busiest `ui_poll` 38.4k. BAR keeps every frame within `SONG_VIEW_FRAME_CELLS` and
  the SPI budget; SCROLL holds to the cells as well, and what does not fit waits (the frames cut
  short, `song_view.held`: its lag). Bounds: `TRACKER_BAR_PER_FRAME` 55,000,
  `TRACKER_SCROLL_PER_FRAME` 99,000, `TRACKER_PLAY_WORST_POLL` 42,000.
- A tracker compaction makes at most two moves a block, with a preparation and an acknowledgement
  poll each, so it completes within 4 frames a block and 4 more.
- Every view's `ui_poll` and input bounds are checked against `POLL_INSTRUCTIONS` at compile time: a
  compose that grows past it fails there, not as a late note somewhere else.

### PUNCH (2.0)

- 2.1: FX is PUNCH wherever the song is in charge, so on LIVE too while a song plays
  (`song_in_charge` in `views_buttons`); stopped, LIVE's FX is LAB's FX page as before, and PUNCH
  opened over LIVE goes back to LIVE with HOME.
- The design the owner agreed on 2026-11-18 (docs/plans/2026-11-18-punch-design.md, option A): a
  page whose note keys 1-6 are held pads, opened by FX on a song view, so no gesture needs two
  held buttons and the pads are the keys GLO's layer already names 1-6. FX is free on the song
  views but for STEP's held step (SLIDE stays) and INSTR, where it pulled the instrument into LAB
  at FX: ENV and LFO still pull, and FX is PUNCH there as everywhere in the song (one rule beats a
  third way into LAB). The other keys are quieted (no note, no jam, no record) and GLO + a pad key
  is the pad, since the page owns the keys.
- Nothing is written into the song, the sound or the settings: each pad overrides on the way out
  (chip A's mute, the lock overrides, the FX slot's registers, chip A's wanted profile) and lets go
  to what is underneath. `song_ctl_punch` takes the four player pads in one command (a
  `SONG_CMD_MUTE` marked as PUNCH's, so the interrupt's switch keeps its cases), the transport's
  `punch` hook the six; a refused command (a full ring) is
  sent again on the next frame, as the mutes are.
- **MUTE** is chip A's voice mute at the output (`sid_set_mute`), not the song's gate-off mute:
  the envelopes, registers and timing run on, so the voices come back where they are, with no new
  attack. A digi drum is added after the chip: the press stops the one playing and the block's
  end starts none while muted (one test a call, nothing a sample). The 6581's DC settles over about 70 ms after the mute,
  under 2 % of full scale.
- **FILTER SLAM** and **PITCH DIVE** are overrides in `song_lock_apply`, after the locks and the
  slide, so they compose with the song's own writes and the locks: the registers the song wrote
  stay in its shadow, the overridden ones are written each call, and `lock_regs` writes the
  shadow's value back at the first call after the release (within a frame). SLAM routes all three
  voices into the low pass so that a song that never filters hears it; its volume nibble is kept.
- PITCH DIVE is linear in frequency (a tape slowing to half speed), 32 steps over 0.5 s counted in
  samples from the press, so it takes as long at every multispeed; linear needs no table (an
  exponential one was 66 bytes of RAM the region's floor could not spare).
- **STUTTER** needs no audio buffer. At the press the interrupt copies the player into
  `song_work.ff` (the fast-forward player, idle: the press is refused while a seek, a widening or a
  hand-over has it) and arms the existing hand-over at the press's call plus a beat, re-armed a
  beat later each time it lands: the player's frames of the beat repeat, rows, tables and events.
  The interrupt's call count runs on, so at the release the main loop fast-forwards the copy from
  the press's call (`FF_RESUME`: the active shape, chasing the interrupt `SONG_HANDOVER_LEAD`
  calls ahead) and the hand-over lands at the exact call: the song is where it would have been
  (sidou-tests `tests/song_punch.rs` against a plain twin, emu-gate `tests/punch.rs` against the
  host's player at the same call). A beat is the MIDI page's rows a beat at the song's speeds
  (`(speed 1 + speed 2) / 2` calls a row) from the press, not quantised to the bar: it starts at
  once and stays in step with the song's rows. Stopping the song cancels it (no hand-over wanted).
- **ECHO THROW** opens a **send** on the FX slot (`sid_slots.send`, 1.0 unless thrown, set by the
  pseudo-register `LIVE_REG_FX_SEND`, 0xB5, through the register ring): the steady DELAY and
  PING-PONG loops feed the delay `mono * send`. A send of 1.0 changes no sample (the goldens). The
  throw keeps the player's own delay and its time and damping, or takes DELAY at its defaults, at
  feedback 96 and mix 72; the release closes the send and the echoes ring for
  `PUNCH_ECHO_TAIL_MS` (4 s) before the slot gets the sound's own values back (`app/punch_echo.c`,
  ticked with the keys' tick). The LIVE sound's slot values are never touched.
- **CHIP SWAP** is `keys_route`'s want for chip A with the profile replaced by the other model's
  default (`sid_chip_default`: 6581 R4AR, 8580 R5), the character and expert settings the song's.
  The swap and the return are the prepared chip and its reset that SID MODEL already uses.
- The page (`app/punch_view.c`) draws the whole screen each compose (the grid sends only changed
  cells) and moves the pads' look towards the held pads within `PUNCH_VIEW_FRAME_CELLS` (200): all
  six changing at once take a second frame. Measured on the device (emu-gate `tests/screen.rs`):
  176 cells at most a frame (PLAY and stop), every pad 160.
- `song_punch` runs once a command, from flash (`FRAME_RATE_IN_FLASH`), called through `SIDOU_FAR`
  from `song_apply`; RAMTEXT grew 176 bytes (45,024 to 45,200 of 49,152), the image about 2.7 KB
  (20,952 under 1.8's ceiling).
- RAM: the page's and ECHO THROW's state live in NOINIT (`.noinit.punch`, set up when the views
  and the echo start; a thread-local on the host so parallel tests keep their own), so the RAM
  region pays only `song_ctl`'s 10 bytes, bought back: `song_ctl`'s `edit_cells` and `edit_swaps`
  exist only under `SIDOU_REG_RING_RACE_HOOK` (the host's race tests read them), the unread
  `narrowed` counter is gone, the stutter's release sequence is `ff_seq` (idle until then) and
  `stutter_len` is 16 bits in the struct's tail. The RAM region keeps 5,272 bytes on one core
  (5,256 before) and 5,128 with `SIDOU_CPU2` (main's 5,128); the floor is 5,120.
- The player's slice bound left one instruction (`SONG_FF_CALLS` worst calls 6,499 of 6,500), so
  `song_lock_apply` copies the shadow in words (`shadow` and the copy 4-aligned) instead of
  bytes, which pays for PUNCH's test in the call and more: 6,405 now. The main loop's idle passes
  carry nothing of PUNCH (the keys are read from the panel's quiet keys each frame, FX inside the
  LAB buttons' test), so the CC floods' main-loop rate stays under its bound (`midi.rs`).
- Budgets on the device (emu-gate): the player's worst block with every player pad held and a beat
  of 24 calls looping, 44.1 instructions a sample (`PLAYER_WORST_BLOCK` 60; 45.4 with no pad, the
  same benches: the loop-back is a hand-over, cheaper than the rows it repeats); a digi drum 9.47
  a sample (9.5). The audio interrupt with the song on chip A and chip B at its worst: 1,045.7 a
  sample, 1,169.6 with every pad held on one core; chip B on core 1, core 0's 660.4 and 786.1
  (`AUDIO_TARGET` 2,700). ECHO THROW's delay accounts for the rise (+187: the FX slot running; the
  send costs DELAY and PING-PONG 1.1 a sample), the other pads none measurable.

### STEP's copy and paste

- ENV and LFO were free on STEP with no step held (ENV did nothing, LFO only waited as the
  other half of the undo chord), so the clipboard takes them: ENV copies the shown lane's page,
  LFO pastes it. Both wait on the button's release as SCL and ARP do (`screen_lone`). A step
  held, EDIT down or GROOVE shown leave both buttons as they were (accent, clear, SWEEP, undo).
  A first version also copied the whole pattern on an ENV hold and pasted it with its length;
  the owner judged that too much to learn, so it went: no hold timing, no pattern paste, no
  `song_edit_resize` (the editor is as it was), and the buffers are one page.
- The clipboard is one page: 16 rows (4 bytes each) and the lock records of those rows (5 bytes
  each, the row stored relative to the copy). Locks cap at 64, not the song's 512: the clipboard
  and the undo copy each hold 388 bytes, 788 together with the header, in `.noinit.step_clip`
  (NOINIT, not the RAM region, whose floor is 5,120). The pattern-sized version held 2,008, so
  NOINIT has 1,220 bytes more free (3,500, from 2,280); the code shrank by 464 bytes of flash
  (`step_clip.c` is 1,488, built at `-Oz` like `step_view.c`). A page with more locks is
  refused (`TOO MANY LOCKS`) instead of copied cut. 64 is 4 locks on every step; a step with
  all of K1-K3, slide and accent has 5, and is the case the refusal test builds. NOINIT starts
  as power-on garbage, so a magic word says whether it was ever set up; a reset keeps the
  clipboard and a power cycle loses it, as designed.
- The paste goes through `song_edit_row`, one row a frame (the editor has one edit in flight;
  rows equal to what is there are skipped). The locks are written last, with the editor idle:
  every lock on the target rows removed, then the copy's put back, through the same
  `song_lock_*` calls a held step uses. A target that ends before the page does (a pattern of
  24 rows, pasted on its second page) takes the rows that exist, toast `PASTED 8 STEPS`. The
  dirty mark, the save and the player's view of the pattern are those of any edit.
- The undo is not the editor's single record. That record is one row and its locks, and one
  edit in flight; a paste is a run of edits. Instead the paste first copies what it will
  replace (the page's rows and locks) into the second buffer and the same engine runs it back
  for EDIT+LFO. It stands while the editor's `revision` is the one the paste left: any edit made
  after it (a toggle, a knob row) bumps it and EDIT+LFO is the editor's own undo again, so one
  gesture never reaches past a newer edit. Undoing a paste clears the editor's record, so a
  second press does nothing instead of undoing something older. There is no redo of a paste.
  Locks changed straight on the song (a knob on a held step) do not bump the revision; an undo
  after one puts back the locks the paste saw.
- The paste job is driven from `views_frame` (`step_view_run`), not from STEP's input or draw, so
  it runs to the end whichever view is on top, and EDIT+LFO undoes it once STEP is back (the undo
  waits on the editor's revision, not on the view). It takes one edit a frame, at most 16 (0.6 s
  at the 40 ms frame); rows equal to what is there cost no frame.
- The toast says what happened (as SLIDE ON does), not a popup: the popup rule is for an
  encoder that changes a value; these are button actions.
- STEP's help card holds 16 lines and the completeness test wants SEQ, SAVE and HOME on it, so
  ENV and LFO (`ENV COPY PAGE`, `LFO PASTE PAGE`) took the two lines of DICE's knobs and root
  (`SCL+K DICE SET`, `SCL+KEY ROOT`); the frame shows those while SCL is held, and the controls
  reference keeps them.

## LIVE

### The register sink

- The live instrument never touches a sid directly. Every register change goes through a sink
  function (`live_sink_fn`), called once per write in the order the writes must happen. On the
  host the sink (`live_sid_sink`) applies them to a sid at once; on the device the sink
  (`reg_ring_sink`) pushes them onto the register ring that the audio interrupt drains, so the
  chip changes only between two rendered blocks.
- Besides SID registers 0x00..0x18 a sink receives pseudo-registers, outside the SID's 5-bit
  address space so sinks can catch them:
  `LIVE_REG_RESET` (0x80, a `sid_model`: re-initialise the chip with that model);
  `LIVE_REG_GATE_RESET` (0x81, 0 or 1: the envelope mode, which `sid_init` turns off);
  `LIVE_REG_CHAR(field)` (0x82..0x86: the character's profile and its four controls, 0..127
  each); `LIVE_REG_CHAR_TICK` (0x87, value 0, once every `live_tick`); `LIVE_REG_EXPERT(field)`
  (0x90.., one per expert override, `SID_EXPERT_COUNT` of them). A sink keeps the character and
  expert settings (`live_char_store`), applies them to every chip a later reset makes, and ramps
  the playing chip towards them at each `LIVE_REG_CHAR_TICK`.
- A model or profile change with a preparer (`live_set_preparer`) waits for the chip the reset
  will swap in: `live_tick` calls the preparer once a tick, a slice of the work each, and sends
  the reset once it says the chip is whole; without one the reset goes at the next tick.
- Live sends the character's settings (the profile, then its four controls, `LIVE_CHAR_FIELDS`)
  before every chip reset, and the envelope mode (`LIVE_REG_GATE_RESET`) right after the reset,
  before any register. The default is instant: the chip's gate reset is on before any gate.
- The character controls are recorded and the tick sends what changed, once, then
  `LIVE_REG_CHAR_TICK` every tick: the sink ramps the chip towards them. No reset and no $17
  write: the stage's commit sets the filter's coefficients.

### The register ring

- The ring (`app/reg_ring.h`) carries every register write from the main loop to the audio
  interrupt, which drains it at the start of each block, so a chip only ever changes between two
  rendered blocks. Single producer, single consumer, one core: the interrupt preempts the main
  loop, never the other way round. Each index is written by one side only; a compiler fence keeps
  an entry's stores before the index store that publishes it. The fence is an empty `asm` with a
  memory clobber (`COMPILER_FENCE`): the pi32v2 compiler lowers `__atomic_signal_fence` to a
  `__sync_synchronize` call that has no implementation there.
- Entries stay private until `reg_ring_commit`, once a pass, so the interrupt sees a pass's writes
  whole or not at all. A full ring never drops a write (a dropped one could leave a gate stuck or
  the wrong model): the sink commits and waits for the consumer, which on the device sleeps until
  the next interrupt. So the producer must never run with interrupts off once the audio runs.
- `REG_RING_SIZE` is 1024 entries, 2 bytes each. The worst main-loop pass is 485
  (`REG_RING_WORST_PASS`): the instrument's 427 on one chip (`REG_RING_LIVE_PASS`), the song's 28
  on the other (`REG_RING_SONG_PASS`) and a move of the keys' 30 (`REG_RING_MOVE_PASS`). The
  instrument's: a model change with its reset, gate reset and registers (27), ALGORITHM (1), a
  preset's registers (25) and the held notes it replays (36: three voices, 12 each), K1-K3 (9),
  two catch-up ticks (30), all 27 note keys pressed and released in the pass (27 × 11 = 297) and two character ticks (2). 27 × 11 bounds the keys
  although a note-on can write 12: the pulse width and the cutoff are stale only after MIDI, a
  preset, a model change or a note of another velocity, and the panel's notes share one velocity.
  The host tests push this pass and check it needs no wait.
- The rest of the ring is MIDI's: the device's MIDI drain (`platform/fm1/midi.c`,
  `MIDI_DRAIN_RESERVE`) takes a message only while the pass's worst case and the message's own
  writes still fit, which takes up to 18 program changes between two blocks where the TRS jack
  delivers 9. A 512-entry ring would leave room for 2, and a flood would overflow the MIDI ring in
  about 150 ms.
- Both chips share one ring, so a pass's writes to A and B stay in order. Bit 6 of an entry's
  register (`REG_RING_CHIP_B`) names chip B (A 0x00..0x18 and 0x80..0x89, B 0x40..0x58 and
  0xC0..0xC9); the effect slots' pseudo-registers 0xA0..0xBF name no chip (one chain on the mix of
  both). The character and expert pseudo-registers never enter the ring: the sink keeps them. The
  drain's own pseudo-registers are `REG_RING_CHARACTER` (0x88: commit a character stage; the sink
  turns each `LIVE_REG_CHAR_TICK` into one) and `REG_RING_MUTE` (0x89: a tune's mutes and solos
  act on the chip, not on its writes; a swap carries the mute to the new sid). Static asserts in
  `app/reg_ring.c` keep these ranges apart.
- The drain dispatches with an `if` chain, not a `switch`: a jump table would be data in flash,
  which the interrupt's SRAM code must not read (`platform/fm1/app.ld`, emu-gate's
  `ram_audio.rs`).
- `sid_write` masks the register to 5 bits: a reset pseudo-register (0x80) would land on 0x00, voice
  1's low frequency, so the drain never passes a pseudo-register to it; unknown ones on chip A
  (0x9f) go to the slots' handler if there is one and are ignored otherwise; chip B's (0xC2..0xC7)
  are dropped, never handed to the slots' handler.

### Chip resets and the spare sid

- Re-initialising a chip costs about 0.5 M instructions with a profile's tables, far more than a
  block allows inside the interrupt and more than a pass's 120k poll allowance
  (`POLL_INSTRUCTIONS`). So there are three sids (`REG_RING_SIDS`), chips A and B and a spare: the
  main loop prepares the spare a slice a tick (`reg_ring_prepare_step`, at most
  `REG_RING_PREPARE_SLICE`, 40,000 instructions, leaving MIDI's drain 12k beside the busiest
  view's 68k pass) while the chips play on, and the drain swaps it in when it reaches the reset
  entry, which live sends once the spare is whole.
- A reset with no preparation waits for the ring to empty and prepares at once. At most one slice
  runs a pass, and a pass that ran one starts no DAC table; requests faster than a preparation
  (about 70 ms) restart it, so the chip swaps once they stop.
- During a preparation another profile restarts it (the newest wins); the same profile with only
  the controls changed goes on (the DACs' setting only until the filter rows are done, slice 7;
  the ramp takes the rest after the swap); back to the chip's own profile drops it with no reset.
  A preparation never starts on a spare still queued to swap.
- One preparation at a time: when A and B ask at the same tick, A's runs and B's runs from the
  tick after A's reset.
- A reset swaps to a chip `sid_init` left authentic; the gate-reset entry after it sets the
  envelope mode on the new chip. Mutes are the chip's: a model change swapping chip A to the spare
  carries them along.
- The staged preparation (`sid_character_prep`) must equal `sid_init` + `sid_character_apply` at
  once, byte for byte (filter tables, coefficients, non-linearity, stage; the DAC tables compared
  by content), for every profile on its own model and the other, in the slices
  `sid_character_prep_slices` says. The 8580's default DACs are built on first use, and a
  preparer's first 8580 preparation spends `SID_DAC_BUILD_STEPS` more slices on them whether done
  or not, so the slice count is the same on the host and the device.
- Chip B is made by its first reset, prepared like any other in the main loop's first ticks: an
  unprepared one would move the boot's timeline.
- A fresh sid's envelopes release from `SID_ENV_POWER_ON`. Chip A renders all the time and plays
  that out at once; chip B renders only while in use, so its release would play under its first
  user's registers (a 150 ms DC decay, a thud before the first note). Each sid made for chip B is
  set to where that release ends before any write (`reg_ring_power_on`), set rather than
  rendered: rendering the release (about 450 samples) took a pass past its instruction budget
  (emu-gate `song_store.rs`). The host reference for chip B plays its power-on the same way.

### The character on a playing chip

- The sink keeps the character's settings and applies them in the main loop, never waiting for
  the interrupt: all at once to the spare before a swap, and to a playing chip a tick at a time
  into one of two stages, which the drain commits at `REG_RING_CHARACTER`. The producer writes a
  stage only while its pending flag is clear and sets the flag before the entry that names it is
  committed; the drain clears it after the copy. With both stages queued the tick waits
  (`character_defers`). Everything the character sets therefore changes at one block boundary, in
  order with the writes around it, and the host's `live_sid_sink`, running the same ramp at the
  same ticks, makes the same chip.
- The ramp (`sid_character_ramp_tick`) takes 32 ticks for age, about 20 for the thump, about 130
  for the bleed and 261 for the DACs (64 tables, each over `SID_DAC_BUILD_STEPS`, 4 ticks). A
  profile is a reset; every reset keeps the controls. Nothing waits for the interrupt, and no
  table a chip plays from changes under it.
- Two ticks in one pass (the main loop catching up) queue both stages; a third before the
  interrupt took either finds neither free and waits a tick (`character_defers`) rather than write
  a queued stage or wait for the interrupt.
- DAC tables: each chip plays one table and a ramp builds into the third, one build at a time, so
  ramps on A and B take turns (172 ticks for one DAC ramp alone, about twice that for two). One
  build's work a pass: the pass that takes the spare starts no ramp DAC table, two catch-up ticks
  run one slice, and a build dropped unplayed does no work.
- A free table is one no chip renders from or will: `free_dac` reads the queued stages first, then
  the chips, because a commit writes the chip's table and then clears the stage's flag; read the
  other way round, a commit between the reads would hide a playing table from both. sidou-tests'
  `reg_ring.rs` provokes that interrupt through `reg_ring_set_race_hook` (built with
  `SIDOU_REG_RING_RACE_HOOK`): a stage naming table A is queued while the chip plays B, and the
  interrupt commits it in the middle of the next tick's `free_dac` choice, which must not be A.
  DACs from 0 to 127 build four tables into dac[0], dac[1], dac[0], dac[1]: the third is queued
  while the chip plays the second, and the fourth is the choice.
- The keys' chip goes first (`reg_ring_set_keys`): a preparation of the other chip is dropped for
  its request, a table the other's ramp builds is taken back, and the other's work yields a pass
  to its own, so the keys' chip changes exactly as one chip alone would. Once the other chip's
  request has waited `REG_RING_YIELD_TICKS` (16) ticks, the keys' ramp finishes the table in hand
  and starts no new one until the other is served, so a DAC sweep on the keys cannot hold chip B's
  preparation off for ever. The test's bound is the yield, a keys' table (4), B's own slices (11)
  and slack.
- Filter tables never change under a chip that renders: age/heat is the stage's `filter_t`, a
  profile's tables are built on the spare, and an expert filter-curve override builds its rows
  into a pair no chip, stage or build holds (`free_filter`), which a stage's commit then points
  the chip at. Only `sid_update_filter` reads them, in the audio interrupt, and each entry is an
  aligned 32-bit store, so even `sid_set_filter_curve` on a playing chip gives an old or a new
  entry, never a torn one. That rests on every register write reaching a chip through the drain
  or from the audio interrupt itself: the song player writes chip A from the same interrupt
  between the drain and the render, and a swap of chip A gives the player its registers again
  through the swap hook (`song_ctl_chip_swapped`) before the block renders. A 6502 on the other
  core must keep to the same, writing only through the ring.

### Tests: the register ring (sidou-tests `tests/app/reg_ring.rs`)

- The reference is `live_sid_sink` writing each register into the chip at once (`DirectSink`);
  the device side (`Device`) runs live through the ring into two chips, the wait callback playing
  the audio interrupt and `block` playing the pass's end (`audio_commit`) and the interrupt at a
  block boundary. `Recorder` counts the character's tick instead of logging it, so register logs
  show only real writes.
- The worst main-loop pass (`REG_RING_WORST_PASS`) follows the device's input order: buttons, note
  keys, encoders, then each tick catch-up after a MASTER reading. It holds the model toggle, the
  slot's next algorithm, the sync lead, MIDI expression and every key pressed and let go within
  the pass. Without the model toggle the pass skips the sink's wait for an empty ring. A worst
  pass is over 200 entries, so twice the ring's size in passes fills it, and nothing is dropped.
- With a keys move in it (sidou-tests `keys_route.rs`), `REG_RING_WORST_PASS` covers a preset (every
  register), the FX button's request, every key down and up, then the move to chip B (gate-offs and
  every register again), with no wait for ring room.
- A song's tick under KEYS A (sidou-tests `demo_song.rs`) has both chips following a setup (chip A
  the song's, chip B the keys'), each `chip_ctl_follow` at its worst (a CHPA with another profile
  and every control, on the tick its preparation ends), plus chip A's character tick: `2 * worst +
  1` entries, within `REG_RING_SONG_PASS`. A keys move has its own share (`REG_RING_MOVE_PASS`).
  Song control puts nothing in the ring: PLAY, the stop's gates and the mute are the interrupt's.
- `every_ring_test_passes_alone` reruns the binary once a test (`--exact`, one thread): the
  default DAC tables (`sid_dac.c`) are process state, and what one test leaves there must never
  change what another measures.

### Pitch and the note table

- Pitch offsets are in 1/8192 semitone (Q13, `LIVE_PITCH_SEMITONE`): a 14-bit pitch bend times
  the range in semitones is exact at every range.
- `live_freq_table` is round(f × 2^24 / 985248) for MIDI notes 0..127, f = 440 × 2^((n − 69) /
  12). Notes above 106 (`NOTE_TOP`) do not fit 16 bits and are folded down by whole octaves.
  `live_freq_top_q4` is notes 95..106 in 1/16ths; `live_freq_fine_q20` is round(2^20 × 2^(j /
  768)) − 2^20 for j = 0..64, 1/64-semitone steps.
- `live_freq_at` returns the frequency register for a note moved by an offset: the table's value
  at offset 0, otherwise interpolated between the last two tables, within 0.6 of the exact value
  at every 1/8192 semitone, never falling and never rising by more than 1 a step (sidou-tests
  `live_freq.rs`).

### Expression

- Controllers (pitch bend, modulation wheel, aftertouch) are recorded when their message arrives
  and applied by `live_tick`; only velocity applies at the note-on. A flood of bends between two
  ticks writes each voice's frequency once.
- The cutoff moves 8 steps per controller value (`CUTOFF_PER_VALUE`, 0..1016), the pulse width 16
  (`PW_PER_VALUE`, 0..2032); a vibrato depth of 127 is 127 × 64 = 8128 / 8192 semitone.
- The bend's offset is (bend − 8192) × range in 1/8192 semitone. A 14-bit step at ±2 semitones is
  0.024 cents, finer than the register's step at every pitch (0.026 cents even at $FFFF, about
  0.39 at C4), so across all 16,384 values at C4 the frequency never falls and moves at most one
  register step (0.44 cents at the bottom, A#3). The top is one 14-bit step short of D4
  (sidou-tests `expression.rs`).
- The vibrato is a triangle LFO starting at 0, up first, stepping at the tick rate: a depth of ±d
  cents at f Hz moves 4 × d × f / 100 cents a tick, 24 cents at 6 Hz and full depth (±99 cents),
  6 cents at a typical ±25. Depth 64 is half a semitone each way.
- With everything moving at once a tick writes three frequencies, three pulse widths and the
  cutoff: 14 register writes at most; with the MASTER reading's volume before it, 15 is a catch-up
  tick's share of `REG_RING_LIVE_PASS` (the character's tick is counted apart).

### Velocity

- The SID has no per-voice VCA: the velocity targets stand in for one. A velocity of 127 sounds as
  OFF does; lower ones lower the target (the sustain level scaled, the filter 8 steps lower per
  velocity below 127, the pulse width narrower towards its nearer edge).
- The panel has no velocity: its keys play 127, which sounds as velocity off on every target
  (full sustain level, pulse width and cutoff).

### Envelope modes

- `LIVE_ENVELOPE_INSTANT` (the default): the rate counter restarts at each gate edge, so the
  attack at a note-on and the release at a note-off take their first step within one rate period
  and 3 chip cycles, whatever the rate before them. An instrument played live wants every note,
  and every note's end, on time.
- `LIVE_ENVELOPE_AUTHENTIC`: the chip's ADSR delay bug, as reSIDfp has it: after a slower rate
  most notes and note-offs wait up to 33 ms (`SID_ENV_LFSR_PERIOD`, 32,767 cycles) for the rate
  counter to come round.
- The test (sidou-tests `live_instrument.rs`), on reSIDfp with SAW LEAD on a 6581: release 6's
  period is 267 cycles (about 12 samples), so 24 phases cover two periods, and release 6 from
  sustain 10 reaches 0 in about 0.6 s, hence a second's render before the retrigger. Decay 9's
  period is 977 cycles, so 44 note-off phases cover it. Instant releases within 13 samples (267 +
  3 cycles after a restarted rate counter); authentic waits when the note-off finds the rate LFSR
  past release 6's position, 710 of 977 phases: 32 of the 44 sampled.
- Gate off and on with no chip cycles between must still latch the attack, and the envelope state
  follows the gate two cycles later, as on the chip (reSIDfp's pipeline).

### Held notes over a preset change

- `live.held` lists the notes held now, oldest first, with their velocities, whoever plays them
  (panel, MIDI). `live_preset_step` replays it, so every view that turns PRESETS behaves alike. The
  voices could not serve as the list: a mono preset or a fourth note forgets notes still held.
- A preset resets the voices, so the replay is a fresh attack. Only as many notes as there are
  voices are replayed, the newest; the arpeggiator takes the whole list on its one voice.
- A program change over MIDI does not replay: a sequencer sends its own notes.
- In the song views a replay is a jam marked `SONG_JAM_AGAIN`: on a sounding voice its gate is off
  for one player call first, or the envelope would not attack again. A plain jam keeps its timing.
- STEP replays the held step on a new note, waveform or accent rather than bending the sounding one:
  a sound that has died away (a drum, a pluck) would show nothing, and a wave program that plays
  fixed pitches cannot be bent. It replays only while the song is stopped.
- A held step's SET travels with its note (`SONG_JAM_WAVE_SHIFT`) and runs as the row's own `7XY`,
  so the audition is the row register for register, wave program included; forcing the waveform on
  the chip would sound unlike the song. A frozen player clears the channel's last command before a
  jam, or a tone portamento left by the song would swallow the attack.
- A held step's ACCENT is not auditioned while the song plays: it would sit on the song's own notes.

### Profiles and presets

- A profile step is a chip reset, like a model change: held notes' gates are written again on the
  new chip so they attack again rather than stop. A profile sets the model, and going back to the
  6581 restores the last 6581 profile asked for.
- Each preset keeps an edit memory (`live_edit`, the sync ratio included; the name is starred); a
  program change (MIDI, settings) loads the factory settings and drops the kept edits.

### K1's cutoff walk

- `live_cutoff_steps`: per chip model (6581, 8580), 65 registers (`LIVE_CUTOFF_STEPS`) rising
  strictly in register and in Hz, from the first one a semitone above the chip's lowest cutoff to
  the highest, spaced evenly in pitch, generated from the firmware's own `sid_cutoff_hz`.
- `live_cutoff_up` and `live_cutoff_down`: per bucket of 32 registers, the first entry above every
  register of the bucket and the last entry below it, so a cutoff the table does not hold (MIDI, a
  preset, the model changed) starts from just before the first entry beyond it in the turn's
  direction.
- From a cutoff off the table (SAW LEAD's 1200, or a MIDI value between entries) the first detent
  lands on the table in the turn's direction; past the table's ends a turn outwards leaves the
  cutoff and a turn inwards walks from there; 64 detents span the table.
- Step tolerances (sidou-tests `live_cutoff.rs`): the 6581's range is 6.8 octaves, steps of about
  128 cents (40..160 allowed); the 8580's is 11 octaves (6.8 Hz to 14.3 kHz), steps of about 207
  cents (40..230), its first 29 entries single registers (the chip's own resolution, coarse at the
  bottom).

### K3: the pulse width and the sync ratio

- K3 on PWM BASS is the pulse width on 31 positions (`LIVE_PULSE_POSITIONS`), 128 + 64 i (3 % to
  50 %), one side of the square only; a width off the grid (from MIDI) is mirrored above a half
  and rounded to the nearest position before the step.
- On SYNC LEAD it is the ratio, −12..+12 semitones around the preset's 2.75, a semitone a detent;
  a preset load puts the ratio back (no CC, not saved). `live_ratio_q16` is 2^((k − 12) / 12) ×
  65536 rounded for −12..+12 semitones; no entry sits near a rounding tie, so the rounding is
  unambiguous.

### Knob walks

- Knob walks (`app/live_walk.c`, `docs/reference/controls.md` "Knob curves"): the values a knob
  lands on, rising strictly, each one detent from the next, so a parameter whose ear is
  logarithmic moves by even steps of what is heard. They choose the values only: a stored value
  keeps its meaning, and a value off the walk (a preset, MIDI, a sound saved before) is kept until
  a turn, whose first detent lands on the first entry beyond it the turn's way (none that way: it
  stays).
- PWM Rate has 32 positions, geometric over 0.05..12.75 Hz, stored as phase steps (33..8356,
  65536 a cycle, 100 ticks a second). PWM Depth has 32, a square law over
  0..`LIVE_PWM_DEPTH_MAX` (2048). Vibrato Rate has 24, geometric over 0.5..12.7 Hz. Vibrato Depth
  has 32: 0, then geometric over 6..127 (±4.7..±99 cents). Vibrato Delay has 24: 0, then
  quasi-logarithmic over 40 ms..1.27 s.
- A walk's CC position and a position's CC go without a division (MIDI out sends a CC a
  parameter, and emu-gate `midi.rs` bounds a tick): round(cc (n − 1) / 127) = (cc POS + 2048) >> 12
  and round(i 127 / (n − 1)) = (i CC + 128) >> 8, exact over 0..127 and 0..n − 1 (POS and CC per
  walk length in `WALKS`).
- The test (sidou-tests `knob_curves.rs`): every walked parameter rises with every detent, each
  detent moves what the ear hears by a step within 0.5x..2x of the median step, a value off the
  walk moves the way the knob turned, and CC 0..127 reaches every position, a position's CC coming
  back as itself.
- The ear's measure per walk (`own_walks`): PWM HZ, log Hz of the phase step; PWM depth, the
  square root of the swing (the ear decides); VIB HZ, log Hz; VIB DEPTH, the swing's cents
  logarithmically (127 = ±99 cents); VIB DELAY, log ms. A value of 0 (off) has no logarithm and is
  left out. PWM HZ's 0.05 Hz units cannot tell the three slowest positions apart.

### The chord arpeggio

- With the arpeggio on, the notes held (keys' and MIDI's) are one voice's, which steps through
  them, a note every `live_arp_steps[rate]` frames (a frame is two ticks,
  `LIVE_ARP_TICKS_PER_FRAME`: 50 Hz, a C64 player's), its gate held from the first note to the
  release of the last: only the frequency moves, at a tick, so the chip changes pitch between two
  rendered blocks with no new attack. The other voices stay free.
- `LIVE_ARP_RATES` (9) rates: 1, 2, 3, 4, 6 and 8 frames a note, then from `LIVE_ARP_RATE_CLOCK`
  3, 6 and 12, which count MIDI clocks while they come (a 32nd, a 16th, an 8th), else as many
  frames.
- A fresh preset's rate (`load_preset`, `LIVE_ARP_RATE_DEFAULT`) is 3F, three frames a note: at 1F
  a held chord sounds like a wobble; at 3F each note is heard.
- The arpeggio rate is a parameter (LAB's MOD K4) on CC 28's map row with the CC's rates, an NRPN
  and learnable.

### PWM and the filter LFO

- The pulse-width LFO's depth narrows near the ends of the range, so that its sweep never goes
  thinner than K3's narrowest width (`LIVE_PULSE_FIRST`, 128), nor, mirrored, at the wide end: a
  width clamped to 0 is no pulse but a DC level, and the voice goes silent for part of every LFO
  cycle (PWM BASS at K3's narrow positions).
- One LFO: the PWM's and the filter's, at the PWM's rate.
- The filter LFO (FILTER's K4 in LAB) is a triangle over K1's cutoff walk, clamped at the walk's
  ends. It needs no curve: each depth detent is one of K1's cutoff detents, even in pitch, and its
  CC (STEPS over 33 values) reaches every one. The test's `RATE_A_CYCLE_IN_16_TICKS` (125) is
  6.25 Hz, a whole cycle in exactly 16 ticks; `RATE_1_HZ` (20) checks the sweep is smooth (never
  more than an entry's step a tick).

### Macro links

- The macro links (RESO LINK, PWM LINK): the resonance written is the parameter plus `reso_link` ×
  (32 − the place of the cutoff written on K1's walk) / 8, clamped to 0..15 (positive opens it as
  the cutoff closes; negative, the squelch, as it opens); the PWM's depth written is the parameter
  plus `pwm_link` × the width's distance from 2048 / 8, clamped to 0..`LIVE_PWM_DEPTH_MAX`.
- They act wherever the cutoff or the width move (K1, K3, LAB, CC 74, the mod wheel, the filter
  LFO). A link at 0 gives the parameter back; the PWM LFO runs while the depth it gives is not 0.
- The links are NRPN-only parameters (MIDI learn reaches them), 0..16 for −8..+8, centred on
  `LIVE_LINK_MAX`; a preset loads them at none (sidou-tests `live_macro.rs`).

### SYNC LEAD (mono sync)

- SYNC LEAD's one-voice sync (`mono_sync`): one note at a time, voice 1 hard-synced to voice 3,
  which runs silently at the note's pitch while voice 1 runs `sync_ratio_q8` / 256 times higher
  (2.75, moved by K3). Both voices take the same bend and vibrato, so the ratio and the timbre hold
  through them.
- A known limit: at 2.75 times the pitch voice 1's register is full (0xffff) from note 90 (F#6) at
  rest, from lower notes bent or vibrato'd up (88 at +2 semitones), as `controls.md`'s Presets
  section says. Voice 3 still sets the pitch; the ratio, and the timbre, shrink toward the top.
  Dropping voice 1 an octave instead would jump the timbre mid-bend, so it saturates.

### Voice allocation

- A voice for a new note: a free one (the longest released), the UI sound's when the others are
  all held (a UI sound gives its voice back, with the instrument's envelope), else the one held
  longest.

### DICE

- DICE's roll uses a xorshift32 generator (the state never 0), the seed mixed with the roll's
  number. The waveform's distribution: 3 of 8 saw, 2 pulse, 2 triangle, 1 noise. Ring on a
  triangle and sync on a saw or pulse are drawn whether or not the choice applies: one number a
  choice. The filter LFO and the links are off.
- `DICE_HASH` (sidou-tests `live_dice.rs`) pins the rolls: 2,000 on each model, FNV-1a over the
  first `LAB_SOUND_BYTES_1_0` bytes of the sound and its base, a value measured on the firmware's
  roll; the test also asserts the sound's last bytes (the filter LFO, the links) stay 0. The roll
  (`live_dice_roll`) and its shape (`live_dice_shape`, also LAB's EDIT + SCL) are split, and the
  hash covers both.

### Keys routing (keys_route)

- live plays the instrument through `keys_route_sink`, which sends its writes to the chip the keys
  play: chip A with no song playing; chip B while a song plays on chip A (KEYS AUTO, the default);
  chip A always with KEYS A, where during a song a key takes a voice from it.
- While a song plays on chip A with the keys on it, chip A is the song's: live's setup writes (the
  character, the expert overrides, resets, the gate reset) and its writes to $15-$18 (the filter
  and the volume) are dropped, and of a voice's registers only those of the voices the keys hold
  get through, and each voice's gate-off as the keys let it go. The voices the keys do not hold
  keep the song's registers byte for byte, and the FX button does not reset the chip. Under mono
  sync the keys hold voice 3, the sync source, with voice 1.
- A voice the keys take goes to the `taking` callback before the first of its registers goes to
  chip A's sink, so the song can leave it alone from the block those registers reach. Nothing is
  told at the release: the main loop gives the voice back once the key's gate-off is in.
- The setup chip A is to have (the song's CHPA, at its start and at every change) goes to
  `keys_route_song_wants`, the one writer of `song_want`: A-tab edits and the song's CHPA go
  through it in turn, the latest wins. keys_route brings chip A to it in the background
  (prepared, a slice a tick). A profile change of chip A during a song is a chip reset (prepared,
  then swapped in): the reset chip has none of the song's registers, so the song rewrites them
  through the swap hook.
- The keys' setup travels with the keys: live's model, profile, character and envelope mode are
  the keys' setup; the chip the keys play gets it from live, and the other chip follows it in the
  background, a slice a tick after the keys' own chip (prepared, never reset at once), so chip B
  holds the keys' setup whenever the keys move to it.
- Moves happen in `keys_route_tick`, once a pass after the live ticks: to chip B, once chip B has
  the keys' setup (the notes the keys hold on chip A are released there, and every register is
  written to chip B, so the keys still down sound again on it); back to chip A, once chip A has
  the keys' setup again and no key is held, so nothing is cut; until then the keys stay on chip
  B, which sounds the same.
- Under a .sid tune KEYS A acts as AUTO: no voice can be taken from a tune. A 2SID tune silences
  the keys and makes both chips fresh with the tune's setups one at a time: two requests in one
  tick would take the shared spare chip from each other for ever.
- A song started before chip B is ready finds the keys still on chip A, which is then already the
  song's: `keys_route_ready_for_song` is 0 and the instrument's setup, filter and untaken voices
  stay off chip A until the keys move; KEYS A is ready at once.
- A MIDI mode that gives chip A to the player counts as a song playing; chip-level CCs on chip
  A's channels go to chip A's setup, not to the keys'.

### Tests: keys routing (sidou-tests `tests/app/keys_route.rs`)

- The device's instrument is live on keys_route over two chips on one register ring; `Keys` builds
  exactly that, and a main-loop pass with a tick runs live's tick, then keys_route's.
- A song starting on chip A moves the keys to chip B with the same setup: a key held across the
  start is released on A and sounds again on B. When the song stops with a key held, the keys stay
  on B until it is released, then go back to A. While the song plays the keys' setup changes act
  on B; when it stops, A is prepared to the keys' setup first, and only then do the keys return.
- `chip_edits_under_character_locks_preserve_the_unlocked_song_base` compiles `main.c`'s song
  callbacks with their real dependencies; only `audio_song` and `ui_toast` stand in for platform
  services. It checks setup state, not rendered audio.

### Chip B (emu-gate `tests/chip_b.rs`)

- The tests drive chip B as the main loop does: its register writes go into the register ring in
  emulated RAM (entries with `REG_RING_CHIP_B`) and its use is `b_want`, both between two
  instructions of the main loop, outside the audio interrupt with nothing pushed or uncommitted,
  so an injection lands whole before the next block.
- Chip B out of use costs the audio interrupt what one chip alone does, within 1 a sample: 397.87
  instructions a sample with a chord held on LIVE (the tap on), measured with one chip rendering
  (`M1_CHORD_PER_SAMPLE`). The test sets MASTER full, where its gain stage does not run at unity,
  so it measures what chip B costs.
- With both chips at their worst (noise with ring modulation at 0x0800 on every voice), chip B in
  use and every slot's heaviest at full, the worst block stays within the audio target
  (`AUDIO_TARGET`), and chip B's mix (`chip_mix`, measured by its own instructions, 8.1) under 10
  a sample.
- Chip B's fades in and out of use step the output by no more than B's own step, 1/128 of its
  sample and 1 for the rounding, at any sample including the block boundaries (a click test on
  the host's render, which the device matches sample for sample). Chip B plays its power-on
  release out where it is made, so going in use it starts from silence.

### UI sounds on chip B's spare voice

- Each sound is data in GoatTracker's sound-effect format (readme section 6.3): attack/decay,
  sustain/release, a pulse byte, then the frames: $01-$81 a waveform kept until the next, $82-$DF
  a note (D-0 to B-7, which every frame has), $00 the end. Stepped at 50 Hz (every other
  `live_tick`).
- A sound never steals: it plays on a voice of chip B that is free. The keys play chip A: chip B
  is all free (voice 3, chip B's volume up, no filter). The keys play chip B (a song on chip A): a
  free voice is one whose gate is off and whose release has run out (live's voice state and the
  release time; SAW LEAD's release is 204 ms), the newest of them (so not the one live's allocator
  takes next); none under mono sync (voices 1 and 3). A sound that finds no free voice does not
  wait: it does not play.
- While a sound holds the voice, live's allocator skips it (`live.ui_voice`, the voice number plus
  one) and its writes to the voice (and its $D417 filter bit) are held back by a filter on live's
  sink; a note that finds the other two voices busy takes the voice back at once, and the sound
  stops. When the sound and its release are done, the voice gets live's registers back
  (`live_rewrite_voice`). A sound stops, writing nothing more, if the keys move between chips
  while it plays.
- A UI sound marks chip B in use with `b_want`'s UI bit (`AUDIO_B_UI`, `platform/fm1/audio.h`).
  The test (emu-gate `tests/screen.rs`): the menu-move blip is C-6 (1,046.5 Hz) on a triangle; the
  test reads the DFT's magnitude at that pitch over the first 4,096 samples of the move against
  the same run with SOUNDS off, after 800 ms for the SOUNDS confirm's own sound and its release.
- With three notes held on chip B (a song's hook on, so the keys play chip B) a blip finds no free
  voice: it does not sound, and the output is the SOUNDS-off run's sample for sample.

### USER chip profiles

- Eight slots (`LIVE_USER_PROFILES`, USER 1..8): each a built-in base profile, the character's four
  controls and expert overrides. A profile is a chip's setup as a player left it.
- The slots themselves live in `live` (`user_valid`, `user_base`, `user_ctl`, `user_expert`: what
  the picker, CC 85 and the CHIP view read, no store needed); `user_profiles` reads them from the
  store at boot and writes a slot the player saved. Each slot is its own store key,
  `STORE_KEY_PROFILE(n)` (0x101 + slot, beside the settings' 0x100, type 2), so the settings record
  does not grow with the saved slots.
- Schema 1 (`USER_PROFILE_V1_BYTES`, 7 bytes) holds the version, the base profile, the control
  count (4) and the controls. Schema 2 (`USER_PROFILE_V2_BYTES`) appends the expert count and
  the raw overrides (255, `SID_EXPERT_DEFAULT`, follows the profile and macros). A later schema's
  extra bytes are ignored.
- CC 85 spans the five built-in profiles and the eight USER slots, 0..12 in steps of 128/13: 43 is
  the worn 6581, 70 is USER 3. The profile's register is `LIVE_REG_CHAR(0)` (0x82), followed by
  age, DAC, thump and bleed.
- `user_profile_save` puts the slot into live at once and queues the write; the views' frame ticks
  it until the store takes the record, then until it commits, and says so (the result). A store
  that cannot take it now (`STORE_BUSY`) is asked again on later ticks; after
  `USER_PROFILE_FORCE_MS` (2 s) of waiting the platform's forced held operations are asked for, as
  for an explicit settings save, and the result says GAPS (`USER_PROFILE_SAVED_GAPS`). A short
  pool therefore needs quiet or a force.
- A foreign store keeps nothing: the slot stays in live until the next boot. On a store never
  mounted, a slot's save says at once that it was not saved, and the slot still applies until
  reboot; a program error after the store took the record is not SAVED.
- The emu-gate test (`tests/user_profile.rs`): the character's DACs ramp over 1.72 s, so the test
  waits 2.5 s after any profile change before it reads the instrument. A CC takes effect within 8
  blocks of its arrival, the window the host render's search covers.

### USER sounds

- LAB's USER sounds (`USER_SOUNDS`, sixteen slots, USER 1..16): each a sound (`app/lab_sound.h`)
  and its name, in one private store file (`STORE_SOUNDS_NAME`, type `STORE_FILE_SOUNDS`); and
  the unsaved edit, one small record (`USER_SOUND_EDIT_KEY`) the settings' debounce writes before
  the settings record and `settings_load` applies after it. The edit is written first, so a power
  cut never brings back an older sound over a later settings record.
- The slots are not cached in RAM: `live.sounds_valid` says which hold a sound
  (`user_sounds_load`, at boot), and a slot is read from the store when it is loaded. The device
  loads the sounds before the settings, as the host test's `Unit` does.
- The file holds [version][sound bytes][slots], then per slot [used][name][sound]. A keep
  rewrites the file whole, streamed in 64-byte pieces through `store_file_write`: the other
  slots from the file as it is, the kept one from a copy in `user_sounds`, so a write costs one
  slot's bytes of RAM. The file is the old one until the new one commits (a power cut leaves
  either), and a later version's file is read for this version's bytes of each slot.
- A sound shorter than `LAB_SOUND_BYTES` (48) but at least `LAB_SOUND_BYTES_1_0` (45) reads with
  the missing tail at its defaults (0: the filter LFO and the links off); fewer than 45 bytes is
  not a sound. Firmware that knows only the settings record and the USER profiles boots a store
  this firmware wrote to the same instrument, and no list there shows the USER sounds file.
- `user_sound_save` sets the slot in live at once (its bit, and the sound as the current sound's
  base: a keep is of the sound playing) and queues the write; the views' frame ticks it while it
  has work, until the file commits, and says so once (the result). One write at a time: a keep
  while one is written is refused (try again). After `USER_SOUND_FORCE_MS` (2 s) of waiting the
  forced held operations are asked for, and the result says GAPS, as for a USER profile.
- The unsaved edit (key 0x109, type 4) holds [version][preset][edited][name][sound
  bytes][sound]. The
  preset byte is the settings record's: 0..`LIVE_PRESET_SLOTS` − 1 a built-in or DICE,
  `LIVE_PRESET_SLOTS` + n USER n + 1.

### Reading the USER sounds

- The site and `sidou-sysex user-sounds` read the file with SysEx's GET and decode it themselves:
  `platform/web/user_sounds.c` takes the file's bytes and gives a slot's name and sound. It is a
  second reader beside `user_sound.c`'s because that one reads through the store (it would pull the
  store into the wasm). Their agreement is a test, not a promise: the firmware's `user_sound.rs`
  tests (a file the firmware wrote, the 45, 48 and 68-byte sounds of older files, a later
  version's extra bytes, damaged headers and slots) assert the web reader's answer for every slot
  equals `user_sound_read`'s.
- An older file's missing sound bytes read as `0`, exactly as the firmware reads them (its
  filter LFO off, no links); a sound is then a patch with `patch_json_write`, so a USER sound opens
  as the same `sidou-patch/1` text as any LAB sound.
- Read only on purpose: a write would need the keep's rules (one write at a time, the forced
  holds, the file's atomic commit) over a protocol, and a USER sound already has a way in (a
  patch sent as a song, then ENV on INSTR opens it in LAB and SAVE keeps it).

### MIDI LEARN's table stays on the device

- 1.10 meant to write MIDI LEARN's table as text, if SysEx could reach it. It cannot: SysEx's
  commands address named store files only, and the table lives in the settings record
  (`SETTINGS_KEY`, `app/settings.c`), a keyed record with no name. The firmware also holds it in
  RAM and rewrites the record on its own debounce, so a record written behind its back would be
  overwritten at the next save.
- Reaching it would take new firmware (a command, or a named file applied and then deleted, with
  settings' rules for when it is taken), paid from the flash Bluetooth connecting out needs.
  Dropped on 2026-11-14; MIDI learn on the device (SAVE held and a knob turned, then the
  controller's knob) stays the way to map a controller.
- The command's files are `U01-NAME.json`: the slot, then the name with every run of characters
  outside A-Z and 0-9 as one `-` (a name of only those is the slot alone).

### The scope tap

- The ring (`app/scope.h`) is a history, not a queue: single producer (the audio interrupt),
  single consumer (the main loop), one core; the producer never waits or looks at the consumer,
  overwrites the oldest point, and publishes the head once a block (after the points); the
  consumer copies the newest points it wants (at most `SCOPE_READ_MAX`, 224) and drops a copy the
  producer overtook (`scope_intact`).
- Drawn phase-folded (an equivalent-time display): each waveform point lands by its oscillator's
  phase, not its time, so the trace stays still and shows a waveform whole at any pitch. Points
  are decimated (`SCOPE_DECIMATE`, every 16 samples: 2757 points a second, 110 a 40 ms frame) to
  keep far fewer than a time-base display would need. The ring's size (`SCOPE_RING`, 256) is a
  power of two for masking.
- One render a block (`sid_render_tap`) keeps a render's per-call setup out of the tap's cost.
  The tap runs only while the consumer asks for it (`on`): nothing is added to the interrupt while
  LIVE is not showing.
- Compiler fences order memory accesses (the points before the head, the head before the points,
  the copy before the head that says whether it held), with the same empty `asm` as the register
  ring, for the same reason.
- The peaks are kept in two slots: a take (`scope_take_peaks`) flips the slot the interrupt
  raises, then reads and clears the other, so a peak the interrupt raises during a take comes out
  of this take or the next and none is lost between two stores (provoked with
  `scope_set_race_hook`). Only frames on `SCOPE_PEAK_STRIDE` (every 8th) are looked at for the
  peaks.
- Peak meter (`scope_meter`): 6 dB per 8 steps (8 log₂(amplitude); 64 and below empty, 32768
  full, `SCOPE_METER_MAX` 72 steps).
- `Chip` (sidou-tests `live_view.rs`) applies the recorder's register file before each
  block, as the device's drain applies the ring. The tap (`scope_render`) runs only while LIVE
  shows, including under MIDI learn's frame over LIVE, and not under learn over the menu.
- The tap's cost (emu-gate `ram_audio.rs`) is measured on the same build by turns: LIVE on top
  (the tap on) against the menu on top (the tap off), a chord held at its sustain level
  throughout.

### The LIVE view

- LIVE composes every frame (no changed function), within a budget of `LIVE_VIEW_FRAME_CELLS`
  cells (200; about 17.5 ms of SPI, inside the 20 ms budget): the scopes get what the rest of the
  frame and the screen's toast, raster and cover (MIDI learn's frame over it) leave, and a trace
  that does not fit waits for a later frame (three voices of noise take turns).
- The canvas (small text and bars) is built whole once; after that each part (the header, a
  voice's lane, the knob row, the bottom band) is drawn again only when what it shows changed,
  and a meter only its own cells: a frame of moving meters costs a few cells, not the 900 of the
  canvas. The large text is drawn on the grid itself (`grid_text_big`) for the rows that were
  copied. While a wipe or a raster runs it draws what it drew last, as About does: the
  transitions are sized for a still view.
- The scopes come from the audio interrupt's tap: the newest points, folded by the oscillator's
  phase (`scope_trace`), `cycles` periods across the width, more for higher notes (1 to 4: A3,
  E4 and E5 show 2, 3 and 4); a hard-synced voice is folded by its sync source's phase, so the
  sync shape shows. The trace's height is the waveform times the voice's envelope: flat at rest.
  The trace is 160 × 32 pixels, 2 pixels thick, an overlay on each cell it crosses, over a dotted
  centre line, in the voice's colour (dark grey and flat when the voice is silent).
- The overlays are taken to be the drawn traces (`lv->y`, in `lv->color`) while the grid's pool
  has as many free slots as LIVE left it: only LIVE uses overlays while it shows, and a view
  switch frees them all. When they are not, every voice is marked to be drawn again whole.
- Fresh traces (`pend`) take the cells the frame has left once everything else is composed and
  what it sends and what the screen's layers and the cover add are set aside; voices to draw
  again go one a frame, top first, which keeps ahead of a wipe (it reveals voice 1's scope in its
  first frame, voice 2's in its second, voice 3's in its fourth).
- A trace no pixel of which moved by more than one is the last one wobbling (which points the
  fold got): it stays as drawn, so a note that holds still sends nothing.
- A voice's level: its waveform's peak times its envelope. The meters: up at once; down at most
  `LIVE_VIEW_FALL` (3) steps a frame, and not at all for a drop of two steps or less (a steady
  note's peaks wobble), so a held note's meter holds still.
- The knob row's values fit their columns: K1 three characters at 2x, K2 two, K3 three in its 7
  cells, K4 the release 0..15; the slot page's controls 0..127. A bar is the knob's share of its
  range in eighths of cells.
- The budget test (sidou-tests `live_view.rs`): three voices of noise at full sustain move every
  scope cell their trace crosses every frame, and the scopes take turns. It puts up a toast every
  7 frames (so its first frames meet the scopes at every phase of their turns) and marks 60 cells
  stale every frame, which come before the scopes' share, so the budget binds.

### LIVE's goldens (emu-gate `tests/screen.rs`, `LiveShot`)

- The LIVE goldens with notes (live-a4, live-chord) are captured as a function of the audio
  alone, not of where the main loop's passes, its frames and the key scan's frames fall against
  the audio blocks: code changes anywhere move those, and with them a scope's phase and a meter
  by a column. Three things decide the picture:
  - which blocks a note's register writes land in: each press goes in right after a scan frame
    closes, so the scan takes it a fixed number of frames later (a press 2, a release 8:
    `FM1_DEB_PRESS`, `FM1_DEB_RELEASE`), chosen so that it falls 10 % to 50 % into the block it is
    meant for (the main loop's note-on and commit then have half a block before the next);
  - which blocks the frame's preparation reads (`live_view_prepare`: the newest points, the peaks
    since the last): the shot is a frame whose preparation falls 40 % to 60 % into a block, so its
    own and the last one's (40 ms earlier, 21 % on) are far from either edge;
  - the traces' and meters' hold (a trace that moves by a pixel or less, a meter that drops by two
    steps or less, stays as drawn): it depends on every frame before, so both are let go just
    before the shot (the drawn traces marked as moved, the meters at 0), and the shot's frame
    draws them from its own preparation alone.
- The voices' oscillators run from the machine's boot (no note before), so their phases follow
  from the blocks the notes land in, and the shot is a fixed 517 blocks (1.5 s) after the note.
- fm1-emu's audio block is 128 samples of 5,440 cycles (240 MHz, 24 MHz / 544 a sample); the key
  scan's frame is 11 TIMER5 ticks of 100 µs (`platform/fm1/bsp/boards/fm1/fm1_input.h`), and
  `fm1_in.frames`, the scan frames closed, sits at offset 276 in its struct.
- The chord's notes (A3, E4, E5) go in two blocks (5.8 ms) apart, more than a key scan frame
  (about 1.1 ms) and its debounce: each is its own note-on, in order, and live's voice
  allocation, not where the passes fall against the scan, puts them on voices 1, 2 and 3.
  Elsewhere chords held on chip B are pressed 5 ms apart for the same reason.
- At rest a scope's trace is a flat line two pixels thick across its 160 columns (the dotted
  centre line under it); a held note stands still, its trace folded by the oscillator's phase.

### LIVE's budgets (emu-gate `tests/screen.rs`)

- LIVE draws each part of its canvas again only when it changes. Measured
  (`live_stays_within_its_budgets`, `docs/art/README.md` "LIVE"): at rest 13.2k instructions a
  frame (it composes, sends nothing); a chord of saws 46.8k (about 5 cells a frame once it holds
  still); three voices of noise at full sustain 154.5k (156 cells a frame: noise moves every scope
  cell its trace crosses, every frame, so the voices take turns at the frame's cells). The
  busiest `ui_poll`, 63.4k, is a frame of noise's compose; the tap is read half way between
  frames. Bounds: `LIVE_WORST_POLL` 68,000, idle 15,500, the saw chord 53,000, noise 155,000.
- The chord arpeggio at its fastest rate (1F: a note a frame, a frame being two ticks) changes its
  voice's note and trace every frame. Measured 58.5k a frame (the saw chord's three still voices
  42.5k; noise's 138.3k), the worst `ui_poll` 27.1k, 80 cells at most; bounded with the saw
  chord's margin (11 %) at `LIVE_ARP_PER_FRAME` 65,000. ARP held while K1 turns sets the rate, and
  its release then switches nothing.

### Note latency (emu-gate `tests/latency.rs`)

- Note-on to sound is measured end to end from the cycle the note-on's last byte arrives at the
  jack (its three bytes take 0.96 ms on the wire before that), along the whole path: the jack's
  UART DMA, the 2 kHz UART poll into the MIDI ring, `midi_drain` onto live, which writes the
  voice's registers into the register ring at once (notes are never held for the 10 ms tick, as
  bend, aftertouch and the wheel are), the commit, then the audio interrupt applying the ring at
  its block's start. Three points: taken (the interrupt that applies the note is entered), buffer
  (it returns, its block written into the DMA buffer: `audio_fill` writes the samples at its end)
  and audible (that sample leaves the DAC, one block later).
- The bounds, for every trial: taken within a block and a poll (plus the USB attach's stall
  around it); buffer within that plus the render allowance, the run's longest audio interrupt,
  which is itself held to `AUDIO_TARGET` a block (decision record 0005's amendment: the bound
  includes the render); audible within taken and two blocks.
- With the envelope INSTANT (the default, each gate edge restarting the rate counter) the
  envelope is up in the block that takes the note and the release's first step in the block that
  takes the note-off. With AUTHENTIC both may wait out the SID's ADSR delay, up to a rate LFSR
  period (32,767 cycles, 33 ms) plus the attack, a block's granularity on top: a release rate's
  period (267 cycles at SAW LEAD's release 6) is longer than attack 0's, so a gate that finds the
  LFSR past it waits for it to come round (`core/sid/sid_env.h`).
- "Sound" is a deviation from the pre-note baseline (the 20 ms before), 8 LSB past its largest
  deviation, not a nonzero sample: the chip's output at rest is a DC level the DC blocker settles,
  and a gated-off voice still leaks its waveform as reSIDfp's does. The first sample past it is
  the gated voice's oscillator leaking through the DAC at envelope 0 (about 40 LSB); the note's
  envelope is taken at −30 dB of the held note's peak, and the release from the rendered chip's
  envelope counter (its first step is one level in 170 in the audio). The held note's peak must
  be at least half the host core's, at the MASTER pot's gain.
- Each trial boots afresh (fm1-emu's state cannot be cloned) and injects the note-on at a random
  cycle in a 40 ms window (a reproducible xorshift), so its phase against the audio block (2.9
  ms), the poll (0.5 ms), the 10 ms tick and the 40 ms compose is random; the note-off 140 ms
  later (the ADSR delay, the attack and SAW LEAD's decay to its sustain), at a random cycle in a
  block.
- The cases: the status screen at rest; busy (K1-K3 turning, every compose drawing); USB (the
  note-on around the main loop's longest stall, the USB retry's attach once a second with no
  host, `usb_probe`); the character's CCs sweeping (age and DAC, so the ramp builds a DAC table a
  step a tick; their bytes go in only while the jack is idle before a note, and since the changing
  DACs change what silent voices leak, the case is measured against the same run without the
  notes, sample for sample: fm1-emu is deterministic); a profile step in flight (CC 85 between
  two profiles faster than either's preparation, which takes at least 7 ticks, so the spare is
  prepared a slice every tick and never swaps in); and a file being saved (the store's programs in
  16-byte write windows with interrupts masked). The character-sweep and profile-step cases also
  hold each main-loop pass to `POLL_INSTRUCTIONS`, since a pass that long would hold a note back
  as much.
- `SIDOU_LATENCY_TRIALS` sets every case's trial count (64 reproduces decision record 0005's run);
  the default counts keep CI short. Each case writes `latency_<case>_<envelope>.json` into the
  build directory.

## LAB

### Drawing: sampling and cost

- Each drawing is sampled every 2 pixel columns (0.2 mm on the panel) to halve the drawing's cost:
  ENVELOPE at every pixel costs about 70,000 instructions; every 2 pixels about 35,000.
- The spans are turned into 8×8 masks on the stack and set as the cells' pixel overlays; no bitmap
  is kept.
- A cell's colour: the marker's if it has a marker's pixel, else the lit colour if it has a lit
  pixel, else layer 0's, else layer 1's. Only the cells whose overlay differs from what is drawn
  are set, within the budget; what the budget cuts short is set by the next call (the grid is the
  record).
- Traces (layers 0 and 1) are joined to the column before and a pixel thicker below; the marker
  (layer 2) stands alone. A trace's samples are 2 columns wide (the kit's `0xC0` bit).

### Drawing: ENVELOPE

- ENVELOPE's time axis (decades of 48 pixels from 1 ms): the attack rises across its sample
  because a pixel is 5 % of the time at 8 seconds (400 ms), and a point alone could miss the peak.
  The gate is let go at the middle (about 0.25 s) or once sustain is reached and held half as long
  again, at `LAB_DRAW_GATE_MAX_X` at the latest so the release has room.
- ENVELOPE's curve uses the SID's rate periods (the datasheet's 2 ms to 8 s attacks; a decay or
  release from 255 to 0 is three times as long, 756 periods) and the envelope's exponential steps
  on the way down (reSID's exponential counter). A period's microseconds are 1.015 of its cycles at
  the PAL clock (985,248 Hz).

### Drawing: OSC

- OSC's carrier ratio to the modulator for ring or sync on a sound of four voices (the modulator is
  another key's): 384/256 = 1.5. A cent's tuning is 1/1731 of the cycle: `2^(c/1200)` within
  0.05 % at 50 cents.
- OSC's noise: a fixed scribble about the middle, a random level every 4 pixels joined (at full
  height the trace would ink every cell, past the grid's overlays; the hash: `k * 2654435761u`).
- OSC's sync base at most 4095 (16 times the pitch): the ratio's product stays in 32 bits.

### Drawing: FILTER and FX

- FILTER's response is calculated from the filter's transfer function with the damping the chip has
  (the resonance's 1/Q, `sid_resonance_k`) and the cutoff the chip has (`cutoff_out` through its
  curve, `sid_cutoff_hz`). In `lab_audible`'s filter estimate (`app/lab_edit.c`), not the drawing,
  the 6581's modes lose more even open (its high-pass about 11 dB), and its cutoff stops at about
  240 Hz.
- FX's distortion transfer curves use the overdrive's gain law (`core/fx/fx_overdrive.h`) and the
  clip's cubic; the modulation uses the LFO's rate from the A control (a minimum of 0.15, 0.05 or
  0.1 Hz by algorithm, which A raises by up to 78 or 172 steps of 1/26 octave); the delay's tap
  distance is log-scaled (10 ms to line's end).

### Undo

- Undo holds `LAB_EDIT_STEPS` steps in `LAB_EDIT_ENTRIES` ring entries (the byte's place in the
  sound and its old value). A step never takes more entries than the image has bytes, so any one
  step fits. A run (a card or the choice turned again) adds to the newest step only the bytes it
  does not hold yet, so the step keeps the values from before the run's first change.

### Audibility predicate

- Silent as LAB's rolls mean it: a held C-4 at the panel's velocity, 500 ms from its note-on (the
  chip's envelopes at 0 before it, as a played instrument has them), whose output on the chip
  alone, through a DC blocker (a first-order high-pass at about 35 Hz: the chip's DC level moves
  with the envelope, a thump that is not the note), has an RMS under −40 dBFS.
- `lab_audible` estimates in whole dB: the waveform's level on the model (none, noise with another
  waveform, the 6581's combinations that barely sound, the 8580's with the pulse when it falls away
  from 50 %), the pulse's narrowness (the PWM taking half its swing off, a side under 16 steps
  refused), the envelope (the attack's ramp, the decay to sustain; an arpeggio 3 dB more), sync by
  its ratio (below), and the filter's
  loss at the cutoff's distance from the note (routed to no mode: refused; a narrow pulse under a
  low-pass near the note counts its fundamental alone; a combination or the ring 6 dB more). The
  resonance's gain, the chip's profile, the effect slots and the controllers are left out, each
  only louder or not the chip's. The estimate must reach `LAB_AUDIBLE_DB` (−38 dB).
- Layers: each layer is estimated on its own (`level_db`), and the sound passes when one does.
  The figures below come from the calibration in `lab_audible_passes_no_silent_sound_and_every_built_in`
  (random sounds with layers and a filter envelope, each layer rendered alone and the whole
  sound rendered too). Before this, the estimate called a layer audible when it rendered under
  −40 dB 150 times in 4,299 passes. All 150 were layers synced to another layer, and 28 % of
  the synced layers more than an octave under their source were wrong.
- A synced layer's ratio to its source (`sync_q8`) and one-voice sync's ratio go through the
  same weighting. Under its source the oscillator never ends a cycle: 3 dB per half octave (its swing shrinks as the
  ratio does), a combination refused, a pulse's width scaled by the ratio. At or over its source
  nothing is taken off, which the renders show is right: the old −6 dB left synced triangles,
  saws and noise 5 to 18 dB under their render. A synced pulse over half width with a ratio
  under 2 is refused (the high stretch is lost: −16 to −20 dB rendered at 3,663/4,096), and so
  is one with a side under 128.
- The filter weighs a synced or ring-modulated layer at the higher of its own and its source's
  pitch. A layer synced two octaves over its source is heard at its own pitch. Under a low-pass,
  weighing it at the source's pitch left it 4 to 13 dB louder than its render.
- A synced layer and its sounding source can cancel each other's fundamental. Within −12 to +7
  semitones of each other (`SYNC_CANCEL_LO`/`HI`) and with estimates within 12 dB, both lose
  4 dB (`SYNC_PAIR_DB`). Without this, the whole sound rendered up to 6.1 dB under its best
  layer's estimate, and 24 of 6,237 walked pair sounds were silent. With 4 dB taken off, the
  2 dB headroom covers the worst case.
- The PWM's swing is limited to the pulse's room above `LIVE_PULSE_FIRST`, as `pw_effective`
  limits it. Without that limit, a wide PWM refused pulses that render at −21 dB.
- The filter envelope counts at its mean over the 500 ms window (8 points of
  `lab_draw_level`), not its level at the end. A slow positive sweep then counts as the little
  it opens. Counting a positive sweep as nothing and a negative one at its deepest refused
  too many sounds to keep rolls passing.
- After the calibration, 20,000 random sounds (80,190 isolated layers plus each whole layered
  sound) had no false audible. 37 % of the heard ones passed. The varies-and-rolls sweep
  passes on 30 of 31 seeds. On seed 3, one walked result (noise through the 8580's low-pass,
  a negative filter envelope) renders −40.5 dB. The flash cost is 560 bytes.

### Song bridge: send

- Song bridge send: the waveform, ring and sync as a one-row wave program (`ctrl|gate 00`, then
  `FF 00`); AD and SR with GoatTracker's hard restart (gate timer 2, HR on; an attack of 0 is
  raised to 1, which does not click); the pulse as `$8H LL`, the PWM (its link baked) as a pulse
  loop; the filter (mode, resonance with RESO LINK baked at the cutoff, the cutoff's top 8 bits)
  routed to the song's current voice, the filter LFO as a filter loop; the vibrato as the
  instrument's delay and a calculated-mode speed row (50/(2S+4) Hz, a power-of-two depth); the
  arpeggio as the ARP helper's default chord. One-voice sync, the fine tune, the performance targets
  and the effect slots are dropped.
- GoatTracker's optimisations (on by default) rest the pulse program on each row's gate-off tick
  and the vibrato on tick 0: one frame in six at tempo 6 (the default), which the pulse loop's and
  the vibrato's frames make up for (`RUNS(f)` macro: `(f) * 5 / 6`).

### Song bridge: pull and kept chunks

- Exact round trip: a trailer chunk per sent instrument (`LB` and the instrument in hex) keeps the
  sound (68 bytes since 1.6, 48 in 1.5) and a CRC-32 of the instrument's 25 bytes and its programs' rows; pull restores the
  sound exactly while the CRC matches.
- The `LBnn` chunk keeps the LAB sound with a CRC of the instrument's bytes and its programs' rows:
  the sound comes back exactly while they are unedited and not once a byte, a row, the name or the
  pulse program's jump changes. At most 16 chunks are kept; a stale one makes room. The chunk sits
  in the trailer, which GoatTracker's own player skips.
- A pull of an edited instrument decodes: a GT2 instrument has no room for the effect slots (off),
  the tune or the sync (none); the player's bend range is kept.
- A pull names the sound after the instrument (`lab_song_name`): the first LAB_SOUND_NAME (12) of
  GoatTracker's 16 characters, unprintable ones as spaces, trailing spaces dropped, `Inn` for an
  unnamed one. The name is LAB's `base_name`, so the header shows it with the `*` of an unsaved
  sound and a send writes it back. A send takes `base_name` whole, not `live_preset_name`, which
  cuts to 10 for the 2× header; DICE keeps its roll number (`DICE 42`).
- The name is not in the undo ring: a step holds byte changes of the sound (LAB_EDIT_BYTES, a ring
  of 52), and a pull already fills most of one. Undoing a pull gives the sound back under the
  instrument's name.
- A pull drops any LAB below from the screen's stack (`lab_unstack` in `views.c`) before LAB opens
  over INSTR: LIVE → LAB → SEQ → INSTR → ENV leaves LIVE, INSTR, LAB, and HOME goes INSTR, then
  LIVE. LAB has no exit hook, so a lower entry goes without a callback.
- After a send or a pull `song_view.instr_from_lab` keeps the instrument for INSTR: STEP's enter
  sets the lane's instrument only without it, so SEQ from LAB through STEP lands INSTR on the
  instrument sent. INSTR's enter clears it, and so do STEP's own choices (SELECT, PRESETS).

### LAB sound image

- LAB sound image: what a USER slot keeps on the store, what `live.base` holds, what LAB compares,
  undoes and rolls. Not in it: the chip's profile and character (they stay the instrument's, CHIP
  and USER 1-8), the model, the envelope mode (instrument-wide), the octave and the volume. A
  reader takes any sound of at least `LAB_SOUND_BYTES_1_0` bytes; the bytes it does not have are at
  their defaults (0).

### Code in SRAM: room for 1.7 (the owner, 2026-11-04)

- GoatTracker's player and the song frame's hooks run once a song frame, so they live in flash
  (`app.ld`), the audio interrupt calling `song_ctl_call` through `SIDOU_FAR`; what runs every
  sample or block (the SID core, `audio_fill`, the register ring, `song_ctl_block`, `song_sink`,
  the flash driver) stays in SRAM. RAMTEXT 49,136 -> 42,704 bytes. `ram_audio.rs` names the
  functions that run from flash by design (`FRAME_RATE_IN_FLASH`) and checks that the ones it
  moved are in flash and the per-block ones in SRAM; audio is unchanged (the emulator's goldens).
- Not done: `-Os` for the effects' ticks (not needed for the room asked), the `.sid` hooks (they
  render inside the block), growing RAMTEXT into POOL (the owner's). The I-cache cost on the unit
  is estimated in docs/hardware.md and is a device check.

### The step table (1.7)

- One table a sound, on one layer (`LAB_SOUND_TABLE`, 35 bytes): three tables would take the sound
  past 127 bytes, which the undo ring's positions (`LAB_EDIT_FIRST`) cannot address, and cost 70
  more bytes in each of the nine copies of a sound in RAM. Of the SidStation factory bank's 13
  patches with a playing table, 9 have it on their first oscillator; the importer carries the first
  playing one and leaves the others to their song instruments.
- The rows are GoatTracker's encoding (the wave program's left control and right note byte), so a
  table goes to a wave program and back with no translation of its notes. GoatTracker's player
  (`gt2_play.c`) is not what runs it: it lives in RAMTEXT, which had 16 bytes free then (4,288 since 1.7), and runs per
  song channel. `live_tick` runs the table every second tick (a 50 Hz frame), per voice, from flash.
- GoatTracker holds a delay row of value `d` for `d + 1` frames (its `wavetime` counts to `d` and the
  row advances on the next frame), so a step of `n` frames is its row and a delay row of `n - 2`; a
  `00 80` row is a one-frame wait on the way back. 1.6's import wrote `n - 1`, a frame too long a
  step for every table slower than one frame; `wave_rows` writes `n - 2` since 1.7.
- The card values are three characters at most (the codes `T+S`, `TRR`, `SAS`), so the TABLE page
  keeps LAB's rule and lights its cards instead of opening the popup.
- `lab_audible` with a table: the steps a held C4 plays in the first 500 ms are each estimated as
  the layer with that step's control and pitch (a step with the test bit is silent); the level is
  the loudest step's less 3 dB for each halving of the time the steps within 3 dB of it play, and
  a 3 dB margin: the estimate errs quiet, as the random sounds' worst cases showed it must.
- The margin is only for a table whose first 500 ms play more than one step: a table of one step
  plays as its layer with another waveform or pitch, which the layer's own estimate covers, and the
  margin there refused borderline sounds that sounded as before. A step that mixes noise with
  another waveform counts as silent (on the chip the mix locks the noise to near zero). Known gap:
  the default seed passes, and so do most others, but a few random tables with ring or sync steps
  on a layered sound pass the estimate and render under -40 dB on other seeds (`LAB_SEED=1`, `9`,
  `5`, `123456`); the partner model reads the layers' own controls, not their tables'. The
  variations and rolls in LAB never make such steps themselves except by turning WAVE to `TRR`,
  `SAS` or `PUS`.
- A roll rests (turns off) the table on the layer it reshapes: the table would replace the rolled
  waveform, and a table varied silent would leave every roll refused. A variation of a table that
  is off starts a new one-step table, so EDIT + ARP on TABLE always has something to move.

### The free LFOs (1.7)

- MOD's four cards are taken, so the LFOs are MOD's second page, reached by LFO again on MOD:
  one button for both, no new gesture.
- A layer's level is not a destination: the SID has no per-voice volume, a gain per voice would be
  in the audio interrupt (RAMTEXT, 16 bytes free then; 4,288 since 1.7), and the sustain level cannot stand in (the
  envelope only falls to a lower sustain). VOL is the chip's volume (`$d418`), every layer at once.
- They run free (no restart at a note-on), so `lab_audible` takes the worst of each moving LFO's
  two extremes (pitch, width, cutoff) and a volume LFO at its trough (`VOLUME_LOSS_DB`): a note can
  land anywhere in a slow cycle. A roll that finds nothing audible tries again with the LFOs resting,
  and a variation on LFO tries a smaller depth. Known gap: the default seed and most others pass;
  `LAB_SEED=1` and `4242` still find a variation the estimate passes that renders under -40 dB.
- The import's mapping is best known (the SidStation format is not documented): shapes 0..4 as
  triangle, saw up, saw down, square and random (5, flat, skipped), speed 0..127 onto the 32 rates,
  the vibrato's depth 127 as about a semitone.

### Slide and accent (1.7)

- They ride the LOCK chunk (parameters 10 and 11) so they move with their rows as every lock does
  (pattern edits, undo, the trailer), and they act in `song_lock_apply`, after the player's frame,
  as the other locks do: the player is untouched (its GoatTracker match tests stay as they are).
- A slide holds what GoatTracker's hard restart would let go: the gate, AD and SR, captured on the
  slide's row, until the next note; that note's first frame keeps the waveform before it (no test-
  bit restart) and the frequency glides 4 frames from the pitch before. The player writes a new
  note's pitch the frame after its row, so the heard glide is 3 frames.
- The slide's registers are written before the locks' (1.8): an ACCENT on a sliding step ORs its
  full sustain onto the SR the slide holds. In 1.7 the slide came after and a step that slid and was
  accented played at the song's sustain; the accent's test checked the song's shadow, not the chip.
- The cost of the chunk: an older firmware drops a LOCK chunk with a parameter it does not know
  (`song_ext_locks_check`), so a 1.7 song with a slide or accent has no locks in 1.6. A chunk of its
  own would have kept them, at the cost of a second lock path. The owner accepted the drop for 1.7
  (2026-11-05): one lock path, and the release notes say that a 1.6 SIDOU plays such a song without
  its locks.
- "A BASS preset": a 303 BASS in the site's sounds (a resonant saw for slides and accents). A
  built-in LIVE preset was not done: a fifth built-in moves the presets' numbers, MIDI program
  changes included. The DICE role that rolls slides and accents is 1.8's ACID.

### A layer's level (2.0)

- The SID has no volume a voice, so the level is the render's: `sid.voice_gain[v]` scales the
  voice's output (`wave * env`) before it goes to the filter or straight out, in both render
  loops. Measured on one core (`sid_budget`, the fm1 build), three ways against 1.21: a multiply
  before the voice's routing branches, about 6 to 8 instructions a sample a chip; a branch-free
  sum (`filt_in += x * to_filter[v]`, `direct += x * to_direct[v]`), 8.3 a chip; a per-voice
  envelope DAC table scaled by the level, near 0 instructions but 1 KB of RAM a voice of each of
  the three `sid`s. The first is built: the worst scenario from 537.0 to 545.0 of
  `SID_WORST_PER_CHIP`'s 550, the worst block from 697.5 to 705.4 of 711 on one chip and from
  1,402.8 to 1,418.7 of 1,426 on two; RAMTEXT 44,880 to 45,088 of 49,152. Every budget holds on
  one core unchanged; `SIDOU_CPU2` only widens the room.
- `x * 1.0f` is exact, so a layer at 100 % is the chip of 1.21 bit for bit (the render goldens),
  and `x * 0.0f` adds nothing, so a layer at 0 sounds as a voice that outputs nothing (the
  zero-voice build's test, as the mute's). The chip keeps only the three floats, set as the level
  times 0.01 (1.0 exactly at 100) by `sid_set_level` and to 1.0 by `sid_init`: a byte of the level
  beside them, or the gains worked out at each render, grew the `sid` or the loops enough to cost
  the main loop's CC flood (below) or 3 more instructions a sample. The thump at a gate stays the
  chip's: scaling it in `sid_write` cost the song player's worst call 12 instructions, and the
  player's slice (`SONG_FF_CALLS` x its worst call within `SONG_SLICE_INSTRUCTIONS`) had 6.
- The main loop's CC flood (`midi.rs`, under 5M instructions a second; 1.21 at 4,999,968) is the
  tight one: the settings' debounce gathers and CRCs the unsaved edit each CC. The edit record
  and a song's kept LAB sound (`LBnn`) keep 1.7's 109 sound bytes while every layer is at full
  level (`lab_sound_used_bytes`), so a sound without a level costs and stores what it did; the
  flood is at 4,999,755. A sound with a level writes all 112.
- The level reaches the chip as a pseudo-register a voice, `0x8A..0x8C` (`LIVE_REG_LEVEL`), through
  the ring as the mute's does, applied between blocks. A chip reset is a fresh chip at full level;
  live sends its levels with every register (`li_write_all`). The chip a song plays is at full
  level: the keys leaving a chip set it full, the keys under a song (KEYS A) drop their level
  registers as they drop the setup's and set the song's chip full as they go under it, and silent
  keys (a 2SID tune) set theirs full. The song's instrument has no level; the kept LAB sound does.
- The sound keeps `100 -` each layer's level at offset 109, so a 1.7 to 1.21 sound's zeros are
  full. `live` keeps the same (`level_cut`), at the end of `live` and of `live_edit` so that no
  field before it moves.
- LAYERS' K4 is LEVEL; FILT is gone from the panel because FILTER's VOICES routes the same bits
  (layer n is voice n). NRPN 7/9 keeps routing the edited layer and the level is 7/20, added at
  the end so no card's number moves. The card value is three characters, shown large and lit as it
  turns, LAB's form of the popup. The page shows each layer's level as a six-cell bar and its
  number under the layer.
- EDIT + ARP leaves the levels alone on LAYERS: a level nudged by a few percent changes how loud,
  not what the sound is, and a walk of varies would drift the layers quieter. The audibility
  estimate takes each layer's level off its dB (`level_loss_db`, 6 dB a halving, `0` silent), so
  a roll or vary never lands on a layer turned down to nothing.
- `usb.rs`'s WAITs are sent 2,000 ms apart by the firmware's clock and received a USB frame later
  or not: the gap allows one frame less, since the render's cost moved the first one's receipt.

### LAB cards over MIDI (1.7)

- The cards that are no instrument parameter get NRPN group 7 (`midi_map.c`'s `LAB_ROW`, `lab_cards.c`):
  numbered by card, not by page, so a page added later moves no number; the value is the card's
  bar position and a set is the card turned by the difference, so an NRPN clamps exactly as the
  knob does (EDIT past the count, a step past the end, END only from OFF). They are not
  `live_param`s: MIDI out's masks hold 64 parameters and are full (62), and its floods are at 98 %
  of their budget. MIDI out does not send them and MIDI learn does not bind them; the maxima
  live in the map's rows alone (`lab_card_max` reads them).

### View composition

- LAB composes as CHIP does: the text is built in the canvas when what it shows changed (a hash of
  it, `lab_view.look`), and the canvas's changed cells are copied onto the grid within
  `LAB_VIEW_FRAME_CELLS` a frame less what the screen's layers take; the drawing then takes what is
  left of the budget, drawn again when what it shows changed (`lab_view.art`) or until it is whole.
  When both changed (a card turned while a note sounds), a frame builds one of them by turns, so
  that no frame's `ui_poll` pays for both.

### The card glow

- A LAB card that turns (or that a macro link moves) is lit for a second by its name in reverse
  video and by a halo in the card's knob colour: three pixels around the card's cells, the first
  ring solid, the second three pixels in four, the third every other pixel (a checkerboard), the
  corners rounded as a distance would. `app/glow.c` draws it as `grid` overlays, so the card's
  cells under it are not touched, and the halo cells are no more than the card's ring: about 30
  overlay cells, inside the 255 slots. The patterns run along `x + y`, not a Bayer matrix: a
  4 x 4 matrix gives a one-pixel line a density that depends on its column (a ring's side read 50 %
  or 100 % by where it fell), a diagonal pattern gives every straight edge the same density.
- It is drawn when the lit card changes and not again (`lab_view.glow_card` remembers the card),
  and only in a frame that built no text and drew no art (`compose`): the halo's ring is about 30
  cells, 60 on a move (the old ring goes), and a per-pixel version cost 330,000 instructions in the
  frame it was drawn, where `POLL_INSTRUCTIONS` and LAB's 90,000 allow 90,000 in all. The ring is
  nine 8-pixel masks (`glow.c`: four corners, four edges, none for the middle), the same for every
  card because a card's origin is a multiple of 8 and the patterns repeat every 4 pixels; only the
  ring's cells are visited. A lit card is drawn a frame or two later than its label while the page's
  text or drawing is being built, which `changed` keeps asking for until it is.
- It is static: a pulse was tried (the prototype's variants 3a and 3b) and kept the screen
  redrawing the halo's cells every frame for as long as a card is lit; the owner chose the still
  halo (2026-11-15).
- **Not on lists.** SETTINGS, the menus, DEVICES and the song views' cursors keep their
  reverse-video bar: a list's selection is a whole row, so a halo would be a frame around text that
  already reads, and a row is not a card. LIVE's knob row flashes a name in reverse video as LAB
  does but its cards are not a selection (and the instrument's frame is the tightest of the
  gates), so it keeps the flash alone; the value popup is a box, not a selected card.
- The halo's colour is the knob's own (`theme.knob`), which reads against the background in both
  themes: cyan K2 on the C64 blue and on black alike, yellow K1, light green K3; K4 is light red
  in the default theme and light grey in C64's. Goldens: `lab-card-glow` and `lab-card-glow-c64`.
- Flash: `glow.c` is `-Oz` with a 72-byte table.

### Variation and rolling

- EDIT + ARP varies: each card the page uses moves 1 to 3 detents either way (clamped) and, one time
  in four (always when it uses no card: an effect slot that is off), the choice a step (not
  ENVELOPE's, the instrument's mode). EDIT + SCL rolls the voice (`live_dice_shape`: the waveform,
  the envelope, the filter, the pulse, the vibrato's depth; the slots, the arpeggio, the PWM and the
  tune left), the sound's base and name kept. A result is never silent (`lab_audible` on the chip's
  model) and never the sound before it or the last result (`lab_view.rolled`): such a result is
  tried again (`LAB_VIEW_VARY_TRIES` times and then the smallest move that passes for a variation,
  `LAB_VIEW_ROLL_TRIES` rolls for a roll); when none passes the sound stays and the toast says
  `NOTHING AUDIBLE`.
- Every result of EDIT + ARP and EDIT + SCL is heard: a C4 held from its note-on stays above
  `LAB_SILENT_DB` at the device's output, read through the host test's DC blocker with the
  MASTER gain at the pot's power-on reading divided out, so it reads as the chip alone does.

### Tests: lab_edit.rs

- `held_c4_db` measures a sound as `LAB_SILENT_MS` of a held C4 at the panel's velocity on the host
  chip: the RMS through a DC blocker (first-order high-pass, pole 0.995, about 35 Hz) in dBFS. The
  chip's DC level moves with the envelope (a thump at the gate, a ramp under a slow attack), which
  is not heard, so it is filtered out.
- The host chip's envelopes start at reSIDfp's power-on 170: `Chip::take_envelopes_to_zero` first
  plays a chord with the shortest envelope and lets it go, as a played instrument has them.
- `lab_audible_passes_no_silent_sound_and_every_built_in` runs 2,000 random sounds on each model by
  default (`LAB_SOUNDS`, `LAB_SEED` run more or others; 30,000 on each of six seeds passed when the
  predicate was made). The random sounds carry layers and a filter envelope. Each layer is
  checked alone (the others' waveforms cleared, their oscillators still running as sync and
  ring sources), and the whole layered sound is checked too. A table by feature (layers,
  waveform, sync or ring, transpose, sync ratio, the filter envelope's sign, mode) prints how
  many passed silent and how many heard ones were refused. It also asks the predicate to pass at least 12 % of the heard random
  sounds, so it is not merely strict; the share is low because random sounds are odd and the
  predicate keeps a margin there.
- The low-pass shut below the note is checked silent on the 8580 only: the 6581's filter stops at
  about 240 Hz. A pulse of no width is silent on the 8580 and leaks a little on the 6581; the
  predicate refuses it on both.

### Tests: lab_song.rs

- A sent instrument's PWM is a pulse program: the centre, a climb to the top, then down and up the
  whole band. At rate 655 (about 1 Hz) that is 40 frames that run out of 48 at tempo 6, the pulse
  resting on each row's gate-off tick; played, the period is 50 frames within two.
- The vibrato is approximated: LIVE's 6.0 Hz is 8.3 frames a cycle; the nearest GT2 speed is 6
  frames that run, 7.2 on average with the tick-0 frames it rests on (6.9 Hz). The test reads the
  frequencies before the pattern's end, where the song starts over.
- lab_sound.rs: PWM rates step by 0.05 Hz: rate 10 is PWM BASS's 2 s cycle, a phase step of 328 a
  tick.

### Tests: lab_view.rs

- `envelope_draws_to_scale` holds the drawn attack and decay to the datasheet's within 20 %. The
  filter's drawing has a log axis from 30 Hz to 12 kHz (column = 8 + 26 log2(Hz / 30)), the cutoff
  line within 12 pixels. MOD's vibrato window is 204 columns from x 32 for 128 ticks.

### Tests: emu-gate tests/lab.rs (budgets)

- `LAB_WORST_POLL`, 90,000: the worst `ui_poll` that composes LAB's frame while a key sounds
  and a card turns every frame (the canvas and the drawing by turns). Measured: ENVELOPE 74.7k
  (its drawing about 45k), OSC 61.3k, a page without a drawing 44.9k. The bound keeps room
  under `POLL_INSTRUCTIONS` for the inputs and MIDI; every LAB input with the busiest pass
  after it stays within the allowance too.
- LAB's undo keeps its 16 steps in `LAB_EDIT_ENTRIES` bytes; a roll takes about a dozen, so a
  run of rolls pushes the oldest out.

## Views, screen, panel and ergonomics

### Controls and chords

- EDIT + SCL, EDIT + ARP and EDIT + LFO are chords whichever finger lands first: a hand's two
  fingers rarely land together. One mechanism (`screen_lone` in `app/screen.h`) serves LAB, STEP
  and TRACKER: a button pressed without EDIT is remembered while it stays down. EDIT pressed then
  makes it the chord. Its lone action is either done at its press (`SCREEN_LONE_DONE`: LAB's ARP
  and LFO, STEP's LFO) or held back (`SCREEN_LONE_HELD_BACK`: SCL's next effect slot, STEP's ARP
  gate, TRACKER's key off and rest with REC on) until it is let go or another control is used,
  which does the held-back action first. `SCREEN_LONE_NO_BUTTON` marks the absence of a pending
  button.

### Ergonomics

- The popup rule: an encoder that changes a parameter shown in small print opens the value popup,
  its name and value large. A view that already shows the turned value large (3x, or 2x where the
  text is short) lights it in place instead: the popup would cover the very value and meters being
  tuned. The views that do: LIVE (the knob row's values at 3x, the profile word, the slot band at
  2x, the arpeggio's rate, order and span on the knob row while ARP is held), CHIP (its four
  controls, the profile or the slot's algorithm, EXPERT 1/4, all at 3x), LAB (the cards at 3x, the
  choice at 2x). EDIT + K1-K4 over LIVE turns the selected slot, whose controls are small on the
  knob row: that one opens the popup.
- The other turns that open none: TRACKER's ALGORITHM (the voice at 2x in the header), SCENE's
  ALGORITHM (the piece's name in the large toast), SAVE AS's ALGORITHM (the name at 2x), the list
  actions (SONG, SIDS) and the turns that change nothing (STATUS, ABOUT, INSTR's ALGORITHM, K1 and
  K2 on ORDER's subtune selector, K2 on its restart marker). SELECT never opens it: it moves a
  cursor or a focus, which the screen shows.
- One table holds every exception, `NO_POPUP` in sidou-tests' `tests/app/popup.rs`; the sweep
  beside it turns every encoder, with EDIT and without, in every view and state it lists, and fails
  on a turn that opens no popup and is not in the table, and on one that opens a popup the table
  says it does not. It found two popups that named the wrong control: EDIT + K1-K4 with ARP held on
  LIVE (the arpeggio turns, the popup said the slot's control) and K1 or K2 where ORDER, INSTR or
  TABLE take the knob for nothing (the popup said LIVE's cutoff or resonance).
- One confirmation pattern: SAVE asks, SAVE AGAIN does it, HOME backs out. LAB's overwrite
  (`OVERWRITE U01?` over `SAVE AGAIN` in the alert colour) set it; SETTINGS' RESET (`RESET?`, the
  popup `RESET ALL?` over `SAVE AGAIN`), a foreign store's format (`FORMAT?`, `WIPE STORE?`) and
  SONG's discard and delete page follow it, as CHIP's `OVERWRITE USER n?`, MIDI learn's
  `CLEAR ALL?` and EDIT + REC's replace already did. No encoder ever confirms: an encoder is turned
  by accident, spun fast or nudged while reaching for another, and a detent has no "are you sure".
  On SONG's question SELECT and ALGORITHM are not taken at all (the help card lists only SAVE YES
  and HOME NO), so neither the SAVE nor the turn that opened the page can answer it. Moving SELECT
  off a SETTINGS item drops its question, so the second SAVE has to be on the item that asked.
- SIDS' unsaved-song question follows it too: DISCARD UNSAVED SONG?, the song's name and SAVE
  AGAIN, drawn by the same `song_view_ask` as SONG's page; SAVE discards the song and plays the
  tune, HOME goes back, SELECT and ALGORITHM are taken for nothing. Its old "save it first"
  answer is gone: SAVE cannot mean both the safe answer and the destructive one, and a third
  control for the safe one would be the encoder the pattern removed. SONG's LOAD and NEW do the
  same (to keep the song, back out and save it), so the two questions read and answer alike.

### Screen layers and view stack

- The layers (app/screen.c, app/screen.h): a wipe reveals `SCREEN_WIPE_ROWS` rows a frame (4: 5
  rows of 30 cells, 19.3 KB, 12.8 ms of SPI, inside the 20 ms budget), behind a one-row white edge;
  a banded cut `SCREEN_BAND_ROWS` rows a frame with no edge (6 rows, 23 KB, 15.4 ms, a full screen
  in 5 frames). The raster moves every other frame (`SCREEN_RASTER_FRAMES`): a step recolours the
  116 border cells (15.5 KB and 10.3 ms of SPI), so 5.2 ms a frame on average. The border's cells
  carry the view's text (MODEL, the first digits): purple on black is 2.6:1, so the band that would
  be purple is light grey (6.9:1) for readability; the ramp itself stays. The toast: large text (2
  times the font) on `SCREEN_TOAST_ROW` and the row below it, `SCREEN_TOAST_LINE` characters a line
  at most (13); a text of more than a line breaks at a space into a second line above (rows 25-28),
  or when its words do not fit two lines, ordinary text on one row. The popup opens and closes
  `SCREEN_POPUP_STEP` rows a frame (3: 78 cells). The block cursor is on for `SCREEN_BLINK_FRAMES`
  frames, then off as long (8 frames: 320 ms at 25 fps).
- A banded cut (`SCREEN_BANDS`, the help card's close) reveals the view below `SCREEN_BAND_ROWS`
  rows a frame, top first, with no edge row. A reveal (`screen_reveal`, the boot's title card
  changing its whole look) wipes the same view in anew but keeps the stack, the focus and the
  capture.
- The view stack (app/screen.h): a view is a table of functions in flash (enter, exit, input,
  compose, changed); the view on top has the focus, is composed and gets the events, and a pop gives
  the view under it the focus back with its state as it left it. Push and pop are for input handlers
  and the code that drives the screen: from a view's enter or exit the screen refuses (-1). An event
  goes to the capture first (a modal grab such as MIDI learn, which sees HOME too and may take it as
  cancel), then the global handler (HOME), then the view on top; 0 from all of them lets the caller
  fall back on the panel's own mapping. A capture belongs to the stack as it was when set and is
  released when a pop takes the stack below that depth. One slot past `SCREEN_DEPTH` is kept for the
  help card (`screen_push_over`), so a held HOME shows it over a full stack. A view composes only
  when its changed function says so (or it has none) or the screen forces it (a switch,
  `screen_redraw`, while a layer runs and on the frame after), so an idle screen sends nothing; a
  compose that leaves a cell alone keeps whatever the grid holds. The layers are run by one test of
  `layers`, so a frame with none costs that alone. The popup's state sits after the screen's other
  fields: the views reach those through small offsets, which it must not move.
- A view pushed with `SCREEN_OVER` (MIDI learn's frame) comes in at once and leaves the overlays of
  the view under it on the grid, there and back: that view goes on showing, and clearing them would
  resend every cell they covered.
- The cover (`screen_cover`, what the view on top draws over the view under it) and a showing
  toast's text are left out of a view's budget (`screen_pending`); the cover's cells count with the
  layers' (`screen_layer_cells`) for the frame it was set in, and a toast of no time covers nothing.
- Text over a pixel region (a painter's, SCENE's RED MOON RITE, or a bitmap) is drawn by the
  region's run like text anywhere else, big text's pieces included. Before, the region's run drew
  only the 8 x 8 font's glyphs, and a big piece's code has a blank one: a two- or four-row toast
  over RED MOON RITE (its name, with its art or without, and the art hint) showed as a box of its
  background colour, black on yellow read as yellow on yellow (the owner, on the device,
  2026-11-15).
- A four-row toast covers only its lines' cells: the second line's width is its own
  (`toast_last_w`). It covered the first line's width on both, and a view that leaves covered
  cells to the screen (RED MOON RITE) kept whatever the cells beside a shorter second line held:
  the wipe's white edge, a block after `ART: LIBRARY`.

### View dispatch and budgets

- The menu's frame is `MENU_FRAME_CELLS` cells (178): a scroll's third line waits a frame, so a
  scroll over the shorter menu's action lines stays within 15.1 ms. The MIDI page draws `MIDI_LINES`
  lines per frame (2): the compose's cost is its ui_poll's. Every frame the instrument's state is
  compared with the last frame's: a change of octave, effect slot or algorithm shows a toast,
  whatever made it (panel, menu or MIDI), and a chip model change also runs the raster over the
  border; not while the boot shows, which nothing draws over. A control's own popup says what it
  changed: no toast then.

### The views' files

- `app/views.c` is the router: init, the setters, `views_flow` (boot, HOME, the first-run tour),
  `views_buttons`, `views_note_keys`, `views_encoder`, `views_frame`, `views_update`,
  `views_leds`, the menu's rows and the SAVE and GLO gestures. The pages and the popup's words
  live beside it and share internals through `app/views_int.h`, the way `live_int.h` does for
  `live.c`: `views_menu.c` (the home menu's input and drawing, and `views_big_menu_compose`,
  which SETTINGS and MIDI reuse), `views_status.c` (STATUS and the `views_look` snapshot the
  menu and STATUS compare each frame), `views_settings.c` (SETTINGS' rows and page),
  `views_midi.c` (the MIDI page's rows and page), `views_song_menu.c` (the song menu's pages,
  canvas drawing and load/new/save/delete steps, `song_refused`) and `views_popup.c` (the
  popup's name, value and bar for every control and menu row).
- Code the router calls from one place stays in `views.c`, where it was inlined before the
  split (`settings_save`, the format and reset steps, `song_step`): across files the toolchain
  cannot inline, and those calls cost 60 to 130 bytes. `song_state` and `views_octave_text` are
  `static inline` in the header for the same reason. `views_song_menu.c` and `views_popup.c` are
  built at `-Oz` and the other new files at `-Os` like `views.c`; the image is 16 bytes smaller
  than before the split (577,136 against 577,152; `.text` 528,912 against 528,928; RAMTEXT
  44,864 unchanged), and the popup's input budgets in `screen.rs` still pass.

### SPI and frame budgets

- A frame's SPI is priced as the panel's bus runs: SPI1 at 60 MHz / (4 + 1) = 12 MHz
  (platform/fm1/lcd.c), 128 bytes a cell (8 x 8 RGB565 pixels) and 11 command bytes to open each
  window (platform/fm1/lcd.h, `LCD_WINDOW_COMMAND_BYTES`; `WINDOW_COMMAND_BYTES` in emu-gate's
  screen.rs, `WINDOW_BYTES` in sidou-tests' main.rs). `SPI_BUDGET_MS` is 20 ms: at most about half
  of a 40 ms frame goes to SPI (docs/art/README.md).
- Every transition frame (wipes, banded cuts, the raster, a toast during a wipe) is held to the SPI
  budget and to the wipe's rows plus its edge (`assert_within_transition_budget` in sidou-tests'
  screen.rs). A wipe frame sends its `SCREEN_WIPE_ROWS` new rows and its edge row at most, so the
  view under a wipe must hold still; a wipe that has not started and ended in `WIPE_FRAMES_MAX` (40)
  frames fails (sidou-tests' main.rs).
- The test `drain` (sidou-tests' main.rs) renders every run it hands out, as platform/fm1/ui.c does,
  because a painter region (RED MOON RITE's) takes each tile's hash as it is painted; a drain that
  only counted runs would leave those hashes stale. The run buffer is `u32`-backed so it is 4-byte
  aligned, as grid_render_run takes it.
- The raster ramps the border, which carries the view's text, so its purple band is drawn light grey
  there (`ramp_under_text` in sidou-tests' screen.rs).
- A frame's cost is counted per compose, not per 40 ms of time: from its compose (ui.c's
  `last_compose`, stamped as the compose starts; its cells go out in later `ui_poll` calls) to the
  next one's. A window of time can hold the tail of one frame and the whole of the next, which no
  frame sends. The stamp is read every 100 us: a compose's own call is longer, so its cells are
  never counted before it. A sent cell is a 128-byte window body, each window 11 command bytes
  (platform/fm1/lcd.h `lcd_count`).

### Grid and large text

- The 240 × 240 screen as 30 × 30 cells of 8 × 8 pixels (app/grid.h, app/grid.c). Only changed cells
  go out: grid_next_run hands out the changed cells one run at a time, a run being horizontally
  adjacent changed cells on one row (one LCD window). A cell can carry a pixel overlay:
  `GRID_OVERLAYS` at once (255: LIVE's three scopes take about 240; one costs 10 bytes of RAM, 2,550
  bytes total). Large text draws each character scale × scale cells (2 or 3), from the same 8 × 8
  font: a cell's code is its part's (a piece, `GRID_BIG_FIRST`..) and the grid keeps the character
  it is a piece of. Dirty cells are marked against the composed cell, not the shown one: comparing
  with shown_ch/shown_attr saves nothing while a screen clears before it redraws (1 % more main-loop
  instructions per composed frame). The cell arrays are word-aligned for may_alias access
  (dirty4's).
- Static grid cells in .pool section.
- Version string checked: SIDOU_VERSION must fit `VERSION_CELLS` (9).
- Grid run must fit LCD buffer: GRID_RUN_PIXELS <= LCD_BUFFER_PIXELS.
- `platform/fm1/ui.c` draws LINK over the bottom-left corner's two cells while a Live Link session
  runs (on the panel only).
- The test model (sidou-tests' grid.rs) decodes a grid_bitmap's runs itself rather than through
  app/grid.c, and works large text out with divisions, so the composed frame is an independent
  reference (`Screen::composed_from_scratch`).
- A region that grows or shrinks over the same bitmap cells sends only the cells it adds or leaves,
  so a picture revealed a few columns a frame (the boot title card's wipe) sends each cell once.
- The overlay pool holds `GRID_OVERLAYS` slots, between 240 and 255: LIVE's three scopes of 20 x 4
  cells take 240, and a slot index still fits the u8 each cell keeps.

### Font

- 8x8 glyphs, top row first, bit 7 the leftmost pixel; ASCII 0x20..0x7E (lower case drawn as upper
  case) and the graphics after; every code 0x00..0xFF has a glyph (`GLYPHS`), blank unless the sheet
  draws one (app/font.h, app/font.c). The firmware keeps codes 0..`FONT_LAST` (0xDC) in .rodata,
  read by the renderer only; the codes above are blank and never drawn, so `compiled_glyph` returns
  blank for them.
- The table is 4-byte aligned because grid.c tests a glyph for blank as two words.
- Glyphs whose shape is forced at 8x8 with 2-pixel strokes (a dot, a tick, a bar, or a sans-serif
  stem whose only difference from font8x8 is its serifs: `.,:;'`_|IT`) may sit within 5 pixels of
  font8x8_basic; every other glyph must be at least 5 pixels away or it would be a copy. Each forced
  glyph is justified in docs/art/README.md ("Provenance and licence"). font8x8_basic is public
  domain and used as test data only.
- Box lines are 2 pixels thick through rows 3-4 and columns 3-4, so frames join up at the cell
  edges. Dither levels are ordered: each adds pixels to the one below it.

### Widgets

- A menu at scale 2 (a line is up to 60 cells) draws the lines whose text changed since they were
  drawn, the selected one first, while what the grid has pending (grid_pending) leaves room for
  another line within the budget (0: no limit); the first line makes progress even while a view
  switch has old cells pending. Rows in force_rows are drawn regardless of budget unless force_rows
  includes MENU_BUDGET_FORCED. Deferred forced rows are invalidated so the next call restores them.
- The menu's selection is a reverse-video line, not a blinking cursor, so a waiting menu sends
  nothing; a blinking 2 x 2 cursor would cost 2 windows a blink (emu-gate allows at most 2 in 16
  frames). In sidou-tests' widget.rs, four 90-cell lines at scale 2 in a budget of
  `MENU_BUDGET_CELLS` (190) draw two a call, the selected one first, the other two in the next; what
  something drew over is drawn again regardless of the quota.

### Panel

- The note keys have no velocity: 127 sounds as velocity off does, whatever the preset's velocity
  target. The MASTER pot's gain follows a change of `PANEL_MASTER_HYSTERESIS` counts (4: 0.4 % of
  the travel, no audible step on the audio taper); the popup only a turn of `PANEL_MASTER_POPUP`
  counts from where the pot last rested (16: 1.6 %), so a reading that wanders by up to 15 counts at
  rest may nudge the gain but never shows it. The last `PANEL_MASTER_END` counts at either end read
  as that end (8): 0 and 1023 land exactly, and a pot resting there holds them through the noise.
  The asks are at least `PANEL_MASTER_ASK_GAP` calls apart (12: 120 ms at `LIVE_TICK_HZ`, three 40
  ms frames), so the screen opens the popup only in a frame without an ask, and a turn that landed a
  change every frame does not keep it shut. A character control's detent moves
  `PANEL_CHARACTER_DETENT` steps (4): 32 detents end to end, as a slot's. GLO's layer: keys 0-2
  mute voices 1-3, keys 3-5 solo them.
- The song buttons' ids (LFO 5, GLO 7, ARP 10, SEQ 11, PLAY 12, REC 13) are Felucca's and not yet
  confirmed on a SIDOU unit (docs/hardware-test.md); `the_song_buttons_have_feluccas_ids`
  (sidou-tests' panel.rs) checks them. `panel_quiet_keys` exists for the song views' jam: a view
  takes keys, and a note they already sound is released.
- The views set the panel's page before and after each event; panel_knob_param reads that page, so
  MIDI learn binds exactly what the panel turns. During a song CHIP's A tab edits the song's setup
  (keys_route.song_want) and the panel page is PANEL_PAGE_NONE, so learn binds nothing and says SONG
  SETUP: NO CC. What Amount, A and B do per algorithm comes from core/fx/fx_slots.h; an unused field
  keeps its generic name.

### Themes

- Two themes: HIGH CONTRAST (the default, black with white values, light grey labels, dark grey for
  inactive) and C64 (blue background, reverse-video menu bars). A view never names a colour of the
  16 for a purpose of its own: it asks the theme for the role (`t->value`, `t->knob[0]`) and builds
  its cell attributes with `THEME_ATTR`. `THEME_ACCENT`: a popup colour that takes the accent of the
  control (the knob's colour).
- The theme's roles pass the WCAG 2 contrast ratio: 4.5:1 (`WCAG_AA_TEXT` in sidou-tests
  theme.rs) for small text, 3:1 (`WCAG_AA_LARGE_TEXT`) for 2x text and accents. An id the firmware
  does not know is the default theme, and a new instrument has it.

### Sine

- Integer only, from a quarter-wave table in flash (65 entries, sin(2π i / 256) × 127 for
  i = 0..64, app/sine.h); symmetry gives the full turn.

### Value popup and toasts

- The popup box's rows: the name from row 1, the value from row 4, the bar on row 7; the bar is 24
  cells of 8 pixels (`BAR_CELLS`, `bar_px_of` in sidou-tests' popup.rs). The tests use STATUS for
  knob popups because LIVE and CHIP light their knob label instead (`status_ui` in sidou-tests'
  popup.rs); MASTER's popup opens over any view.
- A popup is whole after 3 rows a frame, following any raster or wipe that runs. It stays while the
  control keeps changing and closes `SCREEN_POPUP_MS` (25 frames) after the last change, again 3
  rows a frame, bottom first.
- A popup over any view sends at most 200 cells a frame (`POPUP_FRAME_CELLS` in sidou-tests
  popup.rs); the menu, scrolling and under a popup, at most 176 cells and 15.10 ms of SPI
  (`MENU_FRAME_CELLS`, `MENU_SPI_MS`).
- The two-chip menu item names fit 12 characters at 2x. The toast is one line of at most 13
  characters at 2 x 2 cells on rows 27 and 28 in reverse video; longer text breaks at the last space
  that fits onto rows 25 to 28; text that cannot break into two lines of 13 is ordinary text on one
  row.
- `a_turn_after_boot_opens_the_master_popup_mid_travel` (sidou-tests' popup.rs) plays the boot and a
  turn a tick at a time (four ticks a 40 ms frame): the pot read at power-on, resting with noise,
  then a slow turn whose landed changes come every frame. The screen opens the popup only in a frame
  without an ask (`popup_step`), and on the FM-1 it stayed shut until the pot reached an end, where
  the reading stops changing; the test requires it open within 15 frames of the turn starting.
- The MASTER pot test models ADC noise with an LCG (`noisy_pot_reading` in sidou-tests' panel.rs)
  and turns at a count a tick and at 40 a tick, so slow and fast turns ask for the popup and the
  gain lands within `PANEL_MASTER_HYSTERESIS` (exactly at the ends).

- SCL's change of the selected effect slot is a popup, not a toast (2.1: a reviewer read the
  small `SLOT MOD` as a fault): `ask` `ASK_BASE | ASK_SLOT` (`views_popup.c`), on every view that
  does not show the slot (LIVE's band and LAB's FX page do). The popup's name is the slot (`MOD
  SLOT`) and its value the effect (`CHORUS`, `OFF`): the value is 12 characters at most and
  `DIST: OVERDRIVE` is 15, so the slot and the word `SLOT` go in the name. Algorithm changes
  (from MIDI or the page) keep their toast.

### The value popup's budgets

- The popup gate (emu-gate screen.rs) turns K1 once (the popup opens, holds a second and closes: 3
  rows, 78 cells, a frame each way, within `POPUP_OPEN_FRAMES`, 70), then every other frame for a
  second, then holds it static, over LIVE and SCENE with a note held, STATUS, the menu, CHIP and the
  MIDI page. K1 opens no popup over LIVE and CHIP (they highlight the knob), so the MASTER pot,
  whose popup shows everywhere, stands for it there. A static popup draws its box again only when
  the view under it composed and sends nothing; LIVE, SCENE and the MIDI page move on their own, so
  their windows are not counted. The bounds are about 15 % over the measurement with the large text
  (most cells a frame 132, 158 over RULE 30; worst SPI 11.3 ms, 13.6 over SCENE; busiest `ui_poll`
  30.7k LIVE, 33.7k STATUS, 36.5k menu, 35.4k CHIP, 31.3k SCENE; a static popup's extra a frame 7.3k
  over LIVE, 12.5k over SCENE, about 0.15k elsewhere): `POPUP_WORST_POLL` 42,000,
  `POPUP_STATIC_EXTRA` 15,000.
- A turn that asks for the popup: the input's call (`ui_encoder`, which stores the ask) within
  `POPUP_INPUT`, 256 (250 until 1.6: the filter envelope's check on the cutoff path brought K1 to
  250 on LIVE and over the menu; raised by the owner's decision, 2026-11-04), and the busiest pass after it (the frame asks the views for the text and draws
  the popup's first rows) within `POPUP_PASS`, 70,000. Measured: K1 218 on LIVE and STATUS (234 over
  the menu, 230 on SCENE), K2 170 to 186, ALGORITHM 166, SELECT 129; the busiest pass 37.2k on the
  views that compose little and 59.8k on SCENE. K4 (the preset) loads a preset and is no popup's
  cost (1,185 and a pass of 89k over LIVE). CHIP has its own bound (`CHIP_INPUT`, 245).
- **A popup of another knob replaces the shown one a band a frame** (`popup_draw`'s `swapped`):
  swapping a whole open popup (252 cells, most of them new when the name and its large text change)
  sent 211 cells in one frame with nothing else moving (STEP's GROOVE page, K2 then K1; 229 with
  the view's own cells), over the 200 a frame. A knob with another name or colour now replaces the
  popup in three bands, the name (rows 0 to 3, at most 112 cells), the value (4 to 6) and the bar
  with the foot (7 and 8). The bands not yet replaced are drawn again, when the view under the
  popup composed, in what the popup showed: the source is asked again for the earlier ask
  (`old_ask`, one byte; a copy of the old face cost 29 bytes of the RAM region, which has 8 over
  its floor of 5,120), so the old value shown is the old knob's value now. The covered cells
  claimed to the views are the band's. A turn that arrives meanwhile waits in `popup_ask` (the latest wins and is
  read when the swap ends), so no frame holds two swaps. The cost: for two frames the value is
  the old knob's under the new name. A turn of the same knob (same name and colour) changes only
  its value and bar, in one frame as before. The sweep in `popup.rs` and STEP's test turn a second
  knob at every frame of the first popup's life; SCENE is left out of the sweep, whose own plasma
  draws between frames in the host's count.
- `POPUP_GONE_MS`, 2 s: a popup closes a second after its last detent, plus the three frames it
  takes to close, with room. The gates of what a view itself costs when a control changes clear the
  popup's source (`without_popups` in emu-gate): its hundreds of cells would drown the view's.
- The MIDI page's busiest `ui_poll`, `MIDI_PAGE_WORST_POLL` 23,000, is about 10 % over the
  measurement (20.6k, the wipe that opens it; an edit of MODE 20.3k). The large list stays within
  190 cells a frame and does not blink.
- The MIDI page opens within a ui_poll of 23k instructions: the blank, the title bar and the help
  first, then two lines a frame. LOAD lists the built-in SIDOU LOOP first, marked with a dot, then
  the store's files, eight a page; DELETE does not list it.

### LCD goldens

- The goldens in emu-gate's `tests/golden/lcd/` are 4-bit indexed PNGs in the art palette
  (docs/art/README.md), the panel's RGB565 truncation of it, so every pixel of the screen must be
  one of the 16 colours. `SIDOU_LCD_GOLDEN_UPDATE=1` rewrites them; a mismatch writes the screen as
  `<name>.actual.png` into the fm1 build directory.
- A PNG is written whole under a name of its own and renamed into place: two tests that write the
  same `<name>.actual.png` (the golden test on a mismatch, the song pages' review test always) never
  leave a torn file for the reader.
- Cells left out of a comparison are painted blue in both images. The version text changes with
  every release, so it is masked: the status screen's (row 2, right-aligned before column 21;
  platform/fm1/ui.c asserts at compile time that "V" and the version fit those cells), the boot
  prompt's banner (row 3), the title card's version line and About's 2x heading.
- A shot is taken half way between two frames (`to_mid_frame` in emu-gate common): the panel then
  holds a whole frame, and what follows starts at the same phase every run. `settle` waits 700 ms
  first, long enough for a wipe (8 frames) or a raster (14 frames) to end.
- HOME acts on its release, at the next frame (app/views.c `views_flow`). The wipe and budget tests
  hold it two frame periods (`tap_home` in emu-gate screen.rs), so the frames that follow are the
  navigation's and the time to the middle of a frame stays where the goldens were made.
- The LIVE reference shot waits for the boot's last rows: the boot can end with rows still to go out
  (a frame sends at most `LIVE_VIEW_FRAME_CELLS`, 200).
- The preset's cutoff is off K1's table: the highlight test turns K1 one detent first, so that the
  turn back lands where it started.
- The C64-theme golden starts its note on the views' frame 139, and About's goldens are taken at its
  animation's frames 9 and 40 (the first page whole: its last line at full brightness from frame 26,
  the heading fading from 80). The tests wait for those frames, so the shots do not move when the
  menu gains items.

### LCD budgets

- `SPI_HZ`, 12 MHz: platform/fm1/lcd.c runs SPI1 at 60 MHz / (4 + 1). `SPI_BUDGET_MS`, 20:
  docs/art/README.md allows at most about 20 ms of SPI per 40 ms frame at steady state.
- The wipe test (emu-gate screen.rs) samples the panel every frame from half way between two frames
  and classes each cell row as the view under the menu's, the menu's, both, the wipe's white edge or
  neither: every sample must be the menu over the view with at most an edge between them.
- The raster on a chip change is checked on the left border: screen_ramp's bands in order (its
  purple band shows as light grey there) against the status screen's ring in the theme's dim colour.
- An idle frame composes nothing (app/screen.h): the views compare what they show with their last
  compose, and the polls between frames (about 390, one per wake-up) return at once with nothing to
  send. Measured 6.6k instructions a frame on the status screen (37k when every frame composed);
  bounded at 7,500. One note on the status screen is one run of two or three cells, under 1 ms of
  SPI, and costs one compose (about 26k) and the run over idle: under 30,000. The idle menu sends at
  most 2 windows in 16 frames: its selection is a reverse-video line that does not blink.
- A wipe sends each row that changes once and its edge row once more (at most the screen and 8
  rows), and renders a full screen (about 580 instructions a cell) and the edge rows: under 800k
  over idle. A raster step sends the 116 border cells every other frame. Every transition's
  `ui_poll` stays under 100k.

### View tests

- `Ui::press` runs the frame's flow step after a HOME tap, because HOME acts on its release. `Ui::frame` runs views_idle until it reports no work,
  as platform/fm1/ui.c does (RED MOON RITE's scan).

### The ergonomics harness

- The harness (`host/crates/ergo`, TESTING.md "The ergonomics harness") drives the firmware in
  fm1-emu and never touches a USB or MIDI device. It includes emu-gate's `common` by path rather
  than copying it, so both drive the same machine; its runs are independent, each in its own
  `Machine`, and spread over every core with the results kept in the items' order.
- It is deterministic: nothing reads a clock or a random number, so one journey captured twice gives
  the same frames, audio and sidecar byte for byte, and docs and videos regenerate only when the UI
  changes. `--capture full` stamps each audio sample from the cycle its DMA half finished playing
  (`half_played`), so frames and audio stay in exact sync.
- An idle screen composes nothing, so its last frame never gets 20 ms old: after 80 ms of looking
  for the mid-frame point, the harness takes the phase as it is. Expectations are polled every frame
  for up to about 3 s (a toast or a popup shows within a few frames, a wipe or a card takes longer).
- Every threshold lives in `config.rs`, overridable with `--config FILE`, each from one of three
  sources: psychophysics (textbook just-noticeable differences, rounded), a standard (WCAG, ISO) or
  this project's judgement, to be tuned in review:
  - Readability: the FM-1's lit screen is the player's measured width (240 px across it, 0.0975 mm a
    pixel). Play-time text is at least the 2x font, 1.56 mm: ISO 9241-303 and common guidance ask 3
    to 5 mm at arm's length for handheld displays, so this is already the compromise the screen
    forces, and it keeps play-time text off the 0.78 mm 1x font. Contrast follows WCAG 2.x AA,
    normal size for 1x, large for 2x and 3x.
  - Knobs: pitch JND 3 to 6 cents for a trained listener on a steady tone (Moore); a cutoff step
    worth a detent at about a quarter tone on a sustained saw; level JND about 1 dB (Jesteadt et
    al.); brightness (spectral centroid) 5 %, about 85 cents, with a 6 % noise floor for dead zones
    (fixed-note captures jitter that much); timbre 1.5 dB RMS between log spectra, above what the
    same note differs by from one window to the next, because centroid and level miss tone changes
    the spectrum shows. A knob needs 20 to 100 distinguishable positions (no step under 1 % of the
    range); a cutoff step over a third of an octave sounds stepped; a level step over a halving (6
    dB) is a jump; step sizes spread over 0.5 (std over mean) mean some are twice others. A K1
    sweep covers at least three octaves of cutoff, or it cannot open and close a sound. A full sweep
    takes at most 64 detents (under three turns of a 24-detent encoder, a sweep a hand makes in a
    second).
  - Tasks: a common task needs at most three actions (the UX pass asked two) and few menu levels;
    the first changed pixel comes within about 100 ms of an input, which still feels immediate
    (Nielsen, after Miller), at the UI's 25 fps; the value popup opens 3 rows a frame, so it is due
    within a few frames.
  - Musical defaults: each factory preset's held note is neither buried nor hot, unclipped, without
    DC and within a reasonable brightness (hard-sync and ring-modulated leads are allowed brighter).
    A percussive preset is judged on its attack and what follows, 20 to 420 ms after the key: it has
    decayed by the end of a long note by design.

## MIDI, SysEx, USB and Live Link

### MIDI interface and polling

- TIMER5 interrupt polls Felucca's USB stack and TRS UART driver (platform/fm1/usb/,
  vendored) each at 2 kHz. Every USB-MIDI packet and TRS byte is pushed onto the ring, stamped
  with `fm1_ticks()` at poll time. The main loop drains the ring through a parser per source onto
  the live state.
- During interrupt-masked operations (flash erase or program), polls stamped late stay out of
  the clock's fit before the drain takes them.
- The MIDI inputs' non-real-time activity includes completed messages and every SysEx byte for
  the store's quiet detector. Clock and sensing do not disturb it.
- FM-1 Live Link runs over USB SysEx; without a session, the main loop pays one test of a
  byte where it would make the session's calls.
- MIDI send runs at 100 Hz: panel parameter changes go out over USB as CCs, NRPNs and program
  changes into the IN endpoint's ring, which the TIMER5 interrupt sends. It never waits: no room
  means the change stays pending; no host means the change is dropped.

### MIDI input ring

- The ring moves entries from the TIMER5 interrupt (polls USB and TRS UART at 2 kHz) to the
  main loop. It holds 256 entries; 256 TRS bytes are 82 ms at 31,250 baud.
- Single producer, single consumer, one core: the producer is an interrupt that preempts the
  consumer. Each index is written by one side only; compiler fences keep an entry's stores
  before the index store that publishes it, and its loads before the index store that hands its
  slot back.
- A full ring drops the new entry and counts it in `lost`; so does the producer for input it
  lost before the ring (`midi_ring_lose`).
- Each run of losses with no successful push between them is one gap and starts a new `epoch`;
  every entry carries the epoch it was pushed in. The consumer sees exactly where input went
  missing: between two entries whose epochs differ (by 1: a gap needs a push to end it), or
  after the last entry if the ring's epoch is ahead of it.
- A gap also says whose input it lost (the sources' bits: `in_gap` until the entry after it
  carries them), so a SysEx transfer on the other port goes on. The USB side never loses: it
  leaves a packet in the endpoint (the host is NAKed and retries) while the ring has less room
  than a packet's events.
- When input is lost, the parsers of the sources that lost input restart, every note is
  released and the controllers reset (bend centred, wheel and pressure 0) exactly where the gap
  is, so what came before it is taken whole, what was cut by it is dropped (a message is never
  completed with bytes from after the gap), and a note-off or a bend back to the centre that may
  be among the lost cannot leave a note hanging or bent. The other source's parser goes on, so a
  SysEx frame on it is not cut by the gap.

### MIDI parsing

- The parser is a state machine that processes one byte at a time. Running status allows
  channel messages to omit their status byte. Real-time bytes (F8..FF) are reported where they
  occur, even inside another message or a SysEx, and change no state.
- SysEx (F0 .. F7) is passed byte by byte to the callback: `MIDI_SYSEX_START`,
  `MIDI_SYSEX_DATA` for each, then `MIDI_SYSEX_END` or `MIDI_SYSEX_ABORT` (the status byte that
  cut it short; an F0 inside aborts it and starts a new one). Real-time inside it is not part
  of it.
- System common (F1..F7) cancels running status. An incomplete message is dropped when a new
  status byte arrives. Note-on with velocity 0 is reported as note-off.
- One parser per source (TRS, USB), because sources interleave: a TRS message arrives a byte
  per 320 µs, so USB messages come between its bytes, and a parser shared by both would take a
  USB status byte as the end of the TRS message.
- USB packets go through `midi_usb_bytes` first (the 32-bit word read little-endian: CIN in
  bits 0..3, cable in bits 4..7, MIDI_0..MIDI_2 in bits 8..31; the CIN gives the byte count),
  so both sources share the one parser implementation.

### MIDI clock follower

- Estimates tempo and phase with a least-squares line through the last 96 clocks (four beats,
  `MIDI_CLOCK_WINDOW`): stamp = a + b × clock number. A fit, not a second-order loop (PLL),
  because the fit's slope is a weighted average of the intervals, so it never overshoots a
  tempo step or ramp where a PLL rings, it locks in known time with no state to settle (exact
  for a steady clock however few clocks), and for the input's bounded white noise (TRS poll's
  0.5 ms, USB's 1 ms frames) a line's least-squares fit is the best unbiased estimate.
- Four beats, not two: the bounds (0.1 % tempo, 1 ms phase) must hold from two beats after the
  clock starts, when 48 clocks are fitted, and 48-clock fit is at its limit; clocks in USB's 1
  ms frames give up to 0.085 % tempo error at 200 BPM. Grown to 96, the error halves once four
  beats have run.
- The cost: the fit lags a ramp by about two beats (the window's middle), settles a step within
  four, and its ring takes 768 bytes. The x axis is the clock's number since start, so a clock
  left out (a hold's) leaves a hole rather than shifting the clocks after it.
- Holds mask flash erases (up to 35 ms): TRS bytes that arrive meanwhile are stamped late,
  together, at the first poll after. The caller reports each hold (`midi_clock_hold`) before
  feeding the messages it stamped late; clocks stamped from the hold's start to one clock
  period after its end count for the song position but stay out of the fit. A clock more than
  300 ms late (`MIDI_CLOCK_LOST_MS`) is lost: the fit is dropped, the next clock starts a new
  one.

### MIDI sync timing

- Every call lands `MIDI_SYNC_DELAY` samples (352, 8 ms) after its clock reached the jack: the
  block being heard and the next (already rendered when the command is sent), plus the stamp's
  age (the poll, the drain, up to 96 samples). A constant a sequencer can compensate for.
- The stamps are `fm1_ticks` (24 MHz); the player counts samples. `midi_sync_anchor` ties the
  two once a block: the block that starts at sample `samples` was rendered at tick `ticks`.
- The player's samples stop while a flash hold masks the interrupts and the ticks do not, so
  the clock's fit is kept on the ticks' time line and its times turned into the player's
  samples by the latest anchor. The commands and clock out are in the player's samples.
- The frame period (`midi_clock_frame_q16`) lands tracker rows on the clock; Funktempo uses the
  pair's average; when late, the next beat is shorter by the lateness spread over its frames,
  at most 1 %.

### MIDI out

- Diff-based: `midi_out` keeps every parameter's value as it last saw it (`live_param_get`)
  and compares.
- `midi_out_local` takes the changes since the last look as the panel's (anything but MIDI
  input): they are pending. `midi_out_remote` takes them as MIDI input's: the sender has the
  value already, so they are never echoed, on whichever port they came in (TRS or USB), and a
  pending panel change of the same parameter is dropped (the last change was MIDI's).
- The caller looks locally before taking MIDI input and remotely right after it, once for a
  whole pass of input when nothing else changes a parameter meanwhile.
- A look compares the first 42 parameters two at a time, as words: `seen` is word-aligned and
  says so (`__builtin_assume_aligned`), or `-Oz` loads each pair as two halfwords and splices
  them. Two looks a CC, so the map CC flood went from 4.97M/s to 4.79M/s of 5.0M (2026-12-04).
- `midi_out_tick`, once per 10 ms tick, takes a local look, then sends what is pending with
  each parameter's value at that moment: at most one message per parameter per tick, the latest
  value winning, at most `MIDI_OUT_TICK_PACKETS` (16) packets a tick, round robin over the
  parameters so none starves; the mod target first, since it says what CC 1 is (the pulse width
  or the wheel), and nothing before it while it waits for room.
- What does not fit (the budget, or the room the caller has) stays pending, one flag per
  parameter: nothing queues beyond that. Cold expert metadata or restoration halves the tick's
  packet budget.

### MIDI encoding

- A parameter's CC, value `midi_map_to_cc`. A parameter of more than 128 values (cutoff, pulse
  width, volume) goes as its NRPN instead, at full resolution, when the high-resolution option
  is on.
- A parameter with no CC (the bend range, the expression targets) always goes as its NRPN, and
  so does the pulse width while the mod wheel drives another target (CC 1 is then the wheel's).
- An NRPN is four CCs: 99 the MSB and 98 the LSB of its number, 6 the value's MSB and 38 its
  LSB (value >> 7, value & 127), the order `midi_map_cc` applies at full resolution and, for a
  small parameter, at the LSB. No null NRPN follows.

### The published map

- One table row per parameter, with its CC (7-bit) and NRPN (14-bit), range, curve and
  default.
- A CC sets the parameter through its curve: `LINEAR` spans the range, value × max / 127
  rounded (needs max >= 127); `STEPS` divides 0..127 evenly among the values, value × (max +
  1) / 128 (needs max < 128); `WALK` lands on the positions of the knob's walk, so the CC moves
  as the knob does and 0..127 reaches every position.
- An NRPN carries the parameter's own value, MSB × 128 + LSB, clamped to its range: the full 11
  bits of the cutoff and 12 of the pulse width.

### NRPN data entry

- CC 6, 38, 96, 97 apply a parameter selected by CC 99/98 (or RPN 101/100).
- For a parameter of more than 128 values (max >= 128) CC 6 applies the MSB at once (the LSB
  taken as 0) and CC 38 refines it.
- For a smaller one (max < 128: the value is all in the LSB) CC 6 only stores the MSB and CC 38
  applies the value, so a sender's 6 = 0, 38 = v never passes through 0 (a chip model reset, a
  silent waveform, a cut envelope). CC 6 alone does not change such a parameter: send CC 38, or
  the plain CC.
- `midi_map_cc` keeps the selection (CC 99/98, RPN 101/100) and data entry state (CC 6/38,
  increment 96, decrement 97) per channel, for one input (a `midi_map_port` each). The NRPN/RPN
  state is per channel and per source (TRS and USB separate).

### MIDI learn

- Binds CCs to parameters at run time, over the published map, added to it (the parameter's own
  CC still works); a learned CC wins (if it was another parameter's CC, it now drives the
  learned parameter only); one CC per parameter and one parameter per CC (learning a parameter
  again moves it to the new CC, learning a bound CC for another parameter moves the CC); the
  value goes through the parameter's curve and range from its map row.
- Learnable CCs are 0..119 but bank select (0, 32), data entry, increment, decrement, NRPN and
  RPN (6, 38, 96..101): `midi_map_cc` takes those before any binding.
- Every lookup is O(1): a CC's binding is one byte of `cc_row` (its map row), a parameter's one
  byte of `param_cc`. The bindings are omni (a learned CC means the same on every channel and
  on TRS and USB). An armed learn with no step for 10 seconds is cancelled.

### LEARN frame

- Drawn over the view underneath (which keeps showing the instrument), covering rows 20-25. It
  takes the panel's events first (`screen_capture`): K1-K4 pick the knob's parameter instead of
  turning it; everything else (the note keys, SCL, OCT, FX, on CHIP SELECT and ALGORITHM) goes
  on as usual.
- The frame's compose calls the view underneath first, then draws the frame over it; it covers
  its cells (`screen_cover`) so the view underneath that holds to a budget (LIVE, SCENE) leaves
  them alone and counts what the frame sends this frame. It clears the overlays the view
  underneath draws on its cells; the others stay, there and back (`SCREEN_OVER`).
- The frame's input passes SELECT and ALGORITHM on to CHIP underneath only: the menu's ALGORITHM
  would open a view over the frame, SCENE's SELECT would wipe in a piece under it.

### MIDI modes

- Route input channels.
- OMNI (the default): every channel plays the instrument, on the chip the keys play.
- LIVE: channel N alone plays the instrument; the others are ignored.
- MULTITIMBRAL: channels N, N+1, N+2 are a monophonic part each on chip A's voice 1, 2, 3,
  playing a LAB sound (MULTI's parts, below); channel N+3 plays the instrument, on chip B.
- WHOLE-CHIP A: channel N plays all three voices of chip A with one LAB sound, N's MULTI
  part's (WHOLE A's sound, below): three-voice polyphony, a new note taking the voice whose
  note started longest ago when all three sound. Options: CHORD (one key plays the stored chord) and ARP
  (the held notes cycled on voice 1 in the order they were pressed, a step every `arp_rate`
  player frames, or every 16th of the MIDI clock with `arp_rate` 0, so voices 2 and 3 stay the
  song's). Channel N+3 plays the instrument, on chip B.
- WHOLE-CHIP B: channel N plays the instrument on chip B (all three of its voices); chip A is
  left to the song.
- In MULTITIMBRAL and both WHOLE-CHIP modes chip A belongs to the player, song or not.
- Pitch bend: ±the channel's range (the sound's, RPN 0 sets it per channel), applied at the
  next tick, coalesced.
- CC 74 (cutoff) and CC 71 (resonance) lock chip A's filter to the value, over the song's
  filter writes, until CC 121 or a change of mode.

### MULTI's parts (`app/multi.c`)

- Why: MULTI was in the menu with nothing behind chip A's channels (a review of 1.10 read it
  as "one MIDI channel"). The owner's decision (2026-11-18): MULTI is four channels for a DAW,
  and chip A's three play LAB sounds, not the song's GoatTracker instruments, which a DAW user
  neither has nor sees.
- Not a second `live`: one is 1,232 bytes (five slots of edits, the USER edit, the base sound)
  and the RAM region kept 5,268 bytes over its 5,120 floor. A part keeps only what one voice
  plays: the sound's first layer decoded (76 bytes, the 35-byte table included) and its state
  (24 bytes); `multi` is 348 bytes, in POOL. The RAM region has almost no room on the two-core
  build (8 bytes over its 5,120 floor), so the route (`routing`, 216 bytes, main-loop only and
  initialised by `midi_route_init` over POOL's boot-time zeroing) moved to POOL too, which more
  than pays for what MULTI adds there (the route's per-channel range flag and velocity, the
  page's labels, the hint: 52 bytes). Measured: the RAM region 5,444 free (5,272 before), 5,300
  on the two-core build; POOL 5,248 (5,808 before), both over 5,120.
- Shared with `live.c`, not copied: the vibrato's triangle, the PWM swing, velocity on the
  sustain and the pulse, the wheel's pulse width, the table's next step and pitch are `static
  inline` in `live.h`, so `live.c`'s code is unchanged in shape and `multi.c` calls the same
  arithmetic. `live_preset_sound` writes a preset as sound bytes; a host test holds it equal to
  what `live_sound_get` gives after `live_set_preset`.
- What a part plays: waveform, envelope, pulse width and PWM, the sound's tune and its first
  layer's transpose and detune, vibrato, velocity, wheel and aftertouch targets, and the table
  when it runs on layer 1. Left out: layers 2 and 3 (one voice each), the two LFOs, the filter
  LFO and envelope and the links (they move chip-wide registers three parts would fight over),
  the arpeggio (a part is monophonic), the effect slots (chip B's instrument's), the layer level
  and hard sync and ring (they couple a voice to its neighbour, another part). The test bit is
  kept: a table may use it.
- Program map, bank 0: 0..3 the presets, 4 the instrument's sound as it is (`live_sound_get`:
  the way to send a DICE roll or a sound being shaped to a part), 16..31 USER 1..16 read from the
  store (`user_sound_read`) at the program change. 16..31 leave 5..15 free and match USER n +
  15 at a glance; the instrument's channel takes 16..31 too (`l->user_load`), so one map serves
  every channel. An empty slot or any other number keeps the sound.
- The filter, one per chip: N's sound sets type, cutoff and resonance, and N's wheel,
  aftertouch and velocity move the cutoff where N's sound says; each part routes its own voice
  by bit 0 of its sound's filter voices. One owner is predictable (a DAW user gives track 1
  the filtered sound), and routing per part keeps a dry drum dry under a filtered lead. With no
  type on N's sound nothing is routed: a routed voice with no type is silent on the SID. CC 74
  and 71 on any chip A channel lock it (the route's locks, as before), until CC 121.
- The bend range: the sound's until RPN 0 sets the channel's, and an RPN's range outlasts
  program changes (as the instrument's `bend_range_rpn`).
- With a song: the song keeps chip A and PLAY does what it always does; a part's held note takes
  its voice (`song_ctl_take`: the parts call `taking` with their whole mask whenever it
  changes, and `commit_pass` only folds it in when the keys' mask changes: polling it every pass
  cost about 12,000 instructions a second in a CC flood, and the main loop's flood bounds in
  emu-gate `midi.rs` had 300 to spare) and its release write still goes; while the song plays the parts write no
  filter or volume register and nothing to a voice not held. The jam rule the docs had
  promised, the simplest for a DAW user (nothing stops). A `.sid` tune owns chip A: the parts
  write nothing until it stops; then, and after a song or a change of chip A's profile, every
  part's registers and the filter are written again (`multi_fresh`).
- Cost: the main loop only. A part's note writes 7 registers and the filter up to 4; the 100 Hz
  tick recomputes three frequencies and pulse widths and writes what changed. A dense stream on
  four channels with program changes to USER sounds (each a store read) kept the busiest pass
  under 27,000 instructions of the 120,000 allowance (emu-gate `midi_modes`). The image grew 3,904
  bytes (555,892 to 559,828, 19,688 under the ceiling) with this branch's other changes;
  RAMTEXT did not change (45,024).
- The MIDI page in MULTI swaps OPTION, CHORD 2, CHORD 3 and ARP RATE (WHOLE A's) for four rows
  named by channel (`CH1`..`CH16`, labels written into a static buffer from CHANNEL): three
  parts' sounds, stepped as a program change would, and N+3's, the instrument's PRESETS. Same
  count of items, so the page's budgets and scrolling are unchanged; the popup shows the full
  name, which a 14-character row can cut.

### WHOLE A's sound

- Why: WHOLE A routed and allocated its notes for the song player's jam calls, which were
  never bound: on the device it was silent. A DAW user has no GoatTracker instruments to pick
  either. The owner's decision (2026-11-18): WHOLE A plays one LAB sound on all three voices,
  through MULTI's parts.
- One engine, no new state: the parts play WHOLE A's voices, and a flag (`multi.whole`, a byte
  in `multi`'s padding) makes every voice read part 0's sound (`sound_of`); each voice keeps
  its own note, envelope gate, vibrato, PWM and table state. Copying N's sound into parts 2
  and 3 was tried first and dropped: turning MODE from OMNI to MULTI passes WHOLE A, and the
  copy wiped MULTI's sounds. WHOLE A's sound is N's part's, so the program change map, the
  page's CH row (`MIDI_WHOLE_ITEMS`), the bend range and the filter (N's sound's) are MULTI's
  as they stand.
- The jam calls went with it: `midi_route_player`, the per-channel GoatTracker instrument,
  GoatTracker's note range (now 0..127, with velocity) and the dropped-call count. The route is
  20 bytes smaller (POOL 5,264 free, 5,248 before); the RAM region is unchanged (5,268 free)
  and RAMTEXT too (45,920). The image grew 272 bytes (567,268 to 567,540, 11,976 under the
  ceiling).
- POLY, CHORD and ARP allocate as before; a voice's note is a part's note-on, a release its
  note-off. Wheel, channel aftertouch and CC 121 go to the three parts; polyphonic aftertouch to
  the voice holding that note.
- The page: WHOLE A's twelve rows put N's CH row after CHANNEL; `midi_items` sets the menu's
  count with the table and clamps the cursor, so a mode change from a song cannot leave it past
  the end. The rows show six at a time as before, so the page's frame budget is unchanged.
- Cost: a dense WHOLE A stream (notes, bends, CC 74, CC 1, USER program changes, the arpeggio
  running) keeps the busiest main-loop pass at about 10,300 instructions of the 120,000
  allowance and the audio interrupt's worst block at about 503 a sample (emu-gate
  `midi_modes`); the same stream was 8,071 while WHOLE A was silent.

### Program change and bank select

- CC 0 MSB and CC 32 LSB select a channel's bank, MSB × 128 + LSB, held until changed (from
  either port; kept across lost input); a program change means what the channel's bank says.
- Bank 0, the channel's sound: on the instrument's channel the instrument's preset
  (0..`LIVE_PRESET_COUNT` − 1, where `LIVE_PRESET_COUNT` is 4) or a kept USER sound (16..31), on
  chip A's channels (a MULTI part's, WHOLE-CHIP A's) their sound (above).
- Bank 1, songs: program n asks for the store's n-th song in name order, loaded stopped, on the
  instrument's channel or channel N only.
- Bank 2, the chip's profiles: 0..4 the built-in ones, on the instrument's channel live's
  profile (the keys' setup), on a chip A channel chip A's (its want path); 5..12 USER 1..8 (the
  saved base and controls; an empty slot does nothing).
- CC 0 and 32 are bank select on every channel the mode routes: MIDI learn leaves them alone.

### SysEx protocol

- 0x7D 'SD': INQ (inquiry: the device replies with version, format, free space), DIR
  (directory: the device sends a DIR message per file, then END), GET (the device sends the
  file's metadata, then DATA messages of the file, then END), PUT (the host sends metadata, the
  device acknowledges, the host sends DATA messages, then END; the device acknowledges each and
  commits at END), DEL (the host names a file to delete), ABORT.
- Replies: ACK, NAK (with error code), STILL (0x7D, WAIT on the wire: empty, with the sequence
  of the packet whose ACK waits for quiet, sent at once and every 2 seconds while it waits). A
  message times out after 2 seconds.
- The frame: F0, 7D 'SD', command, sequence (0..127, wraps), payload (7-bit encoded as Link's:
  mask byte + 7 data bytes, repeated), checksum (sum of command, sequence, payload and checksum
  is 0 mod 128), F7.
- The sequence is the sender's, incremented per message; the receiver's reply carries it back. An
  ACK whose sequence is not the awaited reply's, or an upload packet out of sequence, fails with
  `SYSEX_SEQUENCE`.
- Reserved names: "MIDI INSTRUMENT", "MIDI SONG", the sounds file; PUT or DEL of them fails with
  `SYSEX_MALFORMED`.
- The device has one 256-byte packet buffer; PUT with the buffer busy (another operation
  running) fails with `SYSEX_BUSY`.
- A .sid file's PUT is checked at the first DATA packet before the file is opened (parsing the
  PSID header); RSID, MUS, broken and too-long files fail there.

### SysEx engine

- A real flash hook may defer programming beyond the sender's deadline, so a DATA's ACK waits
  for the store and the sender deadline does not run while it waits. A store backstop may end
  the engine's claim before the engine runs; a later reset must not release a claim another
  owner has taken since.
- .sid PUTs are acknowledged before any claim and checked at their first DATA, which must hold
  the first 128 bytes (or the whole of a shorter file); a file shorter than any header is
  refused at PUT. A song (type 1) is never checked as a tune, so an RSID's bytes go in as a
  song.
- A .sid PUT whose claim waits for a record holds its first DATA; a byte of another frame while
  it is held is BUSY and never written over the held packet.
- LAB's USER sounds file is the firmware's own: SysEx never lists, replaces or deletes it, and
  fetches it with GET alone (read only; see "USER sounds" above and "Reading the USER sounds").
  `reserved()` takes whether the command reads: `MIDI INSTRUMENT` and `MIDI SONG` are refused for
  every command, `USER SOUNDS` for every one but GET (a 16-byte flash cost, so the image's
  ceiling stayed). A GET of it is the generic store read, so it is byte for byte the file the
  firmware keeps, and an FM-1 with none answers NOT FOUND as for any name.
- Wait for quiet: while held programs must wait (a song plays, a computer records the USB
  audio), a DATA's ACK waits; a STILL with that DATA's sequence goes out at once and every
  `SYSEX_WAIT_EVERY_MS` (2000 ms), with the toast UPLOAD WAITS FOR QUIET. The wait ends
  `SYSEX_QUIET_MAX_MS` (60,000 ms) after it began with NAK BUSY, nothing replaced.
- TRS has no reply path, so a wait there is the toast alone; the one-second frame gap a TRS
  sender keeps is not enough for a wait, so a frame that comes while it waits aborts the
  upload.

### USB configuration

- The configuration defines switches for usb.c: `FELUCCA_CDC` 0 (no CDC console), `FELUCCA_UAC`
  1 (USB audio on), `FELUCCA_UAC_48K` 0 (44.1 kHz only since 1.8: the owner traded the 48 kHz
  choice, its resampler and its 7,680-byte table, for Bluetooth; decision 0011).
- The strings `FELUCCA_USB_MANUFACTURER` and `FELUCCA_USB_PRODUCT` are felucca-bsp's build
  settings (`platform/fm1/bsp/chip/usb.c` builds the descriptors from them on request).
- `FELUCCA_UAC_MIDI_LAST` is 1 (since 2.0.1): audio control is interface 0, audio streaming 1 and
  MIDI streaming 2, and the audio control header's collection lists them in that order. macOS 13
  to 15 show no USB audio input while MIDI is interface 1, between audio control and audio
  streaming, whatever the collection's order (felucca-bsp `9670b5d`, bisected on macOS 15.8.1 for
  Felucca #67 and #322; Felucca 1.8.3 turned it on). Until 2.0.0 SIDOU had `FELUCCA_UAC_AS_FIRST`
  1, the collection's order alone, which did not help there. The switch is in the vendored
  `usb.c` since before SIDOU's pin `18eadadb`, so no file changed: `usb_config.h` sets it, and
  `usb.c` then leaves `FELUCCA_UAC_AS_FIRST` off. bcdDevice is 3.90 (it was 3.18), so a host does
  not reuse what it learnt of the old layout. The endpoints stay (EP1 MIDI, EP4 audio); fm1-emu's
  host finds the audio stream by its class, as a computer does. sidou-pack's
  `usb_audio.rs::the_device_is_one_composite_usb_midi_and_class_compliant_audio_input` checks
  the layout on the device's own descriptors.
- The host harness includes this configuration to test the same descriptors the device has.

### USB audio

- Full details are in platform/fm1/VENDORED.md, "USB audio out".
- The TIMER5 interrupt runs the producer from flash (not in RAMTEXT like the rest of the audio
  path).
- The block is copied from the I2S half buffer, and the producer runs on it in quarters (32
  frames each) over 4 ticks.
- The linker script app.ld places the ring in POOL (2,048 bytes), plus the block buffer (1,036
  bytes).
- The EP4 IN buffer (184 bytes, 46 frames) and the uac struct (72 bytes) live in the RAM region. Since 1.8
  there is no resampler (44.1 kHz only), so neither its history nor its table.

### USB host for keyboards (2.1)

- SETTINGS' last row, **USB**, is COMPUTER or KEYBOARD. KEYBOARD makes the port the host of a
  class-compliant USB-MIDI keyboard, controller or synth, alone or behind one hub; felucca-bsp's
  `usb_host.c` does the hosting, byte for byte (`FELUCCA_USB_HOST` 1 and `FELUCCA_USB_HOST_NAME`
  1, set in `midi.c` before it includes `usb.c`, so sidou-pack's descriptor harness, which
  includes `usb_config.h`, is not a host). Decision 0014.
- **Not saved**: the row is the BSP's `uh.want`, zero at every power-on, so every boot is the
  computer's device and an install always finds the FM-1. The settings record has no field for it.
- **`fm1_ms`**: the host's waits (`uh_wait`, EP0's 500 ms timeouts, the OUT ACK timeout) spin on
  it in the main loop, and SIDOU never advanced it (its clock is `uptime_ms`, TIMER5's). The USB
  poll (`midi_usb_isr`, TIMER5 at 2 kHz) now copies `uptime_ms` into it, so the waits and
  `usb_host_task`'s `now_ms` read the same clock, as `docs/USB_HOST.md` asks. One store a poll.
- **The pump**: `usb_host.c` puts a device's channel and clock messages into the BSP's own ring
  (`midi_in_q`, `midi_enqueue`, source 1), which SIDOU used to throw away (its device input comes
  through `FELUCCA_MIDI_IN_RAW`). While a device is connected, the USB poll pours that ring into
  SIDOU's (`midi_ring_pour`, `MIDI_SRC_USB`, stamped at the poll like the device path's packets),
  keeping the 24 entries the device path keeps for TRS; what does not fit waits in the BSP's ring,
  whose fill holds the device's packet back (`uh_poll` leaves it, the device is NAKed). So a USB
  keyboard plays, learns and clocks as USB input does from a computer, through the same parser.
- **`midi_usb_lost`** (a session ending, by unplugging, a fault or the row going back to
  COMPUTER) is consumed right after `usb_host_task`, which sets it: the BSP's ring is emptied and
  SIDOU's ring breaks for USB, so its parser restarts and every note is released, as a lost
  Bluetooth link does. The pour waits for the flag to be consumed, so stale entries never cross.
- **The main loop pays nothing for it while the port is the computer's.** `midi.c`'s MIDI budgets
  (`midi.rs`: the floods' main-loop instructions a second) had a few instructions a pass to
  spare; a test of the host's state in `midi_service` and `midi_drain` broke four of them. So the
  quiet retry (`usb_retry_quiet`) has a fourth step, HOSTING, which the row's setter enters after
  running `usb_host_task` itself (the switch happens there, at once); in that step each pass runs
  the host's service (`usb_host_task`, the lost flag, the message), and the retry's probe, which
  would reset the SIE the host uses, never runs. Leaving it, the retry starts over. The device
  path's drain tests the host only where it would hold or drop the BSP's ring, which never
  happens on its fast path. The idle main loop costs 10,000 instructions a second more than
  before (2.376M against 2.366M).
- The host's message
  (`usb_host_message`, one latest) goes to the views as a toast: `USB <name>` (or `USB MIDI
  DEVICE` for a device without a product string), `NO MIDI DEVICE`, `LOW SPEED USB` (`UH_MSG_LOW`
  is a low-speed device, which the host does not support, not low power), `USB LOST`. The row's
  own popup says the mode; `UH_MSG_ON`/`OFF` add nothing.
- **Enumeration blocks the main loop** for up to seconds (a hub, a device slow to answer: the
  root port is reset up to five times, 100 to 1,600 ms apart). The interrupts go on: audio, the
  song player, TRS and the USB poll; the screen, the panel, the live tick and Bluetooth's poll
  wait. It happens on a plug-in only; an idle hub costs one short control transfer a 100 ms.
- While a host, there is no computer: USB audio, USB-MIDI to a computer, Live Link and SysEx over
  USB stop (`usb.up` 0), and nothing is sent to the device (`midi_send` sends only to a
  configured computer). Back to COMPUTER, the quiet retry attaches within about a second.
- The row is a platform hook (`views_usb`, as BLUETOOTH's `views_radio`): host builds without
  the BSP have no row. The platform rows follow RESET in a fixed order, BLUETOOTH then USB; a
  platform with a USB port binds the radio too (every FM-1 build does).
- Cost: 4,496 bytes of flash (566,068 to 570,564), no RAMTEXT. RAM: 736 bytes more in the RAM
  region (`uh_cfg`'s 320, `uh_rx`, the name, the host's state, and the BSP's input ring, which the
  linker dropped while nothing read it), merged by the compiler with the BSP's other statics, so
  the linker script cannot pick them out. The region had 148 bytes over its 5,120-byte floor, so
  `midi.c`'s `syncing` (the clock follower's 928 bytes, zeroed whole by `midi_sync_init` before
  the interrupts start) moved to NOINIT: the region keeps 5,460 free (5,268 before), POOL 5,264.
- Tests: sidou-tests `midi_ring.rs` (the pour: order, source, stamp, the queue's wrap, the room it
  keeps) and `views_usb.rs` (the row, its popup, the toasts); emu-gate `usb.rs` (KEYBOARD lets go
  of the computer and COMPUTER brings it back with the updater answering; a power-on after
  KEYBOARD enumerates). fm1-emu has no host-mode model, so a device on the port is proven on the
  FM-1 ([hardware-test.md section 47](hardware-test.md#47-usb-host-for-keyboards)); felucca-bsp's
  `tests/run_usb_host_tests.sh` covers the host against its SIE model.

### OTA flash and update

- Flash hooks implement step 1 of the update protocol for platform/fm1/bsp/chip/ota.c.
- Erase and write operations happen only inside the staging area 0xE0000-0xE5000.
- The operations run in interrupt-off windows, only while audio is stopped; otherwise they
  return -16.
- The update protocol uses felucca-bsp's chip/ota.c (full details in platform/fm1/VENDORED.md).

### Live Link protocol

- A computer mirrors the screen and drives the panel over a SysEx stream (USB only, not TRS) at
  22 bytes per ms, burst 96.
- The payload is packed: a mask byte (the high bits of up to 7 following bytes, bit k for byte
  k) followed by their low seven bits, repeated; a checksum follows, making the command, every
  packed byte and itself sum to 0 modulo 128.
- Frame: F0, magic (7D 'FM1L'), command, payload (7-bit encoded), checksum, F7.
- Commands from the client: START (opens the link, the device responds with HELLO and marks
  every cell to be sent), HEARTBEAT (the client sends at least every 2 s, the device responds
  with BEAT), STOP, KEYFRAME (the device resends everything), FONT (the device sends the
  glyphs), PALETTE (the device sends the colours), PANEL (the client's held keys and encoder
  steps).
- From the device: HELLO (the device's name, the font and palette CRCs), BEAT, STOPPED, COLOURS
  (the 16 palette entries, 2 bytes each), GLYPHS (up to 5 glyphs, 8 bytes each), CELLS (a run
  of character cells: row, column, then records), PIXELS (a pixel cell: row, column, record,
  then 32 bytes of 4-bit pixels).
- `LINK_TIMEOUT_MS` (3000) without a START or HEARTBEAT from the client closes the link. Panel keys
  held for `LINK_RELEASE_MS` (500) without a PANEL message are released.

### Live Link mirror

- The host side of FM-1 Live Link (host/crates/live-link, the protocol in
  docs/reference/live-link.md) has no dependencies and no I/O: the bytes come and go through
  the caller (Web MIDI in a page, the emulator's USB host in the tests), so it compiles to wasm
  as it is. Its reference decoder rebuilds the device's screen from what it streams and draws it
  as the device's LCD shows it.
- The decoder accepts only the canonical packing (a group's mask of the high bits, then the low
  seven bits of up to seven bytes): a group with no byte after its mask, a mask bit with no
  byte, or a byte with its high bit set is refused, and a frame whose checksum does not sum to 0
  modulo 128 is rejected and counted.
- The newest state wins: cells changed again before the link sent them go once, as they are
  then. A painter region without a peek sends its cells as cells, since the mirror cannot read
  them.

### The update package

- The package (`$SIDOU_FWSC`, else `sidou.fwsc` in the fm1 build directory) boots as fm1-emu
  boots one (`stock_from_package` and `stock_boot`) and plays sample for sample as the bare
  image does. A package older than the build's `sidou_app.bin` fails the test: it holds an
  earlier build. It writes `sidou_package.json` and `sidou_package.wav` (A4 held from power-on)
  into the build directory.

### Vendored code

- Felucca's usb.c is vendored byte for byte with two hooks, and the TRS MIDI driver
  (platform/fm1/usb/midi_uart.c) is adapted from Felucca's version. The file
  platform/fm1/VENDORED.md documents the vendored code, the hooks, and the update protocol.

### Tests: MIDI clock follower

- The synthetic wires (`Port`): TRS is the sender's jitter (up to 0.5 ms), the byte's 0.32 ms
  on the wire (10 bits at 31,250 baud), then the 2 kHz poll; USB is the host's scheduling (up
  to 1 ms), the 1 ms frame that carries the packet, then the 2 kHz poll. A constant latency is
  not phase error: the phase is checked against the time sent plus the wire's mean delay.
- No tempo before `MIDI_CLOCK_LOCK` (24) clocks; after the lock within two beats, tempo within
  0.1 % and phase within 1 ms, across the stamps' wrap too. A clock that stops is lost after
  300 ms; without a poll, the clock after the gap reports the loss itself.
- A tempo ramp is followed without overshoot: never beyond the tempos of the clocks the window
  has seen.
- Store hold (35 ms, interrupts masked): clocks arriving in it are stamped at the first poll
  after it. Told through `midi_clock_hold`, tempo and phase stay within bounds; untold, the
  late stamps pull the fit off (at least 4 of 16 seeded runs break a bound), which proves the
  test bites.
- sidou-tests tests/app/midi_clock.rs.

### ASID out

- The audio interrupt copies all 25 registers a call and the main loop finds the changes against
  what it sent. Finding them in the interrupt would need a "send everything" mark after each skipped
  frame; this way the next frame carries what was missed by itself.
- The frame comes from chip A (`sid_registers`), not `song_ctl`'s `shadow`, which also holds muted
  voices and none of the locks' and pads' writes.
- All 25 registers go out every `ASID_OUT_FULL_EVERY` calls: `usb.c` empties `midi_out_q` when the
  host stops reading, and a listener can come late.
- `song_frame` and `sid_registers` run from flash, called by pointer from RAMTEXT, as the player
  they follow does once a call.

### Tests: song sync and clock out

- `Rig::hold` models a flash operation with interrupts masked (as store_fm1.c's operate does):
  no block renders meanwhile, the MIDI that comes in is stamped at the hold's end, and the hold
  is reported (`midi_sync_held`).
- Three 35 ms holds while following a clock: the late clocks stay out of the fit and the fit
  keeps the clock's own time line, so the song realigns at most once a hold. The 105 ms lost is
  taken up at 1 % of a beat a beat: 21 beats, after which every row is on its 16th again.
- A continue with no song position for a song never played is a start; a request left waiting
  would hijack the next PLAY from the panel.
- Clock out: SPP then FB wait while a SysEx frame is part way out, since an SPP (system common)
  would end the host's frame. A PLAY from the top after a stop sends FA, not SPP + FB.
  Transport waits whole for USB ring room (`out_room`); clocks that do not fit go later, never
  dropped.
- While a .sid tune is loaded, start, stop and continue are the tune's (`midi_sync_tune`) and
  the song gets nothing; CLOCK OFF ignores them for the tune too.
- sidou-tests tests/app/midi_sync.rs.

### Tests: input ring and parsers

- A ring gap records which sources lost input: the ring holds the sources' bits until the next
  push, which carries and clears them; an unknown source sets every bit. Only the parser of the
  source that lost input restarts, so a TRS overflow cannot cut a USB SysEx transfer; every
  note is released either way.
- A restart keeps the SysEx callbacks: the frame cut by the gap is dropped and the next one is
  passed on whole from its F0.
- `midi_in_channel` (a USB packet's whole channel message) must give exactly what feeding its
  bytes does: same messages, SysEx events and parser state.
- A USB-MIDI event packet is `[cable << 4 | cin, m0, m1, m2]`, read little-endian from the
  endpoint; the cable number is ignored. CIN 0xF carries any unparsed single byte, a SysEx data
  byte among them, not only real-time bytes. A host sends SysEx as CIN 4 for each full 3 bytes
  but the last, then CIN 5, 6 or 7 for the 1, 2 or 3 bytes that end it.
- sidou-tests tests/app/midi_ring.rs, tests/app/midi_rx.rs, tests/app/midi_usb.rs.

### Tests: map, learn and out

- docs/reference/midi.md is generated from midi_map.rs (`SIDOU_MIDI_DOC_UPDATE=1`).
  `GENERATED_DOC_LICENCE_HEADER` is the generated file's own licence header, between
  `REUSE-IgnoreStart`/`End` so reuse does not read it as midi_map.rs's.
- RPN 0 (pitch-bend sensitivity) is the channel's state per RP-015, so a DAW's bend range sent
  once before its program change holds; neither reset all controllers nor an input gap resets
  it. NRPN 6/0 (the bend range's row) is a preset edit like every NRPN; the last of RPN 0 and
  NRPN 6/0 wins.
- The envelope mode is CC 26 / NRPN 1/10, next to the chip model (CC 25, NRPN 1/5): a setting
  of the chip rather than of the preset; CC 26 is in 20..31, which MIDI leaves undefined, as
  are the arpeggio's CCs. The character's rows are CC 85 (profile: the five built-ins, then
  USER 1..8), 86 (age), 87 (DAC), 89 (thump), 90 (bleed) and NRPN 2/0..4.
- Every USER profile slot is filled in the round-trip tests (slot n holds built-in profile n %
  5) so the profile parameter's values above the built-ins apply; an empty slot does nothing.
- MIDI out's rate test changes every parameter but the volume, the filter routing (at their
  maximum already) and the chip model (the worn 6581 profile set after it takes the 6581 back):
  24 NRPN and 33 CC packets at 16 a tick. An NRPN never splits across ticks.
- The mod target goes out before a pulse width that depends on it, or the receiver takes CC 1 as
  the vibrato wheel; with no room for the target's NRPN, nothing goes before it.
- A song from the SONG menu goes out as bank 1 and its program; the next panel preset selects
  bank 0 again first.
- A CC neither the map nor learn takes changes no parameter, so a pass of it costs MIDI out no
  look (`midi_rx_watch`); once learn waits for it or is bound to it, it does.
- MIDI learn's view drains the grid between frames as the device does: LIVE's scopes, held to a
  budget, come back in the frame that opens learn, so the test drains several frames before
  checking that an idle frame sends nothing.
- sidou-tests tests/app/midi_map.rs, tests/app/midi_out.rs, tests/app/learn_view.rs.

### Tests: USB and MIDI performance

- A 256-byte SysEx DATA packet and its ACK take 46.9 ms up (PUT) and 10.9 ms down (GET) with
  nothing playing; with a chord held on the keys, 263.2 ms up, because the store waits
  `STORE_SYSEX_GAP_MS` (250 ms by default, the build option `SIDOU_SYSEX_GAP_MS`) between two
  packets' flash holds while the keys sound, and 10.4 ms down.
- Recording over USB audio adds at most 3.0 instructions a sample to the audio interrupt with
  fm1-emu's estimated SIE round trip of 1 us (measured 2.72 at 44.1 kHz, 2.76 at 48), and
  `USB_AUDIO_PER_SAMPLE` with the SIE answering at once, the firmware's own cost (0.73 and 0.76).
  The device's real round trip is unmeasured (docs/hardware-test.md section 19), so the tests
  measure both.
- The USB rules the tests hold: packets carry at most 64 bytes (whole event packets), no SIE
  access happens inside the audio interrupt, and the main loop never sleeps in `idle` while a
  host is configured. A device that broke them received packets but a host saw almost none of
  what it sent.
- MIDI input at the jack's full speed may add at most 1.5M instructions a second to the main
  loop on the status screen (measured 1.33M: 2.11M idle, 3.44M busy), 0.55 % of the core; on
  LIVE the main loop's cost with the jack at full speed stays within 6.3M a second (measured
  5.73M, 2.27M idle), where the scopes, envelope bars, note names and meters cost about 84k
  instructions a frame against 14k at rest. At 6.23M (2026-12-04) the 1 % left is accepted (the
  owner, 2026-12-05): the limit is a tripwire set close on purpose, not the core's capacity, and
  the cost is spread over the drawing (scope traces, grid runs, the frame's compose), with no
  one hotspot. When a change needs room here, it pays for it in drawing or the owner raises the
  limit.
- MIDI out's idle tick looks at every parameter for at most 22 instructions each (measured
  21.6) and drops every unchanged one for at most 46 each (45.6); a tick with every parameter
  changed stays within 4.6k (walked parameters find their CC by halves, about 100 a packet).
- emu-gate tests/usb.rs, sidou-tests tests/app/usb.rs, tests/app/midi.rs, tests/app/sysex.rs.

### The mod wheel's default and the WHEEL row

- The wheel (CC 1) moved the pulse width by default, which only a pulse sound shows; a keyboard's
  wheel seemed to do nothing. The default target is the vibrato depth, General MIDI's meaning,
  audible on every sound. The enum values stay (pulse 0, vibrato 1, cutoff 2: NRPN 6/2, the
  patch JSON and the sound format use them); the MIDI page's WHEEL row lists VIBRATO, PULSE,
  CUTOFF, so the default is first, and maps its position to the target.
- The row is NRPN 6/2's parameter itself (`live_param_set`, so a new target starts the wheel at
  0), not a second setting. The settings record already carried it (parameter 31); the row only
  marks the settings dirty. Record version 10 has version 9's layout; an older record's stored
  PULSE reads as VIBRATO, because the old default and a deliberate choice are the same byte. A
  sound or patch that names a target keeps it; one that names none (`patch_json_defaults`, the
  factory sixteen) gets VIBRATO. `DICE_HASH` changed for that byte alone.
- The pulse width keeps NRPN 0/2 and has CC 1 only while the wheel's target is PULSE (the
  map's rule, unchanged). Under PULSE the wheel no longer spans the SID's 0..4095: at 0 the
  pulse width is 0, a pulse waveform is silent, and a wheel left at the bottom sounded like a
  dead FM-1 (found on PWM BASS). It spans `LIVE_PULSE_FIRST` (128) to 4096 minus that (3968),
  the edges the PWM LFO already keeps away from (`pw_effective`), thin but audible; the
  wheel's centre is the square. Only the wheel's mapping changed: NRPN 0/2 and learned CCs
  set the raw width. The pulse width's CC 1 on MIDI out still scales 0..4095, so a loop-back
  lands inside the audible range, not on the same number.

### Live Link waits for a clock that is due

- Under a Live Link session a MIDI clock queued behind a whole frame (up to 25 packets) waited
  for the frame to drain, and whether one landed there was a matter of phase: main sat at 2 ms
  of jitter against the bound of 1 + a USB frame, and MULTI's boot and main-loop changes moved
  the phase to 3 (the clocks were queued at the same instants; only delivery moved). Now
  `midi_sync_poll` keeps the next clock's sample (`out_next_at`), and `midi_link_run` holds a
  frame back while a clock is due within 2 ms (`MIDI_LINK_CLOCK_GUARD`), so a clock never
  queues behind a frame started just before it. The frame goes at the next pass after the clock.
  The same phase move redrew SCENE's FIRE and SCOPE goldens one frame on.

### The USER sounds hint

- USER sounds were hard to find: a DICE roll you liked was gone at the next turn. The first roll
  after power-on toasts `LAB KEEPS 16 USER SOUNDS` for 3 s, once, and not at all while a USER
  sound is kept (whoever has one knows). A frame's check in `views_flow` compares the roll
  count with the count at `views_init`: no hook in `live`, two bytes in `views`. The first-run
  tour's toasts go first.

### Aftertouch's default

- Aftertouch (NRPN 6/3) was off by default, so a keyboard's pressure did nothing on the factory
  sounds. Its default is the vibrato depth, as the wheel's (above): the two add, and General
  MIDI gives both that meaning. The enum values stay (off 0, vibrato 1, pulse 2, cutoff 3).
- Record version 11 has version 10's layout; an older record's stored OFF reads as VIBRATO, the
  wheel's rule (the old default and a deliberate OFF are the same byte), and a stored PULSE or
  CUTOFF is kept. A sound or patch that names a target keeps it; one that names none
  (`patch_json_defaults`, the factory sixteen, the presets) gets VIBRATO. `DICE_HASH` changed
  for that byte alone.

### Tests: Live Link

- Live Link's tests run on USB frames (`usb_frames`), so their panel presses are timed in
  frames rather than with the panel helpers.
- emu-gate tests/link.rs, host/crates/live-link tests/vectors.rs.

## Store and settings

### The flash part

- The store and the updater run only on a flash part SIDOU knows (`flash_known`, `midi.c`): the
  Puya P25Q80 (`0x856014`) and, since 1.7.1, the UC25HQ80 (`0xB36014`) of newer units
  ([Felucca#320](https://github.com/hugelton/Felucca/issues/320)): both 1 MiB, the same SPI NOR
  commands. Any other ID keeps the store off (saves refused, the update session -17), so an
  unknown part is never written. emu-gate boots both IDs (`common::FLASH_PARTS`): SAVE stores the
  settings and an update's step 1 runs on each. The UC25HQ80's timings are taken to be the
  Puya's, unmeasured.

### Format and versioning

- The store is format version 1 (`STORE_FORMAT`); every erase header carries it. Settings use
  schema version 9 (`SETTINGS_VERSION`); a later schema only appends fields, so an older firmware
  reads a newer record's v1 part and a newer one fills what an older record lacks with defaults.

### Memory layout

- The store is [0x97000, 0xE0000): 292 KiB, 73 sectors of 4 KiB. It is the range the update
  loader never writes or erases (`LDR_DATA_LO`/`LDR_DATA_HI`: its record scan skips it), between
  the app area (which ends at 0x93000 whatever the store's size) and the update protocol's staging
  area (`OTA_AREA`, 0xE0000), inside the package's VM descriptor ([0x93000, 0xE9000)). Felucca
  keeps its main store in the same range (`FL_DATA_LO`/`FL_DATA_HI`).

### Guard band

- Bytes 0xF00..0xFFF of every store sector are never programmed (`STORE_SECTOR_USE` 0xF00). An
  update record the SPL or the loader could take for one is 80 bytes at a sector's 0xF00 ("4K
  boundary - 256"), with the magic 0x5441 at +6 and a matching CRC16. An erased band reads 0xFFFF
  there, so nothing in the store can ever look like a record, wherever the SPL scans (the loader
  skips the range already). 80 bytes (0xF00..0xF4F) would be enough; the band keeps the whole
  256-byte page, so a page program, which wraps inside its page, can never reach it.

### Power-loss safety

- Every sector has an erase header (magic, format, erase count, CRC) programmed right after the
  erase, then a claim (its number—the erase count again—a CRC and a claim word), programmed when
  taken into use, with the erase header again (the same bytes). A record is data first, then
  header, then commit word; it counts only with a good CRC and the commit word programmed (any of
  its bits). Each write takes the next sequence number; the newest wins. Before a sector with a
  valid header is erased, its magic is killed: its 1 bits that read 1 are programmed to 0 (never a
  0 over a bit that reads 0).
- A cut during a program or erase can leave faint bits (neither programmed nor erased, read one way
  at one mount and another at the next): every boot starts a fresh head (no sector from before the
  mount takes another record), a commit or claim word counts with any of its bits programmed, the
  newest record counts when its CRC checks whatever its commit word reads, and ambiguous sectors (a
  cut tail, a killed sector, a torn erase or claim) are erased before the session writes. A claimed
  one is evacuated first.
- Until recovery is done, writes and collections answer `STORE_BUSY`. A hook error leaves its write
  undecided as a cut does; a later mount may read it either way until maintenance has evacuated and
  erased its sector.

### Erase-ahead pool

- Clean, unclaimed sectors. Whoever writes claims from the pool before the first byte, so no write
  waits for an erase: a small record's new head sector takes one (refused with `STORE_BUSY` if that
  would take the pool under `STORE_POOL_MIN`: 20), a file's sectors claim all of them at once (the
  file waits if the pool cannot cover it and the garbage collector's reserve). Erases and garbage
  collection run only when the caller says the device is quiet (`store_quiet`), and refill the pool
  toward `STORE_POOL_TARGET` (22). A collection takes the least-live sector when collecting the
  least-live sectors one after another would fill fewer sectors with their copies than it frees.

### Wear levelling

- Sectors are taken from the pool and erased lowest erase count first. When the erase counts spread
  more than `STORE_WEAR_SPREAD` (4), maintenance moves the coldest claimed sector's live records so
  it cycles too; a live file's sectors never move, so stored files take their sectors out of the
  rotation.
- NOR parts endure about 100k erases a sector. Settings saved once a minute for ten years is about
  5.3M record writes; at about 200 records a sector (records of ~16 bytes of data) that is 26k
  sector fills, spread over the 53 sectors outside the pool's minimum: under 500 erases a sector.
- Files wear far more, a save erasing as many sectors as the file has: a 20 KB song (6 sectors)
  saved every 2 min for 4 h a day, one 64 KB song stored besides (55 sectors rotate): 720 erases a
  day, ~13 a sector, ~21 years to 100k; a 64 KB autosave (18 sectors) every minute for 8 h a day,
  two 64 KB songs stored besides (37 sectors rotate): 8,640 a day, ~233 a sector, ~1.2 years. So
  large files are never autosaved by the minute, and a save of a file that has not changed since
  its last save is skipped. Each boot's fresh head adds at most one sector fill a boot.

### Partial programs

- A page takes at most `STORE_PAGE_PROGS` (34) programs between erases. Bytes already programmed
  are programmed again only by a claim (the erase header's same bytes, and a claim's same bytes
  again after a cut left it reading never made) and by a kill after a kill cut short or failed,
  over the bits it left faint and reading 1 (a kill programs only the magic's bits that read 1). A
  part with ECC would need 16-byte units each programmed once (a format rework).

### Work budgets

- `store_put`, `store_delete`, `store_file_begin`, `store_file_rename`, `store_collect` and
  `store_erase_wanted` each do at most `STORE_POLL_WORK` (7,168 units of about 4 instructions
  each): a record's CRC alone, a walk of a sector's records, a slice (`STORE_MOUNT_SLICE`: 512
  bytes) and garbage collection's plan. The mount works in slices of `STORE_MOUNT_SLICE` bytes of
  checks in each poll (a record's CRC may take one poll alone).
- `store.work` counts: a byte scanned or copied 1 unit, a CRC byte 4, a key compared 1, a `map()`
  call 3, a sector visited in a loop over them 3, a byte programmed 8, a flash operation 300, an
  erase 500, a byte the mount checks for 0xFF 2, and a record the mount checks 64.

### Files

- A name, a type and up to `STORE_FILE_MAX` (65,536) bytes, written as chunk records of
  `STORE_CHUNK` (1,248) bytes, three to a sector, into sectors claimed for the file alone, then
  committed whole by one FILE record in the head. `store_file_begin` claims every sector the file
  needs, and the FILE record's place, before it returns, so a file never waits for an erase. Until
  its FILE record commits a file does not exist: replacing one leaves the old until the new
  commits, and a cut at any point leaves the old file or the new. Chunks never move: a live file's
  sectors are never collected.
- One file is written at a time; small writes go on meanwhile while the head sector has room. The
  store struct is under 2 KB: a sector index, a key index, a 256-byte buffer that also stages a
  file's bytes, the file being written.

### Store decision rules

- `STORE_WINDOW_BYTES`: programs go in windows of largest of 256, 64, 16 bytes whose worst program
  and driver fit `STORE_WINDOW_US`; 0 when none fits (programs are held operations then, settings
  save waits for quiet). Formula: if `STORE_PROG256_MAX_US` + `STORE_DRIVER_US` <=
  `STORE_WINDOW_US` then 256, else if `STORE_PROG64_MAX_US` + `STORE_DRIVER_US` <=
  `STORE_WINDOW_US` then 64, else if `STORE_PROG16_MAX_US` + `STORE_DRIVER_US` <=
  `STORE_WINDOW_US` then 16, else 0.
- Erases are held operations: a 4 KiB sector erase if its worst fits 30 ms (35 ms less driver's
  margin). Other modes are not built. The code asserts: `STORE_ERASE_MAX_US` <= 30000,
  `STORE_ERASE_MAX_US` + `STORE_DRIVER_US` <= `STORE_HOLD_US`, `STORE_PROG256_MAX_US` +
  `STORE_DRIVER_US` <= `STORE_HOLD_US`.

### Store write timings and windows

- The store writes while audio plays (docs/hardware.md explains the mechanism): it programs in a
  window with interrupts masked at most `STORE_WINDOW_LEAD_US` (250 µs) after the end of the audio
  block and with no block due, ending long before the next block's interrupt. Otherwise it answers
  `STORE_LATER` at once and tries again on a later pass.
- A held operation (an erase, or a program when no window fits) runs only when the device is quiet,
  the audio faded to silence and DMA looping silence, with interrupts masked at most
  `STORE_HOLD_US` (35,000 µs); otherwise it answers `STORE_LATER` at once, so no caller can start
  one while audio plays.
- The timings are provisional, using the P25Q80H datasheet's maxima until the spike measures the
  unit's part. To retune: set the `STORE_*_MAX_US` constants from the spike's measurements; the
  `STORE_WINDOW_BYTES` value and erase mode follow by the decision rule in docs/hardware.md ("The
  decision rule").

### Timing constants (provisional)

- `STORE_PROG16_MAX_US`: 3000 (page program of 16 bytes; tPP: 3 ms for up to 256).
- `STORE_PROG64_MAX_US`: 3000 (64 bytes).
- `STORE_PROG256_MAX_US`: 3000 (256 bytes).
- `STORE_ERASE_MAX_US`: 20000 (4 KiB sector erase, tSE).
- `STORE_DRIVER_US`: 100 (driver around one operation; estimate).

### Store budgets

- `STORE_WINDOW_US`: 1000 (a write window masks interrupts at most this long).
- `STORE_WINDOW_LEAD_US`: 250 (a window starts at most this long after the block's end).
- The window's test takes the program's own way in off the lead, so the program starts within it;
  a test passed at the lead's last tick started a program 0.004 µs past it (emu-gate store.rs).
- `STORE_HOLD_US`: 35000 (held operation masks interrupts at most this long).
- `STORE_HOLD_GAP_MS`: 10 (the gap between held operations, during which TIMER5 drains the TRS
  ring).
- `STORE_SYSEX_GAP_MS`: 250 by default (build option: cmake `-DSIDOU_SYSEX_GAP_MS=100/250/500`),
  the gap between two SysEx packets' holds while only keys sound, chosen by ear. The code asserts it
  is 10-2000.
- `STORE_QUIET_MS`: 500 (the device is quiet when there is no key, no MIDI input, and output has
  been low for this long).

### Why 250 µs

- A block is 128 frames at 44,117.6 Hz, which is 2,901 µs. The audio interrupt's worst fill (2,700
  instructions/sample) takes 1,440 µs at 240 MHz, so the next block's interrupt comes at least
  1,461 µs after the block's end. A window that starts within 250 µs and lasts at most 1000 µs ends
  211 µs before the interrupt at worst.
- The code asserts: `STORE_WINDOW_LEAD_US` + `STORE_WINDOW_US` < `STORE_BLOCK_US` -
  `STORE_FILL_WORST_US`, which ensures a window never delays the next block's interrupt.

### Flash spike

- The build option `-DSIDOU_FLASH_SPIKE=ON` produces a test firmware (never released) that measures
  flash timing on the device.
- The spike includes a second copy of `fm1_flash.h` whose `FL_RANGE_OK` covers only the spike's two
  sectors: it never reaches the staging area, unlike midi.c's. RAMFN code is static to that file, so
  the copies do not clash.
- The spike reads the part's status and configure registers and the SFDP header, times page
  erase (0x81), and tries erase suspend: it starts a sector erase, waits, suspends it with 0x75,
  reads while suspended, resumes with 0x7A and waits for completion, recording the suspend latency,
  SUS1 and whether the read while suspended returned the data.

### Settings record

- The settings are one record on the store, versioned with schema 1 or later; a later schema only
  appends fields. The record holds: UI sounds, KEYS, the preset and every live parameter
  (the keys' chip model, profile and character, effect slots, envelope mode and preset's edits—the
  instrument as it was left; not the MASTER volume, which is the pot), MIDI learn's bindings,
  firmware version last booted (for the full boot once after an install), TRACKER ROWS, THEME, the
  last song, SPREAD and SID MODEL. It does not hold the octave, held notes, controllers or view on
  screen.
- Byte 1 of the record is reserved: it held CARDS (0 OFF, 1 ONCE, 2 ALWAYS) until the title cards
  were removed. The firmware writes 0 and ignores it on read, so an older record still loads and
  the layout and schema version stay as they were.
- A later schema appends fields. This firmware reads a newer record's v1 part and skips a later
  schema's extra expert values before the learn bindings. Schema 6 appended SPREAD (a schema 5
  record, or a SPREAD over 100, loads 0); schema 7 appended SID MODEL (which loads as AUTO
  otherwise); schema 8 appended the count of the parameters past the experts and each one's learned
  CC, and schema 9 counts more of them (the record's count says how many), so a later schema's
  longer list is read for the ones this firmware knows. Those parameters' values are the sound's,
  not this record's.
- An out-of-range value (a corrupt field the CRC still matched, or a range a later firmware
  narrowed) is skipped and the parameter keeps its value.
- The settings record's byte layout is 6 header bytes, then the parameters with the cutoff and the
  pulse width two bytes each (docs/reference/settings-format.md is the layout).

### Settings save

- Background save 5 s (`SETTINGS_DEBOUNCE_MS`) after the last change of a persisted value, the
  record written whole as one `store_put`. A store that cannot take it now (`STORE_BUSY`: a write
  runs, the pool is short, or the device is not quiet yet with programs held) is asked again on
  later ticks; an explicit save (`settings_save_now`) still waiting after `SETTINGS_FORCE_MS`
  (2,000 ms) forces the held operations (the force hook: short gaps the user asked for) and says so
  (SAVED (GAPS)).
- The unsaved edit (the current USER sound's record) is written by the same debounce, before the
  settings record: a cut between them leaves the new sound, never an older edit over a newer
  record.
- A background write the store took, now committed: a program error meanwhile left it undecided, so
  both records are written again by the next debounce (an explicit save checks its own). The second
  failure in a row says so once; a success clears the count.
- An explicit save writes the unsaved sound edit first, then the record, then commits. On a short
  pool an explicit save waits, then after `SETTINGS_FORCE_MS` forces the held operations and says
  SAVED (GAPS). On a store never mounted it says it failed at once; a program error after the store
  took it says it failed, not SAVED, and the debounce writes again.
- RESET puts every setting and every preset's edits back to a first boot's, keeping the version,
  the last song and the MIDI learn bindings and leaving other store keys alone, and saves at once.
  A reset whose save had to be forced still says it reset.

### SAVE gesture

- SAVE pressed and released with no knob turned and no other button pressed while it was down is a
  save (`save_key_buttons` returns `SAVE_KEY_SAVE` at the release); a knob turned or another button
  pressed while SAVE is down spoils that save (`save_key_spoil`), and the release saves nothing.
  SAVE's press never reaches the views or the panel (the views read `save_key`'s held bit directly
  for cycle savings while routing).
- SAVE saves at a clean release, a press and release within one input frame included. Another
  button pressed (even in the same frame) or a knob turned while SAVE is down spoils that save; a
  button held from before and let go meanwhile does not (only presses count).
- In the menu SAVE is the menu's OK: on a value item it saves nothing; SETTINGS has no SAVE action
  away from STORE and RESET (the settings save themselves).

### STORE menu and foreign stores

- A foreign store refuses a transfer with a reason of its own (NAK 18), not I/O (7), and reports 0
  bytes free (issue #3). INQ has no flag for it: released `sidou-sysex` tools refuse an INQ reply
  with an unknown flag. The site reads 7 with an empty pool as a possible foreign store, for
  FM-1s on 2.1.1 and earlier.
- A foreign store is armed for a format by one clockwise ALGORITHM turn; SELECT away and back or a
  counter-clockwise turn disarms; only SAVE confirms. A fast ALGORITHM spin, one event of many
  detents or a stream of single ones, arms and never formats. A newer
  SIDOU's store is foreign to this one, but the menu says NEWER.
- A foreign store reads foreign until the menu's confirm formats it: a turn arms the confirmation
  and further turns, however fast, only keep it armed; SAVE formats, every sector erased (forced:
  the player asked) with the audio held through each, then the settings are stored again.
- RESET: ALGORITHM clockwise asks, SAVE alone confirms; moving the cursor, counter-clockwise and
  HOME cancel and write nothing.
- STATUS shows the store's health only when it is not healthy: the errors since boot and the
  sectors retired, right-aligned on the READY row.

### Tests: flash layout (store_layout.rs)

- The store is whole 4 KiB sectors, [`STORE_LO`, `STORE_HI`): 73 sectors, 292 KiB. The range is
  the update loader's `LDR_DATA_LO`..`LDR_DATA_HI` and Felucca's main store
  `FL_DATA_LO`..`FL_DATA_HI`. The loader writes only the app area and erases what looks like an
  update record except in that range: exactly the store. Its write gate (`FL_RANGE_OK`) is the app
  area up to the store and from the store's end on. `store_layout.rs` reads those sources as text,
  so a change there fails it.
- The store ends where the update protocol's staging area begins (`ota.c` `OTA_AREA` 0xE0000,
  0x5000 long): they touch, never overlap. Both lie inside the package's VM descriptor (0x93000,
  352,256 bytes); VM is the container, PRCT covers [0, 0x93000) and `app.bin` and `cfg_tool.bin`
  are app-area offsets, so the overlap check skips them
  (`CONTAINERS_AND_APP_RELATIVE_ENTRIES`).
- The guard band is the last 256-byte page of every sector (`STORE_SECTOR_USE` 0xF00) and stays
  erased; a page program wraps inside its page, so it cannot reach it. An update record is 80 bytes
  at "4 KiB boundary - 256" (`ota.c` `OTA_RES`), its magic 0x5441 at +6: all inside the band, which
  reads 0xFF, so the loader never takes store data for an update record.
- The app slot: `app.ld`'s `XIP ORIGIN = 0x02000120, LENGTH = 0x8DFBC`. The SPL maps flash 0x4000
  at XIP 0x02000000 and `app.bin` sits at 0x120 of it, so the slot ends at 0x4000 + 0x120 +
  LENGTH, below 0x93000 and the store. sidou-tests depends on sidou-pack for the package's
  descriptors.

### Tests: simulated part (store.rs)

- `store.rs` runs `app/store.c` on a simulated NOR part with the real part's semantics: a program
  only clears bits, within one 256-byte page; an erase sets a sector to 0xFF (store-format.md is
  the format). It flags what the store must never do: program the guard band; program bytes not
  erased (the same bytes again are fine, and so is a kill over bits still meant 1); program across
  a page; use a sector whose erase was cut before erasing it again; program from a source in flash;
  run more than one flash operation in a `store_poll`.
- It answers a share of operations with `STORE_LATER` (`Sim::later`), fails a share with
  `STORE_ERROR` after doing part of them (`Sim::fail`), suspends erases midway as erase-suspend
  would (`Sim::suspend_percent`; a power cycle abandons it, the sector stays torn), and models worn
  sectors in which every erase and program fails (`Sim::worn`).
- Faint bits: a cut can leave bits neither programmed nor erased. Each mount reads them anew, 0 or
  1 at random, until a program clears or an erase sets them (`Cells::faint`, `Sim::reread`); with
  `Sim::rereads_in_session` they also read anew within a session (marginal bits), and with
  `Cells::drifts_to_erased` each read takes 1 three times in four.
- How a cut tears an operation (`Tear`): a cut program clears some of its bits; with faint bits on,
  each is done, left faint or not started (`BitFate`: under 40 done, under 75 faint). With
  `Tear::pulse` an operation's bits share one progress (a program pulse charges them together). A
  cut erase reads all 0xFF, any mix of old bytes and 0xFF, or erased up to some point; with faint
  bits, cut during the part's pre-program to 0 or during the erase proper.
- `Replay` forks the cells at every logged operation, each torn in turn, then applied whole for the
  next. `Run::check_forks` mounts every fork, and every `deep_check_every`th (8) also refills and
  writes on it and mounts again.
- `Sim::page_progs_max` counts the programs into each page since its sector's last erase, less one
  for each cut that fell in it (a claim cut and read as never made is made again): the measure
  behind `STORE_PAGE_PROGS`.

### Tests: power-loss runs (store.rs)

- After a cut a key reads its committed value or the interrupted write's. Until a record of the
  next session completes, a mount may read the interrupted write as made or not (store-format.md,
  "What is left"; `Run::undecided`); once a mount has read a value, the next mount reads the same.
- A write never takes the pool under its minimum (a deletion in a full store one under); garbage
  collection's copies may use its reserve below that, until the victim's erase.
- Fault mix per seed (`set_tear`): for two seeds in three an operation's bits tear together and
  faint bits also read anew within a session; for two in five faint bits drift toward erased; for
  one in four erases are suspended midway now and then.
- The quick runs take window sizes in turn (`WINDOWS`): the device's (16, 64, 256), the smallest
  (1), and sizes that split the 32-byte sector header, the 16-byte record header and the 4-byte
  commit word unevenly. File runs keep files small at the smallest windows, or the run takes
  minutes. The long runs (ignored; TESTING.md) take thousands of seeds and every window from 1 to
  256; `power_loss_sweep` runs one of their seeds for a parallel sweep (`SIDOU_STORE_SWEEP`).

### Tests: store rules (store.rs)

- The store's RAM on the device is at most 2,000 bytes (`STORE_RAM_BUDGET`).
- Foreign data: one foreign sector in an otherwise blank region makes it foreign. Nothing is
  written until the user confirms a format, then nothing until every sector is erased: a foreign
  sector left would make the next mount foreign again. A cut during a blank region's first erase
  can leave a sector neither blank nor SIDOU's (the pre-program to 0), so the format screen must
  expect FOREIGN there too.
- The tombstone rule: the sector holding a deletion may be collected before the sector holding the
  value it deleted, and the deletion must not come undone at any cut; a tombstone goes only once it
  has nothing older to hide.
- Format migration: `tests/data/store-v1.bin` is a `STORE_FORMAT` 1 region that every later version
  must mount to the same values; `SIDOU_STORE_FIXTURE_UPDATE=1` writes it, under format 1 only. On
  disk it is runs of non-0xFF bytes, each `[u32 flash offset][u16 length][bytes]` little-endian (a
  run ends at 8 bytes of 0xFF in a row or at 65,535 bytes).
- A file may begin while a collection is under way: a SysEx PUT waits only for the record being
  written, so a PUT with keys held does not wait for a collection that can only finish when quiet.
  The collection waits for the file (`store_poll` serves it first); while a file waits to begin,
  maintenance takes no step and nothing is erased.
- An open file's fresh key is taken at its begin, so a small write cannot take the key index's last
  slot from under it. A file whose sender went away is aborted after `STORE_FILE_IDLE_MS` without a
  byte; time with the staging buffer full does not count, and an ended file commits however long
  the store takes.
- Replacing a file is checked against the space it frees: three songs of 17 sectors (63,648 bytes)
  nearly fill the store (three of 64 KiB never fit: 3 x 18 sectors is more than the 53 outside the
  pool's minimum), and re-saving one at the largest size succeeds.
- Faint structures: nothing written after a faint commit word, erase header, claim word or kill may
  depend on it, and once a mount has read it valid it stays so. A faint erase header is programmed
  again by the sector's claim before records go in; a sector read as killed is erased before the
  session writes or collects (never killed again), and nothing but its erase header may program it
  before it joins the pool clean.
- A commit word is one program whatever the window, so a cut leaves all 32 bits in play; at a
  window of 1 a cut in its first byte left 8, often all faint, and the write read committed at one
  mount and cut at the next.
- The newest record is special: a write cut in its commit word (read erased) counts at every mount
  and is copied forward (a new number, programmed whole) before the session writes, so a later
  delete and collection never bring an older value back; an older record whose commit word reads
  erased never counts. The newest record completed at the mount is indexed last, so with the index
  full it is the one left out.
- The work bound (host proxy for `STORE_POLL_WORST`): a mount's polls check at most a slice
  (`STORE_MOUNT_SLICE` bytes) or one record alone, when its CRC and key lookup are more; every
  other poll, and the API calls outside `store_poll` at their worst (a full key index, records
  spread over many sectors, the pool at its minimum), at most `STORE_POLL_WORK`.
- A store the platform never mounted (an unknown flash part) refuses every write at once and for
  good with `STORE_ERROR`; a `BUSY` answer would keep a SONG SAVE waiting for ever. A sector whose
  erase always fails is retired for the session after its second failed job in a row, so maintenance
  goes on with the others; `store_stats` counts it.

### Tests: settings record (settings.rs)

- `tests/data/settings-v1.bin` (schema 1) and `settings-v3.bin` (schema 3: schema 2's with THEME
  appended) are fixtures every later schema must load to the same values;
  `SIDOU_SETTINGS_FIXTURE_UPDATE=1` writes the v1 fixture, for schema 1 only.
- `a_failed_background_save_is_retried_lands_on_recovery_and_says_so_once` needs a failure rate at
  which the save keeps failing over four debounces; which rate does depends on the simulated draws
  and so on the records' sizes, so it tries a list (`failure_rates_to_try`).

### Tests: SAVE and STORE (save_key.rs)

- The tests take the value popup's source aside (`Saving::popup_source`): the popup would sit on
  the menu cells they read. A save answers once both records are kept: until then a toast showing
  is not its answer (`save_and_wait_for_its_toast`).

### Tests: flash timing spike (flash_spike.rs)

- The spike (`-DSIDOU_FLASH_SPIKE=ON`, docs/hardware-test.md section 12) is a test firmware for
  measuring the device's flash timings. The default image carries none of it: no spike symbol in
  its ELF and not the spike's sector mark in its bytes. In fm1-emu (`SIDOU_FM1_SPIKE_BUILD`) every
  time reads 0 (the model's flash is instant), the page erase (0x81) and the suspend are not
  modelled, and every check is clean. With every byte outside the store's last two sectors set to a
  sentinel (0x5A and 0xA5 alternately, which no erase or program leaves alone) none changes, and
  the guard band of both sectors stays erased. It writes nothing over a sector that is neither
  blank nor its own, or over a damaged pattern. The bounds at every address are sidou-pack's
  `tests/flash_spike_guard.rs`.
- The spike runs with the TRS jack busy throughout and loses no byte, not even across a 35 ms
  interrupt mask (109 bytes, under the 128-byte ring). The test sets the update staging area blank,
  as on a unit after a completed install: the boot's `update_boot` erases a staging area it finds
  in use, which is the update protocol's cleanup, not the spike's.

### Tests: settings across power cycles (settings.rs)

- fm1-emu keeps the flash across power cycles in these tests: a machine is powered on with the
  flash a previous one left. An older firmware's record is written into the flash copy by the host
  store, as that firmware would have stored it.

### Tests: the store on the device (store.rs)

- fm1-emu's flash is instant: its operations take no time and never tear, so a power cut is the
  flash as it is after the k-th operation. The cut test checks after every operation of a settings
  save, every third of a file replaced (with the collection and erases it leaves) and every 24th of
  a 64 KiB file, each plus the last; the host store mounts and checks each dump.
- The program timings in `store_fm1.h` are provisional, the P25Q80H datasheet's maxima. No write
  window fits them, so programs are held operations; the tests that need windows set
  `store_fm1_window` in RAM.
- The tests drive the store through `store_fm1_hook`, written in emulated RAM as a debugger would;
  nothing on the device writes it. They mirror `store.c`'s private enums (the jobs and their
  phases, the mount's phases) and `store_fm1_state`'s layout: a change there is mirrored in the
  test.
- A boot runs 400 ms before a test reaches the store: `lcd_init`'s reset (150 ms) and wake-up wait
  (120 ms), during which the store mounts, recovers and fills its pool, then the main loop.
- `STORE_POLL_WORST`, 30,000 instructions, is the store's share of a main-loop pass: each kind of
  `store_poll` work's cost a unit, measured on polls of at least 256 units, times
  `STORE_POLL_WORK` stays within it.
- A hold fades the output to silence over two halves (256 frames), which play after the operation;
  a DAW's clock (F8 at 120 BPM) and active sensing do not keep the store from going quiet, a CC
  every 100 ms, a held chord and a playing song do.
- The peak scan turns on at maintenance's next ask (`WANT_MS`, once a second); the test waits 1.3
  s, a full period and a little over, whatever phase the last write left it in, and holds a chord
  throughout so that no hold changes the cost it measures (2 instructions a sample at most).

## SCENE and art

### Frame budgets and randomness

- A frame sends at most `SCENE_VIEW_FRAME_CELLS` (200) cells: 200 cells and their windows are
  about 17.5 ms of SPI (one window a cell, 18.5 ms), inside the 20 ms budget. FIRE burns every other
  frame, two steps at once (12.5 fps, rising as fast as at 25), and each frame draws half its
  rows, alternately, so a frame sends at most half the area. PLASMA draws every other row a frame.
- The tile compositor's grid run takes at most `SCENE_PX_RUN_CELLS` (4) cells: two runs of them,
  each at the worst cell RED MOON RITE draws, stay within a ui_poll's allowance with a song's
  analysis slice in the same pass. The scan works in slices of `SCENE_PX_SCAN_SLICE` (8)
  candidates a ui_poll: a slice of the worst tiles RED MOON RITE draws, with the scan's walk over
  the candidate bits, stays within the pass's allowance, a song's analysis slice with it. A pass
  that scans a slice renders no run.
- Randomness: seeded xorshift for determinism: the same music gives the same frames. The state is
  `scene_random(uint32_t* state)`.

### FIRE

- Three flames, a voice each (columns 0-9, 10-19, 20-29), in the bottom `SCENE_FIRE_ROWS` (14) rows,
  two heat rows a cell (an upper-half glyph). A voice's envelope heats its flame, a note-on flares
  it, its pitch sets how high it burns (higher notes cool slower: the cooling is
  `13 - (pitch - 36) * 6 / 48 - resonance / 4`, at least 2, plus 1, the pitch clamped to 36..84),
  the cutoff how hot it looks (red, up to yellow and white near the bed: the white starts at
  `fire_white(cutoff)` on a curve that rises fast and flattens), the resonance lowers the cooling.
- The fuel sways along the bed (two sines drifting apart) and a cell in eight cools by 3 cool
  more: the flames break into tongues. A silent voice's flame dies down to the brown ember bed
  (`FIRE_IDLE_HOT`: 120), which holds still. The ember bed: the bottom heat row glows at least
  `FIRE_EMBER` (38, brown), and heat at or below `FIRE_DARK` (48) goes out.
- The fire burns every other frame, two steps at once so the flames rise as fast as at 25 fps,
  and draws half its rows a frame, the even ones on the frame it burns and the odd ones on the
  next: 12.5 fps, half the area a frame.
- The ramp has brown only in the ember bed and no orange (olive-brown on this palette); yellow is
  a thin band between light red and white. A silent fire is not dark: flames fall to
  `FIRE_IDLE_HOT` (120) and flicker a few rows high in red. The cutoff moves the top of the ramp,
  not the heat. The idle flame moves about a third of what the band moves, so FIRE's "a note
  moves it" test asks for twice the quiet motion, the other pieces three times.

### PLASMA

- Four sines over the screen in a dither ramp. The cutoff sets its speed (0.1 to 0.8 rad a
  second, on its square), the resonance its twist, the voices' envelopes speed it up (silence
  runs an eighth of it) and voice 3's warms it (up to 0.18 of the range, moving at most
  `WARM_STEP` (4) a frame toward its envelope, so a drum's envelope does not move every cell at
  once); a note-on drops a bright ring, growing from a place its pitch sets (the pitch class
  across, the pitch up).
- Each sine runs at its own multiple of the speed (1, 0.7 back, 1.3 and 1.7 back). The four sums'
  range is -508..508; a level is one of 20 (5 ramp steps of 4 dithers). A frame draws every other
  row, alternately.
- A ripple: a bright ring `RING_W` (8) quarter cells wide each side, growing `RING_SPEED` (2)
  quarter cells a frame from its note-on; its strength at the note-on (`RIPPLE_AMP`: 224, 0.22 of
  the plasma's range) falls exp(-3 t), 0.887 a frame. One ring, not a train of them: a frame
  changes the cells on its edge, not every cell round it.
- The plasma level (0..19) of a cell is a dither glyph over two neighbours of the ramp; its
  distance table is round(4 hypot(dx, dy)); its whole-turn sine is `sine_q7` byte for byte.
- A piece begun (`scene_begin`) and drawn a wipe's rows at a time (`scene_fill`) equals the piece
  started whole (`scene_start`); PLASMA, the costliest start, draws no row before it is asked. A
  piece starts in the compose of the wipe's first frame, not in the input's call.

### The pieces (2026-11-15)

- The owner, after seeing SCENE on the device: FIRE and PLASMA stay; RULE 30, STARS and ANT were
  "meh" and went; DEMO (the logo intro) and SCOPE came in. SELECT's order: FIRE, PLASMA, SCOPE,
  DEMO, RED MOON RITE. FIRE and PLASMA are the PETSCII canvas pieces (`SCENE_PETSCII`); the
  others draw on the tile compositor and share its view path (`scene_view_rite`, `which`).
- The owner, 2026-11-16, after seeing it: DEMO first. SELECT's order is DEMO, FIRE, PLASMA, SCOPE,
  RED MOON RITE and a fresh SCENE opens on DEMO (`which` starts at zero; the view still reopens on
  the piece it was left on). The PETSCII pieces are now ids 1 and 2, so `SCENE_IS_PETSCII` tells
  the two paths apart; the fire's and the plasma's random seeds count from `SCENE_FIRE`, which
  keeps every frame of them (and their goldens) as before.

### SCOPE

- What the tap hears, as an oscilloscope: three lanes of 80 pixel rows, a voice each, of the chip
  the keys play (the tap follows the keys: chip A green and green, chip B yellow and orange, a
  core pixel and a one-pixel halo in the darker colour), a dotted dark grey centre line. Both
  chips at once would need a second tap: its ring is 1.5 KB and the RAM region keeps only a few
  hundred bytes over its floor, so SCOPE shows the keys' chip and changes colour with it.
- The tap samples every 16th sample (3 kHz), a few points a cycle, so a trace is folded by phase
  as LIVE's (`scope_trace`'s binning over the ring's two segments): the ring's last 224 points are binned in
  place (no copy: the bins are checked intact against the head afterwards, as `scope_read`
  checks), a cycle of 160 bins with the empty ones interpolated. The cycle is rotated to its
  first rising crossing of the middle (`scene_scope_trigger`), so a held note stands still at any
  phase, and drawn over the lane's 240 columns as LIVE's cycles for its octave (1 to 4).
- A held note still moves a column or two: the bins at a wave's edge (a saw's drop, a pulse's
  edges) fill differently from window to window. A trace is redrawn only when more columns than
  two an edge (`SCENE_SCOPE_EDGE_JITTER` times the cycles) move by more than a pixel; silence
  lays it flat at once.
- One lane a frame, in turn (`SCENE_SCOPE_LANES_A_FRAME`): a lane's trace (the binning and
  the 240 columns) is about 28k instructions; two a frame took the busiest ui_poll to 70.5k,
  over the allowance. A lane changes 8 times a second.
- A redrawn lane touches, in each tile column, the rows its old and new traces span over the
  columns its pixels depend on (a column's core joins it to the one before; its halo reaches a
  column each side), so a frame sends only the trace's tiles. The layers' fields do not change
  with the trace (that would make candidates of the whole lane); the chip is their `param`, so
  a chip change repaints the lanes. A tile row computes its columns' spans once and skips the
  per-pixel tests on rows away from the trace.
- With the band: 85.6 cells and 737k instructions a frame, 139 cells at most, the busiest
  ui_poll 49,659; with the song and the keys 87.5, 139 and 49,809.

### DEMO

- RED MOON RITE's intro (below, "The intro") as a piece: the same code and state, drawn whatever
  the store holds.

### Pixel art images and format

- Format: a frame of fw x fh stored pixels (gx screen pixels wide: 2 for C64 wide multicolour, 1
  for backgrounds), of which the w x h rectangle from (x, y) is coded; the rest is transparent or,
  for a patch, the base image's. Rows use the shared pool format in raw-run mode at
  `SCENE_ART_SEEK` (32) pixels: `rows[r]` is a byte offset from data, the runs adding up to w
  exactly. The colour `clear` codes a transparent run.
- A row wider than `SCENE_ART_SEEK` has a run start at every `SCENE_ART_SEEK` pixels of it (the
  converter splits a run there), and the row packet holds its checkpoints, so a span part way
  along a row is found from the checkpoint before it. The decoders trust the converter for what
  they do not check: every row's runs add up to w exactly, a patch's frame (fw, fh, gx) is its
  base's, and gx is 1 or 2.
- (ax, ay) is the anchor, in screen pixels of the unmirrored frame. Drawn mirrored, the frame's
  stored pixel x is read from fw - 1 - x and the anchor is (fw * gx - ax, ay); no mirrored copies
  are stored.
- Transparency is a colour no image of the set uses (`clear_colour`); each image is cropped to the
  rectangle its pixels cover. An unarmed pose is a patch over its armed pose when that is smaller,
  and an identical pose a one-pixel patch (`PATCH_OF_AN_IDENTICAL_POSE`); the decoders draw a
  patch's base in the patch's frame, so the generator asserts they match.

### Bitmap codec

- Run dictionary and checkpointed row packets (documented in `docs/art/bitmap-codec.md`). Nibble
  cursors for decoding. Raw vs coded modes (bit 128 of byte 15): raw mode stores the run bytes
  directly and its checkpoints are absolute byte offsets from the payload's start; coded mode reads
  runs through the pool's fifteen-byte codebook and its checkpoints count coded nibbles from the one
  before.
- The logos' scenes are coded bitmaps: Metal Chrome 9730 bytes (vs 28800
  unpacked), Cracktro Chrome 3971 bytes. Generated by host tests from `assets/logo/*.png`.

### Tile compositor

- No frame buffer (240 x 240 at 4 bits would be 28.8 KB). The scene is a stack of layers in slots
  (`SCENE_PX_LAYERS`: 24), drawn bottom first: fills, gradients (a computed sky), images
  (backgrounds and sprites, each placed by its frame's top-left, mirrored or not, with an optional
  colour remap), marks (single pixels: sparks, arcs, small discs), text in the 8 x 8 font and
  calls (a function that paints a row span: colour cycling over a mask).
- Each layer knows its box, so a tile visits only the layers over it. The scene owns the grid's
  painter region: the grid sends only the cells it marks, and composites each again as it sends
  it.
- Setting a slot to a layer that differs from what it held makes candidates of the tiles under
  both its old and its new box; `scene_px_scan` composites each candidate into a scratch tile,
  hashes it (FNV-1a, 32 bits), and marks it only if the hash differs from that of what the panel
  shows. The hash of a tile is taken again as it is sent, so it is always the panel's. The scan
  works in slices between frames.
- The grid sends the marked cells round the screen from where it stopped, so none waits more than
  a sweep. A layer's identity is its fields: a layer whose drawing changes while its fields do not
  changes `param`. A refresh sweep (`scene_px_refresh`, a tile or two a frame) sends every tile
  again in turn regardless, so a change missed that way heals within a sweep.
- The invariant: every run `grid_next_run` hands out with the scene's cells in it reaches the
  panel, or the grid is invalidated. A run is counted as shown, and its tiles' hashes are taken,
  when it is rendered; one rendered and then dropped leaves hashes of pixels the panel never got.
  So a view that has the screen back without its painter region being set again through
  `grid_region_painter` calls `scene_px_init` or `grid_invalidate` before its next frame. The
  cost: `grid_render_run` composites a run's tiles as it renders it (ui_poll renders up to two
  runs a call), so a run takes at most `SCENE_PX_RUN_CELLS` of them.
- The compositor's hashes hold under any interleaving the view can make (slots changed at random,
  the scan in slices, a rendered run left waiting while the scene changes on, sends delayed, the
  refresh sweep): once all is scanned and sent the panel is the screen (`app/scene_px.h`). At
  two tiles a frame the refresh sweep resends every tile once in 450 frames, which heals a change
  the scene missed.

### RED MOON RITE

- Two barbarians duel under a blood moon, and the music plays the fight. The vignette (240 x 240
  pixels) runs on the tile compositor. Deterministic: the same music gives the same frames.
- A kick: the leader raises his sword and chops overhead; a snare: the other parries, a spark
  where the blades meet, and the leader loses a stamina notch; a hat: both shift between their two
  guards; the bass (high/low): gives the right/left barbarian the lead, the pair drifts toward the
  one giving ground; an arp note: the torches flare; the fill (the last beat of every fourth bar):
  the leader's spinning attack disarms the other, his sword flies up spinning (the eight
  `scene_rmr_sword` frames, `scene_rmr_flights`' path) and sticks point-down in the flagstones
  with a small shake; while one is unarmed nobody attacks or parries; each bar's first row refills
  an empty stamina meter; the cutoff: the sky's palette (0..2, from darkest to brightest), wiped
  down a cell row a frame.
- Anything else plays it by its notes (the owner, 2026-11-15: the duel did not react to the keys).
  A song "has the kit" when its SCNE chunk names a DRUMS or BASS+DRUMS voice, or leaves one AUTO
  while an instrument's wavetable starts with noise (decided when it starts, so it never
  changes mid-song); such a song keeps the beats above exactly. Otherwise each note-on (a
  song's voice on chip A at velocity `SCENE_SONG_VELOCITY`, the keys on the chip they play with
  their velocity) goes to `scene_rmr_notes`: a note on chip A is the left fighter's attack, on
  chip B the right's (it takes the lead, so the pair drifts toward the other); from
  `SCENE_RMR_HIGH_NOTE` (C4) up an overhead chop (RAISE then CHOP), below a low sweep (SPIN_A
  then SPIN_B, its arc shown); a second note within `SCENE_RMR_PARRY_FRAMES` (8) is the other's
  parry, a spark of stage 1-3 by velocity (`SCENE_RMR_SOFT` 64, `SCENE_RMR_HARD` 112) and a
  shake from the hard one, and the attacker loses a notch; three notes at once flare the
  torches; a gate held `SCENE_RMR_HOLD_FRAMES` (25) without a new note sways the pair
  `SCENE_RMR_SWAY` (20) pixels round its place on a 256-frame sine, shifting guard every 32
  frames (the art cannot swap sides, so circling is drift and footwork); note-on frames less
  than `SCENE_RMR_RUN_GAP` (6) apart are a run: from the `SCENE_RMR_FLURRY`th (4) each is a
  quick strike with no wind-up met by a block, the `SCENE_RMR_RUN_LONG`th (16) the spinning
  attack (a turn every `SCENE_RMR_SPIN_FRAMES`) and the disarm; the sword is taken back
  `SCENE_RMR_STUCK_FRAMES` (40) after it sticks; a note after a pause refills an empty meter.
  The poses are the art's: no slot, size or format changed. Deterministic as the beats are.
- Silence calms it: `SCENE_RMR_CALM_FRAMES` (25) frames after the last gate went off, the torches
  and the spin's arc hold still, and once the timers have run out nothing changes.
- The torches' flames: six colours cycling up through the flame, which wobbles; flared, taller and
  with sparks over it. The prototype's cycle stage, in fixed point (Q12) with the screen's sine:
  `sin(y * 0.9 + frame * 0.7)` as 256ths of a turn. The spin's arc: 14 pixels on an ellipse round
  the spinning fighter, turning.
- A frame is spread over the main loop's passes: the compose (the vignette's step: its music, its
  state, its layers set again, which makes candidates of the tiles under what moved; a top layer
  over what the screen draws over the scene this frame; the cells the screen drew over put back
  blank within the frame's budget; the refresh sweep's tile while the music moves it; the cells
  the budget leaves for the scan); the scan, a slice of `SCENE_PX_SCAN_SLICE` candidates in each
  ui_poll that has nothing to send: each composited, and marked to be sent only if it changed. The
  scan stops marking once the frame has spent its `SCENE_VIEW_FRAME_CELLS`, and goes on from that
  tile at the next frame.
- The vignette: three passes of the four bars give a disarm each; the fill is bar 4's last beat,
  which it turns into the spinning attack and the disarm. The bass split: 50 (D3) and up gives the
  right barbarian the lead (`SCENE_SONG_BASS_SPLIT`).
- A fighter's anchor is his feet: the prototype drew him from (x - 58, FEET - 112), mirrored from
  (x - 70, ...), 70 = 128 - 58. The arena is opaque under the sky's last rows (136-139) and below;
  the flames are the prototype's mask, 10 x 12 above each torch at (26, 104) and (212, 104).
- The spark's stages are the script's: 141, 109 and 77 pixels drawn, a disc of 29 among them; a
  pixel drawn twice keeps its last colour.
- A sky is a gradient computed on the device plus the pixels it does not give (moon, wisps,
  hills), smaller than the whole sky (`skies_both_ways` measures the other choice). The three
  palettes follow red-moon-rite.js's PALS from row 16 to 140 with 6-row seams. A row wider than
  32 pixels has a run start every 32, with checkpoints in its row packets.
- The skies are stored as gradients plus overlays because that is smaller than whole images.

### RED MOON RITE's art pack

- **Why a file.** Pairing as a central (BLE_CENTRAL level 1) costs about 5.5 KB more than
  connecting out without it, and the image had 284 bytes left under its ceiling. The owner chose
  (2026-11-15) to move the art, the image's largest table, into the store as the first art pack,
  general enough that a site pack builder can make others later. What stays in the app is
  choreography, not pictures: the motion tables, the skies' gradients and the torches' boxes
  (`scene_rmr_motion.c`, 834 bytes of tables), and the shadows, flames, sparks and arc drawn by code.
- **The format** ([art-pack.md](reference/art-pack.md)) is the art's own run-length rows,
  unchanged, so the scene's goldens and instruction counts stay as they were: a header, a slot
  table (the piece's pictures, each a size and a frame count, which a pack must match exactly), a
  frame table (each frame's rectangle, scale, transparent colour, anchor, base and row table),
  then row tables and shared row packets, and a CRC. The firmware's checks are `art_pack_head`
  (the header and slots, which the SysEx PUT also runs on its first DATA, as a `.sid`'s header
  is) and `art_pack_load` (every frame, row table and row offset).
- **Drawn in place, by pages.** The store keeps a file in 1,248-byte chunks, three to a sector
  with record headers between them, so a file is not contiguous in flash. Rather than copy 40 KB
  into RAM (there is none to spare) or make the store contiguous (a new store format), the pack
  is laid out in pages of the chunk's size and nothing read in one piece crosses one: the tables,
  each row table, each row packet. A packet that would cross starts on the next page (the
  shipped pack is 41,037 bytes, 33 pages). A row offset is a file offset, and the decoder
  maps it with one table look-up (`page[off / 1248] + off % 1248`); `scene_image` points at the
  page table where it pointed at the runs. The RAM is 41 frames of 24 bytes and 53 page
  pointers, 1,196 bytes in SCENE's state (the RAM region keeps 5,668 bytes free, over its 5,120
  floor).
- **No read of the whole pack.** Its trailing CRC covers every byte before it, so the CRC-32 of
  the whole file is the fixed residue `0x2144DF1C`, and the store already keeps the whole file's
  CRC (checked against the PUT's at END, each chunk under its record's own CRC): the loader
  compares that number and never reads the 40 KB. It decodes no row either: a wrong run draws
  wrong pixels and nothing else, since every write is clipped to the span asked for.
- **Swapped while drawn.** The view holds the store file it opened; each frame it asks the store
  whether that file is still the same (its key's record, its id) and opens the pack again if not,
  repainting the whole screen, so a pack replaced or deleted is let go before its chunks can be
  erased. With none, it looks for one every 16 frames (a third of a second).
- **The intro** (`scene_intro`, its own state and entry points so it can also be a piece of its
  own). Without a valid pack RED MOON RITE must not be blank (the owner): it plays a demo-style
  intro, the Metal Chrome logo (rows 64-160, black left transparent) between two starfields, with
  the logo's glow in the colours of what is played. The first version's three raster bars were
  plain on the device (the owner, 2026-11-15).
- The stars: 24, one every 5 pixel rows above (10-60) and below (166-226) the logo, never behind
  it, so a star's frame repaints only star tiles. Three depths (dark grey, light grey, white)
  drift left at 1/8, 1/4 and 1/2 a pixel a frame in silence, and twice to eight times that while
  notes sound, with the cutoff. A star that moves a pixel touches its old and new tiles; one that
  has not moved touches nothing.
- The glow is the logo's own halo, the bitmap's purple and blue pixels, remapped to a pair per
  role: a kick light red and red, a snare yellow and orange, the bass orange and brown, an arp
  light green and green, a hat cyan and light blue (the frame's strongest hit wins); 25 frames
  after the last gate the calm pair, the bitmap's own. A new colour sweeps down the logo a tile row
  every second frame (24 frames for the whole logo), so a changing glow paints bands of colour
  downward. A sweep's row is marked to be sent (all 30 cells) rather than scanned: every row has
  halo pixels, so a scan would composite each tile twice for nothing. The sweep runs in the
  compose once the frame's cells are counted (`scene_intro_glow`) and waits a frame when fewer
  than a row's are left: marked before, it sent 210 cells in the frame MIDI learn's frame opened
  over DEMO.
- Repainting the logo's tiles is affordable because the logo's rows are read through a cursor per
  pixel row (`grid_bitmap_span`, `grid_bitmap_cursor`): the logo has no checkpoints (one every 256
  pixels), and a seek from the row's start to the right edge walked about a hundred runs a row
  (a tile cost about 5,000 instructions; bars behind the logo once took a ui_poll to 95,727). A
  tile row is drawn left to right, so each span resumes from the run where the last one ended.
  Eight cursors (one per pixel row of a tile row, 64 bytes); checkpoints every 32 pixels instead
  would have cost 1,397 bytes of flash and the logo's size bound.
- In the emulator with the band: 45.8 cells and 175,494 instructions a frame, 65 cells at most,
  the busiest ui_poll 29,106 (the bound 64 cells, 100, 192,000 instructions, 62,000). The image
  grew 1,360 bytes (the intro, the cursor and the toast fixes; 32,248 left under the ceiling);
  RAMTEXT did not move; the RAM region keeps 5,432 bytes free.
- **FORMAT** takes the pack with the rest of the store; the intro plays until it is sent again.

### RED MOON RITE music

- From a song: the voices' roles (DRUMS, BASS, ARP/LEAD) from the song's SCNE chunk, and where it
  leaves a voice AUTO, guessed from the current and the last bar: a voice that played an
  instrument whose wavetable starts with noise (a waveform byte with bit 7) is DRUMS; of the
  others, the one whose lowest note is lowest is BASS, the rest ARP.
- A drum voice's note is a KICK, SNARE or HAT: the SCNE chunk's drum table's for its instrument,
  else by the drum's pitch, the first wavetable step's note (an absolute note, or the row's note
  moved by a relative one): below `SCENE_SONG_KICK_BELOW` (100) a kick, from `SCENE_SONG_HAT_FROM`
  (106) a hat, a snare between (MIDI numbers).
- The place: a row is each row event of voice 1 (`SCENE_SONG_CLOCK`); its place in the bar is the
  pattern's row modulo 4 beats of the song's rows a beat (the MIDI chunk's, else `SCENE_SONG_RPB`:
  4), and the bar counts each time that place goes back; the fill is the last beat of every fourth
  bar. The bass's note is high when it is above the middle of the bass's range over the current
  and the last bar (the prototype's 50, D3, while that range is a single note:
  `SCENE_SONG_BASS_SPLIT`). Every voice's gate; a voice muted (or held by the keys, KEYS A) plays
  no part.
- From the instrument (no song playing): each note-on is a hit by its voice's waveform as LIVE
  shows it: with noise a drum by its pitch, as above; else the lowest note held is the bass, the
  others the arp. A free clock makes a row every `SCENE_SONG_FREE_FRAMES` (3) frames while a note
  is held.
- SIDOU LOOP's instruments: 1 the bass (saw), 2 the lead (pulse), 3-5 kick, snare and hat (noise
  first, at absolute notes $D4, $DC and $DF). Under KEYS A the keys' voices count as muted. With
  no song the instrument plays: a noise voice's note-ons are the drums, the lowest held note the
  bass, the others the arp, and a free clock makes a row every `SCENE_SONG_FREE_FRAMES` frames.
- A BASS+DRUMS voice gives its kit's kick and snare as drums, DICE's drums over the bass as the drum
  and the bass at once, and its other notes as the bass; an older SIDOU reads the role as none of its own, so the voice
  plays no part. An SCNE chunk without the drum table reads as no drums. An ACID voice (1.8) is
  the bass.

### Tests: SCENE pieces

- A SCENE golden is a fixed frame with a known audio state: a chord held for a second from the
  piece's start. The tap runs under SCENE and goes off under the menu.
- A chord's note-ons show on every piece within two frames (the key scan's debounce, then a
  frame). FIRE's idle flame flickers in silence (about half of what a chord moves), so the chord
  must move it at least half as much again; the other pieces calm to a third.
- SCENE is measured with the band playing (an arpeggio note every 4 frames, let go after 3, a bass
  note every 8, let go after 6) and the filter wide open (the busiest PLASMA, the hottest FIRE),
  150 frames a piece, and the wipe to the next piece with a chord held. The bounds are about 10 %
  over the measurement (`docs/art/README.md`, "SCENE"), never looser than at first: cells a frame
  (average, most) FIRE 125.0 and 159, PLASMA 138.4 and 200 (the cap), SCOPE 85.6 and 139, DEMO
  as the intro; instructions a frame 101.6k, 141.4k and 737k; SPI a frame at worst 13.85, 17.64
  and 12.29 ms. Every piece is measured again with the song playing and the keys on chip B
  (`every_scene_piece_with_the_song_and_the_keys_stays_within_its_budgets`): within the frame's
  cells, the SPI budget and the poll allowance.
- The scan's slice stops at the cells the frame has left (it could mark up to a slice past
  them, which SCOPE, the first pixel piece to fill a frame, showed as 207 cells).
- The busiest `ui_poll` of any PETSCII piece is FIRE's (58.9k: its two burns, half way between
  frames): `SCENE_WORST_POLL` 62,000.
- The budget tests use a band (an arpeggio every 4 frames, a bass every 8, a high note every 16)
  and a simple envelope per voice standing in for the tap's ENV3; `scene_on` opens the cutoff wide
  for the busiest plasma and the hottest fire. When MIDI learn's frame appears over the view, the
  view leaves the cells the frame covers alone and counts what it sends; a showing toast's cells
  cost the copy nothing because its overlays stay.
- A piece starts in the compose of the first frame of the wipe that brings it in (SELECT, or the
  menu's ALGORITHM on SCENE), inside `ui_poll`, not in the input's call (`ui_encoder`). The input
  and a frame can fall in one main-loop pass, between two drains of MIDI, so the busiest input and
  the busiest pass after it (from `midi_drain` to `midi_service`: the drain, `play()` and
  `ui_poll`'s frame with the start) stay within the poll allowance together. Measured, the busiest
  of every piece: SELECT 203 (to RULE 30, since gone) and a pass of 60.7k (to FIRE: a frame of its burns);
  the menu's ALGORITHM 170 and 60.7k. Bounded about 10 % over: `SCENE_INPUT` 230,
  `SCENE_START_PASS` 67,000. PLASMA, the costliest start, drew its whole canvas in the input's
  call (48.8k) until the start moved into the frame (32.7k a pass).
- SELECT from RED MOON RITE to FIRE clears its painter region, which marks every cell, and the
  busiest pass after SELECT to it, or the menu into it, is one of its `ui_poll`s (its start, or
  two runs of the compositor): `RMR_INPUT` 1,050 and `RMR_START_PASS` 65,000, about 10 % over the
  measurement.
- MIDI learn's frame over SCENE and LIVE comes in at once over a view that composes every frame:
  the view leaves it the cells it covers (`app/screen.h` `screen_cover`) and its overlays stay
  (`SCREEN_OVER`), so no frame, the frame's first and the one after it closes included, sends more
  than the view's frame cells or the SPI budget.
- SYNC LEAD sounds on voice 1 alone (voices 2 and 3 have no waveform: they clock the sync), so
  SCENE hears them as silent and their parts stay still.

### Tests: RED MOON RITE (emu-gate `tests/screen.rs`, `tests/scene_budget.rs`, sidou-tests `tests/app/scene_rmr.rs`, `tests/app/scene_rmr_drawing.rs`, `tests/app/scene_art.rs`)

- RED MOON RITE is measured over a minute of the demo song: cells a frame against the prototype's
  117 on average and 176 at most, SPI, the main loop's instructions a frame, the busiest `ui_poll`
  and pass; then, on runs of 20 s each (fm1-emu is deterministic), the busiest call of each kind a
  `ui_poll` makes for it: a scan slice (`scene_view_idle`), a run rendered (`grid_render_run`, two
  a `ui_poll` at most) and the costliest tile (`scene_px_tile`).
- Measured: 98.8 cells a frame on average and 170 at most (the budget allows 180), 8.7 ms of SPI a
  frame and 15.0 at worst, 904k instructions a frame, the busiest `ui_poll` 56.4k, pass 57.5k,
  scan slice 56.3k, run 24.6k, the costliest tile 5,930. That tile is over the bench's
  (`scene_budget.rs` `TILE_WORST` 5,300: two fighters, the spark and the arc over the arena), so
  the run and slice caps are 4 and 8 cells (`app/scene_px.h`): two runs, or a slice, and a song's
  analysis slice fit a pass. Bounds about 10 % over.
- Under the keys' band RED MOON RITE plays the notes' mapping (since the refresh): 66.0 cells
  a frame, 169 at most, 650k instructions (bounded at 73, 186 and 715k; the beats' mapping had
  measured 120.5, 136 and 1.03M: the hits' sparks and shakes now make the busiest frames, the
  drift the average). With the song and the keys: 113.0, 148 and 1.04M. RED MOON RITE's `ui_poll`s render the
  compositor's runs (two of `SCENE_PX_RUN_CELLS` (4) painted cells, bounded by `scene_budget.rs`)
  and have their own bound, as has the wipe into it from DEMO.
- The notes' mapping is proved frame by frame on the host (`scene_rmr.rs`: each reaction from
  `scene_rmr_notes` and `scene_rmr_frame` alone, and the same notes twice give the same states);
  the kit's beats keep the script's trace test unchanged; `scene_song.rs` proves which songs have
  the kit and that the keys' notes carry their chip and velocity; on fm1-emu the keys attack,
  parry, flare the torches and disarm with a long run.
- The PNGs in `assets/scene/` are compared decoded (size, depth, palette, transparency, pixels),
  not byte for byte, because Node's zlib may compress the same image to other bytes. The test needs
  Node and is skipped without it.
- Against the script's golden frames, the device's torches and the 16-row status bar are left out
  (the test function `left_out_of_the_script_goldens` masks them). The spin's arc uses the device's
  sine (`app/sine.h`), so up to two pixels per arc mark may differ from the script's. The sky takes
  the cutoff's palette at the prototype's 0.36 and 0.68 of the cutoff's range (737 and 1392 of
  2047).
- The demo song's fourth bar ends in the fill (about 8 s in, at 6 frames a row): the spinning
  attack lands and knocks the sword from his hand, then the sword sticks in the floor; the goldens
  are taken before the sword's recovery. Voice 3 is the drums: with its bit set in the interrupt's
  mute mask (`song_ctl.mute`, as a mute command sets it) the chops and parries stop.

## Boot, help and about

### Boot sequences

- Two sequences: the full one (after an install, or HOME held at power-on) is the banner and
  READY., LOAD"SIDOU",8,1 typed, SEARCHING FOR SIDOU, LOADING with raster stripes in the border,
  READY. and RUN, then the title card (the logo's scene or a slot with ramp lines); the short one
  (the default) is the title card alone.
- HOME held at power-on: the first HOME press edge reported by the key scan (after the debounce,
  about 3 ms) is part of the hold, not a skip. The key scan starts with the interrupts after the
  LCD's init, about 400 ms in, and platform/fm1/main.c reads it 3 ms later. Without the hold, HOME
  skips from the very first frame. The full boot also plays once after an install (no settings
  record, or another version's), and there the first HOME skips it.
- The boot never holds the instrument up: audio, the tick, MIDI and the interrupts start before the
  screen's first frame, and the main loop plays the keys and MIDI while it runs. Anything ends it: a
  button or encoder (swallows the event), and a note from the keys or MIDI (which also plays). Only
  the LCD's reset and wake-up delays (`lcd_init`, under 400 ms) come first.
- A note on and off between two frames (a fast tap, or MIDI) leaves no gate for the frame to see,
  yet still skips the boot and plays.
- The loading stripes: xorshift32 for repeatability (the same step gives the same stripes), each
  cell row of the border two colours split at a random height (a lower eighths glyph); 116 border
  cells, about 10 ms of SPI, change every other frame at most (`BOOT_STRIPE_MS` 80 ms). The logo
  holds still while the wipe into the card runs (the wipe is sized for a view that does not move).
- The first boot frame draws the whole screen (`ui_init`, before the display is on); the SPI budget
  holds from the second frame. On the device the first frame is a full screen of SPI, about 80 ms;
  fm1-emu sends SPI without its transfer time, so the emulator shows only the order.
- A button during the boot skips it and does nothing else: FX would open LAB and OCT+ step the
  octave, both visible on the screen. HOME not held at power-on is a skip like any other.
- The short boot shows the title card for 1.2 s from about 0.4 s in, then an 8-frame wipe to LIVE:
  it ends between 1.6 and 2.2 s.
- HOME held at power-on is held 600 ms. From the full boot's first frame (about 400 ms in,
  app/boot.h): LOADING from 3.0 s to 5.6 s, RUN typed by 6.5 s, the title card from 7.0 s to 10.0 s,
  then the wipe. The shots fall at 4.3 s (the loading stripes on the border), 7.2 s (the prompt:
  rows 7-13 hold READY., LOAD..., SEARCHING..., LOADING, READY. and RUN, where LIVE has its second
  voice), 8.0 s (the title card) and 11.2 s (LIVE); the title card's wipe starts 7.0 s in, so its
  budget is measured from 6.8 s.
- The full boot is measured for 260 frames from HOME held at power-on: every frame after the first
  (drawn whole before the display is on) within the SPI budget. The full boot's busiest `ui_poll`
  measured 33k and a frame 37k instructions: bounded at 38,000 (`BOOT_WORST_POLL`) and 42,000
  (`BOOT_PER_FRAME`).
- fm1-emu does not decrypt a bare image's XIP, so the plain XIP window over the store (from flash
  0x93000 up, Felucca's `fl_plain_window_init`) is checked through SFCENC's registers, which
  fm1-emu models, and a byte written into the flash chip read back through XIP.

### Boot guard

- Firmware that crashes or hangs early in every boot ends in UBOOT after `BOOTGUARD_FAILED_MAX`
  failed boots (2), which still accepts updates. The state lives in .noinit RAM: a reset keeps it,
  power-on fills it with noise. A magic word and a check word (magic ^ pending ^ failed ^
  `BOOTGUARD_CHECK`) seal the guard: a guard whose check does not match is taken for power-on noise
  or another firmware's, so only counts SIDOU wrote send a boot to UBOOT.
- Each boot that finds the previous one still pending counts it as failed (a crash, a watchdog reset
  or a power cut before it was stable); a boot is stable once the main loop has run
  `BOOTGUARD_STABLE_MS` (10 s), and the count is cleared. An intentional reset (an update's commit)
  is not a failure (`bootguard_leave` clears `pending`).
- The guard lives in .noinit RAM, so the tests play a reset by calling `bootguard_boot` again on the
  same state (host/crates/sidou-tests/tests/app/bootguard.rs).
- Felucca keeps its own boot guard one word into the same RAM (magic "DRGB", failed, pending). With
  SIDOU's magic still in place, words Felucca (or anything else) left behind start a fresh guard
  rather than counting as failed boots.
- Felucca 1.6.1's 68-byte crash record overlaps the boot guard: only SIDOU's magic survives it
  (Felucca writes that word only on a second-core crash), so foreign words after a valid magic must
  not count as early deaths.

### Watchdog

- fm1-emu resets the chip as the FM-1 does (P33: the watchdog, and PR_PWR, which `fm1_reboot` and
  `fm1_enter_uboot` write): the core starts the firmware again from its entry with the chip's
  registers as the loader left them and RAM kept (the guard's `.noinit` words, the boot-state
  mailbox). A test boot dies as a crash does: the test raises an exception on a vector still on its
  fatal stub, and the firmware's fault handler records it and resets the chip. fm1-core does not run
  the fatal handler's first instruction, `trigger` (the debug unit's trace stop, which changes
  nothing else), so the test steps over it (host/crates/emu-gate/tests/bootguard.rs).
- What UBOOT does next is the mask ROM's, which fm1-emu does not have: the tests stop at the
  firmware's reset request (`Machine::stop_at_reset`) and check the request, the `usb_update_mode`
  mailbox and that the boot went no further.
- The hang build (`-DSIDOU_TEST_DEATH=hang`, `SIDOU_FM1_DEATH_BUILD`) runs hardware checklist
  section 10's first half in the emulator: with OCT- held it hangs 1 s into each boot with the
  interrupts off, the watchdog resets it 8 s after the last feed, twice, and the third boot enters
  UBOOT. In that build `fm1_enter_uboot` is inlined into `fm1_cstart`.

### Title cards removed

- The full-screen title cards (THE OSCILLATOR, THE SCENE, THE CHIP) and the CARDS setting are gone.
  The owner decided they add little and slow down switching between views: CHIP and SCENE now open
  at once from the menu and HOME from the menu returns to LIVE directly. Removing them frees about
  20 KB of flash, their bitmaps, glow and tests included.
- SETTINGS' byte 1 stays in the record as a reserved byte (written as 0, ignored on read), so the
  layout and schema version are unchanged and every older record still loads.
- The boot's own title card (the Metal Chrome scene with the version and PRESS ANY KEY) is not one
  of them and stays, with the bitmap codec, the screen's reveal and its banded cut.

### Help card

- Drawn in units (title bar, then each line), as many as fit `HELP_FRAME_CELLS` (190) a frame, so
  that no frame sends more than 200 cells whatever it covers. A card takes at most two pages, eight
  lines each. Lines fit 14 characters, the control and what it does.
- What a line does can be the state's own words: a first byte `HELP_TEXT_K1`..`HELP_TEXT_K4` names
  the knob's control of the slot in `arg`, `HELP_TEXT_QUANT` the quantise in `arg`.
- HOME acts on its release: a tap goes home; a hold of 600 ms opens the card of the view that
  shows, in the state it is in. SELECT turns a card of two pages; any other button or encoder
  closes it and does nothing else; the note keys keep playing the view under it. On a full stack
  the card has its own slot (`screen_push_over`).
- Undo keeps one step, and the song views that undo (STEP and TRACKER) say so on their cards.
- `every_control_a_view_takes_is_on_its_card` (host/crates/sidou-tests/tests/app/help_view.rs)
  probes each state's input handler with every button but those the global handler takes first
  (HOME, SEQ, PLAY, REC; SAVE is `save_key`'s), and every encoder both ways, alone and with EDIT
  held. STEP's lone SCL is skipped: it waits there for EDIT. Then it adds what acts outside the
  view's input: HOME, SAVE where `save()` has a meaning of its own (`saves`), the keys and SEQ in a
  song view, K1..K4 where `chip_view_page` gives the panel a page, REC in LAB, and ENV, LFO and FX
  on INSTR.
- A card line's control words map to controls in `controls_of`: E+ or EDIT+ means with EDIT held;
  another modifier (STEP+, GLO+, SAVE+, ARP+, SCL+) names a gesture no probe makes; info lines
  (SETTINGS KEPT, MACROS RESET, ...) name no control.
- SAVE AS's name is a value ALGORITHM edits, not an item. The questions (CONFIRM, UNSAVED) take
  SELECT and ALGORITHM for nothing, so their cards name neither and the completeness check does
  not ask for them (`a_question_takes_it_for_nothing`).
- The help card shows once HOME has been held about 600 ms (the test accepts 560 ms on, at the
  frames' granularity, and a second and a half at most); it is drawn whole in six frames (the test
  waits 400 ms). Letting HOME go leaves it; K1 closes it and does nothing else; SELECT turns a card
  of two pages. HOME tapped still acts on its release.

### First-run tour

- Follows the full boot an install plays: TURN K1, PRESS ENV, HOLD HOME FOR HELP. An answered
  step's toast goes at once and the next comes 1.6 s later; unanswered, a step shows 8 s, then
  1.6 s to the next. A toast raised under a help card waits until the card closes.
- The tour's step (`views.tour`): 0 off, 1 the boot, 2 TURN K1, 3 and 5 the gaps, 4 PRESS ENV, 6
  HOLD HOME FOR HELP; each toast waits for its action, 1.6 s after the one before.
- First-use tests (host/crates/emu-gate/tests/first_use.rs) drive the panel as a player does on a
  fresh song and judge the result as an ear would, not sample for sample (the bit-exact tests are
  song.rs's and song_store.rs's): a sound loud enough over its length (RMS over 10 ms, at least 250
  at the chips' scale at the pot's power-on reading, which a click of a few samples never reaches;
  silence under 40, the tail gate and the thump leave a little), its pitch (the chip's frequency
  register and the audio's own fundamental, over 8,192 samples from 50 ms after the onset, past the
  onset's thump that an estimate over the start takes for a low note), on time (onsets at the rows'
  times) and each instrument told apart from the others.
- Two sounds are told apart by a clear difference in loudness, length (10 ms windows within 20 dB
  of the loudest), brightness (the spectral centroid), busyness (zero crossings a second), how much
  holds on (the mean RMS 50 to 150 ms after the loudest, over the loudest), how pitched it is (the
  normalised autocorrelation's highest peak at 2 to 20 ms lags), pitch (more than a semitone) or
  pulse width (a tenth). AD and SR are not part of it: an ear hardly hears PULSE's from BASS's on a
  short note. A digi drum (its voice muted, the sample on the volume register) is judged by length
  and brightness.
- An onset is a 10 ms window over half the floor and at least 1.8 times the quietest of the 20 ms
  before it (a rise, not the last note's tail), every 5 ms, searched from 40 ms before its row to
  80 ms after; it may be half a player frame and a 5 ms window from its time. The chip kit's drums
  sound a frame after their row (their first frame is the test bit with the gate off, decision
  record 0009); the lead, the bass and the digi drums at once.
- PRESETS is followed by a step press 150 ms later, as a hand moves from the knob to the keys; the
  first press after PRESETS must audition the instrument PRESETS picked. The device once played the
  previous one there and fm1-emu does not reproduce it, so the test stays as the guard.
- REC from the keys is compensated: the device places a key 6.0 ms before it reads it
  (`REC_LAG_SAMPLES` 265: the double buffer, less half a block, and the debounce). The test places
  a key a known time before or after a row's first sample leaves the DAC, using song control's
  sample count against the DAC's clock (each audio interrupt's snapshot places its block's samples,
  since the DAC never stops), and sweeps where OFF turns over: at 0 with the 6.0 ms compensation.
- PLAY on a fresh boot is quiet until the song's first note, 140 ms later: chip B plays its
  power-on envelope release out where it is made, so the keys moving to it make no thud.

### About

- Frame-by-frame cost planning: the logo is still (a bitmap sent once, under the wipe); the bars are
  five bands of 4 pixels, one moves a band on each odd frame, so each moves at most every 4 frames;
  the credits fade on even frames, two text rows at most at a time; the scroller moves 2 pixels a
  frame, each letter a white overlay over the bars' cells (no bar has white in it), bobbing a whole
  cell row at a time on a sine; the stars are one-pixel overlays in three layers, moving a pixel
  every 4, 2 or 1 frames.
- It composes every frame and holds still while a wipe or a raster runs (`screen_animating`): the
  wipe sends its own rows and nothing else. The credits pages cascade: each row appears
  `ABOUT_ROW_DELAY` frames (4) after the one above and is shown `ABOUT_ROW_FRAMES` frames (86),
  fading through 4 levels a level every other frame (so at most two rows change in a frame, all on
  even frames).
- Silent mode (unsaved changes) selects
  different scroller text.
- About's first heading is at 2x: SIDOU and the version centred, or a version too long for
  both alone. The cracktro averages at most 120 cells a frame. The scroller's overlays sit over the
  bars (app/about.c asserts it); it is white and no bar colour is white, so it always reads.
- While ABOUT's tune is the song, SEQ and the menu's TRACKER are refused with a toast: a song view
  opened over ABOUT would edit ABOUT's tune, and closing ABOUT would lose the edits.
- A wipe into About sends only its rows, because app/screen.h sizes a wipe for a view that holds
  still under it. A wipe frame sends at most `SCREEN_WIPE_ROWS` rows (4) and its edge row; the view
  under a wipe holds still.
- About is measured over a full round of its pages (the first, SIDOU's, and the credits, 4.8 s
  each). It composes every frame, so its busiest `ui_poll` is one compose and a run and every frame
  costs about the same. With Cracktro Chrome (a still bitmap at the top, the bars behind the
  scroller) its busiest `ui_poll` measured 72k and 118k instructions a frame with the rendering of
  its 87 cells, 3.0M a second (1.2 % of 240 MHz): bounded at 80,000 and 130,000.
- The wipe into About is started at every 5 ms phase against the firmware's frames. Revealing a
  bitmap a few rows a frame (all of the boot's title card, About's lettering band) costs no more than
  revealing cells: measured with Cracktro Chrome, About's wipe 65k busiest `ui_poll` and 118k a
  frame, the title card's 30k and 134k (4 rows of its scene and the edge a frame); bounded at
  `WIPE_WORST_POLL` 72,000 and `WIPE_PER_FRAME` 150,000 (host/crates/emu-gate/tests/screen.rs).

### Logos

- A logo is a table in flash: its footprint, cost, a draw function for one frame of its animation
  into the footprint, and optionally a full-screen scene. Draw sets every cell of the footprint
  (glyph, colours, overlay, pixel region), so the caller composes it like any other part, every
  frame or once. Its animation runs on the caller's frame count (25 fps); frame 0 is the still. Its
  background is its own: no transparent one. The grid has one pixel region and it is the logo's: a
  screen shows one bitmap logo at a time, and a view switch clears it.
- Pulse Train is drawn in code with font glyphs and overlays; it changes only on even frames (the
  stripes on frames 2, 6, 10, ..., the pulse on 4, 8, ...). The chrome logos (Metal Chrome and
  Cracktro Chrome) are bitmaps (generated from assets/logo/*.png): their draw hands the footprint to
  the renderer's pixel region, which shows the bitmap's cells pixel for pixel; the cells are blank
  (white on the background, no overlay) so the bitmap shows alone, and what the caller writes in
  them afterwards draws over it. Still: no overlays, and no cell changes after the first frame.
- Flash cost against 4 bits a pixel raw: Cracktro Chrome is a quarter of raw; Metal Chrome's
  dithered glow (single pixels of blue, purple and light red over black) makes short runs, a third.
- Cracktro Chrome's `CRACKTRO_BAND` (cell rows 9..17) holds its pixel rows 76..135 (row 75 is its
  black outline on black); Metal Chrome's `METAL_BAND` (cell rows 10..19, pixel rows 80..151) holds
  the chrome, the black outline and the purple shadow 3 pixels down and right (81..145). The
  letters' colours appear nowhere else in the sky; the glow dither reaches 13 pixels beyond the
  letters and the band cuts it.
- Each logo fits each consumer: the boot title card (`BOOT_LOGO_ROW`, `BOOT_LOGO_ROWS`) and About's
  band (`ABOUT_LOGO_ROW`, `ABOUT_LOGO_ROWS`), centred, its overlays sharing the pool with About's
  stars (one a cell at most) and scroller (two a column at most); app/boot.c and app/about.c assert
  the slots sit between the ramp lines. Pulse Train's cost is measured over 200 frames: two cycles
  of the stripes and more than one of the duty sweep.

### Credits

- `app/credits.c` comes from CREDITS.md (`SIDOU_CREDITS_UPDATE=1`
  host/crates/sidou-tests/tests/app/credits.rs). Credits are generated from CREDITS.md by a host
  test: a page per section, each line wrapped to `CREDITS_COLS` characters (26, inside the frame and
  its margin) in upper case and the screen font's ASCII (accented letters lose their accents); a
  credit longer than a page starts one and goes on under "<SECTION> (CONT.)", and nothing shares a
  page with its tail.
- The test that everyone is on a page reads the bullets with its own small parser (`bullets`,
  `name_parts`), not the generator's, so it does not share the generator's mistakes.
- Each `## Section` becomes pages headed by its title; text before the first goes under "CREDITS". A
  bullet `- **Who**: what` (or starting in bold without a colon) gives "who" lines (brighter) and
  "what" lines. Lines wrap at `CREDITS_COLS` in upper case; accents are dropped, quotes and dashes
  made ASCII, anything else outside the font becomes '?'.
- Names wrap between names, never inside one that fits a line: each part at most 4 words, split
  after ", " and " AND ", and before " (" when both halves fit ("EMILIE GILLET" / "(MUTABLE
  INSTRUMENTS)"); other text wraps at any space.
- A bullet stays on one page when it fits; a longer one starts its own page and goes over as many
  `<SECTION> (CONT.)` pages as it needs, cut where who ends and what begins. Nothing follows it on
  its last page: the credits are attribution, and a bullet's tail never runs into the next one.

### Bitmaps

- `bitmap_codec`'s run dictionary (a pool's first fifteen bytes are its codebook) and checkpointed
  row packets (docs/art/bitmap-codec.md) let any row or span decode without another row or a scratch
  buffer; a byte holds a run of at most 16 pixels; checkpoints at an interval each pool carries
  (`GRID_BITMAP_SEEK`, 64, is the tools' default: the logos use 256, RED MOON
  RITE 32). Pools are shared across images or kept independent, whichever is smaller.
  `byte_run_size` is the original byte-run coding, kept as the size comparison's control.
- Each logo's run pool is its own array, named after its first logo: the firmware links only the
  logos it shows (`--gc-sections` with `-fdata-sections`), so a pool no shown logo reads (Cracktro
  Chrome's, which the host tests keep) stays out of the image.
- A logo PNG is indexed, its colours art palette colours (in any order), at most the screen and in
  whole 8 x 8 cells. The default logo comes first (app/logo.h).

## Tests and budgets

### reSIDfp as the reference

- reSIDfp (`third_party/libresidfp`, GPL-2.0-or-later) is a test-only reference, reached through
  `residfp-sys`; it is never linked into firmware.
- `residfp-sys/build.rs` does not take upstream's `-ffast-math -fno-unsafe-math-optimizations`:
  the reference follows strict IEEE semantics, like SIDOU's own core. It builds with
  `-ffp-contract=off` so that the tables sidou-tablegen takes from reSIDfp come out the same on
  every host (arm64 compilers contract to fused multiply-adds by default, x86-64 ones do not).
- `shim.cpp` catches every exception in each entry point that calls into reSIDfp, so none
  crosses into Rust: `residfp_new` returns a null pointer and the others -1; `residfp_free` only
  runs a destructor, which cannot throw.
- reSIDfp writes a clock's samples without a bound: `Sid::clock` asserts the buffer holds
  `Sid::max_samples(cycles)` (the cycles at the sampling ratio, plus 64).
- reSIDfp keeps the 6581 filter's range (`setFilter6581Range`, the VCR's uCox) once per process:
  setting it changes every 6581 chip, existing ones included. Its default is no call at all
  (uCox 20e-6, about 0.487 on that scale); the filter curve is kept per chip and model. So
  profiles.rs is its own test binary, and every reSIDfp filter measurement there holds
  `RESIDFP_FILTER_RANGE_IS_PER_PROCESS` and sets the range first.
- `setCombinedWaveforms` rebuilds the pulldown tables of the chip's current model, so it is set
  after the model.
- `clockSilent` (`Sid::clock_silent`) clocks the three waveform generators and voice 3's envelope
  only: all that OSC3 ($1B) and ENV3 ($1C) read. Voices 1 and 2's envelopes stand still.
- `ResidfpEngine::new(.., decimate)`: reSIDfp's DECIMATE mode (its ZeroOrderResampler, linear
  interpolation) is the choice wherever timing or pitch is measured. Its rate is off only by
  integer rounding: the resampler steps by `int(clock / fs * 1024)` in 1/1024 cycles
  (`residfp_decimate_rate`; PAL at 44,100 Hz is about 44,100.80 Hz, 0.0018 % fast). RESAMPLE
  (two-pass sinc) sounds better but runs about 0.02 % fast (44,110 samples per 44,100 expected).
- reSIDfp's `reset()` leaves each envelope counter at its power-on 0xAA and each accumulator at
  0x555555, as on the chip; `sid_init` powers SIDOU up in the same state, so both engines start a
  script of writes alike.
- `render_sidou` / `render_residfp` apply writes at PAL frame (50 Hz) boundaries and return float
  samples in [-1, 1]; `PAL_CYCLES_PER_FRAME` is 985,248 / 50 rounded, 19,705.
- `register_probe::probe` reads OSC3 and ENV3 from both engines at the same chip cycles without
  rendering audio (SIDOU through `sid_clock`, the same voice clocking as `sid_render`; reSIDfp
  through `clockSilent`): neither a PAL frame nor 100 cycles is a whole number of samples at any
  supported rate, so an audio render cannot place a read on an exact cycle. A write at cycle `c`
  happens after `c` cycles have run and before a read at that cycle; `Mismatch::index` k was read
  at cycle `(k + 1) * interval`.

### The C core through FFI (sidou-sys)

- `sidou-sys/build.rs` compiles the C core, the bench workload and the portable app logic
  (`app/`) with `cc` and generates their FFI with bindgen. `wrap_static_fns` makes header-only
  `static inline` functions callable: bindgen writes an extern wrapper for each into a C file
  compiled with the rest. The headers' private `static const` tables (`HEADER_PRIVATE_TABLES`:
  `SID_ENV_RATE_POS|SID_ENV_THRESHOLDS|SID_PD|SID_NOISE_WB`) are blocklisted: they have no
  symbol to link to.
- The host build uses `-ffp-contract=off`, as the firmware does: float results must be identical
  on host and pi32v2 so their outputs can be compared.
- The host build defines `SIDOU_ALL_COMBINED_PROFILES` and `SIDOU_ALL_COMBINED_PROFILES_8580`,
  as the firmware does (platform/fm1/CMakeLists.txt): the host tests check every
  combined-waveform profile of both models. A profile not compiled in plays AVERAGE.
- Host-only defines: `SIDOU_FONT_CHECK` aborts on a glyph code above `FONT_LAST`, which the font
  does not hold in flash (that is how the tests prove nothing draws one); `SIDOU_MIDI_MAP_DOC`
  builds in the CC/NRPN map's text for the generated reference; `SIDOU_REG_RING_RACE_HOOK` is the
  register ring's test hook (the tests play the audio interrupt inside the producer's choice of a
  free DAC table). The device leaves them out.
- A second bindgen pass for `--target=i686-unknown-none` gives the structs' field offsets and
  sizes as the pi32v2 lays them out (ILP32: 4-byte pointers and ints, no 64-bit fields in them),
  from bindgen's layout assertions (`sidou_sys::ilp32`). The emulator tests read the firmware's
  chips, MIDI state, the LIVE view's tap and the song transport from its RAM with
  them; the host's own layout differs wherever a struct holds a pointer.
- The 6502 is built twice more for the tests only, with every operand access through the hooks
  (`CPU6502_HOOK_ALL`) so that Tom Harte's tests check each access's cycle stamp:
  `cpu6502_run_hook_all` as the device builds it (`CPU6502_SMALL`, the I/O accesses out of line)
  and `cpu6502_run_hook_inline` with them inline.
- The chip is built once more for the mute's reference (`SID_TEST_ZERO_VOICE`), each of its
  external symbols renamed with a `_zero_voice` suffix (`ZERO_VOICE_SYMBOLS`): the voices
  `sid_test_set_zero_voices` names (bit v) output 0, on the calling thread. It shares the other
  files' DACs and filter curves.
- The C workload keeps global state and is neither reentrant nor thread-safe, while the tests run
  in parallel: every caller goes through `Workload::lock`, and `Workload` is not `Sync` (its
  `PhantomData<Cell<()>>`) so a `&Workload` cannot reach a second thread.

### Helpers and signal metrics

- `assert_float_eq` is GoogleTest's EXPECT_FLOAT_EQ: within 4 ULPs (`MAX_ULPS`), comparing the
  floats' biased representations; NaN fails. `assert_near!` is EXPECT_NEAR: |a - b| <= tolerance,
  NaN fails.
- `xorshift_noise` is deterministic full-range test noise (xorshift32), independent of the C
  code. `tone_amp` is the amplitude in LSB of the component at a frequency, by projection onto sin
  and cos; `thd` is harmonics 2 to 10 against the fundamental, as an amplitude ratio.
- `estimate_f0` takes the fundamental as the peak of a Hann-windowed DFT magnitude (a quarter-bin
  coarse scan, then a golden-section search around the best bin): unlike autocorrelation it is
  not biased by how sharp (aliased or band-limited) the waveform is.
- `rms_envelope_db` is the mean-removed RMS per window, not normalised; for a periodic tone the
  window must be a whole number of periods, or the RMS ripples with each window's start phase.
- `max_envelope_diff_db` / `rms_envelope_diff_db` compare only windows where the reference is
  above `floor_db` and return NaN if any compared window is NaN, so a comparison against it fails;
  the RMS one is 0 when no window is compared. `normalized_to_max` takes the first of equal maxima
  and never lets a NaN replace it (as std::max_element). The metrics panic on degenerate input.
- `settle_filter_coefficients` gives the filter's coefficients as the next render takes them: a
  write to $15-$17 only marks the filter, and a render recomputes it before its first sample. It
  renders no sample, so the voices and the output stage are as they were.
- `FIRMWARE_BLOCK` (128 samples) is the block the firmware renders the colour chain and the effect
  slots in; `Fx::run` and `Slots::run` use it.
- `rough_pitch_hz` counts rising zero crossings per second: a rough pitch.

### Benchmark and golden workload

- `sidou-bench` runs the shared workload for {1, 2} chips x {6581, 8580}. Its throughput counts
  samples times chips, so criterion reports the rate per chip; `workload_begin` (`sid_init`, which
  fills the cutoff table) is setup and is not timed.
- The golden renders are FNV-1a 64 hashes in tests/golden/hashes.txt; `SIDOU_GOLDEN_UPDATE=1`
  rewrites the file.
- `workload_never_clips_and_has_no_dc_offset`: the 6581's volume write at frame 0 is a real DC
  step, and the 16 Hz blocker needs about 50 ms to absorb it, so the mean is taken after
  `DC_BLOCKER_SETTLE_SAMPLES` (2,205). `MAX_DC_OF_RMS` (0.07) is relative to the signal, so the
  output level does not move the bound; the 6581's DC is about 5.6 % of its RMS, from the voice DC
  that follows the envelopes.

### Sanitizer builds

- `host/build-support/sanitize.rs` is included by sidou-sys's and residfp-sys's build scripts so
  both read `SIDOU_SANITIZE` the same way. `undefined` traps on undefined behaviour with no
  runtime library, so it works on macOS and on stable Rust: clang and newer GCC spell it
  `-fsanitize-trap=undefined`, GCC 12 only `-fsanitize-undefined-trap-on-error`, so the first the
  compiler accepts is used. `address` needs the Rust side built with `-Zsanitizer=address`
  (nightly), which provides the ASan runtime.

### The emulator harness (emu-gate's common)

- `Machine::boot` boots as the device does from its second power-on: the flash of a first boot
  on a blank chip (`settled_flash`, made once per image and test process) with its settings
  stored. `SETTLE_MS` (7,000) covers the settings' debounce (5 s from the load at the screen's
  start) and the held programs' wait for quiet. `boot_blank` is the first power-on after an
  install.
- The settled flash is made with `run_ms_jit`, fm1-core's JIT through fm1-soc's own loop,
  several times faster than the stepped `run_ms`. The JIT runs the same guest instructions as
  the interpreter, so the flash it leaves is the stepped run's byte for byte (`boot.rs` checks
  it). It runs in slices of 4,096 instructions because `skip_idle` jumps the clock: the run
  stops near its end and not many instructions later. It keeps none of the machine's counts or
  watches and has no USB host.
- Every machine checks its stacks when it is dropped: both are painted before the first
  instruction, and each stack's deepest use stays within half of it (the user stack is sized
  at twice its deepest use). With `SIDOU_STACK_LOG` set to a file, each machine appends its
  test's name and both depths, the measurement the sizes come from.
- `Machine::midi_paced` keeps the TRS backlog at 900 bytes, under a third of fm1-emu's
  3,125-byte queue (about 0.3 s): fm1-emu drops what is behind a second's backlog, so a stream
  poured in at once plays half of it and leaves the jack idle for the rest. Topped up every
  millisecond (a byte takes 320 us), the jack never runs dry and never overflows.
- `masked_stalls` stand in for a flash operation the firmware waits on with interrupts masked
  (fm1-emu's flash is instant): the CPU stands still while the clock, the peripherals and the
  scheduled TRS bytes run on. `long_pass` holds the main loop at one PC while the interrupts run
  as usual, as a main-loop pass that long would.
- The panel helpers (`common::panel`) hold a button 30 ms down and 30 ms up, past the key
  scan's debounce both ways. A chord holds the modifier 10 ms before the key it changes, as a
  player holds it: the key scan reads a column every 100 us and takes a key after two scan
  frames, so a modifier and its key pressed in the same emulated ms can arrive in either
  order, and the key alone means something else (EDIT + PLAY is a continue, PLAY alone a play
  from the top). fm1-emu turns an encoder a detent every 8 ms; a turn is waited out at 10 ms a
  detent and 20 ms more.
- The USB host (`common::usb_host`) is fm1-emu's own model of the FM-1's USB0 controller (a
  Mentor MUSB core behind JieLi's register window) and a full-speed host, independent of
  Felucca's driver. The test, not the SoC's clock, runs its 1 ms frames, so it decides when a
  computer is there. fm1-emu hands IN data on only as whole MIDI messages, which lose the
  packets' bounds, so the harness reads the IN packets through the controller's DMA. fm1-emu's
  host cannot send a control request of the test's own, SET_CUR on a running stream (a new
  rate takes a new enumeration, `replug`), tell the device's address, or send more than one
  bulk OUT transaction a frame (docs/upstream-reports.md, row 11).
- The host renders (`common::host_render`) are the firmware's audio path rebuilt from the same
  C on the host, block by block as `audio_fill` runs it: the instrument (live and its preparer,
  so a profile step's reset lands at the device's tick), chip B made with the keys' setup and
  rendered only while in use or until its envelopes reach 0, faded in or out over the block it
  changes in, the tail gate, the effect slots, the thump and MASTER. The tests compare them
  with the emulated device sample for sample; any change to the device's order of work must
  be mirrored here.

### Budgets (emu-gate's common::budgets)

- Raising a budget is the owner's decision.
- `AUDIO_TARGET`, 2,700 instructions a sample, is everything the audio interrupt may do. Two
  compile-time assertions keep a song (two chips at their worst, the effects at their cap, the
  ISR, the tap, the player, a digi drum, USB audio recording) and a .sid tune (two chips, the
  effects, the ISR, the tap and the tune's own interrupt work) within it.
- `SID_WORST_PER_CHIP`, 550: the SID's costliest scenario per chip on average (549.37 two
  chips, 545.30 one, with the 6581 render's clamps as the FPU's `fmax` and `fmin`). It stays as
  the SID's own guard; the effect gates use the worst block instead.
- `SID_WORST_BLOCK_ONE_CHIP` 711 and `SID_WORST_BLOCK_TWO_CHIPS` 1,426: the costliest
  128-sample block. The audio interrupt has a hard per-block deadline, so the effect gates
  pair the slots with this, not with an average. Both are the first block of a combined-noise
  scenario from power-on while the noise register shifts towards its lock-up (decision record
  0004, "Worst blocks"), on the 6581: measured 710.48 and 1,425.66 (the chip character's
  709.94 and 1,424.80; the 8580's 691.16 and 1,409.87).
- `ISR_OVERHEAD`, 100: the audio interrupt's own work around the chips and slots (0004's
  estimate). `TWO_CHIPS_PLUS_EFFECTS`, 2,300: the cap for two chips and the effects.
- `TAP_PER_SAMPLE`, 4.5: LIVE's scope tap, on by default since LIVE is the view at power-on,
  so the effect gates count it with the chips. Measured 4.44 (one render a block feeds the
  points).
- `USB_AUDIO_PER_SAMPLE`, 2.0: what recording over USB adds inside the audio interrupt, only
  TIMER5's work nesting in a render now and then (measured 0.87 at 44.1 kHz, 1.11 at 48). The
  rest runs in TIMER5 outside renders: 41.83 a sample at 44.1 kHz, 335.31 at 48 where it
  resamples.
- `PLAYER_WORST_BLOCK`, 60: the song player's worst block, its call and
  `SONG_EDITS_PER_BLOCK` of the costliest edit command.
- `DIGI_PER_SAMPLE`, 9.5: the digi drums' trigger and mix while one plays without a break
  (measured 9.47 with the codes two a byte). With no digi playing it tests one word a block
  and no example song has a DIGI chunk, so it is added to the player's worst block, not in it.
- `CPU6502_INSTR_PER_CYCLE`, 9.33: SIDOU's 6502 (`CPU6502_SMALL` at `-Os`) in pi32v2
  instructions per 6502 cycle on a GoatTracker workload, the worst of three example songs'
  10 s runs (8.878, wavecmdtest) plus 5 %.
- `SHADOW_FRAME_MEAN` 49,250 and `SHADOW_SLICE_WORST` 42,690: the voice shadow in the main
  loop, measured plus 10 %: its mean a PAL frame (44,828, funktest, 0.93 % of the core at 50
  frames a second) and its dearest slice catch-up (38,809: the 8580, every voice on noise and
  triangle at `$FFFF`, the first slice from power-on). The second is most of
  `PSID_SLICE_WORST`, 40,000, the main-loop pass's 6502 slice with the shadows and the write
  ring, which sizes the slice.
- `PSID_ISR_WORST`, 120: a .sid tune's worst block in the audio interrupt over the chips' own
  render (the stamped writes, the split renders, the mutes and fades). It never runs together
  with the song player's block.
- `SLOTS_SWITCH_WORST`, 964: the effect slots' worst switching block, measured.
- `FREE_RAM_MIN`: 10,000 bytes of free RAM (`M2_FREE_RAM`, every area's RAM budget counted once)
  less 512 bytes for a .sid tune's own state (it overlays the song's) and 512 for LAB.
  `REGION_FREE_MIN`, 5,120: each region keeps the 4 KiB floor plus 1 KiB.
- `POLL_INSTRUCTIONS`, 120,000: the latency gate's poll allowance, 0.5 ms at the 240 MHz
  clock (the TRS UART is polled at 2 kHz). The main loop drains MIDI between `ui_poll` calls,
  so a longer `ui_poll` would eat into it: every view's worst `ui_poll` stays within it.

### Benchmark gates (sid_budget, fx_budget, slots_budget, scene_budget, cpu6502_budget, psid_budget)

- The benchmark images (`bench/fm1`) run bare in fm1-emu and count instructions between `bench_mark`
  calls; the counts are a lower bound on the chip's cycles. Each gate also renders the same workload
  with the host build and requires the target's samples to match it (the SID gate within 1 LSB), so
  a budget is never met by a broken render.
- `fx_budget`: the post-chip effects with everything on cost at most 500 instructions a sample,
  steady and in the worst case (targets alternating every block so the smoothing never
  settles, the crusher capturing nearly every sample); with two chips at the SID's worst block
  and the tap they stay within `TWO_CHIPS_PLUS_EFFECTS`. The scenario must change more than
  half of the samples, or the comparison would be vacuous.
- The host builds of the benchmark workloads (emu-gate's `src/lib.rs`) share the C workload's
  global state, which is not thread-safe while the tests run in parallel: each render holds
  sidou-sys's workload lock for the whole run.
- `sid_budget`: at most 900 instructions a
  sample per chip, holds for every scenario on both models on average and block by block
  (audio is produced a block at a time; blocks as `workload_render_samples` cuts them, at most
  128 samples and never across an 882-sample frame). Each scenario's host output must peak
  above 1,000, except the near-silent idle scenario, which is there for its cost.
  `SIDOU_GATE_PROFILE=1` counts the render instructions per function and per block (slower).
  pi32v2 mostly issues one instruction a cycle, but XIP loads and divides take longer.
- `slots_budget`: decision record 0004's budgets, Distortion 150, Modulation 200, FX 450 and
  the slot frame 100 instructions a sample, 900 for every slot's heaviest together, with the
  controls moving all the time. While a preset change switches slots (one at a time) a
  32-sample block may cost up to 1,000 (the switching slot's per-sample path and a new
  algorithm's one-off setup), for at most 80 blocks above 900 (two preset changes, about
  30 ms each). The worst switching block plus two chips at their worst block, the tap, the ISR
  and USB audio recording stays within `AUDIO_TARGET`; what is left is the 6502's headroom.
- `scene_budget`: the pixel scene's tile compositor (`app/scene_px.h`) in a frame like RED
  MOON RITE's (13 slots), with its log checked against the host build's (the same runs and
  every tile's hash the same: the device composites the host's pixels). The bounds are about
  10 % over the measurements: a tile 1,959 on average and 4,826 at worst (bounds 2,150 and
  5,300), a cell sent alone 5,646 at worst (6,200), a scan 2,829 a candidate (3,100). A run is
  at most `SCENE_PX_RUN_CELLS` worst cells plus `grid_next_run`, and two runs, 10,000 for the
  rest of a `ui_poll` (its bookkeeping and the window it starts; the view's own gate measures
  the whole `ui_poll`) and a song's analysis slice fit `POLL_INSTRUCTIONS`: a compile-time
  assertion keeps `SCENE_PX_RUN_CELLS` and the cell's cost from growing past it. A scan slice
  (`SCENE_PX_SCAN_SLICE` tiles at the worst with their hash, and the walk over the candidate
  bits) fits it the same way.
- The scene's SPI: each cell is 128 bytes and each window 11 bytes of commands (CASET and
  RASET, 4 bytes each, and RAMWR) at SPI1's 12 MHz (60 MHz / 5); the worst frame SCENE can send,
  every cell a window of its own, stays within about 20 ms of SPI per 40 ms frame
  (docs/art/README.md).
- `cpu6502_budget`: SIDOU's 6502 (the device build of `core/cpu6502`, `CPU6502_SMALL` at
  `-Os`) stepped as pi32v2 code in a bench image. Dormann's functional test reaching its
  success trap is the decoder check: fm1-emu stops on an encoding it cannot decode (decision
  record 0008, Risks), so a finished run means the compiler's dispatch decodes at the pinned
  emulator. The workload is the three costliest of GoatTracker's 14 example songs per 6502
  cycle (the ignored `every_example_song` survey: 8.12 to 8.88), packed by gt2-ref with its
  default options and played for 10 s of 6502 time (501 PAL frames of 19,656 cycles), their
  SID writes equal to the host 6502's. Each opcode is also measured alone, the call's own cost
  taken off; an access through the I/O hooks must cost more than the inline memory access.
- The voice shadow's catch-up is measured in slices of 1,500 cycles, the first estimate of the
  look-ahead's slice; `PSID_SLICE_CYCLES` (1,000) was set from it. The look-ahead's passes are
  measured on the shadow's dearest voices (noise with triangle from power-on, until the noise
  register locks up) on one chip and two with an access every 4 cycles, and on a GoatTracker
  tune. Instructions are not device cycles (docs/hardware.md, "Open checks").
- `psid_budget`: a .sid tune's interrupt path (`psid_ctl_block`: the ring's pops, the split
  renders' steps and their calls' setup, `sid_advance`, `sid_write`, the fades) is measured
  in the 6502 bench (mode 6), each instruction of the block's call told by its function, apart
  from the chips' own work, which the SID's gates bound (the render loops and the voices'
  clocking; the settles a write runs first, the render's per-call setup and OSC3's latch at a
  write are the .sid path's). Its worst block stays within `PSID_ISR_WORST` over the oracle's
  corpus (GoatTracker's examples and SIDOU's songs, 1SID and 2SID) and over synthetic worst
  tunes: an access every 4 cycles for whole frames (about 700 writes a block) to a voice, the
  cutoff (each render part then recomputes the filter) and the volume, and one write on every
  sample (one every 24 cycles, a sample being 22.3: a block at its render limit, 80 entries
  and 23 renders). The bench runs at most 40 main-loop passes before a block; the device makes
  about 30. `SIDOU_PSID_RUNS` picks the runs whose name contains it.
- With a tune playing and LIVE showing (the busiest view, its tap on), each `psid_ctl_poll`
  stays within `PSID_SLICE_WORST` and every main-loop pass within `POLL_INSTRUCTIONS`.
- A tune takes no state of its own outside the song's: audio.c's union fits the song
  transport's and the 6502's 64 KiB is the song's region. The .sid player's code in SRAM
  (psid_ctl's interrupt half, `sid_advance`, audio.c's player paths and its swap hook) stays
  within 1,736 bytes: M3's 1,536 and 200 for 1.8's live tweaks, the owner's decision
  (2026-11-05).

### The decode gate (decode_gate.rs)

- A compiler idiom fm1-emu lacks stops the emulator only when a test happens to run its path
  (the and-not read-modify-write with r8-r15 once stopped the keys test at the first key
  release). The gate walks the ELF's code sections (`.entry`, `.ram_text`, `.text`) function by
  function, asks fm1-core's decoder (`fm1_core::decode_info`, the one `fm1-emu --check-decode`
  uses) for each instruction's length and class, and steps each instruction once on a scratch
  machine whose registers point at free RAM: a class that decodes but has no semantics fails
  too; a fault from the scratch state does not. A dual-issue head is stepped with its tail.
- The jump tables the compiler leaves in `.text`, between its `.GJTIS`/`.GJTIL` and `.GJTIE`
  marker symbols (the names recur per object file, so a start pairs with the next end above
  it), are skipped; so is what follows the last function (`.rodata`, which the linker script
  puts after the code), and so are the named constants `app.ld` puts among `.ram_text`'s functions,
  by their symbols' type and size. The boundaries are fm1-core's own, not the vendor objdump's, which
  shows the 6-byte compare-and-branch as unknown and disassembles the jump tables as code. A
  walk that does not land exactly on its function's end or a jump table's start means a length
  disagrees with the compiler's.

### CI (check.yml)

- **Parity with the local check is the rule** (decision 0012): the same stages, the same tests per
  binary, the same skips. So `SIDOU_FM1_BUILD` is set only in the emulator jobs, as
  `tools/merge-check` sets it only for its emulator stages: the host tests and UBSan run with
  `build/fm1` present (the packager's built-loader tests read it by default) and the variable
  unset, so ergo's firmware tests (its recipes, lists, menu and capture tests: about 20 minutes on
  a runner) skip there as they do locally. The recipes are still checked, by ergo-gate. Each test
  job fails on any other `skipping` line, so a missing build or input cannot pass as green.
- **One build, many runners.** The build job builds both firmwares, the package, the `ergo`
  binary and the emulator gate's 41 test binaries once (`cargo nextest archive -p emu-gate`, about
  2 minutes warm) and hands them on in one tar (mtimes kept: `emu-gate`'s package test compares
  them). The shards extract the archive into `host/target`, the path the binaries were built at,
  so the paths compiled into them (`CARGO_BIN_EXE_*`, `OUT_DIR`) hold. The host tests and UBSan
  build their own (`--exclude emu-gate`) from the start, beside the build job, which shortens it.
  A release bump archives the whole workspace instead, for its release-only tests.
- **Twenty runners, four cores each.** GitHub runs twenty jobs of a public repository at once;
  the rest queue, and a queued shard adds its whole wait to the run. After the build (about 2
  minutes) the emulator gate is about 65 runner-minutes and the ergonomics gate about 35, while
  the host tests and UBSan still hold two runners, so there are eighteen jobs after the build
  (eleven emulator shards, seven ergonomics shards) of about 6 minutes each: about 10 minutes in
  all. Twelve and eight shards queued four of them and took 13. Runners differ in speed by up to
  1.7x for the same tests (2026-11-15), which no partition removes.
- **Emulator shards** (`tools/emu-shards`): nextest runs four tests at once on a runner, so a
  shard's time is its longest test or about a third of its total, whichever is more. The thirty
  longest tests are dealt into five groups by their CI times, longest first into the lightest, a
  test that spreads over every core counted for each core; the rest go into six slices
  (`--partition slice:K/N`: every Nth test of the whole list; `count:` deals each binary out from
  shard 1 and gave 64 tests to the first and 28 to the last). Two tests that each spread over
  every core do not share a group: the TRACKER and RED MOON RITE budgets in one took 245 and
  367 s, apart 121 and 123 s.
- **The long budget tests run their independent runs side by side** (`common::par_map`, ergo's,
  now shared): the TRACKER budget's four runs, the STEP budget's two, RED MOON RITE's measured
  minute beside its three busiest-call runs, as the player's budget already did. The assertions
  are the same; the TRACKER budget went from 526 s to 121 s on a runner.
- **ergo-gate shards** (`tools/ergo-gate --only PART --shard K/N`): every finding comes from one
  section, and the consistency check's from one control across the views (drift and kind per
  view and control, inert per control, the K1 families from K1 alone), so splitting the sections,
  the consistency controls and the recipes keeps each shard's verdict the whole run's for its
  part. The fixed-since-baseline list, which does not gate, is printed only by a whole run.
- **Caches**: `Swatinem/rust-cache` (dependencies only; the workspace crates build every run)
  under one key each for the emulator build, the host tests, UBSan, clippy and the demo, and
  sidou-pack's downloaded inputs by `inputs.toml`'s hash. A cache is saved only by a job that
  passes.
- **Linux finds what the Mac cannot.** The first CI runs failed twice where the Mac passed. The
  zero-voice copy of `sid.c` in the test binaries renamed its functions but not the six `*_far`
  pointers the voice shadow calls through; Mach-O's linker kept one definition, rust-lld refuses
  the duplicates (`sidou-sys/build.rs` now renames them too). And GCC at `-O0` emits a header's
  unused `noinline, unused` static functions, which need `sid.c`'s tables, so the two tests that
  compile a C snippet with `cc` failed to link; `sidou_tests::c_program::run` builds them at
  `-O2`, as the host builds all C.

## Tools and the site

### tools/ scripts

- `tools/fm1-docker` runs a command in the pinned build image (`ghcr.io/dsablic/sidou-build`,
  `tools/docker/Dockerfile`), by the digest in `tools/docker/image.digest` when there is one,
  else `:latest`; when it cannot be pulled, or with `SIDOU_BUILD_LOCAL=1`, it builds the
  Dockerfile locally. The repository is mounted at the same path inside, so CMake caches and
  paths stay valid outside. Inside the image (CI, `SIDOU_BUILD_IMAGE` set) it runs the command
  directly.
- The build image carries everything CI needs (the JieLi toolchain, a pinned Rust, GCC 13, clang
  and libclang, Node and Playwright's Chromium with its system libraries), so no job installs
  anything with apt: an apt step hung `pages.yml` and `ci.yml`'s tag runs. It marks the
  checkout a safe directory, because CI checks the repository out as another user.
- `tools/gcc-check` compiles every C file the host tests build (sidou-sys's `SOURCES`, in `build.rs`
  order, plus the 6502's and the chip's test-only variants, the gt2-ref shim, the PSID oracle and
  sidou-pack's harnesses) with GCC 13 and the cc crate's release flags, warnings as errors: macOS's
  clang hides errors GCC reports, and Linux CI compiles with GCC. Of gt2-ref only SIDOU's shim is
  compiled; GoatTracker's own files are compiled with their warnings silenced (gt2-ref's
  `build.rs`). `uac_harness.c` builds at `-O2`, as its `build.rs` builds it: `usb.c`'s unused SIE
  functions hold pi32v2 instructions.
- `tools/wasm-core`, `tools/wasm-link`, `tools/wasm-patch` and `tools/wasm-art` build the site's four WebAssembly modules with no
  imports and no libc (`platform/fm1/libc_min.c`, as on the device), compiled by the image's
  clang and linked by the Rust toolchain's `rust-lld -flavor wasm` (or a `wasm-ld` on PATH;
  `SIDOU_WASM_LD`, `SIDOU_WASM_RUST_LLD=1`). The core has a 64 KiB stack and about 1.1 MiB of
  static data (the song region, the buffers, the effect slots' pool and a preview's copy of the
  song); the Live Link viewer a 16 KiB stack and about 0.4 MiB; the art pack builder a 64 KiB stack and
  about 0.2 MiB.
- `tools/web-demo` builds fm1-emu's web crate at the revision emu-gate's `Cargo.toml` pins, one
  pin for the gate and the demo; its checkout is forced, which also undoes any edit to a tracked
  file in the fetched copy.
- **fm1-emu is pinned at `3e94cf01`** (its master on 2026-11-28; was `c7e47c4f`, 0.5.1), in every
  crate that uses it and so in the demo. The bump moved no number: the budget tests' printed
  figures (boot, the audio interrupt, FX, LAB's inputs and passes, CPU2's jobs and fallbacks,
  .sid, SCENE, the slots, latency) are the same line for line, and a scripted run (boot, a note,
  knobs, a song, the menu) takes the same instructions, in and out of interrupts. Upstream's ISA
  fixes measured on an FM-1 (#188: shifts, flags, pairs, FPU NaNs, testset, rep) change nothing
  SIDOU's code depends on: every sample-exact and screen golden held. The one difference in RAM is
  a dead stack word: felucca-bsp's `fm1_cstart` reads the PC limit windows before it opens them,
  which now read `0x07FFFFFF` as an FM-1 starts them (they read 0 before), and the value is only
  saved later as a callee-saved register. Run under fm1-live's `FM1_STRICT=1` (misaligned accesses
  fault, the LCD timed, each instruction its measured cycles, no JIT), 20 s of notes, knobs, a
  playing song, EDIT and ARP make no misaligned access and starve no audio half (2026-11-28).
- fm1-emu's page is now a catalog (search, a wall of screens, big screen, colours, a 3D view);
  SIDOU's `web/index.html` keeps the player alone and carries the ids `main.js` looks up in a
  hidden block, so the 3D view and the big screen do not show on SIDOU's site (`panel3d.js` and
  `fm1.glb` ship with upstream's build, unused). Upstream's page asks the Firmware Hub's catalog
  for newcomers on every visit; SIDOU's offers SIDOU alone, so `web/patch-main.sh` makes that list
  empty and the page calls no third party. `web/check.mjs` fails on any request from the player to
  another origin (it caught the Hub's catalog before the patch).
- fm1-emu's page reads a package through a stream reader (no larger than a package can be), and
  Chromium reports such a fetch read to its end as `net::ERR_ABORTED` about half the time (measured:
  every read had all 610,090 bytes). `web/check.mjs` lets that one failure through for
  `sidou.fwsc` alone; the boot, the screen and the sound it checks next prove the package whole.
- `tools/preflash` reads local files only: it never opens, enumerates or talks to a USB or MIDI
  device, never imports the installer and never runs the steps it prints (`docs/flash-day.md`
  is the checklist around it). The loader a package must carry is named by its SHA-256
  (`sidou_pack::FELUCCA_LOADER_SHA256`) and its handshake identity.
- `tools/sysex-roundtrip` sends only manufacturer `7D 'SD'` frames, and its disposable file uses
  store type 0x7F, one nothing on the device reads (1 is a song, 2 a .sid, whose header the
  device checks, 3 SysEx's instrument staging; `app/store.h`).
- `tools/readme-check` enforces the Firmware Hub's rules for `fmhub.json`
  (thefirmwarehub.com/fmhub.md): only its eight fields, any other makes the hub drop the whole
  file; "what" is plain English, at most 300 characters, no HTML, code or links; "kinds" one of
  six; `play`, `editor` and `cheat` https links; `image` a square PNG of 240 to 1024 pixels, at
  most 300 KB, in the repository (the boot title, `docs/media/sidou-card-240.png`); and a minor
  or major release changes the card. `author` is left out: the hub then shows the name it
  recorded when SIDOU joined.
- It also holds the whats-new video to the release: the recipe's title and the videos page name
  CHANGELOG's newest minor (`SIDOU 1.6`), so a release cannot ship the last one's video, as
  1.6.0 first did.
- `tools/fm1-unbrick-mac`: `scsiio/__init__.py` raises ImportError on macOS before anything
  else, so the script registers the package without running it, so that its `common.py`
  imports as on Linux, and supplies the `SCSIDev` that `jltech/uboot.py` imports. Detaching
  macOS's mass-storage driver needs root.

### How-to videos' loudness

- `tools/make-videos` brings each video's audio to -16 LUFS with a limiter at -6 dBFS, a straight
  gain to the target and a limiter at -3 dBFS (FFmpeg's two-pass loudnorm left step-a-beat at
  -17.5 LUFS: its linear mode gives up on punchy takes and its dynamic mode misses), then
  encodes it to AAC as the MP4 will and reads the decoded sample peak: the encode overshoots the
  WAV's peaks, by up to 2.4 dB on the hard-panned pulse waves of chip-spread. Over -1.5 dB, the
  WAV is turned down by the excess plus 0.1 dB and checked again, so such a video ends a little
  under -16 LUFS rather than near full scale.
- **The true peak.** 2.0's step-a-beat came out of that chain with a decoded sample peak under
  -1.5 dB but a true peak of -0.7 dBTP (an overshoot between samples, from the resampling to
  48 kHz after the last limiter, that the sample peak cannot see), and failed the render's gate;
  turning it down instead left it at -17.4 LUFS. So a WAV whose AAC encode has a true peak over
  -1 dBTP is made again with the last limiter run at 192 kHz, which sees those peaks
  (step-a-beat: -16.5 LUFS, -1.9 dBTP), and the turn-down above also answers a true peak over
  -1 dBTP. A video under both limits keeps the chain it had.
- A render fails when the MP4's own loudness is off -16 LUFS by more than 1 LU or its true peak
  is over -1 dBTP; the teaser, title, steps and end crossfade over 300 ms instead of cutting.

### How-to videos' pacing and motion

- **Pacing lives in the capture**, not in the renderer: ergo's full capture shows a step's
  caption 400 ms before its first action and keeps the firmware running until the caption's
  reading time (180 words a minute plus 0.7 s) and 1 s after the last action have passed. A
  card step's own wait is short: the reading time sets how long it shows. A power-on journey's
  first step has no lead-in, so a key held from power-on still is.
  The extra time is real emulation, so a song keeps playing and the screen keeps moving; a
  frozen frame under live sound would look broken. The pacing applies only to `--capture full`,
  never to the recipe checks.
- **Only fully drawn LCD frames:** the firmware spreads a screen change over several 40 ms UI
  frames (a menu's lines within `MENU_FRAME_CELLS`, SCENE's drawing in `views_idle`), and the
  SPI sends the marked cells over the first milliseconds of each frame. The capture steps the
  emulator a millisecond at a time and keeps the LCD as it was the last time nothing was left
  to send: no marked grid row, no prepared run, no budgeted menu line pending, no SCENE idle
  work, and the LCD bus quiet for that millisecond. Each 40 ms tick records that picture;
  `frames.json` counts the ticks it held back (100 of 2167 in whats-new, mostly SCENE and the
  BLUETOOTH menus) and the longest hold (450 ms, SCENE's art). The menu wipe is the firmware's
  own transition and stays.
- **60 fps, LCD at its own 25:** the camera, the pointer, the label and the fades are computed
  at 60 fps; the LCD shows the latest captured frame.
- **A calm camera:** the framing changes only at a step's start, only when the step's region
  really differs (overlap under 60%, or another zoom), over 900 ms with a quintic ease, and a
  move waits a second after the last one ended. Zoom snaps to pixel-exact steps (4/3, 5/3, 2 of
  the 3x LCD) so the LCD is crisp at rest. No recipe's region is narrow enough to zoom today:
  the region box is what moves, gliding between regions.
- **One caption, one label, one pointer:** the step's caption sits in a fixed lower third under
  the panel, the old one fading out 200 ms before the new fades in; the pointer glides 600 ms to
  each control the step uses (not to every key a melody plays); the label glides between
  controls and fades when it moves between the panel and the screen, never crossing the LCD.
  The per-step raster wipes and sparkles are gone; the beat glow is at 0.4.

### Generators and their checks

- The generated C files (`app/font.c` and `font.h`, `credits.c`, `demo_song.c`,
  `logo_bitmap.c`, `scene_rmr_motion.c`, `live_cutoff.c`, `live_freq.c`; and one binary,
  `assets/art/red-moon-rite.sidart`)
  carry only their SPDX header and one "Generated by ...; do not edit" line naming the generator.
  Their up-to-date tests compare the whole file, and each generator's update variable rewrites it
  (`check_or_write(update)` both generates and lists stale files). Generated lines stay within
  100 columns.
- The generators write the generated files' own SPDX headers from string literals, fenced by
  `REUSE-IgnoreStart`/`End` so reuse does not read them as the generator's licence.
- `app/demo_song.c` and `assets/songs/sidou-loop.sng` (SIDOU LOOP, which boot copies into the
  song region) are generated from `sidou_tests::song_embed` (`SIDOU_SONG_UPDATE=1`). The song is
  a canonical GTS5 file (decision record 0007): GoatTracker's own load and save give it back byte
  for byte, so it opens in GoatTracker unchanged.
- `app/logo_bitmap.c` comes from `assets/logo/` (`SIDOU_LOGO_UPDATE=1` rewrites it); `app/live_cutoff.c` and `app/live_freq.c` from
  `SIDOU_CUTOFF_TABLE_UPDATE=1` and `SIDOU_FREQ_TABLE_UPDATE=1`.

### sidou-sysex

- `sidou-sysex` builds SIDOU SysEx packets on the host and opens no MIDI or USB device: a SysEx
  tool sends the `.syx` it writes (`docs/manual/sid-tunes.md`).
- `Packet` validates single packets, not transfer sequencing, file contents or CRCs.
  `Packet::decode` expects exactly one frame and discards MIDI real-time bytes (F8-FF) anywhere,
  even outside the delimiters. Upload sessions need 16-byte-aligned DATA offsets and nonfinal DATA
  lengths divisible by 16; one DATA alone cannot know the final offset, so its validation accepts
  any nonempty length.
- NAK reasons 10 and 11 are the device's own toasts and never sent; a `.sid`'s refusals are 12-15.
- `sidou-sysex sid` checks a tune with the device's own header parser (`core/psid/psid_file.c`
  through sidou-sys), so whatever the device would refuse is refused on the host with the same
  reason, the device's toast first, then why.
- The store name comes from the title (the file's name when it is empty or HVSC's `<?>`),
  uppercase in SIDOU's characters ($20-$5F, else `?`), at most 16; a clash with the run's names
  or the store's own (`MIDI INSTRUMENT`, `MIDI SONG`) takes `-2`, `-3`, ... in its last
  characters. `--pack` writes the tunes' uploads end to end into one `pack.syx` (the starter
  pack), a refused tune named on stderr and left out; emu-gate's `psid_store` loads the pack into
  an emulated store.

### MIDIbox SID import

`sidou-patch`'s `mbsid` reads MIDIbox SID V2 patch dumps into the shared patch model, and
`sidou-sysex import` tells the two formats apart by the first message's header (`F0 00 00 7E 4B`
is MIDIbox SID, anything else goes to the SidStation reader). The MIDIbox sources are "personal
non-commercial use only", so they were read as a specification and no code was copied.

Sources, each checked against the others:

| Source | What it settles |
|---|---|
| [midibox/mios8](https://github.com/midibox/mios8) `apps/synthesizers/midibox_sid_v2/doc/mbsidv2_sysex_implementation.txt`, commit `98251ece` | The dump (`02`), the 512-byte layout, the Lead engine's fields |
| the same tree's `src/app_defines.h` (`SID_Ix_*`) | Every offset, the same as the text, plus `OSC_DTM` at `0x0DE` |
| the same tree's `src/sid_se.inc` (`SIDSE_Pitch_*`, `SIDSE_Filter`), `src/sid_se_l.inc` (`SIDSE_L_MOD`, `SIDSE_L_WT_*`) | Pitch and detune arithmetic, the 12-bit cutoff, a path at depth `0x80` doing nothing, a wavetable step's relative zero |
| [midibox/mios32](https://github.com/midibox/mios32) `apps/synthesizers/midibox_sid_v3/core/MbSidStructs.h` (`sid_patch_t`), `MbSidSysEx.cpp`, `doc/mbsidv3_sysex_implementation.txt`, commit `44d8e6af` | The same layout as a C struct; the checksum and the low nibble first |
| the same tree's `tools/v2_to_c.pl` and `core/sid_bank_preset_a.inc` | A second reader of the dump; the vintage bank decoded by hand matches the `.inc` byte for byte |
| `mios8` `apps/synthesizers/midibox_sid_v2/presets/*.syx` (4 banks of 128) | Real data: every checksum matches, 1036 bytes a message |

The dump: `F0 00 00 7E 4B <device> 02 <type> <bank> <patch>`, 1024 bytes holding the patch's
512 bytes low nibble first, a checksum that brings the nibbles' sum to zero modulo 128, `F7`.
Types `00` to `0F` are patches (`08` the edit buffer), `70` ensembles; other commands and types are
skipped. Bytes `0x00` to `0x4F` are common to every engine; `0x10` bits 1:0 pick the engine.

The Lead engine is two SIDs of three voices. SIDOU plays the left one:

| MIDIbox SID (Lead) | Model |
|---|---|
| Name `0x00`, 16 characters | The name; a blank one is named after its slot (`B045`) |
| `0x50` bit 0 | `legato`; every Lead patch layers its voices on one key (`VoiceMode::Single`) |
| Voice `0x61` bits 3:0, 5, 6 (tri, saw, pulse, noise; sync; ring) | `control` in SID layout |
| Voice `0x61` bit 4, filter `0x54` bit 7 (OSC3 off), no waveform | The oscillator is not active |
| Voice `0x62`, `0x63` | ADSR (sustain in the high nibble, as the SID takes it) |
| Voice `0x64`, `0x65` 12-bit pulse | `pulse_width_start`, to the nearest 32 |
| Transpose `0x68` (`0x40` is zero), finetune `0x69`, pitch range `0x6A`, detune `0x51` | `transpose` and `detune`, folded: whole semitones in `transpose`, the rest in 64ths |
| Pitch range `0x6A` | `bend_range` (semitones a full bend) |
| Filter `0x54` bits 2:0, 6:4; `0x55`/`0x56` 12-bit cutoff; `0x57` | Routing, mode, cutoff (12 bits to the model's 7), resonance (its top nibble) |

Pitch follows V2's engine: an offset of `pitchrange * (2 * (finetune - 0x80) + d) / 256`
semitones, with d the detune `0x51`'s share for the voice (OSC1 `+d/4`, OSC2 `+d`, OSC3 `-d`),
and no offset at all at pitch range 0. The V3 port scales finetune by a quarter of that; V2 is the
engine these patches were made on, so V2 wins.

Lost, and reported in the import's loss lines (`Unmapped` in the model, `Loss::Unmapped` in
`lab.rs`): a modulation path with a non-zero operator, depth other than `0x80` and a target; a
wavetable sequencer with an assignment and a step in its range other than `0x40`; an arpeggio or a
portamento on a sounding voice; filter key tracking on a used filter; a right SID unlike the
left. ENV1/ENV2 and the six LFOs act only through modulation paths, so the paths stand for them.
Left out silently: volume, oscillator phase, `OSC_DTM`'s super-saw modes, the trigger matrix,
knobs, external parameters, the SwinSID fields, the envelope delay, WTO and SusKey, the filter's
interpolation bit and the hardware flags (the SID model is chosen with `--8580`). Bassline, Drum
and Multi patches are refused with their slot, name and engine; a damaged checksum is refused
the same way, and the rest of the bank still imports.

A filter envelope is a modulation path from ENV1 or ENV2 to the cutoff on the MIDIbox, so it is a
loss today; mapping that one shape of path to the model's filter envelope is the obvious next
gain.

### sidou-pack

- `sidou-pack` is a port of Felucca's GPL-3.0-only packer. The files it fetches on first use
  (`inputs.toml`, never committed, pinned by SHA-256, cached in `build/ac79/`) are JieLi's AC79
  SDK (Apache-2.0) at tag AC79NN_SDK_V1.2.1_2023-12-13, as Felucca's `tools/build.py` pins them:
  the SPL (`uboot.boot`) goes into every package's head, `cfg_tool.bin` and the default EQ table
  into its app area. Every package ships with LICENSES/Apache-2.0.txt.

### Licences of the host crates

- `gt2-ref` links GoatTracker 2.77's GPL-2.0-or-later code (`third_party/goattracker2`) with
  SIDOU's GPL-3.0-or-later shim; `psid-ref` links `m6502.h` (zlib) and a derived copy of FM-1
  SID's `psid.c` (BSD-2-Clause) with SIDOU's GPL-3.0-or-later code. Neither is ever built into
  the firmware.
- `sidou-tablegen` takes its fit's transcendental functions from a pure-Rust libm, the same on
  every platform: the platform's own libm may differ in the last digit.

### Web platform files

- `platform/web/core_api.c` is the C side of the site's wasm core (`tools/wasm-core` builds it,
  `web/core.js` is its JavaScript side): the device's own .sng reader and writer, GTI5 export and
  song player, behind calls that pass bytes through buffers in the module's memory. One song at a
  time, in a region the size of the device's (`SONG_REGION_BYTES`, a `uint32_t` array), read with
  the device's multispeed cap, so a file is refused here as the FM-1 refuses it, with the same
  message. Every call is synchronous and allocation-free; the region and the buffers are static.
  `EXPORT` is `__attribute__((export_name(#name)))` when `__wasm__` is defined. `IN_MAX` (4 ×
  `SONG_REGION_BYTES`): the store holds at most 64 KiB, but a picked GoatTracker file may be larger
  and is then refused by the reader with the device's message. `OUT_MAX` (1024 bytes over
  `GT2_SAVED_MAX`): the trailer-inclusive save cap and room for the plain part. `SC_RATE` (44,118)
  is the device's sample rate (24 MHz / 544), and `PCM_MAX` (`PCM_BLOCKS` 345 × `SONG_BLOCK`) a
  second of blocks.
- `platform/web/libm_min.c` is minimal libm for WASM: fmaxf and fminf only. Handles NaN: if
  either arg is NaN, returns other arg. If both NaN, returns second.
- `platform/web/link_api.c` is the Live Link viewer's screen (`tools/wasm-link` builds it,
  `web/link.js` is its JavaScript side): the device's cells as its frames leave them
  (`docs/reference/live-link.md`), drawn by the device's own `app/grid.c` and `app/font.c`, so the
  picture is the LCD's pixel for pixel. A CELLS or PIXELS record sets a cell's code and colour.
  Each row is drawn with `grid_render_run` as the LCD's runs are, each cell's overlay put on the
  grid for that row only (a row has at most 30, so the grid's slots never run out however far the
  mirror is behind). A pixel cell keeps its 64 background pixels; a row that has any is drawn a
  second time (`run_px[1]`, the plain pass in `run_px[0]`) with a painter region over the whole
  screen whose painter hands back those pixels, and the pixel cells are taken from that pass:
  `grid_render_run` draws a region cell's glyph and overlay over the painter's pixels, which is
  the spec's rule for a pixel cell. The palette given to `grid_render_run` is the colour indexes
  themselves (`INDEX`), so a pass yields colours, and `lv_render` maps them to RGBA for a canvas
  (`rgba`) and to RGB565 for the tests (`fb565`), redrawing only the rows in `dirty_rows`. GLYPHS
  overwrite the font `grid.c` draws from and COLOURS the palette; a code past HELLO's last font
  code (or past this font's) draws nothing, and `BLANK` (0x20, a space) is drawn in its
  background colour alone. Every call is synchronous and allocation-free.
- `platform/web/art_api.c` is the art pack builder's side of the firmware (`tools/wasm-art`,
  `web/art-core.js`): a pack buffer of `STORE_FILE_MAX` checked with `art_pack_bytes`, a frame's
  row or a sky's gradient row as the device decodes it, and RED MOON RITE stepped and composited a
  frame at a time into a 240 × 240 screen of colour codes, read tile by tile with `scene_px_tile`.
- `platform/web/link_font.c` copies the built-in font to a modifiable font_glyphs array.
  `font_glyphs`: `FONT_LAST` + 1 glyphs, 8 bytes each, aligned(4). `link_font_init` copies from
  `font_glyphs_built` to runtime `font_glyphs`.
- `platform/web/include/string.h` is a WASM string.h stub: declares memset, memcpy, memcmp,
  strcmp, strcpy.

### Demo page

- `web/index.html` wraps fm1-emu's web frontend (MIT): `main.js`, `persistence.js`, `worklet.js`,
  `jit.js`, `fwsc.js` and `fm1_web.wasm` are upstream's, copied at the pinned revision by
  `tools/web-demo`. `main.js` finds its elements by id and observes `<header>` and `.bar`: a
  redesign keeps every id it uses.
- `.panel-box`'s max-width keeps the whole synth in view on a laptop (upstream's rule; `--above`
  and `--aspect` come from `main.js`); the box is the canvas's size, so Start can sit on the LCD.
  `#start`'s `--lcd-centre-x/-y` are the LCD's centre: 480 × 480 at (370, 42) on fm1-emu's
  1280 × 820 panel.
- The site's palette is the C64's (`docs/art/README.md`): blue, light blue, cyan, light green,
  yellow, light red; every page uses the same variables.
- `web/patch-main.sh` changes fm1-emu's `main.js`; each edit must apply exactly once or the build
  stops, so a new upstream revision gets a look. The default clock is 240 MHz, not 100: emu-gate
  measures the audio budget at 240 MHz, and fewer instructions a second can starve the audio in
  emulated time. Start is enabled only once its handler is attached (`main.js` awaits the catalog
  and the wasm first, and an earlier click did nothing).
- `web/serve.py` sends `Cache-Control: no-store` so a rebuild shows on reload. fm1-emu's page
  needs no COOP/COEP headers: it uses no SharedArrayBuffer. Port 0 picks a free port; the first
  line printed names it (`check.sh` reads it).

### Smoke test

- `web/check.sh` runs the Node tests first (no browser, no MIDI), then Playwright, pinned at
  `playwright=1.63.0` and installed with its headless Chromium into `build/web-check` on first
  use; on CI with `--with-deps` unless the build image already has the libraries
  (`SIDOU_BUILD_IMAGE`).
- `web/check.mjs` waits for 3 s of emulated time: the short boot's title card is 0 to 1.2 s,
  then the status screen wipes in; `PAST_TITLE_CARD_START_MS` (500) captures the card to prove
  the screen changes after it. fm1-emu sends the LCD picture only when it changed, so the watcher
  keeps the last.
- Boot flash sectors reach the audio thread packed as `BOOT_SECTOR_BYTES` (4 + 4096) each;
  persistence is fm1-emu's `persistence.js` (IndexedDB per package). SIDOU stores its settings 5 s
  after the first boot; Save now keeps that flash and the next visit boots with it.
- `LCD_ON_CANVAS`: fm1-live's panel draws the LCD at 2x from (370, 42). `KEY_DEBOUNCE_MS` (150)
  holds a key past the key scan's debounce; `NOTE_RELEASE_MS` (800) is A4's release;
  `RING_OUT_MS` (1500) lets the song's releases ring out before "stopped" is measured.
- The fake Web MIDI has two port pairs: "Other Synth" must stay silent and "SIDOU FM-1" is a
  simulated device following `docs/reference/sysex.md`. `fakeLinkMidi` answers with SIDOU's own Live
  Link frames (`link-fixtures.json`) and ends the session `AUTO_STOP_MS` (3 s) after the last
  heartbeat, as the device does; it is a function declaration: hoisted (the test uses it above its
  definition) and passed to the page.

### Wasm core

- `web/core.js` is the JavaScript side of `sidou-core.wasm` (`tools/wasm-core`): the FM-1's own
  .sng reader and writer, GTI5 export and player. A file is refused as the FM-1 refuses it, with
  its screen's message (SNG: BAD PATTERNS, SNG: TOO BIG (70K OF 64K), ...).
- Edits are the FM-1's own primitives (`gt2_song.h`), so a refusal is the FM-1's: an EditError
  whose code is a gt2_err, with nothing changed; `EDIT_ERR` puts the FM-1's own word first where
  its screen has one. pushRow/pullRow are TRACKER's INS and DEL. savedBytes is the song as the
  FM-1 saves it, trailer included, against the 65,536-byte cap.
- `write({ trailer: false })` is plain GoatTracker; its `warning` says when reading it back gives
  another channel count, since only the trailer told them apart.
- Audio is made in `BLOCK_FRAMES` (128), the FM-1's audio interrupt block; renderOut and
  renderBlocks go through the effect slots as interleaved stereo; renderSong, renderPattern and
  renderInstrument are mono chip A before the slots, at the device's 44,118 Hz. `JAM_RELEASE`
  (0xff) as a jam note lets the voice go.

### Song editor

- `web/editor.js` and `web/song-edit.js`: nothing is sent to MIDI before Connect and only to the
  selected pair; nothing sounds before a press of Play or a key. A song handed over by the
  Library's Edit travels in sessionStorage (this tab only). The computer keyboard follows
  GoatTracker's piano layout.
- SongSession's undo and redo keep whole snapshots of the song's 64 KiB region, `limit` of them;
  apply() puts the song back on a refusal (fn may have made some of several edits). The words for
  cells, orderlist entries and table rows are ported from `app/tracker_view.c` and
  `app/song_pages.c`, and `editor.test.mjs` checks them against the C.

### Preview

- `web/preview.js` and `web/preview-worklet.js`: the preview runs the wasm core in an
  AudioWorklet, a 128-sample block at a time, through the effect slots, resampled linearly from
  44,118 Hz (`Resampler`: equal rates pass every frame unchanged). The worklet is sent the
  module's bytes, not a compiled WebAssembly.Module, which does not reach an AudioWorklet in every
  browser.
- Without AudioWorklet (an old browser, a page not on https or localhost) it renders a stretch on
  the page's thread: 30 s of the song, 8 s of a pattern, a key held half a second and rung for a
  second. After a stop the tails ring `TAIL_SECONDS` (2, in `preview-worklet.js`). Play reads the
  song afresh. A preview's effect slot is proven heard by the output's two sides differing (the
  chorus spreads it).

### Prompt to patch (1.8)

- The owner's decision (2026-11-06): no service, no sign-in, no SysEx target. A model is given
  instructions and answers with text; the site checks the text with the FM-1's rules. Any model
  works, local ones too, and nothing is stored anywhere.
- **One converter, in C** (`platform/web/patch_json.c`): `sidou-patch/1` JSON to the 109 bytes and
  back, with its own small JSON reader. C because the rules it must apply are C (`lab_sound_valid`,
  `lab_audible`, `lab_song_encode` and `lab_song_keep`), and the site and the host tests already
  share the C (`sidou-sys`): one field table drives reading, writing, the error words and the
  generated docs, so the JavaScript holds no rule. It sits in `platform/web`, outside the firmware's
  build: the firmware images are byte for byte as before. Rust (`sidou-patch`'s `json.rs`) is a
  thin wrapper for the tests, the docs and `sidou-sysex patch`.
- **Its own wasm** (`tools/wasm-patch`, about 83 KB; its budget 88 KiB, the owner's call
  2026-11-06, raised from 64 KiB for STEP patterns, which need the song reader, and on 2026-11-14
  from 80 KiB for `sidou-song/1`, which took it to 83,119 bytes; `web/patch.test.mjs`): in the core it took 185,311 bytes against the
  core's 176 KiB budget (the rules' C alone is 10.6 KB: the audibility estimate 4.9 KB, the song
  encoder and its keep 4.8 KB). The patch module loads only when a patch is checked, so the core's
  pages load as before; it hands the song's bytes to the core for the preview.
- **Musical units, exact both ways.** A field is in the unit LAB's card shows where that is already
  musical (the envelope's 0..15, cents, semitones, 0..127 effect knobs) and converted where the
  byte is a register: the cutoff in Hz on the 8580's curve (monotonic, 3.4 Hz a step or more, so
  whole Hz name every register; the 6581's flat bottom would not), the pulse width and PWM depth
  in percent, the PWM and LFO rates and the sync ratio as decimals. Writing gives the shortest
  decimal, up to three places, that reads back as the same byte, so every sound comes back
  exactly (a test runs every register of each converted field).
- **Defaults are LAB's.** A field left out is SAW LEAD as the FM-1 loads it at power-on (a test
  holds `patch_json_defaults` to `live_sound_get` after `live_init`). Parts follow the sound: a
  layer copies the top-level oscillator, a table step its layer's wave, an effect its type's own
  settings (`live_fx_defaults`), an LFO is a triangle. Reading marks every bit a patch names and
  fills only the rest; writing builds the same fill as its reference and leaves out what equals
  it, so a short patch and a full one are the same sound.
- **Silent is heard, not estimated** (2026-11-07, after the owner's first live test). The import
  first used `lab_audible`, the rolls' estimate; it ignores the filter envelope, so it refused a
  classic acid bass (cutoff 500 Hz, resonance 14, sustain 0, the filter envelope at 50) and the
  instructions taught models bland numbers to pass it. Now `patch_level.c` plays the song: the song
  player on each chip, C2, C3 and C4 held 0.3 s each (the first as long as the attack, so an 8 s
  attack is heard) and let go, in 128-sample blocks with each block's mean taken out (the 6581's
  DC moves with the envelope), and a chip hears the sound when the eighth loudest block's RMS is
  512 or more (a click of a few blocks does not count). The sixteen, the three trial patches and
  SQUELCH 2 measure 931 (NOISE HAT on the 8580) and up; wave none, a closed envelope, a high-pass
  at 14 kHz, a pulse of width 0 and a routed filter with no mode measure 299 and below; a saw and
  a triangle together on a 6581, 416, a warning. Neither chip hearing it refuses the patch, one
  chip warns. It runs in the core (`sc_level`, about 1.8 KB) and on the host, one C file for the
  site, `sidou-sysex` and the tests; the patch module dropped `lab_audible` (4.9 KB).
  The firmware keeps `lab_audible` for its rolls and variations: those need an answer in
  microseconds on the device, not a second of rendering, and are not changed. The two can differ:
  a sound the rolls would call silent can be imported, and is heard.
- **The filter on a one-oscillator sound takes all three voices or none.** LAB plays each new key
  on the next free voice, so `"voices": [1]` filtered some notes and not others (the owner heard
  "randomly a flat sound"). The reader refuses it; a layered sound routes its layers apart. Five
  of the sixteen (PWM STRINGS, 303 BASS, WOBBLE BASS, S&H BLIPS, SWEEP PAD) had voice 1 alone and
  now take all three, the rest of each sound as it was.
- **An existing sound as a patch:** the core reads a song's kept LAB sound (`sc_kept`, LAB's own
  `lab_song_kept`, about 1.9 KB of the core) and the patch module writes it (`sp_write`): reading the
  song in the patch module too would have cost it 11.7 KB more. Only a kept sound is exact, so an
  instrument without one has no Patch button. USER sounds stay on the FM-1: SysEx refuses their
  file's name, and LAB's REC into the song is the way to one.
- **Banks** (`sidou-bank/1`): each element is read by the patch reader over its span of the text
  (so syntax errors keep their line and column), its errors prefixed `patches[n]`; the song places
  the sounds as `sidou-patch`'s Rust `sound_song` does (tables end to end, then each kept), and a
  test holds the sixteen's bank to `assets/sounds/sidou-sounds.sng` byte for byte. Nothing in the
  converter is `static`: the host tests run on several threads (a static scratch array of
  instruments made the songs differ one run in three).
- **STEP patterns** (`sidou-step/1`) start from the NEW song's template (`song_io_template`, read
  by the FM-1's own reader), resize the lane's pattern and write its cells with `gt2_set_row` and
  its locks with `song_lock_put`, so the song is what the FM-1 makes; `step_view.rs` drives STEP's
  keys on a NEW song and holds the converter's pattern and locks to theirs. The reader is why
  the patch module's budget went to 80 KiB (the owner, 2026-11-06).
- **Songs as text** (`sidou-song/1`, 2026-11-14) start from the NEW song's template as STEP patterns
  do. Each section's voice becomes a pattern written with `gt2_set_row`, accent and slide as
  STEP's locks, and a pattern identical to one already written (compared as a whole lane, locks
  included) is stored once, so a repeated or shared part costs no pattern of the 208. A voice
  left out or `null` rests: a key off on the section's first row and holds after, so what played
  before is cut at the section's start. An instrument a song names as a built-in (`pulse`, `bass`)
  takes precedence over the built-in, since a name a model chose on purpose should win; `kit`
  is always the drum kit, and a drum token takes `!` (an accent, as STEP's drum step
  does) but no `~`, since a slide glides a pitch and a kit drum is a fixed sound. Tempo: `bpm` is taken to the nearest speed pair `(a, b)`
  with `b` at most `a + 1`, speeds 3 to 32, by `song_tempo_bpm10` (PAL, four rows a beat, funktempo's
  two speeds averaged), so tempos come in half-speed steps (107.4, 115.7, 125.3, 136.7, 150.4 ...
  250.6). Multispeed would be finer but runs the instruments' tables faster, so it is not used.
  A pair other than the NEW song's 6 and 6 is a speedtable row (left `a`, right `b`) and the first
  row of the first section's first voice carries the funktempo command `E` with that row; the
  reported BPM is the one that plays, which a test measures from the played frames (every row, the
  first included: GoatTracker's tempo command on row 0 takes effect after that row, so a song that
  carried only the command played its first row at the default speed 6, short against the song's
  tempo. The song's last instrument slot (63) now carries the start speed, as GoatTracker's own
  player reads it (the AD byte of slot 63, with no wave pointer, is the default speed; the
  packed player and SIDOU's give the same writes, `gt2_match`): the pair's second speed, since row
  0 takes it and funktempo's first speed then follows on row 1, so the rows run second, first,
  second ... and row 0 is one of the pair. An even pair has equal rows from row 0; a pair
  like 7 and 8 starts on the 8. A song whose instruments fill slot 63 is refused, with the
  tables-full words. The test reads each row's length from the first and pins bpm 60 to 12 then
  13 after it). A `swing` is the long speed first and goes on voice 1's
  rows as SWING writes it ([Swing](#swing-121): eighths or sixteenths by the song's grid, the
  same `song_swing.c`), after the patterns are written so the grid is the song's. The limit
  of 250 is speed 3 twice; the docs list the played values, generated from the converter by
  `patch_docs.rs`, so a model chooses one. The wasm's 88 KiB budget is noted above.
- **`sidou-sysex send`** ports the site's SysEx client (`web/sysex.js`: INQ, DIR, stop-and-wait
  PUT, WAIT, BUSY's whole-PUT retries) over a `Port` trait: the tests drive it against a fake FM-1
  in `tests/send.rs`, and the one real port is CoreMIDI on macOS, linked by hand (two frameworks,
  `MIDIPacketListAdd` for the layout) so the build needs no crate and no system library. It is
  never run against a device by tests; it sends store files only, chosen by their content.
- **Errors a model can act on**: `path: what is wrong. Allowed: what is.`, the allowed text the
  same the docs show. Text before the patch's `{` and after it is skipped, so a whole answer pastes.
- **The link** is the compact JSON, percent-encoded, after `#patch=`. Not base64: a model writes a
  percent-encoding character by character, while base64 needs arithmetic models get wrong. The
  longest of the sixteen is under 2 KB; a fragment over 8 KB or with a broken `%` code is refused
  in plain words. A fragment never leaves the browser.
- **The instructions** are generated (`patch_docs.rs`, `SIDOU_PATCH_DOC_UPDATE=1`) from a template,
  the field table and six of the sixteen sounds; a test reads every example back to its sound.
  They follow the prompt-writing guidance the owner chose (2026-11-07): written for the weakest
  model that may read them (two worked examples, since the format is new), a reference tree (the
  core, `llms.txt`, keeps what a model needs to decide and write: the engine, the routing rule
  with its reason, the sound-design notes, the core fields, the answer's shape; every field, LAB's
  controls and more examples are files it opens on demand, and `llms-full.txt` is all of it for
  pasting), the schema as the contract, and a line saying where their knowledge ends. An answer
  ends with two to four things to turn in LAB, named as LAB names them; a test holds every page
  and card the files name to `lab_view_page_name` and `lab_view_card`.
  `tools/web-demo` copies `docs/prompt-to-patch.md` to the site as `llms.txt` (and its four
  companions as `llms-*.txt`) and the schema as
  `patch.schema.json`, and the browser check compares them with the repository's.

### Library backups

- `web/store.js` never sees the store's private files (MIDI SONG, MIDI INSTRUMENT, SAVE AS's
  staging files): the FM-1 does not list them. typeOfFile reads the content's idents (GTS2-5,
  GTI2-5, PSID/RSID) before the name.
- storeName names a file as `sidou-sysex sid` names tunes. A send leaves an identical file (same
  name, length and CRC) alone and replaces a different one only when asked. rename is GET, PUT
  under the new name, DEL the old: the old file stays until the new one has committed. restore
  stops at the first refusal with what was done in `done`.
- `web/zip.js` writes files uncompressed (`METHOD_STORED`): the store is small and its songs
  compress little. The reader takes stored files and, where the platform has DecompressionStream,
  deflated ones (a backup re-zipped by another tool). No ZIP64, encryption or spanning; entries
  carry UTF-8 names (`FLAG_UTF8_NAMES`).

### SysEx client

- `web/sysex.js` is SIDOU's SysEx protocol version 1, ported from `tools/sysex_roundtrip.py`'s
  packing and framing; `sysex.test.mjs` checks it against the vectors `sidou-sysex` checks
  (`sysex-vectors.txt`) and Python's reference encoder.
- busyWaits: after NAK BUSY a sender waits 1 s, 2 s, 4 s, then 5 s each until about `total` ms
  are spent; a NAK ends the transfer, so the whole PUT is sent again. A BUSY that ends a wait for
  quiet is not retried (the minute is up: someone has to stop the song). DEL retries BUSY as PUT
  does.
- WAIT restarts the ACK timeout; the device sends one every 2 s and gives up after a minute.
  loadNow (PUT target 2) resolves once the song has loaded; its NAK BUSY (unsaved edits, an
  unnamed USB song, busy or saving) is not retried, as ending those is the player's job.
- GET of the current song (target 2) is counted and checksummed in a pass before the first reply;
  the length and CRC announced are checked and a mismatch ends in ABORT.
- `web/fake-fm1.mjs`'s Device checks every frame as the real one does; its options
  (`corruptDataByte`, `nakEveryGet`, `waitForQuiet`, `saveAsFirst`) provoke each refusal.
  LiveLinkDevice ends the session 3 s after the last START or HEARTBEAT; `deaf` loses heartbeats,
  `mute` answers nothing.

### Live Link viewer

- `web/link.js` and `web/link.html`: `MAGIC` is the non-commercial SysEx id 0x7D, then "FM1L".
  The checksum makes the command, the packed bytes and itself sum to 0 modulo 128. A later
  version's HELLO fields after the known ones are ignored. crc32 is `sysex.js`'s (IEEE, as zlib).
- `HEARTBEAT_MS` (2000): the device stops 3 s after the last heartbeat. `PANEL_REPEAT_MS` (200):
  a held button is sent again this often; the device lets go 500 ms after the last PANEL.
  `STEPS_MS` (25): encoder steps wait this long for more (a wheel or a drag sends many).
  `KEYFRAME_GAP_MS` (1000): at most one KEYFRAME asked for a lost frame this often. `SILENT_MS`
  (5000) is silence.
- The font and palette: the viewer's built-in ones if HELLO's CRCs match, else a cached copy that
  does (localStorage by CRC), else fetched; a full or blocked store only means fetching again.
- The page sends STOP when hidden or closed and START again when shown after a hide stopped it.
- `link.html` scales the 240 × 240 screen by a whole number of device pixels; the room is the
  panel's width less `AROUND_SCREEN_PX`. An encoder turns a detent per `DRAG_PX_PER_DETENT` (10)
  px dragged (up is clockwise) and per `WHEEL_DELTA_PER_DETENT` (40) of wheel delta. The note
  keys are an octave from `MIDI_C4` on MIDI channel 1 to the FM-1's output, not part of PANEL.

### Art pack builder

- **The page** (`web/art.html`, `web/art.js`) starts from the shipped pack, decoded in the page
  (`web/sidart.js`), and keeps every frame as whole pixels; it builds the pack again at each change.
  Its checks and preview are the firmware's code (`platform/web/art_api.c`, built by
  `tools/wasm-art`): `art_pack_bytes` for every pack it offers, `scene_image_row` for the tests'
  decoding, `scene_gradient_row` for the skies, `scene_rmr` and the tile compositor for the preview.
- **One PNG a slot, its frames side by side in a row, in stored pixels.** A slot is one size and a
  frame count, so a sheet of exactly `w × frames` by `h` cannot be mistaken; one file a frame would
  be 41 uploads. Stored pixels, not screen pixels: a fighter painted at screen width would lose
  every other column silently, so a sheet at the screen's width is refused with a hint to halve it.
  The right fighter is stored as the left is drawn; the scene mirrors it.
- **The 16 colours: the nearest by squared RGB distance, no dithering.** The art's palette is the
  screen's; dithering would scatter single pixels, which cost a run each in the pack, and pixel art
  is painted in the palette anyway (the templates are). Alpha under 128 is transparent. The page
  shows the PNG and its reduction side by side and counts the pixels moved.
- **The skies are painted whole.** A sky frame in the pack is an overlay on the gradient the FM-1
  computes; the page composes the two for templates and previews, and a sky PNG's pixels that equal
  the gradient (or are transparent) are left to it, as the host builder does with `sky-*.png`.
- **The host builder's choices, exactly.** The encoder is `scene_art.rs`'s: each frame cropped to
  its pixels' box, an unarmed pose coded as a patch over its armed pose when that is cheaper (a
  pose drawn identical becomes a 1 × 1 patch), runs split at 32 pixels, packets with their
  checkpoints, sorted longest first then bytewise, deduplicated, each placed at its first copy in
  the data, else overlapping the data's tail, else after it, starting on the next page when it
  would cross one. So building from `assets/scene/`'s PNGs gives `red-moon-rite.sidart` byte for
  byte (`web/art.test.mjs`), and a pack of SIDOU's art built in the page is the shipped file.
- **Transparency's colour.** The host builder codes it with the first colour no frame uses (cyan
  today); a pack whose frames use all 16 between them gives each frame the first colour it does
  not use, and a frame of all 16 is refused: the format has no colour left to mean transparent.
- **A preview without the emulator.** Putting a pack in the browser demo's store would take the
  TRS upload (no USB on the demo page: a second a frame, about 160 frames) or a store image made in
  the page and a boot that sets aside the visitor's saved flash, then driving the menu into SCENE.
  The firmware's RED MOON RITE compiled alone draws the same 240 × 240 pixels SCENE composites,
  playing the arcade's pattern (`tests/golden/scene/rmr-trace.tsv`, served as
  `art/rmr-pattern.tsv`) at 25 frames a second; what the screen draws over the scene (toasts,
  MIDI learn's frame) is not part of it.
- **No share link.** A pack is 30 to 64 KB, 40 to 87 KB as base64: too long for a link to paste,
  so a pack is shared as its `.sidart`, which the page opens.
- `web/ports.js` is the MIDI port picking every FM-1 page shared (the Library, the editor, the
  showcase songs, Songs to MIDI, and this page).

### Songs to MIDI

- `web/songmidi.js`: walkSong follows GoatTracker 2.77's playroutine (`player.s`, as `gplay.c`
  has it) call by call: tick counters, tempo (speed, funktempo, the F and E commands, channel
  tempo), the sequencer, the pattern fetch gatetimer frames before a row starts, the instruments'
  first-frame waveform and their legato and no-hard-restart flags.
- A note is the row's note plus the orderlist transpose. The wavetable's note column moves it: a
  relative note ($00-$7F, an unsigned byte sum, so it wraps under a transpose) or a fixed one
  ($81-$FF); when that differs from the sounding pitch the file ends the note and starts the next
  in the same call (an arpeggio is a run of tied notes). Vibrato, portamento and other effects do
  not move it; a note is `pending` until the wavetable's first step names its pitch.
- A note is a stretch with the SID's gate bit high as the player sets it (the gate flag and the
  waveform byte), so a drum whose wavetable drops the gate is as short as it sounds.
- Time is counted in player calls: call 0 only sets the voices up, so the first tick 0 is call 1.
  A call is 1/50 s on PAL, 1/60 on NTSC, divided by the multispeed (0 is 25 Hz). `MAX_FRAMES`
  (60 × 60 × 50 × 4) is a hang guard: an hour of 50 Hz calls at 4x.
- The default tempo: the last instrument slot's (63) AD, if >= 2 and with no wave pointer, is
  GoatTracker's default speed (`greloc.c`). The packed player starts the funktempo pair at 8 and
  5 calls (`mt_funktempotbl`); E00 leaves the pair as it is (the editor's player; the packed one
  reads a byte before the speedtable).
- Reading: GTS3 and GTS4 kept legato and no-hard-restart in the first-frame waveform. Stereo is
  GoatTracker Stereo's determinechannels, both readings tried as SIDOU does: the one ending at a
  trailer that records its channel count wins, then at any trailer, then at the file's end; a tie
  goes to the guess. Only OPTS, MIDI and the channel count are read from the trailer, so its CRCs
  are not checked: a damaged one can only give a wrong tempo.
- toMidi writes format 1: a conductor track and one track a voice. A MIDI tick is
  1/`TICKS_PER_CALL` (20) of a call, fewer if the beat would need more than `MAX_PPQ` (32767), so
  every note lands on a whole tick at one constant tempo. Speed and funktempo changes are markers,
  not tempo events, which would move every later tick. Events at one tick are offs before ons.
- `songmidi.test.mjs` compares the walk with GoatTracker 2.77's packed player (fixtures from
  gt2-ref's `midi_walk.rs`): gate runs up to each voice's loop point; pitch from the call after a
  note starts (the register still holds the previous note at its first call), skipping calls where
  commands 1-4 put the register between table notes. Glides ending on a table note the walk does
  not follow are allowed at most one call in `WRONG_PITCH_AT_MOST_ONE_IN` (2000).
- With the GoatTracker examples checked out (`SONGS_WITH_GT2_EXAMPLES`, 17 songs) the comparison
  must cover more than 17,000 gate runs, 100,000 calls and 20,000 ties to mean something.

### Sounds from a .sid tune (2.0)

- The converter's instruments are LAB sounds too (the owner, 2026-11-18): after Convert the page
  lists each instrument with its voice, the notes that use it, a short description and what LAB
  could not hold, and Listen, Keep, Edit as text, Send to the FM-1 and Copy link work as for any
  patch. It is site-only: `web/sidsound.js` writes `sidou-patch/1` JSON from the song's
  instruments and tables, and the patch module (88 KiB) and the tune module (96 KiB) are not
  touched. No SidStation or MBSID mapping could be reused: those are Rust, from a bank's own
  fields; this reads GoatTracker's tables.
- The patch is JSON, not the 112 bytes, so the patch converter does every unit and every range:
  the envelope's nibbles, the pulse in percent, the note names. The one unit it cannot give is
  the filter's cutoff in Hz (a measured 8580 curve, a table in `sid_filter`); `Patcher.cutoffHz`
  writes a default sound with the register value into the cutoff's two bytes and reads the Hz
  back, so the Hz reads back as that register value. The default's own value is left out of the
  JSON, and is taken from its neighbours (a step is about 7 Hz, and reading snaps to the nearest).
- Wave table: a row is a step of one frame; a row with no wave repeats the previous wave; the gate
  bit is dropped (LAB gates itself). Rows 0 to 95 are semitones from the key, 96 to 127 below it,
  `$80` holds, and a note above it is fixed: `C#0` to `B7`, as GoatTracker's. Steps that repeat at
  the end of a table that stops are one (the last step holds), because LAB's table holds its last
  step as GoatTracker's wave table does. LAB's table has 16 steps; a longer one is cut, its loop
  kept when it points inside the cut, and the sound says so. An instrument whose table is one
  wave and no pitch move has no table, only a wave.
- Pulse: the set row is the pulse width; a sweep is the sweep's runs as one triangle PWM, its
  depth half the longest run's travel (a run is `time` frames at `speed` units of 4096 a frame, as
  `gplay.c` adds them), its rate 50 Hz over the runs' frames (twice the run when there is one),
  its centre half a run past the set width; under half a percent it is not written.
- Filter: mode, resonance and cutoff from the instrument's first set row and cutoff row. LAB
  routes a one-oscillator sound's filter to all three voices or none, so a filter on the tune's
  own voice becomes all three, and the sound says so; the tune's moves of the cutoff are not kept
  (the converter keeps one setting for each instrument too). An instrument with no mode or no
  voice has `"voices": []`.
- Not mapped, because the converter never writes them: table delays and commands, vibrato, and the
  speed table. Each kept sound stays in the browser (`localStorage`, 16 of them, a bank's most),
  and All as a bank opens `sidou-bank/1` in the patch section, so one song carries them to the
  FM-1. A USER sound slot is not written by the page: the FM-1 writes those itself (SAVE in LAB
  after loading the song).

### RSID to song (2.5)

- **A small C64 for the site** (`core/psid/rsid_env.c`, not in the firmware): `cpu6502_run` one
  instruction at a time, the CIAs and the raster moved on to each access's own cycle and after each
  instruction. A minute of a C64 is 0.13 s of native code on a Mac, so the shared 6502 needed no
  interrupt hook.
- **No Commodore ROM.** With the KERNAL switched in, an interrupt goes through `$0314`/`$0318` with the
  registers pushed as the KERNAL pushes them, and `$EA31`, `$EA34`, `$EA7B`, `$EA7E`, `$EA81`, `$EA87`,
  `$FE47` and `$FEBC` are done in C. Any other jump into a ROM stops the tune with its address.
- **CLI, SEI and PLP** take effect for interrupts after the next instruction, as on the chip. An NMI
  comes on CIA 2's edge, so one that is never acknowledged comes once.
- **Not emulated:** the cycles the VIC takes, time of day, serial.
- **Code in the chips' registers:** sample players point the NMI at `$DD0C` (an `RTI` in the serial
  register, whose next fetch reads `$DD0D` and so acknowledges) or at a timer (`$DC04`), whose value
  is the jump. An instruction at `$D000`-`$DFFF` is therefore fetched through the chips, and a timer
  starts two cycles after the write that starts it.
- **A frame starts in the tune's longest quiet stretch** (`frameStart` in `web/sidconv.js`): with the
  frame's start at raster 0, a player on line 300 has its writes split over two frames. `$D418` is not
  counted, since samples write it all the time; with no quiet quarter of a frame the start stays at 0.
- **The raster's line before a tune sets one** is 311 on PAL, as the KERNAL leaves it, and 0 on NTSC,
  which has no line 311: a tune that only enables the interrupt is still called once a frame.
- **Real tunes** (HVSC 86, every tenth RSID, 2026-12-25; run locally, none in the repository): of 338
  that are not BASIC, 242 convert, 94 are samples with next to no notes, one jams and one (ten SIDs)
  is refused by the reader. Nine notes in ten or more match in 211 of the 242 (87 %), against 142 of
  174 (82 %) for a PSID sample.
- **Against libsidplayfp 3.2.0** on the same tunes, ten seconds each, the start of every note by voice:
  179 of the 207 tunes with more than four notes in both agree on nine notes in ten (of the shorter
  list) within 45 ms. Its stand-in KERNAL has no jiffy clock, so tunes that wait on `$A2` stop there
  and play here. Known differences here: an interrupt routine longer than a frame runs fast without
  the VIC's stolen cycles (Duelling Banjos), and a tune that copies the KERNAL to the RAM under it
  finds zeros (Sun 01) and is silent.
- **Proof:** `web/rsid-fixtures.json` (`host/crates/psid-ref/tests/web_rsid.rs`) holds SIDOU LOOP as
  five RSIDs, each driven another way. Each converts to its PSID's song exactly once both start on the
  same frame. A frame's difference in the start alone changes how the converter groups the
  instruments (11 against 8), which it did before RSID.
- `psid_env.c`'s `sid_window` stays a function of its own (`noinline`): inlined, the firmware's bytes
  moved, and this change must not touch the firmware.

### .sid to song (1.21)

- **Judged by sound, not by notes** (2.5): counting matching notes gave Comic Bakery (Taxim) 98 % while
  it sounded like another tune. What the count missed, each now with its own test:
  - *Instruments* are the ones that leave the least wrong sound (distance times frames), not the most
    frequent: a one-second noise crash, played once, had been given a square wave.
  - *A row need not be a whole number of frames*: a player on its own timer (5.54 frames) is laid on that
    grid and played at the nearest half frame, 6/5 as funktempo; every row lasts alike, at under 1 %
    off the speed. The search starts at 4.5 frames: below that any onset is near some row.
  - *NTSC* rows are shortened by 0.836, the FM-1's frame being 1/50 s. The played song's pitch is read
    with the PAL clock when measured; with the tune's own it was half a semitone off.
  - *The hard restart* only where the tune has one (its envelope changes, or TEST is set, before the
    note); otherwise it cut two frames of every note. The gate timer is then the tune's own gap, 4
    frames at most: a timer longer than the player's opening tempo never fetches a row.
  - *The filter* follows the voice that is routed most: a sweep that repeats in each note goes to the
    filter table, any other is followed row by row by the cutoff command (`C`). The pass mode is the last
    one written in a frame that is not zero, since samples write `$D418` without it.
  - *Samples* cannot be carried: a song sets the chip once a frame, and a sample is thousands of volume
    writes a second, or as many to one voice's registers (16 or more a frame; La Mer plays through voice
    3's test bit). Of 242 converted RSIDs, 161 play samples for a quarter of the time or more, so the
    page says so before Convert, with the share of the tune, and refuses none of them. The song starts
    at its first note when the tune waits a second or more (Dragon opens with 9 s of samples alone).
  - *Tuning.* The player's table is A-4 = 440 Hz on a PAL chip; one tune in four is tuned 20 cents or
    more away (30 of 151 RSIDs, 37 of 129 PSIDs; 35 cents is common), and rounding to the nearest note
    played the song that much off. The tuning is the circular mean of the held notes' distance to the
    table; from 8 cents it goes into the song's OPTS as A-4, and every pitch is read against that table.
    A FM-1 before 2.5 plays such a song at 440 Hz and says `A-4 PITCH NOT PLAYED`.
  - *A note that rings on after its gate* (a long release: Myth's bass, held two frames of 96) is read to
    the next note, not to the gate's end: its pulse sweep, and pitch steps that start to repeat late
    (`lateLoop`: up to 40 frames in, a loop of up to 32), as octave jumps with a vibrato do.
  - *A pulse sweep* that turns three times or more loops between its two ends, there and back by the same
    amount so it does not drift. GoatTracker's player skips the pulse on a row's first frame, so times are
    scaled as the vibrato's are.
  - *Detune.* A voice a few frequency steps off the note (3 to 255, even over the instrument's notes; 16
    of 416 tunes) gets one wave table row, portamento up or down by that amount, once.
  - *A voice switched off* (no waveform) is wave `$E8` in the wave table, or command 7 later in the note.
    A control byte of `$E0` or more is written the same way: GoatTracker reads it as a command, `$FF` as
    a jump. Not `$E0`: the packer stores it as `$00`, which the player reads as no change.
  - *The wave table's 255 rows*: rows that change nothing at the end are left out and like programs
    shared; if it still overflows, the song is built again with fewer instruments a voice, since an
    instrument with no wave program is silent.
  - *A slow arpeggio* needs one and a half turns in the note, not two after the attack.
    Its steps last as long as a tied note's shortest (3 frames), so a step in the instrument's loop
    is never also written as a tie: the loop's offsets would be added to it a second time.
  - *A drum past its first 8 frames* (`tailOf`): when a noise pitch still falls or the waveforms still
    alternate, the wave program goes on, up to 48 frames, and loops the last turn if it repeats (up to 8
    frames). It used to freeze there, a hiss for the rest of the drum. The tail is not in the cluster key,
    so a drum cut short by the next note shares the full one's program. If the 255 rows run out, the
    tails and the bends go before the instruments do.
  - *A bend under a semitone* (`bendsOf`) is written as portamento rows, one a frame, along the tune's own
    distance from the note: the median over the notes of an octave that start alike, if four frames in
    five are within 40 cents of it. Notes that bend each in their own way go back to semitones. Rounded to notes it was a jump of a whole
    semitone or nothing (Boxer's bass). A row that changes the waveform cannot also slide, so its step is
    added to the next row's.
  - *A vibrato that grows* (Boxer's lead: 2 more a frame) fits none of GoatTracker's, whose depth is
    fixed. It is the same portamento rows, up to 64, and then the last swing over and over, evened out so
    that it does not drift. All notes with one swell share the program, whatever their length.
  Over 40 RSIDs, the spectra of the tune and its song (without samples, 40 s) correlate 0.83 on average,
  0.70 before; RSID songs with under 70 % of the notes went from 31 to 13 of 242, PSID ones from 25 to
  11 of 174.
- **Vibrato is carried over** (2.5; until then a note played at its centre pitch). It is looked for in
  the whole audible note, the release included: a short gate with a long release is common, and the
  wobble is mostly in the release. The instrument takes the median speed, depth and delay of its notes.
  The player holds the vibrato on each row's first frame, so speed and depth are fitted for
  (tempo - 1) / tempo of the frames. The depth is a fixed step, or a share of the note's semitone when
  that fits the notes better. The wave table writes "keep" once the pitch is steady, since a row that
  sets a note restarts the vibrato.

- Musical, not literal (the owner, 2026-11-17, `docs/plans/2026-11-17-groove-design.md`): the
  output is rows, notes and instruments a person edits, not a frame-by-frame register copy. PSID
  only; RSID needs a whole C64 and comes after, if PSID works well.
- **Its own wasm** (`tools/wasm-tune`, `sidou-tune.wasm`): `core/cpu6502`, `core/psid`'s parser
  and environment, and the SID shadows that answer the tune's reads of `$D41B`/`$D41C` as on the
  device. The shadows need only `sid_init_begin`'s voice state, not the filter's tables, which
  keeps the module at 78,619 bytes (Apple's clang); `cpu6502_run` alone is 34 KB of it. Its budget
  is proposed at 96 KiB (the owner decides; `web/tune.test.mjs` checks it); it loads only when a
  tune is dropped, so neither the core's 176 KiB nor the patch module's 88 KiB grows for it.
- The capture follows `psid-ref`'s `sidou::run` call for call (init, then each call due until the
  length), so `web/tune-fixtures.json` (`host/crates/psid-ref/tests/web_tune.rs`) can hold the
  host build's writes as a SHA-256 every 50 calls for three starter tunes (VBI, CIA 2x speed, a
  sub-tune), and the wasm must give the same.
- The core (`sidou-core.wasm`) gains two small exports instead of a third module: `sc_frames_*`,
  the FM-1's player (`gt2_play`) a frame at a time with its writes and row and note events, for
  the closeness check and the ground truth; and `sc_raw_*`, chips A and B fed raw writes at their
  cycles, for the original's preview. About 2 KB of the core's room.
- Frames are 1/50 s (1/60 NTSC) of cycles, whatever the tune's play rate: a 2x tune's two calls
  land in one frame, and the song plays at 1x. A note starts where the gate rises (an off-on in
  one frame counts). Its pitch skips the onset frame (GoatTracker's player sets the frequency a
  frame after the gate, so the onset frame still holds the last note) and then any frame that
  jumps more than two semitones to the next (an attack's octave, a drum's falling pitch); with
  only jumps (an arpeggio) the first frame is the note. A slide moves in steps of one or two, so
  its first frame stays the note.
- The grid: every candidate row length 3-16 and every alternating pair (funktempo) is tried on
  all onsets at its best phase; the coarsest within one percent of the best fit wins if it holds
  nine onsets in ten. One percent, not more: a tune whose first 20 seconds put notes only on even
  rows (sanction) reads as 12 frames, not its 6, with a wider margin. Otherwise the onsets are cut
  into segments, each walked with the candidates until more than one in ten of a window of 12
  misses, and a tempo change is a SET TEMPO on its row (a global F, so every voice follows).
  Rows under three frames are merged: GoatTracker's gate timer (2) must stay under the tempo.
- Instruments: a note's shape is its first 8 frames after the onset (waveform byte, pitch relative
  to the note, or absolute with noise, which is how drums are written), the arpeggio that repeats
  after them (period up to 8, nine in ten frames agreeing) and its pulse start. Shapes with one
  key share an instrument; each voice keeps its 6 most used (`MAX_INSTRUMENTS_A_VOICE`), and the
  rest take the closest by ADSR, waveform and arpeggio. Identical shapes across voices are one
  instrument. Pulse: set the width the note first sounds with, then up to two sweep steps, one for
  each run of the width moving one way (its rate the mean change, its time the number of changes,
  so the player's skipped ticks count as in the original), looping between them. The sweep is not
  in the cluster key: with it, notes split into more shapes than the six a voice keeps and more of
  them took a wrong waveform. Filter: only the voice that is routed to the filter
  at the most onsets gets filter tables (one instrument steering the chip's filter, as
  GoatTracker's manual advises).
- Vibrato is not written. A note whose steady part turns five times or more, evenly (no swing
  more than 1.5 times another) and within 6 % of its frequency, plays at its centre pitch and the
  page says how many did. GoatTracker's vibrato depth is note-dependent (`03 40` is the old `$34`),
  and a depth and speed read off the frequency matched fewer frames than none (sanction's lead:
  67 % against 86 %).
- The first-frame waveform is the original's when it has the test bit, or when four in five of the
  instrument's notes follow a sounding tone without a break: then the onset frame is one at the old
  pitch, where `$09` cut a hole of a frame before every note. A limit on the leap from the old pitch was
  measured over 51 tunes (0, 2, 4, 7, 12 semitones, none): the spectra match best with none. Otherwise it is `$09`, so the frame
  after a drum or a rest is silent.
- A key-off goes on the row its gate-off falls on plus the gate timer, since the player acts on a
  row's note that many ticks early; a gate-off inside the first 8 frames is the wave table's.
- Patterns: 16, 32 or 64 rows, the one with the fewest rows kept plus 4 a orderlist entry. Equal
  patterns, and patterns equal but for a transpose of -15 to +14, are shared (TRANSPOSE then the
  pattern), runs of one pattern are REPEAT.
- Closeness (`closeness`, shown on the page and asserted by the tests): for each voice, the
  original's notes the conversion plays at the same pitch within 2 frames, after a lag found as
  the most common difference within 25 frames. `frameMatch` also counts frames whose waveform,
  gate and pitch agree. The starter pack's GoatTracker tunes: every voice at 97 % or more of its
  notes on time; the tempo is their source songs' on all ten.
- Ground truth: the starter pack's `.sid` files are packed from `.sng` sources in the repository,
  so the source song played by the same player gives each row's length and each note (the
  player's note events). Drum voices are left out of the note check: their pattern note is not
  heard (the wave table's notes are absolute).

### Fixtures from the host

- `host/crates/sidou-tests/tests/web_core.rs` writes `web/core-fixtures.json`: what the host
  build of the same C makes of SIDOU's songs and GoatTracker's examples, so `core.test.mjs` can
  check the wasm build gives the same bytes and samples (`SIDOU_WEB_CORE_FIXTURE_UPDATE=1`).
  `fingerprint` is SHA-256's first 8 bytes, not the CRC: two files with SIDOU's trailer that
  differ only in what it records have the same CRC-32 as a whole.
- The core's transport (`preview`) mirrors `core_api.c`'s: chip A in the song's setup (CHPA as
  the FM-1 accepts it, else OPTS's model), the chip hooks (`ChipHooks`) and the effect slots from
  SLOT, settled by two seconds of silence. The editor fixture runs sc_edit, compacting and
  retrying when fragmented; `comet_with_locks_slots_and_character` adds what the showcase songs
  lack.
- `save_size_refusals` meets both refusals as the editor does: the arena (128-row patterns until
  FULL) and the 64 KiB save (one-row patterns up to 207, 51-206 removed again, each then saved as
  64 empty rows the arena does not hold, then 128-row patterns until SONG FULL).
- `host/crates/sidou-tests/tests/web_link.rs` writes `web/link-fixtures.json`: `app/link.c` over
  a screen with plain and large text, overlays and a painter region, the frames it sends, the
  spec's test vectors and the panel's picture as the CRC-32 of its RGB565 pixels, which
  `Mirror::render` must give from the frames alone (`SIDOU_WEB_LINK_FIXTURE_UPDATE=1`).
  `paint_diagonal_stripes` paints four colours so a pixel out of place shows.
