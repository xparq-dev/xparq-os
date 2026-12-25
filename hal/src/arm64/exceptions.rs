// XPARQ OS - ARM64 exception vectors / VBAR_EL1 (Gate 1.5, unit A2)
//
// Scope proven here, and nothing more: a 16-entry EL1 vector table is
// installed in VBAR_EL1 during early boot, a deliberately triggered
// synchronous exception (`brk`) vectors through it, the handler reports
// ESR_EL1/EC/ELR over the PL011, skips the `brk`, and returns via
// `eret`. Unexpected exceptions print a diagnostic and park instead of
// fault-looping or hanging silently. There is still no GIC, timer,
// MMU, or EL0; DAIF stays fully masked, so IRQ/FIQ entries exist in
// the table but cannot fire yet (unit A3 brings up the GIC).
//
// Why `brk` and not `svc`: `svc` is the EL0 -> EL1 syscall entry; from
// EL1 it targets EL2, which this kernel does not run. `brk` from EL1
// is a synchronous exception taken to EL1 itself (EC = 0x3C, "BRK
// instruction execution in AArch64 state"), which is exactly the path
// VBAR_EL1 installation needs to prove.
//
// Why hand-written asm instead of the `aarch64-cpu` crate: the crate is
// only reachable through the currently-broken `arm64` Cargo feature,
// and a target-cfg dependency would still add a lockfile/dependency
// surface to prove three system-register accesses (VBAR_EL1, ESR_EL1,
// ELR_EL1) and one vector table. Hand asm is the smallest provable
// step and keeps the trusted code auditable in one file; the trade-off
// is manual register/EC constants with no typed API, so every constant
// below is named and sourced. Revisit when GIC/timer/MMU bring-up
// needs many more system registers.
//
// Vector layout (ARM ARM, EL1 vector table): four groups of four
// 128-byte entries, table 2048-byte aligned:
//   0..=3   Current EL, SP_EL0  (sync, IRQ, FIQ, SError)
//   4..=7   Current EL, SP_ELx  (sync, IRQ, FIQ, SError)
//   8..=11  Lower EL, AArch64   (sync, IRQ, FIQ, SError)
//   12..=15 Lower EL, AArch32   (sync, IRQ, FIQ, SError)
// Early boot runs at EL1 with SP_EL1, so the deliberate `brk` is
// expected at entry 4 (entry 0 accepted too, in case SPSel differs).

use super::uart;

/// EC value for a `brk` taken from AArch64 state (ESR_EL1.EC = 0b111100).
const EC_BRK_AARCH64: u64 = 0x3c;

// SAFETY: this global asm defines only the vector table and the common
// entry trampoline. Each 128-byte entry allocates the 272-byte frame,
// saves the original x0/x1 before loading the vector index into x0, and
// branches to the common path, which saves x2..x30 plus ELR_EL1/
// SPSR_EL1 on the current (EL1) stack, calls the Rust handler with
// (vector, esr, elr, spsr), and — only when the handler reports the
// expected `brk` — advances ELR_EL1 past the 4-byte `brk`, restores
// every saved register (including original x0), and `eret`s. The
// handler parks internally on unexpected exceptions, so the trampoline
// never returns into a faulting instruction. No other memory is
// touched; the 272-byte frame fits the 64 KiB boot stack
// (kernel/linker-aarch64.ld).
core::arch::global_asm!(
    r#"
    .section .text.vectors, "ax"
    .balign 2048
    .global xparq_exception_vectors
xparq_exception_vectors:
    .macro XPARQ_VECTOR idx
    sub sp, sp, #272
    stp x0, x1, [sp, #0]
    mov x0, #\idx
    b xparq_exception_common
    .balign 128
    .endm
    XPARQ_VECTOR 0
    XPARQ_VECTOR 1
    XPARQ_VECTOR 2
    XPARQ_VECTOR 3
    XPARQ_VECTOR 4
    XPARQ_VECTOR 5
    XPARQ_VECTOR 6
    XPARQ_VECTOR 7
    XPARQ_VECTOR 8
    XPARQ_VECTOR 9
    XPARQ_VECTOR 10
    XPARQ_VECTOR 11
    XPARQ_VECTOR 12
    XPARQ_VECTOR 13
    XPARQ_VECTOR 14
    XPARQ_VECTOR 15

xparq_exception_common:
    // Frame (272 bytes) and original x0/x1 were already saved by the
    // vector entry stub; x0 currently holds the vector index.
    stp x2, x3, [sp, #16]
    stp x4, x5, [sp, #32]
    stp x6, x7, [sp, #48]
    stp x8, x9, [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    str x30, [sp, #240]
    mrs x1, elr_el1
    mrs x2, spsr_el1
    stp x1, x2, [sp, #256]
    // Handler args: x0 = vector index (set by the entry, still live),
    // x1 = ESR_EL1, x2 = ELR_EL1, x3 = SPSR_EL1.
    mrs x1, esr_el1
    mrs x2, elr_el1
    mrs x3, spsr_el1
    bl xparq_exception_handler
    cbz x0, 1f
    // Expected `brk`: skip it (4 bytes) and return to the caller.
    ldp x1, x2, [sp, #256]
    add x1, x1, #4
    msr elr_el1, x1
    msr spsr_el1, x2
    ldp x0, x1, [sp, #0]
    ldp x2, x3, [sp, #16]
    ldp x4, x5, [sp, #32]
    ldp x6, x7, [sp, #48]
    ldp x8, x9, [sp, #64]
    ldp x10, x11, [sp, #80]
    ldp x12, x13, [sp, #96]
    ldp x14, x15, [sp, #112]
    ldp x16, x17, [sp, #128]
    ldp x18, x19, [sp, #144]
    ldp x20, x21, [sp, #160]
    ldp x22, x23, [sp, #176]
    ldp x24, x25, [sp, #192]
    ldp x26, x27, [sp, #208]
    ldp x28, x29, [sp, #224]
    ldr x30, [sp, #240]
    add sp, sp, #272
    eret
1:
    // Handler refused the exception (it normally parks itself first);
    // park here rather than eret into the faulting instruction.
    wfi
    b 1b
    "#
);

extern "C" {
    /// Base of the vector table defined by the global asm above.
    static xparq_exception_vectors: u8;
}

/// Install the vector table in VBAR_EL1.
///
/// Must run before any exception can be taken deliberately; DAIF is
/// already fully masked by `_start`, and synchronous exceptions are
/// not maskable, so this is the first safe point in early boot.
pub fn install() {
    // Taking the address of the extern table symbol is safe; the
    // alignment is asserted at runtime so a layout regression parks
    // with a diagnostic instead of vectoring into garbage.
    let table = core::ptr::addr_of!(xparq_exception_vectors) as u64;
    if table & 0x7ff != 0 {
        uart::write_bytes(b"XPARQ_ARM:VBAR_MISALIGNED table=");
        uart::write_hex_u64(table);
        uart::write_bytes(b"\n");
        park();
    }
    // SAFETY: writing VBAR_EL1 with the aligned table address and
    // executing `isb` is the architected way to install EL1 vectors;
    // we run at EL1 (printed in the BOOT_OK marker) with DAIF masked,
    // so no interrupt can vector through a half-installed table.
    unsafe {
        core::arch::asm!(
            "msr vbar_el1, {table}",
            "isb",
            table = in(reg) table,
            options(nomem, nostack, preserves_flags)
        );
    }
}

/// Deliberately take a synchronous exception (`brk`) to prove VBAR_EL1.
///
/// Returns only if the handler recognised the `brk` (EC = 0x3C at the
/// current-EL synchronous entry), printed VBAR_OK, and `eret` skipped
/// the instruction; any other outcome parks in the handler.
pub fn trigger_brk() {
    // SAFETY: `brk` with an arbitrary immediate is architected to take
    // a synchronous exception to EL1 with EC = 0x3C and ELR_EL1
    // pointing at the `brk`; the installed handler prints VBAR_OK and
    // returns past it, or parks with a diagnostic. No memory operand
    // is involved, but the exception path uses the EL1 stack, so no
    // `nostack`/`nomem` options are claimed.
    unsafe {
        core::arch::asm!("brk #0x5842");
    }
}

/// Rust side of the vector trampoline; see the global-asm SAFETY note.
///
/// Returns 1 only for the expected deliberate `brk` (current-EL
/// synchronous entry 0 or 4, EC = 0x3C), after printing VBAR_OK with
/// the observed EC/ESR/ELR. Anything else is unexpected at this stage:
/// print a diagnostic and park — never return into the fault, never
/// print in a loop.
#[no_mangle]
extern "C" fn xparq_exception_handler(vector: u64, esr: u64, elr: u64, spsr: u64) -> u64 {
    let ec = (esr >> 26) & 0x3f;
    if (vector == 0 || vector == 4) && ec == EC_BRK_AARCH64 {
        uart::write_bytes(b"XPARQ_ARM:VBAR_OK ec=");
        write_hex_u8(ec as u8);
        uart::write_bytes(b" esr=");
        uart::write_hex_u64(esr);
        uart::write_bytes(b" elr=");
        uart::write_hex_u64(elr);
        uart::write_bytes(b" vector=");
        write_decimal(vector);
        uart::write_bytes(b"\n");
        1
    } else {
        uart::write_bytes(b"XPARQ_ARM:EXCEPTION vector=");
        write_decimal(vector);
        uart::write_bytes(b" ec=");
        write_hex_u8(ec as u8);
        uart::write_bytes(b" esr=");
        uart::write_hex_u64(esr);
        uart::write_bytes(b" elr=");
        uart::write_hex_u64(elr);
        uart::write_bytes(b" spsr=");
        uart::write_hex_u64(spsr);
        uart::write_bytes(b"\n");
        park();
    }
}

/// Write `value` as `0x` plus two lowercase hex digits (EC is 6 bits).
fn write_hex_u8(value: u8) {
    uart::write_bytes(b"0x");
    for shift in [4u8, 0] {
        let nibble = (value >> shift) & 0xf;
        uart::write_byte(if nibble < 10 {
            b'0' + nibble
        } else {
            b'a' + (nibble - 10)
        });
    }
}

/// Write a small value (vector index, 0..=15) in decimal.
fn write_decimal(value: u64) {
    if value >= 10 {
        uart::write_byte(b'0' + (value / 10) as u8);
    }
    uart::write_byte(b'0' + (value % 10) as u8);
}

/// Park forever; DAIF is masked, so `wfi` never wakes spuriously here.
fn park() -> ! {
    loop {
        // SAFETY: `wfi` is a hint instruction with no operands; with
        // DAIF masked it simply parks the core.
        unsafe {
            core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
        }
    }
}
