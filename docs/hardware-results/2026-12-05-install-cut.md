<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# An install cut off on a real FM-1, 2026-12-05

Hardware-test §52 with Felucca 1.6.1's installer, each step with the owner's yes. Two packages,
both with the install guard and `tools/preflash` PASS (15 checks, the unbricker folder skipped):
the first from `main` e88d5cab (`0dce7027…`), the second from 742bfb97 (`4684a064…`, its app
1,376 bytes longer, 394,170 bytes of the packages differing).

| Step | What happened |
|---|---|
| The first package over 2.1.0 (`FM-1_964`) | Installed, `FM-1_900` running |
| The second, the power switch at 35 % | "the loader was disconnected after 1571 requests"; at power-on UPDATE MODE |
| The same install again | "in update mode: the write will be finished", 100 %, SIDOU running |
| The first, the cable pulled at 37 %, the unit on | UPDATE FAILED; after a power cycle UPDATE MODE |
| The same install again | 100 %, `FM-1_900` running |

What it does not tell: whether the SPL resumed the loader by itself or SIDOU's guard handed over
(upstream report 23 keeps that question). ABOUT shows V2.1.0 for both packages.

## §46's rescue and stock steps, the same day

| Step | What happened |
|---|---|
| OCT- at power-on, from SIDOU | ROM boot: 4C4A:8057 `WL80UBOOT1.00`; a power cycle without the key, SIDOU |
| OCT- at power-on, an install cut at 36 % | **UPDATE MODE** ("Felucca Update"): the install guard runs before the boot guard reads OCT-; the install run again finished |
| Official V15 from SIDOU | First run: "the update loader did not appear" (V15's loader, `ota-FM-1_015` on 4D4A:4155, came up after the installer's 33 s wait); run again: "done: the FM-1 runs FM-1_015" |
| Stock V15 | Plays ("sounds ok") |
| SIDOU from stock V15 | SIDOU's update screen, 100 %, `FM-1_900` running: V15 stages the 7,746-byte `ota.bin` |

V16 was not run (the owner's choice).

## OCT- over an unfinished install, after the fix

main 61b92a31 (`17e5e940…`, `tools/preflash` PASS 16/16) installed, then the same package again
cut by the cable at 37 %. OCT- held at power-on: a black screen, `WL80UBOOT1.00` (4C4A:8057) on
USB. A power cycle without the key: UPDATE MODE; the install run again finished, `FM-1_900`.
