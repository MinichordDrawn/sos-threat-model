/*
 * A user program's image, linked by itself to run from the one address every user domain's
 * code runs from. spaces.md, "Addresses" and "Code and page tables become real": a user
 * program is code and nothing else; its domain has no page to keep data of its own in, so
 * the link fails on any data it writes; and the build fails if a piece of code does not fit
 * its bound.
 *
 * The script holds no number of the layout. It includes layout.ld, which build.rs writes
 * from src/layout.rs and parts: the memory the image may fill, `code`, which is a user
 * domain's code pages from where its code runs, and a symbol for every number below.
 *
 * The image is the program's code and read-only data, and nothing else. The link writes an
 * ELF file, which also carries the lengths of the program's clock as symbols that layout.ld
 * asks for by name; boot's build lays its loaded sections as one flat file, from its first
 * byte: the first instructions, `_start`, are placed
 * first, at the first address of `code`. What the script and the code share, it checks, at
 * the end: a program that breaks one of these does not link.
 *
 * Every section the build makes is named below, and build.rs tells the linker to fail on
 * any section the script does not place. So a section with a name of its own, read-only or
 * writable, cannot be put where the linker likes, past the image or outside the checks.
 */

OUTPUT_ARCH(riscv)
ENTRY(_start)

INCLUDE layout.ld

SECTIONS
{
    /* The first instructions come first, at the start of `code`. */
    .text : {
        KEEP(*(.text.entry))
        *(.text .text.*)
    } > code

    .rodata : {
        *(.rodata .rodata.* .srodata .srodata.*)
    } > code

    .data : {
        *(.data .data.* .sdata .sdata.*)
    } > code

    .bss (NOLOAD) : {
        *(.bss .bss.* .sbss .sbss.*)
    } > code

    image_end = .;

    /* What the build makes that is never loaded, and is no part of the flat file: the names
       of the symbols and the sections, the debugger's sections, the compiler's note, and the
       attributes of the machine the code is built for. */
    .symtab 0 : { *(.symtab) }
    .strtab 0 : { *(.strtab) }
    .shstrtab 0 : { *(.shstrtab) }
    .debug_abbrev 0 : { *(.debug_abbrev) }
    .debug_info 0 : { *(.debug_info) }
    .debug_aranges 0 : { *(.debug_aranges) }
    .debug_str 0 : { *(.debug_str) }
    .debug_frame 0 : { *(.debug_frame) }
    .debug_line 0 : { *(.debug_line) }
    .debug_ranges 0 : { *(.debug_ranges) }
    .debug_loc 0 : { *(.debug_loc) }
    .comment 0 : { *(.comment) }
    .riscv.attributes 0 : { *(.riscv.attributes) }

    /* Nothing unwinds: a panic ends the piece as a fault of the machine. */
    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr)
    }
}

/* The kernel begins every user piece at the first address of its code, whatever the file
   names as its entry, so the first instructions must be there. */
ASSERT(_start == user_code_at, "the first instructions, _start, are not at the first address of a user domain's code")

/* The image is the program's code and read-only data, inside a user domain's code pages. */
ASSERT(image_end <= user_code_end, "the program's image does not fit a user domain's code pages")

/* Nothing is loaded writable, and nothing is written but the stack and the pages of the
   table: a user domain has no page for data of its own. */
ASSERT(SIZEOF(.data) == 0, "there is initialised writable data: a user domain has no page for it")
ASSERT(SIZEOF(.bss) == 0, "there is uninitialised data: a user domain has no page for it")
