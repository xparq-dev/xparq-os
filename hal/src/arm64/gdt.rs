// XPARQ OS - ARM64 descriptor-table surface (STUB, Gate 1.5 compile-gap)
//
// AArch64 has no GDT/TSS; privilege transitions use exception levels and
// SP_EL0/SP_EL1. Nothing here touches hardware: `init` is a no-op and
// `set_kernel_stack` only records the value the kernel asked for, so a later
// real implementation (SP_EL1 / exception-entry stack switch) can use it.

use spin::Mutex;

static KERNEL_STACK: Mutex<u64> = Mutex::new(0);

/// Stub: no descriptor table exists to load on AArch64.
pub fn init() {}

/// Records the requested kernel stack top; does not switch any stack (stub).
pub fn set_kernel_stack(rsp: u64) {
    *KERNEL_STACK.lock() = rsp;
}
