# sos-boot

Boot, for the machine the system is for: RISC-V, on QEMU's `virt` machine with four harts.
Boot is a program of its own, and no kernel (`harts.md`, "The harts"). It runs on the one
hart the firmware starts, with translation off from its first instruction to its last: it
fills the pages, builds every page table, holds every image it was laid with to the file its
build laid, copies every real thing to its references, reads the four harts' kernels where
they lie and looks at the eleven user programs in their pages, asks the machine for
order, prints its lines, asks the firmware to start each of the other three harts in its
own kernel, `sos-hart-kernels`, and then goes to its own hart's kernel the same way, as a
hart the firmware starts begins. It runs no entry and takes no edge. From there every hart
runs its own hart's entries of the period in its own kernel; `hart-kernels/README.md` says
how. Boot lies where the firmware enters the machine, in its own 128 code pages and on its
own stack, which `parts` names as boot's (`page::Boot`), in no domain: no domain has leave
on them, no page table maps them, and every kernel is linked to run at their addresses.
No member compares boot's code: the real things named for the four harts' kernels' code
are each that kernel's own, in its own code pages.

Boot's plain logic is not here. It is in the library every kernel shares, `sos-kernel`
(`kernel/`), built for the host and the machine alike and tested on the host: where boot
and every page lie, boot's looks, the fill, the tables, the references, the lines, the
stops, and which image goes in which pages. What boot and the kernels both need of the
machine is the library for the machine, `sos-machine` (`machine/`): why a hart trapped,
boot's console and what its stop needs, which boot alone says it has, by the library's
`Halts`, the pages in one view, the one list of registers every entry writes, and the stop
on no stack. It makes no call of the firmware:
each program makes its own. This package is the program: `src/main.rs`, and what is boot's
alone on the machine (its first instructions and trap entry, its calls of the firmware, its
ask for order, its lines, the start of a hart, the jump to its own kernel, its stops and
its panic handler) in `src/machine/`, which
exists only in the build for the machine. On the host the program is empty, so that `cargo
test --workspace` and `cargo clippy --workspace --all-targets` pass with it in the
workspace; there the package's tests, `tests/`, hold three modules of its build's own,
`build/carried.rs`, `build/folders.rs` and `build/nested.rs`, each to bytes and folders
the test makes itself.

Its build, `build.rs`, is the one build that starts others. It says once whether a build
is for the machine, a RISC-V target with no operating system under it, and if so sets the
`machine` cfg, builds the user programs and the four harts' kernels, holds what the
compiler says it read for each of them and for boot to their own folders, reads each kernel
as the link will lay it, works out the number of each image as the link will lay it, writes
boot's own first code page from the library's `boot_page`, writes the linker's numbers from
the library's `layout` and `parts`, the fifteen numbers among them, and the images' sections
from its `images`, and links the program by `boot.ld`. It takes the
library as a dependency of its own, a build-dependency, and neither library's build starts
another, so no build builds itself: the four kernels use both libraries too, and this build
builds them (`harts.md`, "The harts").

**What a program is built from is what the compiler says it read** (`records/briefs/69`,
decided 6). The compiler writes, beside each crate it builds, the list of every file it read
for it: each module's file, by whatever path, attribute or macro it was named, and each file
an include macro read. Once the user programs and the kernels are built, this build holds
every such list of theirs, the package's library's and each program's, to the package's own
`src/` and the folders its own build wrote into, by the library's `own_files::listed`, and
refuses any other file, naming it. Boot is compiled after this build, so its own list is not
written yet: the build runs the compiler's front end alone on boot's sources, against the
libraries the kernels' build just made for the same machine and build, which writes that
list and nothing else, and holds it to boot's `src/` and this build's own folder. A file the
assembler reads is on no list, so for the host and the machine alike the build also reads
every file under `src/`, whatever its name, and refuses a program whose code names any of
`period`'s ways to run a piece, by the library's `program_runner`, or takes a file from
outside its own `src/` as the source reads, by `own_files`: by the attribute `path` in a
spelling the reading takes, `cfg_attr` among them, on anything but a module of a file of its
own outside every module written in the file, or by `include!`, `include_str!` or
`include_bytes!`; or whose assembly text names a file, by `.incbin` or `.include`, in one
piece or joined by `concat!`. The user programs' and the kernels' builds make the same
reading of their own.

**No image holds a path of the machine that built it** (`records/briefs/106`, item 5).
Where the toolchain holds the sources of the language's own library, as this machine's
does, the compiler writes the name of each such file it builds code of, the file a panic
there reports, under the toolchain's own folder. So this build asks the compiler it is
handed for its folder and its commit when it runs, and hands every build of images the
compiler's own setting, as Cargo's from the command line, `--config
build.rustflags=['--remap-path-prefix=<sources>=/rustc/<commit>/']`, where `<sources>` is
the toolchain's folder of the library's sources, `lib/rustlib/src/rust` under its own: each
such name is then the one the library was built with, as a file of the library's own is.
No file holds that folder. Then it reads each of the fifteen images as laid,
`build/folders.rs`, and refuses to build where one holds a folder of this machine's as it
knows them: the user's home, Cargo's and rustup's homes, the toolchain's, the workspace's
and the build folder, which holds its own and those of the builds of images, each with
either separator and letters of either case, saying which image, which folder and where.
The package's test `tests/folders.rs` holds what it refuses and what it does not. And it
hands the linker the folders it searches, its script's and its own, named from the
workspace's top, where the linker runs, so the symbols the linker gives each file it lays
whole are named by no folder of this machine's either. Boot itself is compiled by the
`cargo kernel` that runs this build, which hands its compiler no such setting: the names of
the library's files boot builds code of are in boot's file under the toolchain's folder, and
no setting of a file of the workspace can change that without naming the folder.

## How it is started

From the top of the repository:

    cargo kernel

builds the eleven user programs, the kernel's scope's six and the machine's program's five,
the four harts' kernels and boot for
`riscv64imac-unknown-none-elf`, and runs boot in `qemu-system-riscv64`, by the runner and
the alias in `.cargo/config.toml`: the `virt` machine, four harts, the memory of
`layout::MEMORY_LEN`, which a test holds to the runner's, no display, and the firmware QEMU
ships. `cargo kernel-dev` does the same with the unoptimised builds. It prints boot's
lines, the last ended by the code that clears the screen, goes to its first cell and
hides the cursor;
for each period, H0's send, the status's four rows
and, with a permit and the two sides agreeing, the value's two rows, the counter and what
was typed, in the order the scan gives, and then the lower screen's, the menu's rows or
bonk's, the machine's program, as it is shown (`records/briefs/141`), each a row of the
screen at its place, its code and 80 cells and no newline. It runs until `exit` is chosen
from the menu and recorded: by the end key, the byte 04, typed with the menu shown, or by
a choosing key with the menu's mark on `exit`; with bonk shown the end key brings the menu
back first
(`programs.md`, "The menu"; `records/briefs/138`). Then the send of the next period that sends rows sends one thing
more after them, the leaving, the code of the screen's last row's first column, the code
that shows the cursor again, and a carriage return and newline, and H0's kernel shuts the machine down and prints nothing
(`edge.md`, "The device, and its hart"; `records/briefs/115`). No kernel prints
anything else. It needs no build folder to
start from: boot's build builds the programs and the four kernels itself.

## Boot's steps

The firmware starts boot in supervisor mode, with translation off, at `parts`'
`KERNEL_AT`: the build links boot's first code page there, and the link fails if it is
anywhere else. Which of the four harts it starts there is its own choice, and differs from
run to run. The hart's number is in `a0`, and the address of the machine's description in
`a1`. The page's first instruction jumps past the page to the entry, `boot_start`, which
first takes the hart's registers, before anything that can fault: the trap address at
boot's own trap entry, and then, each written whole to `at_entry`'s values, the status,
`sie` with the timer's bit alone, `hie` with nothing open where the machine has the
hypervisor's registers, `sscratch` and the interrupts that wait. So a fault anywhere in boot,
from then to its last act, goes to an entry that prints its line and stops the machine.
Every stop of boot's, after its line and its ask to shut the machine down, and what boot's
entries do if what they call ever comes back, ends at the one stop of boot's first code
page, `page_stop`, which waits for ever with every interrupt closed: boot waits for ever
nowhere else, so a hart that waits in boot waits where the tool beside the machine knows
(`records/briefs/106`, items 2 and 4).
Then it sets the stack to the top of boot's stack and calls `boot` with the two registers as
the firmware handed them, which are the one `started::FromFirmware`: the first value of
boot's chain, which no Rust code makes.

`boot` then runs its steps in order, the library's chain, `sos_kernel::started`: each takes
by value what only the one before gives, none is copied or cloned, and the hart that boots
rides inside every link, `started::Link`, handed from one step to the next by
`Link::then`. So in boot's safe code no step can be left out, done twice or come early, and
no second chain can begin, without the build failing. That holds of safe code alone. Boot's
own assembly and its `unsafe` are outside what the types hold: a value made by `transmute`
or read twice by `ptr::read` begins a second chain, a closure handed for an ask can answer
without asking, and the registers its assembly writes are its own (`records/briefs/66`'s
hand-back, part 4). Those are held by reading them and by a run, not by the build:

0. **The page below its stack laid.** As its first act on its stack, `started::lay_below`
   takes the `FromFirmware` and lays every byte of the page below boot's stack with a
   pattern, through `below::BelowStack`, at the machine's own address; it gives the
   `FromFirmware` on in a `LaidBelow`, which nothing else makes. Boot runs with translation
   off, so no page below its stack stops a stack that outgrows its pages; the pattern is
   how boot sees one that wrote there (step 10, `records/briefs/95`). Boot's stack is 48
   pages, its own number in `parts`, `BOOT_STACK_PAGES`: by a run, the unoptimised build
   goes 71,400 bytes deep and the optimised 21,816.
1. **The look at its own number, and at the description.** `started::booting` takes the
   `LaidBelow`, turns the number into its hart by the data, `harts::CARRIERS`, and stops
   with a line if the data does not hold it; it gives a `Booting`, the data, the hart, its
   number and where the description lies, which nothing else makes and which is neither
   copied nor cloned. `description::clear_of_the_pages` takes it by value, and goes on only
   where the description lies two apart from every page, as `harts.md` says: in a block
   that holds no page, and at a place in that block past every place a page has. Otherwise
   boot stops with a line (`Why::DescriptionInPages`, `Why::DescriptionAmongPlaces`). It
   gives the first link, with a `Clear` and the `Booting` in it.
2. **The fill.** Every name's place in its page is filled with what it holds at boot, from
   `period::at_boot`, but a real thing's and a member's reference of one, and every name of
   the machine's program in one page with what `period::program`'s boot gives it
   (`boot::fill`, which takes the `Clear`).
3. **The tables.** Every domain's page table of `parts` is built into its pages, each with
   its own row and no other: the four harts' kernels', the six user domains' and the
   program's five pieces', fifteen (`table::build`, which takes the fill's `Filled`).
4. **Every laid image held** (`held::hold`, which takes the tables' `Built`). Each of the
   fifteen images the link laid, each user program's 16 code pages and each kernel's 128,
   instructions, read-only data and the zeros to the end among them, is lent whole, in
   bulk, where it lies (`laid::Images`), and its number, the library's `held::number`, is
   worked out again and held to the number this build worked out from the bytes it laid,
   which the link put in boot's read-only data (`laid::numbers`). Unless all fifteen agree boot
   stops with a line that names the image and both numbers (`Why::ImageNotAsBuilt`). A
   number is no defence against a change chosen to keep it; it holds that each image is the
   one that was built. It gives a `Held`, which nothing else makes.
5. **The references.** Each of the twenty real things, each user domain's code and page
   table and each hart's kernel's, its code its whole 128 pages and its table as just built, is
   copied whole to each member's reference of it (`references::copy`, which takes the
   hold's `Held`): so no reference is made of an image boot has not held. Boot writes no
   real thing: the link put the code where it lies, every byte of a kernel's code pages
   past its image among it, and its own building made the tables. Then each of the
   program's ten real things, each piece's code and page table, is copied the same way to
   each OS member's reference of it.
6. **The kernels read, and the programs looked at.** Each of the four harts' kernels is
   read where it lies in the machine's memory (`as_laid::read`, which takes the copy's
   `Referenced`), its pages lent whole as to the hold, by the function this build reads the
   built files with: its first code page whole, by the library's reader, against the page
   as designed with the numbers of the hart whose pages those are, its word that says its
   number and the complement among them; and the rest of the first run of its code pages,
   its instructions, by the library's two looks (see below). Otherwise boot stops with a
   line that says which kernel, where and what (`Why::KernelNotAsDesigned`). This says
   what a kernel is; the hold says it is the one that was built. It gives an `AsLaid`
   link, which the look at the eleven programs takes (`loaded::in_pages`): each must begin
   with an instruction and not with the half-word of zeros, or boot stops with a line
   naming the first that does not (`Why::ProgramNotLaid`). That gives an `InPages`, which
   nothing else makes and which is neither copied nor cloned.
7. **Order.** Boot asks the machine for order, `fence rw, rw` (`ordered::fence`, which
   `started::order` calls once, taking the `InPages` link and giving an `Ordered` one), so
   that everything boot stored is seen by every hart it asks for afterwards. Boot stores
   nothing another hart reads after this.
8. **The lines** (`started::say`, which takes the `Ordered` link and writes to boot's
   console): `SOS OS boot, on hart N`, with the number from the `Booting` inside, the counts
   of `types`, the length of the map and the number of names of `parts`, the pages and how
   many page tables boot built, `clock: a period of N counts`, the period of the clock boot
   was built with, which its link holds to the clock its build held every image to
   (`report::clock`, `records/briefs/103`, decided 6), that the eleven programs and the four
   kernels are in their
   pages, and, after the line that says the kernels were read, that the fifteen images are as
   built (`held::line`), the last line, ended by the code that clears the screen, goes
   to its first cell and hides the cursor, in place of its newline (`parts`'
   `screen::CLEAR`), and so sent before
   boot asks the firmware for any hart. It gives a `Said` link.
9. **The other three harts.** `started::start_others` takes the `Said` link and asks the
   firmware, by `hsm::ask`, to start each hart but the booting one, once each, each by a
   `started::Start`: that hart's number and its own kernel's routine, one thing, from the
   data and from where `parts` lays that hart's kernel and the routine's first distance,
   laid as the two registers the firmware's call takes them in, so that no code names a
   number beside an address. The word it hands the hart is zero, and the routine reads
   none. Any answer but that it will start the hart stops the machine with a line
   (`start::Answer`), and asks no more. Only when all three are asked and none refused does
   it give a `Started`, with the `Booting` in it. Boot does not look to see whether a hart
   began.
10. **The page below its stack held.** As its last act before it leaves,
   `started::held_below` takes the `Started` and reads every byte of the page below boot's
   stack back, through `below::BelowStack`; unless every one is the pattern step 0 laid,
   boot stops with a line that says which byte and what it holds
   (`Why::StackPastItsPages`). A stack that moves past the page in one frame and writes
   nothing on it is not seen, which is why the stack is long enough to leave most of it
   unused. It gives a `HeldBelow`, which nothing else makes, with the `Booting` in it.
11. **Its own kernel.** `leave::to_own_kernel` takes the `HeldBelow`, and from the one
   `Booting` in it the library gives the `started::Leaving`: the booting hart's own
   kernel's routine and its own number, so that neither can be another hart's. Boot's last
   act makes the hart's trap address the stop in boot's first code page, and then it jumps
   to the routine at its place in the machine's memory, with its number in `a0`, as the
   firmware starts a hart there. Translation has been off all along. It comes back to
   nothing in boot: from its jump no trap of this hart comes to boot's trap entry, and no
   hart runs on boot's stack again.

Boot sets no timer and has no deadline: each hart sets its own timer to the start of the
whole period after it began, and no piece is begun in period 0.

**Boot's first code page is a jump and stops** (the library's `boot_page`). Boot lies where
every kernel is linked, and every place a hart can come to boot by a fault of its own
kernel's is in boot's first code page: the routine's first act makes the hart's trap
address the place the routine goes on at, as linked, and until it writes its table's word
the hart runs with translation off, so a trap between the two comes to that address as a
place in the machine's memory; and a kernel whose table's word lost its mode goes on, with
translation off, at the same distance into boot as it was in its own first code page,
which holds every write of that word. So the page's first instruction, where the firmware
enters, jumps four bytes past the page, to the entry; every other place in it where an
instruction can begin, every second byte, comes without touching memory to the page's one
stop, a stop on no stack, which closes every interrupt and waits for ever, with no line:
a run of `c.nop` from just after the jump to the stop, the stop, and jumps back to it after.
Each half of each instruction is an instruction too that touches no memory, so a hart that
arrives at the middle of one comes to the stop as well. The page and its stop are the one
piece of boot a hart can come to after boot is over. The build writes the page's 4,096
bytes from the library's design to a file, and the link lays that file, and nothing else,
first, where the firmware enters; boot's program source holds no part of it. The link holds
the page to one page at `KERNEL_AT`, the entry to where its jump goes, everything else of
boot, its trap entry among it, past it, the routine's third distance to a place in it, and
boot's last act's trap address to its stop.

Before it links, this build reads each of the four kernels as the link lays it, its file
and zeros after it, by `as_laid::kernel`, the function boot reads each with where it lies.
Its first code page is read whole, by the library's `built`, against the page as designed
with that hart's numbers, the library's `first_page`, every instruction by its word, and
every other byte zero. The rest of the first run of its code pages, its instructions, is
read by the library's two looks, `past`, in one pass. The first reads the instructions one
after another, each as long as its first two bits say, and refuses at every one a write of
any register of control, a return from a trap, a call of the firmware, a forgetting of
translations, and any other instruction of the system's but a read and the wait: that
look is of the code as built. The second reads the four bytes at every second byte where
no instruction begins, as they would run if a kernel jumped there, and refuses only a
write of the trap address, the table's word or the status, a return to user mode, and a
call of the firmware: that look is not whole, since the numbers inside ordinary
instructions make words there that read as other writes, which only a kernel doing wrong
reaches, and what holds a kernel doing wrong is argued and not enforced until the firmware
is ours (`harts.md`, "Not settled"). This reading does not read the read-only data after the
run, which no table maps to run; boot's hold holds it, with every other byte of the image,
to the build's number. The build refuses a kernel that is not as designed, naming the hart, the
place, what should be there and what is, and runs again whenever a built kernel's file
changes.

**A line is printed whole.** Every line boot prints is formatted into a buffer on its
stack, `whole::Whole`, held until its newline, and then handed to the firmware whole, in
one call of the debug console's write, by the library for the machine's `console`; its last
line is ended by the code that clears the screen and hides the cursor in its newline's
place. A kernel prints no
line: H0's send hands the firmware rows, each in one call of its bytes, and
the library's console is a program's that says `Halts`, which no kernel does. That two
harts' calls never interleave is the firmware's: on
the emulator, four harts each writing forty lines at once, three runs, left all 480 whole,
and the same lines written a byte at a time, by the firmware's one-byte call, came out cut
into one another in every run. The firmware's source is not in this tree, so that is seen,
not read. A stop writes its reason into a `cut::Cut` first, which turns a newline into a
space and keeps what fits, and says "(cut to fit)" if anything was dropped, so a stop of
boot's always leaves its line, as one line. A kernel's stop leaves none: it ends in the
silent stop.

## The images

When boot is built for the machine, and only then, `build.rs` first runs the two builds of
images, the library's `images::Programs`, each by its alias: the user programs' as `cargo
user` does, and the four harts' kernels' as `cargo hart-kernels` does for the optimised
build and `cargo hart-kernels-dev` for the unoptimised, which build is said by Cargo's name
for this build's profile and nothing else (`images::Build`). Each runs in a folder of its
own, `images/<profile>/user` or `images/<profile>/kernels` in the build folder
(`build/nested.rs`), named from this build's own folder as Cargo lays it and refused where
it is laid otherwise. It is not inside this build's own folder, which Cargo lays deep: run
there, the builds made paths fifty-eight characters longer, and from a workspace about a
hundred characters deep the host's linker could not open one (`records/briefs/112`, item
9). Each runs with this build's environment less every setting of Cargo's or
the compiler's, so the programs are built as the alias builds them whatever boot's build was
started with. If it fails, boot's build fails with what it printed, and Cargo runs it again
when any file it was built from changes.

**One clock for the whole run** (`records/briefs/103`, decided 4). The period is the
variable `SOS_PERIOD`, which only the clock reads, where it is compiled. Boot's build takes
the text the clock was compiled with for this build, `sos_clock::SAID`, which is the
cautious preset's name where the variable is unset, and hands it to each build of images
explicitly: in that build's environment, in place of any it would have inherited, and as
Cargo's setting `--config env.SOS_PERIOD.value=... --config env.SOS_PERIOD.force=true`.
That setting does not outrank every settings file's (`records/briefs/110-handback.md`,
part 3): a settings file that sets the variable in the plain form, `SOS_PERIOD = "620"`,
fails the build, in Cargo's words, that it cannot merge the key `env`, so nothing is built;
and one that sets it in the forced table form, `{ value = "620", force = true }`, wins, so
every program of the run carries that file's clock, boot's own among them, and the run
has one clock. Each build of images writes its programs as the
linker's ELF files, and every program built for the machine carries the lengths of the clock
it was built with as eleven absolute symbols, `sos_clock::CARRIED`, which its link asks for
by name and refuses to be without. Boot's build reads each of the fifteen files (`build/carried.rs`,
by the library's `elf`) and refuses to build where an image carries no lengths, or lengths
not those of its own clock for this build, `images::Build::clock`, saying both, and what
`SOS_PERIOD` was set to for boot, or that it was unset; the package's test
`tests/carried.rs` hands it files of other lengths and sees each refused. Then it lays
each file's loaded sections, from the first, the places between zero, as the flat file its
link reads, byte for byte what the linker's own flat file was. Boot's own clock carries the
same symbols, and the build writes a check of each into `layout.ld`, so boot's link refuses a
boot whose clock is not the one its build held every image to. A change of `SOS_PERIOD`
compiles the clock again, and so boot's build runs again, and every build of images builds
its programs again.

Which image goes in which domain's code pages is said once, in the library's `images`. The
fifteen are laid in order, the kernel's scope's six user programs, then the program's five
pieces, its step first, and then the kernels, each in its domain's code pages: a user
domain's or a piece's 16, in the block of the hart that enters it, and a hart's kernel's
128, in that hart's own block. The
build writes two parts of the script: `layout.ld`, with each image's pages as numbers, a
memory region for each, and the images themselves, each read as a flat file that the build
lays in its own folder, `flat/<profile>/<program>`; and
`images.ld`, which `boot.ld` includes among its sections, one section for each image at its
domain's code pages, the image and then zeros, in the file as the section's own bytes. So
boot as loaded has each program and each kernel in its pages, every byte of them, and
copies none. The link fails if an image is missing, empty, longer
than its pages, anywhere but its own domain's code pages, or on another's page.

The build works out the number of each image, the library's `held::number`, from the bytes
the link lays it as: the built file and the zeros after it to the end of its domain's code
pages. It writes the fifteen into `layout.ld` as symbols, `image_N_held` for the image of
number N, and boot's `laid` lays them, as words the link fills in, in boot's read-only data.
A symbol the build did not write does not link. Boot works each number out again where the
image lies, before it copies any reference, and stops unless all fifteen agree.

## Memory

The whole table of pages of `parts` lies in the machine's memory in blocks of 64 MiB
(`harts.md`, "A stray write, on four harts"): the order begins at the start of boot's code,
512 pages into block 0, and as far into every block. Block 0 holds boot's code, the page
below its stack and its stack, with the firmware's places, and then each hart's kernel's
page table, which boot builds there and nothing writes once boot is over
(`records/briefs/83`); block 1 the stored things and the references; blocks 2 to 7 one user
domain's stack each; and blocks 8 to 11 one hart's each, its kernel's code, page below its
stack and stack (`records/briefs/73`), and the code and page table of each user domain and
each of the program's pieces that hart enters (`records/briefs/80`, `records/briefs/133`).
Blocks 12 to 18 are the machine's program's: block 12 its stored things, block 13 its value
alone, and blocks 14 to 18 one piece's stack each, in piece order. The emulator's memory is
those nineteen blocks and one more, twenty, 1280 MiB, so the firmware's description at its
top lies in a block that holds no page. Boot's image has no
writable data, and the link fails if it has any; the script names every section the build
makes, and the link fails on any it does not place.

Boot's one way to the pages is `memory::lend`, which makes the library for the machine's
`Reach` in the machine's view, `View::Machine`, and lends it to boot's steps, which never
return. A view's pages are its stretches, one for each block that holds places, block 1's
and each hart's, each `write`'s `Shared`, which `pages`'
`Stretches` asks only for a place: a name, a page of a page table, or a hart's kernel's
instructions, never a stack or the page below one. No stretch spans boot's own block.
Every load and store through it is `write`'s, by the machine's atomic word and byte.
Neither view gives an address to write a hart's kernel's code, and no place lies on boot's
own pages, so boot writes no code page.

Boot's other way to its pages is `laid::Images`, which lends the hold and the reading of the
kernels each image's code pages whole, as one slice of bytes, by plain loads, for the length
of one call, before boot asks the firmware for any hart: that is the bulk reading of
`records/briefs/69`, decided 4. Nothing writes a code page then.

Its third is `below::BelowStack`, the page below its own stack, one byte at a time by a
volatile load or store at the machine's own address, which its first and last steps alone
use: no place lies there and no table maps it (`records/briefs/95`).

## What it stands on

The firmware, OpenSBI, which QEMU ships, the emulator under it, and the machine's counter
and timer: `design.md` lists them under what nothing watches. Boot asks the firmware for
four things, each by its own instructions: to write one whole line, and, on a stop, to set
its timer to never and to shut the machine down, in `firmware.rs`; and to start a hart, in
`hsm.rs`. The console only writes: boot has no input of any kind. A hart's kernel asks the
firmware for three, each by a routine of its own first code page, which boot reads before
it starts any hart (`hart-kernels/README.md`).

## Its lints

This is one of the packages that may hold `unsafe`, with the library for the machine, the
four harts' kernels', `write` and `user`. Its lint table, in `Cargo.toml`, allows
`unsafe_code` and repeats every other lint of the workspace. It adds two: every `unsafe`
block has a `SAFETY` comment that says why it is sound, and does one unsafe thing.

Before a change, these must pass from the top of the repository:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets
    cargo test --workspace
    cargo clippy -p sos-kernel -p sos-machine -p sos-boot -p sos-hart-kernels -p sos-user --target riscv64imac-unknown-none-elf

Running boot and the kernels is no part of the tests. It is run by hand in both builds,
with `cargo kernel` and `cargo kernel-dev`. On this emulator, with other builds and
emulators running beside it, five runs of each build, boot's last act came 1,118,000 to
1,831,000 counts of the counter after the machine's reset in the optimised build, and
12,944,000 to 23,490,000 in the unoptimised one, which was then past the start of period 1
in every run and at times past that of period 2, so that its first periods never ran. On
the measured lengths of brief 87, a period of 2,870,000 counts optimised and 5,650,000
unoptimised, thirty runs of each on a machine doing nothing else came to boot's last act at
1,120,000 to 1,226,000 counts, inside period 0, and at 16,587,000 to 17,245,000, past the
start of period 2 in every run and of period 3 in some, so the unoptimised build runs three
or four of the first six periods. Of
that, the hold of the ten images took 26,000 to 52,000 counts in the optimised build and
590,000 to 1,187,000 in the unoptimised one, and the reading of the four kernels, from
their pages lent whole, 266,000 to 453,000 and 6,860,000 to 11,480,000. The build before
the hold, taken turn about with it, which read the kernels a word at a time, came to its
last act at 1,682,000 to 3,045,000 and 17,600,000 to 25,073,000, its reading of the
kernels taking 805,000 to 1,542,000 and 12,219,000 to 15,300,000 (brief 69's hand-back).
