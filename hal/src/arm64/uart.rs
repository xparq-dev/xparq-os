// XPARQ OS - ARM64 PL011 UART, early-boot transmit only (Gate 1.5, unit A1)
//
// Minimal polled TX driver for the QEMU virt PL011 UART0 (address in
// board.rs). This is the ARM64 early console for boot markers; it is not
// a general serial driver: no RX, no interrupts, no baud-rate discovery
// from DTB. QEMU's PL011 accepts writes once enabled; on real hardware
// the clock/baud setup would need board data we do not parse yet.

use super::board::PL011_UART0_BASE;

// PL011 register offsets (ARM DDI 0183).
const DR: usize = 0x00; // Data register
const FR: usize = 0x18; // Flag register
const IBRD: usize = 0x24; // Integer baud-rate divisor
const FBRD: usize = 0x28; // Fractional baud-rate divisor
const LCRH: usize = 0x2c; // Line control
const CR: usize = 0x30; // Control register

const FR_TXFF: u32 = 1 << 5; // Transmit FIFO full
const LCRH_WLEN_8: u32 = 0b11 << 5; // 8-bit words
const LCRH_FEN: u32 = 1 << 4; // FIFO enable
const CR_UARTEN: u32 = 1 << 0;
const CR_TXE: u32 = 1 << 8;

#[inline(always)]
fn write_reg(offset: usize, value: u32) {
    // SAFETY: PL011_UART0_BASE is the QEMU virt PL011 MMIO base (board.rs)
    // and every offset used here is a documented PL011 register within
    // that device window. The early-boot path runs with the MMU off, so
    // the physical address is directly accessible; volatile access keeps
    // the compiler from eliding or reordering device writes.
    unsafe {
        core::ptr::write_volatile((PL011_UART0_BASE + offset) as *mut u32, value);
    }
}

#[inline(always)]
fn read_reg(offset: usize) -> u32 {
    // SAFETY: same device window and MMU-off reasoning as write_reg;
    // volatile read so flag polling observes live hardware state.
    unsafe { core::ptr::read_volatile((PL011_UART0_BASE + offset) as *const u32) }
}

/// Enable the PL011 for 8N1 polled transmit.
///
/// Baud divisors assume QEMU virt's 24 MHz UART clock for 115200 baud
/// (IBRD=13, FBRD=1); QEMU does not throttle the virtual serial line, so
/// this only needs to be a sane, non-zero configuration.
pub fn init() {
    write_reg(CR, 0); // disable while configuring
    write_reg(IBRD, 13);
    write_reg(FBRD, 1);
    write_reg(LCRH, LCRH_WLEN_8 | LCRH_FEN);
    write_reg(CR, CR_UARTEN | CR_TXE);
}

/// Write one byte, spinning while the transmit FIFO is full.
pub fn write_byte(byte: u8) {
    while read_reg(FR) & FR_TXFF != 0 {
        core::hint::spin_loop();
    }
    write_reg(DR, byte as u32);
}

/// Write a byte string; `\n` is expanded to `\r\n` for serial terminals.
pub fn write_bytes(bytes: &[u8]) {
    for &byte in bytes {
        if byte == b'\n' {
            write_byte(b'\r');
        }
        write_byte(byte);
    }
}

/// Write `value` as `0x` followed by 16 lowercase hex digits.
pub fn write_hex_u64(value: u64) {
    write_bytes(b"0x");
    let mut shift = 60;
    loop {
        let nibble = ((value >> shift) & 0xf) as u8;
        let digit = if nibble < 10 {
            b'0' + nibble
        } else {
            b'a' + (nibble - 10)
        };
        write_byte(digit);
        if shift == 0 {
            break;
        }
        shift -= 4;
    }
}

/// Write `value` as a single decimal digit (callers pass CurrentEL, 0..=3).
pub fn write_digit(value: u64) {
    write_byte(b'0' + (value & 0xf) as u8);
}
