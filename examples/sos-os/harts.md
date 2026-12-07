# SOS OS: four harts

The companion to `design.md`, `protocol.md` and `spaces.md` for stage 4: the kernel is
taken from one hart to four. `protocol.md` is written for four harts already, and the
simulator runs it for four. This page says how the machine is made to match it.

Sixth draft. Five readers who had seen none of the reasoning checked the first
five, by reading: `records/briefs/30-handback.md`, `32-handback.md`,
`34-handback.md`, `35-handback.md` and `42-handback.md`. Steps 1 to 10 of "How it is
built, in order" are built or done, and what they found of the machine is in here.
Step 11, the length of a period, is built, and the lengths as they now are were checked
by a fresh reader at stage 6 (`records/briefs/146-handback.md`, `148-handback.md`). Where something is argued and not tried, or
is believed of the machine and not seen, this page says so. The fifth check found no
way for a hart to begin as another hart, or in another kernel, that the routine does
not stop.
It found a number the build did not have, registers the routine did not write, and
runs by hand that could not show what they claimed. Those are put right in this
draft.

## What stage 3 had, and what was wrong with it

- **One hart ran every entry**, one after another, in 23 slices. `protocol.md` has
  four harts, each with its own entries, and the harts of a phase working at once.
- **One kernel was four writers.** The kernel's row of "What each domain can touch"
  was the four kernels' rows together, so the one kernel could write what any hart's
  kernel writes. `protocol.md` bounds a hart doing wrong by what its own page table
  gives, and at stage 3 that bound did not hold.
- **Six of the twenty named things were stand-ins** until step 8: the code and page
  table of the kernels of H1, H2 and H3, which did not exist.
- **Memory was lent.** A piece was handed a slice of the pages to read or to write,
  and every `unsafe` block that made one was sound because, on one hart, nothing else
  ran while the slice lived. On four harts another hart writes those pages.
- **One stack, one way in.** Every entry set the one kernel stack and the one kernel
  page table.
- **What was argued for one hart.** `spaces.md` said of a stray write that hits a
  stack or a stage's bytes that nothing follows, because no other piece is running.
  On four harts one is.

## What was seen of the machine

Tried at step 2, on the emulator and its firmware, and written down in
`records/briefs/31-handback.md`:

- The firmware starts one hart in the kernel and holds the other three stopped. Which
  one it starts changes from run to run: each of the four was seen.
- It hands a hart its number in a register. A hart the kernel asks it to start is
  handed, as well, one word the kernel gave for it.
- It starts every hart with that hart's timer already fired and the flag up. A hart
  that waits without setting its timer does not sleep.
- A hart already started is refused. A number no hart has is refused.
- The four read one clock, and each has a timer of its own. That a timer wakes no
  other hart was seen of the three started harts. Of the booting hart it could not be
  seen.
- The emulator runs its four harts at once, unless it is told to run them in turn.
  Run at once, an edge's trap came about 8,000 counts after its edge on average and
  27,215 at most, in 690 edges, whatever the other harts did. Run in turn, a hart
  that never waits takes whole slices from the others, so the kernel is never run
  that way.
- A line handed to the firmware in one call came out whole, 480 lines of 480. Handed
  a byte at a time, lines were cut into each other.

## The harts

**Four harts of the machine carry H0, H1, H2 and H3. Which carries which is data**,
written once, because machines number their harts differently. On the emulator the
machine's harts 0 to 3 carry H0 to H3. On the board bought for this the machine's
first hart cannot run a kernel, and the data will say so. A hart of the machine that
the data does not name is never asked for, and if the firmware starts boot on one,
boot stops with a line.

**Each hart has a kernel of its own, built apart, knowing which hart it is**, as each
user program is built knowing who it is. The four are one package with four programs,
built from one source and linked to run from one address.

- **They differ in one thing the source gives: which hart.** Everything else in which
  they differ follows from that, through `parts` and the data of which hart carries
  which, and is in the kernel's instructions:
  the number of the machine's hart that carries it; the word that makes its own page
  table the machine's; where its stack lies in the machine's memory; and, for each
  user domain it enters, the entries that domain's first table must hold.
- **No stored word says which hart a kernel is, and a kernel's instructions load
  nothing to find out.** At every entry it writes its table's word to the machine, as
  it writes every register it relies on, before it touches memory. What `spaces.md`
  says of the trap is unchanged: its first instructions touch no memory before the
  kernel's own table is the machine's.
- **Which kernel a hart runs is still found through stored things**: at a trap from
  user mode, through the user domain's entry for the kernel's region, and after
  that through the kernel's own page table. Those are compared as stored things are.
- **No kernel lies where it is linked.** The link puts each in pages of its own, as it
  puts each user program, and each runs only through its own page table. Nothing
  copies code.
- Each kernel has a page table of its own. It maps that kernel's code at the one
  address every kernel is linked to run from, and that hart's stack at the one
  address every kernel's stack has, and maps neither anywhere else. Both addresses
  lie in the kernel's region, so one entry of a first table covers a kernel's code
  and its stack, as now. The stack's address is where the lowest 32 of boot's stack's 48 pages lie.
- A changed byte of a kernel's code or of its page table can make that hart run as
  another: the number, the table's word, or an entry above the last level that maps
  its code or its stack to another kernel's. Then two harts run one kernel on one
  stack, and that is two harts doing wrong, not one. `protocol.md` puts a kernel's code
  and table outside what is put right. This page puts what follows from that change
  outside what it claims. One changed byte of a kernel's last-level table cannot do
  that: "A stray write, on four harts".

**Boot is a program of its own, and no kernel.** It is built apart, linked where the
firmware enters the machine, and lies there: in the 128 pages of code, and on the
stack, that were the one kernel's. It runs with translation off from its first
instruction to its last. No kernel holds boot's code, and no page table maps boot's
code or its stack: once the last hart has left boot, no right kernel can run it but
for one stop, below. Boot's first code page is a jump, where the firmware
enters, and at every second byte after it a way to one stop that touches no
memory; the rest of boot lies past that page. A kernel whose table's word lost
its mode runs on at the linked address with translation off, in that page, and
comes to the stop: that is a kernel's code changed, outside what this page
claims, and it ends as a hart that stops. Boot's build builds the user programs and
the four kernels, and its link lays them. What boot and the kernels share is a
library whose build builds nothing, and a
kernel's build builds nothing, so no build builds itself.

**How a hart begins.** Every kernel has one routine a hart begins at, the same in all
four. It has three places, each at a distance from the start of the kernel's image
that is written once, in `parts`: its start; the stop that lies just after its write
of the table's word; and the place it goes on at, on a multiple of four. Each
kernel's own link holds the second and the third against numbers the build writes.
The whole of a kernel's first code page is fixed, the same in the four but for
their numbers and the same in both builds: the routine and its four stops, the
ordinary trap entry, the entry's stop, and the wait, each at a named place, with
every other byte zero. It holds too the four calls a kernel makes of the
firmware, each a small routine that sets the firmware's numbers itself: to write
a row, to set the timer, to end the run, and to read what was typed. The write,
the end and the read are calls in H0's kernel alone and stops in the others. And it holds the silent stop, at a
place of its own: the one routine every stop a kernel's code makes on its stack
ends in. The routine's last jump and the entry's call go to two
fixed places past it. The build that builds the four reads each built page whole
against the page as designed for that hart's numbers, instruction by
instruction, and refuses any other. A number in the page is held by its value,
worked out from the instructions that build it, and not by which instructions
those are. Boot reads the same, of each kernel where it lies in the machine's memory,
before it starts any hart, and stops with a line unless all four are right
(`records/briefs/63-handback.md`). That reading holds the first code page
whole, and of the rest only that no instruction that changes the machine
begins where an instruction begins: a kernel changed past its first code page
in its ordinary instructions passes it (`records/briefs/66-handback.md`). So
boot also holds each of the ten laid images, the four kernels and the six
programs, whole, to a number its build worked out from the built file, before
it copies anything to a reference: one changed byte of an image always changes
the number, and boot stops with a line that names the image
(`records/briefs/69-handback.md`). It is no defence against a change chosen to
keep the number. A
kernel's 128 code pages are two runs: 112 of
instructions, mapped to read and to run, and 16 of read-only data, mapped to
read alone. Past the first code page the build and boot make two looks of the
first run in one pass. At every instruction, read one after another: nothing
that changes what the machine does under the kernel, no write of a register of
control, no return from a trap, no call of the firmware. That look is of the
code as built. At every second byte, where no instruction begins: no write of
the trap address, the table's word or the status, no return to user mode and no
call of the firmware. That look is not whole: a build can hold other words
there that read as writes, by chance, and a kernel doing wrong can jump into
the first code page's own instructions. What holds a kernel doing wrong stays
argued and not enforced until the firmware is ours. Between the stops and the place it goes on at, where no hart runs, every
image holds two words more: the number its routine compares, written from the same
constant, and after it that number's complement, so that no run of one byte is a
right pair. Boot reads each once, holds the second to the first and the first to
the hart whose pages the image lies in, so an image laid in another hart's pages
stops boot with a line, where it would have stopped its hart at act 3 with none.
And the build that builds the four reads each built routine, instruction by
instruction, and refuses to link a kernel whose routine is not the nine acts
below with its own hart's numbers. Boot takes where a kernel's code
lies from `parts` and adds the first distance. So every hart begins the same way, whether boot asked the firmware for it
or it is the booting hart going on from boot: with translation off, at the place in
the machine's memory where its own kernel's routine lies, with its number in the
register the firmware hands it in. Boot gives the firmware no word that the routine
reads.

The routine uses no stack, loads nothing and calls nothing. From its start, in order,
it:

1. writes the address traps come to: the place it goes on at, at the address the
   kernel is linked to run from;
2. writes the machine's status whole, with interrupts closed, and closes every
   interrupt in the register of open interrupts;
3. compares the number it was handed with the one in its instructions, and stops if
   they differ;
4. asks the machine for order, and forgets what the hart remembers of translations;
5. writes its own page table's word to the machine.

**The next fetch faults.** A kernel's table maps to run the first 112 of the 128 pages
of addresses from where every kernel is linked, maps the other 16 to read alone, and
maps nothing else to run. Those addresses, as places in the machine's memory, are
boot's code. The routine lies in its own kernel's pages, so its next instruction is at
an address its table does not map to run. Two things hold that, both of the second
half of step 4: the layout's test, that no hart's kernel's code page is one of those
128, and the tests of each hart's kernel's table, that it maps to run its own
instructions at those addresses and nothing else. The fault comes to the
trap address written at 1, which is now in its own code under its own table. What
lies after 5 in the image is the stop, so a hart whose write did not take stops
there. **The place the routine goes on at is reached by that trap and by no other.**

There, still on no stack, it:

6. compares the handed number again, and what the machine says of the trap with its
   own in its instructions: its cause; the address the machine says the hart was at,
   which is where the stop after 5 lies in memory; and that it came from the
   supervisor. It stops if any differs. A trap that came any other way stops here. So
   does a hart whose changed word made another kernel's table the machine's: it
   arrives in that kernel's code, which finds a number and an address that are not
   its own;
7. reads the table's word back from the machine and stops if it is not its own;
8. forgets translations again, writes the cause over, and writes every register the
   kernel's entry writes, by the one list there is, the ordinary trap address and
   the timer's interrupt opened among them;
9. sets its stack and goes on in the kernel's ordinary code. That looks through its
   own table at the programs it enters, stops alone unless each is in
   its pages, sets its timer to the start of the next whole
   period, and waits for the edge. It prints nothing: its first wait takes what
   the look gave, so the order is held by the types.

What can go wrong in it, and what follows:

- **A stop on no stack prints nothing.** It closes every interrupt again and waits
  for ever: a hart that never begins.
- **A trap before 1 has ended** comes where the firmware or boot left the trap
  address. On a started hart this firmware was seen to leave the routine's own
  start, so it begins again for as long as the fault stays. On the booting hart it
  is the stop of boot's first code page, which boot's last act makes its trap
  address: no line, and the machine is not shut down.
- **A trap between 1 and 5** comes, with translation off, to the trap address as an
  address of the machine's memory. That is inside boot's image, since boot lies where
  every kernel is linked. At that distance boot's first code page holds a way to its stop, which boot's
  link checks against the build's number. That page's stop is the one piece of
  boot a hart can run after boot is over.
- **A trap between the arrival and 8** comes to the same place, and 6 stops it,
  unless it is a fault of 6's own first instructions, which comes to itself for ever.
- **A table that does not map that place to run** gives a fault that comes to itself
  for ever, with no line: a hart that never begins.
- **A table that maps the address after 5 to run** runs what it maps there. A right
  table does not, by the two tests above. A wrong one is a kernel's table changed.
- **A jump of a kernel's own code to that place** is that kernel doing wrong. So that
  what an old trap left cannot then pass 6, 6 requires that the trap came from the
  supervisor, and 8 writes the cause over.

Every number it uses is worked out by the compiler from which hart the kernel is,
through `parts` and the data of which hart carries which, with nothing written by
the build: the trap address, the status, the hart's
number, the table's word, the cause, where the stop after 5 lies in memory, the
bit that says a trap came from the supervisor, the ordinary trap address and the
stack's top. The entry's list is the one the entry itself takes. It writes no
register from where it runs: only its branches and jumps, the one to the ordinary
code among them, are worked out from there. So a hart that comes to act 9 with
translation off, as one started there would, sets the stack's address as linked
and runs on whatever lies there in the machine's memory, which is boot's stack.
Only boot's asks stand before that, and they are typed. Believed of the machine. First run at step 5, as
built code. What the firmware keeps of a hart that leaves boot by a jump and not by a
call is believed to be nothing, and is not known.

**A row is handed to the firmware by its place in the machine's memory**, as boot's
lines are. The firmware reads memory by the machine's addresses, and the bytes of a
row H0's kernel sends lie on its stack, which its table maps elsewhere. The kernel works the place out from where its
stack lies, which is in its instructions.

**All twenty named things are real**, since step 8. The six stand-ins are gone.

## Boot

On the one hart the firmware starts, with translation off, on boot's stack, in this
order, each taking what only the one before gives. As its first act on its stack
boot lays the page below the stack with a pattern. Then, before the rest, it looks at
where the firmware says the machine's description lies, and stops with a line if
that is inside a block that holds pages: see the blocks, below.

1. fill every stored thing;
2. build the ten page tables: four kernels' and six user domains';
3. hold each of the ten laid images whole to the number its build worked out, copy
   every real thing to its three references, and look at the four kernels and the six
   programs: boot stops with a line unless each image is as built and in its pages,
   and each kernel's word says its own hart's number, with its complement after it;
4. ask the machine for order, so that everything above is made before any hart is
   asked for;
5. print its lines, the last ended by the code that clears the screen;
6. ask the firmware to start each of the other three harts, at its own kernel's
   routine. A refusal stops the machine with a line;
7. hold every byte of the page below its stack to the pattern, and stop with a
   line unless each is: boot runs with translation off, so nothing else stops a
   stack that runs past its pages. The unoptimised boot once ran 18,648 bytes
   past (`records/briefs/85-handback.md`), and boot's stack has since been 48
   pages, its own number (`95-handback.md`);
8. go to its own kernel's routine, as they do.

A hart that begins sets the timer to the start of the next whole period and waits. It
writes nothing stored. **No hart waits for another, and nothing stored says that boot
is over.** That rests on three things. Every stored thing is filled before the
firmware is asked for any hart. The firmware starts no second hart in the kernel by
itself, which was seen. And what boot stored is seen by a hart the firmware then
starts: boot asks for order before it asks the firmware, and each kernel asks for
order before it writes its table's word, so before its machine first walks the
tables boot built and before its own first load. That third is read from the
machine's rules, and is tried on a board or by nothing.

A period in which a hart had not yet begun is a period in which that hart's answers
and its vote are missing, and nothing is recorded. The first period all four run is
the first that can record. A hart that never begins leaves no work for ever, and
nothing says why.

**What boot did after translation was on.** Boot used to turn translation on, read the
table's register back, count the programs through the kernel's table, and say so in
its lines. Boot now never turns translation on, as built. The read-back is each kernel's, at 7
above. The count is each kernel's, of the programs it enters, at 9. The type that
kept the ordinary trap address until translation is seen to be on has
nothing in its place but the order of the routine's instructions. Boot's lines say
what it built. Since stage 5's step 3 no kernel prints a line.

## What each kernel can touch

The kernel's row of `spaces.md` is cut into four, one for each hart, by the one
writer `protocol.md` names for each thing. What a kernel reads is the same for all
four, but that H0's also reads the third input copy, to know whether its drain
was made, and the bytes the firmware writes on its stack at the drain. What it writes is its own hart's.

| Hart's kernel | Reads | Writes |
| --- | --- | --- |
| each of the four | its own copies of every answer and of every vote; the four round numbers; every instance of every part; every reference; the code and page table of the observer it carries and of the steps it does; H0's alone, the third input copy | its own round number; its own votes; the side's instance of each part it does; the bytes and the period of each of its stages; in repair, the code and page table of the observer it carries and of the steps it does; H0's alone, in the in slice, the three input copies |

And for each: its own kernel's code, 112 of its 128 pages to run and to read and 16 to
read alone, and its own stack, with a page below it that is not mapped. Nothing of
another hart's kernel is mapped for it:
not its code, not its stack, not its page table.

- **No page is writable to two kernels.** With `spaces.md`'s rule for user domains,
  no page is then writable to two domains at all, but a stage's bytes, which its
  hart's kernel and its step both write.
- **A user domain is entered by one hart only**: an observer by the hart that carries
  it, a step by the hart that does it. So each user domain's first table points at
  the lower tables of that one hart's kernel, from step 6.
- **A hart forgets instructions and translations for itself alone.** That is enough:
  a user domain's code and page table are written only by the hart that enters it.
- **Page tables are built with their accessed and dirty bits set**, as now. It matters
  more: a member on one hart compares a table that another hart's machine walks.
- **What holds a hart to its row is its own page table, the page tables it may
  write, and the firmware.** A kernel doing wrong could write its observer's table to
  map anything, its own page table among them, and enter it, or ask the firmware to
  stop the machine or to start a hart anywhere. The machine's stronger protection is
  the firmware's to set, not the kernel's. So the third bound of "One hart doing
  wrong" stays argued and not enforced until the firmware is ours, which `design.md`
  puts in a later stage. Whether that protection is enough is not found out in
  this stage, and `protocol.md` and `design.md` now say so.

## No reference into the pages

On four harts a page one hart reads can be written by another while it reads. So:

**The store lends no memory, to read or to write. It hands out copies and answers.**

- **Everything in the pages is loaded and stored as memory that may change under
  the reader**: a word at a time by the machine's own atomic word, and the bytes
  past a thing's last whole word a byte at a time the same way, never through a
  reference to the pages that lives past the one load or store. A racing load of one
  word then gives the old word or the new, whole. On the machine a word's load is
  written out as its one instruction, so that the unoptimised build makes no call
  for each word.
- A small thing, any named thing that is not code, a page table or a reference of
  one, is copied out to the reader's own stack and read there. A stand-in is one
  word.
- A large thing, code or a page table or a reference of one, is never copied out. It
  is compared with another where both lie, or with bytes its reader owns, or
  copied to another where both lie.
- A write is handed its bytes and its place, never a slice of the pages.
- These are a few routines in the crate that holds the one write routine, behind
  one type that is made for a stretch of a view's pages and checks every place. The
  rules still see bytes. For a large thing they ask whether two are equal, and are
  answered.
- **A piece copies out only what its rule looks at.** At stage 3 a doing's check took
  hold of every instance of a part, the other side's among them, and a look took
  every instance. On four harts the other side, and the other members, are writing
  theirs in that same phase. With this, `protocol.md`'s sentence holds of the code:
  within a phase no entry reads what another entry of that phase writes. Gone
  through by the second check, phase by phase, from the rules, and held by a test
  for every phase but repair, whose slices come one after another. The one that
  still does is a member doing wrong, which the simulator tries. A slot a piece
  does not read is handed to its rule as a slot that is not there, and a test
  holds that every rule answers the same either way.

**Order is asked of the machine, of the writer and of the reader.** The machine does
not promise that one hart's two stores to two addresses are seen by another in the
order made, nor that one hart's two loads are made in the order written.

- **The writer:** a small thing's stores are seen in the order made. The write
  routine asks the machine for that after every store of a small thing. For a large
  thing it asks once, when the thing is whole: nothing that reads a large thing rests
  on the order of its words.
- **The reader:** the second copy of a thing is begun after the first has ended. The
  routine that copies out asks the machine for that between the two copies. The same
  request keeps a compiler from making one load of the two.

That these requests are enough is read from the machine's rules and the language's.
On the emulator, on the kind of host it runs on here, neither order can fail, so
nothing here tries them. On another kind of host one may, and that is not known. They
are tried on a board, or by nothing.

**A copy out of more than one word is made twice, and the two must agree.** If they
differ, the thing is read as not there. For an answer or a vote that is one that is
absent. For a slot it is a slot that does not hold its round. For a stage's bytes at
the copy it is a result that is missing, and at the step nothing is written. One
word is read once. A large thing is not
copied out, so this does not touch it.

Why twice. While one write of a thing is under way, a reader's one copy can hold an
old word and then a new one, in an order no cut write leaves. Take two copies, the
second begun after the first has ended. For each word, either the writer's store of
it falls on one side of both loads, or it falls between them, and then the two
copies differ in that word unless old and new are the same. So two copies that agree
hold, word for word, what memory held at the instant the first ended: a write whole,
or cut, and `spaces.md` already says what a cut write leaves.

That holds with one write under way. With two writes of one thing under way during
the two copies, it still holds for a thing in which two words change, which an
answer and a vote are: each is two words and two bytes, and the two bytes are the top
of the period, which no run changes. For a thing in which three words or more change
it can fail, where a word goes back to a value it had before: two copies can agree
on what memory never held. A slot read with its label is such a thing. Two writes of
one thing can come close together: a look or a vote begun again writes its answer
twice in one slice. And a host can hold a reader's thread for any length of time. A
reader held past its edge is ended when its trap is taken, which may be some
instructions on, a store among them. One writer bounds what that store can spoil.

**Reading twice is what keeps a false round from being recorded when pieces are
late.** A piece that is still writing after its edge, beside the next phase on
another hart, is the machine's ordinary way and not a fault: this design must hold
with that and one fault together. The second check gave the run that shows it, and
the third went through it against the rules as coded. One hart's pieces run a phase
late in two periods. In the first, its vote lands late, the others do not count four,
and every answer and vote is left standing as clear and yes for the round. In the
second, one byte of a side's result changes after three observers have read it, and
the late one finds it. With one copy, the three other harts can each read that
finder's answer as last period's first word under this period's number, clear, and
then its hart's vote the same way, yes. They count four and record a round with two
instances of five wrong. With two copies in order, each of those reads is of a thing
not there, and nothing is recorded. The writer's order is needed as well: without it
a finding's second word can be seen before its first, and two copies agree on clear.

**Comparing two large things is done once.** A comparison that races a copy back can
answer that they differ when the copy would have made them equal: at a look that is
a finding and no work that period, and in repair a copy not made that period. It
answers equal only if every word it read was the old one or the new one, and the new
ones are what is being copied in. Inside one fault the thing copied in equals the
reference it is compared with, so equal is then true once the copy has ended.

This was built first on one hart. There two copies never differ and no load races a
store, so its tests on the host tried it: a store that changes between the two
copies, and a writer that stores between a reader's loads. On four harts a fresh
reader also placed stores between a reader's two copies by hand
(`records/briefs/70-handback.md`).

## Before any user piece is entered

Until step 3 of this page the kernel compared a domain's first table with values
fixed when the kernel is built, before every entry, and required more only before a
member's step 4: that its code and page table equal two or more of the references.

**On four harts the kernel requires both of every user piece, before every entry.**
First, the domain's code and its whole page table each equal two or more of its
references: the rule repair already has, asked where the things lie. Then, last, just
before the leaving, its first table against the values fixed at the build, as now.

A change to a user domain's code or to any level of its page table that is there when
the comparison passes over it is found, and the domain is not entered: its answers or
its result are missing, nothing is recorded, and repair copies the thing back that
period, or the next where the change lands after its hart's repair has passed it.

**The order loses nothing.** The comparison with the references reads through the
kernel's own table, so it does not rest on the first table that is compared last.
The first table is part of the whole page table, so the long comparison refuses a
changed first table itself. The short one refuses only a first table that two
references hold as well and the build does not give.

**Where the build's values come from.** Each kernel's own build, in two parts. The
entries for the table's region and for the domain's own region are words in that
kernel's code: stored, then, in code nothing writes, which the members compare from
step 8. The entry for the kernel's region is made from where that kernel's own lower
tables lie. A kernel holds these for the domains it enters only, and by a type can
make an expected table for no other. Boot's tables and these words are both worked
out from `parts`: they are a second source in where they are kept, not in what they
are made from. The references are boot's copies of what boot built, in pages the
members write, one of three each.

**What neither gives.** A change that lands during the comparison in a page already
passed, between the two comparisons, or while the domain runs its piece, is met by
nothing until the piece ends. Inside one fault only the fault itself can make one. A
user domain's code and table lie in the block of the hart that enters it, and one
changed byte of another domain's entry names no page of that block: "A stray write,
on four harts". This hart's own kernel could, through a changed entry of its own
table, and that is the hart doing wrong. `spaces.md` goes through the change for one
hart.

That stretch, inside the piece and after the comparison, is the one place an owner can
do wrong inside one fault. The simulator asks the same comparison before every user
piece, and its faults of an owner doing wrong land there (`protocol.md`, "What the
simulator tries").

## One period, on four harts

The period is cut into phases by edges from the one clock, as `protocol.md` has it.
Each hart sets its own timer and takes every edge. In a phase each hart runs its own
entry, or the kernel's scope's and then the program's, or one in each half of
the program's first look, the four at once, and a hart with no entry in a phase waits for the next edge.

| Slice | Phase | Who |
| --- | --- | --- |
| 0 | in, since stage 5: an entry of the first look's phase, in a slice of its own | H0, which writes the three input copies (`edge.md`) |
| 1 | first look | every hart's observer |
| 2 | the program's first look, since stage 6 | H0: the program's coordinator. H1, H2 and H3: the OS member's entry for the program in the first half, the program's member in the second (`programs.md`) |
| 3 | work | every hart that has a doing; one slice for each row of the step table, with both sides' doings of that row in it at once |
| 4 | the program's work, since stage 6 | H2: the check and the fill, the step, the copy |
| 5 | out, since stage 5: an entry of the work's phase, in a slice of its own | H0, which sends (`edge.md`) |
| 6 | second look | every hart's observer |
| 7 | the program's second look, since stage 6 | the program's four observers |
| 8 | vote | every hart, for the kernel's scope and then for the program |
| 9 | record | every hart, the same |
| 10 to 13 | repair | H0, H1, H2, H3, one after another, each for the kernel's scope and then for the program |

With one part and one program there are fourteen slices, where one hart had 23. Through stage 4 the
last slice was the line's, H0's, after the repairs, and there was no in and no
out.

**An edge does not end every hart's piece at one instant.** A trap is taken after its
edge. With a slice of 1,000,000 counts a fresh reader saw it taken 8,200 counts
after, at the middle of 1,220 edges, more than 30,000 after in 8 of them, and
once 311,166 after, a third of a slice, at the first edge after boot, the four
harts together (`records/briefs/70-handback.md`). So the
last stores of one phase on one hart can run beside the first loads of the next on
another, and a late store is seen by an early reader as not yet made and by a later
one as made. Gone through by the checks, edge by edge:

| Edge | Still being written | What follows |
| --- | --- | --- |
| first look to work | an observer's first answers | A gate that reads one as not there has no permit: that side's result is missing, and nothing is recorded. Rests on reading twice. |
| work to out, and out to second look, since stage 5; work to second look before | a side's slot, bytes then label | An observer that reads it early finds it. Nothing is recorded. |
| second look to vote | second answers | That hart votes no. Rests on reading twice. |
| vote to record | a hart's copies of its vote | Any of the others may count four and the rest not, not only the first so many. The rule for round numbers brings them together in that repair, or the next. |
| record to repair | one round number | Old or new. Where two hold the new number, one the old, and the fourth's record is late, the four end together at the old number or at the new, by which the first repair reads. Both are safe: every hart that set the new number counted four yes votes. So a round three come to hold only after the record phase is kept or taken back, and the code marks no record either way. |
| one repair slice to the next | what the hart before is putting right | Inside one fault the next hart has nothing to copy from a thing that is being written: a slot is copied only when the other four agree, and a reference when the other two do. A kernel that compares a reference before an entry while its member sets it still finds two that agree. |
| the last repair to in and the next first look, since stage 5; to the next first look before | a repair that is very late | A finding, no work that period, and the copy made again where it was cut. |
| in to the first look, since stage 5 | an input copy | No look reads one. A drain is not ended at its edge: one that runs on makes H0's look late or lost, and where it is lost nothing is recorded that period (`edge.md`). No reader has tried this row by hand. |
| since stage 6: first look to the program's first look | an observer's first answers | Nothing in the program's first look reads one: the OS member's entry reads the program's round, fixed things and references, and the program's looks read its rounds and labels. The answers' readers, the work's gate and the program's check, come one and two slices later. Rests on reading twice. |
| since stage 6: the program's first look to work | the program's first answers; an OS member's answers about the program, written in the first half and cut at the middle | The work reads none of them. The program's check, a slice later, reads the seven: one read as not there gives no permit, and the program records nothing. The kernel's scope is untouched. Rests on reading twice, and on halves of a measured length. |
| since stage 6: work to the program's work | a side's slot, bytes then label, from H0's doing; H2's own doing is ended on H2 at the edge | The check on H2 reads its own side's slot for the round its hart holds, never the slot this period's copy writes, and H0's slot is the other side's. Its permit reads the program's first answers, two slices old, and the kernel's, three. |
| since stage 6: the program's work to out | the program's copy into the next round's slot: bytes, then the rows that changed, then the label; the stage's period, written last by the fill | The send reads the program's slot for the round H0 holds (label, then the rows that changed, then the bytes), and only with H0's own program permit, made of this period's seven answers clear for that round. The copy writes the other slot, the next round's, so nothing the send reads is being written. H0 would read the slot being copied only if its round differed by one from the step's hart's. Then the seven answers are clear for a round it does not hold, so it has no permit: nothing of the lower screen is sent, and the status says `round not held`. A step's hart holding the wrong round has no permit, so no step and no copy. The program's second look, two slices on, finds a label not yet written, and the program records nothing. Rests on the copy fitting the second half (a measured length) and on the out slice's length, measured too. Gone through by the builder of the lower screen (`records/briefs/141-handback.md`); a fresh reader held the step's hart in the middle of its copy, on the machine, and saw it so (`143-handback.md`). |
| since stage 6: second look to the program's second look | an observer's second answers | The program's second looks read the program's rounds and labels, not these. The votes, which read them, come a slice later. Rests on reading twice. |
| since stage 6: the program's second look to vote | the program's second answers | The kernel's vote, first in the slice, reads only the kernel's eight. The program's vote, after it, reads the eleven: one not there makes that hart vote no for the program. Rests on reading twice. |

Since stage 6 the program's three slices lie between the first, second and third
rows' phases, and each of those edges is two now: the six rows that end the
table, argued from the code (`records/briefs/135-handback.md`). A fresh reader
tried each once through the emulator, the writer's hart held through its
slice and into the next: nothing false, the scope whose writer was held
recorded nothing that period, and both went on the period after
(`records/briefs/140-handback.md`). No store was made to land after its edge.

A piece late by more than one phase meets the same readers: a first answer still
being written at the vote is the third row again, since the vote reads all eight.

Nothing false is recorded in any of them, inside one fault. That is argued. A fresh
reader also tried each row there then was by hand through the emulator, the writer held a tenth of a
slice to two and a half slices past its edge, or the reader stopped between its two
copies while the store went through: 47 runs, and nothing false in any
(`records/briefs/70-handback.md`).

**The length of each kind of slice is set from measurement**, at step 11, and a
period is their sum. The in slice and the out slice, stage 5's, are measured
since `records/briefs/125`, by the same rule. Until then ten slices made a second, each 1,000,000 counts.

## A stray write, on four harts

`spaces.md` goes through one changed entry of a user domain's page table, the
owner's code being right, and what the page hit by a stray write is. Three of its
answers are one hart's: a stack that takes another's bytes, a stage's bytes, and a
stack entry that names another page and "works rightly". Each of those pages may now
be in use on another hart.

The comparison before every entry finds a change that is stored before the domain is
entered. What is left is an entry that changes while its domain is running a piece,
or during the comparison in a page already passed. Without more, that entry can come
to name a stack another hart is running on, a kernel's among them, and then two harts
do wrong together, or a kernel does, seen by nothing.
Two observers doing wrong together can answer clear together and spoil two instances
of five. Two steps doing wrong together are the two sides: they can leave one wrong
value in both stages, and if it decodes and the rule allows it, it is recorded. The
protocol bounds none of that.

**What one changed byte can do to an entry.** An entry of the last level is eight
bytes. Its first holds the leave. Its second holds two bits the machine leaves to
the kernel, and bits 0 to 5 of the page's number,
its third bits 6 to 13, its fourth bits 14 to 21, and so on up. So one changed byte
changes one of those groups of bits and no other. Two pages are **one byte apart** if
their numbers differ in one group only, and **two apart** if they differ in two or
more. One changed bit is inside one byte. The last byte holds no bit of the number.
Believed, and not looked up: where a machine has pages of sixteen on, its top bit
makes the entry name a page of its aligned sixteen or fault, which is inside the
first group.

A **block** is the pages that agree above bit 13: 16,384 pages, 64 MiB. Inside a
block, two pages are one byte apart when they share their low six bits or all but
those. A run of 64 pages or more, one after another, holds every value of the low six
bits. So a page that must be two apart from every page of such a run cannot lie in
its block at all. The third check showed the third draft's layout could not be made
for that reason: a kernel's code is 128 pages, and so is each reference of it.

**So the pages are laid in blocks.**

- Every page keeps one number in the order, as now, and no two pages share one.
- Each run of pages has a block. The order begins 512 pages into a block, where the
  kernel's start is in block 0, and at that same place in every block. A page lies
  at its number in the order past that, in its run's block. The build holds the
  order to the 15,872 pages a block then has left.
- Two pages in different blocks then differ in the group of bits 14 to 21 and,
  their places in a block differing, in a lower group as well: they are two apart.
- The first 512 places of block 0 are the firmware's. No page of the order has
  one of those places in any block, so the firmware's memory is two apart from
  every page of blocks 1 to 11.
- **Block 0** holds boot's pages, with the firmware's places, and each hart's
  kernel's page table: what nothing writes once boot is over.
- **Block 1** holds every stored thing and every reference.
- **Blocks 2 to 7** hold one user domain's stack each, in the order of the user
  domains, and nothing else.
- **Blocks 8 to 11** are one hart's each: its kernel's code, the code and page
  table of each user domain that hart enters, which its kernel may write in
  repair, the page below its kernel's stack and that stack. Since step 8
  (`records/briefs/73-handback.md`, `80-handback.md`, `83-handback.md`); until
  then block 0 held all code, every page table and the kernels' stacks.

That is twelve blocks, and the machine was given thirteen, 832 MiB. Since stage 6 a
program has seven blocks more, after these (`programs.md`, "Where a program's pages
lie"; `records/briefs/133-handback.md`): its stored things in block 12, its value alone
in block 13, and one stack of its five pieces in each of blocks 14 to 18, with each
piece's code and page table in the block of the hart that enters it. So nineteen
blocks hold pages and **the machine is given twenty**, 1,280 MiB, the description
looked for past every place of the twentieth. Where this page says ten images, ten
page tables or six user programs, there are fifteen, fifteen and eleven since then. The
firmware puts the machine's description at the top of memory: it was seen in the
last 2 MiB, whatever the memory. At the top of a thirteenth block, past every place a
page has, it is two apart from every page of the twelve. Boot looks: it is handed
the address, and stops with a line if it is inside a block that holds pages, or
at a place of its block that is not past every place a page has. Its next step
takes what only that look gives, so boot cannot leave it out. Given 518 and 520
MiB by hand, boot stopped with the second line: `records/briefs/46-handback.md`.
It looks at where the description begins, not at how long it is.

A page's place in memory and its address in the table's region stay one number, so
the table's region is no longer one span: block 1 lies 32 last-level tables above
block 0. A domain's table gets the last-level tables its mapped pages need and no
other, where at stage 3 it got one span from its first mapped page to its last. No
stack is in the table's region.

**What an entry a user domain writes by can then come to name**, by one changed byte:

| The entry | It comes to name | What follows |
| --- | --- | --- |
| for its answers, its stage or its references | another page of block 1 that holds a thing | One stored thing is spoiled and its own write is missing, as `spaces.md` has it. Where a step's stage comes to name the other side's, its own stays the pattern. Nothing is recorded. Inside one fault. |
| for a member's copy of a part | another page of block 1 that holds a thing | As `spaces.md` has it. Another instance of the same part takes the same bytes at the same places: the member answers clear, and the round is recorded with its true copy stale, one instance of five. Anything else: the member reads its slot back there, finds a wrong label, and nothing is recorded. Inside one fault. |
| any of those | a page of block 1 or of another block that holds nothing | Its own write is missing, and nothing is recorded. A member whose copy goes there reads its slot for the round there and finds no label. |
| for its stack | another page of its own stack, or the page below it | It does wrong alone. One domain doing wrong. |
| the same | a page of its block or of another that holds nothing | It does wrong alone: what it had on that page is gone. Nothing else uses the page. |

Never a stack that another runs on, a user domain's or a kernel's. Never any code or
any page table. The layout's test held ten kinds of pair two apart,
7,492,377 pairs, and held thirteen when stage 6 laid a program's pages, 13,915,550 pairs, with a program's
stacks, its two blocks and its value: the nine below and every page of block 1 a hart's kernel may
write from every place of the firmware's:

- every page of a kernel's stack, and of boot's, from
  every page a user domain may write;
- every page of a user domain's stack from every page any other domain may write, a
  kernel too, and from boot's stack;
- every page a user domain may write from every page of code and of a page table;
- every page a user domain may write from every page of the firmware's;
- every page of one hart's block from every page of another hart's block;
- every page of a hart's block from every page any domain may write that does
  not lie in that block;
- every page of block 0, a kernel's page table among them, from every page any
  domain may write;
- every page of a hart's block from every page of block 0;
- every page of a hart's block from every place of the firmware's.

And it holds things that are no pair: every page a hart's kernel may write lies
in block 1 or in that hart's own block; every page of a hart's block that
anything may write is written by that hart's kernel alone; and no domain may
write any page of block 0.

Since the lower screen (`records/briefs/141-handback.md`) it holds two kinds
more, fifteen kinds and 13,941,574 pairs: the page of a program's value from
every page of the program's block of stored things, and a domain's stack from
every other page that same domain may write. Of the second kind it leaves out
a kernel's stack and the pages of its own hart's block that the kernel writes,
12,320 pairs, counted and not held: no layout of one block holds them two
apart. They are of the kind the next paragraph names, pages of its own block,
of a user domain that hart enters. A fresh reader recounted every kind, found
2,822 of the 12,320 one changed byte of an entry apart, and found that a write
one or two pages astray from a kernel's stack, by its address, lands on no
page it may write (`records/briefs/143-handback.md`).

So a kernel's own entries are in it since step 8: one changed byte of a kernel's
own last-level table cannot make an entry of its code or its stack name a page
of another hart's block, nor an entry it writes by name one. It names another
page of its own block, a page that holds nothing, or one stored thing or
reference of block 1. It cannot name a page of any kernel's page table, its own
among them: a kernel that ran on a stack laid over its own table would rewrite
what it may reach. Inside its own block it can name a page of its own code, or
of a user domain it enters. A kernel's code is 128 pages and a block has 64
columns, so no layout of one block holds a stack apart from it: that is that
hart doing wrong alone, its code is compared by the members, and a user
domain's code and table are compared before every entry. Its table, which the
members compare, is found at the next first look. Where its stray write has parted
the round numbers, the table is never named: a look ends at the first thing it
finds, and the round numbers come first. No work is done either way. By hand, 261
such bytes in
the kernels' tables: in none was anything of another hart's named, in none a
page of a kernel's table, and in none did a second hart do wrong. The four stacks of step 2 went at step 5: a started hart runs on
its own kernel's stack, which is a page of the order.

An entry it only reads by, or runs by, may come to name any page. A read is one
observer or one step misreading, and reading twice covers a page that changes under
it. Code that names another page is the owner doing wrong inside its table.

**A changed first byte** changes the leave and not the number. `spaces.md` has those
rows. One is new on four harts: a member on another hart can see an accessed or dirty
bit cleared before the walking hart sets it again, which is a finding and no work
that period.

**What is left, outside what this page claims**, each for an entry changed while its
domain runs:

- **An entry changed in more than one byte.** A whole wrong word can name any page of
  the machine, and no layout closes that. `protocol.md` says one stored thing
  changed, and `spaces.md` one entry. For an entry that changes while its domain
  runs, this page claims one byte.
- **An entry above the last level.** It can come to name a page that is no table, and
  then nothing bounds what the domain reaches.
- **A page that is not memory.** One changed byte of a group above bit 13 can name
  a page below memory, where this machine's devices are, or past it. As
  `spaces.md` has it.
- **A board's memory** is laid by the same rule with its own numbers, and is not gone
  through here.

## A hart that stops

A fault of the machine in a hart's kernel, or a panic, stops that hart alone: it
closes its interrupts, sets its timer to an edge that never comes, leaves its
reason in four registers, and waits for ever, by one routine in its first code
page, the silent stop. It sends nothing. At stage 3 a stop shut the machine down. The other three go on, find its
answers and its vote missing, and nothing is recorded after the period it stops in, as
`protocol.md` says of a hart that stops.

A stop on no stack, which a fault in the entry or in a stop's own code ends in, is
less: it closes its interrupts and waits, sets no timer and prints no line, and
where the hart ended is read from its registers. Two faults come round for ever
instead, with no line, the hart doing nothing else: one in the first instructions
of a trap entry, before the trap address is written, and one in the instructions
of a stop on no stack.

The four registers are a number and three words (`edge.md`, "The device, and its
hart"). The number says which reason and which kind of it. The words are a trap's
cause, place and value, or the three words a stop the kernel's code decides
carries, or a panic's place in the code. One table in `kernel` gives them for every
reason, a second function reads them back, and the tool beside the machine knows a
stopped hart by where it waits and reads its reason from them
(`records/briefs/101-handback.md` has the table, and what of each reason is lost).

The run ends where H0's send asks the end (`edge.md`, "The end"): after its rows and
the leaving, H0 asks the firmware to shut the machine down. A shutdown the firmware
refuses stops H0 the same silent way. No count of periods stops a hart. A run in
which H0 has stopped, or has no permit again, does not end by itself.

## What this page changes

Each of these is written into its page since step 8
(`records/briefs/77-handback.md`). The list is kept as the record of what
changed.

In `protocol.md`:

1. "On one hart, until stage 4, every entry has a slice of its own" goes, with the
   sentence on one late trap losing entries of more than one hart.
2. A small thing of more than one word that is read is copied out twice, in order,
   and two copies that differ are a thing that is not there.
3. Before any user piece is entered, and not only step 4, its code and page table
   must equal two or more of the references.
4. A period in which a hart had not begun is that hart's answers and vote missing.
5. A piece can still be writing after its edge, beside the next phase on another
   hart. That is the machine's way and no fault, and the table above says what
   follows.
6. The third bound of "One hart doing wrong" names the page tables a kernel may
   write, and the firmware, beside its own table. Whether the machine's protection
   is enough is not found out in this stage.
7. A kernel's code or table changed can make two harts one kernel. Of an entry of a
   user domain's table changed while it runs, one byte of the last level is inside
   one fault's claim, and more is not.
8. When a round is recorded: three or more harts hold it at the end of the record
   phase. A late record can make three hold one only after that, and repair then
   keeps it or takes it back.

In `spaces.md`:

1. The kernel's domain is four domains, and its row four rows. There are four sets of
   kernel's lower tables, and no kernel lies at the machine's addresses. Boot is a
   program of its own, in no domain.
2. All twenty named things are real.
3. "Pages": the pages are laid in blocks, and the machine is given 832 MiB. A page
   table's lower tables are those its pages need, not one span.
4. "What a changed page table does now": the rows for a stack, a stage and a copy
   that go to another page, and "A stack" and "A stage's bytes" under what a stray
   write hits, as above. Comparing is before every entry and not once a period, so a
   stored change no longer acts before it is found.
5. "Entering user mode": both comparisons, and their order.
6. The instructions between the last comparison and the leaving are now run beside
   three other harts. No other hart's kernel can write this domain's tables, since
   no page is writable to two kernels.
7. Every write goes through one routine that takes no slice of the pages, and asks
   for its stores' order.
8. A fault of the machine in a kernel stops that hart, not the machine.
9. The item under "Not settled" on the tables under a first table is closed by the
   comparison with the references.

In `design.md`: the crate that holds the one write routine holds the routines that
copy out, compare and copy as well. `rules` is answered whether two large things are
equal, where it was handed their bytes. `clock`, `period` and `user` take the phases.
Boot and the four kernels are two more packages. What stage 4 was to find out of the
machine's protection is put off with the firmware.

## How it is built, in order

Each ends with the commands of `standards.md`, and each that runs on the machine with
a run by hand that shows the thing it adds and a fault it now stops. A fresh reader
checks each before the next is built on it.

1. **No reference into the pages**, on one hart. Built: `records/briefs/33-handback.md`.
   Words and bytes loaded and stored as memory that may change; copies out made
   twice, in order; large things compared and copied where they lie; a write that
   takes no slice and asks for its order; each piece copying out only what its rule
   looks at. No crate built for the machine then made a slice of the pages. Since
   boot became a package of its own, at step 6, boot lends each laid image's code
   pages whole, to read them, before it asks for any other hart. The simulator's
   results and the kernel's lines were as they had been. Comparing a word at
   a time made a member's first look about three times shorter, 38,000 to 47,000
   counts in the middle where it was about 130,000, and the kernel's repair piece
   about four times. The small pieces cost a little more. An observer's stack went
   17,976 bytes deep where it went 16,040, and the optimised kernel's 24,776 where
   it went 17,048. A fresh reader checked it, `records/briefs/39-handback.md`, and
   found the code right on every point: no memory lent, and nothing that must
   change for a second hart to load and store these pages. It found tests that do
   not hold what the code does, 8 breaks of 50 caught by nothing, and comments
   that say less than is true. Those are put right: `records/briefs/43-handback.md`.
   Tests above `write` hold a small write's order and a thing not there, over a
   double of the machine that records order and lands stores between two copies.
   The request for order is written out as its instruction. Comparisons refuse a
   small place, and a place with itself.
2. **Harts at all.** Built. The emulator runs four. The hart the firmware starts
   boots, asks for the other three, and each prints one whole line, on a stack of its
   own, sets its timer to never, and waits. The booting hart runs its periods as
   before. Those stacks are the kernel's own until step 5 gives each hart its own
   kernel's. A fresh
   reader checked it, `records/briefs/36-handback.md`: a started hart took the
   word it was handed as its stack before checking it, and three harts could be
   made to run on one stack by hand. That and what else it found is put right:
   `records/briefs/40-handback.md`. A started hart works its stack out from its
   number alone, on no stack, and stops on no stack for a number the data does not
   hold. The asking for harts takes a value only boot's last step gives. Every stop
   sets its timer to never and leaves one whole line, cut to fit. The shutdown at
   a run's end still did not wait for another hart's line.
3. **Every user piece compared with the references before it is entered**, on one
   hart, before the comparison there was then. Built: `records/briefs/38-handback.md`.
   The way in takes a value that only both comparisons, in that order, make, and
   each is made anew before every entry. A domain that is refused is not entered,
   and its hart waits out the slice. The new comparison took about 2,500 counts in
   the middle and 17,734 at most, of a slice's 434,782. By hand, a byte of a step's
   code, of an observer's code and of a member's middle table, each changed after
   the first look, kept that piece from being entered, and repair copied it back
   that period. The one kernel holds the build's values for all six domains, since
   there is one. The fresh check of `44-handback.md` found both comparisons made
   before every entry and their order held by the type. A byte of a step's code
   changed in the stretch after the last comparison, 219 instructions in the
   optimised build and 770 in the unoptimised, ran for that one piece, and repair
   copied it back that period. The value the way in takes, and what carries it,
   can no longer be copied, so that each is made anew before every entry by the
   type.
4. **The blocks, and four kernels as data.** Two changes to `parts`, built as two.
   - *The blocks.* Every run gets its block, the machine gets 576 MiB, and the test
     of the layout holds the pairs of "A stray write, on four harts". **Pages in use
     move**: the stored things and references to block 1, each user stack to its own.
     The one kernel and the six programs run as before on the moved pages. What moves
     with them: a page's place and its address in the table's region, in `parts`; the
     plan of a page table, which is no longer one span; the last page's number, taken
     then from the count of pages; the kernel's length of memory and its test, its
     check of where the pages end, and the runner's line; and boot's look at where
     the machine's description lies. The bound on a page table's pages is one number
     for every domain, and each page of it was then a page of block 0 and three of block 1.
     So it is raised until every table fits the layout that the bound itself gives,
     which a test holds, as now. Built: `records/briefs/37-handback.md`. The test of
     the layout then held 835,612 pairs, of which 16,434 failed before the blocks. The
     user stacks were six runs, one to a block. A view's pages were two stretches,
     block 0's and block 1's, and a place was reached only through its own. The
     bound was nine: a member's table needed nine, the kernel's eight, the others
     five, and there were 1,298 pages where there had been 1,270. The description was
     seen in the ninth block in every run. By hand, a changed third byte of a
     step's stack entry named a place of its block that holds nothing, and a
     changed fourth byte the same place in another block, which holds nothing
     either. A fresh reader checked it and step 3 together,
     `records/briefs/44-handback.md`: the blocks are laid as designed and no pair
     is wrong, by a count of its own and by working out every one-byte change of
     every entry a user domain writes by. Nineteen such changes were made on the
     machine through the emulator, as the piece began, and each ended as the table
     above has it. Of 53 breaks, 7 were caught
     by nothing: six are caught now, and the seventh changes no answer.
   - *Four kernels as data.* A domain for each hart's kernel: its row, its pages of
     code, its page table, its stack and the page below it. Each stack is 32 pages,
     as the one kernel's was, a guess until step 6 measured it, and is mapped at the
     address the one kernel's stack had then. The one kernel's domain stays beside
     them, an eleventh, until step 6: its 128 pages of code and its stack are what
     boot keeps. The test of the layout holds that no hart's kernel's code is among
     those 128 pages. Tests hold the four rows apart and to `protocol.md`'s writers.
     The kernel did not use the four yet. Built: `records/briefs/41-handback.md`.
     Each hart's kernel was then 170 pages of block 0, after the pages in use: 128 of
     code, 9 of page table, the page below its stack, and 32 of stack. There were
     1,978 pages. The kernels of H0 and H2 wrote 58 pages each and those of H1 and
     H3 30, and the four rows together wrote the one kernel's 176, page for page.
     Each table used 8 of the bound's 9. A member's table still needed 9: no member
     had leave on a hart's kernel's code or table until step 8. The layout's test
     held 1,482,604 pairs. No fresh reader checked that layout: step 8 changed it,
     and its checks are of the layout as it now is.
5. **Four kernels built, laid and begun.** Built, as two:
   `records/briefs/45-handback.md` and `47-handback.md`. The library is the package
   `kernel`, whose build starts no other build. Boot's program was
   `one-kernel` then, and the four are `hart-kernels`. The one kernel's link lays each
   in its pages, boot builds their four tables, and boot looks at the four at the
   machine's own addresses before translation is on, since the one kernel's table
   gives it no leave to read them. Since `50-handback.md` boot stops unless all
   four are there, each saying its own hart's number in a word 176 bytes in with its
   complement after it (`52-handback.md`), and
   unless all six programs are; and an image left out of those laid does not
   build. Each of the three started harts begins in its
   own kernel by the routine and prints its line from there. The routine's places
   are 0, 128 and 192 bytes into every image, with every instruction four bytes,
   and the ordinary trap entry 512. Since `56-handback.md` its stops are at 128,
   148, 384 and 416, the entry's stop at 768, the wait at 896, and the two ways
   out of the page at 4096 and 6144. It has four stops, one for each of acts 3, 6
   and 7 and one after the write, so where a hart ended says which. The emulator's
   own trace of one hart showed 19 instructions, the fault at the stop after the
   write, 41 more at the linked addresses, and no load or store before the stack
   is set. Each of the seven runs by hand ended where this page says, read from
   the hart's registers. All four harts had booted by the twentieth run. A begun
   kernel's stack went 2,680 bytes deep for its line and 15,600 in the unoptimised
   build, of 131,072. A kernel's image was about 44,500 bytes then, and about 47,100
   once it took edges, and 99,300 in the unoptimised build. What a begun kernel
   and the one kernel both need of the machine is written once, in the one
   kernel's files, which the four take by their path. A fresh reader checked each
   half (`48-handback.md`, `49-handback.md`): the routine as built is 80
   instructions of four bytes, the same in the four but for their numbers, and
   did what this page says in every run; 33 changes of one byte made no hart
   another hart or put it in another kernel; boot's time did not change. What follows is the whole step as designed. The kernel's
   library becomes a package of
   its own, whose build builds nothing. The four kernels become a package of their
   own that uses it, each linked by itself, as a user program is. Since
   `records/briefs/103-handback.md` each is linked into an ELF file, whose loaded
   bytes boot's build lays as a flat file. Each kernel's own link holds the routine's three places. The one
   kernel's package uses the library too. Its build builds the four, and its link
   lays each whole in its pages in the one file the machine loads, and holds the stop
   at the third distance in its own image. Boot builds the ten tables beside the one
   in use. **Each of the three started harts begins in its own kernel, by the routine
   as built**, and prints its line from its own stack under its own table, then waits
   as now. The booting hart still does every hart's work, in the one kernel, under
   the one table. So the six user domains' first tables still point at the one
   kernel's lower tables, and until step 6 a begun kernel's row is writable to the
   one kernel as well. A begun kernel writes nothing stored. Each run begins three
   kernels, so all four are seen only over runs in which different harts boot: it is
   run until each has. By hand, in the built file, one run each, and for each the
   place the hart ended is read from its registers through the emulator, with the
   machine stopped, since a hart that does not begin prints nothing:
   - the number in the instructions of 3 changed: at the routine's stop;
   - the table's word in the instructions of 5 changed to name another hart's
     kernel's table: at that kernel's stop of 6;
   - the mode of that word changed to none: at the stop after 5;
   - the address-space number of that word changed: at the stop of 7;
   - the first byte of the entry that maps the place it goes on at changed, so that
     it is not there: faulting to itself for ever;
   - an instruction that faults put between 1 and 5: at the stop in the one kernel's
     image;
   - a fault after its line: stopped with a line by its own ordinary trap entry.

   In each the rest go on and every period records.
6. **The harts.** Built, in four parts. The first
   (`records/briefs/51-handback.md`): each begun kernel sets its own timer and
   takes every edge, running nothing. Its trap entry writes its table's word and
   the one list before it touches memory, and makes the trap address a stop on no
   stack from there to the wait, so a fault in the kernel's own code ends there
   and does not come round again, but for a fault of the entry's first five
   instructions or of the stop's own. What it keeps across its wait, a count of its
   edges, is in four registers of its own, and goes when it runs pieces. An edge
   was 227 instructions and 880 bytes of stack, and 1,278 and 2,896 in the
   unoptimised build, with the firmware's setting of the timer besides. Of 115
   edges a begun hart's latest was 18,000 to 24,000 counts past its slice's start,
   of 434,782; now and then every hart was late together, by 78,000, and once by
   375,000 in the unoptimised build. The one kernel's latest edge was no later for
   it, and its usual edge about 1,500 counts later. A fresh reader checked it
   (`53-handback.md`): in 80 runs no begun hart missed an edge, and the trap entry
   and the wait as built are what this page says, in all four kernels. But nothing
   read them as built: an entry made by hand to write the next kernel's table's
   word built, linked and passed boot's look, and two harts ran as one kernel on
   one stack. That is closed (`56-handback.md`): the build now reads the whole
   first code page of each kernel, the entry and the wait among them, and every
   change that reader made is refused. The second is data alone
   (`54-handback.md`): a kernel's piece is of its own hart's kernel, and a kernel
   that writes writes from it, while the one kernel still runs them all. Tests
   hold every kernel piece of every hart to its own hart's row, with nothing wrong
   and with faults of every kind, and no row lacked what a piece needs. On the
   machine a piece was then still held only to the one kernel's row, which was the
   four together: a store made past `period`, by hand, from H3's repair into H2's
   round number landed. The third
   is the switch (`55-handback.md`): every hart, the booting one too, runs its own
   entries in its own kernel, each user domain's first table points at its own
   hart's kernel, and the one kernel boots, closes translation, goes to its own
   hart's kernel's routine and runs no entry. H0 alone sends the period's rows
   and ends the run. The first code page holds four things more at named places,
   read as built: the routine between two pieces, the way into user mode, and the
   opening and closing of interrupts; and the build refuses a kernel that writes
   the trap address, the table's word or the status, or returns to user mode,
   anywhere past it. The trap address is the ordinary entry only while a trap may
   be an edge, so act 8 now writes the stop, and a fault in a kernel's ordinary
   code before its first wait ends on no stack with no line. In ten runs the
   optimised build recorded every period, with each of the four harts booting; the
   unoptimised lost the first period it ran in three of ten, and more with the
   host busy. A hart's fullest slice was 255,000 counts of 434,782, in its first
   period, and 388,000 in the unoptimised build. A kernel's stack went 19,768
   bytes deep, and 52,941 unoptimised, of 131,072. By hand: a fault or a panic in
   one kernel stopped that hart alone with its line, and nothing was recorded
   after; a kernel's piece made to write another hart's kernel's page took a
   store fault from its own table; a changed word for the kernel's region in a
   user table, or in one reference of it, cost one period. A kernel's image was
   137,000 bytes, and 296,000 unoptimised. A fresh reader has checked it (`58-handback.md`). The
   fourth is boot as a package of its own, built in two halves. The first half
   is built (`59-handback.md`): the package is `boot`, it never turns
   translation on, and its nine steps are a chain of types, each taking what
   only the one before gives. It looks at the four kernels and the six
   programs at the machine's own addresses and stops unless each is in its
   pages. What boot and the kernels both run of the machine is a library,
   `machine`, and each program's build refuses a file taken by its path from
   another package. On the booting hart's trace boot wrote the trap address
   once and the table's word never. Every kernel's first code page was byte for
   byte what it had been. In fifteen runs the optimised build recorded every
   period; the unoptimised still often lost the first period it ran, and in
   some runs its boot outlasted period 1 altogether. The second half is
   built too (`60-handback.md`): the one kernel's domain is gone from `parts`,
   and there are ten domains and ten tables. Boot's code, the page below its
   stack and its stack are named as boot's, in no domain, and no table maps
   one. The real things named for H0's kernel are its own code and page table:
   each member reads them and compares them with its references, and reads
   nothing else of any kernel. Which things are real is decided in one place.
   A member's table then needed 8 pages of the bound's 9. Where the one kernel's
   table lay, nine pages held nothing, in no domain, mapped by no table: with
   them gone every later page moved, and each kernel's table's word with it,
   which is in its first code page. They went when the layout next moved, at
   step 8. By hand, one byte changed after period 1 recorded: of H0's
   kernel's code or of its page table, nothing was recorded after, as
   `protocol.md` has it; of one member's reference of that code, one period
   was lost and the rest recorded; of boot's code or of H1's kernel's code,
   nothing was found, since nothing compares them. In ten runs the optimised
   build recorded every period. A fresh reader has checked both halves
   (`62-handback.md`): boot's steps were held by their types to the seventh
   only. They are held to the last now (`64-handback.md`): the chain runs from
   the one value boot's entry is handed to its leaving, the start of the other
   three harts is one step, and leaving goes to the booting hart's own kernel
   with its own number. Boot's first code page is a jump and stops, laid from
   bytes the library gives. With one byte changed so that H1's table's word
   lost its mode, H1 ended at that stop, no line was printed that was not
   true, and the machine was not shut down. A program's build refuses a file
   from outside its `src/` in every spelling its builder tried; a fresh reader
   found seven more that it took, and each program's build now holds the
   compiler's own list of the files it read, and refuses a file named in
   assembly text (`69-handback.md`). And what a kernel may run is
   held (`63-handback.md`): the two runs of its code pages, the two looks past
   its first code page, the firmware's calls in that page, and boot's reading
   of each kernel as laid, which takes 0.06 to 0.1 s of boot in the optimised
   build and 1.1 to 1.2 s in the unoptimised, whose boot now outlasts period
   1. And a kernel's own machine code is held where a type can hold it
   (`65-handback.md`): no call names a hart, an expected first table is made
   only for a domain the hart enters, each word handed to the way in is a
   type of its own, interrupts closed and open are values, and the timer is
   set only to a time the clock gives. Of thirteen breaks of the kernels' own
   files that nothing caught, ten are refused now, and three are left that
   only a run shows. What
   follows is the whole step as designed. Every hart, the booting one too, begins in its own kernel and runs
   the entries that are its own, in the same 23 slices, taking every edge and waiting
   through the others' slices. What is left of the one kernel is boot, a package of
   its own, which never turns translation on. In `parts` the one kernel's domain
   goes: its code pages and its stack are boot's, in no domain, and the names of
   H0's kernel's code and page table move to H0's own, with their references. A stop
   stops one hart. This step hides the most. It is the first run of: boot as its own
   package and link, with the stop in boot's image; the booting hart leaving boot
   for a kernel, for each of the four the firmware may start; a trap from a user
   piece, and the edge in a kernel's own wait, into a kernel away from where it is
   linked; the routine between two pieces and the way into user mode there; the
   timer's interrupt opened in a begun kernel, and four timers set through the
   firmware at every edge; each kernel doing only its own hart's entries; the user
   tables as designed, each pointing at its own hart's kernel, with their references
   and each kernel's expected first table; a kernel's row in use, in repair too;
   periods in which not every hart has begun; a stop that stops one; the run's end,
   every hart stopping and H0 shutting the machine down; and two harts touching the
   pages at once, at a late edge. From here to step 8 the code and page tables of
   three kernels were compared by no member, though `protocol.md` said they were.
7. **Phases.** The period is cut into slices, ten then, eleven since
   stage 5's step 4 and the fourteen above since stage 6, and the harts of a phase
   run at once. `clock`, `period`, `user` and the kernel's beginning of a piece take
   the phases. The two sides first run at once here, so from here the layout is what
   keeps them apart. Built (`records/briefs/68-handback.md`): which entry a
   hart runs in a slice is one total function of the slice and the hart, in
   `period`, which the kernel and the user programs both take, and no piece
   changed. In every phase the four harts' entries began within a few hundred
   counts of each other and overlapped in time. In twenty runs the optimised
   build recorded every period. A hart's fullest slice was 242,526 counts of
   1,000,000 in the first period it ran, a first look, and under 100,000
   after; 440,145 and under 175,000 unoptimised. By hand: a first look, a
   doing, a second look or a vote held 0.3 or 1.2 slices past its edge cost
   that period and no more; a record or a repair held so cost nothing; one
   hart stopped in the work phase stopped all recording, as it should; one
   side's step made to store to the other side's stage, both running, took a
   store fault from its own table. Nothing false was recorded. A fresh reader
   has checked it (`70-handback.md`): in about 290 runs, with pieces held past
   their edges, stores placed between a reader's two copies, one byte changed
   while harts ran, one hart doing wrong and harts stopped in every phase,
   nothing false was recorded inside one fault, and nothing in the order of
   acts, the slices or the one function needed changing. A hart that stops
   after its vote leaves the other three a round ahead of it for good, which
   is `protocol.md`'s three or more.
8. **The four kernels' code and page tables named, referenced and compared.** The six
   stand-ins go. After 7, because a member's first look then compares more than
   twice what it did, and needs the longer slice. The references of three more
   kernels are pages of block 1, about 1,200 by the bounds of then, and the bound on
   a page table's pages is raised again as at step 4. Built in two halves. The
   first is the layout (`73-handback.md`): each hart's kernel a block of its
   own, boot's pages alone in block 0, the user domains' code and tables in a
   block by themselves, three kinds of pair more held two apart, the nine
   pages that held nothing gone, 1,969 pages, and 896 MiB. The host held 82
   MiB of it, as before, and committed all of it, 320 MiB more than before. A member's table needed 9
   pages, a kernel's 8, the coordinator's and a step's 5. The second half was
   built too (`74-handback.md`): all twenty named things are real, the six
   stand-ins are gone from the machine, and each member keeps a reference of
   all four kernels' code and page tables and compares them in its first look.
   There were 3,458 pages. The bound on a page table's pages was 16, the least
   at which every table fitted: a member's needed 15, a kernel's 11, the
   coordinator's and a step's 5. By hand, one
   byte changed in the code or the page table of each of the four kernels,
   where its hart runs it and where it does not: found at the next first
   look, not put right, nothing recorded after, 16 of 16. One byte of a
   member's reference of each: put back in that period's repair, every
   period recorded, 8 of 8. A member's first look took three to eight times
   what it had, and its hart's repair slice was then the fullest: 679,000
   counts of 1,000,000 at most, optimised; a fresh reader later saw 708,841
   beside other work (`75-handback.md`). A reader of the pages then found what
   the layout left out: the user domains' code and tables lay together in one
   block, which every
   kernel writes in repair, so one byte of a kernel's entry could name another
   hart's user domain's table. Put right (`80-handback.md`): each user
   domain's code and table lie in the block of the hart that enters it.
   Twelve blocks, 832 MiB, 3,418 pages, 3,434 since boot's stack was made 48
   pages and 3,437 with the three input copies' pages, and the bound on a table's pages 15.
   A member's first look and its hart's repair slice then took a third to a
   seventh of what they had: 242,000 counts of 1,000,000 at most for a first
   look and 111,000 for a repair, optimised. Why is not found out. And a
   fresh reader of the first two halves (`75-handback.md`) found that a
   kernel's stack lay one byte from its own page table: put right
   (`83-handback.md`), each kernel's page table lies in block 0, which nothing
   writes. Nine kinds of pair, 7,379,752. A fresh reader has since checked the
   layout as it then was (`85-handback.md`). After it a tenth kind is held, and
   that every page a hart's kernel's table maps, 10,006 in all, lies in block 0,
   block 1 or its own block (`95-handback.md`): 7,487,496 pairs. With the three
   input copies' pages they are 10,009 and 7,492,377 (`104-handback.md`).
9. **A hart that stops**, and **a hart's kernel code changed**: each by hand, held to
   its row of `protocol.md`. Done, by a fresh reader, of the whole table
   (`records/briefs/76-handback.md`): thirty rows written out from
   `protocol.md` alone, each held on the machine at every time it can happen,
   149 runs optimised and 42 unoptimised, with each hart, observer and side in
   every row that names one. Nothing false was recorded, and every row was
   met. A hart stopped by a fault and by a panic in each of the ten slices and
   in boot's time, 126 runs: its line, its timer at never, the other three
   going on, and no work after: its row says nothing is recorded after the period
   it stops in; stopped after its votes were
   written, the other three recorded that round. With H0 stopped the run does
   not end by itself, as this page says. One byte of each kernel's code and
   table that its hart does not use, in each phase, 48 runs: found by the
   three members at that first look or the next, never put right, no work
   after. A byte that makes the hart do wrong, 12 runs: its stray write hit
   one stored thing, and no round was recorded that fewer than four
   instances held. In one of those the members never named the table: the
   stray write had parted the round numbers, and a look ends at the first
   thing it finds, which is the round numbers. No work was done all the
   same. An entry begun again inside its slice was made again whole, or, for a
   doing, did nothing more, as `spaces.md` says. Six blind changes of a byte of a
   stack in use hit nothing that was looked for.
10. **The kernel against the simulator**, round by round, read from outside the
    machine through the emulator, with the machine stopped while it is read, by the
    machine's own addresses: after every recorded round every part equals the
    simulator's. Built (`records/briefs/79-handback.md`): the program
    `against`, on the host, runs the built kernel in the emulator, stops it
    after each period's line, since stage 5 in the second half of each period's
    last slice, through the emulator's own debug stub, reads
    every name at the address `parts` gives, and holds it to the simulator's.
    All names of one page, 76 then and 79 with the three input copies, are held
    byte for byte: labels, slots, rounds, stages, answers, votes and input copies. A fixed thing and a reference are their whole
    runs on the machine and eight bytes in the simulator, so each reference
    is held to its thing on the machine, and the change of each since the
    first reading to the simulator's. With nothing wrong every name was held
    after every period, in the optimised build's six periods, five runs.
    With a hundred faults of a stored thing changed, drawn from the
    simulator's own list and put in at the same place, 94 were held to the
    last period. The six that differed were one thing: the kernel does not
    enter a domain whose code or page table differs from its references,
    which is this page's "Before any user piece is entered", and the
    simulator then ran it. The machine recorded a period later than the
    simulator, or the same with other answers; nothing false either way. So
    for those faults the simulator's run was not a model of the machine. The
    check is in the simulator since (`82-handback.md`): `period`'s `begins`
    is asked before every user piece by the simulator's run, and the
    kernel's order is held to it by a test. The same hundred faults and a
    second hundred were then held, 200 of 200, and the fault run judged no
    fault false. But the simulator's faults of an owner doing wrong landed
    between entries, so the check kept every such owner out and none did
    wrong any more. So those three kinds now land inside one entry of the
    owner, just after the check has let its piece in (`84-handback.md`): it
    does wrong in that entry, and at every entry after the check decides.
    That is the one way an owner can do wrong on the machine inside one
    fault. A step's kind is run whole, 97,920 faults; a coordinator's is
    50,135,040 and a member's 1,053,092,880, each drawn. In two whole runs
    no fault was judged false, and every one came back in a period. About
    half of the observers that did wrong were then not entered at their next
    look; a step never was, since its hart's repair puts its code back
    first. A fresh reader has since checked the program, the check and these
    kinds (`85-handback.md`).
11. **The length of a period, from measurement**, with the counts by the machine's
    own clock and by instructions run, each said for what it is. Built
    (`records/briefs/87-handback.md`). Each kind of slice has a length of its
    own, as data in `clock`. Since `records/briefs/103-handback.md` the lengths
    are presets in one table, each with both builds' lengths: the build's
    argument `SOS_PERIOD` chooses a preset, or a number that scales the preset
    `cautious`, which is what is said here, and the build chooses which of the
    two it runs by. Every program carries its lengths as symbols, and boot's
    build refuses one whose lengths are not its own. A cautious
    length is the longest entry of its kind seen, in a hart's first period
    too, plus the latest trap seen, doubled, which is a guess, and rounded up
    to 10,000 counts. A period was then 2,870,000 counts optimised and 5,650,000
    unoptimised, was 2,970,000 and 5,850,000 when stage 5's out slice took
    the place of the line's, was 3,140,000 and 6,200,000 when the in slice was
    put first, was 3,240,000 and 6,220,000 when in and out were measured
    (`records/briefs/125-handback.md`), and was 4,220,000 and 8,140,000 with a
    program's three slices, each as long as the kernel's kind of slice in its
    phase, guessed then, was 4,610,000
    and 8,660,000 with the out slice's guess for the lower screen
    (`records/briefs/141-handback.md`), and is 4,500,000 and 13,130,000 since
    every kind was measured with the program
    (`records/briefs/145-handback.md`). Lengths worked out from later periods alone, but for the
    first look's, lost the first period in 30 runs of 30: on this emulator
    every kind is slow in a hart's first period, and in counted time none
    is. The optimised build recorded all six periods in 30 runs of 30, by
    the host's clock and counted by instructions. The unoptimised recorded
    every period it ran, and its boot then outlasted two or three periods, so
    the first period it ran was the third or the fourth; at stage 6's lengths
    it is the second or the third. The steady work of a period is about
    402,000 counts optimised by the host's clock and 462,000 counted. A
    period of 220,000 counts is not reached on this emulator: the first look
    and each member's repair, which compare four kernels' code and tables,
    are each near 90,000. One length serves every hart's repair, where H0's
    takes a sixth of a member's. No fresh reader has checked it. Measured
    again on a second host, an idle Linux server with the same emulator
    (`97-handback.md`): entries there are 1.5 to 2.2 times shorter and traps
    2 to 3 times less late; the same rule gives 1,360,000 counts, which
    recorded every period in 100 runs of 100, as did 1,050,000 with a half
    added in place of the doubling; 640,000, with nothing added, in 99 of
    100. The steady work is about 238,000 counts there. A hart's first period
    is about twice as slow on that host too, and nowhere in counted time: it
    is the emulator's. The cautious lengths in `clock` stay the first host's;
    the preset `fast` is lengths that held on the second (`clock/README.md`).

1 can be built beside 4. 3 waits on 1. 5 waits on 1, 3 and 4. 6 waits on 5, and each
one after it on the one before, but 10, which waits on 7.

## Not settled

- **Order on a real board**, of a writer's stores and of a reader's loads, and of
  boot's stores before a started hart's loads. Asked of the machine. Tried on
  nothing.
- **More than one write of a thing during one read made twice**, for a thing in which
  three words or more change.
- **A hart that never begins.** Boot asks once and does not look to see whether the
  hart began, and a hart that stops in the routine says nothing.
- **An entry of a user domain's table changed while it runs**, in more than one byte
  or above the last level, and a page that is not memory.
- **The entry of a user domain's first table that maps its hart's kernel, changed
  while the domain runs.** The trap then comes to another hart's kernel, and two
  harts are one kernel on one stack.
- **What the firmware lets any kernel ask**: to stop the machine, to write the
  console, to read the console into memory at an address the kernel gives, to start a
  stopped hart at any address, and what else is not gone through. A kernel's
  code as built asks for four things only, by its first code page's routines:
  its timer, and in H0 alone a row, the end of the run and what was typed. A kernel doing wrong
  can still jump to a routine's call with numbers of its own. What it keeps for
  each hart was tried on one hart only.
- **Whether the emulator's host gives memory only to pages that are touched.**
  Seen at step 8's first half: of 896 MiB the host held 82 and committed all of it.
- **Whether the firmware reads the machine's description after boot.** Believed
  not. It was seen in the last 2 MiB of the block past the last that holds pages,
  the ninth with 576 MiB and the fourteenth with 896, in every run, and the
  thirteenth with 832 where it was looked at.
  Boot looks at where it begins, not how long it is, and stops if that is in a
  block that holds pages.
- **The unoptimised build's first period** was lost more often on the pages in
  blocks in one builder's runs, and not at all in three runs after. Its pieces of
  the first period ran slower the first time. Not explained.
- **What the firmware keeps of a hart that leaves boot by a jump.** Believed
  nothing.
- **How long the two comparisons before every entry take** in the unoptimised
  build, and with four kernels' rows. In the optimised build, on one hart, it was
  seen: about a hundred and eightieth of a slice of 434,782 counts in the middle, a
  twenty-fifth at most.
- **What asking for order costs** a copy of a small thing, on a board.
- **The slice one fault makes longest** is not bounded.
- **A period that is not recorded on a busy host.** The check of step 2 saw none
  lost in sixty runs on a quiet machine, and three ways to lose one with the host
  busy: boot ending after the first second, so that the first period never runs;
  the first period that runs not recording; and once a later period. Nothing ties
  any of them to the three waiting harts. Which slice was lost is not known.
- **The model check of this ring with harts as substrates**, which `design.md` puts
  in this stage, is not on this page.
