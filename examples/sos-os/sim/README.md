# sos-sim

The simulator of `protocol.md`: the machine that holds the kernel's scope's memory, and for
a system that has one a program's beside it, and runs their periods by calling the rules,
and the run of every single fault through it, with a judge of its own. The console drives
the machine from beside it.

**Two scopes** (`programs.md`, "How it is built, in order", step 1; `records/briefs/130`).
`Machine::boot` begins the kernel's scope alone, the system built today, which the fault run
and the tool beside the machine are of; `Machine::boot_system` begins a system as `parts`
says it, and with `WITH_A_COUNTER`, or `MACHINE`, the machine's system with bonk
(`records/briefs/141`), lays the program's memory beside the kernel's by `parts`'
map of a program, filled as `period` says it is at boot. `Machine::clean_scopes` runs a
period of both: the kernel's entries as built, by `Machine::run`, and the program's among
them in `period`'s order, by `Machine::run_program`, the step calling in the first half of
its slice. `clean_period` gives the kernel's outcomes of the same. A program's entry runs
over a store that lends the kernel's memory to be read alone, so nothing a program does can
write a byte of the kernel's scope, and gives back a `ProgramOutcome`: how it ended, what
each piece did, the piece not entered and every write. `StepEnds` says how its step ends:
calling in time, late, or never. `read_program` and `put_by_hand_program` read and change a
program's things by hand. `Machine::run_program_how` runs a program's entry as a fault has
it (`records/briefs/132`, item 1): a `ProgramHow` of a limit of its writes, a
`ProgramHand` landing after a count of them, a `ProgramLanding` landing in a user piece just
after the comparison lets it in, of the program's own code or page table, or of an OS
member's for its entry for the program, put by the machine between the comparison and the
piece, and what it is told, `ProgramTold`: a look about the program's answers, or the step
writing nothing or its result turned. The outcome gives back the limit, the hand and the
landing. A system alone refuses a program's entry, `NoProgram`.

Memory is one run of bytes, `MAP_LEN` long, cut by the map in `parts`, and read and written
by name. The only other state is the clock, the period count, which only `Machine::tick`
moves, and the device (`edge.md`, "Input"; `records/briefs/104`, decided 5), `Device`: the
bytes typed and not yet drained, in order, with no bound, which `Machine::type_in` puts in
after every byte typed before. The device is no stored thing: no look reads it and no repair
writes it. `Machine::boot` gives memory as `protocol.md` has it at boot, in period 0, by
filling each name's place with what `period` says it holds at boot, the three input copies
among them, and a device with nothing typed.

H0's drain (`edge.md`, "Input") is the first entry of the schedule, in the first look's
phase. The machine is its store, and the store's way in is the device: the drain's one ask
takes from the device's front as many bytes as it asks for, sixteen at most, and the device
holds, and the rest stay, in order. The ask is no write, so it is not counted against the
entry's limit: a drain ended early after it has taken what it took, which is gone.
`Typed` is what is typed in each period of a run, given, or drawn from a seed, from none to
`MOST_DRAWN`, twenty-four, bytes of any value but the end key and the menu's key down, `s`,
so a drawn byte never chooses `exit` (`records/briefs/138`); `Typed::with_end` types the end
key once where it is put, `Typed::with_end_alone` types it alone in every period from one
to another, `Typed::choosing_first` types a space first in period 1, which chooses the
counter from the menu at boot, and `Typed::marking_exit` types the key down first in period
1 and drops every key up and choosing key through a period, so the mark is on `exit` until
then and a choosing key drawn after it chooses `exit` (`records/briefs/144`, "What to
build", 3); a run puts each period's in the device before that period's in slice.

How each entry of a period runs is `period`'s, written once for the simulator and the
kernel, and cut into pieces as `spaces.md` cuts it: a look, a vote, a record; a doing's
check and fill, its step and its copy; a repair slice's kernel part and a member's step 4.
From `period` come the pieces, reading memory for the rules, the one write, what every
name holds at boot, `Entry` and the schedule, and `Looked`. The simulator names `Entry`,
`schedule`, which still gives the schedule as a list, and `Looked` under the names it had.
`Done`, `Voted`, `Recorded` and `Repaired` are its own: it gathers each from what the
entry's pieces gave back, and its notes of what a vote and a record read, the eight
answers and the four votes, it reads for itself before the piece runs. `Phase` is the one
of `types`, named again as `sos_sim::Phase`.

The machine is the store `period`'s pieces run over. `Machine::run` runs one entry, its
pieces one after another, each from memory alone, making at most a given count of the
entry's writes, and gives back an `Outcome`: how it ended, every write it made with the
bytes before and after, what it did, and the user piece not entered if one was not, as
plain data. It follows each piece to `period`'s `Piece::next` while the piece says its
entry goes on. Just before each piece it asks `period::begins`, of memory as it is then,
as the kernel asks before it enters a user piece: a look, a step or a member's step 4
whose owner's code or page table is not what two or more of the references hold is not
entered, and its entry ends there, as on the machine. So an owner whose code differs is not
entered, and a member that is not entered spoils nothing. `Machine::run_landing` and
`Machine::run_as_told_landing` take a `Landing` as well: a change to one byte of a user
piece's own owner's code or page table, which lands just after the comparison has let
that piece in and before the piece does anything, as a change landing while the piece runs
does on the machine. It is not one of the entry's writes; the outcome gives back what
became of it. It makes `period`'s
`Period` from its clock, and in period 0, boot, begins no piece: the outcome is stopped at
`Fault::Boot`, with no write. `Machine::clean_period` moves the clock on and runs the whole
schedule. The machine decides nothing: every decision is a
call to `rules` or `parts`, made inside `period`'s pieces. Every write has been held by
`period` to the place's writer in the piece's phase and to the place's length before it
reaches the simulator's store. A doing's stage has two writers: the kernel fills it, and
the step writes it. A fault of the machine's own, such as a refused write, ends the entry
with no further write.

H0's send (`edge.md`, "The send") is an entry of the schedule, in the work phase after the
doings. It writes nothing stored. The rows it gives back are handed, in `period`'s one
order, to the simulator's way out, the store, which keeps each whole, with its place, in
order, in the outcome; each counts against the entry's limit as a write does, so a send
ended early has handed out the first so many rows: the status's four, the value's and the
lower screen's (`records/briefs/141`). Before it runs the simulator reads for its own note what
the send reads: H0's copies of the votes, the second answers and the first answers, its
round number, and side A's and side B's slot for that round; the menu's names of the
system it runs; and in a system with a program, the program's round number H0 holds, H0's
own copies of the program's first answers and of the answers about it, and the slot for
that round, its label, its rows that changed and its bytes. Handing out the rows gives
back `period`'s `TheEnd`, which is used once, so the outcome's `Sending` keeps what it
says: whether the send asks the end of the run (`edge.md`, "The end";
`records/briefs/114`, `122`). A send that asks it hands
out the leaving after its rows, kept in the outcome's `leaving` as how many rows came
before it, and counted against the limit as a row is (`records/briefs/115`). After a send
that asks it no entry runs: `Outcome::asks_the_end` says so, `Machine::clean_period` runs nothing after
it, and the fault run ends there.

What is for testing stays here, and `period` knows nothing of it: the limit on an entry's
writes, the list of writes with the bytes before and after, the hand, and "as told", all
kept in the simulator's store. `Machine::put_by_hand` writes any place with no writer
check: it is how a fault or a person's hand gets in, and the machine never uses it.
`Machine::run_as_told` runs a look or a doing as told, by the real pieces over a store
that puts what it is told in place of what they write: a look's answer to each hart, or
none; a step's write of its stage. A doing whose step is told never to say it is done has
its step's piece not run. `Machine::run_with_hand` and `Machine::run_as_told_with_hand`
take a `Hand` as well: bytes put at a name right after a given count of the entry's
writes, before the entry reads or writes anything more, which is how a fault lands inside
an entry, between two pieces among the rest. The hand lands in the store's write and is
given back apart from the entry's writes.

In the crate's own tests, and in no other build, each piece runs over a store that notes
every name it reads and writes and hands everything on (`touched`), and the outcome and
the run's notes keep what each piece touched. That store is tested itself, against a list
written out from `protocol.md` of what one piece reads and writes in a clean period. The
tests in `inside` hold every kernel piece of every hart, in clean periods and with faults
of every kind, to its own hart's kernel's row of `harts.md`, "What each kernel can touch",
by `parts`' leave. The hold refuses a read and a write made up to lie outside a row, and
what is run is counted: periods, faults of each kind, kernel pieces of each kind and the
names they touched, each held to a number worked out from the design or the runs' data.

## The fault run

`simulator.md`, which `protocol.md`, "What the simulator tries", points to, is built on the
machine's public face and on nothing else of it.

- `one`: a fault as a typed value, `OneFault`: the clean periods before it, what it is,
  and where it lands. Each way an owner does wrong is a type of its own, so a fault the
  page does not name cannot be written. `change` holds a stored change; a byte's change
  is the bits it turns over, never none.
- An owner doing wrong, the kinds `wrong-step`, `wrong-coordinator` and `wrong-member`,
  does wrong in one entry only: its change lands inside its own piece of the fault's
  period, just after the comparison let it in, and there it does what the fault says. A
  step in its doing's step; an observer in its first or its second look, with each set
  of the other looks of that phase run before it; a member also in its step 4 of repair.
  Every later entry of it is run by the rules, and the comparison decides: not entered
  while its code differs, entered and right once repair has put it back. Its code
  changed between entries is the stored kind's.
- `place`: where a fault lands: the 69 places between entries of a period (six edges,
  every set of a phase's entries run but all, the drain among the first look's and the
  send among the work's, but no set with a look run and the drain not, since in lies
  before every look, and none with the send run, since out lies after the work
  (`records/briefs/120`, item 4), and the first so many repair slices) and the three places inside
  an entry the page names: a stage after its fill's two writes, and after its step's write
  too, at each of which its bytes and its period are changed (`edge.md`'s rows of a stage's
  period), and a member's own other slot after its copy. A send's rows and the drain's
  three copies are among the writes an entry ending early, a slow hart and a stopped hart
  are cut at, but a slow H0's drain, which runs whole or is not begun, so that what was
  typed stays in the device, as `edge.md`'s row "H0 is slow" has it.
- `kinds`: every kind's list. A list gives its fault at any index without walking it, and
  its count without running any. Its tests hold, for each reader of an index, that every
  digit of it moves the fault: the member, the look, the hart, the result
  (`records/briefs/95`).
- `trial`: the one function that runs one fault from boot, `run_typed`, with what is typed
  in each period, and gives back a `note::Run`
  as plain data: for every period, the round numbers at the start and end of the record
  phase, the eight answers each vote entry read, what each look found, every repair
  write, what each send read and the rows it handed out, what the drain did, not made and
  why, or what it was answered and the copies it wrote (`note::Drains`), and the stored
  things the judge holds to the page at the period's end, the three input copies among
  them, and every entry that ran, in order. A run is given its clean periods, the fault's,
  the eight after and four more, and ends at the last, or earlier, right after a send that
  asks the end, with no entry after it. `run` is `run_typed` with nothing typed, and
  `typing` draws what is typed in every period of a fault's run from the run's seed and the
  fault's index, with no end key and no key down, and types the end key alone in every
  period from the first after the eight to the run's last, so that every rule is judged
  over the eight as before and the end is tried after them in every run: once where the
  menu is shown, and once more in the next period where a program was
  (`records/briefs/138`, decided 6). But one run in eight, drawn by the seed and the
  fault's index (`on_exit`), is typed by `Typed::marking_exit` so that the menu's mark is on
  `exit` when its fault lands, but in the counter's runs never one of a fault that lands in
  a step, which lands only where the counter is shown (`on_exit_of`); after it a choosing
  key drawn may end the run before the eight whole periods, and such a run, every other
  rule judged and passed, passes with rule 3 and claim 6 not judged (`sweep::judged`, `scoped::sweep::judged`; `records/briefs/144`, "What to
  build", 3). The step of the
  kernel's part takes what was drained, so what is typed is recorded. A step doing wrong
  that leaves the true value with one added leaves the step's own result made one round
  larger with nothing more typed, its counter one larger. Its tests hold the bytes each of a step's four
  results leaves; which names a member's spoiling changes, for each thing alone and
  together, and that no other changes; and that a change that did not land ends the run,
  which is not judged (`records/briefs/95`).
- `judge`: the five things `simulator.md` judges, the three rules, the fourth thing
  `edge.md` adds and the end, and the other judging for a
  hart that stops and a hart's own kernel. It works from the run's data and the machine at
  boot with its own few lines, and asks nothing of `rules` but for the fourth: the
  status's rows are the status's function of what the note shows the send read, each at
  its place, in order, any left off the end, and that function is `rules`'. Beside it, by
  its own lines: the status's rows say the period, and a permit exactly where the note's
  first answers give one; the value's rows are sent only with that permit, after the
  status's four rows, only where the note shows the two sides' slots for the round
  labelled for it, equal and a value, and they are the rows the scan gives for the
  period, in its order, any left off the end and no other, each the row of `S(q)` for its
  round `q` at its place, its counter, what was typed and whether the end was chosen,
  worked out by the judge's own lines (`records/briefs/121`); then the lower rows, only
  with that permit and those sides: with the menu shown in `S(q)`, the menu's rows and
  the period's group, as the judge draws the menu by its own lines; with a program shown,
  only with H0's own permit for it, by the note's program answers, and the slot for its
  round labelled for it, the rows its rows that changed name, the lowest first and four at
  most, and then the group, each as the slot holds it; the status says who has the lower
  screen and, for a program with no permit, whose answer stopped it; and in any six
  periods one after another whose sends handed out every row their reading gives, lower
  rows among them, every lower row is sent (`records/briefs/141`, decided 9); nothing at all is sent where a first answer the note shows
  names H0's own kernel, or where the simulator could not note what the send read; and no
  send hands out more rows than the limit the simulator ran its entry with, which the note
  keeps beside what the send read (`records/briefs/107`), as a `Counted`, which only the
  store that held the entry to the limit makes, so no other limit can be kept in its
  place (`records/briefs/120`, item 1). And the end, by its own reading
  (`records/briefs/114`): a send whose reading gives a permit, sides that agree, the end
  set on each side apart, and room under its limit for its rows and the leaving, is the
  run's last entry, has handed out the status's rows, the value's and then the leaving,
  once, last; no other send hands out a leaving (`records/briefs/115`); and a run stops
  short of its last period, or cuts a period at its send, only after such a send.
  What it still takes from the code it judges: the status's function and its rows; a
  part's own decoding, by which "a value" and "the end set" are said; and from `parts`'
  screen, how many rows the value has, how many a send sends, the places they are sent at,
  a row's width, and the row type, whose maker shows a byte that does not print as a dot;
  and for the lower screen, its rows, their places, the group's size and the changed rows
  a send sends, the menu's title, mark and `exit`, the rows that changed as a slot stores
  them, and a program's value's rows by the slot's own reading.
  A run with fewer than the eight whole periods after the fault's that rule 3 needs fails
  it, at its last period, as the fault runs count it; a period the run ended in, cut right
  after its send, records nothing and is not whole (`note::Run::whole_periods`,
  `records/briefs/144`). `judge_as_far` judges the same run but says
  that apart, an `AsFar` of its own kind, rule 3 not judged with how many whole periods the
  run had after the fault's and how many it needs, for the tool beside the machine, whose runs
  end by the end key before then (`records/briefs/131`, item 1), and for the fault runs'
  share typed with the mark on `exit`, which `sweep::judged` passes so where every other
  rule passed (`records/briefs/144`, "What to build", 3).
- `state`: `S(r)`, worked out from the run under test (`edge.md`, "What this page
  changes"). A period's input is the simulator's own reading of the three copies at the
  period's end, taken in that period by `parts`' one taking, never what a step returned;
  `S(0)` is the part at boot, and the state of a round made in a period, recorded or kept,
  is `KernelPart::next` of the round before's and that period's input, what is shown among
  it. A round whose state cannot be worked out has none, and no instance holds it.
  `shown_in` says what `S(r)` shows in each period, `r` the round three or more harts held
  at the start of its record phase, which a program's vote reads; the judge of the program
  holds claim 6 to it (`records/briefs/138`, decided 7). Its tests hold that with no fault
  a period's input is what the device answered its drain.
- `edge`, a test module: `edge.md`'s table "One fault at a time, at the edge", each row of
  a copy, of the drain or of a stage's period run as a fault with input typed, and judged;
  and the rows and cases of the end.
- `sweep`: the run of a kind over threads, whole or drawn by index from a seed with the
  small generator in `draw`, each fault's run typed as the seed draws for its index, with
  how many owners did wrong and how many of those were then not entered, and how many runs
  the end ended, and of the share typed with the mark on `exit`, how many were drawn, how
  many `S(r)` shows the mark on `exit` in at the fault's period, and how many ended short.
  `words` prints what it gives back.

The program `cargo run --release -p sos-sim --bin faults` prints every kind's count with
no argument; with a kind's name, and a seed or none, prints the seed, measures the rate,
and runs the kind whole if that takes about a minute or less, or draws from it for about a
minute; with a kind's name, `index` and a number, and a seed or none, runs that one fault
alone, period by period, typed as that seed draws for it, or with nothing typed. With no
seed it takes one from the clock; the seed draws what is typed in every fault's run too.
It exits with failure where a fault did not pass or stopped at a fault of the machine.

## The fault run of a system with a program

`scoped` is a second run, of the system with the counter (`records/briefs/132`), beside the
run above, which it leaves as it is. A fault is a `ScopedFault`: one of the kernel's
scope's, a `OneFault` of the kinds as built, landing where it lands now, its kernel's
entries run by the run above's own function and each program's entry right after the
kernel's entry it follows in a period with a program; or one of the program's things, a
`ProgramWhat`: a stored byte or label changed at every place between entries of both
scopes, the program's stage inside its doing, or the step's code or page table between
the fill and the step's entry, the step, an observer of the program's ring or an OS member
in its entry for the program doing wrong, an entry of the program's ending early, and a
hart slow or stopped with the program's entries among its own. `kinds` lists them, a
label, the stage and the step's code each a kind of its own; `trial` runs one, and its
twin, typed alike: the same run without the fault, or, for a fault of the kernel's scope
and a hart slow or stopped, the same run in the system alone (`records/briefs/136`); the
note keeps, beside the kernel's run, for every period the program's round numbers at the
record phase, every program's entry with what it did and wrote, what each gate and each
vote for the program read, by the simulator's own reading just before the entry ran, and
every byte of both scopes at the period's end. `judge` holds the kernel's scope to the
judge as built, the counter's lower rows among its fourth thing, and claim 2 to the twin's
rows but the lower screen and the status's words of it, `kernel_s_own`
(`records/briefs/141`); and the program to `programs.md`'s claims 1, 2, 3, 5 and 6, each a rule of
its own, as `ScopedFault::claims` says which; claim 6 by what `S(r)` shows: where the
program is shown its round moves again, and where it is not its round does not move, and a
fault in the kernel's field of what is shown is a fault of the kernel's part
(`records/briefs/138`, decided 7); `count` counts what is not judged; `judge_as_far` says
claim 6 not judged where fewer than the eight whole periods follow the fault's; `sweep` and
`words` run a kind and say what it gave. A run of the counter types a space first in period
1, which chooses the counter from the menu, so it is shown from round 1 and steps from
period 2 (decided 8), but for the share typed with the mark on `exit`, as above, where the
menu stays shown; a fault of the program's stage, step code or step doing wrong lands only in a
step, so those kinds have no fault after no clean period. Each kind's run says in how many
runs `S(r)` showed the program in the fault's period.

The program `cargo run --release -p sos-sim --bin faults-counter` is the run of the system
with the counter, called as `faults` is, its kinds run whole or drawn for about 42 seconds
each.

The crate runs on the host, uses `std` and its threads, has no `unsafe`, and depends on
`types`, `rules`, `parts` and `period` only.
