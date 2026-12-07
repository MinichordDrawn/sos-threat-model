# SOS OS: the edge of the machine

Stage 5. The companion to `design.md` and `protocol.md` for the one device the system
has: a console that a person types at and reads. `protocol.md` is one scope with no
device. This page adds the device, and changes no rule of that page but where it says
so under "What this page changes".

Fourth draft. Three readers who had seen none of the reasoning checked the first
three (`records/briefs/88-handback.md`, `90-handback.md`, `91-handback.md`), and a
fourth checked what this draft changed (`92-handback.md`). It answers all four.
None found a case in which something false is recorded. The second found one in
which bytes are sent that H0 did not write, from one changed byte of H0's own
kernel's page table, which this page now puts outside its claims. All eight of its steps are built, as the order of building at the page's end says. Where a thing is believed and not tried, it says so.

## What is claimed

With one fault at a time, as `protocol.md` has it, of the things its table names and
the input copies this page adds, but for H0's own kernel code and page table:

1. A typed byte that has been written to two input copies is taken into a recorded
   round by both sides alike, or by neither.
2. The value of a round that is recorded follows from the value before and the bytes
   of two input copies of the period it was recorded in, and from nothing else
   typed. What was drained in a period in which no round is recorded or kept is
   gone.
3. Once boot is over, every byte a kernel sends is of a row, but the leaving, which
   the send that asks the end sends once, after its rows. A row is worked out from
   the value of the round this period's first look found clear, with the two sides
   compared at the send; or it is the status row, which is H0's own gate's reading;
   or, since stage 6, a lower row: the menu's, from the kernel's value as the two
   sides compare it, or a program's, from its slot for the round H0 holds under
   its permit for the program (`programs.md`).
   A row cut short is the first so many bytes of a row.
4. Nothing remembers what was sent. Every row is sent again within a fixed count of
   periods that send rows one after another. A period between them that sends none, or
   that leaves a row out because its two workings differ, begins the count again.
5. As built, one hart's kernel alone holds the calls of the device.

Not claimed: the device, and the hart that holds it; the firmware; the terminal; the
person. "What nothing watches here" says what each can do.

## The device, and its hart

The device is the firmware's debug console, both ways. Boot writes whole lines by it, and
H0's kernel its rows. Its read waits for nothing, writes nothing when nothing is
typed, and gives back how many bytes it wrote into the memory it is handed, never
more than asked: tried by hand at step 1, in 73,728 calls
(`records/briefs/93-handback.md`). Any hart can call it. No device of the machine is
mapped by any page table, as now.

**H0 is the device's hart.** Its kernel's first code page holds the routine that
writes and a new one that reads. In the kernels of H1, H2 and H3 the place of each is
a stop, as the place of the routine that ends the run already is. So a kernel whose
code is as built never calls the console but H0's. The timer's call stays in all
four, so a hart that executes wrongly can still reach the firmware with any number:
the firmware is not ours. Boot's own call of the console stays in memory after boot,
where only a hart with translation off could run it.

**Once boot is over, a kernel sends rows, and one thing else, once: the leaving, at
the run's end.** The line each hart
prints when it begins, the line of a hart that stops, and the line at the run's end
all go, H0's among them. Boot's last line, sent before it asks for the other harts,
ends with the terminal's code that clears it and hides the cursor; the line boot sends when the
firmware refuses to start a hart follows that. What a kernel's first line took, which
only its look at its programs gives, its first wait takes. The first hart that did
not begin is seen in the status row, by its observer's answers. H0 not begun
shows nothing.

**A hart that stops sends nothing.** Every stop a kernel's own code makes on its
stack ends in one routine, in assembly, that loads four registers named once in
`kernel` and waits for ever: a number for the kind of stop, and three words. For a
trap those are its cause, place and value, copied from the machine's own registers.
For a stop the kernel's code decides, the number says which reason and which kind
of it, and the words are the three words that reason carries, or for a panic the
place in the code. What does not fit is lost: a panic's message, a reading, and of the
store's own reason all but its kind. Three stops do not reach the routine, as now: a stop on no
stack, the two faults `harts.md` has coming round for ever, and a hart that begins
with translation off in boot's first code page. They are read from outside the machine, by the
tool beside it. What the others see is the stopped hart's answers of another period.

**A call the firmware refuses stops H0**, as a refused line does now: the read, a
row, the shutdown. So does a read answered with more than was asked. A row the
firmware writes in part is under "What is not settled".

## A period, with the edge

Two slices are new and one goes. In order: **in**, the first look, the work of each
row, **out**, the second look, the vote, the record, the four repairs. The line's
slice, which came last, goes. In and out are H0's alone, and the other three harts
wait in them. This page needs each kind of slice to have a length of its own, which stage 4's
last step, the period's length from measurement, built. Both are measured
(`records/briefs/125-handback.md`), by the rule of the other kinds
(`clock/README.md`).

Both pieces run with interrupts closed, as the line does now, and neither is ended at
its edge. An edge between the firmware's answer and the copies would lose what was
typed. So each **begins only where the clock says it has room**: the reading taken at
its trap must lie in the first half of its slice. A drain that may not begin is not
made, and nothing is recorded that period. A send that may not begin sends nothing.
Each is short by what it is: the drain is one call and three writes, and the send a
fixed count of calls of a fixed length, with one more, the leaving, where it asks the end. Held longer than that by the firmware, a
piece makes H0's next look lost, and then nothing is recorded that period. A look
only late is what the first thing below speaks of.

Three things this order gives, and the rules below rest on them:

- **In lies before the first look**, in time as well as in order while the firmware
  answers in its measured time. A change of H0's kernel code or page table that acts
  in the drain is then found by that period's look, before any step takes a copy.
- **No step runs beside a drain.** A step needs a permit, a permit needs the
  coordinator's first answer of this period, and H0 makes that only after its drain
  has ended.
- **Out lies before the record.** `protocol.md` says nothing is sent on a record
  before the next first look. What is sent in a period is the value of the round its
  first look found clear, and what a period records is first shown in the next
  period that sends rows.

The drain is before every look of its period, and is no work on a record: it writes
the copies, and no step takes a copy before the look.

## Input

**An input copy** is a new stored thing: a count, sixteen bytes, and last the period
it was written in. A count above sixteen, or a byte past the count that is not zero,
is no input copy. There are three, each in a page of its own in block 1, and their
one writer is H0's kernel, in the in slice. Boot fills each with count zero, zeros
and period 0. No look compares them. A copy is one write, with its period last.

**The drain.** In the in slice H0's kernel first reads the last copy it writes, the
third. If that decodes and is of this period the drain was made, and it does
nothing: once in a period, held by what is stored, as a look is. Otherwise it fills
a place of sixteen bytes on its own stack with zeros, asks the firmware once for up
to sixteen bytes into it, writes zeros past the count it is answered, and writes the
three copies in order. It does so in every period, typed or not, so a period with
nothing typed has three copies of count zero. Bytes it did not ask for stay in the
device.

**Taking it.** The step of the kernel's part, and no other step, can read two things
more than now: its own stage's period, one word, which the kernel writes at the fill
and the step still cannot write; and the three input copies, each copied out twice.
No program's step is given either. The period's page was not mapped for the step at
all. Mapped to read, one changed byte of its entry could give leave to write, which
then needs a step doing wrong as well: two faults.

The kernel's part, which today is a counter, grows: the counter and its complement
as now, how many bytes were ever typed, the last thirty-two bytes typed, and whether
the end was chosen, and since stage 6 what is shown, the menu with its mark or a
program (`programs.md`). Its step takes the first two copies, in the order (0, 1), (0, 2),
(1, 2), that decode, are of its stage's period, and equal each other. Then it writes
the new value: one added to the counter, the count grown, the bytes shifted in, and
the keys taken by what is shown, the end set where they choose `exit`: with the
menu shown the end key, one byte, chooses it. With no such two it writes
nothing, and its stage stays the pattern: `protocol.md`'s rule for a step that reads
bytes that are no value. The second look then finds a result that is no value, and
nothing is recorded.

So a step takes the input of the period it runs in, and no other, and reads no
clock: the period is the kernel's word. What holds it:

- a step takes only two copies of its stage's period that agree, and two copies of a
  period exist only if that period's drain wrote two;
- its stage's period is this period unless it is changed, and then the kernel's copy
  of the stage into a slot, which still requires this period, copies nothing;
- a doing made a second time in its period works from the same slot and the same
  copies, and gives the same bytes.

**One case is left, and the two sides hold it.** `spaces.md`, "What is left of
this", has a stage's period changed to a later period after its step is done: that
period's copy then copies a result an earlier period worked out. Here that result
took the earlier period's input, on the round the harts still hold. It becomes a
round's value only if the other side, working from the later period's copies, gives
the same bytes; and the step gives the same bytes only from the same input, since
the count's growth says how many bytes were taken and the last bytes say which. So
the value recorded is still that period's. One side's bytes were made early, from
input that was the same. With nothing typed in either period, that is so.

`allowed` for the part, of two values and nothing else, as now: the counter above the
one before; the typed count not below, and above by sixteen at most; the last bytes
the old ones shifted by that many; the end never unset; and what is shown one
that may follow, from the menu anything, from a program that program or the menu
with its mark on it and the end as it was. It does not know what was
typed. The two sides are what catch a wrong byte.

**Keys drained in a period that records nothing are gone.** The next drain writes
over them. A system that is not working takes no input. Not built: copies kept until
a round takes them, which would lose no key and would need a count of what was
drained that is stored, checked and put right.

## Output

**The screen** is a fixed grid of rows and columns, as data in `parts`. Each row is
worked out whole, every cell a printing byte: a total function of what is read gives
the cell, a number is shown at a fixed width, and a byte that does not print is
shown as a dot. A row is sent as its place, by the terminal's code for a row and the
first column with each number at two digits, and then its cells: the same count of
bytes every time, no newline, and one call of the firmware. So the console needs a
way out for a run of bytes of fixed length. Its whole lines are boot's alone.

**The send.** In the out slice H0's kernel reads first and sends after, in this
order.

1. Its own copies of the four votes and the four second answers, which at out are
   still those of the period before. The send is their second reader.
2. Its gate's permit, as a hart makes before a step. A permit is leave to work on a
   record, and a send is work on a record, its third taker.
3. With a permit for `r`: side A's slot for `r` and side B's. Both must be labelled
   for the round and equal, label and bytes, and the bytes must decode. The first
   look made that comparison among all five. The send makes it again of two, because
   a byte can change after a look.

**One function gives the permit or the reason**, and the gate and the status row
both take it from there, so the two cannot read the answers two ways. It reads the
four first answers in observer order. The first that is not there, which does not
decode or whose two copyings-out differ, or is of another period, or is a finding,
is the reason, with whose it is and all a finding names. Of one answer the three
are asked in that order, so a finding of another period is an answer of another
period. Failing that, the first that is clear for another round than the
coordinator's, with both rounds, since either may be the wrong one. Failing that,
that all four are clear for a round the hart does not hold. Failing that, there is
a permit. An answer never written this period is one of another period. The vote
and the record take their readings from functions of the same kind, so no two
readers of one copy read it two ways.

If any of the four first answers H0 read is a finding that H0's own kernel code or
page table differs, whether or not it is the reason, H0 sends nothing at all this
period: what it would send goes through the thing found.

Otherwise it sends **the status row**, in every period. As built it is four rows of
the screen (`rules/src/row.rs`), and this page goes on saying the status row for the
four. The row is a total function
of what was read, and says:

- the period, and since stage 6, with a permit and the sides agreeing, who has
  the lower screen: the menu, or a program and the round H0 holds of it
  (`programs.md`);
- the permit for `r`, or the reason;
- with a permit, whether the two sides were labelled, equal and a value, or which
  of the three failed;
- of the period before: the four votes, read in hart order by the function the
  record takes its reading from. The first that is not there, of another period,
  a no, or a yes for another round than H0's own, asked in that order, with whose
  it is; or that all four were yes for one round. Where they were not all yes,
  also the four second answers, read as the first answers are but for the round
  the hart holds: the first that is not there, of another period or a finding;
  failing that the first clear for another round than the coordinator's; or that
  all four were clear for one round.

The status row is H0's own reading of its own copies and is not recorded state. It
is how a person sees that the system has stopped, and whose answer stopped it, at
the first look in this period and at the second look or the vote in the next.

With a permit, and the two sides agreeing, it then sends the rows of that value by
the scan. Each row is worked out twice, once from its own copying-out of side A's
bytes and once from side B's, and the two are compared as the last act before the
call. As built the two compared are rows as values, and the bytes the firmware is
handed are made after, once, from one of them (`kernel/src/send.rs`). A row whose two differ is not sent, nor any after it in that send, and that send
asks no end. That is outside what is claimed: it shortens
the stretch in which a row exists once.

**The scan.** A period that sends rows sends a fixed count of the value's rows,
one constant in `parts`, starting from the row its period's number gives, the
remainder of the number over the count of rows, and going round, each row once.
It is one function, in `rules`. At stage 5 the value has two rows and a send sends
two, so both go in every such period: the first row first in an even period, the
second first in an odd one.

**The value's rows** are at the two places below the status's four. The first is
`value: counter ` and the counter, twenty digits. The second is `value: typed `
and how many bytes were ever typed, twenty digits; a space, `last ` and the last
thirty-two bytes typed, one cell each, the oldest first, where a byte below 20 or
above 7E, and a place no byte has yet come to, is a dot; a space, `end ` and `yes`
or `no`. Every other cell is a space. Where each field lies is one table in
`parts`, and a value wider than the screen does not build.

**The end.** A fixed key, the end key, chooses `exit` where the menu is shown, and
where a program is shown brings the menu back, its mark on that program. It is
input like any other: the step sets the end in the value where `exit` is chosen,
and the round is recorded. At the next out that sends rows H0's
kernel, having sent them, decodes each side's bytes apart, and if both have the end
set it sends the leaving and asks the firmware to shut the machine down. The leaving
is a fixed run of bytes, said once in `parts` beside the screen: the terminal's code
for the first column of the screen's last row, the code that shows the cursor
again, then a carriage return and a newline. The firmware puts a carriage return
of its own before the newline, so seventeen bytes reach the device where the
kernel hands sixteen. A run that does not end by `exit` leaves the cursor
hidden, which is the terminal's. It leaves a person's
terminal on the line below the screen: without it a
prompt landed at the end of the last row sent. It is the one thing a kernel sends
that is no row, and it is sent only there, once and last. The run of six periods,
which was there for trying the kernel, is gone, in the simulator
(`records/briefs/114-handback.md`) and on the machine (`115-handback.md`). A run in
which H0 has no permit again does not end by itself.

## One fault at a time, at the edge

| The fault | When | What happens |
| --- | --- | --- |
| One byte of an input copy | after the drain | The other two equal each other and are taken, on both sides. The next drain writes the copy whole. |
| The third copy's period, turned to this period | before the drain | The drain is not made. No two copies of this period agree, the steps write nothing, and nothing is recorded. What was typed stays in the device, and the next period drains it. |
| The third copy's period, turned to the next period | after the drain | This period takes the first two copies. The next has no drain, and nothing is recorded in it. The period after drains. |
| The third copy, made no copy of this period | after the drain, with the in slice begun again | The firmware is asked again and all three copies are written over. What the first drain took is gone, though the period may record. |
| The drain ends early, and H0 goes on | after no copy, one or two | In the simulator alone: on the machine the drain is not cut. After two: those two are taken. After fewer: nothing is recorded. |
| H0 is slow, and its in slice is lost or its drain may not begin | a period | No drain. No copy is of this period, and nothing is recorded. What was typed stays in the device. |
| H0 stops inside the drain | after any copy | Its first look is never made, so no hart has a permit and nothing is taken. No work after, as for any hart that stops. |
| A stage's period | after its fill, before the step has read it | The step finds no copy of that period and writes nothing. That side's result is missing. |
| A stage's period, turned to the next period | after the step has read it | The copy copies nothing, and nothing is recorded. In the next period that result can be copied, as under "Taking it": the round records only if the next period's input is the same as this one's, byte for byte. Turned to any other period, the copy copies nothing and no more follows. |
| The step's entry for a copy's page, or for its stage's period's page | before its piece is entered | The piece is not entered, by the comparison before every entry. Changed while it runs: that side reads another copy, which with no other fault is alike, or reads a word that is no period any copy has, and writes nothing. |
| A side's slot for `r` | after the first look, before the send has read it | The send finds the two sides differ, says so in the status row, and sends none of the value's rows this period. As `protocol.md` has it for that slot: it is copied back in repair, or the round records and the slot is then scratch. |
| H0's copy of a first answer, or H0's round number | before the send | H0 has no permit and sends none of the value's rows. The status row says what H0 read, which no observer found; if that is a finding of H0's own kernel, nothing is sent. Nothing is recorded, as now. |
| H0's copy of a second answer or of a vote | before the next out | As `protocol.md` has it for each. The next status row reads a changed copy of a vote, and is wrong about the period before for one period. A changed copy of a second answer it reads only where a vote was not yes: with four yes votes the row is as it would have been. |
| A vote ends early, or a late record is taken back | a period | H0's own copies can be all clear and all yes while the round does not move. The status row then shows nothing wrong. |
| The send ends early, and H0 goes on | after any row | In the simulator alone. The terminal holds rows of two rounds until the scan sends the rest. |
| H0 is slow, and its out slice is lost or its send may not begin | a period | Nothing is sent in it. A send held after its reading sends late. One that reads late, beside the second look, can read a copy caught between two stores as a finding no observer made, and says so of the period before. |
| Any byte of H0's kernel code or page table | any time | Found at the next first look, and not put right: no work from then on, as `protocol.md` has it. Nothing a changed drain wrote is taken, while the drain ends before the members' looks reach H0's code. H0 sends nothing from the look whose answers name the change. Where its stray write parted the round numbers first, the answers name those, and H0 goes on sending status rows through what changed. |
| Any hart stops | after its votes are written | The other three may record that round. Every look after finds the round numbers differ, so H0 never has a permit again. The round is never shown, the status row says the numbers differ, and the end key no longer ends the run. |
| H0 stops | any time | No drain and no send after. The screen stays as it was, with rows of two rounds if H0 stopped between two rows, and nothing says so. No work is done after. |
| The end, set on one side's bytes alone | after its step | The sides differ. Nothing is recorded and nothing ends. |
| A side's slot for `r`, so that the end reads set or unset | after the first look, before the send has read it | The send finds the two sides differ, sends the status row alone and asks nothing. The end, if it was typed, is asked at the next send that sends rows. |
| The end key | drained in a period that records nothing | It is gone, as any key is. |
| The end key, typed twice | any time | With the menu shown, the first round recorded with it ends the run at the next send that sends rows, and the second is never recorded. With a program shown, the first brings the menu back and the second, in a later period, ends the run. Two in one period only bring the menu back. |
| H0's send ends early, or its out slice is lost | where the end would be asked | Nothing is asked that period. |

## What nothing watches here

**The device is a trust boundary of its own.** The ring of this scope ends at it.
What is on its far side, the device and the hart that holds it, would need a ring of
its own: three devices carrying the one typed line, each read by its own hart, and
compared before a byte is taken. This machine has one device, so that ring has one
member, and what follows is what one member cannot hold.

- **A typed byte exists once** from the device until H0 has written two copies: in
  the device, in the firmware, and in the place on H0's stack. One byte of that place
  changed is written to all three copies alike and recorded as typed. Nothing in this
  scope can tell it from another key.
- **A row exists once** from its comparison until the firmware has read it from H0's
  stack. One byte changed there is a wrong cell until the scan sends that row again.
  It is not recorded.
- **H0 doing wrong.** It can hand both sides bytes nobody typed, send bytes that are
  no row, and shut the machine down.
- **H0's own kernel code or page table changed**, until a first answer names it. A
  row is handed to the firmware by where H0's stack lies in the machine's memory. If
  H0's entry for that page names another, the firmware reads bytes H0 did not write.
- **The firmware**, which writes into H0's stack at the drain and reads it at the
  send, can hold H0 for as long as the device takes no bytes, ten seconds seen, and the
  whole emulator with it. Handed an address with no memory behind it, it holds the
  hart for ever and says nothing. And it prints lines of its
  own: one of them when a user piece runs an instruction that is none, where the
  last row left the terminal's place. **The terminal**, which is asked to place rows
  and may not.
- **A hart that executes wrongly** can call the console by the timer's call. One
  register changed at a hart's own call of the timer can be enough: by hand, in
  the optimised build, at H1's or H2's own call, the firmware then began to write
  4,120,000 bytes that are no row, 2.2 megabytes of which reached the device, and
  held H0 with it;
  in the unoptimised build the firmware refused the call and the hart stopped
  (`records/briefs/102-handback.md`). Each
  kernel's first code page is held to its design at boot, and the look at every
  second byte is not whole, as `harts.md` says.
- **The person at the console**, who is whoever holds it.
- **A record of what happened.** The status row shows what H0's gate read in this
  period and of the one before. Nothing keeps it after. `design.md` put a stored
  record in this stage. No step can read an answer, so a record that is a part
  cannot be made by these rules, and this page does not build one.

## What this page changes

In `protocol.md`:

- "Everything that is stored": the input copies. A stage's period has a third
  reader, the step of the kernel's part. A second answer and a vote have a second
  reader, H0's send in the period after, so they are not dead to every reader at
  the period's end.
- "One period": the two slices, and the line's slice gone. The list of writes gains
  an input copy. The list of entries gains the drain and the send, which are not
  ended at their edge and begin only in the first half of their slice. "Once in a
  period" gains the drain. A permit is made in the out slice too, for the send, and
  one function gives the permit or the reason, with the vote and the record on
  functions of the same kind. What the step of the kernel's part can read.
- "One fault at a time": the rows of this page's table.
- "What the simulator tries": the system for the run has the grown part, and input
  for every period, drawn or given. A period's input is what its drain wrote:
  what is drawn for a period with no drain stays in the device for a later one. `S(r)` is worked out from the inputs of the
  periods in which a round was recorded or kept, in the run under test. Round 0
  counts as recorded. The simulator's note gains what each send read. A fourth
  thing is judged: a value's row is sent only in a period whose send made a
  permit, and is a row, or the first so many bytes of a row, of `S(q)` for the
  round `q` that permit was for; and every status row is the status row's
  function of what the note shows that send read. Since `records/briefs/107`
  the judge holds more, by its own reading: that row only where the two sides'
  slots for `q` were read labelled for it, equal and a value; since
  `records/briefs/121` the rows the scan gives for that period, in its order,
  each the row of `S(q)` at its place, after the status's rows, any left off the
  end, and no other; no row past the entry's limit; and nothing sent where the
  send's reading was not noted.
- "What is not settled": the status row names an observer whose answer is of
  another period, which is how a hart that has stopped is seen.

In `design.md`: the two sides share the three input copies, which neither writes and
each takes by two of three; a period is stored in an input copy too, and a stage's
period is read by a step; a permit has a third taker; the drain comes before the
look and is no work on a record; "What nothing watches", the edge as this page has
it, the three logs and the mark it speaks of not built, and no stored record of what
happened; stage 5's console on the host is the tool that holds the kernel to the
simulator, which learns to type.

In `spaces.md`: a period is eleven slices, fourteen since stage 6. The table of what each domain can touch:
the step of the kernel's part reads its stage's period and the input copies; H0's
kernel writes the copies. "The call, and what the copy trusts": the period's page
is mapped for that step to read. A kernel piece reads one thing more, the
firmware's answer at the drain. The table of cut writes: an answer or a vote
first written in a period is read by the send under its old period. A kernel
prints no line as it begins. The line
written with interrupts closed becomes the drain and the send.

In `harts.md`: the table of slices. The table of edges, where the last repair is
followed by in, and which gains in to the first look, the work to out, and out to
the second look. Boot's order: its last line clears the terminal, and comes before
it asks for the other harts. How a hart begins, with no line. A hart that stops
sends nothing, and ends in one routine. The run's end. A kernel makes four calls of
the firmware, and H0's alone three of them. What each kernel can touch: H0's alone
writes the copies. The layout: three pages more in block 1, held apart as every
stored thing is.

In `programs.md`: nothing yet. See "What is not settled".

Each sentence is changed in its page by the building step that makes it true, as
`spaces.md` and `harts.md` did. Those of `protocol.md` and `design.md` were not: they
are changed since `records/briefs/117`, for steps 2 to 4 and the two parts of step 5
that are built. What `protocol.md` had under "What the simulator tries" is since in
`simulator.md`, beside it.

## How it is built, in order

Each step is built red then green by a fresh builder and checked by a fresh reader.
The simulator comes first wherever a rule changes. The tool beside the machine, in
`against`, works at every step: it stops the machine in every period's in slice,
where it takes that period's input, and in the second half of the period's last
slice, with every hart waiting.

1. **The device, tried by hand**, on this host. Done
   (`records/briefs/93-handback.md`), and what it found is in this page.
2. **Out, under a permit.** The out slice in place of the line's: the send begun
   only in the first half of its slice, the one function for the permit or the
   reason, the readings in their order, and the fourth thing judged. Built
   (`94-handback.md`) and checked by a fresh reader (`98-handback.md`).
3. **Rows, and one writer of the device.** No call of the console in the kernels
   of H1, H2 and H3, no line from any kernel, every send a row at its place, and
   every stop a kernel's own code makes ending in the one routine. Built
   (`100-handback.md`, `101-handback.md`) and checked (`102-handback.md`): nothing
   false was shown or recorded. The holes the reader found in what checks the
   step are closed (`106-handback.md`, `107-handback.md`), and the closing was
   checked narrowly (`111-handback.md`, `116-handback.md`).
4. **Input as stored things.** The grown part, the input copies, the in slice with
   its drain begun only in the first half, and the step's reading of its stage's
   period and of the copies. Built (`104-handback.md`, `105-handback.md`) and
   checked (`108-handback.md`): nothing false was shown or recorded.
5. **The drain.** H0's read, one call a period. The end key, the leaving and the
   shutdown, and no count of periods. A fifth thing is judged: a run ends right
   after a send that asks the end, and nowhere else. The tool types and ends its
   runs by the end key, or by a script's own keys choosing `exit`, in whichever
   period the simulator's send asks the end. Built in three (`113-handback.md`, `114-handback.md`,
   `115-handback.md`) and checked (`119-handback.md`): nothing false was found,
   and nothing failed on a kernel whose read takes nothing typed, which step 7
   closed.
6. **The screen.** The grid, the rows of the value, the scan. Built
   (`records/briefs/121-handback.md`): the value's second row, laid out by a
   table in `parts`; the scan, one function in `rules`; two rows a send; the
   judge holding the rows the scan gives. Checked by a fresh reader
   (`records/briefs/124-handback.md`): nothing false shown.
7. **The kernel held to the simulator, with input.** The tool also holds what the
   copies held, over the run, to what it typed. Faults of an input copy put in from
   outside the machine. Built (`records/briefs/123-handback.md`): each period's
   taking must be the next bytes typed, before the simulator is given it; with
   nothing put in, a run its key does not end is a failure. Since
   `records/briefs/125` the read is handed no count: it asks for as many bytes as
   its buffer holds. Not yet checked by a fresh reader.
8. **The lengths of in and out**, from measurement: each piece fits half its
   slice. Built (`records/briefs/125-handback.md`): in 110,000 and 280,000
   counts, out 330,000 and 440,000, from the first host's measure then. Measured
   again with a program at stage 6: in 120,000 and 460,000, out 330,000 and
   680,000 (`clock/README.md`), which a fresh reader checked
   (`records/briefs/146-handback.md`).

## What is not settled

- **How much one drain takes.** A copy holds sixteen bytes and a drain asks for
  sixteen. On this emulator the firmware leaves the device's store off, so the
  device holds one byte. Typed as `cargo kernel` runs it, the emulator holds 33
  more for it, one read gave up to sixteen, and what is typed beyond the 33 while
  nothing reads is lost and nothing says so. Typed through a pipe a few bytes at
  a time, nothing was lost and a read gave one or two; forty at once, with the
  machine held, gave sixteen, sixteen and one, and seven were lost
  (`records/briefs/119-handback.md`). A key typed before the firmware has
  started the kernel is lost too. So a drain of one call takes from
  one byte to sixteen, by how the bytes come. A drain asks once: what one call
  does not give stays for the next period's (`records/briefs/113`, decided 1).
  A real device is not tried.
- **A row the firmware writes in part.** The firmware's rules are believed to allow
  it. It was not seen in about 8,500 calls, a host that stopped reading among them:
  this firmware waits inside the call. So it stays a refused call, and H0 stops.
- **Which key ends the run.** The byte 04 passed every way it was typed, and is the
  end key as drafted. These cannot be: 01, the emulator's own; 0D, dropped where
  the emulator's input is a pipe; 00, dropped at a console; and every byte above
  7F, changed at a console. Whether a person's own key for 03 reaches the machine
  or ends the emulator is for a person to try.
- **How many rows a period can send.** A send sends two of the value's rows,
  which is decided and not measured: a run's first send, of six calls, took
  longer than half its slice in both builds (`records/briefs/121-handback.md`,
  part 6), and the out slice is since sized to that send as measured.
  On this emulator a row of 68 bytes cost about 1,340 counts as `cargo kernel` runs
  it, and six times that through a socket. On a board the line is believed to
  carry about eleven bytes a millisecond. The terminal's codes reach the host byte
  for byte; whether a terminal places a row by them is for a person to see. A row
  below the terminal's last line, or wider than it, lands where it should not.
- **A stopped hart on a board.** Its registers are read through the emulator.
  Nothing reads them on a board, and a person sees only the status row.
- **A screen that changes fast**, sent in few bytes, is stage 6's. The other slot
  of an instance is scratch and is no record of what was shown.
- **Typed input for programs**, in `programs.md`. The key that gives typed input to
  the kernel can be drained in a period that records nothing, and is then gone like
  any other. A program that misses rounds loses keys with nothing to show it but
  the count. Stage 6 may need the copies kept until a round takes them, which this
  page does not build.
- **A ring for the device.** A board could wire one typed line to three of its
  devices, each read by its own hart. Not here.
- **A stored record of what was found.** The status row is all there is.
