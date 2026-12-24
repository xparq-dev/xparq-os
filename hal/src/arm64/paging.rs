// XPARQ OS - ARM64 paging surface (STUB, Gate 1.5 compile-gap)
//
// This mirrors the x86_64 `paging` API shape so the kernel type-checks on
// aarch64. It is NOT an AArch64 translation-table implementation:
// - `PageTableFlags` keeps the kernel-internal flag names/values the mapper
//   already uses; these are not AArch64 descriptor bits.
// - In-memory table entries can be built/inspected, but nothing is installed
//   in TTBR0/TTBR1, no MAIR/TCR/SCTLR setup happens, and the TLB is untouched.
// - `get_cr3` returns 0 (no current table) and `set_cr3` is a no-op.
// Real work for ARM64 boot: 4K-granule L0-L3 descriptors, TTBR/TCR/MAIR
// setup, and TLBI invalidation.

use bitflags::bitflags;

bitflags! {
    /// Kernel-internal page flags (same names/values as the x86_64 HAL so
    /// shared kernel code compiles unchanged; NOT AArch64 descriptor bits).
    #[derive(Clone, Copy)]
    pub struct PageTableFlags: u64 {
        const PRESENT =         1 << 0;
        const WRITABLE =        1 << 1;
        const USER_ACCESSIBLE = 1 << 2;
        const WRITE_THROUGH =   1 << 3;
        const NO_CACHE =        1 << 4;
        const ACCESSED =        1 << 5;
        const DIRTY =           1 << 6;
        const HUGE_PAGE =       1 << 7;
        const GLOBAL =          1 << 8;
        const NO_EXECUTE =      1 << 63;
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    pub const fn new() -> Self {
        Self(0)
    }

    pub fn set_addr(&mut self, addr: u64, flags: PageTableFlags) {
        debug_assert!(addr & 0xFFF == 0);
        self.0 = addr | flags.bits();
    }

    pub fn addr(&self) -> u64 {
        self.0 & 0x000F_FFFF_FFFF_F000
    }

    pub fn flags(&self) -> PageTableFlags {
        PageTableFlags::from_bits_truncate(self.0)
    }

    pub fn is_unused(&self) -> bool {
        self.0 == 0
    }
}

/// A page table of 512 entries (in-memory only on ARM64 for now; see header).
#[repr(align(4096))]
#[derive(Debug, Clone, Copy)]
pub struct PageTable {
    pub entries: [PageTableEntry; 512],
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            entries: [PageTableEntry::new(); 512],
        }
    }
}

/// Stub: no translation table is installed on ARM64 yet, so there is no
/// current table address to report.
pub fn get_cr3() -> u64 {
    0
}

/// Stub: does not write TTBR0/TTBR1. Installing `pml4_addr` is future work.
pub fn set_cr3(_pml4_addr: u64) {}

/// Stub: no TLB maintenance yet (future: `tlbi` + barriers).
pub fn flush_tlb(_vaddr: u64) {}

/// Index helpers for 4-level, 4K-granule tables (same shifts as x86_64 and
/// as AArch64 L0-L3 with a 48-bit VA).
pub fn p4_index(vaddr: u64) -> usize {
    ((vaddr >> 39) & 0x1FF) as usize
}

pub fn p3_index(vaddr: u64) -> usize {
    ((vaddr >> 30) & 0x1FF) as usize
}

pub fn p2_index(vaddr: u64) -> usize {
    ((vaddr >> 21) & 0x1FF) as usize
}

pub fn p1_index(vaddr: u64) -> usize {
    ((vaddr >> 12) & 0x1FF) as usize
}
