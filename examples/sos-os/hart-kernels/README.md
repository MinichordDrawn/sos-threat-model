# sos-hart-kernels

The four harts' kernels: one program for each hart, `h0`, `h1`, `h2` and `h3`, from one
source. `harts.md`, "The harts": each hart has a kernel of its own, built apart, knowing
which hart it is, as each user program is built knowing who it is; the four are one
package with four programs, built from one source and linked to run from one address. This
is step 5 of "How it is built, in order", the third of step 6's four parts, and step 7:
every hart, the booting one too, begins in its own kernel by the routine, sets its own
timer, and runs its own hart's entries in the period's fourteen slices, the machine's
program's among them (`records/briefs/135`),
taking every edge. In a phase the harts run their entries at once, and a hart with
nothing in a slice waits for the next edge. Boot, `sos-boot`, is a program of its own and
no kernel: with translation off throughout, it starts the other three and goes to its own
hart's kernel, and runs no entry.

## Which hart

Each program, `src/bin/hN.rs`, is a few lines: on the machine, `const HART: Hart =
Hart::HN;` and the machine half, `src/machine/`, which it includes by its path; on the host,
an empty `main`. The machine half names `crate::HART`, so a kernel cannot be built without
its hart, and the hart is an explicit type, `sos_types::Hart`, given in one place. The
library's tests hold each program to its hart, the four sources to differ in their hart
alone, and the list of which program is whose, `images::KERNELS`, to the harts' order.

Everything in which the four differ follows from that, through the data of which hart
carries which, `harts::CARRIERS`, and `parts`: every number the kernel's first code page
uses, where its own middle table lies, the words of the first tables of the user domains
its hart enters, and where the kernel is linked. The compiler works them out, where each
kernel is compiled: `src/machine/handed.rs` is the library's `routine::Own::of`, which
holds `routine::Handed::of`, and `hart_layout::HartLayout::of_hart`, each a `const fn`
tested on the host, said of `crate::HART`. No build writes them, so no build can hand a
kernel another hart's, and a hart whose numbers cannot be worked out does not compile. The
words of the domains another hart enters are read by nothing a kernel runs, so the compiler
leaves them out of its image: each image holds those of its own hart's domains alone.

`handed.rs` is the one file of the machine half that names the hart, an `Own` or a
`Handed`, and **no call of the library names a hart** (`records/briefs/65`, decided 1): the
machine a kernel hands the library's order and its stop says which hart it is by the
library's `routine::Whose`, which `handed.rs` implements for each, with `handed::OWN`. So a
kernel cannot ask as another hart by changing a call, nor be handed where its middle table
lies apart from which hart it is.

**That no other file names a hart is held by a rule of spellings, not by a type**
(`records/briefs/71`, decided 2). The language gives no structure for it across two
packages: the makers of an `Own` and a `Handed` are the library's, a package of its own,
and a public item of a library is named by every module of every package that takes it; a
library can take a thing only one file of this package makes only through a trait, and
any file of this package may implement a trait for a type of its own. So this package's
build, its `hart` rule, refuses in every file but `handed.rs` and the four programs: the
names `HART`, `Hart`, `Own` and `Handed`; a path into a program's root, `crate::` or
`super::super`; `extern crate`; a glob of another package's items; and any path into
another of the project's packages, by its name or by a name a `use` bound to it, that is
not one of the paths it lists, `hart::MAY_NAME`, none of which is or gives a hart, a
hart's number, an `Own` or a `Handed`. It reads text, so a name a macro makes is not seen.
A hart changed in `handed.rs` changes the first code page's numbers with it, which boot's
build refuses.

## The routine

`src/machine/routine.rs`, `_start`, is the routine a hart begins at, at the start of the
image, the same in all four, as "How a hart begins" has it. The firmware starts a hart there
with translation off, at the place in the machine's memory where its own kernel lies, with
its number in `a0`; the booting hart comes there the same way when boot goes to it, with
translation off as boot has it throughout. On no
stack, loading nothing and calling nothing, it writes the trap address, the place it goes on
at as linked; writes the status whole and closes every interrupt; compares its number with
its own; asks for order and forgets translations; and writes its own table's word. Its table
maps to run only the first run of this kernel's code pages, its instructions, at where every
kernel is linked, and not where they lie,
so the next fetch faults and comes to the place it goes on at, under its own table. There
it compares the number again, the cause, where the hart was and that the trap came from the
supervisor; reads the table's word back; forgets translations, writes the cause over,
writes the trap address, the ordinary trap entry's stop on no stack, and the one list of
registers every entry writes, which opens the timer's interrupt in `sie` with interrupts as
a whole still closed; sets its stack, and jumps into the kernel's ordinary code.

Its three places lie at distances `parts`' `routine` writes once: its start, 0; the stop
just after the write of the table's word, 0x80; and the place it goes on at, 0xc0. It has
four stops on no stack, each at a place of its own: the stop after the write, 0x80; the stop
of the comparison of numbers, 0x94; the stop of the comparisons at the place it goes on at,
0x180; and the stop of the read-back, 0x1a0. Each closes every interrupt and waits for
ever, and prints nothing. Between them, at `routine::NUMBER`, 0xb0, lies the kernel's number
the routine compares, and just after it, at 0xb8, its complement, which boot reads in each
kernel's pages before it starts any hart.

## The first code page

A kernel's first code page is fixed, and holds every instruction the kernel has that
changes what the machine does under it: every write of a register of control, every
return from a trap, every forgetting of translations, and every call of the firmware, each
at a place written once, the same in the four kernels and in both builds, every
instruction four bytes and nothing the linker may shorten, and every other byte of the
page zero:

| Place | What |
| --- | --- |
| 0x000 | the routine, its stops and the two words |
| 0x200 | the ordinary trap entry, `hart_layout::TRAP` |
| 0x300 | the entry's stop on no stack, `TRAP_STOP` past it |
| 0x380 | the wait for the edge, `WAIT` |
| 0x400 | the routine between two pieces, `AFRESH` |
| 0x500 | the way into user mode, `WAY_IN` |
| 0x700 | the opening of the timer for a kernel's piece, `OPEN` |
| 0x740 | the closing of interrupts, before a stop and wherever interrupts closed are a value, `CLOSE` |
| 0x780 | the write's place, `LINE`: in H0's kernel the call of the firmware that writes a row, a stop on no stack in the others' |
| 0x7c0 | the call of the firmware that sets the timer, `TIMER` |
| 0x800 | the end of the run, `END`: the call that shuts the machine down in H0's kernel, a stop on no stack in the others' |
| 0x840 | the silent stop, `SILENT`: the one routine every stop of a kernel's own code on its stack ends in |
| 0x880 | the read's place, `READ`: in H0's kernel the call of the firmware that reads what was typed, a stop on no stack in the others' |

The four calls, `src/machine/firmware.rs`, are a kernel's only calls of the firmware
(`records/briefs/63`, decided 3). Each sets the firmware's numbers by its own
instructions: the write, the debug console's, with `a0` the length and `a1` the
address the caller gives and the address's high word, `a2`, zero; the timer, with `a0` the
reading the caller gives; the end of the run, the system reset's shutdown with no
reason; and the read, the debug console's too, as the write but for its function
(`records/briefs/113`). The kernel's code past the page asks the firmware for anything
only by calling one of the four. H0 is the device's hart, `sos_parts::input::DEVICE`, said
once, which `period`'s `OUT` and `IN` are held to when the library is compiled: only its
kernel writes to the console, ends the run and reads what was typed, so only its page holds
those three calls, by the library's `routine::Device`; at the same three places the other
three hold a stop, so a kernel of theirs that called any of them would close its interrupts
and wait for ever, on no stack (`edge.md`, "The device, and its hart"). The timer's call is
in all four. The read's place lies past the silent stop, so that no place before it moved.

Its three ways out are each one place past it: where the routine's last jump goes,
`begun`, at 0x1000; where the entry's call goes, `at_trap`, at 0x1800; and where the routine
between two pieces' call goes, `at_afresh`, at 0x1c00. The four kernels' first code pages
differ in their own numbers alone: the hart's number, at acts 3 and 6 and in the word that
says it and its complement; where its stop after the write lies in the machine's memory, at
act 6; its table's word, at acts 5 and 7 and in each of the three entries; and, at 0x780,
0x800 and 0x880, the call that writes, the end of the run and the call that reads in H0's
alone.

**The trap address is the ordinary entry exactly while a trap may be an edge**: in a user
piece, in a kernel's piece with the timer open, and in the wait. It is written together
with the opening, by the one thing that opens: the wait, the opening, and the way into user
mode just before `sret`. Every entry, the routine's act 8 among them, makes it the entry's
stop on no stack first, and so does the closing every stop makes. So a fault in a kernel's
piece comes to the entry and stops that hart alone, silent, and a fault in an entry or in
a stop ends on no stack.

**At every entry the kernel writes its own table's word and every register the entry
writes before it touches memory, and sets its stack afresh.** The ordinary trap entry reads
the status first, then writes the trap address, its own table's word, the one list, makes
every general register zero but the status it read, sets the stack and calls `at_trap`.
The routine between two pieces and the way into user mode, which are come to from the
kernel's own code with the timer perhaps open, close interrupts first and then do the
same; the first makes every register zero but the three words that say which piece and
calls `at_afresh`, and the second writes every register the user piece depends on, gives up
any reservation, writes the user domain's table last of those registers, forgets the
instructions read, and only then makes the ordinary entry the trap address, makes every
register zero but the stack pointer, and returns to user mode. Nothing that was running is gone back to, and
nothing is kept in a register from one piece to the next.

**A kernel's 128 code pages are two runs** (`records/briefs/63`, decided 1): the first 112,
`parts`' `KERNEL_INSTRUCTION_PAGES`, its instructions, which its table maps to read and to
run; the last 16, `KERNEL_READ_ONLY_PAGES`, its read-only data, which its table maps to read
and not to run. No table maps either to be written. The link holds the instructions inside
the first run and begins the read-only data at the start of the second. As built for
`records/briefs/74`, the optimised build's instructions took 34 pages and its read-only
data 4; the unoptimised build's 75 and 9. With the program's pieces run by the kernels
(`records/briefs/135`) the unoptimised build's instructions take 102 pages, past the 96
the first run had, and its read-only data 8, so the first run took 16 pages of the second.

Boot's build, which builds the four, reads each built kernel, as its link will lay it, by
the library's `as_laid::kernel`, the function boot reads each with where it lies before it
starts any hart. Its whole first code page is read by the library's `built`, against the
page as designed, `first_page`, with that hart's numbers: every instruction, by its word,
so one that differs in any field is another; each number the assembler built, worked out
whole from those instructions alone; each comparison, jump and call, to its own place; the
two words; and zeros byte by byte. The rest of its first run is read by the library's two
looks, `past`, in one pass. At every instruction, read one after another from the end of
the page, each as long as its first two bits say, it refuses any write of a register of
control, return from a trap, call of the firmware, forgetting of translations, or other
instruction of the system's but a read and the wait: that look is of the code as built. At
every second byte where no instruction begins it refuses a write of the trap address, the
table's word or the status, a return to user mode, and a call of the firmware: that look
is not whole, since the numbers inside ordinary instructions make words there that read as
other writes of registers of control, and only a kernel doing wrong would run them. Either
refusal names the hart, the place, what should be there and what is. The read-only data is
not read: no table maps it to run.

## A hart's kernel

`begun.rs` is where the routine goes on into the kernel's ordinary code, and hands the
library's order of a begun kernel, `order::begun`, its machine: it looks through its own
table at each program its hart enters, by the library's `loaded::entered`, and stops that
hart alone, silent, with the first named in its four registers, unless each begins with
an instruction in its pages. Then it reads the counter, sets its timer to the start of the
next whole period, and waits for the edge: a first wait, `order::FirstWait`, made only of
what the look gave, so the look comes first by the types. It prints no line (`edge.md`,
"Once boot is over, a kernel sends rows and nothing else").

From there everything happens at traps, by the library's one order of acts, `order`, over
the machine `acts.rs` gives it, which says which hart it is: the edge, by `order::edge`; a
call or a fault of a user piece, by `order::trap`; and the next piece of an entry, by
`order::afresh`.

**Interrupts closed and open are values, one at a time, held by their types**
(`records/briefs/71`, decided 1). Each entry's routine in the first code page, the
routine a hart begins at, the trap entry and the routine between two pieces, hands its
Rust half an `interrupts::ClosedByEntry` in a register, which no Rust code of the kernel's
can make: its field is `interrupts.rs`'s alone. The Rust half uses it up, by
`interrupts::entered`, for the one `interrupts::Closed` the order is handed; a panic makes
its own of the panic's information, which only the language hands the handler, by
`interrupts::panicked`. Opening uses the `Closed` up and gives an `interrupts::Open`, and
closing, `interrupts::close`, uses the `Open` up and gives a `Closed`; none of the four is
`Copy` or `Clone`, and nothing closes or opens from nothing. So no second `Closed` lives
across an opening, no `Open` past a closing, and a stop, which takes a `Closed`, cannot be
handed one while interrupts are open. Each of the two routines of the first code page is
an item of the one function that runs it, so the two cannot be changed over. What must be
made with interrupts closed takes the `Closed`: a stop, the wait, the way into user mode,
H0's drain and H0's send, the timer. A piece's first act, the opening, takes it and gives
the `Open`, which
a kernel's piece and the two comparisons before an owner's are made with; after them the
order closes again before the wait, a stop or an entry. The wait takes only the library's
`order::Waiting`, which only the order makes, so a stop cannot be made a wait. Nothing
closes interrupts from no value: a kernel says to the library for the machine its
`Program`, where its bytes lie and its call that writes them, and not `Halts`, the
library's trait of a program that stops over a console of whole lines, which alone asks to
turn interrupts off with no value; and the library's park is gone. So every stop of a
kernel's own code on its stack ends in the silent stop (`records/briefs/106`, item 4). That
no file makes one of these values from bits is held by a rule of spellings, the build's
`nothing` rule.

**The timer is set only to an edge the clock reckoned from a reading of the counter**
(`records/briefs/71`, decided 3). The timer's routine of the first code page is held by its
type to the library's `order::Timer`, as the way in and the routine between two pieces are
to theirs, which takes the clock's `EdgeAt`, and the act that calls it takes one too. The
clock makes an `EdgeAt` only from a reading, the clock's `Reading`, the end of its slice or
the start of the period after it, or as a stop's never, `EdgeAt::NEVER`; and the clock's
reckoning, and the library's of an edge, `begin::at_edge` and the rest, take a `Reading`
and no bare number. These are types. That a `Reading` is made only by the kernel's one read
of the counter, `counter.rs`, is held by a rule of spellings, the build's `time` rule: the
clock's maker, `Reading::from_counter`, is public, since the user programs' read of the
counter calls it too, and the rule refuses it in every other file, with every path into the
clock but its two types and the name `NEVER`. Asked by the library for the machine to set
a number, a kernel calls nothing and answers the firmware's refusal, and its stop is the
library's `stop::stop_hart`, which sets the clock's never.

**Words that travel together are each a type of their own** (decided 3): the seven words
the way into user mode is handed are the library's `first_table::leaving`, each made only
from an `Admitted` by the method of its own name, and the three the routine between two
pieces is handed are the library's `begin::EntryWord`, `PlaceWord` and `PeriodWord`. Each
is laid as a register's word alone, in the register the first code page reads it from, and
each routine is held to the library's type of it, `leaving::WayIn` and `begin::Between`,
and where the second enters Rust to `begin::AtAfresh`, which takes the words in the same
order and then the entry's `ClosedByEntry`: changed over, they do not compile, and the
first code page's bytes are as they were. The library begins only this hart's own pieces: at an edge of a slice in
which this hart runs nothing, another hart's repair, the work on H1 and H3, or the out
slice on any hart but H0, or on H0 past the first half of that slice, the kernel sets its
timer and waits; a call from user mode begins the
copy only of this hart's doing. A kernel's piece is
run with the timer open, by the opening, over the pages through this kernel's own table,
which maps its own row and nothing of another kernel's: a store or a load past that row
faults, and stops this hart alone, silent. A user piece is entered only on the two
comparisons, its code and page table against two or more of their references, and then
its first table, every entry, against what this kernel expects, made from where its own
middle table lies: a user domain's first table points, for the kernel's region, at the
lower tables of the one hart's kernel that enters it, so a trap from its piece comes here.
An expected table is made only of a domain the hart of an `Own` enters, the library's
`first_table::Enters`, which only an `Own` gives, by its type; that a kernel's files hold
no `Own` but their own, the machine's, is the build's `hart` rule, a rule of spellings. So
a kernel can make an expected table for no other domain by its type and that rule
together.
H0's kernel makes the send in the out slice.

**A stop stops one hart, and sends nothing.** A fault or a panic in a hart's kernel stops
that hart alone, by `stopping.rs`, the library's `stop::stop_hart`: handed interrupts
closed by the closing, its timer set to the clock's never, and the four registers of its
reason, `silent::registers`, given back; and `silent.rs`, the silent stop at 0x840, the
library for the machine's `silent_stop!`, loads them into `t3` to `t6` and waits for ever
with every interrupt closed (`edge.md`, "A hart that stops sends nothing"). The tool beside
the machine reads them there. The others go on, find its answers and its vote missing, and
record nothing from then on. The run ends only where H0's send asks the end: the order
makes the end of the run of the send's end asked, and `stopping.rs`'s `end`, the
library's `stop::end`, shuts the machine down after the send's rows and its leaving, and
prints nothing; a shutdown the firmware refuses stops H0 silent, for that
(`records/briefs/115`). No count of periods stops a hart. A run in which H0 has stopped, or
has no permit, does not end by itself. A timer the firmware will not set, or a row the console refuses, stops the hart
alone too. Three stops do not reach the silent stop, as before: a stop on no stack, the two
faults that come round for ever, and a hart that begins with translation off in boot's
first code page.

**No stop reaches the console.** The library's stop is handed a machine, `stop::Stops`,
that is no console, so it has nothing to write to, and the silent stop never comes back:
that much the types hold. A kernel can make no console of whole lines: the library's is a
program's that says `Halts`, which a kernel does not. That no file of this package but the
send's, `acts.rs`, and the console's own, `program.rs` and `firmware.rs`, names a way to
the console is held by a rule of spellings of this package's build, `console`, over its
twelve names: the send's way out for rows, `Screen`; this kernel's call for a row,
`RowCall`, and the library's type it is, `Call`; the library's console of whole lines,
`Console`, and the way out as lines, `Lines`; the library's trait of a program, `Program`,
and this kernel's, `Kernel`; the write's place, `line`; and the read of the console, H0's
drain's way in: the library's trait of a program that reads, `Reads`, its way in over it,
`Typed`, this kernel's, `TypedCall`, and the read's place, `typed` (`records/briefs/113`).
So a stop's file cannot write before it stops, nor any file but those three take what was
typed. And in the kernels of H1, H2 and H3 the routines at the write's place and the read's
are stops on no stack.

## Time, traps and user mode

The counter counts `sos_clock::RATE` a second. A period is cut into slices, one for each of
`period`'s slices (`harts.md`, "One period, on four harts"): in, the first look, the
program's first look, the work of each row of the step table, the program's work, out, the
second look, the program's second look, the vote, the record, and each hart's repair, H0
to H3 (`edge.md`, "A period, with the edge"; `records/briefs/135`). With one row, one
program and four harts there are fourteen. Each kind of slice
lasts its own length, measured, and a period lasts them all together: the lengths, and the
table of where each slice starts, are the clock's, one for each build, and a kernel takes
the one its build chose, `sos_clock::THIS_BUILD`, as the observers' programs it enters do
(`records/briefs/87`). Nothing holds the period, the slice or a count of anything: every trap works it
out from the counter again. At the edge a kernel reads the counter once, and
`begin::at_edge` says, for its hart, what that one reading begins, by `period`'s one
function of the slice and the hart: in period 0, nothing; in a slice in which its hart runs
an entry, that entry's first piece, with that reading's period; in a slice in which it
runs nothing, the wait; in the in slice, the drain on H0, and in the out slice, the send on
H0, each where that one reading lies in the first half of the slice, and otherwise the
wait. No period is a stop. So at the edge of a look, the vote or the record all four
harts begin their own entries at once, at the work's H0 and H2 begin their doings, at the
program's work H2 begins the program's doing, and a repair slice is one hart's. Where a
hart runs an entry of the kernel's scope then one of the program's, in the vote, the
record and its repair, the program's begins where the kernel's ends, in the same slice; in
the program's first look a member's hart runs the OS member's entry for the program in the
first half, setting its timer to the slice's middle, and the program member's look from
the middle. Nothing makes a hart wait for another: the edges are the only order between
them. Before anything it begins, it sets the timer to the end of the slice, or of its
half; a stop sets it to never.
The slice a trap runs is the one the counter is in, not the one the timer was set for, so a
slice whose trap is late runs with what is left of it, and a slice wholly missed is not
run. A trap taken as the edge while the counter still names a slice begins that slice's
entry again from its first piece, which is safe by what is stored.

A piece's first act is the opening, so the edge ends it wherever it is. Then `mode::way`
says, from the piece alone, how it is begun: an owner's piece is entered in user mode; a
piece of the kernel's own is a `run::Run`, which runs over the memory by
`period::run_piece`, or for the program's by `period::program::run_program_kernel`; and
the program's step's copy is run only where the step's call is taken in the first half of
its slice. Then the kernel takes a fresh reading, and only then is the next piece
chosen: where its entry goes on, `begin::after` gives from that reading the next piece of
its entry, if the reading still names a slice in which this hart runs that entry, in the
piece's period, and the
routine between two pieces begins it on an empty stack. A piece the store stopped stops
the hart, silent, with the piece's words in its four registers: a store's stop is the kernel's own map, table
or writer found wrong. Of `period`'s ways to run a piece the library names `run_piece`,
`run_send_with`, `run_drain` and `run_program_kernel` alone, each once, in its `run.rs`, and this
package's build refuses a source that names any.

H0's drain (`edge.md`, "Input") runs with interrupts still closed from the trap, so no edge
cuts it, and begins only where the reading at its trap lies in the first half of the in
slice, the first of every period: that reading alone makes its leave, the library's
`begin::In`, which cannot be copied, and `acts.rs` hands it to the library's `drain::drain`,
which spends it. It is `period`'s piece, run over the memory: it reads the third input copy,
and unless that is of this period asks the pages' way in once and writes the three copies,
each of its period. The drain's store is made by the pages' `Memory::reading` with
`program.rs`'s `TypedCall`, the library for the machine's `typed::Typed` over this kernel:
it hands the firmware the drain's sixteen bytes on H0's stack by their place in the
machine's memory, one call of the routine at the read's place, and answers the count the
firmware gave (`records/briefs/113`). A call the firmware refuses stops H0, silent, with
the drain's words and the row `0x090a`; an answer above sixteen stops it with `0x0909`,
nothing written. With nothing typed every copy holds count zero. Every other piece's store
is made by `Memory::without_device`, with no device behind it, which answers that nothing
was typed; the library's drain takes no such store, so the drain cannot be handed one
(`records/briefs/115`, decided 4).

H0's send (`edge.md`, "The send") runs with interrupts still closed from the trap, so no
edge cuts it, and begins only where the reading at its trap lies in the first half of its
slice. It is `period`'s piece, run by the library's `send::send` over the memory, and each
row it gives is a row of the screen at its place, handed to the firmware in one call of its
88 bytes where they lie on H0's stack, through the routine of H0's first code page that
writes (`program::RowCall`, the library's `screen::Call`), in `period`'s one order: the
status's four rows, what H0's gate read, and, with a permit and the two sides agreeing, the
value's two rows below them, in the order the scan gives for the period, each worked out
once from each side's slot and compared as the last act before it is handed out; and then
the lower screen's, with the menu shown its rows and the period's group of the scan, with
bonk shown, with H0's permit for it, its rows that changed and the group, as its slot holds
them (`records/briefs/141`). Each row is the terminal's code for its place, then 80
cells, and no newline; as text, one period's, the menu shown:

    ESC[01;01H status of period 00000000000000000003 lower: menu
    ESC[02;01H permit for 00000000000000000002, sides agree
    ESC[03;01H before: all yes for 00000000000000000001
    ESC[04;01H
    ESC[06;01H value: typed 00000000000000000000 last ................................ end no
    ESC[05;01H value: counter 00000000000000000002
    ESC[07;01H SOS OS
    ESC[08;01H
    ESC[09;01H > bonk <
    ESC[10;01H > exit
    ESC[16;01H
    ESC[17;01H
    ESC[18;01H

(each with the spaces that make it 80 cells, and no space after the code; period 3 is odd,
so its scan begins at the value's second row, and its group is the lower rows 9 to 11).
Where a first
answer H0 read names its own kernel's code or page table, it sends nothing. A row the
firmware refuses, or writes only part of, stops H0, as a refused line did. The send uses
nothing of the library's lines.

Before every entry of a user piece a kernel makes two comparisons, in this order, each
anew: the domain's code and its whole page table must each equal two or more of their
three references, compared where they lie, through the kernel's own table, by
`agreed::compared`; and then the whole of the domain's first table, every entry, with what
this kernel expects of it, `first_table::Expected`, in one comparison of the page's bytes:
the entry for the kernel's region made from where this kernel's own middle table lies, the
entries for the table's region and the domain's own from `parts`, by the library's build,
and every other entry zero. Only where both pass is a `first_table::Admitted` made, the one
thing the way into user mode takes; otherwise the piece is not entered, and the hart waits
for the edge. A user piece ends in one of three ways. From user mode the kernel reads the
counter and then whether the timer has fired. Fired: the edge, whatever else the trap was.
A call, not fired: where this hart runs a doing in the slice that reading names, that
doing's copy is begun with the reading's period; otherwise the wait. Anything else, not
fired: the piece is ended, the hart does not stop, and it waits for the edge. An interrupt
that is not the timer's stops the hart, from either mode. Nothing of the piece reaches the
kernel but what it wrote to memory: the trap entry makes every general register zero but
the status before any Rust code runs.

The firmware does not hand every fault of user mode to the kernel: an instruction that is
not one comes all the same, by the firmware passing it on, and for some the firmware first
prints a line of its own. Whether the machine has the hypervisor's registers is one piece
of data, `hypervisor`: where it says none, neither `hstatus` nor `hie` is written, those
writes not being assembled.

What a hart's kernel and boot both need of the machine is the library for the machine,
`sos-machine` (`machine/`), which both use: why a hart trapped, a row handed to the
firmware in one call, the list of registers every entry writes, the pages in one view, a
stop on no stack and the silent stop; boot's console of whole lines and what boot's
stopping needs are in it too, for boot alone. What differs, where bytes on a kernel's stack
lie in the machine's memory, how a row is written and how what was typed is read, the
kernel says by `program.rs`, which the library asks: by the write's place and the read's of
its first code page. The pages
through this kernel's own table, `memory.rs`, what closes interrupts, and the counter and
the timer's flag, are this package's own. No file is taken by its path from another
package, which this package's build refuses, by the library's `own_files`.

## How they are built

    cargo hart-kernels
    cargo hart-kernels-dev

build the four for `riscv64imac-unknown-none-elf`, the first by Cargo's profile `release`,
the second by `dev`. Boot's build runs the first for `cargo kernel` and the second
for `cargo kernel-dev`, each in a folder of its own, and its link lays each image whole in
that hart's kernel's code pages, 128 of them, in that kernel's own block, the rest
zero: the library's `images`. This package's build starts no other build: it takes the
library, whose build starts none, so it builds nothing of boot's.

`build.rs` says once whether the build is for the machine, and if so sets the `machine` cfg
and links each kernel by itself, by `hart.ld`, into one ELF file, whose loaded bytes, from
the first, laid by boot's build as a flat file, begin with the byte linked where every
kernel is linked to run from; the file also carries the lengths of the kernel's clock as
symbols, which the script asks for by name, from the library's `carried`, and which boot's
build holds to boot's own (`records/briefs/103`, decided 4). It writes none of the kernel's
numbers. The script's numbers are not in it: the build writes them into `layout.ld` in the
build's own folder from the library's `hart_layout`, which works them out from `parts` for
each of the four and gives them only if the four agree. The script places the routine
first, then each routine of the first code page and the three ways out of it, each at its
distance, and the linker fills what lies between with zeros and refuses to move a place
backward. The link holds that the stop after the write lies at the routine's second
distance and the place it goes on at at its third, on a multiple of four; that the place it
goes on at is linked where the routine's act 1 sends traps, a number the code carries;
that the word that says the kernel's number and its complement lie at their own distances;
that the ordinary trap entry lies where the wait, the opening and the way into user mode
say traps come, a number the entry's own code carries, `trap_entry_ordinary`; that
`begun`'s, `at_trap`'s and `at_afresh`'s own labels lie at their distances, and what lies at
each ends before the next; that the instructions end inside the first run of its code
pages, and its read-only data begins at the start of the second and ends inside it; and
that it holds nothing it writes. What the first code page holds, byte for byte, is held
by boot's build, which reads it. It fails on any section the script does not place. For the
host and the machine alike the build refuses a kernel whose code names any of `period`'s
ways to run a piece, by the library's `program_runner`, or takes a file by its path from
outside its own `src/`, by `own_files`; and, by rules of its own, a file of the machine
half but `handed.rs` that names a hart, a hart's number, an `Own` or a `Handed`, by naming
of the other packages only the paths the rule lists (`hart`); a file but `acts.rs`,
`program.rs` and `firmware.rs` that names `Screen`, `RowCall`, `Call`, `Console`, `Lines`,
`Program`, `Kernel` or `line`, a way to the console (`console`, `records/briefs/101`,
decided 3); a file that names of the clock anything but its two types, `EdgeAt` and
`Reading`, `NEVER`, or the maker of a reading anywhere but in the read of the counter
(`time`); a file that makes a value without its maker (`nothing`); and assembly but as
`assembly::FILES` says it once (`assembly`, `records/briefs/106`, item 3): each file that
may hold assembly, the macros that take or make assembly text it may name, the first word
of every statement its text may hold, and the labels of the first code page it may name.
Every other file names none of those macros; a statement of another instruction, a string
in such a file that is no assembly text handed to its macros, no section's name and no
convention, and any string of any file that names one of the link's numbers of the first
code page or a label of the page not its own, are refused. So the counter's file holds
`rdtime` and nothing else, the timer's flag's `csrr`, and no string names the write's
place, `kernel_line`. These are the rules of `build/` (`records/briefs/71`, decided 2 to
4), which read each file as tokens, comments left out, and are tested by the package's test
`tests/spelled.rs`. The `nothing` rule refuses these names: `transmute`, `transmute_copy`,
`transmute_unchecked`, `union`, `zeroed`, `uninitialized`, `uninit`, `uninit_array`,
`MaybeUninit`, `assume_init`; every way to make a pointer, `as_ptr`, `as_mut_ptr`, their
ranges, `addr_of`, `addr_of_mut`, `from_ref`, `from_mut`, `null`, `null_mut`, `dangling`,
`dangling_mut`, `NonNull`, the `without_provenance`, `with_exposed_provenance` and
`from_exposed_addr` families, `cast`, `cast_mut`, `cast_const`, `from_raw_parts`,
`from_raw_parts_mut`, `slice_from_raw_parts` and its `_mut`; the reads and writes through
one, `read_volatile`, `read_unaligned`, `write_volatile`, `write_unaligned`, `write_bytes`,
`copy_nonoverlapping`; `global_asm` and `llvm_asm`; `invalid` and `invalid_mut` where they
make a pointer, called, named by a path, given another name or named in a `use`, and not
where they are a variable's, an argument's or a field's name alone (`records/briefs/83`,
decided 8); and `*const`, `*mut`,
`&raw`, `static mut`, a block of foreign items and `extern crate`; `asm!` and `naked_asm!`
but in the files `assembly::FILES` lets name each, and a naked function that its attributes
place in no section of that page. All are rules of spellings: they read the source as
text, so a name a macro makes is not seen, and a number in assembly text is not read as a
place.

## Its lints

This is one of the packages that may hold `unsafe`, with boot, the library for the
machine, `write` and `user`. Its lint table, in `Cargo.toml`, allows `unsafe_code` and
repeats every other lint of the workspace, and adds two: every `unsafe` block has a
`SAFETY` comment that says why it is sound, and does one unsafe thing. Its `unsafe` items,
every one:

- the twelve naked functions of the first code page, each in a section `hart.ld` places
  there: the routine, `routine.rs`; the ordinary trap entry with its stop, `trap_entry.rs`;
  the wait, `wait.rs`; the routine between two pieces, `afresh.rs`; the way into user mode,
  `way_in.rs`; the opening and the closing, `interrupts.rs`, and the silent stop,
  `silent.rs`, each an item of the body of the one function that runs it; and the four
  calls of the firmware, `firmware.rs`, the write's and the read's each an `unsafe fn` whose
  caller holds the bytes it names;
- the unmangled names and placed sections of `_start`, `trap_entry`, `begun`, `at_trap` and
  `at_afresh`, which the script holds at their places, and the placed sections of the other
  routines;
- two `asm!` blocks, the read of the counter, `counter.rs`, and of the timer's flag,
  `fired.rs`, each one instruction that reads a register;
- and `program.rs`'s implementations of the library's `Program` and `Reads`, each an
  `unsafe impl`, which say where bytes on the stack lie, which call writes a row and which
  reads what was typed, with the traits' `unsafe fn write` and `unsafe fn read` and the one
  `unsafe` block of each, the call of the routine at the write's place and at the read's.

Nothing else of a kernel's holds `unsafe`; what boot and the kernels share of the machine
holds its own, in the library for the machine.
