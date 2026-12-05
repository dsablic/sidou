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
