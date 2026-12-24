// XPARQ OS - ARM64 ACPI surface (STUB, Gate 1.5 compile-gap)
//
// No ACPI (or device-tree) parsing exists on ARM64 yet. `ACPI_STATE` is
// permanently uninitialized with no MADT, so kernel code that checks
// `initialized` before using topology data correctly takes its no-data path.

use arrayvec::ArrayVec;

/// MADT Local-APIC entry shape, kept so shared kernel code that iterates
/// `madt.lapics` type-checks. Never populated on ARM64 (stub).
#[derive(Debug, Clone, Copy)]
pub struct MadtEntryLapic {
    pub type_: u8,
    pub length: u8,
    pub processor_id: u8,
    pub apic_id: u8,
    pub flags: u32,
}

/// Parsed-MADT shape; always empty on ARM64 (stub).
#[derive(Debug, Clone, Default)]
pub struct MadtInfo {
    pub local_apic_address: u32,
    pub lapics: ArrayVec<MadtEntryLapic, 32>,
}

#[derive(Debug, Clone, Default)]
pub struct AcpiState {
    pub initialized: bool,
    pub madt: Option<MadtInfo>,
    pub pm1a_control_block: Option<u32>,
}

impl AcpiState {
    const fn new() -> Self {
        Self {
            initialized: false,
            madt: None,
            pm1a_control_block: None,
        }
    }
}

pub static mut ACPI_STATE: AcpiState = AcpiState::new();

/// Stub: no firmware tables are parsed; reports failure honestly.
pub fn init() -> Result<(), ()> {
    Err(())
}
