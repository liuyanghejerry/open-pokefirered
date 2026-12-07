/* SPDX-License-Identifier: MPL-2.0 */
/* Based on agb 0.25.0 src/gba.ld; places .iwram hot blitters & Flash 1M bus
 * routines in fast 32-bit IWRAM (0x03000000) within a strict 24 KiB budget. */
OUTPUT_FORMAT("elf32-littlearm", "elf32-bigarm", "elf32-littlearm")
OUTPUT_ARCH(arm)

ENTRY(__start)
EXTERN(__RUST_INTERRUPT_HANDLER)

EXTERN(__agbabi_memset)
EXTERN(__agbabi_memcpy)

__bios_reserved_iwram = 256;

MEMORY {
    ewram (w!x) : ORIGIN = 0x02000000, LENGTH = 256K
    iwram (w!x) : ORIGIN = 0x03000000, LENGTH = 32K - __bios_reserved_iwram
    rom (rx)    : ORIGIN = 0x08000000, LENGTH = 32M
}

SECTIONS {
    . = ORIGIN(rom);

    .entrypoint : {
        *(.entrypoint.regular .entrypoint.common);
        . = ALIGN(4);
    } > rom

    .iwram : {
        /* Platform-placed hot inner loops & Flash 1M cartridge bus routines. */
        *(.text.*specialized_div_rem*u32_div_rem*);
        *(.iwram .iwram.*);
        . = ALIGN(4);

        *(.text_iwram .text_iwram.*);
        . = ALIGN(4);
    } > iwram AT>rom
    __iwram_data_start = ADDR(.iwram);
    __iwram_rom_start = LOADADDR(.iwram);
    __iwram_rom_length_halfwords = (SIZEOF(.iwram) + 1) / 2;
    __iwram_end = __iwram_data_start + SIZEOF(.iwram);

    /* Main game stack is relocated to EWRAM; reserve >= 8 KiB IWRAM for BIOS/IRQ. */
    ASSERT(SIZEOF(.iwram) <= 24K - __bios_reserved_iwram,
           "GBA hot code exceeds IWRAM budget (8 KiB IRQ/startup stack reserve)")

    .text : {
        *(.text .text*);
        . = ALIGN(4);
    } > rom

    .rodata : {
        *(.rodata .rodata.*);
        . = ALIGN(4);
    } > rom

    .ewram : {
        *(.ewram .ewram.*);
        . = ALIGN(4);

        *(.data .data.*);
        . = ALIGN(4);
    } > ewram AT>rom
    __ewram_data_start = ADDR(.ewram);
    __ewram_rom_start = LOADADDR(.ewram);
    __ewram_rom_length_halfwords = (SIZEOF(.ewram) + 1) / 2;

    .bss (NOLOAD) : {
        . = ALIGN(4);
        __bss_start = .;
        *(.bss .bss.*);
        . = ALIGN(4);
        __bss_end = .;
        __ewram_data_end = .;
    } > ewram

    .shstrtab : {
        *(.shstrtab)
    }

    .stab            0 : { *(.stab) }
    .stabstr         0 : { *(.stabstr) }
    .stab.excl       0 : { *(.stab.excl) }
    .stab.exclstr    0 : { *(.stab.exclstr) }
    .stab.index      0 : { *(.stab.index) }
    .stab.indexstr   0 : { *(.stab.indexstr) }
    .comment         0 : { *(.comment) }
    .debug           0 : { *(.debug) }
    .line            0 : { *(.line) }
    .debug_srcinfo   0 : { *(.debug_srcinfo) }
    .debug_sfnames   0 : { *(.debug_sfnames) }
    .debug_aranges   0 : { *(.debug_aranges) }
    .debug_pubnames  0 : { *(.debug_pubnames) }
    .debug_info      0 : { *(.debug_info) }
    .debug_abbrev    0 : { *(.debug_abbrev) }
    .debug_line      0 : { *(.debug_line) }
    .debug_frame     0 : { *(.debug_frame) }
    .debug_str       0 : { *(.debug_str) }
    .debug_loc       0 : { *(.debug_loc) }
    .debug_macinfo   0 : { *(.debug_macinfo) }
    .debug_weaknames 0 : { *(.debug_weaknames) }
    .debug_funcnames 0 : { *(.debug_funcnames) }
    .debug_typenames 0 : { *(.debug_typenames) }
    .debug_varnames  0 : { *(.debug_varnames) }
    .debug_ranges    0 : { *(.debug_ranges) }

    .symtab : { *(.symtab) }
    .strtab : { *(.strtab) }

    /DISCARD/ : { *(*) }
}
