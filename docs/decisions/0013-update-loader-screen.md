<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0013: SIDOU's update-loader screen on Felucca 1.6.1's core

**Status:** accepted, 2026-11-28 (the owner). Proven in fm1-emu; the device round is
[hardware-test.md section 46](../hardware-test.md#46-the-update-loaders-screen).

## Context

During step 2 of an install (the update loader writing the app area) and whenever an install
was cut off, the FM-1 showed a black screen: the loader drew nothing. The owner asked for a
progress bar on the device, built by SIDOU itself, keeping Felucca 1.6.1's update-loader core,
which is the one proven on hardware: it checks the whole package before erasing anything,
refuses another board's package with -14, never touches the store `[0x97000, 0xE0000)`, and
handles both flash chips.

The loader's size is bounded. Stock V15 stages a package's `ota.bin` at 0xE6000, below its
update record at 0xE7F00: 7,936 bytes (Skiff's `SMK37.md` and `LDR_MAX`, from a V15 dump;
unproven on SIDOU's side until the device round). A first install from stock needs the loader to
fit there. Felucca 1.6.1's `ota.bin` was 6,934 bytes.

Candidates looked at:

| Loader | What it is | Why not as is |
|---|---|---|
| Felucca 1.6.1 (in use) | the safe core, an empty `ldr_progress` hook | no screen |
| Skiff | 1.6.1 plus a screen through `ldr_progress`, writes the app's first sector last, at `-Oz` | its HAL is edited (helpers as calls, dead entry points cut), SMK-37 code, its own words and colours |
| Dinghy | a screen loader | 10.2 KB raw at `-Oz`: far over the budget |
| felucca-bsp's | the newer loader (bigger app area, resource regions) | 14.9 KB raw at `-Oz`, a different core; SIDOU's decision to keep 1.6.1's stands |

## Decision

1. **Felucca 1.6.1's `ldr_core.c`, `crt0_ldr.S`, `loader.ld`, `src/usb.c`, `src/ota.c`,
   `src/libc.c` and the six HAL headers stay byte for byte.** `loader.c`, 1.6.1's board glue, is
   replaced by SIDOU's own: the same hooks, plus the screen. The screen is SIDOU's
   (`ldr_screen.c`, `ldr_font.c`, `ldr_panel.c`), drawn through the core's own hook points:
   `ldr_progress` for the bar, and in the glue the session's start and `ldr_session`'s result.
2. **The whole loader builds at `-Oz`** (1.6.1 built it at `-Os`). With the screen at `-Oz` and
   the vendored code at `-Os` the loader's `ota.bin` was 8,564 bytes, 628 over the budget.
3. **A preprocessor hook drops the `used` attribute from 1.6.1's flash HAL** in the loader's
   glue (`#define used` around `#include "fm1_flash.h"`): its RAM entry points all share one
   section, so `fl_jedec_ram` and `fl_status_ram`, which the loader never calls, stayed in the
   image (696 bytes). Without `used` the compiler drops them. No vendored byte changes;
   felucca-bsp later made the same attribute overridable.
4. **`ota.bin` ≤ 7,936 bytes is a failing check** (`sidou-pack` refuses to wrap a bigger loader;
   `--verify` and `tools/preflash` report it). With both, `ota.bin` is 7,746 bytes.

The owner chose 2 and 3 over the alternative that kept the vendored code at `-Os` (7,864 bytes,
but the loader would no longer answer M-UPGRADE's request for the ROM's UBOOT) and over cutting
the screen.

## Why

- Skiff, by Felucca's author, ships 1.6.1's loader at `-Oz` on FM-1s and SMK-37 Pros: the core
  is known to work at that level.
- The budget is what a first install from stock allows; it is not SIDOU's to raise.
- The new flags change the machine code of the proven USB and flash paths, so the device round
  re-proves them: a whole install, an install cut off and finished, the way back to stock, the
  OCT- rescue and a first install from stock V15.

## Consequences

- The loader is pinned by its SHA-256 as SIDOU's (`sidou_pack::LOADER_SHA256`); Felucca 1.6.1's
  stays known to `--verify`, so an older package still reads as 1.6.1's.
- 190 bytes of headroom remain under 7,936. A loader change that grows it fails the package
  build.
- The screen: "SIDOU" in the theme's cyan; UPDATE MODE, CONNECT USB, RUN THE INSTALLER while it
  waits (also at power-on after a cut-off install); CHECKING while the package is read and
  checked (nothing is erased yet); WRITING, DO NOT SWITCH OFF with a bar and a percent that only
  move forward; UPDATE FAILED, ERROR and the core's code, RUN THE INSTALLER.
