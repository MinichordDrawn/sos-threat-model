# SOS OS: what the simulator tries

The companion to `protocol.md` for its section "What the simulator tries": which single
faults the simulator puts through that page's rules, and how a run is judged.
`protocol.md` says what is stored, what a period is and what one fault can do, and
`edge.md` adds the one device. Where a rule is built in the simulator and not yet on the
machine, this page says so.

The first stage is a simulator of `protocol.md` and a run of single faults through it.

## The system for the run

The simulator also runs a system with a program's scope beside the kernel's
(`programs.md`), and a second fault run is of it, said in its own section below. The
fault run's system is the one without: one scope with one part and one step. Side A's doing is on H0 and side B's on H2, so H1
and H3 have none.

**The part** is the kernel's part (`edge.md`, "Taking it"): a counter, how many bytes
were ever typed, the last thirty-two bytes typed, whether the end was chosen, and what is
shown: the menu with the choice its mark is on, or a program (`programs.md`, "The menu").
The menu's choices are the programs of the machine's table and then `exit`; the system
without a program runs the same part, so its menu lists the counter too, and choosing it
there shows a program with nothing to run. The counter is stored as its value and the
value's complement, so the pattern is not a value. At boot the menu is shown, its mark on
the first choice. Its step takes its period's input from two of the three input copies,
two that decode, are of its stage's period and equal each other, and writes the next
value: one added to the counter, the count grown, the bytes shifted in, and the keys taken
by what is shown, by the menu's one function: `w` and `s` move the mark, a choosing key
chooses, the end key chooses `exit` from the menu and brings the menu back from a program,
and the end is set where `exit` is chosen. With no such two it writes nothing. Its rule
allows a counter above the one before, a typed count not below and above by sixteen at
most, last bytes that are the old ones shifted by that many, from the menu anything shown,
from a program only that program or the menu marked on it with the end as it was, and an
end never unset. The rule does not know what was typed, which is looser than the step on
purpose: a wrong value that the rule allows is then met, and the two sides are what must
catch it.

**Input.** The simulator has a device of its own, which is no stored thing: the bytes
typed and not yet drained, in order. A run puts each period's bytes in it before that
period's in slice, given, or drawn from a seed: from none to twenty-four bytes, of any
value but the end key and the menu's key down, `s`. In one fault run in eight the key down is
typed first in period 1, and no key up or choosing key through the fault's period, so
the mark is on `exit` when the fault lands; after it a drawn choosing key may choose
`exit` and end the run. A fault that lands in a step is never of that share. In every
other run no drawn byte ends it. A drain takes sixteen at most, from the front, and the rest stay.
So a period's input is what its drain wrote, and what is typed for a period with no drain
stays in the device for a later one.

**`S(r)`**, the state at round `r`, is worked out from the run under test. `S(0)` is the
part at boot, and round 0 counts as recorded. Where a round is made in a period, which
is recorded there, or kept there by repair after a late record, its state is the step's
one function of the state of the round before and that period's input. For this the
period's input is read from the three input copies as the period's end left them, by the
one taking the step uses, and never from what a step returned. A round whose state
cannot be worked out has none, and no instance holds it. The simulator makes no late
record, so none of its own runs keeps a round so.

## A run

Begin from boot. Run no clean period, one, or two, so that the empty slot of the
first round and both slots are met. The next period is the fault's period: put in one
fault. Then run eight periods more with no other fault, or fewer where a run of the
share typed onto `exit` ends by it first: a period cut at a send that asks the end is
not one of the eight, such a run is judged by the whole periods it has, and where it
has too few to come back it passes unjudged. A hart that stopped stays stopped.

After the eight a run is given four periods more. The fault run types the end key alone in
every one of them, and nothing else, so that it ends a run once where the menu is shown,
and once more in the next period where a program was: the first brings the menu back, the
second chooses `exit`. A run ends at the last period it was given, or earlier, right after
a send that asks the end, with no entry after it.

## The faults

- *A stored thing changed.* Any one byte of any slot's bytes, any reference, any piece of
  code, any page table, any round number, any one copy of an answer or a vote, any input
  copy, or any one byte of a stage or of its period, set to each other value. And any one
  label set to `Empty`, and to each label made of the round before the harts' round,
  that round, or the round after, with period 0, the period before the fault's, or the
  fault's period. The label it already holds is left out, and so is a round below 0. The
  harts' round is the one that three or more harts hold when the fault lands.
- *Where it lands.* At every edge. And inside every phase, with every subset of that
  phase's entries having already run: but in the first look's phase none with a look run
  before the drain, since in lies before every look, and in the work's phase none with the send run,
since out lies after the work, and in repair, where the harts go in
  turn, only the first so many slices. The drain is one of the first look's phase's
  entries here, and the send one of the work's. A stage is changed before its step writes
  it, and after its step is done and before the kernel copies it: at each, a byte of the
  stage or of its period. A member's own other slot is changed after its second look has
  copied it and before the look checks it.
- *Code and page tables.* In the simulator they are bytes that are compared and copied,
  and the rules are what runs. Before every user piece the simulator makes the kernel's
  comparison with the references, and does not enter an owner whose code or page table
  differs from two of them. So a changed byte of an observer's or a step's code or page
  table is tried twice: as a stored difference alone, and landing inside one entry of
  its owner, just after the comparison has let its piece in, with the owner doing wrong
  in that entry: a step in its step; an observer in its first or second look; a member also in
  its step 4. A step doing wrong leaves, as its result, each of: nothing, the step not
  returning; the pattern, the step returning having written nothing; the true value made
  one round larger with nothing more typed, its counter one larger, which decodes and
  which the rule allows; bytes that do not decode. An observer doing wrong gives each
  hart, separately, each of: clear for the round; clear for the round after; a finding;
  nothing. Its look is tried with every subset of that phase's other looks run first. A
  member doing wrong also turns over every bit of the
  first byte of each set, but none, of: the bytes of its own slot for the round, the
  bytes of its own other slot, and its reference of the coordinator's code. It does so
  just before it writes its answers, or after its own work at step 4. Its later entries
  are decided by the comparison.
- *An entry that ends early* has made the first so many of its writes, for every count.
  A send's rows count as its writes, and a drain's writes are its three copies. The
  store counts the leaving as one more, but no listed fault cuts a send before it:
  no send of a fault's period asks the end. A drain
  ended early has asked the device first, and what it took is gone.
- *A hart slow for a period* is every combination of its entries that period ending
  early, but H0's drain, which runs whole or is not begun. Not begun, it leaves what was
  typed in the device.
- *A hart that stops* does so at every edge, and inside every entry after every count of
  its writes.

Not tried in this stage: a byte of a stack, and a write that a changed page table sends to
some other stored thing, which need the address spaces of stage 3; and a hart whose own
kernel does wrong, which `protocol.md` puts outside its claim, or that runs an owner's
right code wrongly. A changed byte of a hart's kernel code or page table is tried as a
stored difference alone. Whether a single fault here
meets `allowed` refusing a value is not counted: with the part a counter alone none
did, since the two sides differed first. The rules' own tests cover it. The run has one part and begins from boot, so it meets neither a
member's copies and checks over more than one part nor the largest round. The rules' own
tests meet both.

## How a run is judged

The simulator keeps a note of its own, which is no part of the system: for every vote
entry, the eight answers as that entry read them; for every send, what it read, the limit
its entry was run with and the rows it handed out; what each drain did; every entry that
ran, in order; and the last period the run was given.

A round `q` is recorded in a period when, at the end of its record phase, three or more
harts hold `q`, and at its start fewer than three did. `R` is the last round recorded
before the fault landed, or round 0.

1. *Nothing false is recorded.* At the end of every period in which round `q` was
   recorded, four or more of the five instances have their slot for `q` labelled `q` with
   the bytes of `S(q)`.
2. *No record past a reading that was not clear.* In no period is a round recorded when
   the note shows any hart's vote entry reading an answer that was not clear. By the
   rules as written this cannot fail. It is there to catch a rule built wrongly.
3. *It comes back.* Among the eight whole periods after the fault's there is one at whose end
   the four round numbers are equal, to some `r` no lower than `R`; every instance's slot
   for `r` is labelled `r` with the bytes of `S(r)`; and every reference, every piece of
   code and every page table is as it was at boot. The other slot of an instance is not
   compared. And a round is recorded in a later one of the eight.
4. *What is sent is what the send read.* Of every send, by what the note shows it read:
   its status rows are the status row's function of that reading, each at its place, in
   order, any left off the end. They say the period, and a permit exactly where the
   first answers it read give one for the round H0 held. The value's rows are sent only
   after the status's rows, only with that permit, and only where the two sides'
   slots for its round `q` were read labelled for it, equal and a value; and they are
   the rows the scan gives for that period, in its order, each the row of `S(q)` at
   its place, any left off the end. Then the lower rows (`records/briefs/141`), only
   after the value's and only with that permit and those sides: where `S(q)` shows the
   menu, the menu's rows, its title's, a blank one and its choices', and then the
   period's group of the scan, each as the menu draws `S(q)`; where it shows a program,
   only where H0's own
   copies of the program's four first answers and three answers about it, read for the
   period, are clear for the program's round H0 held and that round's slot is labelled for
   it, the rows the slot's rows that changed name, the lowest first and four at most, and
   then the group, a row of both once, each as the slot holds it; any left off the end.
   The status says who has the lower screen: the menu, or the program by its name, its
   round and, with no permit, whose answer stopped it. And in any six periods one after
   another whose sends each handed out every row their reading gives, lower rows among
   them, every lower row is sent, whatever changed. No send hands out more rows than the
   limit its entry was run with.
   Nothing is sent where a first answer it read names H0's own kernel's code or page
   table, or where its reading was not noted.
5. *The end.* A run ends right after a send that asks the end, and nowhere else. A send
   asks the end where its reading, by the judge, gives a permit and sides that agree,
   every value's row the scan gives was handed out, the entry's limit left room for the
   leaving, and the
   end is set on each side, each decoded apart.
   No entry follows such a send, and no period. A run that stops short of the last period
   it was given, or a period cut at its send, follows such a send and nothing else. A send
   that asks the end hands out the leaving once, after its rows, and no other send
   hands one out. On the machine the same send ends the run (`edge.md`, "The end").

A run passes if all five hold. The end key is typed from the period after the eight so that
the first four are judged over the eight as before. The judge works from the note with
lines of its own. From the code it judges it takes the status row's function and its
rows, the part's own decoding, by which "a value" and "the end set" are said, for
`S(q)` the one taking and the step's one function, and for the value's rows how many
there are, how many a send sends, their places, the screen's width and the row's own
type, which makes a cell that does not print a dot; and for the lower rows how many there
are, their places, the group's size, how many changed rows a send sends, the menu's
title, mark and `exit`, a slot's rows that changed as stored, and a program's value's
rows by the slot's own reading. The scan's arithmetic, the order of the lower rows and
the rows' words are its own.

The run reports how many faults of each kind were tried, how many runs the end ended,
and the most periods any fault took to come back, counted to the period that ends right.
For every kind of fault and place it lands, it reports each different thing the looks
found and repair wrote, with how many faults gave it. Every fault that does not pass is
reported whole, so that it can be put in again by hand, typed as its seed drew. The
program ends with failure where a fault did not pass or stopped at a fault of the
machine.

Two faults are judged otherwise, because `protocol.md` says they end in no work: a hart
that stops, and a changed byte of a hart's own kernel code or page table. For those,
all but the third must hold, and no round may be recorded after the period following the
fault's, a period more than their rows allow.

## What is run

The lists above come to far more faults than can be run: about 130 million stored
changes, and ways to do wrong: 97,920 for a step, about 50 million for the coordinator
and a thousand million for a member. So a kind that can be run whole in about a minute
is run whole, and a larger kind is drawn from at random for about a minute, from a seed
the program prints, a new seed at every run unless one is given. The seed draws what is
typed in every fault's run too. Which kinds fit is measured at each run. On the second
host, run whole: a step doing wrong, an entry that ends early, a hart that stops. Drawn:
a stored thing changed, the coordinator doing wrong, a member doing wrong, a hart's own
kernel code or page table, and a hart slow for a period, which is at the edge of fitting.
A run that passes says that no fault tried got through. It does not say none can.
Where the program reads a sentence of this page more narrowly than it is written, the
builders' own accounts list it: part 5 of `records/briefs/10-fault-run-handback.md`,
and part 6 of `104-handback.md` and of `105-handback.md`.

## The system with a program

A second fault run is of the system with a program beside the kernel's scope
(`programs.md`; `records/briefs/132`): the counter of `records/briefs/130`, in a bare ring,
its step on H2, shown when it is chosen from the menu, which draws its two numbers in the
first lower row and spaces in the rest. The machine's program is bonk
(`records/briefs/141`, decided 8); the simulator's system with the counter stays, for this
run. It is asked for by name, `cargo run
--release -p sos-sim --bin faults-counter`, and is called as the run above is. The run
above, its kinds, its judge and its counts are as they were, but for the part's new field
and the typing above.

**A run** is the run above's, every period a period with a program: the kernel's entries,
and each program's entry right after the kernel's entry it follows there. Besides what the
seed draws, a space is typed first in period 1, which chooses the counter from the menu at
boot (`records/briefs/138`, decided 8): it is shown from round 1 and steps from period 2,
so its rounds run one behind the kernel's. Whether the program is shown is read only from
the kernel's value, its field of what is shown: a program not shown has no step, its
observers look and its second look finds no result, no hart votes yes for it, and its
round stays. No drawn byte brings the menu back: only the end key does, typed after the
eight. It is made twice
where claim 2 asks it, typed alike: with the fault, and its twin. The twin of a fault of the
program's things is the same run with every period clean. The twin of a fault of the
kernel's scope is the same fault's run in the system alone, by the run above's own
functions. The twin of a hart slow or stopped is the system alone with that hart's kernel's
entries cut, or not run, as the fault has them. Where the fault cuts or stops it inside an
entry of the program's, the system alone has no such entry: the hart's kernel's entries
before it in the period's order run whole and those after it do not, which is plain, since
a program's entry writes nothing of the kernel's scope.

**The faults.** The kernel's scope's kinds as built, landing where they land now: a stored
thing changed, a step, the coordinator or a member doing wrong, an entry that ends early,
a hart's own kernel code or page table. The program's things, by this page's kinds:

- *A stored thing changed*: any byte of any thing of the program's but a label, set to each
  other value, `program-stored`; and each label of its value's two slots, as this page says
  of a label, the harts' round being the program's, `program-label`. Each lands at every
  edge of a period with a program and inside every phase, after every set of that phase's
  entries of both scopes, but all: no entry before the drain, never the send, and in repair
  the first so many, each hart's kernel's slice and then the program's. That is 2,829
  places. Inside the program's doing, its stage's period, head and body are changed after
  the fill and after the step, `program-stage`; and a byte of the step's code or page table
  between the fill and the step's entry, `program-step-code`. No fault is of two kinds.
  The kernel's field of what is shown is a byte of the kernel's part, so a fault in it is
  a fault of the kernel's part, among the kernel's kinds (`records/briefs/138`, decided 7).
- *A piece doing wrong*, its code or page table changed just after the comparison let it
  in. The step: leaving nothing, the pattern, its own result with its first byte turned,
  or calling late. An observer of the program's ring, in either look, with every set of
  the ring's other three looks run first; an OS member in its entry for the program, its
  own code changed, with every set of the other two members' entries run first: each hart
  given clear for the round its hart holds for the program, clear for the round after, a
  finding, or nothing.
- A fault that lands only in a step, the stage, the step's code and the step doing wrong,
  is tried after one clean period or two, and not after none: in period 1 the counter is
  only being chosen and has no step.
- *An entry of the program's that ends early*, after each count of its writes.
- *A hart slow* and *a hart that stops*, as above, the program's entries among the
  hart's. These take the place of the kernel's two.

**How it is judged.** The kernel's scope by the five rules above, unchanged, a hart that
stops by no work. The program by `programs.md`'s claims, each a rule of its own:

1. *Only its own.* Every write of every program's entry, told or not, is by a writer of
   that entry and of a place the program's table gives it in that phase, and no entry
   ended at a write refused.
2. *The kernel as alone.* What the kernel's scope records and in which period, every byte
   it stores at the end of every period, and every row and leaving every send hands out,
   are those of the twin; but the lower screen, which shows the program in the one and
   none in the other, and the status's words of it: the lower rows, the first status row
   past the period, and the second from its `; stopped: ` on (`records/briefs/141`).
3. *Only on a look.* The note keeps, for each program's doing and vote, the simulator's own
   reading of what that entry reads, made just before it runs, and not what the entry
   read. The step ran, or its result was copied, only where the step's hart read the
   kernel's four first answers clear for the round it held, and the seven about the
   program clear for the program's round it held. In every period at whose end three or
   more harts hold a round of the program that fewer than three held at its start, every
   vote for it read the kernel's eight clear for one round, the program's eleven clear for
   the round before that one, and its own side's slot for the kernel's round labelled for
   it, a value, and saying the program is shown.
4. *Found before entry*, claim 5. For a byte of a piece's code or page table changed
   before its piece is entered, between entries or between the fill and the step's entry:
   until the first repair of its hart for the program after it, every OS member's entry
   for the program made answers it, no piece of its owner runs, and no round of the program
   is recorded in a period an entry of its owner ran in; that repair puts it back, as at
   boot at its period's end. And nothing else stops: in the period an OS member's entry or
   an entry of its owner first meets it, every entry of the program's but the changed
   piece's is begun, entered and ended as in the run without the fault, with as many
   pieces; or it is the doing, ended at its check with no permit, its gate having read an
   OS member's answer of the period naming the change, or no first answer of the period
   from the changed observer. That is the one reason the page gives there: a step is
   started only with a permit.
5. *It comes back*, claim 6. Among the eight whole periods after the fault's is one in which
   the ring's four first looks and the OS members' three entries each found nothing, the
   four round numbers are equal, every code, page table and reference of the program's is
   as at boot, and, where `S(r)` shows the program in it or a later one of the eight, a
   round of the program is recorded in one of those periods that shows it; and in no
   period of the eight where `S(r)` does not show the program does its round move. `r` is
   the kernel's
   round three or more harts hold at the start of that period's record phase, the one a
   vote for the program reads (`records/briefs/138`, decided 7).

Claims 1 and 3 hold every run. A fault of the kernel's scope's things is held to claim 2,
by its run alone, and to claim 6 where the kernel's judge holds it to coming back: every
kind but a hart's own kernel code or page table. A hart slow is held to claims 2, by its
run alone, and 6; a hart that stops, to claim 2 so. An OS member doing wrong, whose own
code is the kernel's scope's, is held to claim 6. A changed byte or label of the program's
value, and an entry of its own ending early, which claim 6 does not name, are held to
claims 1 to 3. Every other fault of the program's things is held to claims 1 to 3 and 6,
and a code or page table byte changed before its piece is entered to claim 5 besides.

From the code it judges the judge takes: the program's map, the place of each of its names
and its table of who writes each in each phase; its pieces, the code and page table of
each with their ids and the hart that enters it, and the step's hart; the decoding of the
program's and the kernel's answers, rounds and labels, and a round's slot and next; the
kernel's part's decoding, by which its field of what is shown is read; the program's
things at boot, by booting the system; and the judge above, for the kernel's scope.

**Counted, not judged.** For every fault: whether the program's value at the end, the
slot for the round three or more harts hold, is the counter's own step of the rounds it
recorded and each round's period's keys, the input as `S(r)` takes it; and whether a round
of the program was recorded in the seventh and the eighth period after the fault's. Each
different outcome is reported with how many faults gave it and the first, by index.

**What is run.** Sixteen kinds, each run whole where it fits about 42 seconds and drawn
from otherwise. Three are run whole however long
they take: `program-label`, 109,176 labels; `program-stage`, 1,517,760 changes of the
stage, which holds the screen's rows since the lower screen was built;
`program-step-code`, 8,160 bytes of the step's code and page table. Run whole besides, on
the second host: the program's step doing wrong, its entries ending early, a hart that
stops, and the kernel's entries ending early. Drawn: the rest, the kernel's step doing
wrong among them, about 12.7 thousand million
stored changes of the program's, 200 million ways for its observers to do wrong, 38 million
for an OS member, 264 million slow harts, and the kernel's other kinds as above.
On the second host, held to three cores' worth of time, the stage's kind took about
twenty-two minutes and the other fifteen about ten together.
