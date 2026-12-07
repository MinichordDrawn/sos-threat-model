/*
 * Boot's layout in memory, for QEMU's virt machine. spaces.md, "Pages" and "Addresses";
 * harts.md, "A stray write, on four harts": the whole table of pages lies in the machine's
 * memory in blocks, the order beginning at the start of boot's code, boot's own code pages
 * of parts, in no domain, in block 0 and as far into every block, each page in its run's
 * block, as parts gives; "The harts": boot is linked where the firmware enters the machine.
 *
 * The script holds no number of the layout. It includes layout.ld, which build.rs writes
 * from the library's layout and parts: the memory the image may fill, `code`, which is
 * boot's code's bound from where the firmware starts it, and a symbol for every number
 * below. Its only number of its own is the trap entry's alignment, which is the machine's.
 *
 * Boot's image is its code and read-only data, and nothing else: no writable data,
 * initialised or not. The stack, the stored things and the page tables are pages of the
 * order past the image, and are no section here. The user programs' images and the four
 * harts' kernels' are sections of their own, each at its domain's code pages, past boot's:
 * the file as loaded has every program and every hart's kernel in its pages, so boot copies
 * none, and boot's own image holds none. What the script and the code share, it checks, at
 * the end, and the images' checks are with their sections: a boot that breaks one of these
 * does not link.
 *
 * Every section the build makes is named below. Any other is gathered last and refused by
 * a check, and build.rs tells the linker to fail on any section the script does not place
 * too. So a section with a name of its own, read-only or writable, cannot be put where the
 * linker likes, past the image or outside the checks.
 *
 * Where a check holds the first entry, boot's trap entry, the stop, the image's bound or the
 * stack's top, it meets a number the code carries, or a place the code's own assembly lays,
 * against a number build.rs writes or a place this script gives: two made apart. The checks
 * of the page below the stack, the stack's lowest page, the region and the memory compare
 * numbers build.rs writes with each other: no code uses those symbols.
 */

OUTPUT_ARCH(riscv)
ENTRY(boot_first_page)

INCLUDE layout.ld

/* What the hart's trap address must be a multiple of: its two low bits are the mode. */
TRAP_ALIGN = 4;

SECTIONS
{
    /* Boot's first code page comes first, at the start of `code`, where the firmware enters:
       the library's boot_page, a jump past the page and stops, which build.rs writes to a
       file of its own and lays here, by first_page.ld, and nothing else. A trap in a hart's
       routine before its table's word, or a kernel whose table's word lost its mode, comes
       into this page with translation off, at the distance it was at in its kernel's first
       code page, and finds a stop there. The checks below hold its place and its length. */
    INCLUDE first_page.ld

    /* The rest of boot, past the page, where its jump goes: the entry, then boot's own trap
       entry, at a multiple of four, since the hart's trap address must be one, then the rest
       of the code. Boot has no other trap entry. */
    .text (kernel_at + boot_page_jump) : {
        KEEP(*(.text.entry))
        . = ALIGN(TRAP_ALIGN);
        KEEP(*(.text.boot_trap))
        *(.text .text.*)
    } > code

    .rodata : {
        *(.rodata .rodata.* .srodata .srodata.*)
    } > code

    /* Boot's own image ends here: it has no writable data, which `.data` and `.bss` below
       are held to. */
    image_end = .;

    /* Each user program's image and each hart's kernel's in its own domain's code pages, the
       whole of them, the rest zero, with the link's checks of each: images.ld, which
       build.rs writes from the library's images and parts. They are no part of boot's
       own image, which is held
       to its bound below. They come before `.data`: the linker reads each image into one
       section it names `.data`, which the image's own section takes by the file's name
       before the rule below can. */
    INCLUDE images.ld

    .data : {
        *(.data .data.* .sdata .sdata.*)
    } > code

    .bss (NOLOAD) : {
        *(.bss .bss.* .sbss .sbss.*)
    } > code

    /* What the build makes that is never loaded: the names of the symbols and the sections,
       the debugger's sections, the compiler's note, and the attributes of the machine the
       code is built for. */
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

    /* Nothing unwinds: a panic stops the machine. */
    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr)
    }

    /* Every section of the build's objects that no rule above takes, gathered last, so that
       the check below refuses it: the script itself holds that it names every section,
       whether or not the linker is also told to fail on one it does not. The pattern takes
       sections of object files alone, each of the compiler's ends in `.o`, so neither the
       images, read as flat files, nor the linker's own sections, which it makes and leaves
       out where they are empty, are taken. */
    .unnamed : { *.o(*) }
}

/* The firmware starts boot at the start parts names, whatever the file names as its
   entry, so the first code page must be there, and be one page whole. */
ASSERT(boot_first_page == kernel_at, "boot's first code page is not at the start parts names")
ASSERT(boot_first_page_end - boot_first_page == boot_page_len, "boot's first code page is not one page whole")

/* The memory's origin and kernel_at are both build.rs's, from one constant; the entry
   carries the start too, as boot was compiled, and the first code page is held to it. */
ASSERT(boot_first_page == entry_at, "boot's first code page is not where its code says boot is linked")

/* The page's first instruction jumps to the rest of boot, past the page, where the script
   places the entry; the entry carries where that is, as boot was compiled: two made apart.
   Everything of boot but the page, its trap entry among it, lies past the page. */
ASSERT(boot_start == boot_first_page + boot_page_jump, "the entry is not where the first code page jumps")
ASSERT(boot_start == entry_jump, "the entry is not where its code says the first code page jumps")
ASSERT(boot_start >= boot_first_page_end && boot_trap_entry >= boot_first_page_end, "a part of boot but the first code page lies in it")

/* Boot's last act makes the trap address the page's stop: the number its code carries,
   leaving_stop, is the page's, from the library's boot_page, as build.rs writes it. */
ASSERT(leaving_stop == boot_first_page + boot_page_stop, "boot's last act's trap address is not the first code page's stop")
ASSERT(leaving_stop % trap_address_multiple == 0, "the first code page's stop is not at a multiple of four")

/* Boot's trap entry is where the hart's trap address points in boot: placed by the script's
   own number, and held to what a trap address must be a multiple of, which the code that
   writes the trap address carries, `trap_address_multiple`. */
ASSERT(boot_trap_entry % trap_address_multiple == 0, "boot's trap entry is not at a multiple of four")

/* A trap in a hart's routine before its table's word is written comes to the routine's
   third distance from where every kernel is linked, as a place in the machine's memory,
   which is in boot's first code page: every place of the page past its first instruction
   where an instruction can begin comes to the page's stop, which the library's tests hold.
   kernel_on is the number build.rs writes, from the library's hart_layout. */
ASSERT(kernel_on > boot_first_page && kernel_on < boot_first_page_end && (kernel_on - boot_first_page) % 2 == 0, "the routine's third distance is not a place of boot's first code page past its jump")

/* The image is boot's code and read-only data, inside the pages of its bound. The
   memory the link fills is build.rs's bound, and the link refuses past it itself; this check
   holds the image to the bound the entry carries, worked out as boot was compiled. */
ASSERT(image_end <= entry_code_end, "boot's image does not fit the pages of its code as its code works them out")

/* No section but those the script names. */
ASSERT(SIZEOF(.unnamed) == 0, "there is a section the script does not name")

/* Nothing is loaded writable, and nothing is written but pages of the order: the image is
   mapped to run and to read alone. */
ASSERT(SIZEOF(.data) == 0, "there is initialised writable data")
ASSERT(SIZEOF(.bss) == 0, "there is uninitialised data: every stored thing is in the pages")

/* The stack's top, which boot's first entry sets the stack pointer to, is where the
   entry's code says, as boot was compiled: the script's number, which build.rs writes, against
   the code's, two made apart. So a script whose stack, the page below it and its top move
   together does not link. */
ASSERT(boot_stack_top == entry_stack_top, "boot's stack's top is not where its code says")

/* The page below the stack lies past the code's bound and just below the stack. */
ASSERT(boot_guard >= boot_code_end, "the page below the stack lies in boot's code")
ASSERT(boot_guard + page_len == boot_stack, "the page below the stack is not just below it")
ASSERT(boot_stack < boot_stack_top, "the stack has no page")

/* Boot's code and stack lie under one entry of a first table: the kernel's region. */
ASSERT(kernel_at >= kernel_region && boot_stack_top <= kernel_region_end, "boot's code and stack are not under one entry of a first table")

/* The whole table of pages lies inside the emulator's memory: pages_end is the end of the
   last page in the last block that holds pages. */
ASSERT(pages_end <= memory_end, "the pages do not fit the emulator's memory")
