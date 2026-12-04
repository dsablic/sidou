<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# The install cut guard: implementation plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** a SIDOU that boots over an unfinished install hands the FM-1 back to the update loader
instead of running a half-written app.

**Architecture:** `install_guard()` runs from `crt0.S` before `fm1_cstart`, entirely inside the
app's first flash sector (`.entry`). If the flash holds a valid update record (0xE4F00), it copies
the record into the RAM record and resets the core, which the SPL honours by running the staged
loader. A try counter in the boot mailbox's free tail (0x01C7FDF8) stops a reset loop: after 3
handovers with no app boot in between, the guard lets SIDOU start. `fm1_cstart`'s
`fm1_mailbox_clear` zeroes the counter on every boot that gets past the guard. Design:
[2026-12-04-install-cut-guard-design.md](2026-12-04-install-cut-guard-design.md).

**Tech stack:** C (clang, the FM-1 toolchain in `tools/fm1-docker`), the GNU ld script
`platform/fm1/app.ld`, Rust emulator tests (`emu-gate`, fm1-emu), bindgen (`sidou-sys`).

**Ground rules (CLAUDE.md):** no code comments; vendored files (`platform/fm1/hal/*`,
`platform/fm1/src/*`, `platform/fm1/loader/ldr_core.c`) stay byte for byte; test first; run only
the targeted tests below (one heavy run at a time); the FM-1 is never touched without the
owner's yes.

**Shell setup for every cargo command** (from `host/`):

```sh
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
```

**Building the package the update tests read** (from the repository root):

```sh
tools/fm1-docker cmake --preset fm1
tools/fm1-docker cmake --build --preset fm1
(cd host && cargo run --release -p sidou-pack -- \
    --app ../build/fm1/platform/fm1/sidou_app.bin \
    --loader ../build/fm1/platform/fm1/loader/loader.bin \
    -o ../build/fm1/sidou.fwsc)
```

**The targeted test** (from `host/`):

```sh
SIDOU_FM1_BUILD=$PWD/../build/fm1 nice cargo test --release -p emu-gate --test update -j 4 -- --nocapture
```

---

### Task 1: The guard's constants, visible to the tests

**Files:**
- Create: `platform/fm1/install_guard.h`
- Modify: `host/crates/sidou-sys/wrapper.h` (next to `#include "loader/ldr_screen.h"`, line 115)
- Modify: `host/crates/sidou-sys/build.rs:291` (the constants allowlist)

**Step 1: Write the header**

```c
// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#define INSTALL_GUARD_RECORD 0xE4F00u
#define INSTALL_GUARD_RECORD_LEN 80u
#define INSTALL_GUARD_RECORD_MARK 0x5441u
#define INSTALL_GUARD_TRIES_AT 0x01C7FDF8u
#define INSTALL_GUARD_TRIES_MAGIC 0x51D06000u
#define INSTALL_GUARD_TRIES_MASK 0xFFu
#define INSTALL_GUARD_MAX_TRIES 3u

void install_guard(void);
```

The record's layout is step 1's (`src/ota.c` `ota_session`): CRC16 at +0 over bytes 2..79,
the mark `AT` (0x5441) at +6. 0x01C7FDF8 is the first byte after the 112-byte RAM record
(0x01C7FD88) and inside the mailbox `fm1_mailbox_clear` zeroes.

**Step 2: Bind it.** Add `#include "install_guard.h"` to `wrapper.h` and `|INSTALL_GUARD_.*`
to the constants allowlist in `build.rs:291`. Do not add `install_guard` to the function
allowlist (it is firmware only).

**Step 3: Check it builds**

Run: `cargo build --release -p sidou-sys`
Expected: builds; `grep INSTALL_GUARD_MAX_TRIES target/release/build/sidou-sys-*/out/bindings.rs` finds it.

**Step 4: Commit**

```sh
git add platform/fm1/install_guard.h host/crates/sidou-sys/wrapper.h host/crates/sidou-sys/build.rs
git commit -m "install guard: its constants, bound for the tests"
```

---

### Task 2: The failing emulator tests

**Files:**
- Modify: `host/crates/emu-gate/tests/update.rs`

The emulator's `Machine::boot_installed` boots the app from the given flash as the SPL does and
never runs the staged loader from the flash record: the boot the owner's FM-1 made in §46. The
app has no core reset through PWR_CON in fm1-soc; the request is the bit (`CORE_RESET`), as
`finish` already reads it.

**Step 1: Add the helpers** (below `has_record`)

```rust
const SECTOR: usize = 0x1000;
const RAM_RECORD: u32 = 0x01C7_FD88;
const RAM_RECORD_LEN: usize = 112;
const GUARD_MS: u64 = 50;

fn cut_after_first_sector(u: &Update) -> Vec<u8> {
    let mut flash = after_step_one(u);
    let first = APP.start..APP.start + SECTOR;
    flash[first.clone()].copy_from_slice(&u.flash_bin[first]);
    flash
}

fn installed_with_record(u: &Update) -> Vec<u8> {
    let mut flash = after_step_one(u);
    flash[APP].copy_from_slice(&u.flash_bin[APP]);
    flash
}

fn ram_record(m: &Machine) -> Vec<u8> {
    (RAM_RECORD..RAM_RECORD + RAM_RECORD_LEN as u32)
        .map(|a| m.soc.read8(a))
        .collect()
}

fn guard_tries(m: &Machine) -> u32 {
    m.soc.read32(sidou_sys::INSTALL_GUARD_TRIES_AT)
}

fn assert_hands_back_to_the_loader(u: &Update, flash: &[u8]) -> Machine {
    let mut m = Machine::boot_installed(&u.package, flash);
    while m.soc.read32(PWR_CON) & CORE_RESET == 0 {
        assert!(
            m.ms() < GUARD_MS,
            "SIDOU booted over an unfinished install instead of handing back to the loader"
        );
        m.run_cycles(PANEL_STEP_CYCLES);
    }
    assert!(!m.soc.lcd.display_on, "SIDOU's boot ran before the hand-over");
    let ram = ram_record(&m);
    assert_eq!(&ram[..RECORD_LEN], &flash[RECORD..RECORD + RECORD_LEN], "the RAM record is not the flash record");
    assert!(ram[RECORD_LEN..].iter().all(|&b| b == 0), "the RAM record's tail is not step 1's zeros");
    m
}
```

`after_step_one` XORs the whole app area with 0xA5: everything past the first sector is
garbage, so the hand-over test also proves the guard runs from the first sector alone.

**Step 2: The tests** (after `an_install_cut_off_mid_write_waits_in_update_mode_and_the_next_install_finishes_it`)

```rust
#[test]
fn sidou_booted_over_a_cut_off_install_hands_back_to_the_loader_which_finishes_it() {
    let Some(u) = update() else { return };
    let before = cut_after_first_sector(&u);
    let m = assert_hands_back_to_the_loader(&u, &before);
    assert_eq!(
        guard_tries(&m),
        sidou_sys::INSTALL_GUARD_TRIES_MAGIC | 1,
        "the hand-over was not counted"
    );
    let mut m = power_on(&before, &u);
    assert_waiting(&m);
    let served = serve(&mut m, &u.image, LOADER_FINISH, LOADER_HOST_MS, |_| false);
    let after = finish(&mut m, &served);
    assert_installed(&u, &before, &after);
    assert_boots_and_plays(&u, &after);
}

#[test]
fn sidou_boots_when_the_record_is_not_an_install_s_or_the_guard_has_tried_enough() {
    let Some(u) = update() else { return };
    let damaged = |flash: &mut Vec<u8>, at: usize| flash[RECORD + at] ^= 0x01;
    for (case, at) in [("a damaged CRC", 0usize), ("no mark", 6), ("a damaged body", 40)] {
        let mut flash = installed_with_record(&u);
        damaged(&mut flash, at);
        println!("{case}");
        assert_boots_and_plays(&u, &flash);
    }
    let flash = installed_with_record(&u);
    assert_boots_and_plays_after_tries(&u, &flash, sidou_sys::INSTALL_GUARD_MAX_TRIES);
}
```

Then change `assert_boots_and_plays` so the tries case shares its body: rename its body to
`assert_boots_and_plays_after_tries(u, flash, tries)` which, right after
`Machine::boot_installed`, writes the counter when `tries > 0`:

```rust
fn assert_boots_and_plays(u: &Update, flash: &[u8]) {
    assert_boots_and_plays_after_tries(u, flash, 0);
}

fn assert_boots_and_plays_after_tries(u: &Update, flash: &[u8], tries: u32) {
    let mut m = Machine::boot_installed(&u.package, flash);
    if tries > 0 {
        m.soc.write32(sidou_sys::INSTALL_GUARD_TRIES_AT, sidou_sys::INSTALL_GUARD_TRIES_MAGIC | tries);
    }
    m.key(A4_KEY, true);
    ...the existing body unchanged...
}
```

**Step 3: Rebuild the package and run the tests to see them fail** (build commands in the header)

Expected: `sidou_booted_over_a_cut_off_install_...` FAILS with "SIDOU booted over an unfinished
install instead of handing back to the loader". `sidou_boots_when_...` PASSES today (it must keep
passing once the guard exists: it pins that the guard does nothing it should not). The other
update tests pass.

**Step 4: Commit**

```sh
git add host/crates/emu-gate/tests/update.rs
git commit -m "update.rs: SIDOU booted over a cut-off install must hand back to the loader (failing)"
```

---

### Task 3: The guard

**Files:**
- Create: `platform/fm1/install_guard.c`
- Modify: `platform/fm1/crt0.S` (call it before `fm1_cstart`)
- Modify: `platform/fm1/CMakeLists.txt:14` (add `install_guard.c` to `sidou_app`'s sources) and
  next to line 80 (its flags)
- Modify: `platform/fm1/app.ld:14` (`.entry` takes the guard; an assert on its end)

**Step 1: The guard**

```c
// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma clang section text = ".text.crt0.install_guard"
#include <stdint.h>
#include "install_guard.h"
#include "fm1_sys.h"
#define used
#include "fm1_flash.h"
#undef used

#define CRC16_POLY 0x1021u
#define CRC16_TOP 0x8000u
#define CRC16_MASK 0xFFFFu
#define TRIES_MAGIC_MASK (~INSTALL_GUARD_TRIES_MASK)
#define DATA_AREA 0x93000u
#define FLASH_END 0x100000u
#define XIP_TOP 0x07FFFFFFu
#define PLAIN_WINDOW 2u

static volatile uint32_t *const tries = (volatile uint32_t *)INSTALL_GUARD_TRIES_AT;

static void plain_window(void) {
    SFCENC_CON &= (uint8_t)~PLAIN_WINDOW;
    SFCENC_UNENC_L = FL_XIP(DATA_AREA);
    SFCENC_UNENC_H = XIP_TOP;
    SFCENC_CON |= PLAIN_WINDOW;
    fl_inval(DATA_AREA, FLASH_END - DATA_AREA);
}

static uint32_t crc16(const volatile uint8_t *p, uint32_t n) {
    uint32_t c = 0;
    while (n--) {
        c ^= (uint32_t)*p++ << 8;
        for (uint32_t i = 0; i < 8u; i++) {
            c = c & CRC16_TOP ? (c << 1) ^ CRC16_POLY : c << 1;
        }
        c &= CRC16_MASK;
    }
    return c;
}

static uint32_t rd16(const volatile uint8_t *p) {
    return (uint32_t)p[0] | (uint32_t)p[1] << 8;
}

static int unfinished_install(const volatile uint8_t *r) {
    uint32_t crc = rd16(r);
    return rd16(r + 6) == INSTALL_GUARD_RECORD_MARK && crc != 0 &&
           crc == crc16(r + 2, INSTALL_GUARD_RECORD_LEN - 2u);
}

static uint32_t tries_so_far(void) {
    uint32_t t = *tries;
    return (t & TRIES_MAGIC_MASK) == INSTALL_GUARD_TRIES_MAGIC ? t & INSTALL_GUARD_TRIES_MASK : 0;
}

void install_guard(void) {
    plain_window();
    const volatile uint8_t *record = (const volatile uint8_t *)FL_XIP(INSTALL_GUARD_RECORD);
    uint32_t n = tries_so_far();
    if (n >= INSTALL_GUARD_MAX_TRIES || !unfinished_install(record)) {
        return;
    }
    *tries = INSTALL_GUARD_TRIES_MAGIC | (n + 1u);
    uint8_t parm[FM1_UPDATA_PARM_LEN];
    for (uint32_t i = 0; i < FM1_UPDATA_PARM_LEN; i++) {
        parm[i] = i < INSTALL_GUARD_RECORD_LEN ? record[i] : 0;
    }
    fm1_enter_update(parm);
}
```

Why it is written this way (goes into the design notes in Task 5, not into the code):
- The pragma puts every function this file defines, the header helpers it uses included, in
  `.text.crt0.install_guard`, which `.entry` keeps in the first sector.
- `#define used` around `fm1_flash.h` is the loader's own hook (decision 0013): without it the
  header's `RAMFN` functions would be kept in this unit as second copies.
- `plain_window` is `fl_plain_window_init` without its closing `sti`: the guard runs before the
  interrupt setup, with interrupts off. `fm1_cstart` sets the window up again later.
- `crc16` is `ota_crc16`'s (poly 0x1021, init 0), which lives in `src/ota.c`'s unit, outside
  the first sector.

**Step 2: Flags.** In `CMakeLists.txt`, after line 80:

```cmake
set_property(SOURCE install_guard.c APPEND PROPERTY COMPILE_OPTIONS -Oz -fno-builtin -Wno-unused-function)
```

(`-fno-builtin`: the copy loops must not become `memcpy` calls, which live outside `.entry`.)

**Step 3: `crt0.S`.** Before `call fm1_cstart`:

```asm
	call install_guard
	call fm1_cstart
```

(The stacks are already set up above it.)

**Step 4: `app.ld`.**

```ld
    .entry : { KEEP(*(.text.crt0)) KEEP(*(.text.crt0.*)) . = ALIGN(16); } > XIP
```

and with the other asserts:

```ld
ASSERT(ADDR(.entry) + SIZEOF(.entry) <= 0x02001000, "app.ld: .entry (crt0 and the install guard) must stay in the app's first flash sector, which the loader writes first")
```

(0x02001000 is `FM1_XIP(0x5000)`: the end of the sector at 0x4000.)

**Step 5: Build, check the section, pack**

Run the build commands in the header, then:
`tools/fm1-docker llvm-objdump -h build/fm1/platform/fm1/sidou_app.elf | grep entry`
Expected: `.entry` starts at 0x02000120, ends below 0x02001000.
`tools/fm1-docker llvm-nm build/fm1/platform/fm1/sidou_app.elf | grep -i guard`
Expected: `install_guard` and its helpers inside `.entry`'s range; no `memcpy` reference from them.

**Step 6: Run the update tests**

Expected: all pass, the two new ones included.

**Step 7: Commit**

```sh
git add platform/fm1/install_guard.c platform/fm1/crt0.S platform/fm1/CMakeLists.txt platform/fm1/app.ld
git commit -m "install guard: SIDOU booted over an unfinished install hands back to the loader"
```

---

### Task 4: Budgets and the rest of the gate's checks

**Step 1:** `cargo test --release -p sidou-pack` (the package and `--verify`), and
`tools/preflash` on the new package. Expected: PASS; note the app's size change against main
(a few hundred bytes). Budgets are not raised: if a flash or RAMTEXT budget trips, stop and ask the
owner.

**Step 2:** The emulator tests that read the boot: `--test boot` and `--test update`.
Expected: PASS.

**Step 3:** Push the branch; GitHub's `check` (~12 min) is the merge gate.

---

### Task 5: Docs

**Files:**
- Modify: `docs/design-notes.md` (after "Update loader screen", a new `### Install cut guard`)
- Modify: `docs/plans/2026-12-04-install-cut-guard-design.md` ("No reset loop": the try counter
  replaces the RAM-record check; the record copied whole, 80 bytes and step 1's zeros)
- Modify: `docs/ROADMAP.md` (the "An install cut off ..." item: the guard is in, the device
  proof remains; drop the slot-switch alternative; the stale "Next: 2.1, live" section goes)
- Modify: `docs/hardware-test.md` (a new section 52: the cut inside the write pass, a real
  power-off with the battery, UPDATE MODE back, the same install finishing; three handovers and
  then SIDOU when the loader cannot run is the emulator's)
- Modify: `TESTING.md` (the update loader row: the two new tests)
- Modify: `CHANGELOG.md` `[Unreleased]`: "An install cut off mid-write no longer leaves a
  half-written SIDOU: SIDOU hands the FM-1 back to the update loader."

Design note content: the §46 finding; why the guard is in the app (the SPL honours the RAM
record, not proven to read the flash one; `ota_boot_cleanup` erases the staging when the app
runs); the four points listed under Task 3 Step 1; the counter and why at 0x01C7FDF8; what it
does not cover (a cut inside the first sector's own write).

Run: `tools/readme-check`. Expected: PASS.

Commit:

```sh
git add docs TESTING.md CHANGELOG.md
git commit -m "docs: the install cut guard"
```

---

### Task 6: Merge and the device

1. Green `check` on the branch, then merge into `main` and push; remove the branch.
2. The device round (hardware-test section 52) only with the owner's yes for each step and the
   rescue kit ready (memory: FM-1 recovery).
