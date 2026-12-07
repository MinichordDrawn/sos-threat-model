/*
 * A hart's kernel's image, linked by itself to run from the address every kernel is linked
 * to run from. harts.md, "The harts": each hart has a kernel of its own, built apart and
 * linked to run from one address; no kernel lies where it is linked, and its own page table
 * maps its code there. "How a hart begins": each of the routine's places lies at a distance
 * from the start of the kernel's image written once, in parts. "How it is built, in order",
 * step 6: a kernel's first code page is fixed. It holds the routine, with its stops and the
 * word that says the kernel's number and its complement; the ordinary trap entry, with its
 * stop; the wait; the routine between two pieces; the way into user mode; the opening and
 * the closing; three calls of the firmware, a line, the timer and the end of the run, the
 * first and the last a stop in every kernel but H0's; the silent stop, the routine every stop
 * of a kernel's own code on its stack ends in; and the fourth call of the firmware, the read
 * of what was typed, a stop in every kernel but H0's. Each lies at a distance written once, in
 * parts or the library's hart_layout, and every other byte of the page is zero. The three
 * ways out of the page, where the routine's last jump goes, where the entry's call goes and
 * where the routine between two pieces' call goes, are each at a distance of its own past
 * it.
 *
 * The script holds no number of the layout. It includes layout.ld, which build.rs writes
 * from the library's hart_layout and parts: the memory the image may fill, a kernel's code
 * pages from where every kernel is linked, as two runs, `instructions` and `read_only`, and
 * a symbol for every number below.
 *
 * The image is the kernel's code and read-only data, and nothing else: a kernel holds
 * nothing it writes. Its instructions lie in the first run of its code pages, which its
 * page table maps to read and to run, and its read-only data begins at the start of the
 * second, which its table maps to read and not to run (records/briefs/63, decided 1). The
 * link writes an ELF file, which also carries the lengths of the kernel's clock as symbols
 * that layout.ld asks for by name; boot's build lays its loaded sections as one flat file,
 * from its first byte, the place between the two runs zeros: the first instructions,
 * `_start`, are placed first. What the script and the code
 * share, it checks at the end: a kernel that breaks one of these does not link.
 *
 * Every section the build makes is named below. Any other is gathered last and refused by
 * a check, and build.rs tells the linker to fail on any section the script does not place
 * too. So a section with a name of its own, read-only or writable, cannot be put where the
 * linker likes, past the image or outside the checks.
 *
 * Each check below meets two numbers made apart: a place the code lays, by the assembler's
 * `.org` or as a function's own label, or a number the code carries, worked out as it was
 * compiled, against a number build.rs writes, or where this link puts the file. What the
 * first code page holds, byte for byte, is not checked here: boot's build reads
 * each built kernel's whole first code page, by the library's `built`, with that hart's
 * numbers, and refuses one that is not the page as designed. So no check here meets a
 * label with a symbol written beside it from the same constants, nor two labels of one
 * assembly, nor two numbers of this script.
 */

OUTPUT_ARCH(riscv)
ENTRY(_start)

INCLUDE layout.ld

SECTIONS
{
    /* The first code page: the routine first, at the start of `code`, then the ordinary
       trap entry, with its stop, the wait, the routine between two pieces, the way into user
       mode, the opening, the closing, the calls of the firmware that write a line, set
       the timer and end the run, the silent stop, and the call that reads what was typed,
       each at its own distance; the linker fills what
       lies between with zeros, and refuses to move its place backward where one runs past
       the next. Then the three ways out of that page, each at its own distance past it:
       where the routine's last jump goes, `begun`; where the entry's call goes, `at_trap`;
       and where the routine between two pieces' call goes, `at_afresh`. Neither of the last
       two is placed before its distance, so that what runs past it is refused below and not
       moved over. Then the rest of the code. */
    .text : {
        KEEP(*(.text.entry))
        . = kernel_trap;
        KEEP(*(.text.trap))
        . = kernel_wait;
        KEEP(*(.text.wait))
        . = kernel_afresh;
        KEEP(*(.text.afresh))
        . = kernel_way_in;
        KEEP(*(.text.way_in))
        . = kernel_open;
        KEEP(*(.text.open))
        . = kernel_close;
        KEEP(*(.text.close))
        . = kernel_line;
        KEEP(*(.text.line))
        . = kernel_timer;
        KEEP(*(.text.timer))
        . = kernel_end;
        KEEP(*(.text.end))
        . = kernel_silent;
        KEEP(*(.text.silent))
        . = kernel_read;
        KEEP(*(.text.read))
        . = kernel_begun;
        KEEP(*(.text.begun))
        begun_end = .;
        . = MAX(., kernel_at_trap);
        KEEP(*(.text.at_trap))
        at_trap_end = .;
        . = MAX(., kernel_at_afresh);
        KEEP(*(.text.at_afresh))
        *(.text .text.*)
        instructions_end = .;
    } > instructions

    /* The read-only data, at the start of the second run, which no table maps to run. */
    .rodata : {
        *(.rodata .rodata.* .srodata .srodata.*)
    } > read_only

    .data : {
        *(.data .data.* .sdata .sdata.*)
    } > read_only

    .bss (NOLOAD) : {
        *(.bss .bss.* .sbss .sbss.*)
    } > read_only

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

    /* Nothing unwinds. */
    /DISCARD/ : {
        *(.eh_frame .eh_frame_hdr)
    }

    /* Every section of the build's objects that no rule above takes, gathered last, so that
       the check below refuses it: the script itself holds that it names every section,
       whether or not the linker is also told to fail on one it does not. The pattern takes
       sections of object files alone, each of the compiler's ends in `.o`, so the linker's
       own sections, which it makes and leaves out where they are empty, are not taken. */
    .unnamed : { *.o(*) }
}

/* The stop just after the write of the table's word lies at the routine's second distance,
   and the place it goes on at at its third, on a multiple of four, as a trap address must
   be. Each place is a label the routine's code lays, by the assembler's `.org`, and each
   distance a number this build writes: two made apart. */
ASSERT(routine_stop == kernel_stop, "the stop after the write of the table's word is not at the routine's second distance")
ASSERT(routine_on == kernel_on, "the place the routine goes on at is not at its third distance")
ASSERT(routine_on % kernel_on_a_multiple_of == 0, "the place the routine goes on at is not on a multiple of four")

/* The place the routine goes on at, where this link puts it, is the trap address the
   routine's act 1 writes, a number its code carries, worked out as it was compiled. So where
   the file is linked is held to the code, and not to this build's number alone, which the
   checks above share. */
ASSERT(routine_on == routine_trap, "the place the routine goes on at is not linked where its act 1 sends traps")

/* The word that says the kernel's number, and its complement, each lie at their own
   distance. Boot reads them there, in the kernel's pages, and compares the first with the
   number the data gives for the hart whose pages those are, and the second with the first. */
ASSERT(routine_number == kernel_number, "the word that says the kernel's number is not at its distance")
ASSERT(routine_complement == kernel_complement, "the complement of the kernel's number is not at its distance")

/* The ordinary trap entry lies where the wait, the opening and the way into user mode say
   traps come: the ordinary trap address, which the entry's own code carries as
   trap_entry_ordinary, a number that came to it from the library and not from this
   script, which placed the entry by kernel_trap. */
ASSERT(trap_entry == trap_entry_ordinary, "the ordinary trap entry is not where the routine and the wait say traps come")

/* The three ways out of the first code page. Where the routine's last jump goes, where the
   entry's call goes, and where the routine between two pieces' call goes, are each one
   place this build writes, past the first code page; each function's own label must be
   there, and what lies at each must end before the next begins. The jump and the calls
   themselves, to those places, boot's build holds by their bytes. */
ASSERT(begun == kernel_begun, "begun, where the routine's last jump goes, is not at its distance")
ASSERT(at_trap == kernel_at_trap, "at_trap, where the trap entry's call goes, is not at its distance")
ASSERT(begun_end <= kernel_at_trap, "what lies at begun does not end before at_trap's distance")
ASSERT(at_afresh == kernel_at_afresh, "at_afresh, where the routine between two pieces' call goes, is not at its distance")
ASSERT(at_trap_end <= kernel_at_afresh, "what lies at at_trap does not end before at_afresh's distance")

/* The image is the kernel's code and read-only data, inside its code pages. The memory the
   link fills is this build's bound, and the link refuses past it itself; this check holds
   the image to the bound the kernel's code carries, worked out as it was compiled. */
ASSERT(image_end <= routine_code_end, "the kernel's image does not fit its code pages as its code works them out")

/* The kernel's instructions lie in the first run of its code pages and end before the
   second, and its read-only data begins at the start of the second: where the routine's code
   says the second run begins, a number it carries, against where this link puts the two. A
   kernel whose instructions do not fit the first run does not link, nor one whose read-only
   data lies anywhere else; and the memory `instructions`, which build.rs writes from the
   same number in parts, refuses instructions past it too. */
ASSERT(instructions_end <= routine_read_only, "the kernel's instructions do not end before its read-only data's run")
ASSERT(ADDR(.rodata) == routine_read_only, "the kernel's read-only data does not begin at the start of the second run of its code pages")

/* Nothing is loaded writable, and nothing is written: a kernel holds nothing it writes. */
ASSERT(SIZEOF(.data) == 0, "there is initialised writable data: a kernel holds nothing it writes")
ASSERT(SIZEOF(.bss) == 0, "there is uninitialised data: a kernel holds nothing it writes")

/* No section but those the script names. */
ASSERT(SIZEOF(.unnamed) == 0, "there is a section the script does not name")
