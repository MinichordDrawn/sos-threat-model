# SOS OS: one scope, exactly

The companion to `design.md`. A *scope* is the unit that looks, works and records: a ring
of observers, the parts they watch, the steps that make those parts' next values, and the
round it is on. The kernel is one scope. Each program is another, whose ring has a shape of its own, and
`programs.md` says how they hang together. This page is one scope by itself, with no
device, which is what the first four stages build. `edge.md` adds the one device, at
stage 5, and what it changes here says "since stage 5".

Eighth draft. Seven checks by readers who had seen none of the reasoning are in
`records/reviews/`. Where something is not settled this page says so.

A *period* is one period of the clock. `Tick` counts periods and is read from the clock:
the machine's 64-bit counter over the length of a period, which does not come round again
in any run. Boot begins in period 0, and no piece runs in period 0. A hart runs from the
first whole period after it begins, and before that its answers and vote are missing. A
*round* is a recorded state: round `r` means state number `r` is current. Each hart holds a round
number for each scope. It is one machine word, so it is never seen half written.

## What one fault is

A fault is one of:

- one stored thing changed, by anything but the system's own work. If it is an
  observer's or a step's code or page table, its piece is not entered while it differs
  from the references. A change that lands while the piece runs, after the kernel's
  comparison, may also make it do wrong in that one entry, in the ways `simulator.md`
  lists;
- one entry that ends early. An entry makes its writes in a fixed order, and one that
  ends early has made the first so many of them and no more;
- one hart that is slow for one period: any of its entries that period may end early;
- one hart that stops, for good.

One fault at a time means that after a fault lands, no other lands until a first look made
after it has found nothing and a round has been recorded from that look. Everything this
page claims is inside that. Two faults closer together are outside it.

A hart whose own kernel does wrong, as against ending early, is outside it too. "One hart
doing wrong" says what bounds that and what does not.

## Who is where

Four harts. Two do side A and two do side B, and no hart does both. A hart need not have
a doing.

| Hart | Side | Observer of this ring |
| --- | --- | --- |
| H0 | A | the coordinator |
| H1 | A | member 0 |
| H2 | B | member 1 |
| H3 | B | member 2 |

**Observers check state and write answers. Gates read answers.** Each hart's kernel has a
gate, which reads every observer's answers and decides whether its hart works and how it
votes. No observer reads an answer, but for the last copy of its own, which it reads to know
whether its look was made ("Once in a period"). So signals and findings go from every observer to
every hart, as a few bytes each, in the period they are made, and the comparing of state
follows the ring.

**A ring is three members and a coordinator.**

- **A member** holds the scope's rules, a copy of every part, and a reference of every
  piece of code and every page table: a full copy of its bytes. It checks the two sides,
  and the member before it in the cycle: member 1 checks member 0, member 2 checks member
  1, member 0 checks member 2.
- **The coordinator** is generic code, the same for every ring. It holds nothing and knows
  no rules. It compares the two sides with each other, and each member's copies with side
  A's.
- **Each member checks the coordinator**, by comparing its code and page table with the
  member's references. Code and a page table are all a coordinator has.

## Everything that is stored

The memory map is made from this table and the list under it. Memory in neither is not
mapped. A page holds things of one writer and of one instance, and an instance of a part
is one page: `spaces.md`, "Pages", has the rules.

| Stored thing | Instances | Its one writer | Checked at the first look | Put right, in the repair phase |
| --- | --- | --- | --- | --- |
| An input copy, since stage 5 | three, each in a page of its own: a count, sixteen bytes, and last the period it was written in | H0's kernel, in the in slice | by no look. Its readers are H0's drain, which reads the third to know whether the drain was made, and the step of the kernel's part on each side, which takes two that decode, are of its stage's period and equal each other | never. The next drain writes all three whole |
| A part's value | five: side A, side B, and a copy with each member. Each instance is two slots, 0 and 1, and each slot has a label and bytes | a side's instance: the hart of that side that the step table names for the part. A copy: its member | the slot for the round, by each member and by the coordinator, as "Who is where" says | the slot for the round, by its writer, when the other four are labelled for the round and equal each other, and its own differs |
| The round number | four: one with each hart | its hart | by every observer: all four are equal | by its hart, by the rule under "Round numbers that differ" |
| A first answer, a second answer | one for each hart, so four of each from each observer | its observer | by its reader, that hart's gate: it decodes and is for this period. H3's copy is also read by the observer that wrote it, to know whether its look was made. Since stage 5 H0's copy of a second answer has one reader more, H0's send in the period after | never. It is dead at the period's end, but H0's copy of a second answer, which the next period's send reads |
| A vote | one for each hart, so four from each hart | its hart | by its reader, the same way. Since stage 5 H0's copy has a second reader, H0's send in the period after | never |
| A reference | one with each member, for each piece of code and each page table | its member | by each member: the thing itself against its reference, and its reference against that of the member it checks | by its member, when the other two references agree with each other and its own differs |
| An observer's code and page table | the observer's own | nobody, in work. Its hart, in repair | by each member but itself, against its reference | by its hart, from the references, when two or more of the three agree and the thing differs from them |
| A step's code and page table | one for each side | nobody, in work. The hart the step table names for that side, in repair | by each member, against its reference | the same |
| A hart's kernel code and page table | the hart's own | nobody | by each member, against its reference | never from inside |
| A stage's period | one for each doing | the hart the step table names for that side, in work | by no look. Its readers are that hart's fill, which requires it not to be this period, that hart's copy, which requires it to be, and since stage 5 the step of the kernel's part, which takes input copies of that period | never. It is written at every fill |

Mapped, and holding nothing from one period to the next:

- each hart's kernel stack, each observer's stack and each doing's stack. Every entry
  starts on an empty stack, and whatever it needs it reads again;
- the bytes of each doing's stage. The kernel fills them, then its step writes them,
  then the kernel reads them. They have two writers, that kernel and that step, in work.

What the machine keeps for itself, a hart's registers among it, is in no table.
`design.md` lists it under what nothing watches.

A hart's own kernel code and page table are found when changed and are not put right:
the one that would write them is the one that is damaged.

Page tables are built with their accessed and dirty bits already set, so the machine never
writes one.

## Slots and labels

An instance is two slots. **The slot for round `r` is slot `r mod 2`**, in every instance.
The other slot is where round `r + 1` is being made.

A label is `Empty`, or the round its value is for and the period it was made in. At boot
every hart's round number is 0. Slot 0 is labelled for round 0, made in period 0, and
holds the part's starting bytes. Slot 1 is `Empty` and all zero. The five instances are
alike byte for byte.

- **A label is a check and never a search.** Whoever reads the slot for round `r` reads
  slot `r mod 2` and requires its label to name round `r`. If it does not, a look has
  found something, and the kernel does not enter the step. Below, "labelled for the
  round" means that: the label names round `r`, whatever period it names. The first look
  holds the period only by holding the five labels equal.
- **No program can write a slot.** A step writes a *stage*, a page of its own. Before the
  step runs, the kernel fills the stage with a fixed pattern, and then writes the
  stage's period: this period. When the step says it is done, the kernel copies the
  stage into slot `(r + 1) mod 2`: bytes first, then the label, round `r + 1` and this
  period. It copies only a stage whose period is this period. At boot a stage's period
  is period 0, which no period that runs equals.
- **The other slot is scratch.** Nothing reads it but the second look, in the period it
  was made. Repair never touches it. What a failed try leaves there is written over by the
  next. It becomes a round's value only when the harts' numbers move to that round, and
  no hart moves forward but by counting four yes votes in a period that made the slot
  afresh, or to join three that did.
- **Every part has one step, which writes it whole every round**, changed or not.
- **No part's value is the pattern.** For every part, `decode` refuses bytes that are the
  pattern throughout, and a test for each part shows it. So a step that says it is done
  and wrote nothing leaves bytes that are not a value.
- **A step that reads bytes that are not a value writes nothing.** Its stage stays the
  pattern, and that is what is found.

So a step's page table never changes, a step cannot touch recorded state, and a doing
whose writes went somewhere else leaves the pattern.

## One period

Phases are cut by edges at fixed offsets from the start of the period, taken from the one
clock. Within a phase no entry reads what another entry of that phase writes, so the order
of the harts within a phase cannot matter. The repair phase is the one exception, and
there the harts go one after another. An entry not finished at its edge is ended when
its hart's trap is taken, some time after the edge: the kernel sets the hart's timer to
that edge before it enters anything. What it had written stays written. The timer is the
machine's, and `design.md` lists it under what nothing watches. So a piece can still be
writing beside the next phase on another hart: the machine's way, and no fault. `harts.md`, "One
period, on four harts", says what follows.

Since stage 5 a period has two slices more, and both are H0's alone: **in**, before the
first look, for its drain of what was typed, and **out**, after the work and before the
second look, for its send. The other three harts wait in them. `edge.md`, "A period,
with the edge", has both.

The writes are these, and each is one write: a slot's bytes; a slot's label; one copy of
an answer; one copy of a vote; a round number; a reference; a piece of code or a page
table; a stage's bytes; a stage's period; and since stage 5 an input copy, its period
last. Copies of an answer or a vote are written in the order H0, H1, H2, H3. Every copy
of a slot writes its bytes first and then its label, both of them even where only one
differs. An observer writes what it holds before
it writes its answer. On the machine a write can itself be cut part-way: `spaces.md`,
"A write that is cut part-way", says what that leaves. A thing of more than one word, other
than code, a page table or a reference, is copied out twice, in order, to be read, and two
copies that differ are a thing that is not there.

An entry is one of these: an observer's look; a
doing, which is the kernel's check and fill, the step, and the kernel's copy, in that
order; a hart's vote; a hart's record; a hart's repair slice, which is the kernel's steps
1 to 3 and then its observer entered for step 4, if that is a member, in that order;
and, since stage 5, H0's drain and send, which `edge.md` has. Those two are not ended
at their edge: on the machine each begins only where the reading taken at its trap lies
in the first half of its slice.
An observer reads the clock to
know which entry it is in. A step may read none.

A doing and a repair slice are made of pieces: the check and fill, the step, the copy;
steps 1 to 3, step 4. **Nothing is kept from one piece to the next** but which is next. Each piece begins
from what is stored and reads again whatever it needs. `spaces.md` says how the machine
moves from one to the next. On the machine, before any user piece is entered, the kernel
requires its owner's code and page table to equal two or more of the references, and
then its first page table to equal values fixed when the kernel is built. If not, it does
not enter: what the piece would have written is missing.

A look ends at the first thing it finds, and the checks are made in the order given.

**Once in a period.** A look is made once in a period, and a stage is filled once in a
period, each held by what is stored: `spaces.md`, "Once in a period". A look begins by
reading the last copy it writes of its own answer for that look, H3's, and does nothing
if that decodes and is for this period. The kernel's check before a step does not fill a
stage whose period is already this period, and does not enter the step. Since stage 5
H0's drain is made once in a period too: it begins by reading the last copy it writes,
the third, and does nothing if that decodes and is of this period. And no piece runs in
period 0, which every answer, every vote, every stage's period and every input copy
holds at boot.

**1. First look.** Each observer, in its own address space, reads the four round numbers.
If they are not all equal, it has found that. If they are,
that is `r`, and:

- *a member*, for each part in table order: its own slot for `r` must be labelled for the
  round, and side A's, side B's and that of the member it checks must each equal it, label
  and bytes. Then each piece of code and each page table but its own must equal its
  reference, and each of its references must equal that of the member it checks;
- *the coordinator*, for each part in table order: side A's slot for `r` must be labelled
  for the round, and side B's and each member's must equal it, label and bytes.

Each writes its first answer four times, once for each hart: this period, and either clear
for round `r`, or what it found.

**2. Gate.** A hart has a permit for round `r` in this period if its own copies of the
four first answers all decode, are for this period, are clear for the same round, and that
round is the one the hart holds. A permit is not kept. Each time the kernel is entered in
the work phase, before a step and before a copy, it reads the four answers and the hart's
number again and makes its own. Since stage 5 H0's kernel makes one in the out slice
too, for its send. One function gives the permit or the reason there is none, and the
gate and the send's status row both take it from there. The vote and the record take
their readings from functions of the same kind, so no two readers of one copy read it
two ways.

**3. Work.** The work phase is cut into slices at fixed offsets, one for each row of the
step table, with both sides' doings of that row in it at once, so a hart knows from the
clock which doing it is on. In its slice, with a permit: the kernel
checks that the stage's period is not already this period and that the slot for `r` of
every instance on its side is labelled for the round, fills the
stage with the pattern, which is the byte `0xA5` throughout, writes the stage's period,
and enters the step in user mode. The step can read those slots, its side's other
slots, and its own hart's round number. It requires each of those labels to name that round, and writes nothing if one
does not. It can write its stage's bytes, and never the stage's period. Since stage 5
the step of the kernel's part, and no other, can also read its stage's period and the
three input copies. It takes its period's input from two copies that decode, are of that
period and equal each other, and with no such two it writes nothing. When it says it
is done, the kernel, with a fresh permit, asks again from that permit's round which slot
and label, requires the stage's period to be this period, and copies and labels as
above. A step that is not done
at the end of its slice is ended, and nothing is copied. A step says it is done by a
call to the kernel, whatever it wrote, as does every user piece that runs to its
end. One that leaves by a trap on an instruction or an address has not called:
it is ended, nothing of a step's is copied, and the fault is not the kernel's. On the
machine a call that reaches the kernel after its slice's edge copies nothing either.
At the largest round a word can hold, which has no next, the kernel enters no step.

**4. Second look.** Each observer reads the four round numbers again. If they are not all
equal it has found that. Otherwise, with `n = (r + 1) mod 2`:

- *a member* first reads side A's slot `n` of every part once, into its own slot `n`,
  in table order. Then, for each part in table order: its own slot `n` must be labelled for round `r + 1`
  and this period. Side B's slot `n` must equal it, label and bytes. Its bytes must
  decode. Its own slot for `r` must be labelled for the round and decode, and
  `allowed(that value, the new value)` must hold;
- *the coordinator*, for each part in table order: side A's slot `n` must be labelled for
  round `r + 1` and this period, and side B's must equal it.

At the largest round there is no `r + 1` for a slot to be labelled for, and no step was
entered. A member copies nothing, and each observer finds the result missing.

Each writes its second answer four times: this period, and clear for round `r` or what it
found. A look that found something at the first look needs no memory of it: the vote
reads the first answers too.

**5. Vote.** A hart's vote is yes for round `r` if its own copies of all eight answers,
the four first and the four second, decode, are for this period and are clear for the same
round `r`. Otherwise its vote is no. It writes its vote four times. Its vote does not
depend on the number it holds. An answer that is absent, does not decode, is for another
period, is a finding, or is clear for another round than the rest, is not clear.

**6. Record.** After an edge, a hart reads its own copies of the four votes. If all four
decode, are for this period and are yes for the same round `r`, it sets its round number
to `r + 1`, whatever it held. The largest round a word can hold has no next, and there
nothing is recorded. A round is *recorded* when three or more harts hold it at
the end of the record phase. A late record can make three hold one only after that edge.
Repair goes by the numbers it reads, so it keeps such a round or takes it back, by what
the first repair reads (`harts.md`, "One period, on four harts"). Either way, every hart
that set it counted four yes votes.

So a hart that read anything that was not clear, at either look, votes no or does not
vote, and either way no hart counts four. **One reading that is not clear stops the record
on every hart.**

**7. Repair.** After another edge the harts go in turn, H0 to H3, each in its own slice,
in every period, whether or not a round was recorded. Each step below writes only where
something differs, so a period with nothing wrong writes nothing. A hart:

1. puts its round number right by the rule below;
2. takes as `r` the number that three or more harts now hold. If there is none, it copies
   no slot this period. For each instance it writes, its slot for `r` is copied from the
   others when the other four are labelled for the round and equal each other, label and
   bytes, and its own differs;
3. copies each observer's and each step's code and page table that it writes from the
   references, when two or more of the three references agree and the thing differs from
   them;
4. enters its observer, if that is a member whose code and page table now equal two or
   more of the references, and no other. The member does 2 for its copies, and sets each
   of its references from the other two when those agree with each other and its own
   differs. The coordinator holds nothing to put right and is not entered in repair.

In the repair phase every instance and every reference can be read by every writer.

No work is done on a record, and nothing is sent, before the next first look. A period
that records nothing is followed by one that tries the same round from the same recorded
state.

## Round numbers that differ

In its repair slice a hart reads the four numbers and:

- **three agree and its own differs:** it takes theirs, whether that is forward or back;
- **they are two and two, one apart, and its own is the higher:** it takes the lower;
- **anything else:** it leaves its number as it is.

While the numbers differ, every first look finds that and no work is done. Where no rule
moves any hart, they stay so until the system is begun again from outside. Inside one
fault that happens only when a hart stops. Otherwise the harts are together by the end of
that period, or of the next where the slow hart's own repair slice was lost. With one
fault the four are all alike, three and one, or two and two one apart.

**No hart goes forward but by counting four yes votes itself, or to join three that hold
one number.**

**One and three.** A hart that alone counted four yes votes set its number alone. In its
repair slice it goes back. The slot for `r` was never written, so nothing is lost but the
try. Where three set their numbers and one did not, the one takes theirs. Three harts
counted four yes votes, so every good hart voted yes, so the three good observers found
nothing at either look, and joining them is sound.

**Two and two** can come about only at the record: two harts counted four yes votes and
set their numbers, and two did not, because one hart's vote did not reach them or one
hart did not make its own record. The two that set their numbers go back: the first by
the rule, and the second because three then agree. The slot for `r` was never written and
no work has been done on the new round, so going back loses the try and nothing else. A
number changed by one fault at any other time is one against three.

## Why a vote

The record is the one thing the four harts must do alike. An observer writes its answer
four times, and one that stops between two writes, or goes wrong, tells some harts one
thing and some another. If each hart recorded on its own reading, a round would be
recorded on the harts told that nothing was wrong while another had been told that
something was.

A record needs every hart's yes. With that, and one fault:

- an observer that tells some harts clear and others not: each hart told not votes no,
  and nobody records;
- one changed copy of an answer: that hart votes no, and nobody records;
- one changed copy of a vote: that hart counts three and the others four. They set their
  numbers, and it takes theirs in its repair slice;
- one hart whose vote reaches some harts and not others: those it reached set their
  numbers and the rest do not, one and three, two and two or three and one;
- one hart whose record does not happen: it is behind the others, or, where its vote
  reached only some, one of those behind.

The rule above brings each of the last three together in that period's repair, or in the
next if the slow hart's repair slice is lost as well. The harts part only where every hart
had voted yes.

## One fault at a time

The faults of stage 5 have a table of their own, in `edge.md`, "One fault at a time, at
the edge": of an input copy, of the drain and the send, of a stage's period that a step
reads, and of H0, which holds the device.

| The fault | When | What happens |
| --- | --- | --- |
| A side's slot for `r`, label or bytes | before the first look | The members and the coordinator find it. No work. Its writer copies it back in the repair phase. |
| A side's slot for `r`, label or bytes | after the first look | That side's doings read it, or the kernel does not enter them. If any result differs or is missing, nothing is recorded and the slot is copied back in that period's repair. If none differs, the record is the clean one, and the slot is now scratch. |
| A side's other slot | before its doing writes it | Written over. |
| A side's other slot | after its doing, before the second look has read it | The two sides differ, or a member's copy differs from side B's. Nothing is recorded. The next try writes it again. |
| A side's other slot | after the second look | The round is recorded. The slot is now the slot for the round and differs from the other four. Its writer copies it back in that period's repair, or it is found at the next first look, before any work reads it. |
| A member's copy, slot for `r` | before the first look | It, the member that checks it and the coordinator find it. No work. The member copies it back. |
| A member's copy, slot for `r` | after the first look | It is read once more, as the value before in `allowed`. Either that fails, nothing is recorded and it is copied back, or the round records and the slot is now scratch. |
| A member's copy, other slot | before its second look copies it | Written over. |
| A member's copy, other slot | after its second look has copied it, before the look checks it | Its own check finds it: its label is wrong, or side B's differs. Nothing is recorded. The next try writes it over. |
| A member's copy, other slot | after its second look | As a side's other slot after the second look. |
| A member's reference | before the first look | It and the member that checks it find it. No work. The member sets it from the other two. |
| A member's reference | after the first look | No look reads it this period. Its member sets it from the other two in that period's repair, or it is found at the next first look. |
| A stage's bytes | during its doing | That side's result differs or is the pattern, unless the step then writes over the change. Nothing is recorded, or the record is clean. |
| A stage's period | before its doing | Written over by the fill, unless it now says this period. Then the doing does not happen: that side's result is missing, and nothing is recorded. The next period's fill writes it. On the machine it can do more: `spaces.md`, "What is left of this". |
| A stage's period | after its fill, before the copy | The copy copies nothing. That side's result is missing, and nothing is recorded. The next fill writes it again, unless it now says the next period: then that period's doing does not happen either, and the fill after writes it. |
| A stage's period | after the copy | The next fill reads it. If it now says the next period, that period's doing does not happen, and nothing is recorded in it, but for the case `spaces.md` gives under "What is left of this". Otherwise the next fill writes it. |
| A hart's round number | before the first look | Every observer finds it. No work. The hart takes the others' number. |
| A hart's round number | after the first look, before the second | The hart has no permit at its next entry. Every observer finds the number at the second look. Nothing is recorded. The hart takes the others' number. |
| A hart's round number | after the second look | If the round records and the hart has not yet set its number, it is written over. Otherwise the hart takes the others' in that period's repair, or the next. |
| One copy of a first answer | before the vote reads it | That hart has no permit, or loses it at its next entry, and votes no. Nothing is recorded. Changed before its look writes it, it is written over. H3's copy turned to this period before its look, or to the next period after it, stops that look in the period it names: the other harts lack that observer's answer, and nothing is recorded then. |
| One copy of a second answer | before the vote reads it | That hart votes no. Nothing is recorded. Changed before its look writes it, it is written over. H3's copy stops a look as a first answer's does. |
| One copy of a vote | before the record reads it | That hart counts three and does not set its number. The others do. It takes theirs in its repair slice. |
| A step's code or page table, one side | before the first look | Each member finds it. No work. Its hart copies it back from the references in that period's repair. |
| A step's code, one side | after the first look | Changed before the step is entered, it is not entered: that side's result is missing, and nothing is recorded. It can do wrong only in the one entry in which the change lands while it runs, and the other side catches it. Its hart copies the code back in that period's repair. |
| A step's page table, one side | after the first look | Changed before the step is entered: as its code. Landing while it runs, that side's reads or writes go elsewhere. A write that goes elsewhere leaves the pattern in the stage, and nothing is recorded. A read that goes elsewhere gives a result that differs, and nothing is recorded, or the same result, and the record is clean. Whatever a stray write hit is found at the next first look and put right. On the machine a changed page table can do more, and some of it is outside the claim: `spaces.md`, "What a changed page table does now". |
| An observer's code or page table | any time | Changed before a look of it is entered, the look is not entered: its answers are missing on every hart, and nothing is recorded in that period. It can do wrong only in the one entry in which the change lands while it runs: answer wrongly, unevenly or not at all, and a member spoil any byte of what it writes. Unevenly, the harts told that something was found vote no. Wrongly clear, the others still found whatever there was. Its hart copies the code and page table back from the references in the next repair, and what it spoiled is then put right as its own fault would be. |
| An entry ends early | any phase | A look: some harts lack its answer and vote no, and nothing is recorded. A doing: its result is missing and nothing is recorded. A vote: the harts it reached set their numbers and the rest do not, and the rule brings them together. A record: that hart is behind and takes the others' number in its repair slice. A repair: what it did not put right is put right next period. |
| A hart is slow for a period | any one period | Its observer's answers, its doings, its vote and its record may each be partly done. The others record together, or not at all, or part and are brought together by the rule. |
| A hart stops | any time | One observer's answers and one vote are missing, and its doings do not happen. Nothing is recorded after the period it stops in. If it stops after its votes are written, the other three record that round, and are a round ahead of it for good. |
| A hart's kernel code or page table | any time | Found at the next first look, and not put right: no work from then on. If the hart runs the change, that is one hart doing wrong, outside the claim; where its stray write parts the round numbers, the looks end at those and never name the change. |

### One hart doing wrong

A hart whose kernel code has changed, or that executes wrongly, is held by no check while
it runs. What bounds it:

- its observer is one of four, and the other three look for themselves. A record needs
  every hart's yes, so it can keep a round from being recorded and cannot record one
  alone;
- it does one side only, and a value needs both sides;
- through its own page table it can write only the instances it is the writer of.

The third holds only while the hart leaves alone the word that makes its page table the
machine's, maps nothing more by the tables of its observer and steps, which it may
write, and asks the firmware for nothing more. Nothing enforces it. A kernel's code or
table changed could make two harts one kernel, but not by one changed byte of its
last-level table: `harts.md`, "A stray write, on four harts".

Inside those bounds it can still leave the system unable to go on. It can vote no for
good. It can set its own round number to anything, and if the others have parted as
well, no rule brings four such numbers together. It can spoil the side's instance it writes and, through its observer's
code, that observer's copy, and two wrong of five are not put right. Neither gets a wrong
value recorded. Both end in no work.

## What the simulator tries

The simulator is for trying this page. It runs these rules over a plain array of bytes,
and what this page claims rests on its run of single faults. It tries single faults of
the kinds this page names, each kind run whole or drawn from at random, and says what
it does not try. `simulator.md` has the
whole: the system for the run, the faults and where each lands, how a run is judged, and
what is run.

**The system for the run** is one scope with one part, the kernel's part of `edge.md`,
and since stage 5 input for every period, drawn or given.

**How a run is judged.** Five things are judged, by a note the simulator keeps for
itself: nothing false is recorded; no record past a reading that was not clear; it comes
back; what is sent is what the send read; and the end, that a run ends right after a
send that asks it and nowhere else. The fourth and the fifth are stage 5's, built in the
simulator and on the machine.

## How this stands to the Lean ring

`design.md`, "What the proof covers", says how: a reading, and not a proof. What this page
claims rests on the simulator's run. No Lean model of this protocol was made.

## What is not settled

- **The offsets of the edges and slices**, and so how often a busy host makes a period
  record nothing.
- **Eight periods** is a first guess at how long coming back may take. In the faults run
  so far the most any took was one.
- **No finding names a hart that has stopped.** Its answers and its vote are missing, so
  no work is done, and what the others find is a result that is missing. Since stage 5
  H0's status row names an observer whose answer is of another period, which is how a
  hart that has stopped is seen. It is H0's own reading and is not recorded, and H0
  stopped shows nothing.
- **The first look holds a label to its round and not to a period.** A value left by a
  refused try carries the next round's number. It is read as that round's value only if
  the harts' numbers come to that round with no record, which takes three numbers changed
  alike. Two numbers changed alike to the round below send the other two back, which
  gives up a record or stops for good, and reads no refused value. Both are outside one
  fault.
- **Two references of one thing changed alike**, two faults, make repair copy the wrong
  byte into the thing and the third reference, after which every look is clear:
  `spaces.md`, "Not settled".
- **A hart whose own kernel does wrong** is not tried in the simulator's run. Its bounds
  under "One hart doing wrong" are argued, and held in the runs by hand that made a
  kernel do wrong (`harts.md`, steps 7 and 9). Whether the machine's lockable memory
  protection could hold it is not found out in stage 4, and waits until the firmware is
  ours.
- **A page table that sends reads or writes elsewhere.** An entry of a user domain's
  table changed while it runs is inside one fault's claim only as one byte of the last
  level: `harts.md`, "A stray write, on four harts". Some one-byte changes were made by
  hand through the emulator, as a piece began or while harts ran; none in more bytes or
  above the last level. The rest waits for faults put in from outside the machine.
- **What nothing watches**, which `design.md` lists: among it, a record of what was found,
  old answers that a clock gone back would make this period's, and a step of the kernel's
  that its own rules keep refusing, which stops all work for good.
