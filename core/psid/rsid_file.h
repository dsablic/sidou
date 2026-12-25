// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#ifndef SIDOU_RSID_FILE_H
#define SIDOU_RSID_FILE_H

#include "psid/psid_file.h"

#ifdef __cplusplus
extern "C" {
#endif

enum { RSID_E_BASIC = PSID_E_LOAD + 1 };

int rsid_is(const uint8_t* b, uint32_t n);

int rsid_parse(uint8_t* b, uint32_t n, psid_header* h);

#ifdef __cplusplus
}
#endif

#endif
