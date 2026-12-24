// XPARQ OS - ARM64 syscall-entry surface (STUB, Gate 1.5 compile-gap)
//
// AArch64 syscalls enter via `svc` and the VBAR_EL1 synchronous-exception
// vector, not MSRs. That path is not implemented: `init` only records the
// handler address the kernel passes and programs nothing, so no user-space
// syscall can reach the kernel on ARM64 yet.

use spin::Mutex;

pub struct SyscallManager {
    handler_addr: u64,
}

pub static SYSCALL_MANAGER: Mutex<SyscallManager> =
    Mutex::new(SyscallManager { handler_addr: 0 });

impl SyscallManager {
    /// Stub: records `handler_addr`; does not install any entry vector.
    pub fn init(&mut self, handler_addr: u64) {
        self.handler_addr = handler_addr;
    }
}
