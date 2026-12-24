<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Vendored code in `platform/fm1/`

## felucca-bsp (`bsp/`)

- **Source:** <https://github.com/hugelton/felucca-bsp>, `chip/` and `boards/fm1/`
- **Commit:** `c29b1693` (main, 2026-12-23). Nine files changed since the pin before it, `fdd709fd`: `chip/usb.c`,
  `usb_host.c`, `usb_host_desc.h`, `fm1_cpu1.h`, `fm1_irq.h`, `fm1_flash.h`, `fm1_flash_access.h`,
  `fm1_flash_api.h` and `boards/fm1/fm1_input.h`. What reaches SIDOU's build is in the
  [design notes](../../docs/design-notes.md); the settings new since then stay at their defaults
  (`FELUCCA_USB_HOST_DEVS` 1, `_MSC` off, `FELUCCA_SX_SEND_HOOK` and `FLS_GAP_HOOK` not defined),
  but for `FELUCCA_USB_HOST_RAW` 0 (`midi.c`): SIDOU takes no raw input. The app is 528 bytes bigger
  (574,804 to 575,332).

  Before it, `fdd709fd` (2026-11-26). Since the pin before that, `18eadadb`, the files SIDOU
  vendors changed so (everything new is a setting SIDOU leaves at its default, off, unless said):
  - `chip/usb.c`: a host that stops reading EP1 IN for `FELUCCA_MIDI_TX_STALL_POLLS` polls (default
    100, 50 ms at SIDOU's 2 kHz poll) counts as deaf, and what waits in `midi_out_q` (notes, clock,
    Live Link frames and SIDOU's own SysEx answers, which SIDOU sends through it) is dropped at each
    poll until the host takes the packet in the FIFO, which is never flushed (`4649f1e`, `7f86288`;
    on by default upstream, kept); a SETUP that arrived with SentStall is answered in the same pass
    (`3c80360`, felucca-bsp#28); EP4's enable moved after its reset; an `INDEX` cache SIDOU's
    configuration does not use; and new options, all off: `FELUCCA_MIDI_RT` (`f4692d7`),
    `usb_mirror_pump` (`f869dfa`), the USB audio options (`82c2ef0`: `FELUCCA_UAC_HOST_CLOCK`, `_24`,
    `_CAPTURE`, `_OUT_FEEDBACK`, `_SPLIT`, `_IAD`, `_MEM`), a serial number (`290da0d`), disk mode's
    pump (`025e152`), CDC-NCM (`42a225d`, `FELUCCA_NCM`). The descriptors are byte for byte as before;
  - `chip/fm1_flash.h`, `fm1_flash_api.h`, `fm1_flash_policy.h`: `FL_APP_END` (default 0x93000, every
    address as before), `RAMFN_LDR` (`13e4c44`: the split erase `fl_erase4k_begin_ram`/`_end_ram`
    and `fl_status_ram` lose `used` outside the loader; SIDOU calls none of them, so 1,616 bytes of
    RAMTEXT leave the image), `FL_ERASE_SLICED` (`ab94f92`, off) and the hooks `FM1_FLASH_ENTER` /
    `FM1_FLASH_LEAVE` (empty by default);
  - `chip/ota.c`: `OTA_AREA`, `OTA_AREA_LEN`, `OTA_REC_NAME` settable, defaults as before, and
    `ota_record` split out (`41eff43`); the record written is the same;
  - `chip/fm1_isr.S`: `isr_spi1`, a wrapper for a weak `fm1_spi1_irq` (`5c1b3a3`), which no vector
    of SIDOU's names;
  - `boards/fm1/fm1_input.h`: the UI's LED levels (`fm1_led_levels_start`, `9c5f333`), unused;
  - `chip/fm1_ble_rf.h`: the Wi-Fi IQ entries behind `FM1_RF_WIFI_IQ` (off); `chip/usb_host.c`,
    `usb_host_desc.h`: host fixes, built only with `FELUCCA_USB_HOST` (on since 2.1, below).

  Not vendored, as before: the new files `chip/fm1_flash_slice.h`, `uac_hc_fir.h`, `usb_ncm.h`,
  `fm1_wifi.h`, `boards/fm1/fm1_sd_hw.h` (each included only behind a setting SIDOU leaves off), and
  felucca-bsp's loader with its bigger app area (`FL_APP_END`, `LDR_SLOT_SWITCH`) and extra regions
  (`ldr_xres`, type-102 entries): the update loader stays Felucca 1.6.1's
  ([the flash room plan](../../docs/plans/2026-11-28-flash-room-design.md)). The image is 1,552 bytes
  smaller (567,620 to 566,068); RAM, POOL and NOINIT did not change.

  Before it, `18eadadb` (2026-11-13). Since the pin before that, `7e09895c` (2026-11-08), five
  commits came in: `e79a1f8` (`fm1_rescue`'s message, a host tool SIDOU does not vendor),
  `d61bfcb` (`fm1_clock.h`'s `fm1_clock_pll1`, not vendored), `e36cb7c` (`fm1_input.h`'s tick rate
  `FM1_INPUT_HZ`, default 10000, with `fm1_timer.h`'s `FM1_T5_PERIOD` derived from it),
  `d18879b` (`usb.c`'s audio packets sized by the crystal) and `18eadad` (felucca-bsp's loader
  resource region, not vendored: the update loader stays Felucca 1.6.1's). The files that
  changed are `chip/usb.c`, `chip/fm1_timer.h` and `boards/fm1/fm1_input.h`. Before that, `7e09895c`
  (our PR #31's `FM1_IRQ_DEFS`, #32's `FELUCCA_UAC_CH`, #33's `FELUCCA_UAC_STALL_POLLS`, `5b0879b`'s
  USB audio packets on the I2S clock, and the Pocket AMP's board headers, which SIDOU does not
  vendor), and before that `f8788009` (1.8.0).
- **Licence:** MPL-2.0, each file with its own header; `bsp/LICENSE` and `bsp/NOTICE` are
  felucca-bsp's. MPL-2.0 has no "Incompatible With Secondary Licenses" notice, so the files combine
  with SIDOU's GPL-3.0 image.
- **Local changes:** none. The files are byte-identical to upstream, laid out as upstream lays
  them out (`bsp/chip/`, `bsp/boards/fm1/`), only the ones SIDOU builds.

| File | What it is |
|---|---|
| `chip/fm1_cc.h` | `FM1_INLINE` |
| `chip/fm1_cpu1_stop.h` | holds the second core (`fm1_cpu1_stop`, Felucca 1.6.1's `fm1_cpu1_halt`) |
| `chip/fm1_cpu1.h`, `fm1_cpu1.S`, `fm1_guard.h` | the second core's worker (start, mailbox, wait, fallback, fault path) and the guards it includes: only the second-core spike's bench image (`bench/fm1` `sid_bench_cpu1`) and the app (`main.c`, which owns the fault handler; `SIDOU_CPU2`, on by default since 2.0, not in the one-core reference built with `-DSIDOU_CPU2=OFF`); both with `FM1_CPU1=1`, `FM1_CPU1_FALLBACK=1`, `FM1_CPU1_TIMEOUT_US=1000u`. The flash driver's unit (`midi.c`) builds the gate without `FM1_CPU1` (design notes, "Second core") |
| `chip/fm1_flash.h`, `fm1_flash_access.h`, `fm1_flash_api.h`, `fm1_flash_policy.h`, `fm1_flash_wait.h` | SPI NOR erase/program from `.ram_text`, its write regions, its access gate (core 0, interrupts off), the busy-safe wait |
| `chip/fm1_gpio.h` | GPIO port registers |
| `chip/fm1_irq.h` | interrupt controller, vector table, fault record (`fm1_crash_ctx`, NOINIT); `FM1_IRQ_DEFS 0` leaves the record and `fm1_fault_c` to another unit |
| `chip/fm1_isr.S`, `chip/fm1_vec.S` | IRQ entry wrappers `isr_timer5`, `isr_alnk0`; the 128 fatal-vector stubs |
| `chip/fm1_sys.h` | P33, the rails, watchdog, reset reason, reboot, UBOOT entry |
| `chip/fm1_time.h`, `chip/fm1_timer.h` | TIMER4 24 MHz time base, TIMER5 10 kHz tick |
| `chip/fm1_uart.h`, `chip/fm1_usb.h` | UART1 MIDI IN, USB0 device controller registers |
| `chip/fm1_xip.h` | XIP window addressing |
| `chip/usb.c`, `chip/usb_host.c`, `chip/usb_host_desc.h` | the USB device (MIDI, audio in) and, since 2.1, the USB MIDI host `usb.c` includes (`FELUCCA_USB_HOST` 1, `FELUCCA_USB_HOST_NAME` 1, set in `midi.c`; "The USB MIDI host", below) |
| `chip/fm1_ble.h`, `fm1_ble_rf.h`, `fm1_rf_cal.h`, `fm1_rf_regs.h`, `ble_rf_tables_v15.h` | the radio: its registers and interrupts, the RF set-up and calibration, the v15 table (only the `SIDOU_BLE` build) |
| `chip/ota.c` | step 1 of the update protocol (the app's) |
| `boards/fm1/fm1_adc.h`, `fm1_audio.h`, `fm1_input.h`, `fm1_lcd_hw.h`, `fm1_led_anim.h` | SARADC, ALNK0 I2S audio (the checked start), the key matrix and LEDs, the LCD's SPI1 wiring (the update loader's screen uses it too), the power-on LED sweep |

Not vendored: `fm1_clock.h`, `fm1_cache_ram.h`, `fm1_flash_ext.h`, the
panel driver `fm1_lcd.h` (SIDOU's `lcd.c` drives the panel), `fm1_jack.h`, and felucca-bsp's
loader: the update loader's core stays Felucca 1.6.1's (below).

### Using the BSP

- The headers define `static` functions and state and are meant to be included by one
  translation unit each. `fm1_irq.h` also defines three non-static symbols, `fm1_crash`,
  `fm1_crash_ctx` and `fm1_fault_c`, in the unit that owns the HAL (`main.c`). A second unit that
  includes it (directly or through `fm1_audio.h`, `fm1_timer.h` or the radio's `fm1_ble.h`) sets
  `FM1_IRQ_DEFS 0` first, which declares them instead (felucca-bsp#31); without it, it fails to
  link. `fm1_irq.h` holds no state of its own, so both units' copies of its helpers drive the
  same registers.
- Built with `bsp/chip` and `bsp/boards/fm1` on the include path (`fm1_hal` in CMake), as
  felucca-bsp says. Who includes what:
  - `main.c`: `fm1_sys.h`, `fm1_irq.h`, `fm1_audio.h`, `fm1_time.h`, `fm1_timer.h`;
  - `ble_radio.c`, with Bluetooth (`SIDOU_BLE`, on by default), compiled alone at `-Os` with
    `FM1_IRQ_DEFS 0`: `fm1_ble.h` (with `fm1_irq.h`), `fm1_ble_rf.h`, `fm1_rf_cal.h` and
    `fm1_rf_regs.h`, through the stack's driver `ble_hw_wl82.c`, which it includes;
    `ble_setting.c` there: `fm1_sys.h` and `fm1_flash_access.h`;
  - `input.c`: `fm1_input.h` (with `fm1_time.h`, `fm1_gpio.h`, `fm1_adc.h` and
    `fm1_led_anim.h`). The scan state `fm1_in` is static there, so the TIMER5 interrupt in
    `main.c` reaches `fm1_input_tick` through `input_tick_isr`. `input_raw_keys`, for `main.c`'s
    power-on UBOOT gesture before memory is set up, repeats `fm1_input_init`'s pin setup and uses
    `fm1__sr_word`, `fm1__rows` and `FM1_KEYMAP` without the scan state;
  - `lcd.c`: `fm1_lcd_hw.h` and `fm1_time.h`;
  - `midi.c`: `fm1_sys.h`, `fm1_time.h` and `fm1_flash.h` (the update protocol's and the store's
    flash access, `FL_RANGE_OK` SIDOU's: the staging area and the store; since `fdd709fd`, whose
    `FL_DATA_LO` follows `FL_APP_END`, a compile-time assertion keeps `FL_DATA_LO`/`FL_DATA_HI` the store's), and `fm1_usb.h` and
    `fm1_uart.h` through `bsp/chip/usb.c` and the adapted `usb/midi_uart.c`, which it includes
    with `bsp/chip/ota.c` and its flash hooks `ota_flash.h` (see below). The TIMER5 interrupt in
    `main.c` calls their polls through `midi_usb_isr` and `midi_uart_isr`; never the USB poll
    nested in the audio interrupt (it waits for the render's end). `fm1_flash.h`'s `RAMFN` code
    lands in `.ram_text` (`app.ld` keeps it), and is called through `FL_FAR` pointers: flash and
    SRAM code are out of each other's branch reach ([docs/hardware.md](../../docs/hardware.md));
  - `flash_spike.c`, only in the flash timing spike's build (`-DSIDOU_FLASH_SPIKE=ON`, never
    released): `fm1_sys.h`, `fm1_time.h` and a second copy of `fm1_flash.h`, whose `FL_RANGE_OK`
    there is the spike's two sectors (`flash_spike_guard.h`). Its `RAMFN` code is static to that
    file, so the copies don't clash.

  None of `input.c`'s, `lcd.c`'s or `midi.c`'s headers includes `fm1_irq.h`; `fm1_time.h` holds
  only `static inline` helpers and no state, so several files may include it.
- The including file defines `static void fm1_fault(const fm1_crash_t *)`.
- `fm1_isr.S` calls the C bodies `fm1_timer5_irq` and `fm1_alnk0_irq`.
- PA2 is the LCD backlight and the key matrix's `/OE`, and the TIMER5 scan writes port A:
  `lcd_init` and `input_init` run before interrupts are enabled, and nothing else writes port A
  from the main loop.
- **The second core** is held first thing at every boot (`fm1_cpu1_stop`), and `fm1_sys.h` holds
  it again on every reboot and update; there is no `FM1_CPU1_USED` any more. The default build
  starts it after the RAM copy (`SIDOU_CPU2`, on since 2.0); the one-core reference
  (`-DSIDOU_CPU2=OFF`) never does, and in both the flash gate is built without
  `FM1_CPU1` and checks core 0 and the interrupts only, which the interrupt-only rule makes safe
  with core 1 running (design notes, "Second core").
- **The audio start checks the clock:** `fm1_audio_init` starts the DMA only when the audio PLL
  is the one M-VAVE's boot leaves running (`FM1_AUDIO_PLL_STOCK0/1`), and returns an error, with
  silence, otherwise. fm1-emu does not model that PLL, so emu-gate's machine writes the stock
  values before the first instruction, as the boot does ([upstream reports](../../docs/upstream-reports.md)).
- **The updater's buffers** (`ota.c`'s `ota_dec` and `ota_stage`'s two, 2,176 bytes) carried
  Felucca 1.6.1's `.pool` section; felucca-bsp's copy leaves them in `.bss`. `app.ld` puts them
  in POOL by name, so the RAM region keeps its room.
- `hal_check.c` (target `fm1_hal_check`) compiles every header and both `.S` files in the fm1
  build.

### Updating

Copy the files above from the new commit, update the commit here and in
[LICENSING.md](../../LICENSING.md), and describe any local change in this file (there is none).
For `usb/midi_uart.c`, diff Felucca's `firmware/src/midi_uart.c` at its new commit against the one
it came from and carry the changes over onto SIDOU's version.

### Adapted from Felucca (not vendored)

`crt0.S` and `app.ld` follow Felucca's `firmware/crt0.S` and
`firmware/app.ld` at the same commit and keep its licence (GPL-3.0-only)
and copyright next to ours. Changes: `app.ld` drops the second core's
`.c1_text`, collects `.init_array`, and adds `ASSERT`s for the image layout
and region overlaps. Since M1a Task 5b it also puts crt0 alone in `.entry`
at the image's start and fills `.ram_text` with the audio path, by
function section, ahead of `.text`; the image is `.entry`, `.ram_text`,
`.text` and `.data` back to back ([docs/hardware.md](../../docs/hardware.md),
"Code in SRAM").

`lcd.c` is adapted the same way from Felucca's `firmware/src/lcd.c`: the
ST7789 init sequence (since 2.0.1 the panel's whole setup as Felucca 1.8.4,
`c614d5a3`, sends it, M-VAVE's values) and the transfer left running until the
next access. Changes: delays from TIMER4 instead of spin loops, display off
50 ms after the reset instead of 150 (design notes, "LCD"), boot work in the
waits, no fill, DISPON left to the UI's first picture, and windows of any size from two buffers (one filled
while the other is sent) instead of Felucca's layers, with counters of the
windows and SPI bytes sent.

## felucca-bsp's USB stack (`bsp/chip/usb.c`) and the TRS MIDI driver (`usb/`)

Since the felucca-bsp move (1.8), the app uses felucca-bsp's `chip/usb.c` byte for byte, with no
hook of SIDOU's: what SIDOU's two marked hooks in Felucca 1.6.1's copy did is upstream now.
Felucca's own 1.6.1 `src/usb.c` stays, unmodified, for the update loader only (below). The rule
is unchanged: **no fork of `usb.c`**; everything SIDOU needs goes in `midi.c`, around the file.

| Upstream setting | felucca-bsp's default | SIDOU's (`usb_config.h`) |
|---|---|---|
| `FELUCCA_USB_MANUFACTURER`, `FELUCCA_USB_PRODUCT`: ASCII strings, the descriptors built on request | "Hügelton Instruments", "Felucca" | "SIDOU contributors", "SIDOU FM-1" (the installers find a port by "FM-1") |
| `FELUCCA_MIDI_IN_RAW(pkt)`: every EP1 OUT event packet, before `midi_in_event`'s filter (our PR #21) | nothing | `usb_raw_in`: the packet into SIDOU's ring |
| `FELUCCA_UAC_MIDI_LAST`: audio control 0, audio streaming 1, MIDI streaming 2, the collection in that order (`9670b5d`; it replaces `FELUCCA_UAC_AS_FIRST`, which SIDOU set until 2.0.0) | 0 | 1, since 2.0.1: macOS 13 to 15 show the USB audio input only with MIDI after the audio streaming interface (Felucca #67, #322) |
| `FELUCCA_UAC_CH`: the audio input's channels, the app's own on 3..N (#32) | 2 | 2 (the default: the stereo master, the code path and descriptors as before) |
| `FELUCCA_UAC_STALL_POLLS`: the `uac_service` calls a queued packet may wait before the host counts as gone (#33) | 40 (20 ms at 2 kHz) | 40: SIDOU calls `uac_service` at 2 kHz too (every fifth 10 kHz tick, from `usb_poll` or `usb_audio_isr`) |
| `FELUCCA_MIDI_TX_STALL_POLLS`: the `ep1_tx` calls a MIDI IN packet may wait in the FIFO before the host counts as not reading, and `midi_out_q` is dropped at each poll until it reads again (`4649f1e`, `7f86288`, with the move to `fdd709fd`) | 100 (50 ms at 2 kHz) | 100: `usb_poll` calls `ep1_tx` at 2 kHz |

### Use

- **Including it:** `midi.c` sets the switches, then includes `bsp/chip/usb.c`,
  SIDOU's `usb_audio.c` (below), SIDOU's `usb/midi_uart.c` and `bsp/chip/ota.c` into
  one translation unit. The switches are:
  - `RING_PUBLISH()`, `FELUCCA_OTA 1` and `FELUCCA_ID`;
  - `FELUCCA_CDC 0` and `FELUCCA_UAC 1`: MIDI streaming on EP1 and the USB audio input on EP4
    (since 2026-10-23, below), with no CDC console; `FELUCCA_UAC_48K` 0 (44.1 kHz only, design
    notes, "USB configuration"); `HALF_FRAMES`, the block, is SIDOU's (128);
  - the three in the table above.

  The switches and the strings are in `usb_config.h`, which the host
  harness includes too (`host/crates/sidou-pack/harness/uac_harness.c`), so the
  descriptors it tests are the device's.

  `usb.c`'s `sysex_byte` is renamed to `ota_sysex_byte` by a macro around the
  include, because `app/sysex.h` has a `sysex_byte` too. `fm1_delay_ms` goes to
  `usb_reset_wait` (below). No other token is touched.
- **MIDI in:** `usb_raw_in` (the TIMER5 interrupt, in `usb_poll`) puts every
  event packet as it is into SIDOU's ring, stamped by its poll. SIDOU's parser
  takes all of it (`app/midi_usb.c`): channel messages, system common (song
  position, song select, tune request), every real-time byte, and SysEx. A
  full ring is a gap for the parser.
- **Back-pressure:** `ep1_take` NAKs the host while `usb.c`'s own MIDI-in ring
  has fewer than `EP1_ROOM` free, and SysEx never enters that ring. So when
  SIDOU's ring has fewer than `EP1_ROOM` free, `midi.c` sets `usb.c`'s read
  index back (SIDOU never reads that ring) until it looks that full, and
  `usb_in_pump` lets it go once SIDOU's ring has the room again. No hook is
  needed for it.

  `usb.c` still fills its own ring through its filter: channel messages and
  F8/FA/FB/FC. Those are copies. `midi.c`'s `usb_in_pump` empties that ring
  at each `midi_drain`, but only while SIDOU's ring has room for another OUT
  packet. That way `usb.c`'s back-pressure (`ep1_take` NAKs while its own ring
  is nearly full) also holds the host off when SIDOU's ring fills.
- **SysEx in:** SIDOU's frames reach its parser in the raw stream. `usb.c` also
  queues each SysEx frame for the update protocol (felucca-bsp#20: as many as fit in its
  648 bytes, each its length and its bytes; `ep1_take` NAKs the host while the frames waiting
  leave no room for the next packet). `update_poll` frees SIDOU's frames from the queue's
  head (`F0 7D 53 44 …` and universal `F0 7E …`), all that wait, so the queue drains and the
  host is never held off for long. **The rule from #20:** in a pass where it took a frame, it
  does not call `ota_service`, which would take the next frame and drop it if it is not the
  updater's; the updater sees a frame only in a pass where no one else took one (fm1-base#15
  does the same). emu-gate `tests/usb.rs`: 32 patch dumps of 154 bytes sent back to back all
  reach SIDOU's parser and the queue, and an updater query sent right behind a SIDOU frame is
  answered.
- **Kept as Felucca has it:** VID/PID 0x1209:0x0001. `sysex_byte` sets `usb.uboot_req` on the stock UBOOT
  soft key `F0 22 24 35 7D F7`; nothing in SIDOU reads it, and SIDOU never
  sends that SysEx.
- **The retry without a host:** `usb_retry` runs `usb_start` once a second
  while no host answers. `usb_start` waits out the controller's 25 ms reset
  inside the call, then its six SIE writes time out at 20000 polls each. In
  fm1-emu that stopped the main loop, and TRS MIDI in with it, for 25 ms, and
  then 2.4 ms (emu-gate `tests/latency.rs`). So `midi_service` calls `midi.c`'s
  `usb_retry_quiet` instead, which takes one step per pass:
  - the reset, `fm1_usb_reset`;
  - 25 ms later, `usb_probe`: the attach and one SIE write, given 2000 polls,
    then the reset again. In fm1-emu that is 8,040 instructions. A silent SIE
    ends the try;
  - if the SIE answered, 25 ms more in reset, then `usb_retry`.

  While the port is a host it is in a fourth step, HOSTING, where it runs the host's
  service instead: its probe would reset the SIE the host is using.

  `midi.c` routes `usb.c`'s one `fm1_delay_ms` through `usb_reset_wait`, with a
  macro around the include. So `usb_start` there resets again (the same three
  register writes) and attaches without the wait. At boot, `usb_start` still
  waits the 25 ms.
- **MIDI out:** `midi_send` and the SysEx replies call `midi_out_event` from
  the main loop. `ep1_tx` fills IN packets of up to 64 bytes, SysEx before
  MIDI, as Felucca does.

### USB audio out (`FELUCCA_UAC`, since 2026-10-23)

`usb.c`'s audio input is on, as in Felucca's own firmware: a class-compliant
UAC1 input, 16-bit stereo at 44.1 kHz, on an isochronous asynchronous IN endpoint (EP4), beside
USB-MIDI in one device (the configuration descriptor grows from 101 to 175 bytes). Since 1.8
`FELUCCA_UAC_48K` is 0 (decision 0011, the owner): no 48 kHz choice, no resampler and no
`uac_fir.h`, 8 KB less flash. Nothing in `usb.c` is SIDOU's: its producer (`uac_render_start`,
then `uac_tap` a block at a time) fills a ring that its consumer (`uac_service`, one packet a USB
frame) empties.

- **Who calls the producer.** Felucca calls it from its audio interrupt
  (`audio.c`: `uac_render_start` before a render, `uac_tap` after each 32-frame
  block). SIDOU's audio interrupt runs from `.ram_text` and reads no flash
  (`app.ld`; emu-gate `tests/ram_audio.rs`), and the producer does not fit
  there: it is a few hundred bytes of code against RAMTEXT's last bytes. Nothing
  of it must run during a flash operation (those mask every interrupt). So the
  audio interrupt does nothing for USB audio, and SIDOU's `usb_audio.c`
  (included after `usb.c`, its interface `usb_audio.h`) runs the producer from
  the TIMER5 interrupt, from flash:
  - at the first tick after a render (`main.c`, `audio_block_end` moved and no
    render open), the block is still in the I2S half buffer the render wrote,
    the DMA's free half, until the DMA moves on (which raises the half's
    pending flag; then the block is counted as skipped). While a host records,
    `usb_audio_take` copies it, the I2S's 24-bit words as they are (felucca-bsp's `uac_tap`
    takes them so since `6a1fd30`; Felucca 1.6.1's took 16-bit samples), into a buffer in POOL;
  - `usb_audio_tick`, every tick, runs `usb.c`'s producer on it:
    `uac_render_start`, then `uac_tap` on a quarter of the block (32 frames,
    Felucca's own block size) a tick, so no tick is long;
  - TIMER5 calls `uac_service` nested in a render at the USB poll's tick
    (`usb_audio_isr`), as Felucca's `fm1_timer5_irq` does: `usb_poll` waits for
    the render's end, and a render can outlast a USB frame.

  The block is what the DAC plays (after the effects, the limiter, MASTER and the
  hold's ramps; a held block is silence). The ring's fill is taken when the block
  goes in, its lowest point, so it moves with the render's length from block to
  block (Felucca's taps spread over the render move it less). Within SIDOU's audio
  budget the ring never runs dry (host-tested,
  `host/crates/sidou-pack/tests/usb_audio.rs`).
- **The packets follow the I2S clock** (felucca-bsp `5b0879b`, with the move to `7e09895c`; since `d18879b` the
  packet's size is the crystal's alone: below): 44
  frames a millisecond and one more every 8 or 9 (the I2S's 44,117.6 Hz), and the ring's fill
  steers by one frame a render at most. Before it the packets made 44.1 kHz's pattern (a 45 every
  10 ms) and the fill steered every packet until the next render measured it: in fm1-emu, three
  packets in a row one frame long about every 200 ms, the kind of run iOS's Camera recorded as a
  dropout. The samples a host records are the same, bit for bit and in order; only where the
  packets cut them changed (emu-gate `usb.rs`,
  `the_packets_follow_the_i2s_clock_steered_a_frame_a_render_at_most`).
  Since `d18879b` (the move to `18eadadb`) the packet's size is the crystal's alone: the whole I2S
  frames TIMER4 counted since the last packet (`FELUCCA_UAC_CLOCK`, default `fm1_ticks()`), and the
  ring's fill moves nothing (emu-gate `usb.rs`,
  `a_long_recording_gets_the_crystals_frames_whatever_the_rings_fill`). The host harness sets
  `FELUCCA_UAC_CLOCK` to a clock its test drives.
- **RAM:** in POOL the ring (2,048 bytes, placed by `app.ld`) and the block
  (1,036); in the RAM region EP4's IN buffer (184 since 1.8: 46 frames at most, 196 with 48 kHz) and `uac` (76 since
  `5b0879b`'s steering flag), which the compiler merges
  into globals no linker rule can name (emu-gate `tests/usb.rs` checks EP4's buffer is on an
  8-byte boundary, as EP1's must be). RAMTEXT: none.
- **Tests.** SIDOU's own (`host/crates/sidou-pack/tests/usb_audio.rs`) check SIDOU's descriptors
  (one rate, 44.1 kHz) and the hand-over in time against the producer fed directly; emu-gate
  `tests/usb.rs` records the DAC's output through a model of EP4, bit for bit at 44.1 kHz,
  checks no other rate is offered, and that the packets keep the I2S clock's pattern. Felucca's `uac_test.c`, which tested the 48 kHz resampler
  too, left with it.

### How `midi.c` is built (the flags rule)

`midi.c`, the translation unit that contains `usb.c`, is compiled with
Felucca's flags: no `-mcpu` (clang's generic pi32v2) and `-Os`. The rest of
SIDOU uses `-mcpu=r3 -mfprev1 -O2`. It is also compiled with `-fdata-sections`.
`CMakeLists.txt` appends these options to `midi.c` alone (`SIDOU_USB_FIX`,
on by default; off only to reproduce the failure). Why:

- With SIDOU's flags, the compiler inlines `sie_rd` and `sie_wr` into
  `usb_poll`, and the indexed SIE accesses run back to back. On the FM-1,
  EP1 IN then stops after the first replies, while enumeration and EP1 OUT
  keep working. The same source with Felucca's flags works. The flag
  bisection and the codegen comparison are in
  [usb-out-diagnosis.md](../../docs/hardware-results/usb-out-diagnosis.md).
  The likely cause: the SIE's done bit comes before the access has really
  latched.
- `generic` has no FPU, and SIDOU links no soft-float helpers. Keep
  `midi.c` free of floating point; a float there fails to link.
- `usb.c` declares its DMA buffers `aligned(4)`, but on the FM-1 an EP1 IN
  buffer at 4 mod 8 is never sent. With `-fdata-sections` each buffer gets
  its own section. `app.ld` puts them at `.bss`'s start: `ep1tx` on a 64-byte
  boundary, as in the builds tested on the device, then `ep0buf` and `ep1rx`
  on 8-byte boundaries, packed to save RAM.

`main.c` also holds the second core first thing at every boot
(`fm1_cpu1_halt`, `hal/fm1_sys.h`, built there with `FM1_CPU1_USED`), as
Felucca's `fm1_cstart` does.

### Local changes in `usb/midi_uart.c` (50 lines left)

From Felucca's `firmware/src/midi_uart.c` (90 lines) at the HAL's commit:

- Felucca's parser into USB-MIDI packets (`um_len`, the running status,
  the SysEx skip, the real-time filter) is gone. `um_byte` passes every
  byte as it is to `midi_enqueue(b, 2)`, and `app/midi_in.c` parses it in
  the main loop (with SysEx and every real-time byte). `midi.c` renames
  `midi_enqueue` and `midi_lost` to its own `trs_enqueue` and `trs_lost`
  around the include, so they don't clash with `usb.c`'s `midi_enqueue`.
- A DMA ring overrun reports the bytes lost to `midi_lost(n)` (the main
  loop restarts its parser and releases the notes) instead of clearing the
  parser's state and setting `midi_in_overflow`; `um.msgs` is gone.
- The header comment describes the SIDOU version.

## Felucca 1.6.1's sources for the update loader (`hal/`, `src/`, `loader/`), unmodified

**Since 2026-11-28 (decision 0013) `loader/loader.c` is SIDOU's own**, not Felucca's: 1.6.1's
board glue, replaced by SIDOU's with the same hooks plus the screen (`ldr_screen.c`,
`ldr_font.c`, `ldr_panel.c`, also SIDOU's). Everything else below is still 1.6.1's, byte for
byte: `crt0_ldr.S`, `ldr_core.c`, `loader.ld`, `src/usb.c`, `src/ota.c`, `src/libc.c` and the six
HAL headers. Two things change how they compile, and no byte of them:

- **The flags:** the whole loader builds at `-Oz` (1.6.1's `build_loader()` used `-Os`), as
  Skiff ships 1.6.1's loader, so it fits the 7,936 bytes stock V15 stages (`ota.bin` 7,746).
- **The `used` hook:** SIDOU's `loader.c` wraps `#include "fm1_flash.h"` in `#define used` /
  `#undef used`, so 1.6.1's `RAMFN` loses `used` in the loader and the two RAM entry points it
  never calls (`fl_jedec_ram`, `fl_status_ram`, 696 bytes) drop out. felucca-bsp later made
  `RAMFN` overridable for the same reason.

The device round re-proves the USB and flash code at the new flags (hardware-test.md section
46). What follows describes the sources as vendored; where it says the loader is built
unmodified, or is Felucca's by its bytes, that held until this change.

Laid out as in Felucca's `firmware/` tree, so the loader's relative includes
(`../src/…`, `../hal/…`) resolve as there. Since the felucca-bsp move they are the loader's alone
(decision 0011, the owner, 2026-11-05: the loader keeps Felucca 1.6.1's HAL, so its pinned hash is
unchanged); the app builds from `bsp/`.

- **Source:** Felucca's `firmware/src/usb.c`, `src/ota.c`, `src/libc.c`, `firmware/loader/`
  (`crt0_ldr.S`, `ldr_core.c`, `loader.c`, `loader.ld`) and the six HAL headers the loader
  includes (`hal/fm1_cc.h`, `fm1_flash.h`, `fm1_sys.h`, `fm1_time.h`, `fm1_usb.h`, `fm1_xip.h`),
  at the commit above, byte for byte. `src/usb.c` no longer carries SIDOU's two hooks: it is
  1.6.1's file exactly (the loader built them inert; its `loader.bin` is the same).
- **Licence:** GPL-3.0-only, © 2026 Leo Kuroshita, Hügelton Instruments.
- **The update loader** is built from them unmodified, with exactly the
  commands of Felucca's `tools/build.py` `build_loader()` (CMake target
  `felucca_loader`, now `sidou_loader`; no SIDOU toolchain flags): `loader/loader.bin` in the
  build, the RAM image for `0x01C0A800`, which `sidou-pack` wraps into the
  package's `ota.bin` with Felucca's own LZ4 compressor. Once step 1
  commits, the SPL runs this loader at every power-on until an install
  completes, so it is the loader proven on hardware: built from Felucca's
  own tree at this commit with the same toolchain, its `loader.bin` and the
  wrapped `ota.bin` are byte-identical to ours. It is Felucca's loader in
  every respect: USB "Felucca Update", 1209:0002, identity `ota-FM-1_900`,
  the marker `FELUCCA-LOADER-1` (which Felucca, sloop and melodee look for),
  and its own fallback to UBOOT on the stock soft key (the app never sends
  that SysEx, and never handles it).
- **Step 1 of the update protocol** is felucca-bsp's `chip/ota.c` in the app:
  `midi.c` includes it after `bsp/chip/usb.c` and supplies its hooks, adapted
  from Felucca's `src/ota_hw.c`: the clock (TIMER4), the watchdog, the
  flash hooks in `ota_flash.h` (erases and writes inside the staging area
  `0xE0000..0xE5000` only, in interrupt-off windows and only while the
  audio is stopped, else -16; host-tested), the progress on the screen
  (`ui_update`), and the commit (the boot guard told, USB detached,
  `fm1_enter_update`). `FELUCCA_ID` is SIDOU's identity, `SIDOU_PRODUCT`
  (`FM-1_900` for development builds, the same as Felucca's development
  builds; distinct digits are for later, with the community).
- **What felucca-bsp's step 1 changed** against 1.6.1's: it answers M-UPGRADE 3.11's handshake
  (the identity cut to its name and three digits for the plain query), and it takes a package
  from any well-made writer (M-VAVE's, Felucca's, m-bootloader's), checking a foreign writer's
  boot area is one the ROM boots (-5 otherwise) instead of refusing it (-7). It no longer refuses
  a flash.bin of another size (1.6.1's -15): such a package is staged, and its writer refuses it.
  SIDOU's writer, Felucca 1.6.1's loader, refuses it with -14 before it erases anything
  (`ota_step1.rs`: `step_one_stages_another_boards_package_without_touching_the_app`, and
  `a_wrong_size_package_is_staged_and_the_built_loader_refuses_it_before_anything_is_erased`).

### Checked against the v1.6.1 tag (2026-10-18)

Felucca's tag `v1.6.1` is commit `a53ecf4` itself, so the copies above already are
1.6.1's, and nothing was re-vendored. `loader/crt0_ldr.S`, `ldr_core.c`, `loader.c`,
`loader.ld` and `src/ota.c`, `src/usb.c`, `src/libc.c` were compared byte for byte with the
tag: no difference (diff summary: empty). The 1.6.1 release note, "a package made for
another device is refused before anything is erased", is therefore already in both places:

- the loader (`ldr_core.c`, `ldr_session`): `flash.bin` must be exactly `LDR_APP_HI`
  (0x93000) bytes, else it returns -14 before the chip-key check, the CRC pass and every
  erase;
- step 1 (`src/ota.c`, `update_session`, the app's own copy): `flash.bin` must be exactly
  `OTA_FL_LEN`, else FAILED -15 before the staging area is erased.

Tests, in `host/crates/sidou-pack/tests/ota_step1.rs`:
`another_boards_package_is_refused_before_anything_is_erased` (step 1, -15, flash
untouched) and `the_loader_refuses_another_boards_package_before_anything_is_erased` (the
loader's `ldr_session` on `harness/ota_harness.c`, which includes the unmodified
`loader/ldr_core.c` with counting flash hooks: a flash.bin 4 KiB short and 4 KiB over give
-14 with zero erases, programs and record clears; the right size, as the control, writes).
Felucca commits after the tag (to 2026-10-16) change only `eng_phase.c` and `ui_menu.c`, which SIDOU does not vendor.
Step 1's half of this went with the felucca-bsp move (above); the loader's stands.

### Checked again (2026-10-22, pre-flash safety)

- **Still 1.6.1, nothing to re-vendor.** `v1.6.1` is still the newest Felucca release and still
  `a53ecf42`. Every vendored file (`hal/`, `loader/`, `src/libc.c`, `src/ota.c`) was compared
  byte for byte with the tag again: identical. `src/usb.c` differs from the tag only by the two
  SIDOU hooks above (`diff` shows nothing else). No upstream change between the vendored commit
  and 1.6.1 reaches SIDOU's image, because they are the same commit. Commits after the tag, to
  `63f88ec1` (2026-10-22), touch `README.md`, `CREDITS.md`, `LICENSING.md`, `eng_phase.c`,
  `ui_menu.c`, `fx.c`, `tools/gen_waves.py`, the web page and a test: none vendored.
- **The loader is Felucca 1.6.1's, by its bytes.** The fm1 build's `loader/loader.bin` (8,216
  bytes, SHA-256 `2cde42b729d787a3e591ed4eaaffbbf33cebee7d58421d33bf6b6d27cc03f1aa`) is the
  loader that Felucca's own release package `felucca-1.6.1.fwsc` (SHA-256 `dff3a38f…d909`)
  carries, unwrapped from its `ota.bin`. `sidou-pack --verify` reports it as
  `loader_release Felucca 1.6.1` and `loader_identity ota-FM-1_900`; `tools/preflash` fails a
  package whose loader is anything else, and `ota_step1.rs`'s
  `the_built_loader_is_felucca_1_6_1s` fails the build's. The pinned SHA-256 is
  `sidou_pack::FELUCCA_LOADER_SHA256`: re-vendoring a newer loader means updating it there.
  Since decision 0013 the pin is SIDOU's loader (`sidou_pack::LOADER_SHA256`, release "SIDOU's
  screen on Felucca 1.6.1's core"); 1.6.1's SHA-256 stays known to `--verify`, and
  `ota_step1.rs`'s `the_built_loader_is_the_pinned_one_and_fits_the_stock_staging` checks the
  build.

## The USB MIDI host (2.1)

felucca-bsp's `chip/usb_host.c` and `usb_host_desc.h`, unchanged, built with `FELUCCA_USB_HOST`
1 and `FELUCCA_USB_HOST_NAME` 1, which `midi.c` defines before it includes `usb.c` (not
`usb_config.h`: sidou-pack's descriptor harness includes that file and is not a host; the
descriptors are the same either way). Upstream's contract is its `docs/USB_HOST.md`; SIDOU's side:

- `midi_usb_isr` (TIMER5, 2 kHz) sets `fm1_ms` from `uptime_ms` before `usb_poll`, so the host's
  waits advance on the clock `usb_host_task` is given;
- the same poll pours the BSP's `midi_in_q` into SIDOU's ring as `MIDI_SRC_USB` while a device is
  connected and no `midi_usb_lost` is pending (`midi_ring_pour`, keeping `EP1_ROOM` free);
- `usb_host_service` runs `usb_host_task`, consumes `midi_usb_lost` (the BSP's ring emptied,
  SIDOU's broken for USB) and hands `usb_host_message` and `usb_host_name` to the views
  (`ui_usb_tell`): from the row's setter, and every main-loop pass while the quiet retry is in its
  HOSTING step, so a pass with the port the computer's pays nothing for the host;
- `midi_usb_host_mode`/`midi_usb_host_set` are the SETTINGS row's hooks (`views_usb`), over
  `uh.want` and `usb_host_switch`. Nothing is saved: every power-on is a device.

Not used: output to the hosted device (`midi_send` sends to a configured computer only),
`usb_host_connected`. The compiler notes `usb_host_desc.h`'s `(uh_midi_t){0}` (a missing field
initializer) and `usb_host_connected` unused; upstream's code, left as it is.
