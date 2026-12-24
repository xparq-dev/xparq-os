/* XPARQ OS - AArch64 linker script (Gate 1.5, unit A1)
 *
 * QEMU `virt` machine: RAM starts at 0x40000000. The kernel image is
 * linked 512 KiB above the base, leaving room for a DTB there if the
 * boot protocol later switches to the Linux arm64 Image format (with
 * `-kernel <ELF>`, QEMU currently enters with x0 = 0).
 * These addresses are hardcoded QEMU virt values (see
 * hal/src/arm64/board.rs); there is no DTB parser yet.
 *
 * Note: no MEMORY region assignment — rust-lld starts the first
 * region-assigned section at the region ORIGIN, ignoring a preceding
 * `. = 0x40080000`, which would silently relocate the image onto the
 * RAM base. Plain dot addresses plus the ASSERT below give
 * the layout we actually verified with readelf.
 */

ENTRY(_start)

SECTIONS
{
    . = 0x40080000;

    .text :
    {
        /* Entry point first: QEMU jumps to the ELF entry, and keeping
         * _start at the image start makes the layout obvious in dumps. */
        KEEP(*(.text.entry))
        *(.text .text.*)
    }

    . = ALIGN(4096);
    .rodata :
    {
        *(.rodata .rodata.*)
    }

    . = ALIGN(4096);
    .data :
    {
        *(.data .data.*)
    }

    . = ALIGN(4096);
    .bss :
    {
        /* Entry asm clears [__bss_start, __bss_end) in 8-byte stores,
         * so both bounds are 8-byte aligned. */
        __bss_start = ALIGN(8);
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = ALIGN(8);
    }

    /* Boot stack: outside .bss so BSS clearing cannot erase a live
     * stack, and NOLOAD so the ELF carries no zero-filled payload. */
    . = ALIGN(16);
    .stack (NOLOAD) :
    {
        __stack_bottom = .;
        . += 64K;
        __stack_top = ALIGN(16);
    }

    ASSERT(__stack_top <= 0x40000000 + 512M,
           "kernel image exceeds QEMU virt RAM (512M at 0x40000000)")

    /DISCARD/ :
    {
        *(.comment)
        *(.eh_frame)
        *(.note*)
    }
}
