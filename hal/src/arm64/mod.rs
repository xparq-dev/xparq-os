// XPARQ OS - ARM64 HAL
//
// Gate 1.5 compile-gap status: this module mirrors the x86_64 HAL surface
// (same module/static names) so the kernel type-checks for
// aarch64-unknown-none, but every device-facing piece is a clearly-marked
// stub — no GIC, architected timer, VBAR vectors, translation tables,
// framebuffer, input, storage, or NIC driver exists yet, and ARM64 does
// not boot. `init_arch_specific` therefore reports `Unsupported` instead of
// pretending the platform came up; the kernel's HAL-init failure path is
// the honest outcome until real drivers land.

use crate::HalError;
use spin::Mutex;

pub mod acpi;
pub mod apic;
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

/// Stub: ARM64 platform init is not implemented (no GIC/timer/VBAR/MMU or
/// device drivers), so this fails honestly rather than reporting success.
pub fn init_arch_specific() -> Result<(), HalError> {
    Err(HalError::Unsupported)
}
