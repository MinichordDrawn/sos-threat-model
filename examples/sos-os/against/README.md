# sos-against

The kernel against the simulator, round by round (`harts.md`, "How it is built, in
order", step 10; `records/briefs/79`). A program on the host that runs the built kernel
in the emulator and the simulator beside it, stops the machine in every period's in slice
and in the second half of its last slice, H3's repair (in the period whose send asks the
end, only in the in slice), holds every row the machine sent in that period to what
the simulator sent, in order, each whole at its place (`edge.md`, "How it is built, in
order", steps 2 and 3), reads every stored thing from outside by the machine's own
addresses, and holds it to the simulator's state at the end of the same period, name by
name, the machine's program's things among them, held to the simulator's system with the
machine's program, bonk (`records/briefs/135`, decided 9; `records/briefs/141`, decided 8).
It adds nothing to the
kernel and turns nothing on in it: the kernel held is the file `cargo kernel`, or `cargo
kernel-dev`, runs.

From the top of the repository, with QEMU on the path:

    cargo run --release -p sos-against -- kernel 6
    cargo run --release -p sos-against -- kernel-dev 6
    cargo run --release -p sos-against -- kernel 6 SEED
    cargo run --release -p sos-against -- kernel 6 SEED FAULTS
    cargo run --release -p sos-against -- kernel 6 SEED FAULTS input
    cargo run --release -p sos-against -- measure kernel 20 3

The last is the measure of a period, below, which holds nothing to the simulator.

The first word is the alias whose build is held; the program builds it by that alias's own
words from `.cargo/config.toml` and starts the emulator as the runner there does, with the
emulator's debug stub open and the machine held before its first instruction, and its
input a pipe the program types into. The second is how many periods are held from the
machine's first, three at least: no period stops the kernel, and the program ends each
run by the end key (`records/briefs/115`), unless a script's own keys choose `exit` first.
With a seed alone, the run with nothing wrong is
typed with bytes the seed draws before the end key; with the word `typed` and words
`N=HEX`, it is typed by that script, after each period `N` the bytes `HEX` says, at most
sixteen, all before the period three before the last. With a seed and a count, it draws that
many faults of a stored thing changed from the simulator's own list and runs each in an
emulator of its own, typing in each bytes the seed draws; with the word `input` after them,
every fault is drawn among those of an input copy that land after their period's drain and
before its step, after a clean period, where the copy holds what was typed
(`records/briefs/123`, item 4). It says of every period whether every name was held, and
the rounds each observer of both scopes holds, the kernel's and the program's, with the
program's state as bytes (`records/briefs/135`, `141`), and what the kernel's value says is
shown, the menu and its mark or bonk (`records/briefs/138`); it says
how many of
the faults drawn were of the program's things; it prints
every difference whole, says how many bytes it typed and how many the copies held, says how
each run ended, and ends every emulator it starts that did not end by itself.

## How it holds

The console is heard as bytes, as they come, and never left unread (`heard`). They are
cut at every code that places a row, of any two digits; each piece, from one code to the
next, must be exactly a row: its code for a place the screen has and then its 80 cells,
each a printing byte, so a byte more or fewer is a difference, and so is a place the screen
does not have. Nothing is trimmed. What comes before the first row's code is boot's to the
end of boot's clear code, its last line's end, which ends with the code that hides the
cursor (`records/briefs/122`), and is not held; a byte between that code
and the first row's code, or a boot that sent no clear code, is a difference
(`records/briefs/106`, item 1). The machine's first period is the one the status's first
row names, the first row the machine sends. Then, period by period, the machine is stopped
quiet in the period's last slice and every byte heard since is cut into rows: a byte before
the period's first row's code, or a piece that is no row, is a difference, and so, where
they are all rows, are rows that are not the rows the simulator's send handed out in that
period, in order, each at its place. The leaving, the one thing a kernel sends that is no
row (`records/briefs/115`, decided 3), is heard as the firmware sends it, its newline after
a carriage return of the firmware's own: `ESC[24;01H`, the code that shows the cursor,
`ESC[?25h`, and `0D 0D 0A`. Heard in a period
whose rows are read, it is a difference.

## How a run ends

The program types (`typing`), with the machine held stopped at a period's end, into the
emulator's input: the end key, 04, after the period two before the last asked for, so it
is drained in the next, chooses `exit` from the menu there and is asked by the last
period's send. Where a program is shown, the end key only brings the menu back
(`records/briefs/138`, decided 2), so after the period three before the last the program
reads what is shown from the kernel's value in the machine's memory, for the round three
or more harts hold, both sides' slots alike, and where it says a program it types the end
key alone then too; it types nothing else after that period, so nothing chooses a program
the last end key would only leave. With a seed, before that, after each period, up to
sixteen bytes drawn from every value but 04, the emulator's escape 01, the carriage return
0D, which the runner's way drops, and the menu's key down, `s`, so no drawn byte chooses
`exit`; or a script's bytes. It never types after the last end key. Every period's input
is taken where its drain has written the copies, in the second half of its in slice (or at
a fault's place, below), and the simulator runs the period with that input before the
machine reaches its send, so the end is heard in whichever period the simulator's send asks
it: a script that moves the mark to `exit` and chooses it, as `s` and a space do, ends the
run there, before the periods asked for are done (`records/briefs/144`, "What to build",
4). In the machine's first period, stopped where its first row came, past its in slice,
the copies are read where it stands. Where the simulator's send asks
the end, the machine is let go on and heard to the emulator's end: that send's rows, then
the leaving, then nothing, and the emulator's own end with a status of success. Rows that
differ, bytes that are no row, no leaving, bytes after it, or an end that was not well are
differences; a machine that sends nothing and does not end within a minute is a failure.
Where the last period's send asks no end, the run does not end by itself: the last period is
read and held as every other, and the program ends the emulator and says so. With a fault
put in, as one that leaves H0 no permit, or one that keeps the end key from being taken
in time, that is the simulator's own end of the fault and no difference. With nothing put
in it is one (`records/briefs/123`, decided 2): the run did not end by the key it typed,
and the program says which period's send asked no end and how many of the bytes typed the
copies never held, and exits with failure. In every run, an end by the key with bytes typed
that the copies never held is a difference too. The run ends at the first difference.

What it says it read counts only the periods whose stored names were held. The last
period, where it ends by the key, is said apart: of it, the copies were held to what was
typed, and its rows and its end were heard, but its memory is not read after, since the
machine is gone (`records/briefs/123`, decided 5).

`lies` is the one function a place comes from: from `parts`, a name's page and its place in
the page, the page's address in memory, and its length in each of the two layouts. `memory`
reads every name there. `hold` holds each name that lies in one page byte for byte, and a
real thing, a piece of code or a page table, and each member's reference of one, by its
change since the run's first reading: on the machine such a thing is its whole run of pages
and in the simulator eight bytes of its own, so they are never the same bytes, by design.
At the first reading every reference must be its thing on the machine. `difference` says a
difference whole, with what each side's bytes say, decoded as the console decodes them.

What it holds is the bytes of each name, and nothing else. A name that lies in one page
takes only some of the page's bytes, and the rest of its page is read by nothing: a stray
write there, past the bytes of every name, is not seen (`records/briefs/85-handback.md`,
part 3, runs 8 and 9).

The simulator (`simulated`) is begun at boot and its clock moved on, with nothing run, to
the period before the kernel's first, so every period it stores is the machine's. A fault is
run as the simulator's own run of it runs it, through its public face, and held to that run
in every period the kernel ran: where the program's run of it differs from the simulator's
own in any name that run keeps, in any of those periods, the program refuses to go on,
which a test holds. Typed with the machine's input, the simulator's own run of a fault ends
at the same send as the machine's, where that ends by the end key within the periods the
simulator's own run is given, twelve after the fault's (`sim`'s `trial`). So a run of a few
periods ends before the eight periods after the fault's that the judge's third rule, that
the run comes back, needs: the report says that rule not judged, with how many whole periods
the run had after the fault's, the one it ended in, cut at its send, not counted
(`records/briefs/144`), and how many the rule needs, and never that the run failed it;
every other rule is judged in every period the run had (`sim`'s `judge_as_far`;
`records/briefs/131`, item 1). Where the program ends the emulator, the simulator's own run
goes on past the kernel's last period, where it is given more, and those periods are not
held.

## How the machine is stopped

`quiet` stops the machine in the second half of the slice wanted, or of its second half
where a hart begins an entry at the slice's middle, the program's first look
(`records/briefs/135`), with every hart in its
kernel's wait or stopped for good, letting it go on in steps of the host's time from below;
the counter stops with the machine. Where a slice lies is the clock's, and each build has its own clock, so
the program reads the machine by the clock of the build it holds, `runner::Build::clock`,
and not by the one it was itself built with (`records/briefs/87`). That clock's lengths are
the period this program was compiled with, `SOS_PERIOD`; so before any emulator starts, the
program reads the lengths the kernel's built file carries, boot's eleven `sos_clock_`
symbols, by the library's `elf`, and refuses to run a kernel whose clock is not the one it
holds that build by, `runner::held`, saying both clocks and their periods
(`records/briefs/103`, decided 5); then it says the period, in counts. The tests' double runs
by the tests' own build's clock. `found` is the rule for a fault's place: a place between entries is found
when every entry the simulator ran before it lies in a slice before every entry it did not;
then the machine is stopped in the slice before the first entry not run. That is every edge,
the drain run and no look, the drain being in a slice of its own before the first look's,
the work's two doings run and the send not, and the first one, two or three repair
slices: 11 of the 69 places between entries (`records/briefs/114`: no first-look place has a
look run before the drain; `records/briefs/120`, item 4: no work place has the send run
before a doing). The same rule is asked of a place between entries of both scopes, the
program's with the kernel's (`records/briefs/135`, decided 9): every edge, the drain alone,
the drain and the kernel's four first looks, the kernel's two doings, those and the
program's, the kernel's four second looks, and the first one, two or three harts' repairs
of both scopes, 14 places. A place inside an entry, and one among the
entries of one slice, are left out. `draw` goes round twelve kinds of name, the map's
eleven, the input copies the last of them, and the program's stored things, and the six
phases, drawing from the simulator's lists by its own generator: a fault of the kernel's
scope's from the list of the system without a program, run beside the program as the
simulator's run with a program runs it, and a fault of the program's from the list of the
system with the counter; or, asked, draws only faults of an input copy that land after
their period's drain and before its step, after one clean period or more. Going round, one
fault in twelve is of an input copy, and fewer of those land where the copy holds bytes
typed and not yet taken; and one in twelve is of the program's things, which the program
counts and says.

## The input copies

The three input copies (`edge.md`, "Input") are names of the map that lie each in one page,
so they are held byte for byte with every other such name, at every period's end and at a
fault's place (`records/briefs/104`, decided 8). The machine's drain asks the firmware
what was typed (`records/briefs/113`), and the program types into the emulator's input.
The simulator is given, for each period, what two copies of that period held on the
machine, by `parts`' one taking, typed into its device just before its drain: the input is
what the machine's drain wrote, not what the program typed, since how much one drain takes
is the device's matter (`records/briefs/115`, decided 5). A period whose drain was not made
has nothing typed in the simulator, and the bytes left in the machine's device are in a
later period's copies.

Those bytes are held to what was typed before they are given (`keys`; `records/briefs/123`,
decided 1 and 4). The program keeps every byte it typed, in order, by the one function that
types, `Keys::type_after`, which hands them to the emulator. The emulator's typing takes a
`ByKeys` with the bytes, which only `keys` makes, there, so nothing else in the program
can type (`records/briefs/125`, item 4). `Keys::take` is the one way a
period's input is had: what two of its copies agree on, joined in the order of the periods
to what earlier periods took, must be the first so many bytes typed, no byte changed, none
added, none left out between two taken and none out of order. Where they are not, the first
such period is a difference and the run ends there. What it gives back, a `Taken`, is made
nowhere else and is of one period, and the simulator takes no other input, nor one of
another period. A fault put into one copy leaves two that agree, so this holds with a fault
as without. In a fault's period whose drain runs before the place, the input is taken once,
at the place, and not again at the period's end.

The kernel's part, grown to seventy-two bytes with what is shown (`records/briefs/138`),
and every stage's period are held byte for
byte with every other name (`records/briefs/105`, decided 10). With a fault, the simulator
is run period by period as the machine is read, and once the run is over what it made is
held to the simulator's own run of the fault typed with the same input; where they differ
the run is refused.

## A stopped hart

A hart that stops sends nothing: its reason is in four registers, loaded by the silent stop
of its kernel's first code page (`edge.md`, "The device, and its hart"). `stopped` is what
the program learns of it, a file of its own with one function the run calls, from two
places: the hold of every reading, at a period's end and at a fault's place, and a boot
that sends no row in its time, whose stopped harts are said. It reads where every hart is, its
program counter and its general registers. A hart at the silent stop's wait has stopped
silent: its four registers, `t3` to `t6` as `kernel`'s `silent::REGISTERS` names them, are
read back into the reason by `kernel`'s `silent::read`, and for a panic the name of its
file is read where it lies in that hart's kernel's code pages. A hart at the wait of any
other stop of its first code page has stopped on no stack, and the program says at which:
in the kernels of H1, H2 and H3 those are the places of the device's three calls too, the
write's, the end of the run's and the read's (`records/briefs/113`).
Where each waits for ever is `kernel`'s `first_page::waits_for_ever`. A hart at the wait of
the stop of boot's first code page, read from `kernel`'s `boot_page`, has stopped there,
with translation off: a kernel that began or went on with translation off comes there, and
every stop of boot's ends there, since boot parks nowhere else; a kernel's first code page
holds zeros at that place, so the place says which (`records/briefs/106`, item 2). Where
boot sends no row in its time, every hart stopped so is said with what boot sent. The
program runs the
kernel with nothing wrong or with one fault of a stored thing, and the simulator stops no
hart for either, so every stopped hart is a difference, said whole, and the run ends
there.

## The measure of a period

`measure BUILD PERIODS [RUNS]` (`records/briefs/144`) runs the build's kernel as built, at
its own `SOS_PERIOD`, `RUNS` times, one if not said, each in an emulator of its own, and
changes nothing of the machine but to hold it and let it go; the program must be built
with the same `SOS_PERIOD`, as for every run. It holds nothing to the simulator. It types a
fixed script of its own (`measure::Script`), said once: a space after the first period,
so bonk is shown; a key of each paddle after every period from the second, up and down in
turn, so every send has rows that changed; the end key after the period five before the
last, so the last periods show the menu, and again after the one two before the last, so
the run ends by `exit`. A run has eight periods at least.

Before the machine's first instruction it sets a breakpoint, once, at four places of every
hart kernel's first code page: the trap entry, the wait for the edge, H0's call that ends
the run, and the return of H0's call that writes a line, found in H0's code. At each stop
the counter is read, which stands still while the machine is held, and every hart there is
stepped past its place (`measure::stub`). The plain reading, with its tests, is `measure`:
an entry begins at a hart's trap at an edge in a slice, or a half of one, in which it runs
something, its lateness the reading past the part's start, the clock's; it ends at the
hart's next wait, or at H0's call that ends the run; a trap in the same part is a user
piece's call; a trap in a later part cut it. H0's drain and send trapped past the first
half of their slice go to the wait, not begun. A stop it cannot place fails the run.

The table (`measure::table`) has a line for each kind of slice, in the period's order, for
H0 and for the members' harts apart, and for each half of a slice of two halves: `First`,
the longest entry, the latest trap and how many entries, of the first period each hart ran;
`After`, the same of every later period; `Cut` and `Not begun`, counted apart from the
figures; `Rule`, the line's longest and latest of any period added, doubled and rounded up
to ten thousand counts, by the clock's README's rule but of each line apart: it takes the
line's own latest trap, where the clock's README takes the latest trap kind-wise, the latest
of every line of that kind, so a line's `Rule` may be less than its kind's length by the
README's rule; and `Build`, the length the build has. Then each count of rows a send wrote, with how many sends wrote it, the longest of them
and the longest to its last row. Each run's table is printed, then all runs' together. The
machine is busy with the stub, so a measure on a busy host is no measure of a length.

## The emulator

`emulator` is the one trait the run is written against. `qemu` is the real one, speaking
the debug stub's protocol (`gdb`, plain logic) over the host's loopback, in the machine's
physical memory. The counter is read where QEMU's `virt` machine shows it, and where each
hart is from its registers, which the stub gives a hart at a time: a hart waits when its
program counter is in its kernel's wait (`kernel`'s `hart_layout`), and has stopped where
`stopped` says. The tests have
a double, whose machine is the simulator laid at the machine's addresses; a hand changes a
byte of it to show that the holding fails and says so, and a double can have a hart stopped
from a period on. Tests start no program.

The crate runs on the host, uses `std`, has no `unsafe`, and depends on `types`, `parts`,
`period`, `clock`, `kernel`, `sim` and `console`, and on nothing from outside.
