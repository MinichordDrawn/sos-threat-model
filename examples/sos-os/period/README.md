# sos-period

One period of `protocol.md`, cut into pieces as `spaces.md` cuts it, and written once for
the simulator and the kernel. An entry is one or more pieces, and a piece runs in one
domain, to its end, and nothing of it is kept but what it wrote: a look, a vote, a record;
a doing's check and fill, its step and its copy; a repair slice's kernel part and a
member's step 4. Each piece begins from memory alone: it reads through a store, hands the
rules what it read, and writes what they say through the same store, in the order the
page gives. The simulator runs the pieces over its array; the kernel runs them over its
memory.

The face is what a kernel needs and no more. `Piece` names a piece, its entry, phase, hart
and `Domain`: a kernel's piece is of its own hart's kernel, `Domain::HartKernel`, and writes
as that hart's kernel. `Piece::next` is the piece that
follows it in its entry: the step after
a fill, the copy after a step, a member's step 4 after its hart's repair slice. It is a
fixed function of the piece, so no piece names another, and a kernel entered by a call
from user mode finds the next piece there. `Entry`, `schedule` and `ENTRIES` name the
entries and their order.

`SliceFor`, `slices` and `SLICES` name the slices of a period and their order (`harts.md`,
"One period, on four harts", as `edge.md`, "A period, with the edge", changes it, and
`programs.md`, "A period, with a program", as `records/briefs/135` places it): in, the
first look, the program's first look, the work of each row of the step table, the
program's work, out, the second look, the program's second look, the vote, the record, and
each hart's repair, H0 to H3, fourteen with today's tables and one program, worked out from
the lists and written nowhere. The line's slice is gone. `SliceFor::runs` is the one
function, of the slice and the hart, that says what a hart runs there, a `Runs`: nothing;
one entry, of the kernel's scope or the program's; an entry of the kernel's scope then the
program's; or two of the program's, one in each half of the slice. Its observer's look; in
the program's first look, on the coordinator's hart the coordinator's look for the
program, and on a member's the OS member's entry for the program in the first half and the
program member's look in the second; the doing of that row that is its own, or nothing; in
the program's work its doing on H2 and nothing on the rest; in the in slice the drain on
`IN`, H0, and in the out slice the send on `OUT`, H0, and nothing on the rest; its look in
the program's second look; its vote then its vote for the program; its record then its
record for the program; and its repair then its repair for the program in its own repair
slice and nothing in another's. No table of it is stored. Within a phase the harts run
their entries at once, and no entry of a phase reads what another of that phase writes, so
their order does not matter; repair is the one phase cut one slice to a hart. The clock
places the slices in time and makes a slice only from a reading, and the kernel and the
observers' programs both take what a hart runs from there. The tests hold the function to
`harts.md`'s table, written out, and to the schedule: run slice by slice and hart by hart,
the entries are the schedule in its order, each in one slice and one hart's, its own.

`Period` is a period that runs. It cannot be made of period 0: at boot every answer, vote
and stage's period holds period 0, which would read as this period's, so no piece may run
then, and every piece that takes a period takes a `Period`. Whoever begins pieces makes
one from the clock, and in period 0 begins none.

`run_piece` runs one piece and gives back `Ran`, by value: what it `Did`, and its `End`:
its entry goes on, or ends, or it was stopped, by the store or by a fault of `period`'s.
`run_step` runs a doing's step with no period, since a step in user mode may not read a
clock; `run_piece` runs a step the same way. `run_observer` runs an `ObserverPiece`, a type
with a value for an observer's first look, its second look and a member's step 4 and for
no other piece; `run_piece` runs those three by it, and an observer's program runs it
alone, so its image holds no kernel's and no step's code. All three are `#[must_use]`. `run_entry` runs an
entry's pieces one after another, for a caller with no user mode: just before each piece
it asks `begins` how it is begun, a user piece not entered is not run and ends its entry
there, and a stopped piece runs no later piece and the entry is given back as stopped. A
kernel that leaves for user mode must not call it, since it runs every piece in the
caller's domain. `at_boot` gives what
every name holds at boot, handed a `BootName`, which says the layout of the place it fills:
a `Name` in the simulator's packed run, or a `OnePage` of `parts` on the machine's pages,
which is never a real thing's, so a real thing there is refused by type and every place
is its layout's length. `Fault` is what stops a piece from `period`'s side.

A `Store` lends no memory (`harts.md`, "No reference into the pages"). It is, by name, over
a `Layout` of `parts`, which says how long each name is: `word`, a round number or a
stage's period, read once; `twice`, any other small thing, copied into memory the piece
owns twice, the second begun after the first has ended, `Seen::There` where the two agree
and `Seen::NotThere` where they differ; `equal`, two pieces of code, page tables or
references compared where they lie; and a write and a copy. The layout is the simulator's
map, every name a few bytes, or the machine's pages, where a real thing and a member's
reference of one is its whole run. Every length a piece reads or writes is the store's
layout's: `read` holds each read to it before the store is reached. A thing of one word is
read once, by `word`, and `small` does not build for an array of one word. A slot's bytes
and a stage are copied out twice whatever their length, and a part of one word does not
build (`carry`), so no small thing of one word is asked twice. `equal` is asked only of
fixed things: of code and page tables, which the store over the pages compares where they
lie; in the simulator each is one word, which it reads once and compares. No small thing
of more than one word is read once. A store's write takes a `Writing`, the
writer, the place and the bytes as one thing, which only the crate's one write makes,
after it has held the running piece's writer to the place's writer in the piece's phase,
as `Name::written_by` in `parts` gives it, and the bytes to the place's length. The
`Writing` borrows its bytes, so a store cannot keep one. A store's copy takes a `Copying`,
the writer, the place copied from and the place written, which only the crate's one copy
makes, after the same check on the place written and a check that the two are one length.
Repair's steps 3 and 4 copy a piece of code, a page table or a reference back by it: the
store writes the one from the other where both lie, so nothing holds a thing's bytes.
Repair's step 2 writes a slot from the copy of it its rule was handed, and reads it no
second time, so what it writes is what the rule decided on. The
piece a write is made as is the piece being run: only `run_piece` and `run_step` make the
token that names it, and every write takes that token. Neither check is public.

What a piece copies out is on its own stack: an answer or a vote of eighteen bytes, a label
of seventeen, a slot's bytes or a stage of the largest part's size, each in storage sized
when compiled. A small thing whose two copies differ is not there, and each reader says
what that is, in `there`: an answer or a vote that is absent, which is bytes of the pattern
that no kind decodes; a slot that does not hold its round; and, at a step or a copy, a
stage's bytes not there, a result that is missing, which writes nothing. A piece of code or
a page table is never copied out: `held` puts each question a rule asks of a `FixedView`,
whether two copies are equal, to the store, and a stop the store meets ends the piece with
the rule's answer unused. After a stop each question is answered not equal and the store is
asked nothing more, which `held`'s tests hold though no answer then is used.

A piece copies out only what its rule looks at (`wanted`): a look, slot r of the instances
its rule compares, or the other slot of those its second look reads; the check and fill and
the copy, the label of its side's slot r alone; repair, slot r of every instance. A slot
not copied out is handed to the rule as a slot not there, which no rule looks at. So within
a phase no entry reads what another entry of that phase writes, as `protocol.md` says. The
tests hold each piece's reads to a list written out from `protocol.md`, hold that no entry
reads what another of its phase writes, clean and with the first byte of any one name
turned over before any phase, and hold each rule to the same answer handed what its piece
copies out or every slot. Others hold every piece to its domain's leave, the copy's three
ways of ending before it writes among them, each run alone: with no permit, told not to
copy, and its stage not there (`within`).

**The drain** (`edge.md`, "Input") is H0's entry in the in slice, first in every period,
one piece of H0's kernel's, in the first look's phase of `types`, the earliest it has: no
look reads a copy and the drain reads nothing a look writes, so the phase's rule holds. It
reads the third input copy, copied out twice; if that decodes and is of this period, the
drain was made and does nothing, once in a period, held by what is stored, as a look is.
Otherwise it asks its store's way in, `Store::way_in`, once, for up to sixteen bytes into
sixteen of its own that are zero; holds the answer, a bare number, to a `Count`, and an
answer above sixteen is `Fault::AnsweredMore` and stops it with no write; and writes the
three copies in order, each one write of `InputCopy::new`'s bytes, with zeros past the count
and its period last. It does so in every period, typed or not. `run_piece` runs it as any
piece, which the simulator does, and `run_drain` runs it alone, which the kernel names
once, with the leave only the edge of the in slice makes. What it did, `Drained`, says
whether the third copy said it was made and what the way in answered. Every store has a way
in: the simulator's is its device, and the pages' on the machine at this step makes no call
and answers none.

**The send** (`edge.md`, "The send") is H0's entry in the out slice, one piece of H0's
kernel's, in the work phase of `types`, the last phase that ends before it. It reads, in
the page's order, H0's own copies of the four votes and the four second answers, which are
still the period before's; its round number and its own copies of the four first answers,
for the permit or the reason, by `rules`' one function, a permit it spends as every taker
does, against its period, H0 and the round H0 holds, so its status says a permit only of
one spent, a `rules::gate::Spent`; and with that permit, side A's and side B's slot for the
round, every part, label and bytes, each copied out twice. That reading is `send::spent`'s,
which is handed the permit spent and reads by the round it gives; the gate works the sides
out of it, and it alone makes the value's two copyings-out, a `Twice`, whose fields are
private to it, so neither comes of a permit unspent or of a reading of the send's own
(`records/briefs/120`, item 2). The two sides are read once into one pair, each by its own
side, and the gate and the copyings-out are both made of that pair, which no call names a
side of, so neither can be made of one side twice (`records/briefs/125`, item 2). A permit
that did not spend
would send nothing; made of those three, it always spends. It writes
nothing stored: `run_send` runs it over a store it may only read and with no `Running`, and
the one write refuses it too. It gives back a `Sent`, a struct over an option and not an
enum, since its rows are many times larger than nothing: nothing at all where any first answer
it read names H0's own kernel's code or page table; otherwise the status as a value, which
says who has the lower screen and, for a program with no permit, whose answer stopped it,
and, with a permit and the two sides agreeing, each side's own copying-out of its slot and
what the lower screen sends (`records/briefs/141`, decided 5 and 6). In a system with a
program, `program::run_send_with` runs it, and reads the program shown: H0's own permit for
it, by the program's gate, and the slot for that round labelled for it, its rows that
changed and its bytes; `run_send` runs it in the system alone, whose menu names the
machine's program and which has none to read. `run_piece` runs it the same way and says in
`Did::Send` only whether it read all it reads: with a program's rows among it a `Sent` is
too large to ride in a `Did`. `Sent::send` hands the rows
to a `WayOut` in the one order, written once for the simulator and the kernel: the
status's rows, from the first row of the screen down, their cells made by `rules` and each
a row at its place by `parts`; then the value's rows that `parts`' scan gives for the
send's period, in its order, at the places below them, each worked out once from each
side's value and the two compared as the last act before it is handed out; a row whose
two differ is not handed out, nor any after it in that send (`records/briefs/121`); then
the lower rows: with the menu shown, the menu's rows and the scan's group, each side's
drawn apart from its own value and compared as the value's rows are; with a program shown,
its rows that changed, the lowest first and four at most, and then the scan's group, a row
of both once, as its slot held them: seven rows at most below the kernel's six, thirteen
in all. A
`Twice` keeps each side's bytes decoded apart as they are copied out, its kernel's part's
value or none, and not the bytes: with the part grown by what is shown, two copies of its
bytes made `Did`, which carries a `Sent`, too large a plain value for the lints
(`records/briefs/138`). `value`'s functions, and the rows a `Twice` gives of each side, are
the crate's alone: nothing outside `period` takes one side's rows uncompared, and the value's
rows the send hands out to be sent come only of a `Twice`, so only of a permit spent
(`records/briefs/125`, item 3). The value's rows themselves are not the crate's alone:
`parts`' `screen::shown::value` gives them of any decoded value to any crate, and the
simulator's judge makes them by its own lines. The value's first row shows the counter of the kernel's part, its
second what was typed and whether the end was chosen, as `parts`' screen lays them out;
what is shown is not sent (`records/briefs/138`, decided 9).
`Sent::send` gives back a `TheEnd`, whether the end of the run is asked (`edge.md`, "The
end"; `records/briefs/114`): asked only where every value's row the scan gave was handed
out, so with a permit and the sides agreeing, and each side's bytes, decoded apart, have
the end set, which a test holds of the two sides themselves, differing only in the end. Its
field
is private, so the send alone makes one; it is neither `Copy` nor `Clone`, so one end is
handed on once; and it must be used, so a caller that leaves it as a statement does not
build. A caller that binds it to `_`, or to a name it never reads, drops it and builds: no
lint refuses that (`records/briefs/122`, item 2), and the kernel's one caller is held by
`kernel`'s tests of its order. `Sent` itself stays `Copy`, as `Did`, which carries it, is a
plain value the simulator copies, so one `Sent` could be handed out twice; the kernel
hands its one out once. A send that asks the end hands out one thing more, after its rows and last: the
`Leaving`, `parts`' fixed bytes that leave the terminal below the screen, which only the
send makes (`records/briefs/115`, decided 3). A way out is handed each row as a
value, its place and its cells, and makes its bytes by the row's one function. The
simulator's way out keeps the rows and where the leaving came; the kernel's hands each,
and the leaving, to the firmware in one call, with interrupts closed.

A look is made once in a period: it begins by reading the last copy it writes of its own
answer, and if that is of this period it does nothing. A doing is three pieces. The check
and fill makes a permit and spends it, asks `rules::work` whether to enter, which it does
not if the stage was filled in this period already, and fills the stage: its bytes with
the pattern, then its period with this one. The step reads its hart's round number and its
side's slot for that round of every part, requires each label to name that round, runs the
step's function on its stage's bytes and writes them; it never writes the stage's period.
The step of the kernel's part, and no other, as its step row's `Run` says, reads two things
more (`edge.md`, "Taking it"): its stage's period, one word, read once, and the three input
copies, each copied out twice and the two copyings compared before either is used. A copy
whose two copyings differ is a reading not there, and the step writes nothing. It hands
the period and the copies' bytes to the step's function, which takes by `parts`' one
taking and writes the next value, or writes nothing. It reads no clock: the period is the
kernel's word.
The copy makes its permit again and asks `rules::work` again, from that permit's round and
the stage's period, for the slot and the label, and copies the stage's bytes as they now
are. A stage not filled in this period is not copied.

Whether a user domain may be entered, its code and its page table each equal to two or
more of the members' references, is one rule, `rules::repair::may_enter`, and `may_enter`
here is the one place it is asked of a store, answering `MayEnter`. Repair's kernel piece
asks it of its hart's observer before step 4, and the kernel asks it, through the same
function, of every user domain before every entry (`harts.md`, "Before any user piece is
entered"). A stop the store meets in a comparison is given back in place of an answer.

`begins` asks the same of a piece, just before it, of memory as it is then: a piece of the
kernel's own `Runs`, with nothing compared; a user piece, an observer's look, a step or a
member's step 4, is `Entered` where `may_enter` answers yes of its owner, and
`NotEntered` where it answers no. Whatever runs an entry with no user mode asks it before
every piece, anew each time, and nothing keeps an answer: `run_entry` does, and so does
the simulator's own run of an entry. A user piece not entered is not run, and nothing
after it in its entry: the kernel's pieces before it have run, as on the machine, where a
domain refused enters nothing and its hart waits for the edge. So a look not entered
writes no answer, a step not entered leaves its stage filled with the pattern and nothing
copied, and a member's step 4 not entered puts nothing right.

What a piece did, `Looked`, `Filled`, `Stepped`, `Copied`, `Voted`, `Recorded`,
`Repaired` and the send's `Sent`, are plain values, fresh for each piece, given back for a caller to see. The
kernel drops them: nothing the system does depends on them, and no piece reads them. The
simulator reads them to say what each entry did.

**A program** (`programs.md`, "A period, with a program"; `records/briefs/130`) is
`program`'s, built for the host and the machine alike (`records/briefs/133`).
`run_program_step` runs the program's step alone, over a `ProgramStore`, as the step's
user program does.
`with_a_program` gives a period with a program, the kernel's schedule as built with the
program's entries among it: after the kernel's first looks the OS members' entries for the
program and its four first looks, after the kernel's doings its doing on H2, after the
second looks its four, and in the vote, the record and each repair each hart's entry for
the program right after its entry for the kernel's scope. A program's piece reads the
kernel's things through `Store`, and writes none of them: the kernel's one write is made
only as a kernel's piece. Its own things it reads and writes through `ProgramStore`, held by
its own one write to `parts`' map of a program. The doing's check and fill makes the
kernel's permit, reads what is shown in its side's slot of the kernel's value, its field of
what is shown, by `parts`' `is_shown` and from nowhere else, and where the program is not
shown goes no further, so a program not shown has no step, its second look finds no
result, no hart votes yes and its round stays (`records/briefs/138`, decided 4 and 5);
where it is, it makes the program's permit of the kernel's and the seven answers, checks
the slot and the stage's period, and fills the body with the pattern, the head with the
period's keys, and the stage's period last; the step writes the body; the copy, on the step's call taken in the
first half of its slice, `Call`, copies the body into the other slot and labels it. The
vote reads the kernel's eight and the eleven about the program and what is shown; the record
and the repair of round numbers are the kernel's rules; repair copies a piece's code and
page tables back, and an OS member's references, by the kernel's rules of steps 3 and 4.
`program_begins` enters each user piece by the kernel's rule against the references, and
`may_enter` says it for one piece, as the kernel asks before it enters one
(`records/briefs/135`).
A member's repair for the program is its references for the OS member, which go on, then
the repair of its hart, which ends the entry, so the OS member's user program runs the
kernel's repair of the member and then the references, in one entry, and the kernel's call
in the slice begins the program's repair of the hart. A `ProgramPiece` says its hart, the
domain it runs in, and who runs it, `ProgramRuns`: a hart's kernel, `ProgramKernelPiece`,
run by `run_program_kernel`; an observer's program, `ProgramObserverPiece`, run by
`run_program_observer`, so an observer's image holds none of the program's kernel's or
step's code; or the step's program, by `run_program_step`. `ScopedPiece` is a piece of
either scope, and a `Scoped` entry says its phase, its hart and its first piece.

Nothing in the crate exists to put a fault in. It is `no_std`, with no heap and no
`unsafe`: where a run of reads becomes an array, the array is sized by the counts in
`types` and `parts`, and bytes a piece carries from one place to another sit in storage
for the largest part. It depends on `types`, `rules` and `parts`.
