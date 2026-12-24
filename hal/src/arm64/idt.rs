// XPARQ OS - ARM64 interrupt-vector surface (STUB, Gate 1.5 compile-gap)
//
// AArch64 has no IDT; exceptions go through VBAR_EL1 and IRQs through the
// GIC. Neither is implemented yet. This module only keeps the handler
// registry shape the kernel registers into, so registration calls compile
// and are recorded; no vector table is installed and no handler will ever
// be invoked by hardware until the VBAR/GIC work lands.

pub type IrqHandler = fn();

pub static IRQ_HANDLERS: spin::Mutex<[Option<IrqHandler>; 256]> =
    spin::Mutex::new([None; 256]);

/// Records the handler for `vector`; nothing dispatches to it yet (stub).
pub fn register_irq_handler(vector: u8, handler: IrqHandler) {
    IRQ_HANDLERS.lock()[vector as usize] = Some(handler);
}

/// Stub: no VBAR_EL1 vector table is installed yet.
pub fn init() {}

/// Stub: no ARM64 console backend yet, so the value is dropped. (The x86_64
/// version prints hex to serial for double-fault diagnostics.)
pub extern "C" fn df_print_hex(_val: u64) {}
