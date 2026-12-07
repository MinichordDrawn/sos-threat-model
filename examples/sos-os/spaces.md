# SOS OS: address spaces

This page is stage 3 of `design.md`: observers and steps in user mode, each seeing only
what it may. It was written for one hart, and says what is built on four: `harts.md`,
stage 4, says how the four were made. `protocol.md` says what a period is. This page
changes it only where "What this page changes" says so.

Every step of "How it is built" is built. Three readers who had seen none of the
reasoning checked the first three drafts, and their reports
are in `records/reviews/review-9/`, `review-10/` and `review-11/`. None found a single
fault that gets a false value recorded. The first found four things that could not be
built as written. The second found that a call arriving at a slice's edge could still
be taken for the next slice's, that the layout of addresses could not be met as
written, and a case, with a part larger than a page, in which one changed entry of a
page table left the system unable to come back. The third found that the layout can be
built and found no such case left. It found a step able to write its own stage's
period, two sentences about a stage's layout that disagreed, and a list of things a
builder needs that were not said. A fourth reader, of that draft's changes
(`review-12/`), found that a member's second look begun again inside its slice, with
one stored byte changed between the two tries, could get a round recorded with two
instances of five wrong and no way back. That is closed by "Once in a period" below.
The fifth draft was changed for all of them. A fifth reader, of that draft's changes
(`review-13/`), found nothing that needs a change for safety, and things the page did
not follow through. They are put right here.

## What stage 2 had, and what was wrong with it

In stage 2 the kernel ran every entry itself, in its own mode, over one run of bytes.
The rule that a thing has one writer was a check in code that every write went
through. Nothing in the machine held it. An observer's look could write a slot. A step
could write an answer. The design's words for this are that all four observers share
one boundary.

Stage 3 gives each observer and each doing's step a boundary of its own, kept by the
machine: an address space in which what it may not write is not writable and what it
may not see is not there.

## Domains

A domain is a mode of the hart together with an address space.

| Domain | Mode | What runs in it |
| --- | --- | --- |
| each hart's kernel | supervisor | for its own hart: the gate, the fill and the copy of a stage, the vote, the record, repair's steps 1 to 3 |
| the coordinator | user | its two looks |
| member 0, member 1, member 2 | user | its two looks, and step 4 of repair |
| the step of each doing | user | that step, for that side |

The kernel's domain is four domains, one for each hart: each hart has a kernel of its
own, built apart, knowing which hart it is, under a page table of its own (`harts.md`,
"The harts"). With one part there are two doings, one for each side, and so six user
domains and ten domains in all. Each user domain is entered by one hart only: an
observer by the hart that carries it, a step by the hart that does it. The bounds
`protocol.md` gives for one hart doing wrong are now of one hart's kernel, and are
argued, not enforced (`harts.md`, "What each kernel can touch").

Boot is a program of its own, in no domain. It runs with translation off from its first
instruction to its last, and never turns translation on. No kernel lies where it is
linked to run: those addresses, in the machine's memory, are boot's. Each kernel lies in
pages of its own and runs only through its own page table.

## A piece runs in one domain, to its end, and nothing is kept

`protocol.md` already says that an entry starts on an empty stack, that a permit is not
kept, and that the kernel is entered afresh before a step and before a copy. This page
makes that exact, because on a real machine it is the whole of how control moves.

**Every entry is one or more pieces. A piece runs in one domain. It begins with an
empty stack and no register that means anything. Whatever it needs it reads from
memory, from the clock, or, in the kernel, from the machine's own account of why it
was entered. When it ends, nothing of it is kept but what it wrote to memory.** So the
kernel saves nothing when it leaves for user mode, and when it is entered again it does
not go back to where it was: it begins the next piece.

One thing passes from a kernel piece to the piece after it in the same entry, where
no trap comes between: whether there is a next piece, and three words in registers
that say which. The kernel holds the three words to a fresh reading of the clock
before it begins that piece. Whether a member is entered for step 4 passes that way
from its hart's steps 1 to 3, and nothing stored says it.

A kernel piece takes its slice and its period from one reading of the counter, the one
the kernel made to begin it: step 5's at an edge, step 4's at a call, and, where a
kernel piece follows a piece that ended in the kernel's mode with no trap between,
the one reading the kernel makes when that piece has ended. A next piece is begun
only if that reading still names a slice in which its hart runs that entry, in the
same period. The
piece itself does not read the clock. An observer's look makes one reading too, and
takes its slice and its period from that.

| Entry | Its pieces, in order | Domain |
| --- | --- | --- |
| H0's drain, since stage 5 | the drain, begun only in the first half of its slice (`edge.md`) | the kernel |
| A first look | the look | that observer |
| A doing | 1. the kernel's check and fill | the kernel |
| | 2. the step | that doing's step |
| | 3. the kernel's copy | the kernel |
| H0's send, since stage 5 | the send, begun only in the first half of its slice (`edge.md`) | the kernel |
| A second look | the look, a member's copy of side A's slots first | that observer |
| A vote | the vote | the kernel |
| A record | the record | the kernel |
| A repair slice | 1. the kernel's steps 1 to 3, and whether its observer may be entered | the kernel |
| | 2. step 4, if the observer is a member and may be entered | that member |

A period is fourteen slices, with a program, and the harts of a phase run their entries at once: `harts.md`,
"One period, on four harts". A trap is taken some time after its edge, so a piece on one
hart can still be writing beside the next phase on another. That is the machine's way
and no fault, and that part of `harts.md` says what follows.

**How a user piece knows what to do.** A step has one thing to do. An observer has
three: its first look, its second look, and for a member step 4 of repair. It reads the
counter, and the slice says which. In a slice that is none of its own it does nothing
and calls. Nothing is passed to it.

**How a piece ends.** There are three ways, and no other:

- *It is done.* A kernel piece simply ends. A user piece makes the one call it can make
  to the kernel. If the entry has a next piece, the kernel begins it. If not, the hart
  waits for the slice's edge, in the kernel, with only the timer open. Every try that
  ends with no next piece ends in that wait: a piece that was ended, and an entry the
  kernel did not make, among them.
- *The slice's edge.* The timer ends whatever is running, in the kernel or in user
  mode. Nothing more of that try of the entry runs. Since stage 5 two pieces are
  not ended so: H0's drain and H0's send run with interrupts closed, and no edge ends them
  (`edge.md`).
- *A fault of the machine in a user piece*: an address it may not touch, an instruction
  it may not run, anything but the one call. The piece is ended, and nothing more of
  that try of the entry runs. The machine does not stop. A panic in a user piece ends
  the same way. What the piece did not write is missing, and the protocol already says
  what a missing answer or result does.

**An entry can be begun again inside its slice**, by a trap taken as the edge while the
counter still names that slice. A right machine does not do that: setting the timer
takes its flag down. But the kernel cannot tell a second try from the first, since it
keeps nothing, so what a second try does must be safe by what is stored.

### Once in a period

- **A look is made once in a period.** A look begins by reading the last copy it
  writes of its own answer for that look. If that is of this period, the look does
  nothing. So a look begun again after it ended whole does nothing, and one begun again
  after it was cut is done again from its start. A member's copy of side A's slots is
  part of its second look, and is held by the same rule.
- **A stage is filled once in a period.** The kernel's check does not fill a stage
  whose period is already this period, and does not enter the step. So a doing begun
  again does nothing: what its first try left stands, or is missing.
- **A vote, a record and a repair slice begun again** read what they read and write
  what they wrote. A record sets a number it has already set, and repair writes only
  where something still differs.

So the last copy of an answer, once it stands, was written by a look that did nothing
after it. The three copies before it can stand while a look begun again copies side
A's slots once more, and what makes that safe is that a record needs every hart's yes:
the hart of the last copy lacks the answer until the second try ends whole. A side's
slot takes one copy in a period, and what is copied is from the one run of the step
that followed the period's one fill, while nothing stored changes between tries. If a
stage's period is changed away from this period after its doing ended whole, and the
entry is begun again, the stage is filled, the step run and the slot copied a second
time: the same bytes, since nothing the step reads changed, so a cut leaves the first
result standing. The case where a stage's period is changed to this period is under
"What is left of this".

**What the two rules cost.** Each reads a stored thing to decide not to act, so one
changed byte of that thing can stop an entry that should have run. A last copy of an
answer made to read as this period's before its look: the look does nothing, the other
three harts hold last period's copies, which are dead, and nothing is recorded. A
stage's period made to read as this period's before its fill: no fill and no step, and
that side's result is missing, or is old bytes, as "What is left of this" says. Made
to read as the next period's: before this period's look or fill it is written over and
costs nothing; after that and before its last reader of this period, it costs this
period and the next; after that reader, the next period only. Nothing false is
recorded, and the period after records.

A fault of the machine in a hart's kernel stops that hart, not the machine, whether or
not the timer has fired, and the other three go on. `harts.md`, "A hart that stops",
says how it stops, and that it sends nothing. So does an interrupt that is not the
timer's, from either mode: none is open. So does a piece of a kernel's own domain that
the store stopped: the store stops a piece only where the kernel's own map, table or writer is
wrong, never for what is stored. No piece of an owner runs in the kernel's mode:
the kernel has no type for one, and its build refuses any naming of the rules' own
running of a piece but the one that runs the kernel's. **Every way to a stop closes interrupts as its
first act**, a panic in a kernel piece among them, so the edge cannot end a stop and
begin the next piece. Between the thing that is wrong and that first act there are a
few instructions that run with the timer open: those of the language's own panic,
and those between a piece's end and the stop for the store's. An edge that falls
there ends the piece as an edge ends any piece, and the stop is lost. That is not
closed. A fault the machine itself finds has no such stretch: the machine closes
interrupts as it takes the trap.

### At a trap

Interrupts are closed from the moment of a trap. The hart's kernel:

1. before it touches any memory: makes the trap address its stop on no stack; makes
   its own page table the one the machine walks, and forgets every remembered
   translation, global ones among them; writes the one list of registers every entry
   writes; and sets its stack. Its table's word is in its instructions, worked out
   when the kernel is built from which hart it is, and is read from no memory;
2. reads from the machine why it was entered and from which mode;
3. **if it was entered by an interrupt that is not the timer's, from either mode, or
   from supervisor mode by anything but the timer's interrupt, stops the hart.** If
   from supervisor mode by the timer's interrupt, the trap is the edge;
4. if it was entered from user mode, reads the counter, and then whether the timer has
   fired. If it has fired, the trap is the edge, whatever else it was;
5. **at the edge**, reads the counter, sets the timer to the end of the slice that
   reading names, and begins what that slice gives its hart: the first piece of its
   own entry; H0's drain, where the reading lies in the first half of the in slice;
   H0's send, which took the place of the period's line, where the reading lies
   in the first half of the out slice; or nothing. **In period 0 it begins
   nothing** and waits for the next edge: every stored period is 0 at boot, and that
   is safe only if no piece runs in period 0;
6. at a call from user mode with the timer not fired: where its own hart's entry in the
   slice the counter named is a doing, begins the kernel's copy, for that doing and with
   that reading's period. Otherwise nothing more runs in the slice;
7. at anything else from user mode with the timer not fired, ends the piece.

At 6 and 7 the kernel does not set the timer: the one set when the slice began still
stands. **A kernel piece opens the timer's interrupt as its first act**, before it
reads memory or the clock, so that the edge ends it wherever it is. The two comparisons
before a user piece are made with it open too. The kernel closes interrupts again
before the wait, before the way into user mode and before a stop, and the wait for the
edge opens the timer's interrupt itself. The period's line, since stage 5 H0's send, is made with interrupts
closed.

**A kernel begins as a piece ends.** Once a hart's routine has ended, its kernel looks
at the programs it enters, reads the counter, sets its timer to the
start of the period after the one that reading is in, and waits. Boot does none of
this. Its last act is a jump to the routine of the booting hart's own kernel, where a
started hart begins too (`harts.md`, "Boot"). So no hart has a time it must begin by,
the first period a hart
runs is a whole one, and its first piece begins at a trap, as every other does.

### The call, and what the copy trusts

A user piece can ask the kernel for one thing: to be ended as done. The call carries
nothing and gives nothing back. It matters only for a step, where it is what
`protocol.md` calls the step saying it is done. For a look and for step 4 it only frees
the hart: what they wrote counts whether or not they called.

**The call is not trusted to say which slice it was made in.** A call made just before
an edge can be read by the kernel just after it, and the timer's flag can be behind
the counter. On this emulator it is, as a rule: no piece is ended just at its edge, and
`harts.md`, "One period, on four harts", gives how late a trap was seen. So a call can be
taken for the next slice's. If that slice
is a doing's, the kernel's copy begins for a doing whose step has not run.

What makes that harmless is in memory:

- **A stage says which period it was filled in.** A stage is two things: its period,
  one word at the start of a page of its own, and its bytes, in another page. The
  kernel's fill is two writes: the bytes as the pattern, and then the period, in one
  store. So a fill that is cut has not written the period.
- **The step cannot write the period.** The period's page is its hart's kernel's alone
  to write. It is mapped for no step but that of the kernel's part, and for that one
  to read only. The step's page is the bytes.
- **The copy requires the stage's period to be this period**, and copies nothing if it
  is not.

A copy begun by a call that was another slice's meets a stage last filled in a period
before, and copies nothing. That slice's own doing then begins at its edge as usual. A
doing whose own call was taken for the next slice has lost its copy, though its step
did call: its result is missing, and nothing is recorded that period.

A piece is not entered twice by a call, because the kernel never goes back into a
piece. A step that never calls is ended at the edge, and nothing is copied. A step that
finds a label not naming its round writes nothing and calls: the copy then asks the
same rule and copies nothing.

**What is left of this.** One stored byte of a stage's period changed, or a stray
write that lands on it, can make a stage from an earlier period read as this period's.
A call taken for that doing's slice then copies old bytes into one side's slot, which
may be a result its step left part-written in that earlier period. The doing's own
fill then finds the stage already of this period and does not happen. The other side
has the true result or none. Where the stray write was the other side's step sending
its result onto this period word, that side leaves the pattern or nothing. Either the
two sides differ and nothing is recorded, or the old bytes equal the true result for
the round, and the record is clean.
This is the one case in which what is copied is not from this period's run of the
step.

### The third piece of a doing begins from nothing

The kernel's copy has no memory of the first piece. It reads the four first answers and
the hart's round number again for its permit. The slot the result goes in and its label
come from that permit's round, by the rule the first piece asked for them. The copy's
own rule then requires the stage's period to be this period. It copies the stage's
bytes as they now are.

## What each domain can touch

Each domain has a page table of its own, which never changes. This table is what those
page tables hold. "Reads" is mapped read-only. "Writes" is mapped for reading and
writing. Nothing else is mapped for it at all.

| Domain | Reads | Writes |
| --- | --- | --- |
| the coordinator | the four round numbers; every instance of every part | its own first and second answers |
| a member | the four round numbers; every instance of every part; every piece of code and every page table, each hart's kernel's among them; every member's references | its own first and second answers; its own copy of every part; its own references |
| a step | its side's instance of every part; the round number of the hart that does it; for the step of the kernel's part, also its stage's period and the three input copies | its stage's bytes |
| each hart's kernel, four rows | its own copies of every answer and of every vote; the four round numbers; every instance of every part; every reference; the code and page table of the observer it carries and of the steps it does | its own round number; its own votes; the side's instance of each part it does; the bytes and the period of each of its stages; the code and page table of the observer it carries and of the steps it does; H0's alone, the three input copies |

And for each user domain, its own code, to run and to read and not to write, and a
stack of its own, to write, with a page below it that is not mapped. For each hart's
kernel, its own code, 112 of its 128 pages to run and to read and 16 to read alone, and
its own stack, with a page below it that is not mapped. Nothing of another hart's
kernel is mapped for it, nor anything of boot's.

- **A user domain's writable pages are the things `protocol.md` names it the one
  writer of, and its stage's bytes and its stack.** A write by anyone else is refused
  by the machine before any check in code is reached. The check in code stays, and now
  it is the second of two. A stage's bytes have two writers, its hart's kernel that
  fills them and the step. A stage's period has one, that kernel.
- **No page is writable to two domains**, but a stage's bytes, which its hart's kernel
  and its step both write. A hart's kernel can write what
  `protocol.md` names that hart the writer of, and no more: not an answer, not a
  member's copy, not a reference, not another hart's things, and not its own code or
  page table. Its code it has only where it runs. Its own page table it has nowhere:
  the machine walks it, and the kernel neither reads nor writes it. The first table it
  compares before entering a domain is held against values fixed when the kernel is
  built.
- **A kernel's row is its own once its own page table is the machine's.** Boot does
  all its writing first, with translation off. It fills every place but the real
  things and their references: every round number to 0, every answer, vote and stage's
  period to period 0, and every instance of every part. Then it builds every page
  table, and then copies each real thing to its references. A user domain's code, and
  each kernel's, boot does not write: boot's link put it in its pages, and it is there
  when boot is loaded. Once a hart's routine has made its own page table the machine's,
  its kernel has its row and no more.
- **Each hart's kernel's page table holds its own row and no other.** While an
  owner's pieces still ran in the one kernel's mode, that kernel's table held that
  owner's row too. The building steps moved the owners to user mode one at a time,
  and each took out of the table what of its row the kernel's own row did not give.
  Tests hold each kernel's table to its own row alone.
- **The page table does not know the phase.** A member's copy and its references are
  writable to it in every phase, though it writes its copy only at its second look and
  in repair, and its references only in repair. Holding a write to its phase is still
  the check in code alone. So a member doing wrong can spoil any byte of its copy or its
  references, at a look as in repair, as `protocol.md` says. One instance of five and
  one reference of three are still all it can reach.
- **A step reads its hart's round number**, because whoever reads the slot for round
  `r` reads slot `r mod 2` and requires its label to name `r`, and a label is never
  searched for. If a label does not name it, the step writes nothing. A step sees no
  other round number, no answer, no member's copy and nothing of the other side.
- **A step can see the other slot of its side's instances**, since an instance's two
  slots share a page. A right step does not read it.
- **A member can see its own code and page table as bytes**, since it is handed every
  one. That it compares all but its own is its code's doing.
- **No observer can see an answer or a vote but its own answers.**
- **Only an observer may read a clock.** The machine's leave for user mode to read the
  counter is given at every entry to an observer and taken away at every entry to a
  step, and its leave to read any other count the machine keeps is never given.

## Pages

The machine protects memory a page at a time, so what is to be protected apart must be
in pages apart. The pages are laid in blocks of 64 MiB, so that two pages that must
never be taken for each other differ in more than one byte of a page-table entry:
`harts.md`, "A stray write, on four harts", which says why. Twelve blocks hold pages,
and the machine was given thirteen, 832 MiB; with a program's seven blocks, since stage 6, nineteen and twenty, 1,280 MiB (`programs.md`). Block 0 holds boot's pages and each hart's
kernel's page table, and nothing writes it once boot is over. Block 1 holds every stored
thing and every reference. Blocks 2 to 7 hold one user domain's stack each. Blocks 8 to
11 are one hart's each: its kernel's code and stack, and the code and page table of each
user domain that hart enters. A page table's lower tables are those its pages need, not
one span.

- **A page holds things of one writer, and of one instance.** Each hart's round number
  has a page. An observer's two answers for one hart have a page, and each copy of a
  vote has a page, one hart's vote for one hart, so that each reader's copy is apart. Each reference has its own
  pages, and so does each piece of code, each page table, each stage's bytes, each
  stage's period and each stack.
- **Every name begins on a word**, in its page.
- **An instance of a part is one page**, with both its slots, labels and bytes, at the
  same places in each of the five. A part's two slots must fit one page. A thing too
  large for that is more than one part.
- **A round number is at the start of its page and is one word, written in one store.**
  It is never seen half written, as `design.md` says. A stage's period is the same.
- **A piece of code is a fixed number of pages, and so is a page table and a stack.**
  The numbers are chosen bounds, written once in `parts`, the kernels' among them.
  `parts` cannot measure an image, so the build fails if a piece of code does not fit
  its bound, and whatever builds a page table fails if the table does not fit its own.
  A stack's bound is a guess until it is measured. The page below a stack
  that is not mapped turns a stack that outgrows it into a fault that ends the piece.
- **The real pages are the things that are compared**, from step 13. A user domain's
  code and its page table, and each hart's kernel's code and page table, are each a
  named thing on its own run of pages, and each member's reference of one is a run as
  long, the member's own. A user domain's code and
  page table are writable to the kernel of the hart that enters it, which is how it
  copies them back, and readable to it, which is how it reads the first table it
  compares. Each hart's kernel's code and page table are readable to the members as
  bytes. To that kernel its code is there only where it runs, and its page table
  nowhere.
- **Which page a thing is in is worked out from the table**, as its place in the
  simulator's run of bytes is now. The simulator keeps its packed run: it has no pages
  to protect. One function of the table gives a name's page and where in the page it
  lies.
- **Memory in no page of the table is mapped for nobody, every kernel among them.** H0's
  kernel sends and reads through the firmware, and no page of a device is mapped. So nothing
  reads such memory, and nothing there is state.
- **The rest of a page**, past the bytes a name covers, is read by nothing. No right
  piece reads it. A piece that keeps something there is a piece doing wrong, and is
  bounded as any other.

## Addresses

The machine's page tables have three levels, and one entry of the first covers a
gigabyte of addresses. Three such entries are used, and no other. The table's region is
named for `protocol.md`'s table of what is stored, whose pages it holds:

| Region | What is there | Whose tables hold it |
| --- | --- | --- |
| the kernel's | a hart's kernel's code, at the one address every kernel is linked to run from, and its stack, at the one address every kernel's stack has, for supervisor mode only. Those addresses are where boot's code and the lowest 32 pages of its stack lie in the machine's memory | Each hart's kernel's own lower tables. Its first table holds the one word that points at them, and so does the first table of each user domain its hart enters. |
| the table's | every page of the table but the stacks, each at one address that is the same in every domain | Each domain's own lower tables, with that domain's leave. In a kernel's they are for supervisor mode, and in a user domain's for user mode. |
| a user domain's own | its code, at the one address every user domain's code runs from, and its stack, at the one address every user domain's stack has | That domain's own lower tables. No kernel's page table has anything here. |

Which three entries is data in `parts`. The kernel's is the one the machine's memory
begins in, and the other two are below it: the table's just below, and a user domain's
own the first of all, with its first page left empty so that address 0 is mapped for
nobody. Every kernel's code and its stack lie under
that one entry, and the linking fails if they do not. Every other entry of every first
table is empty.

- **A kernel reaches the pages of the table through its own page table**, which it
  makes the machine's at every trap. So a page of the table has one address everywhere,
  and what differs between domains is the leave.
- **A stack is in no domain's table's region.** A kernel's is in the kernel's region
  and a user domain's in its own. Nobody reads a stack but its owner.
- **Each hart's kernel's code and page table are in the table's region for the members
  only.** A kernel's page table has its own code where the kernel runs and nowhere
  else, nothing of another kernel's, and its own page table nowhere.
- **No entry is built global**, and every leaf has no leave beyond its row: nothing in
  the table's region may be run, by anyone.
- **A piece of code is in the table's region as bytes**, where the members read it, each
  kernel's code and each user domain's alike. Where it runs from is a second mapping of
  the same pages: in the kernel's region for a kernel, in its own region for a user
  domain.
- **A domain's page table is its first table and its own lower tables.** A hart's
  kernel's lower tables for the kernel's region are part of that kernel's page table
  and of no other, though the user domains its hart enters point at them.

## Code and page tables become real

In stage 2 a piece of code or a page table was eight stand-in bytes. In the kernel, from
this stage, it is the thing itself. The simulator keeps its stand-ins: there, code is
bytes that are compared and copied, and the rules are what runs.

- **Each owner is built apart, knowing who it is.** The coordinator, each member and
  each doing's step is its own program, built with its seat or its side in it. Nothing
  is handed to a piece when it is entered, and there is no page that says who an owner
  is.
- **The user programs are one crate of their own, `user`.** It is one of the five
  crates that may hold `unsafe`, with `machine`, `boot`, `hart-kernels` and `write`: for
  the place a program begins, the call, the read of the counter, and the reading of its
  pages. `write` holds `unsafe` for its loads and stores of the pages and holds nothing
  else. `user` is built for a machine with no floating point.
- **A user program is code and nothing else.** A user domain has its code, to run
  and to read, its stack, and its rows of the table. It has no page to keep data of
  its own in, so the link of a user program fails on any data it writes, as a
  kernel's and boot's do. A panic in a user program is one instruction that is not one, so
  it ends the piece as any fault of the machine does.
- **A user piece reaches its stored things by the kernel's own code for it**: the
  place of a name in its page and the store over the pages, in `pages`, and the one
  write routine, in `write`, crates both use. Its view is the table's region alone.
  What its page table does not give is refused by the machine and ends the piece.
- **The images are built when boot is, and the link puts each in its own pages.**
  Boot's build, when it builds for the machine, builds the six programs and the four
  kernels first, each program linked by itself to run from the one address every
  user domain's code runs from. Boot's linker script then places each of the ten
  images at the machine's address of that domain's code pages, whole pages, the rest
  zero. So boot as loaded has every program and every kernel already in its pages:
  boot copies none there, and no code holds them a second time. The link fails if an
  image is longer than its pages. From step 13 boot copies each program to the
  members' references, and since stage 4's step 8 each kernel too.
- **The user programs are built small**, with the checks of arithmetic kept. Built
  as the kernel is for a run by hand they do not fit: the code is over its pages by
  about 90,000 bytes. These are stage 3's measures. Built small, an observer was 13
  pages of its 16. A walk of every call in an observer's image gave 15,664 bytes as the
  deepest its stack could go. On the machine a member's step 4 then went 15,688 deep,
  on an image built a little later, so the walk is not a bound to rest on. A user
  domain's stack is eight pages, 32,768 bytes, and a step's went 1,224. Once the store
  lent no memory, at stage 4's step 1, an observer's went 17,976 deep and a step's
  2,584. No later measure of either is recorded.
- **Each member's reference of a thing is a full copy of its pages**, as `protocol.md`
  says, and the first look compares them byte for byte every period. Repair's step 3
  copies a changed thing back from the references that agree.
- **All twenty named things are real**: the code and the page table of each of the
  four observers, the two steps and the four harts' kernels. The members compare
  every one with their references. No stand-in is left on the machine.
- **A real thing is its whole run of pages**: a user domain's code, a page table,
  a kernel's code to its bound and not to where its image ends, so that nothing
  in the layout moves with the build. A reference of it is as many pages again,
  the member's own.
- **How long a named thing is, is the layout's to say.** In the simulator every one
  of the twenty is a few bytes, and the rules are what is tried. On the machine a
  real one is its run. The rules ask whether two are equal and are answered,
  whatever the length, and a thing and a reference of two lengths are refused, as
  now.
- **A thing is compared where it lies.** A look and a repair ask the store to compare a
  thing and its references where they lie in memory, and nothing copies one to
  compare it. A
  copy back is one copy of the whole thing where both lie, by a routine beside the
  one write, which stores in the same order and widths.
- **Boot copies each real thing to its three references**, with translation off,
  after the page tables are built. It copies to no real thing: the link put the code
  where it lies, and boot's own building wrote the tables just before.
- **No rule changes.** The first look already compares every named thing with its
  references, and repair already copies one back where two references agree. What
  changes is where the named things lie and how long they are.
- **Page tables are built with their accessed and dirty bits set**, as `protocol.md`
  says, so the machine never writes one.
- **The tables as built are the table of "What each domain can touch"**, and a test
  holds them to it, entry by entry: nothing mapped that the table does not give, and
  nothing writable to two user domains. Each hart's kernel's is held to its own row
  alone, and no page is writable to two kernels. The link fails if a kernel's image
  has any data that it writes.
- **Real code and real page tables are compared at every first look**, from step 13,
  every kernel's among them since stage 4's step 8, and a user domain's are copied
  back in repair.

## Entering user mode

Before it enters a user piece the kernel requires two things, in order. First, that
the domain's code and its whole page table each equal two or more of its
references: `harts.md`, "Before any user piece is entered". Then, last, it
compares that domain's first table, whole,
every entry, in one comparison. If anything differs, or the table cannot be read, it
does not enter, and what the piece would have written is missing. What the table is
compared with is made from nothing stored that can be written, and is put together
on the kernel's own stack: the entry that maps the
kernel's region is made from where that kernel's own lower tables lie, the two that
map the table's region and the domain's own are worked out from the layout when the
kernel is built, and every other entry is zero. A kernel can make the expected table
of no domain but those its hart enters.

The entry for the kernel's region keeps the way back: it is in the first table, the
tables under it are those of the kernel of the one hart that enters the domain, and the
trap's first instructions touch no memory before that kernel's own table is the
machine's. That one
word was all that was compared until step 16. It does not keep a domain inside its
row, and the whole table does, at the first level: one changed entry of a first
table, whichever it is, is found before the domain is entered. The tables under a
first table are compared by the members at the first look, and by the kernel with
the references before every entry.

To enter, the kernel writes whole every register of the machine that a user piece or
the trap back depends on, each time, and reads none of them back. The way in is an
entry, as a trap is: it closes interrupts, and writes its own kernel's table's word and
the one list of registers every entry writes, before the rest:

- the page table the machine walks, with every remembered translation forgotten,
  global ones among them;
- the hart's status, whole: going to user mode, interrupts on there, floating point and
  vectors off, no leave for the supervisor to touch user pages;
- the hypervisor's status, whole, where the machine has one: user mode may not run
  the hypervisor's loads and stores, and the return goes to user mode and not to a
  guest. Whether the machine has one is data, said once. Where it has none, that write
  is not assembled;
- what user mode may count: the counter for an observer, nothing for a step;
- what else user mode may turn on: nothing, written always;
- the address traps come to, and which interrupts are open: the timer's alone;
- the place to begin, which is the one fixed address every user domain's code begins
  at, and the stack, at the top of that domain's stack;
- every other register, zero, and any reservation the hart holds given up;
- every instruction the hart has already read, forgotten, so that code repair copied
  back is run as memory now holds it.

The timer was set when the slice began. Then the kernel leaves for user mode. Nothing
is passed.

The instructions between the last comparison and the leaving run beside three other
harts. No other hart's kernel can write this domain's tables, since no page is
writable to two kernels. A change that lands then is met by nothing until the piece
ends: `harts.md`, "Before any user piece is entered", says who can make one.

Which faults of user mode come to the kernel and not to the firmware is the firmware's
setting. The three ways a piece ends rest on it, as the kernel rests on the firmware
for the timer. On the emulator's firmware, tried by hand at step 6:

- Every fault of an address that is not mapped, or not for that use, comes to the
  kernel, and so does the call.
- An instruction that is not one, or that user mode may not run, goes to the
  firmware first, which hands it on to the kernel. For some of them the firmware
  prints a line of its own first. So a user piece can make the firmware write a
  fixed line to the console. Nothing in the kernel can stop that.
- **A load or a store at an address not on a word is not a fault here.** The
  emulator does it itself, under the domain's own page table, so it reaches
  nothing the domain's row does not give, and the piece is not ended. One that
  runs over the edge into a page the domain may not write is refused whole: no
  byte of it was written. A right piece makes none: every write goes through the
  one routine.
- A read of the counter by a step is refused only because the kernel writes what
  user mode may count on the way in. The firmware leaves it allowed.
- The machine has registers of a hypervisor's, and one bit of one of them lets
  user mode read and write past its own page table. The firmware leaves it clear.
  The check of step 6 set it by hand, and a step then read the kernel's code and
  wrote a round number it has no row for, with nothing printed. So the kernel
  writes that register itself on the way in, where the machine has it, and does
  not rest on the firmware for it.

**An observer reads the clock itself.** The period goes into every answer. An observer
takes it from the machine's counter by the same function the kernel uses. It does not
take the kernel's word for the period.

**A stack is not cleared between pieces.** No piece reads its stack before writing it.

## A write that is cut part-way

`protocol.md` counts writes whole: an entry that ends early has made the first so many
of them. On the machine the edge or a fault can end a piece in the middle of one. That
is counted with whatever ended the piece. What it leaves rests on these rules:

- **Every write goes through one routine.** It is handed the bytes and where they go
  in its pages, which `pages` works out from a name, and takes no slice of the pages.
  It stores a word at a time while a whole word is left, then a byte at a time, in
  rising order of address. Each store is the machine's atomic word or byte. A small
  thing is any named thing but code, a page table or a reference of one, and a large
  thing is one of those. The routine asks the machine for order after every store of a
  small thing, and once when a large thing is whole. So a cut leaves the first so many
  words or bytes new and the rest old, and another hart sees a small thing so. Nothing
  that reads a large thing rests on the order of its words. The routine is in a crate
  of its own, `write`, that boot, the kernels and the user programs all use: it is
  written once.
- **An answer and a vote have their period last, low byte first.**
- **At boot every answer, every vote and every stage's period holds period 0**, which
  no period that runs equals.
- **An answer is written again in a period only by a look that was cut, or whose last
  copy was changed**, by "Once in a period", and a vote only by its vote begun again. Either reads what it read and
  writes the same bytes, unless the one fault landed between the tries. Then a copy
  cut on the second try is a mix of two whole values under this period. From the bytes
  alone such a mix can be clear for a round that neither value names, or a finding
  that neither is: a test in `types` tries every pair and finds both. What the bytes
  do give is that if either value is clear for a round, a mix clear for that round is
  that value whole. Inside one fault both tries are of one round, the round the harts
  hold. So a mix that is clear for the round the others hold is a try's own clear
  answer, whole, and any other mix is not clear for it. The premise, one fault and so
  one round, is argued and tried by nothing.
- **Each of the four kinds that has a tag has one no other kind uses**: a label, a
  first answer, a second answer and a vote. So one of those, landing whole on the place
  of another, is not a value there. A round number, a stage's period, a slot's bytes
  and code have no tag.

Then:

| Write | Cut part-way, it is | What follows |
| --- | --- | --- |
| An answer or a vote, first written in the period | The period it held, or a period below this one, with a verdict that may be mixed. It becomes this period's only when its last byte that differs is written, and by then the rest is whole | Dead. As a copy not written |
| An answer or a vote, written again in the period | The rule above: the same bytes, or a mix | Clear for the round the others hold only if it is a try's own clear answer, whole. Otherwise not clear for it |
| A stage's fill | The pattern in part, and the period it held, which is not this period since a stage is filled once in a period | The copy copies nothing |
| A stage's bytes, by its step | The result in part and the pattern, under this period | The step has not called, so there is no copy |
| A stage's period, a round number | One store | Not cut |
| Boot's fill of any place | Boot has not ended | The machine has not begun its first period. A boot that is cut is a boot that did not happen |
| A slot's bytes, by the kernel's copy | New then old, under the label it held. A side's slot takes one copy in a period, so that label is of an earlier period, unless the doing was made a second time after its stage's period changed, when the label is this period's and the old and new bytes are the same | Not labelled for the next round and this period. The second look finds it. On a second making the slot is whole in effect |
| A slot's bytes, by a member's copy of side A | New then old, in its own slot, under the label it held, which on a second try may be this period's | That try of the look ended before its last answer, which is missing. Begun again, the look copies and checks afresh |
| A slot's label | A label that is neither | Equal to the others only if in effect whole |
| A slot's bytes or label, in repair | Still differing from the other four | Found at the next first look, and copied again |
| A reference | Differs from the other two | Found, and set again |
| A piece of code or a page table, copied back | A changed thing, each word of it old or new | Its owner is not entered while it differs from the references: the kernel compares it before every entry. Found at the next first look and copied back again |

A copy back, and a comparing, must each fit its slice. One that does not is cut at the
same place every period and never ends. That is a condition on the lengths of the
slices, for when they are set. "Not settled" has the one case seen that does not
meet it.

Cut writes are argued here and tried by nothing: the simulator ends an entry between
writes and not inside one.

## What a changed page table does now

Until this stage a page table was bytes to compare. Now a changed entry does
something, and `protocol.md`'s rows "A step's page table, one side" and "An observer's
code or page table" become things that happen. The members compare once a period, at
the first look, and the kernel compares a domain's code and whole page table with
the references before every entry. So a change that is stored before a piece is
entered does not act: the piece is not entered, and repair copies the thing back
that period, or the next where the change lands after its hart's repair has passed
it. What acts is a change that lands while a piece runs, or during the comparison in a
page already passed. For an entry that changes then, the claim is of one changed byte:
the pages are laid in blocks for that (`harts.md`, "A stray write, on four harts"), and
an entry changed in more bytes is outside the claim.

**One entry of the last level of a user domain's own tables changed**, the owner's code
being right:

| What changed | What follows |
| --- | --- |
| A page the owner touches is lost: not there, not for user mode, or without the leave it needs | A fault of the machine. The piece is ended and its answers or result are missing. Nothing is recorded. |
| A page the owner never touches is lost, or an empty entry now names a page | Nothing, until the table is compared. |
| Leave gained: a read-only page now writable, or data that may be run | Nothing, while the owner's code is right. |
| A page an observer reads now names another page | A finding that is false, or by chance the same bytes. The other three observers read true pages. At its second look a member copies what it misread into its own copy, which is then one instance of five that is wrong. If the other page is another instance of the same part, the member has stopped checking one instance, as one observer of four. A member's own references page sent elsewhere is this row too. So is the page of the last copy of its own answers: read elsewhere, it can stop the look, and nothing is recorded. |
| A page a step reads now names another page | A result that differs from the other side's, and nothing is recorded, or by chance the same result. |
| Its code now names another page | The owner does wrong, within what its table reaches. |
| Its answers for one hart now go to another page | That hart lacks its answers and votes no. Nothing is recorded. The other page takes an answer's bytes. Where the hart is the last one written, this is also the row above for the page of its last copy: the look reads there what it wrote there, unless something else writes that page, and then the look may not be made. Nothing is recorded. |
| A member's copy of a part now goes to another page | The member reads back what it wrote. If the other page is another instance of the same part, it takes the same bytes at the same places, since an instance is one page and all five lie alike: the member answers clear and the round is recorded with its true copy stale, one instance of five. If it is another page of block 1, the member reads its slot for the round there in the same look, finds a wrong label, and nothing is recorded. So too if it is a page that holds nothing, where no label is. Past those, one changed byte can name only a page that is not memory: the last row. Each way the kernel's step 3 puts the table right before step 4 enters the member, and the member then puts its true copy right. |
| A step's stage now goes to another page | The stage stays the pattern, and nothing is recorded. One changed byte makes it name another page of block 1, where one stored thing is spoiled, the other side's stage among them, or a page that holds nothing. |
| Its stack now goes to another page | One changed byte makes it name another page of its own stack, the page below it, or a page of its block or of another that holds nothing. Each way the owner does wrong alone, and nothing else uses the page. It never names a stack another runs on, a user domain's or a kernel's, nor any code or page table. |
| An accessed or dirty bit cleared | The machine sets it again, and the table is as it was, or takes a fault, and the piece is ended, or the page is never touched that way and nothing happens until the table is compared. |
| A page that is not memory: a device, or the firmware's | A fault, or a read or write of something no table covers. Not bounded by this page. |

**What the page hit by a stray write is.**

- *An instance of a part, a reference, a round number.* One stored thing of one
  writer, found at the next first look and put right.
- *An answers or votes page.* It is one observer's answers for one hart, or one hart's
  votes for one hart, and what lands there is read by that one hart's gate, vote or
  record, and, where it is the last copy of an answer, by the look of the observer
  whose answer it is. No single copy decides: whatever lands there, a missing or
  spoiled answer or vote only stops the record, and a last copy that reads as this
  period's before its look only stops that look, which stops the record too. A stray clear answer over an answer: if the
  answer written over was clear, nothing changes. If it was a finding of the changed
  table itself, a second member holds the same finding. A votes page is written over
  by the vote before the record reads it.
- *A stage's bytes.* On four harts the other side's step may be writing it in that
  same phase. That stage is spoiled and the stray writer's own write is missing:
  nothing is recorded. Where a step's stage comes to name the other
  side's, its own stays the pattern.
- *A stack.* One changed byte of an entry a domain writes by names no stack but its
  own: another page of it, or the page below it. Then the owner does wrong alone.
- *A stage's period.* What "What is left of this" says above: one side stands against
  the other, or the old bytes equal the true result.
- *A piece of code or a page table, a user domain's or a kernel's.* One changed byte
  of an entry a user domain writes by cannot reach one: every page a user domain may
  write is two apart from every page of code and of a page table. A kernel's own entry
  can, inside its hart's block: it can come to name the kernel's own code, or the code
  or page table of a user domain its hart enters. That is the kernel's table changed,
  one hart doing wrong (`harts.md`, "A stray write, on four harts"). An entry changed in
  more bytes can reach any, and is outside the claim. A user domain's changed thing is
  not entered until it is copied back; a kernel's is found and not put right.
- *Memory in no page of the table.* Nothing reads it, so nothing follows and nothing
  finds it.

A member's table that changed before its step 4 writes nothing stray in repair: its
hart's step 3 puts it right, or the comparison before step 4 is entered finds it, and
no other piece of that domain runs in repair. One changed after that comparison can
send step 4's writes astray, to a page of the kinds above.

**The claim, and its limits.** One changed byte of a last-level entry of a user
domain's table, changed while its domain runs and the owner's code right, cannot get a
wrong value recorded, and the system comes back, **unless the page a stray read or
write reaches is not memory.**
That is not bounded by this page, and nor is an entry changed in more bytes. The
machine has a second kind of memory protection that binds even the kernel, and the
firmware holds it. Whether it is enough is not found out in stage 4, and is put off
until the firmware is ours.

**One entry of a middle table changed.** Many pages of the domain go elsewhere at
once, and one instance of five, one reference of three and one side of two no longer
bound what is hit. This page does not show that such a change cannot get a wrong
value recorded. It has not been gone through.

**One entry of a domain's first table changed.** Changed before the domain is entered,
whichever entry it is, it is found by the comparison before entry. The domain is not
entered: its answers or its result are missing and nothing is recorded, in every period
until the table is copied back. Worse is the entry that maps the kernel's region,
changed after that comparison and before the trap. Then the hart may not take the trap,
or may run other bytes in supervisor mode, or may come to another hart's kernel, so that
two harts are one kernel on one stack. That is outside what this page claims, and
`harts.md` lists it as not settled.

**One byte of a domain's code changed.** Changed before a piece is entered, the piece is
not entered. Changed while a piece runs, the owner may do wrong in that one entry, and
its table still holds it: it can read, write and run nothing new. A step can leave any
result, read the other slot, and call when it likes, and the two sides catch it. The
coordinator can answer anything. A member can spoil any byte of its copy and its
references. Its hart's kernel copies the code back from the references in the next
repair.

## What this page changes

Each of these is written into its page. The list is kept as the record of what changed.

In `protocol.md`:

1. "No two instances share a page" becomes the rules under "Pages": a page holds
   things of one writer and one instance, and an instance of a part is one page.
2. A repair slice's two pieces are entered apart, with nothing kept between them, as
   `protocol.md` already has it for a doing's.
3. A fault of the machine in a look or in step 4 ends the piece and is not a fault of
   the kernel. `protocol.md` said so of a step only. True of each owner from the step
   that moved it to user mode.
4. Every user piece that runs to its end ends by a call to the kernel, and one that
   its own code stops ends by a fault. `protocol.md` had a step "say it is done by
   returning": that returning is the call. True of each owner from the step that
   moved it.
5. A stage holds the period it was filled in, and the copy requires it. So a stage is
   no longer a thing "holding nothing from one period to the next" that is filled,
   written and read "all inside one slice": its period is stored, in a page of its
   own, and a changed byte of it is a row of the table of single faults.
6. An observer reads the counter itself and works out from it which of its entries it
   is in.
7. An observer has everything it does not need not mapped at all, where `protocol.md`
   said read-only.
8. The coordinator is not entered in repair, where `protocol.md` entered it to write
   nothing.
9. A step reads the round number of the hart that does it.
10. Before every entry to a user piece the kernel compares that domain's first page
    table, whole, and may not enter.
11. A write can be cut part-way, and "A write that is cut part-way" says what that
    leaves.
12. A member doing wrong can spoil any byte of what it writes, in the one entry its
    change lands in, a look or step 4. A step
    doing wrong can read its side's other slot and call when it likes. It cannot write
    its stage's period.
13. An owner whose code is right and whose page table has changed does more than
    `protocol.md`'s two rows for it say: the table above.
14. A stray write can hit memory that nothing reads, which nothing finds.
    `protocol.md` says what a stray write hit is found at the next first look.
15. One stored fault is outside the claim where it is: the entry that maps the kernel,
    changed after the comparison before entry; a stray read or write of what is not
    memory; an entry changed in more than one byte while its domain runs; and a changed
    entry above the last level, which is not gone through. Since stage 4's blocks one
    changed byte of a user domain's entry makes no stray write into code or a page
    table.
16. The faults that need address spaces are not tried in stage 3, as `protocol.md`
    said they were, but when faults can be put in from outside the machine. Changed
    with this page, by no building step.
17. On one hart every entry had a slice, where `protocol.md` cuts only the work and
    the repair into slices. Since stage 4's step 7 a period is the slices of
    `harts.md`, ten then, eleven since stage 5's step 4 and fourteen since stage 6, and the harts of a phase run their entries at once.
18. An entry can be begun again inside its slice. A look is made once in a period and
    a stage is filled once in a period, by what is stored: "Once in a period". So a
    stage's period changed to this period before its doing is no longer "written over
    by the fill": the doing does not happen that period. And "no observer reads an
    answer" has one exception: an observer reads the last copy of its own answer, which
    so has two readers, and one changed byte of it can stop its look for a period.
19. On one hart a late trap could lose entries of more than one of `protocol.md`'s
    harts in a period, where "one hart that is slow" loses one hart's. Since stage 4
    each hart takes its own edges, and `protocol.md` no longer says it.
20. A hart's kernel code or page table changed is "one hart doing wrong" and bounded
    in `protocol.md`. On one hart it was the one kernel, and not bounded. Since stage 4
    each hart has a kernel of its own, and the bounds are `protocol.md`'s, argued and
    not enforced.
21. A step that did call can still lose its copy, where its call is taken for the next
    slice. `protocol.md` has the kernel copy when the step says it is done, and adds
    that a call that reaches the kernel after its slice's edge copies nothing.
22. Only an observer may read a clock.
23. No piece runs in period 0.

In `design.md`:

1. Two more crates, `user` and `write`, may hold `unsafe`, and the table of crates
   gains both. `parts` gains pages, addresses and domains.
2. An answer and a vote are stored with the period last, low byte first. A count of
   periods is stored in a stage's period too.
3. A part's two slots fit one page, and a thing too large for that is more than one
   part: a program's screen may be several.
4. A stage's period is stored and compared by no observer. Its readers are its
   hart's fill, its hart's copy and the step of the kernel's part, and a wrong one costs one side's result for a
   period, or for two.
5. Each of the four kinds that has a tag has one no other kind uses. Already so.

## How it is built, in order

Each is small. Each ends with the four commands of `standards.md`, and each that runs
on the machine with a run by hand that shows the thing it adds and a fault it now
stops. A fresh reader checks each before the next is built on it. The sentences of
`protocol.md` and `design.md` that a step changes are changed with it: the numbers
after each step are the items of the two lists above, `d` for `design.md`'s.

1. **The period cut into pieces**, in `period`, with the step reading its hart's round
   number and the stage holding its period. The simulator runs the pieces one after
   another. Tests change memory between two pieces and hold what the later piece does.
   Built, with its follow-up: in the simulator's packed run a stage is two names, its
   period and then its bytes; "Once in a period"; a period that runs is a type that
   period 0 cannot make, and the kernel begins no piece without one. The tests of
   `period` begin entries again, piece by piece. (2, 5, 8, 9, 12 for a step, 18, 23)
2. **An answer and a vote with the period last**, in `types`. Built. (11 in part, d2,
   d5)
3. **Pages, addresses and domains as data**, in `parts`. From the table: each name's
   page and address, a stage's period in a page of its own, the pages of every piece
   of code, page table and stack, the three regions, and for each domain, the kernel
   among them, what it reads and what it writes. Tested on the host against the tables
   above and against each thing's one writer. Built. (1, 5 for the page, 7, d1 in
   part, d3, d4)
4. **The routine every write goes through**, the crate `write`, and **the kernel on a
   page table of its own**, built from the data of step 3 with the stored things of
   the rows of all the owners, since all still run in its mode, and held to that by
   the test. Its memory moves from one run of bytes to
   the pages, and its stack gets the page below it that is not mapped. Boot filled
   every place with translation off and ended by waiting for the first edge. What
   took that trap was stage 2's entry, which already set its stack and began the
   slice's entry. The link fails if the kernel's image and the data disagree, or if
   the image has data it writes outside its stack and the pages. (11, d1 for `write`)
5. **The kernel begins pieces from the clock and keeps nothing**, on the pieces of
   step 1, still all in its own mode, by the rules of "At a trap" for supervisor
   mode. Built, with its follow-up: what to begin is worked out from one reading by
   plain functions. Between two pieces the kernel sets its stack again, makes every
   general register zero but three words that say which piece, and begins that
   piece only if a reading of its own agrees with the words: words behind the clock
   wait, and words ahead of it, or naming an entry's first piece, stop the hart,
   which on one hart was the machine.
   Every entry to the kernel writes whole the status, the trap address, the
   interrupts open and waiting and the scratch register, by one routine. The
   floating-point registers are left and cannot be read: floating point is off. (17,
   19)
6. **User mode at all**: the way in, the one-word comparison, and the three ways out,
   with three small user programs that show each: one that calls, one that never ends,
   one that faults. Each is a by-hand run of its own: the program is put in the code
   pages of one step's domain, and its page table in that domain's page-table pages,
   which step 3's data already has, and it is entered in that doing's slice in place
   of the step, which otherwise stays in the kernel's mode until step 9. The way in
   stays in the kernel from here, and no user piece is entered by it, outside a
   by-hand run, until step 9. Built: one list of the owners still in the kernel's
   mode decided both what the kernel's table held and whether a piece was entered
   in user mode, and it still held every owner. The trap entry makes every general
   register zero before any of the kernel's own code runs. By hand, a call read by
   the kernel just after an edge with the timer's flag still down was taken for
   the next slice's, and its copy copied nothing, as "The call, and what the copy
   trusts" says. (10; the mechanism of 3, 4 and 21)
7. **The user programs built and put in the image**, in two parts: the store over
   the pages moved to a crate the kernel and the programs both use, with the six
   programs built and measured; then the kernel's build and link putting each in
   its pages. Built. By hand, with its owner taken off the list for the run, each
   side's real step, the real coordinator and a real member were entered in user
   mode, and every period recorded. (d1 for `user`)
8. **The user domains' page tables built from the data of step 3**, and the test that
   holds them to it. Built: boot built all seven tables with translation off, and
   turning translation on was handed what only all seven whole gave. Boot now builds
   ten, and never turns translation on. By hand, each
   read back as `parts` gives it, and each was made the machine's in turn and the
   kernel ran on under it.
9. **A step in user mode.** Its row lies inside the kernel's own, so nothing leaves
   the kernel's table. Built. (4, 13 and 22 for a step, 14, 15, 21)
10. **The coordinator's looks in user mode**, and its row out of the kernel's table.
    Built. (3, 4, 6, 13 and 22, for the coordinator)
11. **The members' looks in user mode.** Built. (3, 4, 6, 13 and 22 for a member's
    look, 12 for a member)
12. **A member's step 4 of repair in user mode**, and the members' rows out of the
    kernel's table, which is held to its own row alone from here. Built. The list of
    owners in the kernel's mode is gone: how a piece begins is decided from the
    piece alone, and the kernel's mode has no type for an owner's piece. By hand,
    after each of the four: every piece of the owner just moved was seen entered
    and seen to call, and with its first instruction changed to write where it may
    only read, the machine refused it, the piece was ended, and the machine did not
    stop. No period then recorded, and none would until step 15: nothing found
    changed code yet. After the last: a kernel write to a member's copy, to an
    answer and to a reference was each refused by the machine; one changed byte of
    a side's counter was found by all four, no work was done, repair put it right
    and the next period recorded; a member that never ended and one that called at
    once each cost one period. The longest user piece then seen took 119,049
    counts of a slice's 434,782, a member's first look. The longest piece of all was
    the kernel's own: its check and fill, the first time it ran in the unoptimised
    build, took 299,595. (3 and 4 for
    step 4)
13. **Code and page tables laid out and referenced**: the names of the fourteen real
    things move from their stand-in bytes to the real pages, each member's
    references of them become full copies, and boot fills those. Built: 1270 pages
    where there were 486, 840 of them references of real things. A named thing's
    length is its layout's, the simulator's map is as it was, and no rule changed.
14. **Code and page tables compared.** With 13 the first look compares the real
    things. What is new is how long that takes, against its slice. Built, and
    measured: "Not settled" has the counts.
15. **Code and page tables copied back.** With 13 repair copies the real things.
    Built. By hand, each changed at the edge of a period: a byte of a step's code,
    its first instruction, a member's first instruction, the coordinator's, an
    entry of a step's page table and of a member's. Each was found by the members
    that compare it, no work was done, the owner's hart copied it back in that
    period's repair, and the next period recorded. A byte of a member's reference
    was found by it and by the member that checks it, and set from the other two by
    its own step 4. A byte of the kernel's own code was found in every period and
    never put right, and no period recorded again.
16. **The whole first table compared before a piece is entered.** Can be built
    beside 13. Built. By hand, a leaf of a gigabyte for user mode put in an empty
    entry of a step's first table: before, the step was entered; after, it was not,
    the period recorded nothing, the machine did not stop, and with the entry put
    back the next period recorded. The same for one bit of each of a member's three
    entries. The two entries the link does not fix are worked out from the layout
    when the kernel is built: worked out at every entry they took most of a slice.

1, 2 and 3 can be built apart. 1 and 3 both say where a stage lies, and 2 and 3 both
rest on how long an answer is: they are joined when the later one is merged. 4 waits
on 2 and 3. 5 waits on 1, 2 and 4. 6 waits on 5. 7 waits on 1, 2, 3 and 6. 8 waits on 3 and 6. 9 waits on 7 and 8, and each one
after it on the one before, but 16, which waits on 12.

## Not tried at this stage

The simulator has no page tables, so it cannot try a stray write, a byte of a stack, a
call made at an edge, or a changed entry of a table as a thing that acts. It runs each
entry once in a period: an entry begun again is tried by the tests of `period`, piece
by piece. It ends an entry between writes, so it cannot try a write cut part-way.

Each step above that runs on the machine shows one fault by hand, of the kinds that
step stops. Readers have since tried more by hand through the emulator, in some runs of
each and not at every place: an entry begun again inside its slice, one-byte changes of
the entries user domains and kernels write by, and six bytes of a stack in use, which
hit nothing that was looked for (`harts.md`, steps 4, 8 and 9). No write was cut
part-way. Every one of them, tried at every place, waits for faults put in from outside
the machine, in stage 5.

## Not settled

- **A changed entry higher up in a page table**, and **an entry changed in more than
  one byte while its domain runs**, which can send a stray write into a page table or
  a kernel: not gone through.
- **A stray read or write that reaches what is not memory.**
- **How long comparing real code takes** is measured and not bounded. At stage 3, in
  the optimised build, a member's first look took up to 293,529 counts of a slice's
  434,782 in the first period that ran, and about 160,000 after. Its step 4 took
  about 165,000, and the kernel's repair piece about 80,000. Since stage 4 the
  comparing is a word at a time. A member's first look also compares all four kernels'
  code and page tables, and its hart's repair slice was then the fullest: 679,000
  counts of a slice's 1,000,000 at most when first measured, optimised, and 708,841
  beside other work. Since each user domain's code and
  table lie in its hart's block, a member's first look and its hart's repair slice
  have each taken a third to a seventh of what they took, and
  why is not found out (`harts.md`, step 8). No reference is compared with itself, and
  for each thing at most three whole comparisons find the references that agree.
- **The one slice a single fault makes too long.** On one hart, with a slice of 434,782
  counts, after one changed byte of a member's code, its hart's repair slice held the kernel's copy back of the code
  and then the member's step 4. In ten runs of the optimised build that slice's
  work ended between 291,249 and 432,949 counts into its 434,782, and in an eleventh
  the edge cut it. Nothing was lost: the piece cut had nothing left to write, and
  the next period recorded, every time. The check that found it believes much of
  the time is the emulator's, which makes again what it had made of code whose
  pages are written, and did not show it. Measured again after the comparing was
  made cheaper, the slice was no shorter: its length goes with the copy back and
  what follows it, which moved by about 50,000 counts from run to run. No record
  measures it with stage 4's slice of 1,000,000 counts. No code, test or document
  bounds the slice. The slices were set from measurement at stage 4's last step (`harts.md`, step 11).
- **Two references of one thing changed alike** is two faults, outside the claim.
  Tried by hand: repair copied the wrong byte on to the real code and to the third
  reference, and every look was then clear. Where the byte was never run, periods
  recorded with the code changed for good. Where it was the step's first
  instruction, no period recorded again and no finding named the code. Nothing
  false was recorded.
- **The unoptimised build on this emulator.** It often records nothing in the first
  period that runs, and now and then in a later one: its pieces are slow the first
  time they run, and the timer's interrupt is late. Its boot outlasts the first periods. The
  optimised build, at the cautious lengths, has not been seen to lose one on a
  machine doing nothing else; beside other builds it has lost some. At the preset
  `fast` it lost the first period a hart ran in 291 runs of 300 on a machine doing
  nothing else, and no later one. None of these is a bound.
- **Code that is copied back, on a real processor.** A processor may keep
  instructions it has already read, and the way in now tells it to forget them at
  every entry. The emulator keeps none, so that it is needed has not been seen.
- **A copy begun by a call must fit what is left of its slice.** A step that calls
  late leaves its copy too little time, the edge cuts it, and that side's result is
  part-written or missing. How late a step may call is not said.
- **A machine without the registers the way in writes.** Writing a register that is
  not there is a fault. Whether the machine has the hypervisor's is data now, said
  once, and its status is written only where it has them. What else user mode may
  turn on is written always: a register this emulator has and another machine may
  not. Which registers a machine has is to be data before the kernel is moved to one.
- **What the machine keeps that is neither memory nor the clock.** The kernel sets the
  registers it relies on at every entry. A register changed between that and its use is
  under what nothing watches.
