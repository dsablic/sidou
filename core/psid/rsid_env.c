// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "psid/rsid_env.h"

#include <string.h>

#define MEM_SIZE 0x10000u
#define STACK 0x100u
#define PORT_DDR_POWER_ON 0x2Fu
#define PORT_POWER_ON 0x37u
#define PORT_LORAM 0x01u
#define PORT_HIRAM 0x02u
#define PORT_CHAREN 0x04u
#define VIDEO_STANDARD 0x02A6u
#define JIFFY_LOW 0xA2u
#define JIFFY_BYTES 3u

#define FLAG_I 0x04u
#define FLAG_B 0x10u
#define FLAG_UNUSED 0x20u
#define OP_BRK 0x00u
#define OP_JSR 0x20u
#define OP_CLI 0x58u
#define OP_SEI 0x78u
#define OP_PLP 0x28u

#define RAM_IRQ 0x0314u
#define RAM_BRK 0x0316u
#define RAM_NMI 0x0318u
#define HW_NMI 0xFFFAu
#define HW_IRQ 0xFFFEu
#define ROM_IRQ 0xEA31u
#define ROM_IRQ_CURSOR 0xEA34u
#define ROM_IRQ_KEYS 0xEA7Bu
#define ROM_IRQ_ACK 0xEA7Eu
#define ROM_IRQ_EXIT 0xEA81u
#define ROM_KEYS 0xEA87u
#define ROM_BRK 0xFE66u
#define ROM_NMI 0xFE47u
#define ROM_NMI_EXIT 0xFEBCu
#define BASIC_FIRST 0xA000u
#define BASIC_END 0xC000u
#define KERNAL_FIRST 0xE000u

#define IDLE_PC 0x0001u
#define IDLE_CYCLES 3u
#define INTERRUPT_CYCLES 7u
#define ROM_IRQ_ENTRY_CYCLES 29u
#define ROM_NMI_ENTRY_CYCLES 7u
#define ROM_EXIT_CYCLES 22u
#define ROM_ACK_CYCLES 4u
#define RTS_CYCLES 6u

#define VIC_MASK 0x3Fu
#define VIC_CTRL1 0x11u
#define VIC_RASTER 0x12u
#define VIC_FLAGS 0x19u
#define VIC_ENABLE 0x1Au
#define VIC_CTRL1_POWER_ON 0x1Bu
#define VIC_FLAG_RASTER 0x01u
#define VIC_FLAGS_UNUSED 0x70u
#define VIC_ENABLE_UNUSED 0xF0u
#define RASTER_POWER_ON_PAL 0x137u
#define RASTER_POWER_ON_NTSC 0x000u

#define CIA1_FIRST 0xDC00u
#define CIA2_FIRST 0xDD00u
#define CIA2_END 0xDE00u
#define CIA_REG_MASK 0x0Fu
#define CIA_PORT_A 0x00u
#define CIA_PORT_B 0x01u
#define CIA_DDR_A 0x02u
#define CIA_DDR_B 0x03u
#define CIA_TA_LO 0x04u
#define CIA_TA_HI 0x05u
#define CIA_TB_LO 0x06u
#define CIA_TB_HI 0x07u
#define CIA_SERIAL 0x0Cu
#define CIA_ICR 0x0Du
#define CIA_CRA 0x0Eu
#define CIA_CRB 0x0Fu
#define CIA_FLAG_A 0x01u
#define CIA_FLAG_B 0x02u
#define CIA_SOURCES 0x1Fu
#define CR_START 0x01u
#define CR_ONE_SHOT 0x08u
#define CR_FORCE_LOAD 0x10u
#define CRA_COUNTS_CNT 0x20u
#define CRB_INPUT 0x60u
#define CRB_COUNTS_CYCLES 0x00u
#define CRB_COUNTS_CNT 0x20u
#define START_DELAY 2u
#define TIMER_POWER_ON 0xFFFFu
#define CIA1_DDR_A_POWER_ON 0xFFu
#define CIA2_DDR_A_POWER_ON 0x3Fu
#define CIA2_PORT_A_POWER_ON 0x07u

#define IO_FIRST 0xD000u
#define IO_END 0xE000u
#define LONGEST_CODE 3u
#define INTERRUPT_SEEN_BEFORE_END 2u

#define SET 0x80u

static uint32_t timer_advance(rsid_timer* t, uint32_t ticks) {
    uint32_t waited = ticks < t->delay ? ticks : t->delay;
    t->delay = (uint8_t)(t->delay - waited);
    ticks -= waited;
    if (ticks <= t->count) {
        t->count = (uint16_t)(t->count - ticks);
        return 0;
    }
    uint32_t past = ticks - t->count - 1u;
    if (t->ctrl & CR_ONE_SHOT) {
        t->ctrl &= (uint8_t)~CR_START;
        t->count = t->latch;
        return 1;
    }
    uint32_t period = t->latch + 1u;
    t->count = (uint16_t)(t->latch - past % period);
    return 1u + past / period;
}

static void cia_advance(rsid_cia* c, uint32_t cycles) {
    uint32_t under_a = 0;
    if ((c->a.ctrl & (CR_START | CRA_COUNTS_CNT)) == CR_START) {
        under_a = timer_advance(&c->a, cycles);
    }
    uint32_t input = c->b.ctrl & CRB_INPUT;
    uint32_t ticks = input == CRB_COUNTS_CYCLES ? cycles : input == CRB_COUNTS_CNT ? 0u : under_a;
    if (under_a) {
        c->flags |= CIA_FLAG_A;
    }
    if ((c->b.ctrl & CR_START) && ticks && timer_advance(&c->b, ticks)) {
        c->flags |= CIA_FLAG_B;
    }
}

static int cia_asserts(const rsid_cia* c) {
    return (c->flags & c->mask) != 0;
}

static int vic_asserts(const rsid_env* e) {
    return (e->vic_flags & e->vic_mask) != 0;
}

static uint32_t raster(const rsid_env* e, uint32_t cycle) {
    return cycle % e->frame / e->line;
}

static void see_nmi(rsid_env* e) {
    uint8_t now = (uint8_t)cia_asserts(&e->cia[1]);
    if (now && !e->nmi_was) {
        e->nmi_due = 1;
    }
    e->nmi_was = now;
}

static void sync(rsid_env* e, uint32_t cycle) {
    uint32_t cycles = cycle - e->synced;
    if ((int32_t)cycles <= 0) {
        return;
    }
    uint32_t target = e->compare * e->line;
    if (target < e->frame) {
        uint32_t to_compare = (target + e->frame - e->synced % e->frame - 1u) % e->frame + 1u;
        if (cycles >= to_compare) {
            e->vic_flags |= VIC_FLAG_RASTER;
        }
    }
    cia_advance(&e->cia[0], cycles);
    cia_advance(&e->cia[1], cycles);
    e->synced = cycle;
    see_nmi(e);
}

static uint8_t vic_read(const rsid_env* e, uint32_t reg, uint32_t cycle) {
    switch (reg) {
    case VIC_CTRL1:
        return (uint8_t)((e->vic[VIC_CTRL1] & 0x7Fu) | (raster(e, cycle) >> 1 & SET));
    case VIC_RASTER:
        return (uint8_t)raster(e, cycle);
    case VIC_FLAGS:
        return (uint8_t)(e->vic_flags | VIC_FLAGS_UNUSED | (vic_asserts(e) ? SET : 0u));
    case VIC_ENABLE:
        return (uint8_t)(e->vic_mask | VIC_ENABLE_UNUSED);
    default:
        return e->vic[reg];
    }
}

static void vic_write(rsid_env* e, uint32_t reg, uint32_t value, uint32_t cycle) {
    if (reg == VIC_FLAGS) {
        e->vic_flags &= (uint8_t)~value;
        return;
    }
    if (reg == VIC_ENABLE) {
        e->vic_mask = (uint8_t)(value & 0x0Fu);
        return;
    }
    e->vic[reg] = (uint8_t)value;
    uint32_t compare = e->vic[VIC_RASTER] | (e->vic[VIC_CTRL1] & SET) << 1;
    if (compare != e->compare && compare == raster(e, cycle)) {
        e->vic_flags |= VIC_FLAG_RASTER;
    }
    e->compare = compare;
}

static uint8_t port_read(const rsid_cia* c, uint32_t which) {
    return (uint8_t)(c->port[which] | ~c->port[which + CIA_DDR_A]);
}

static uint8_t cia_read(rsid_cia* c, uint32_t reg) {
    uint8_t v;
    switch (reg) {
    case CIA_PORT_A:
    case CIA_PORT_B: return port_read(c, reg);
    case CIA_DDR_A:
    case CIA_DDR_B: return c->port[reg];
    case CIA_TA_LO: return (uint8_t)c->a.count;
    case CIA_TA_HI: return (uint8_t)(c->a.count >> 8);
    case CIA_TB_LO: return (uint8_t)c->b.count;
    case CIA_TB_HI: return (uint8_t)(c->b.count >> 8);
    case CIA_SERIAL: return c->serial;
    case CIA_ICR:
        v = (uint8_t)(c->flags | (cia_asserts(c) ? SET : 0u));
        c->flags = 0;
        return v;
    case CIA_CRA: return c->a.ctrl;
    case CIA_CRB: return c->b.ctrl;
    default: return 0;
    }
}

static void latch_low(rsid_timer* t, uint32_t value) {
    t->latch = (uint16_t)((t->latch & 0xFF00u) | value);
}

static void latch_high(rsid_timer* t, uint32_t value) {
    t->latch = (uint16_t)((t->latch & 0x00FFu) | value << 8);
    if (!(t->ctrl & CR_START)) {
        t->count = t->latch;
    }
}

static void control(rsid_timer* t, uint32_t value) {
    if (value & CR_FORCE_LOAD) {
        t->count = t->latch;
    }
    if ((value & CR_START) && !(t->ctrl & CR_START)) {
        t->delay = START_DELAY;
    }
    t->ctrl = (uint8_t)(value & ~CR_FORCE_LOAD);
}

static void cia_write(rsid_cia* c, uint32_t reg, uint32_t value) {
    switch (reg) {
    case CIA_PORT_A:
    case CIA_PORT_B:
    case CIA_DDR_A:
    case CIA_DDR_B: c->port[reg] = (uint8_t)value; break;
    case CIA_TA_LO: latch_low(&c->a, value); break;
    case CIA_TA_HI: latch_high(&c->a, value); break;
    case CIA_TB_LO: latch_low(&c->b, value); break;
    case CIA_TB_HI: latch_high(&c->b, value); break;
    case CIA_ICR:
        if (value & SET) {
            c->mask |= (uint8_t)(value & CIA_SOURCES);
        } else {
            c->mask &= (uint8_t)~value;
        }
        break;
    case CIA_SERIAL: c->serial = (uint8_t)value; break;
    case CIA_CRA: control(&c->a, value); break;
    case CIA_CRB: control(&c->b, value); break;
    default: break;
    }
}

static rsid_cia* cia_at(rsid_env* e, uint32_t addr) {
    return addr >= CIA1_FIRST && addr < CIA2_END ? &e->cia[addr >= CIA2_FIRST] : NULL;
}

static uint8_t io_read(void* user, uint32_t addr, uint32_t cycle) {
    rsid_env* e = user;
    int w = psid_sid_window(e->h, addr);
    if (w >= 0) {
        return w < 2 && e->shadow[w]
                   ? (uint8_t)sid_shadow_read(e->shadow[w], cycle, addr & PSID_SID_REG_MASK)
                   : 0;
    }
    sync(e, cycle);
    if (addr < PSID_SID_FIRST) {
        return vic_read(e, addr & VIC_MASK, cycle);
    }
    rsid_cia* c = cia_at(e, addr);
    uint8_t v = c ? cia_read(c, addr & CIA_REG_MASK) : 0;
    see_nmi(e);
    return v;
}

static void io_write(void* user, uint32_t addr, uint32_t value, uint32_t cycle) {
    rsid_env* e = user;
    int w = psid_sid_window(e->h, addr);
    if (w >= 0) {
        if (w < 2 && e->shadow[w]) {
            sid_shadow_write(e->shadow[w], cycle, addr & PSID_SID_REG_MASK, value);
        }
        if (w < 2 && e->sink) {
            e->sink(e->sink_ctx, cycle, (uint32_t)w, addr & PSID_SID_REG_MASK, value);
        }
        return;
    }
    sync(e, cycle);
    if (addr < PSID_SID_FIRST) {
        vic_write(e, addr & VIC_MASK, value, cycle);
        return;
    }
    rsid_cia* c = cia_at(e, addr);
    if (c) {
        cia_write(c, addr & CIA_REG_MASK, value);
        see_nmi(e);
    }
}

static uint16_t word(const uint8_t* mem, uint32_t addr) {
    return (uint16_t)(mem[addr] | mem[addr + 1u] << 8);
}

static void set_word(uint8_t* mem, uint32_t addr, uint32_t value) {
    mem[addr] = (uint8_t)value;
    mem[addr + 1u] = (uint8_t)(value >> 8);
}

static void push(cpu6502* c, uint32_t v) {
    c->mem[STACK | c->s] = (uint8_t)v;
    c->s--;
}

static uint8_t pull(cpu6502* c) {
    c->s++;
    return c->mem[STACK | c->s];
}

static int kernal_on(const cpu6502* c) {
    return (c->mem[1] & PORT_HIRAM) != 0;
}

static void enter(cpu6502* c, uint32_t b_flag) {
    push(c, c->pc >> 8);
    push(c, c->pc);
    push(c, (c->p & ~FLAG_B) | FLAG_UNUSED | b_flag);
    c->p |= FLAG_I;
    c->cycles += INTERRUPT_CYCLES;
}

static void kernal_irq_entry(cpu6502* c, uint32_t b_flag) {
    push(c, c->a);
    push(c, c->x);
    push(c, c->y);
    c->a = (uint8_t)b_flag;
    c->x = c->s;
    c->pc = word(c->mem, b_flag ? RAM_BRK : RAM_IRQ);
    c->cycles += ROM_IRQ_ENTRY_CYCLES;
}

static void irq(cpu6502* c, uint32_t b_flag) {
    enter(c, b_flag);
    if (kernal_on(c)) {
        kernal_irq_entry(c, b_flag);
    } else {
        c->pc = word(c->mem, HW_IRQ);
    }
}

static void nmi(cpu6502* c) {
    enter(c, 0);
    if (kernal_on(c)) {
        c->pc = word(c->mem, RAM_NMI);
        c->cycles += ROM_NMI_ENTRY_CYCLES;
    } else {
        c->pc = word(c->mem, HW_NMI);
    }
}

static void return_from_interrupt(cpu6502* c) {
    c->p = pull(c);
    c->pc = pull(c);
    c->pc |= (uint16_t)(pull(c) << 8);
}

static void return_from_subroutine(cpu6502* c) {
    c->pc = pull(c);
    c->pc |= (uint16_t)(pull(c) << 8);
    c->pc++;
    c->cycles += RTS_CYCLES;
}

static void kernal_exit(cpu6502* c) {
    c->y = pull(c);
    c->x = pull(c);
    c->a = pull(c);
    return_from_interrupt(c);
    c->cycles += ROM_EXIT_CYCLES;
}

static void tick_the_jiffy_clock(uint8_t* mem) {
    for (uint32_t i = 0; i < JIFFY_BYTES && ++mem[JIFFY_LOW - i] == 0u; i++) {
    }
}

static int stop(rsid_env* e, int why) {
    e->stop = (uint8_t)why;
    e->stop_pc = e->cpu.pc;
    return why;
}

static int in_rom(const cpu6502* c) {
    uint32_t bank = c->mem[1];
    return (kernal_on(c) && c->pc >= KERNAL_FIRST) ||
           ((bank & PORT_LORAM) && (bank & PORT_HIRAM) && c->pc >= BASIC_FIRST &&
            c->pc < BASIC_END);
}

static int rom_call(rsid_env* e) {
    cpu6502* c = &e->cpu;
    switch (c->pc) {
    case ROM_IRQ:
        tick_the_jiffy_clock(c->mem);
        __attribute__((fallthrough));
    case ROM_IRQ_CURSOR:
    case ROM_IRQ_KEYS:
    case ROM_IRQ_ACK:
        c->cycles += ROM_ACK_CYCLES;
        sync(e, c->cycles);
        (void)cia_read(&e->cia[0], CIA_ICR);
        kernal_exit(c);
        return RSID_RUN_OK;
    case ROM_IRQ_EXIT:
    case ROM_NMI_EXIT:
        kernal_exit(c);
        return RSID_RUN_OK;
    case ROM_KEYS:
        return_from_subroutine(c);
        return RSID_RUN_OK;
    case ROM_NMI:
        sync(e, c->cycles);
        e->cia[1].mask = 0;
        e->cia[1].flags = 0;
        see_nmi(e);
        return_from_interrupt(c);
        return RSID_RUN_OK;
    default:
        return stop(e, RSID_RUN_ROM);
    }
}

static int in_io(const cpu6502* c) {
    return c->pc >= IO_FIRST && c->pc < IO_END && (c->mem[1] & PORT_CHAREN) &&
           (c->mem[1] & (PORT_LORAM | PORT_HIRAM));
}

static int three_bytes_long(uint32_t opcode) {
    uint32_t low = opcode & 0x1Fu;
    return opcode == OP_JSR || low == 0x19u || low == 0x1Bu || (low & 0x0Cu) == 0x0Cu;
}

static int run_from_io(rsid_env* e) {
    cpu6502* c = &e->cpu;
    uint8_t* code = &c->mem[c->pc];
    uint8_t ram[LONGEST_CODE];
    memcpy(ram, code, sizeof ram);
    uint32_t pc = c->pc;
    code[0] = io_read(e, pc, c->cycles);
    code[1] = io_read(e, pc + 1u, c->cycles + 1u);
    if (three_bytes_long(code[0])) {
        code[2] = io_read(e, pc + 2u, c->cycles + 2u);
    }
    int r = cpu6502_run(c, c->cycles + 1u, 0);
    memcpy(code, ram, sizeof ram);
    return r == CPU6502_JAM ? stop(e, RSID_RUN_JAM) : RSID_RUN_OK;
}

static int step(rsid_env* e) {
    cpu6502* c = &e->cpu;
    if (c->pc == IDLE_PC) {
        c->cycles += IDLE_CYCLES;
        return RSID_RUN_OK;
    }
    if (in_rom(c)) {
        return rom_call(e);
    }
    if (in_io(c)) {
        return run_from_io(e);
    }
    if (c->mem[c->pc] == OP_BRK) {
        if (kernal_on(c) && word(c->mem, RAM_BRK) == ROM_BRK) {
            return stop(e, RSID_RUN_BRK);
        }
        c->pc = (uint16_t)(c->pc + 2u);
        irq(c, FLAG_B);
        return RSID_RUN_OK;
    }
    return cpu6502_run(c, c->cycles + 1u, 0) == CPU6502_JAM ? stop(e, RSID_RUN_JAM) : RSID_RUN_OK;
}

static int takes_effect_late(uint32_t opcode) {
    return opcode == OP_CLI || opcode == OP_SEI || opcode == OP_PLP;
}

int rsid_env_run(rsid_env* e, uint32_t until) {
    cpu6502* c = &e->cpu;
    while (!e->stop && (int32_t)(until - c->cycles) > 0) {
        uint32_t masked = c->p & FLAG_I;
        int late = takes_effect_late(c->mem[c->pc]);
        if (step(e) != RSID_RUN_OK) {
            break;
        }
        sync(e, c->cycles - INTERRUPT_SEEN_BEFORE_END);
        if (!late) {
            masked = c->p & FLAG_I;
        }
        if (e->nmi_due) {
            e->nmi_due = 0;
            nmi(c);
        } else if (!masked && (cia_asserts(&e->cia[0]) || vic_asserts(e))) {
            irq(c, 0);
        }
    }
    return e->stop;
}

static void cia_power_on(rsid_cia* c) {
    c->a.latch = c->a.count = TIMER_POWER_ON;
    c->b.latch = c->b.count = TIMER_POWER_ON;
}

void rsid_env_load(rsid_env* e, uint8_t* mem, const psid_header* h, const uint8_t* file) {
    int ntsc = h->clock == 2u;
    memset(mem, 0, MEM_SIZE);
    memset(e, 0, sizeof *e);
    e->h = h;
    e->clock = ntsc ? PSID_CLOCK_NTSC : PSID_CLOCK_PAL;
    e->frame = ntsc ? PSID_FRAME_NTSC : PSID_FRAME_PAL;
    e->line = ntsc ? PSID_LINE_NTSC : PSID_LINE_PAL;
    e->cpu.mem = mem;
    e->cpu.rd = io_read;
    e->cpu.wr = io_write;
    e->cpu.user = e;
    e->cpu.io = 1;
    cpu6502_reset_regs(&e->cpu);
    e->cpu.p &= (uint8_t)~FLAG_I;
    mem[0] = PORT_DDR_POWER_ON;
    mem[1] = PORT_POWER_ON;
    mem[VIDEO_STANDARD] = (uint8_t)!ntsc;
    set_word(mem, RAM_IRQ, ROM_IRQ);
    set_word(mem, RAM_BRK, ROM_BRK);
    set_word(mem, RAM_NMI, ROM_NMI);
    e->compare = ntsc ? RASTER_POWER_ON_NTSC : RASTER_POWER_ON_PAL;
    e->vic[VIC_CTRL1] = (uint8_t)(VIC_CTRL1_POWER_ON | (e->compare >> 1 & SET));
    e->vic[VIC_RASTER] = (uint8_t)e->compare;
    cia_power_on(&e->cia[0]);
    cia_power_on(&e->cia[1]);
    e->cia[0].port[CIA_DDR_A] = CIA1_DDR_A_POWER_ON;
    e->cia[0].port[CIA_PORT_A] = 0xFFu;
    e->cia[1].port[CIA_DDR_A] = CIA2_DDR_A_POWER_ON;
    e->cia[1].port[CIA_PORT_A] = CIA2_PORT_A_POWER_ON;
    e->cia[0].a.latch = e->cia[0].a.count = ntsc ? PSID_LATCH_NTSC : PSID_LATCH_PAL;
    e->cia[0].a.ctrl = CR_START;
    e->cia[0].mask = CIA_FLAG_A;
    memcpy(mem + h->load, file + h->data_off, h->data_len);
}

int rsid_env_start(rsid_env* e, uint32_t song) {
    if (song == 0u) {
        song = e->h->start;
    }
    if (song < 1u || song > e->h->songs) {
        return -1;
    }
    push(&e->cpu, 0);
    push(&e->cpu, 0);
    e->cpu.a = (uint8_t)(song - 1u);
    e->cpu.pc = e->h->init;
    return 0;
}
