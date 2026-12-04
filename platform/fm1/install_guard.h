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
