// XPARQ OS - ARM64 interrupt-controller surface (STUB, Gate 1.5 compile-gap)
//
// AArch64 platforms use a GIC, not a Local APIC, and the architected timer
// instead of the LAPIC timer. None of that is implemented yet. This module
// mirrors the x86_64 `apic` API shape with safe no-ops so shared kernel code
// compiles; `LOCAL_APIC` stays `None` and `sleep_ms` does not actually wait
// (there is no tick source to wait on, and busy-waiting on a counter that
// never advances would hang).

use spin::Mutex;

/// Software tick counter, advanced only if `timer_handler` is called.
pub static TICKS: Mutex<u64> = Mutex::new(0);

pub const RESCHED_IPI_VECTOR: u8 = 33;
pub const WAKE_IPI_VECTOR: u8 = 34;

/// Stub handle: carries no hardware state.
#[derive(Debug, Clone, Copy)]
pub struct LocalApic {
    _address: u64,
}

impl LocalApic {
    /// Stub: does not program any interrupt controller.
    pub fn init(address: u64) -> Self {
        Self { _address: address }
    }

    /// Stub: always reports CPU 0 (no MPIDR read yet).
    pub fn id(&self) -> u32 {
        0
    }

    /// Stub: no GIC EOI is issued.
    pub fn eoi(&self) {}

    /// Stub: no architected-timer setup yet.
    pub fn init_timer(&self) {}

    /// Stub: no IPI is sent (future: GIC SGI).
    pub fn send_ipi(&self, _target_apic_id: u32, _vector: u8) {}
}

/// Advances the software tick counter; no hardware EOI exists yet.
pub fn timer_handler() {
    *TICKS.lock() += 1;
}

pub fn get_ticks() -> u64 {
    *TICKS.lock()
}

/// Stub: returns immediately instead of waiting — there is no ARM64 tick
/// source yet, so a real wait would hang forever.
pub fn sleep_ms(_ms: u64) {}

/// Always `None` on ARM64 until a GIC driver exists.
pub static mut LOCAL_APIC: Option<LocalApic> = None;
