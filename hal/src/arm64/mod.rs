// XPARQ OS - ARM64 HAL
//
// Gate 1.5 status (units A1+A2): this module mirrors the x86_64 HAL
// surface (same module/static names) so the kernel type-checks for
// aarch64-unknown-none. The only real device code is the early-boot
// PL011 transmit path (`board` + `uart`) and the EL1 exception vectors
// (`exceptions`: VBAR_EL1 + deliberate `brk` proof), which prove the
// ARM64 boot-smoke and VBAR markers on QEMU virt. Everything else is a
// clearly-marked stub — no GIC, architected timer, translation tables,
// framebuffer, input, storage, or NIC driver exists yet.
// `init_arch_specific` therefore still reports `Unsupported` instead of
// pretending the platform came up; the ARM64 early-boot path parks after
// its marker and never reaches `kernel_main` until real drivers land.

use crate::HalError;
use spin::Mutex;

pub mod acpi;
pub mod apic;
pub mod board;
pub mod exceptions;
pub mod uart;
pub mod display;
pub mod e1000;
pub mod gdt;
pub mod idt;
pub mod keyboard;
pub mod mouse;
pub mod paging;
pub mod storage;
pub mod syscall;

use display::ArchDisplay;
use keyboard::Ps2Keyboard;
use mouse::Ps2Mouse;
use storage::Arm64StorageDriver;

/// Static display driver instance (always `None`: stub, no framebuffer).
pub static DISPLAY: Mutex<Option<ArchDisplay>> = Mutex::new(None);

/// Static keyboard driver instance (stub: callback stored, never fires).
pub static PS2_KEYBOARD: Mutex<Ps2Keyboard> = Mutex::new(Ps2Keyboard::new());

/// Static mouse driver instance (stub: callback stored, never fires).
pub static PS2_MOUSE: Mutex<Ps2Mouse> = Mutex::new(Ps2Mouse::new());

/// Static storage driver instance (always `None`: stub, no block device).
pub static STORAGE: Mutex<Option<Arm64StorageDriver>> = Mutex::new(None);

/// Stub: no input events can arrive on ARM64 yet, so this is never ready.
pub fn gate1_input_ready() -> bool {
    false
}

/// Stub: ARM64 platform init is not implemented (no GIC/timer/MMU or
/// device drivers), so this fails honestly rather than reporting success.
pub fn init_arch_specific() -> Result<(), HalError> {
    Err(HalError::Unsupported)
}
