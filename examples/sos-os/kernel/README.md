# sos-kernel

The library boot and every kernel share: the kernel's plain logic, for the machine the
system is for, RISC-V on QEMU's `virt` machine, built for the host and the machine alike and
tested on the host. `harts.md`, "The harts": each hart has a kernel of its own, built apart,
boot is a program of its own, and what they share is a library whose build builds nothing,
so no build builds itself. Three packages use it: boot, `sos-boot` (`boot/`), which runs on
the hart the firmware starts, with translation off throughout, and runs no entry; the four
harts' kernels, `sos-hart-kernels` (`hart-kernels/`), in which every hart, the booting one
too, begins, takes every edge and runs its own hart's entries by this library's one order
of acts, and prints no line: once boot is over, H0's send alone writes to the console; and the library for the machine, `sos-machine` (`machine/`),
which holds what boot and the kernels both need of the machine.

`src/lib.rs` lists its modules, one idea to each: `layout`, where boot and every page lie
in the machine's memory and the numbers boot's linker script is given; `hart_layout`, where
every hart's kernel is linked to run from and the numbers its own link is given; `boot`,
every name filled as at boot but the real things and their references, the machine's
program's names in one page among them, as `period::program`'s boot fills them; `table`,
every domain's page table built into its pages, the fifteen of `parts`' domains, the four
harts' kernels', the six user domains' and the program's five pieces', and how many that
is, which boot's line says; `references`, boot's copy of every real thing to each member's
reference of it, the program's among them; `named`, a name of the kernel's scope or of the
program, which boot's stops say; `begin`, what a hart's kernel begins, from the clock, its own
hart's pieces alone, what `period`'s one function says it runs in each slice: in a phase
the harts' entries at once, the program's entries among them, one after the kernel's
scope's in the same slice or one in each half of the slice (`records/briefs/135`), H0's drain in the in slice as an `In` and H0's send in the out
slice as an `Out`, each only where the reading lies in the first half of the slice, and a
wait through any slice in which it runs nothing; each leave, the drain's `In` and the
send's `Out`, is made only of that reading, is neither `Copy` nor `Clone`, and is spent by
the drain or the send, so each is made once of one leave (`records/briefs/104`, decided 6,
and `records/briefs/107`); and neither is ever begun as a piece, since `run::Run::of`
makes no run of either but says only their edge begins them, `run::NoRun::Edge`;
`order`, the order of a hart's kernel's acts once its routine has ended, its first wait
made only of its look at its programs, `order::FirstWait`, at a trap, at the
edge, for a piece, at the way into user mode and between two pieces, each over the machine a
kernel hands it, which says which hart it is, `routine::Whose`, and reads the counter as
the clock's `Reading`, with interrupts closed and open as two types of the machine's, each
handed in and given back by value, so the order makes neither, and a wait made only of
what the order gives, and the type the timer's routine of a kernel is held to,
`order::Timer`, which takes the clock's `EdgeAt`; that a kernel's machine makes one of the
two at a time, and each only from the other or from what an entry hands it, is held by
the kernel's own types (`hart-kernels/README.md`); `hypervisor`, whether the machine has the hypervisor's registers,
said once; `harts`, which of the machine's harts carries each of H0 to H3, data said once;
`start`, what the firmware's answer to a start means; `routine`, every number a hart's
kernel's routine is handed, a `const fn` each kernel works its own out with as it is
compiled, where it begins in the machine's memory, where a line or a row on a hart's
kernel's stack lies there, `Handed::line_of`, which takes it, what its first code page holds
at the two places of the calls only the device's hart makes, `routine::Device`, which follows
from `period`'s `OUT`, and where its middle table lies, which the first tables of the domains it enters
point at, and a kernel's own, `Own`, made in one place from its hart alone: which hart it
is, those numbers, and the words of the first tables of the domains its hart enters and of
no other, all worked out as it is compiled, and `Whose`, what says whose a machine is;
`Own::of` is public, so that a kernel's one file that says its hart can name it, and so
is named by any: that a kernel's other files name no `Own` is a rule of spellings of the
kernels' build; `instruction`, one instruction of the machine's read from its bytes, by what it
does, and written back as its word; `first_page`, a hart's kernel's first code page as
designed, step by step, with that hart's numbers: the routine, the ordinary trap entry and
its stop, the wait, the routine between two pieces, the way into user mode, the opening,
the closing, three calls of the firmware, a line, the timer and the end of the run,
the first and the last a stop in every kernel but H0's, the silent stop, the one routine
every stop of a kernel's own code on its stack ends in, and the fourth call, the read of
what was typed, a stop in every kernel but H0's (`records/briefs/113`), its place past the
silent stop's; and where a hart waits for ever in
it, `first_page::waits_for_ever`, which the tool beside the machine reads a stopped hart
by: every instruction a kernel has that changes what
the machine does under it, made a group of steps at a time, so that the walk holds one
group's steps and never the whole page's (`records/briefs/95`); `firmware`, the firmware's numbers, said once, which boot's calls
and the kernels' routines take; `built`, a hart's kernel's first code page as built, read
whole and held to the page as designed; `past`, the two looks at the rest of the first run
of a kernel's code pages, its instructions, in one fixed pass: at every instruction, read
one after another, nothing that changes what the machine does, which is of the code as
built; and at every second byte where no instruction begins, no write of the trap address,
the table's word or the status, no return to user mode and no call of the firmware, which
is not whole; `as_laid`, a kernel read whole by those two, the one function boot's build
reads each built file with and boot each kernel where it lies, before it starts any hart,
a link of boot's chain; `elf`, a built program's ELF file read as bytes, an absolute
symbol's value by its name and the loaded sections laid from the first, which boot's build
reads each image with and the tool beside the machine boot's file, generic over what holds
the bytes so the kernels, which read no file, hold none of it; `carried`, the lines of each
program's link script that ask for the symbols carrying its clock's lengths and refuse a
program without them, and those of boot's that hold its own to the clock its build held
every image to (`records/briefs/103`, decided 4), and with them the re-export of the
clock's `carry!`, which `sos-machine` calls; `boot_page`, boot's
own first code page as designed, byte for byte, a jump past the page and stops, which
boot's build lays where the firmware enters; `description`, boot's
look at the machine's description, which takes by value what boot's look at its own number
gives, and gives the first link of boot's chain, with what the fill takes, only where it
lies two apart from every page, in a block that holds none and past every place a page has;
`started`, the hart that boots, carried through boot's chain from the one value the
firmware hands boot's entry to its leaving, each step taking the one before by value, the
page below boot's stack laid with a pattern as its first act and held to it as its last
before it leaves, boot's order and lines, among them the period of its clock in counts
(`report::clock`), the last ended by the code that clears the
screen, its asks of the firmware for the other three, each
once at its own kernel's routine, and where it leaves for; `below`, the pattern that page is laid with and the hold of it, over
the page as boot reaches it, `below::Below`, and the line boot stops with where a byte of
it is not the pattern; `whole`, a line held until its newline and handed out whole, or
ended by a code of the terminal in its newline's place, boot's alone; `cut`, a stop's line,
one line whatever its reason holds, cut to fit; `at_entry`, what every entry to the kernel
writes to the hart's registers; `trapped`, what a trap is to a hart's kernel; `mode`, how
a piece is begun,
from the piece alone; `run`, the kernel's own pieces, by type, each of its own hart's
kernel's domain, the one thing its mode can run, the program's among them, which it runs by
`period::program::run_program_kernel`; `runner`, the check that the library names `period`'s ways to run a piece in one
place, `program_runner`, the check that a program names none, and `own_files`, the check
that a program takes no file from outside its own sources: what the compiler says it read
for the program held to the program's own folders, `own_files::listed`, and the source read
as text, token by token, for the attribute `path` in a spelling that reading takes and on
anything but a module of a file of its own, an include macro, and assembly text that names a
file; `held`, boot's hold of every image it was laid with, whole, to the number its build
worked out from the built file, by one function of the bytes, `held::number`, read in bulk,
a link of boot's chain before the copy to the references; `images`, which image
goes in which domain's code pages, the eleven user programs', the kernel's scope's six and
the program's five, and the four harts' kernels', the builds that make them, the one list
of what is laid, which its build holds to the fifteen,
and the parts of boot's linker script that lay each; `loaded`, boot's look at the eleven
programs in their pages, at the machine's own addresses, which takes what boot's reading of
the four kernels gives, and a hart's kernel's look at the programs its hart enters, each
giving a value only where all are there;
`agreed` and `first_table`, the two comparisons before a user piece is entered, each of a
domain that only an `Own` of the hart that enters it can name, `first_table::Enters`, by its
type, so of a domain only that hart's kernel can name by that type and the kernels'
rule of spellings that holds each kernel's files to its own `Own`, and what
the way in takes, seven words each a type of its own laid in the register the first code
page reads it from, `first_table::leaving`; `way_in`, the values the kernel writes to enter
one; `registers`, the bits of
the supervisor's registers by name, and of the hypervisor's it writes; `satp`, what the
register for the page table is written with; `drain`, H0's drain, its piece run over memory
with its leave, which it spends, with interrupts closed and not ended at its edge, the
store's way in on the machine the firmware's read, one call of the routine at the read's
place (`records/briefs/113`), so every drain writes three copies of what was typed, count
zero where nothing was, and a store's stop, a way in that answered more than was asked or
gave no count among them, stopping H0 silent with the drain's words; `send`, H0's send, its
piece run over memory
and its rows handed to a way out, `Screen`, which makes each row's bytes and hands them to
the firmware in one call, and where the end is asked the leaving after them in one call of
its own, and uses nothing of `whole`; handing them out gives back whether the end of the
run is asked, `period`'s `TheEnd`, which `send_asking`, the machine's send, gives its
caller, and which `order` carries to the one place it is acted on, `order::after_send`,
the end of the run, `order::RunEnds`, where it is asked (`records/briefs/115`); `report`, what
boot prints; `cause`, a trap's cause by name; `stop`, how boot and a hart's kernel stop:
boot the machine, with its line, and a hart's kernel, handed its interrupts closed and no
hart and given no way to write, its hart alone, silent, its timer set to the clock's never,
giving back the four registers of its reason; and `stop::end`, the end of the run the
order made, which on H0 shuts the machine down and stops silent only where the firmware
refused; no count of periods stops a hart; and `silent`, the reason as four registers, a number from the one table of
reasons, `silent::Kind`, and three words, by a total function, `silent::registers`, and read
back into the reason as far as they hold it, `silent::read`, with the registers named once,
`silent::REGISTERS`, and the type a kernel's silent stop is held to, `silent::Routine`
(`edge.md`, "A hart that stops sends nothing"). Its tests, beside each module's own, hold the kernel's acts that are not
pieces, the two comparisons before an entry and the send, to the row of the hart's kernel
that makes them (`rows`), by a hold that is tested itself: it refuses a read outside the
row and any write, and leaves nothing asked unheld.

Its build, `build.rs`, starts no other build. For the host and the machine alike it writes
`first_tables.rs` into the build's own folder, the entries `parts` gives every user domain's
first table, which `first_table` includes; and it reads every source file under `src/` and
refuses a library whose code names any of `period`'s ways to run a piece anywhere but in
`run.rs`, and there anything but `run_piece`, `run_send_with`, `run_drain` and
`run_program_kernel` once each, by
`runner`. It is the programs' builds that start builds: boot's builds
the user programs and the four kernels, and the four kernels' builds nothing, nor does the
library for the machine's.

Two things the user programs need as well are not the library's own, and it takes them
from crates both use, each with its tests: `sos-clock` (`clock/`), where a reading of the
counter is in time, a reading of it, `Reading`, the one thing it reckons from, and the
edges it reckons, `EdgeAt`, the one type a kernel's timer takes; and `sos-pages` (`pages/`), a place in a page and its address with
translation off and on, the memory as the pages and the one way to write a place in it,
`period`'s store over the pages, and the tests' double of the pages, `fake`, which the
library's tests take by turning on that crate's feature `fake` from `[dev-dependencies]`.

Boot's steps, in the order each is handed what the one before gives, are said in
`boot/README.md`; what the four harts' kernels are, how each runs its hart's entries, its
time and its traps, in `hart-kernels/README.md`; what boot and the kernels share of the
machine, in `machine/README.md`.

## Its lints

The library holds no `unsafe`: it takes the workspace's lints, which forbid it, with every
other crate but five. The code that needs `unsafe` is in those five, the library for the
machine, boot, the harts' kernels, `write` and the user programs, whose lint tables allow it
and repeat the rest. Before a change, these must pass
from the top of the repository:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets
    cargo test --workspace
    cargo clippy -p sos-kernel -p sos-machine -p sos-boot -p sos-hart-kernels -p sos-user --target riscv64imac-unknown-none-elf
