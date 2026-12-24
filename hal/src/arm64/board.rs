// XPARQ OS - ARM64 board constants (Gate 1.5, unit A1)
//
// Single home for the hardcoded QEMU `virt` machine addresses the ARM64
// early-boot path relies on. These are QEMU virt values, NOT a general
// ARM64 platform description: there is no DTB parser yet, so nothing here
// is discovered at runtime. When DTB parsing lands (later unit), these
// constants become the fallback/expected values to validate against, and
// real hardware must not be claimed from them.

/// Start of QEMU virt RAM. Note: with `-kernel <ELF>` QEMU enters the
/// kernel with x0 = 0 (verified 2026-12-24, unit A1) — the DTB-in-x0
/// contract belongs to the Linux arm64 Image boot protocol, which this
/// kernel does not use yet. Do not assume a DTB pointer until that unit.
pub const RAM_BASE: usize = 0x4000_0000;

/// Kernel load address (see kernel/linker-aarch64.ld). Offset 512 KiB
/// above the RAM base, leaving the first 512 KiB free for a DTB if/when
/// the boot protocol switches to the Linux arm64 Image format.
pub const KERNEL_LOAD_ADDR: usize = 0x4008_0000;

/// PL011 UART0 base on QEMU virt (the `-nographic` serial console).
pub const PL011_UART0_BASE: usize = 0x0900_0000;
