// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#define FELUCCA_LOADER 1
#define FELUCCA_CDC 0
#define FELUCCA_OTA 1
#define FELUCCA_OTA_DRYRUN 0
#define FELUCCA_USB_PID 0x0002
#define FELUCCA_ID "ota-FM-1_900"
#define RING_PUBLISH() __asm__ volatile("" ::: "memory")
#include "fm1_time.h"
#include "fm1_sys.h"
#define FL_RANGE_OK(off, n) (FL_IN(off, n, 0x4000u, 0x97000u) || FL_IN(off, n, 0xE0000u, 0xFC000u))
#define used
#include "fm1_flash.h"
#undef used
#include "../src/libc.c"
#include "../src/usb.c"
#include "ldr_panel.h"
#include "ldr_screen.h"

#define WATCHDOG_8_S 0x0D
#define USB_POLL_US 500u
#define TICKS_PER_MS (1000u * FM1_TICKS_PER_US)
#define SUCCESS_REPLY_MS 200u
#define DETACH_MS 30u

static uint32_t ldr_ms(void) {
    static uint32_t last, pending, ms;
    uint32_t now = fm1_ticks();
    pending += now - last;
    last = now;
    ms += pending / TICKS_PER_MS;
    pending %= TICKS_PER_MS;
    return ms;
}

static void ldr_poll(void) {
    static uint32_t last;
    uint32_t now = fm1_ticks();
    fm1_wdt_feed();
    if (now - last >= USB_POLL_US * FM1_TICKS_PER_US) {
        last = now;
        usb_poll();
    }
}

static uint32_t ota_now_ms(void) {
    return ldr_ms();
}

static void ota_idle(void) {
    ldr_poll();
}

static int ota_erase(uint32_t off) {
    (void)off;
    return -1;
}

static int ota_prog(uint32_t off, const void* p, uint32_t n) {
    (void)off;
    (void)p;
    (void)n;
    return -1;
}

static int ota_fread(uint32_t off, void* p, uint32_t n) {
    return fl_read_ram(off, p, n);
}

static void ota_show(uint32_t step, int32_t code) {
    (void)step;
    (void)code;
}

static void ota_commit(const uint8_t* parm) {
    (void)parm;
}

#include "../src/ota.c"

static int ldr_fread(uint32_t off, void* p, uint32_t n) {
    return fl_read_ram(off, p, n);
}

static int ldr_erase(uint32_t off) {
    uint32_t took;
    return fl_erase4k_ram(off, &took);
}

static int ldr_prog(uint32_t off, const void* p, uint32_t n) {
    uint32_t took;
    return fl_prog_ram(off, p, n, &took);
}

static void ldr_record_clear(void) {
    fm1_updata_parm_clear();
}

static void ldr_progress(uint32_t done, uint32_t total) {
    ldr_screen_progress(done, total);
    ldr_poll();
}

#include "ldr_core.c"

static void restart_into_new_app(void) {
    fm1_delay_ms(SUCCESS_REPLY_MS);
    usb_detach();
    fm1_delay_ms(DETACH_MS);
    fm1_core_reset();
}

static void ldr_main(void) {
    fm1_wdt_arm(WATCHDOG_8_S);
    ldr_panel_start();
    ldr_screen_waiting();
    ldr_panel_on();
    fm1_wdt_feed();
    fm1_time_init();
    usb_start();
    for (;;) {
        ldr_poll();
        usb_retry(ldr_ms());
        if (usb.uboot_req) {
            usb_detach();
            fm1_delay_ms(DETACH_MS);
            fm1_enter_uboot();
        }
        ota_service();
        if (usb.ota_req) {
            usb.ota_req = 0;
            ldr_screen_checking();
            int rc = ldr_session();
            if (rc == 0) {
                restart_into_new_app();
            }
            ldr_screen_failed(rc);
        }
    }
}

extern uint32_t _bss_start[], _bss_end[];

void ldr_cstart(void) {
    ldr_record_clear();
    for (uint32_t* p = _bss_start; p < _bss_end; p++) {
        *p = 0;
    }
    ldr_main();
}
