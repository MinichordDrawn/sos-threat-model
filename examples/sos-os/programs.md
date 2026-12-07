# SOS OS: programs

The companion to `design.md` for stage 6: what a program is, the ring it stands in,
what the OS owes it and what it owes the OS, the menu, and the first program, bonk.
`protocol.md` has one scope exactly, the kernel's, and `edge.md` its screen and its
keys. This page builds on both.

Ninth draft. The fifth gave every program the kernel's own shape: every value
kept five times and every step done twice. The sixth started from the least a
program needs, the bare ring. Three fresh readers went through the drafts since,
one fault at a time (`records/briefs/126-handback.md`, `127-handback.md`,
`128-handback.md`), and this draft is changed for what they found. No reader has
seen it as it stands, but that a fresh reader has checked its first step as built
(`records/briefs/134-handback.md`): nothing false was seen, and what holds the
code had holes, closed since (`136-handback.md`). Its first step is built, in the simulator
(`records/briefs/130-handback.md`, `132-handback.md`). On the machine its pages are laid
(`records/briefs/133-handback.md`, checked by `137-handback.md`) and the kernels
run its entries (`135-handback.md`, checked by `140-handback.md`). The menu is
built (`138-handback.md`, checked by `142-handback.md`). The lower screen is built, with the menu and bonk drawn on it (`141-handback.md`, checked by `143-handback.md`). Every length is measured (`145-handback.md`, checked by `146-handback.md`), which ends the stage. What waits
for stage 7 is listed near the end.

## What is claimed

With one fault at a time, and inside the limits of `spaces.md`, "What a changed
page table does now": of a page table changed while its piece runs, one byte of a
last-level entry, and no page that is not memory.

1. **Nothing of a program's reaches outside it.** A program's step and its observers
   write only pages of the program's own block of stored things and their own
   stacks, whatever their code does. Wrong code and a changed entry at once are
   two faults: an entry that gains leave to write changes nothing while its
   piece's code is right (`spaces.md`).
2. **Nothing a program does, and no fault in a program's things, changes what the
   kernel's scope records, when it records, or the rows of the kernel's value.**
3. **A program's work is done only on a look**: with the kernel's permit, and its
   own ring's four first answers and the OS members' three for that program, all
   clear. Its round is recorded only when, besides, its ring's four second answers
   and the kernel's eight were clear and the program is the one shown.
4. **A program's rows are sent only at its own places on the screen**, only under
   that permit, and every cell handed to the firmware is a printing byte, by the
   same function as the kernel's rows and with the same limit: H0's own kernel.
5. **A change to a program's code or page tables stored before a piece is
   entered** is found, the piece is not entered, nothing is recorded for that
   program in that period and nothing else stops, and the thing is put right from
   the references.
6. **A program comes back** from one fault in a round number, an answer, a vote, a
   reference, its stage, its stage's period, its code or a page table. And from
   one fault of the kernel's scope that the kernel's scope comes back from, a
   hart slow for a period and an OS member doing wrong among them.

**One fault at a time, for a program.** A fault in a program's things is over when
a first look of its ring and the OS members' entry for it, both made after the
fault, found nothing, and, where the program is shown, a round of it has been
recorded since. **Coming back** means that: its looks are clear again, and where
it is shown its round moves again.

What is not claimed for a bare program: that its own value is right, or that it
comes back from a changed label of its value. The value is kept once and its step
is done once. A changed byte of it is a glitch in that program, and stays in that
program. A program that has stopped for good is outside claim 6 from then on.

## A program

A program is built into the image by the same build as the kernel, in Rust with
`unsafe` forbidden. It is five pieces of code, each a user program in an address
space of its own, as the kernel's six are:

- **its step**, a function from the value before and the keys of the period to the
  next value. It keeps nothing between rounds;
- **its three members**: the OS's member code, with the program's rules beside it.
  A bare program has no rules;
- **its coordinator**: the OS's generic coordinator, a copy of its own.

And one part, its value: a fixed run of bytes, in two slots with labels, as every
part is. A program with a screen keeps the screen's cells in its part.

Every piece of code and every page table of a program is a row of the one table
that the memory map is made from, so a program cannot be written without its ring,
and its page tables never change.

**Where a program's pages lie** (`harts.md`, "A stray write, on four harts"). A
program has seven blocks of its own after the kernel's scope's twelve: one for its
stored things, one for its value, and one for the stack of each of its five
pieces. With one program nineteen blocks hold pages, and the machine is given
twenty, 1,280 MiB.

- **Its stored things lie in a block of the program's own**: its stage, its round
  numbers, the answers and votes about it, and the references of its code and
  page tables. A page has its own place in its block, and no two pages share a
  place, so one changed byte of an entry names a page of the same block or a
  place of another block where no page is. It never crosses between a program's
  block and any other. The step maps its own hart's round number for the
  program, to be read, beside its stage.
- **Its value lies in a block apart, with nothing else.** Only the kernel of the
  step's hart writes it. The program's pieces map it to be read, and H0's kernel does, for its send of a program's rows.
  No entry that a user piece writes by is of that block, so no stray write of a
  user piece, a program's or an OS member's, reaches the value or its labels.
- **Its pieces' code and page tables lie in the block of the hart that enters
  them**, and their stacks where the layout's rules put a user piece's stack, as
  the kernel's six do. That hart's kernel may write them in repair.
- **An OS member is of the kernel's scope and writes in the program's block**: its
  answers about the program and its references of the program's things. One
  changed byte of its entry for one of those lands in the program's block of
  stored things, on a thing that claim 6 covers, or on nothing.

## The bare ring

**The ring's shape is the model's, and it is the same for every program**: three
members and a coordinator, one on each hart, in the seats the OS's own ring has. H0
carries the coordinator, and H1, H2 and H3 a member each. The gate before the
program's work reads all four.

**A bare ring does not look at the bytes of the program's value.** Between a
program's steps only the kernel can write them: the step writes a stage of its
own, and the kernel copies it. So the bare ring watches what the protocol stands
on, the rounds and the labels, and nothing of what the value means:

| Look | Each of the program's four observers checks |
| --- | --- |
| first | the four harts hold one round number for this program; the slot for that round is labelled for it |
| second | the four round numbers again; the other slot is labelled for the next round and for this period: a step was done |

Its observers look in every period, whether the program is the one shown or not.
One that is not shown has no step, so its second look finds no result, no hart
votes yes, and its round stays. Its round numbers are still looked at and put
right in every period, so no fault waits unseen for the program to be chosen.

**The OS's members check the program's code and page tables**, all five pieces',
the coordinator's among them. In a bare ring the program's members hold no
references and do not check each other's code, as the kernel's members do: that
checking comes from above. It is the tower with fewer than three programs, in
which every member of the OS's ring checks the program's coordinator directly, and
here its other pieces too.

- It is an entry of its own, in the program's first look, and not part of the
  member's look for the kernel's scope, which is as built and is over before it.
- The member compares each piece of code and each page table of the program with
  its reference, and its reference with that of the member it checks.
- It answers in the program's scope: clear, or what differs. A reference that
  differs is answered there too. Its answer names the round its own hart holds for
  the program, which its table maps to be read.
- It is held to once in a period by the last copy of that answer, as a look is.

And each hart's kernel compares a piece with the references before it enters it,
as it does now, so code or a table changed before the entry is not run.

**The gate.** A hart starts a program's step only with a permit for it, a type of
its own, made at that entry from what the hart reads for itself: the kernel's
permit, for the kernel's round; and the four first answers of the program's ring
and the three of the OS's members about it, each of this period, clear, and for
the round the hart holds for that program. Before the step the kernel checks what
it checks before a doing of its own: the slot is labelled for the round, and the
stage's period is not this period, and the round has one after it. The copy of the stage into the slot takes a
permit made afresh.

**The vote and the record** are the kernel's scope's rules, with one condition
more. A hart votes yes for the program only if every answer its gate reads was
clear, the program's four second answers were, the kernel's eight were, and its
own side's slot of the kernel's value says that this program is shown: the slot
for the round the kernel's eight answers are clear for, its label naming that
round. A hart sets its round number for the program by the kernel's scope's rule,
on the votes for the program. In the vote's slice, the record's and each repair's,
the kernel's scope is done first and the program's is an entry of its own after
it, so an entry cut short costs the program alone.

**What stops what.**

- A finding in the kernel's ring stops everything: the kernel's scope covers all
  work.
- A finding about a program, by its own ring or by the OS's members, stops that
  program. The kernel's scope reads none of those answers and goes on.
- A step that runs long is ended at the edge of its own slice. It takes no time
  from anything else, its result is missing, and its round does not move.

**Repair.** A hart whose round number for the program differs from three others
takes theirs, by the kernel's scope's rule. Code and page tables are copied back
from the references, and a reference from the other two. A bare program's value
has one instance, so nothing can put it right. A wrong label of the slot for the
round stops the program, and it stays stopped until it is started again, which is
stage 7's.

**No rule for the pattern.** The kernel fills a stage with a pattern before a
step, and no value of the kernel's parts is the pattern. A bare program has no
`decode` to refuse it: a step that says it is done and wrote nothing has the
pattern as its next value, a glitch of its own making.

## Making a ring deeper

Each of these is an addition to a program's row of the table and to what its
members check. The gate, the vote and the record do not change, and neither does
any other program.

| Added | What the program's members then check | What it buys |
| --- | --- | --- |
| rules: `decode` and `allowed` | the value decodes, at both looks, and the next may follow the one before | a value the program calls unhealthy is never recorded |
| references with each member | each other's code and the coordinator's, in a cycle | the OS's members then check the coordinator alone |
| a second side | the step is done twice, on two harts, and the two results are the same bytes | a fault in one doing is found before it is recorded |
| a copy with each member | each copy against the sides and the next member's | a wrong instance is found and put right, as the kernel's are |
| three programs or more | their coordinators check each other in a cycle, under one member of the OS's ring | the OS's members check a ring of coordinators and not each one |

How deep a program's ring looks is the program's choice. The OS does not judge a
program: it cannot know what healthy means for one. Stage 6 builds the bare ring
alone. A shape is a value of a type with one variant, and a deeper shape is a
variant more.

## A period, with a program

A program's looks and its work run in slices of the program's own, each after
the kernel's of that phase. Its vote, its record and its repair run in the
kernel's slice, after the kernel's entry. The kernel's scope's entries are as built.

| Slice | Who |
| --- | --- |
| in | H0's drain |
| first look | the OS's four observers |
| the program's first look | on H1, H2 and H3 the OS's member, for the program's code and page tables, in the slice's first half, and the program's member in its second; on H0 the program's coordinator, with the whole slice |
| work | the kernel's part's two doings |
| the program's work | its step, on the one hart named for it, which is never H0 |
| out | H0's send |
| second look | the OS's four observers |
| the program's second look | its four observers |
| vote | every hart, for the kernel's scope and then for the program |
| record | the same |
| repair | H0, H1, H2, H3, each for the kernel's scope and then for the program: an OS member's references, in one entry with its repair for the kernel's scope, then its round number, then its pieces' code and page tables |

**The step is started only where the program is the one shown.** The kernel of the
step's hart makes its permit for the kernel's scope and reads what is shown in its
own side's slot for that round, as a doing of the kernel's reads its value: the
label must name the round and the bytes decode. Anything else is not shown, and
the hart waits for the next edge. Each hart reads the same field again at its vote
for the program. So a step started on one side's wrong reading is not recorded:
the other side's two harts vote no.

**The step's call that it is done is taken only in the first half of its slice.**
The kernel's copy of the stage is of fixed size, as its comparison of the rows
is, and the second half is theirs. A later call is refused, and the result is missing.

The period grows by three slices for a program. Their lengths are measured, as the
others were (`clock/README.md`). Every pair of neighbouring slices that is new or changed, six of
them, is gone through as `harts.md` goes through the rest, there, argued from
the code.

**A kernel learns nothing at a call but the clock**, so it cannot tell two user
pieces of one slice apart. So the program's first look is two halves on H1, H2
and H3: the timer goes to the middle for the OS member's entry, a late one is
ended there, and the program's member's look runs from the middle.

## The menu

The kernel's part gains one field: what the lower screen shows. It is `Menu`, with
the choice the mark is on, or a program. `decode` holds the mark to a choice there
is.

```
SOS OS

> bonk <
> exit
```

The kernel's step takes the period's keys in order, by what its value before
says is shown:

| Shown | Key | What the step does |
| --- | --- | --- |
| the menu | `w`, `s` | moves the mark up or down. At the first and last choice it stays |
| the menu | space, newline, carriage return | chooses. `exit` sets the end. A program becomes the one shown |
| the menu | Ctrl-D, the end key | chooses `exit`, wherever the mark is |
| the menu | any other | nothing |
| a program | Ctrl-D | shows the menu, the mark on that program |
| a program | any other | nothing: the key is the program's |

**A program comes or goes once in a period at most.** After a key that shows a
program, or that brings the menu back, the kernel's step leaves the rest of that
period's keys alone, and nothing else reads them for the kernel. So two end keys
in one period return to the menu and do not end the run. A move of the mark is
no such key: `s` and then space, in one period, move the mark and choose.

**A program that is left is not ended.** Its value and its round stay, and
choosing it again goes on from there. Starting one afresh is stage 7's. Nothing
stored says that a program has stopped, so one that has can be chosen: the
kernel's rows then say that it has stopped and whose answer stopped it, the lower
screen keeps what was last sent, the keys go nowhere, and the end key returns to
the menu.

The choice is the grant, the one grant of stage 6. A program has the lower screen
and the keys while the person has chosen it. Its step is handed its value and the
keys, and gives back a value by its one call, that it is done.

## Keys

No program's table maps the input copies. The kernel of the step's hart reads
them, as the kernel's step does: two of the three that decode, are of this period
and equal each other, by the one taking (`edge.md`, "Input"). A stage has a head
and a body. Where the kernel starts the step it fills the body with the pattern,
writes that taking, a count and sixteen bytes, in the head, and writes the
stage's period last. With no two such copies it writes a count of nought. The
step reads the head by the one total function a copy is read by, for which a
count above sixteen is no keys. The step writes the body, and the kernel's copy
and its comparison of the rows read the body alone.

- **A program is handed every key of its period**, the end key among them. The
  kernel's step acts on the end key whatever the program does with it, so no
  program can keep the keys.
- **A program's round holds the keys of the period it was made in.** Where a vote
  or a record is cut short, a program can hold keys of a period the kernel's scope
  did not record, or lack keys of one it did. Those are gone for the one and kept
  by the other, and that is all that follows.
- **A key typed in a period in which the program records nothing is gone for the
  program**, as a key is for the kernel.
- **The keys of the period in which a program is left are still that program's**,
  the end key among them: it was the one shown for that round. The key that
  chooses a program is not: the menu was shown then.

## A program's screen

The screen is the kernel's rows at the top, as built, and below them the lower
screen: eighteen rows of eighty cells. The kernel draws the menu there, from its
own part, or the rows of the program shown go there, from the program's part.

- **A program's rows are bytes of its part**: eighteen rows of eighty. A row is
  made by the screen's own type, which gives a cell that does not print as a dot,
  and is sent at its fixed place, below the kernel's rows. A program has no way to
  name a place.
- **H0 sends them**, after the kernel's rows. It takes what is shown from the
  kernel's value as compared, the two sides agreeing. For a program it then needs
  the program's permit and the slot for that round labelled for it. Shown is one
  period behind recorded, as the kernel's value is.
- **The rows that changed go first.** When the kernel copies a program's stage into
  its slot it compares the screen's rows with those of the round before and writes
  which differ: a set over the eighteen, written after the bytes and before the
  label, and empty at boot. Its type holds eighteen rows and no more: it is read
  by a total function, for which a bit past the eighteenth names no row. A send
  sends up to a fixed count of those rows, the lowest first. Any past that count
  wait for the scan.
- **Then the scan's rows, one group in every send.** The eighteen are in groups
  of one size, and the scan gives one group a period, by a function of `rules`
  beside the value's scan, going round the groups by the period's number. So every lower row is
  sent again within as many periods as there are groups, where those periods
  come one after another and each sends lower rows, whatever changed and whatever
  was lost. That, and nothing else, is what draws a program's rows over the menu's
  when what is shown changes, and the menu's over a program's: for those few
  periods the two are mixed on the screen. The count of changed rows a send
  sends and the size of a group are data in `parts`.
- **While the menu is shown** all eighteen rows are the kernel's, made from the
  kernel's value with the two sides compared. The menu's four rows, the title's,
  the blank one and the choices', go in every send, in place of the rows that
  changed, and the scan goes round the eighteen as it does for a program.
- **While a program shown has no permit** nothing of the lower screen is sent. It
  keeps what was last sent, which is the menu and that program's rows mixed if
  the permit went before the scan had gone round. The kernel's rows say who has
  it, the program's round and whose answer stopped it, or what else did: the
  kernel's own permit, a round H0 does not hold, the slot's label, or no such
  program; all from H0's own reading.
  That is not recorded state, as the status rows are not.

A bare program's rows are kept once and compared with nothing. A wrong cell is a
glitch on that program's rows.

## Everything stored for a program

| Stored thing | Instances | Its one writer | Checked | Put right |
| --- | --- | --- | --- | --- |
| The program's value | one, in a block apart, of two slots, each bytes, the rows that changed, and a label | the kernel of the step's hart, in the program's work | its label, by the program's four observers and by each reader. Its bytes by nothing, in a bare ring | never, in a bare ring |
| Its round number | four, one with each hart | its hart | by the program's four observers, at both looks: all four are equal | by its hart, by the rule for round numbers |
| A first and a second answer of its ring | one for each hart from each of its four observers | its observer | by its reader, that hart's gate | never |
| An OS member's answer about it | one for each hart from each member | that member | by its reader, that hart's gate | never |
| A vote for it | one for each hart from each hart | its hart | by its reader | never |
| Its step's and its observers' code and page tables | one each, in the block of the hart that enters it | nobody, in work. Its hart, in repair | by each OS member, against its reference, and by the kernel before each entry | by its hart, from the references |
| A reference of each of those | three, one with each OS member | that member | by each OS member: the thing against it, and it against that of the member it checks | by its member, when the other two agree and its own differs |
| Its step's stage, a head and a body, and the stage's period | one | the kernel, which fills the body, writes the keys in the head and the period last; then the step, the body | by no look. The period by the fill and the copy, as the kernel's | never. Written at every fill |
| What is shown | a field of the kernel's part: five instances | as the kernel's part | as the kernel's part | as the kernel's part |

## One fault at a time, with a program

| The fault | What happens |
| --- | --- |
| The program's value, bytes | A glitch. The step goes on from it and the rows show it. Nothing else changes |
| The label of the slot for the round | Its ring finds it. The program stops, and stays stopped. The kernel goes on, and its rows say so |
| The label of the other slot | Before the doing: written over. After the doing, before the second look: no result is found, nothing is recorded for the program, and the next doing writes it again. After the second look: the round records, the slot is then the slot for the round, and the program stops as in the row above. With no doing that period, turned to say this period: the bytes of an earlier try that was not recorded are recorded, a glitch |
| The rows that changed | Rows are sent that need not be, or a changed row waits for the scan |
| A hart's round number for the program | Before the first look: its ring finds it, and there is no work for the program. After it: the hart has no permit at its next entry, the second look finds it, and nothing is recorded. After the second look: as the kernel's. Each way the hart takes the others' |
| One copy of a first or second answer about the program | That hart has no permit for the program, or votes no. The program records nothing that period |
| One copy of a vote for the program | That hart counts three and does not set its number. The others do, and it takes theirs in repair |
| The program's code or a page table, before the piece is entered | The kernel does not enter the piece. Nothing is recorded for the program that period. Its hart copies it back in its repair, and an OS member's entry made before that finds it |
| The same, landing while the piece runs | Code: the piece does wrong within what its table reaches. One byte of a last-level entry: a write goes to another page of the program's block of stored things, or to a place that holds nothing, never to the value. What it hits is a round number, found one against three; an answer or a vote, read as missing or written over; the stage or its period, written at the next fill; or a reference, put right. A read goes to any page, and the piece answers or works wrongly. The program glitches, or records nothing for a period or two. Nothing of the kernel's scope changes |
| An OS member's entry for its answers or references in the program's block, one byte, while it runs | Its write lands on another thing of the program's block of stored things, as in the row above, or on nothing. The program lacks an answer, or a thing of it is found and put right |
| A reference of a program's thing | The OS's members find it and answer in the program's scope. No work for the program that period. Its member sets it from the other two |
| The program's stage's period | Before its doing, turned to this period: the doing does not happen and its result is missing. After the fill, before the copy: the copy copies nothing. After the copy, turned to the next period: that period's doing does not happen, nothing is copied, and its result is missing |
| The stage's bytes, after the fill | The head: the step is handed a key nobody typed, or no keys. The body: written over by the step, or part of the next value. A glitch. The kernel's steps take their own keys from the copies |
| The program's step never ends, or calls late | Ended at its slice's edge, or refused. Its result is missing and its round does not move |
| An entry of the program's cut short | A look: some harts lack its answer, and the program records nothing. The step: its result is missing. The copy: the label is not written, and the second look finds no result. A vote or a record: as the kernel's, by its rule for round numbers. A repair: what it did not put right is put right next period |
| What is shown, one side, before the first look | The kernel's observers find it. Nothing works that period. Put right as any part is |
| What is shown, one side, after the first look | The step's hart, if of that side, starts the step where it should not, or leaves it. At the vote the two sides' harts read differently, so the program records nothing that period. For the kernel's scope it is a side's slot changed after the first look, as `protocol.md` has it |
| A hart slow for a period, a hart stopped | The kernel's scope's faults. Both scopes miss the period, or stop |

## What nothing watches here

- **A bare program's value.** Kept once, made once.
- **What a program draws.** Its rows are its own. A program can draw anything in
  the lower screen, a menu among it. The kernel's rows, which no program can
  write, say who has the screen.
- **A program's rules**, when it has them, are the program's code in its members.
  A rule can answer wrongly or never return. The slice's edge ends it.
- **Whether a stopped program should be started again.** Nothing starts one in
  stage 6.
- **What `spaces.md` and `edge.md` leave out**, a program's pieces among the
  rest: an entry of a middle or first table changed while its piece runs; a page
  that is not memory; H0's own kernel; and the firmware, which prints a line of
  its own where a user piece runs an instruction that is none and may hold the
  hart while it does.

## bonk

A game of our own for two people at one keyboard: a ball, two paddles of three
cells, a court of seventy-six columns and sixteen rows between two walls, drawn
in the middle of the eighty columns, a line above it for the score, which also
says that a game is to nine or that it is over, and a line below it for the keys.

- The left paddle moves on `w` and `s`, the right on `o` and `l`, one row a key,
  each key of the period in its order.
- The ball moves one cell a period each way. It turns at the top and bottom walls
  and at a paddle. Past a paddle is a point for the other side, and the ball is
  served from the middle, towards the side that lost the point, up or down by
  whether the points so far are even or odd. Nothing in it is chance.
- Where a paddle meets the ball decides its way up or down: above the paddle's
  middle row it leaves going up, below it going down, and from the middle row it
  keeps the way it had. A ball that meets a paddle's end corner to corner is above
  or below, as its row is. So a player steers the ball.
- A crossing from paddle to paddle takes seventy-three periods, which is no whole
  number of the fifteen the ball takes from wall to wall. So even where each
  paddle meets the ball with its middle row and steers nothing, it meets it in
  eight different rows, and not always in one corner, as it did on a court of
  seventy-eight columns (`records/briefs/150`). Two paddles that stand still can
  still hold the ball to one row each, by where they stand.
- A game is to nine. At nine the ball stays, and `n` begins a new game. `n` does
  so at any time.
- Its ring is bare. Its value is the two paddles, the ball, its way, the score and
  the screen's rows, and its step draws the rows.

Every run of bytes is a value bonk can go on from, the pattern among them: its
step reads each field by a total function that brings a number outside the court
back inside it.

## What this page changes

- **`design.md`**: every scope has one shape of ring, and how deep it looks is the
  scope's choice; the kernel's is the deepest. A bare program's step is done once
  and its part has no rule, where decisions 3 and 5 and the `Part` trait say
  otherwise. P3 is the kernel's scope's. The OS's members check all five pieces
  of a bare program, where "Programs" says the coordinator. A permit and a vote
  for a program are types of their own. The one grant of stage 6 is the choice,
  and typed grants are stage 7's.
- **`protocol.md`**: a round number, an answer and a vote are stored once for each
  scope. The period has the program's three slices, and an entry more in the
  vote, the record and each repair. An OS member has an entry more for each
  program, in the first look and in repair. A program's gate reads eleven first
  answers and its vote nineteen answers and what is shown, each kernel reading its
  own side's slot of the kernel's value for that. A program's slot holds
  the rows that changed beside its bytes and label. An input copy has a reader
  more, the kernel of a program's step's hart, and a stage's period one more
  stage. "No part's value is the pattern" and "a step that reads bytes that are
  not a value writes nothing" are the kernel's parts'. One fault at a time and
  coming back are said for each scope. A bare ring's members hold no copy and no
  reference.
- **`edge.md`**: the kernel's part gains what is shown. The end key returns from a
  program to the menu, and typed twice in a period acts once. Claims 1 and 2 are
  of the kernel's value: a program may keep a key of a period the kernel's scope
  did not record. Claim 3: a program's row is worked out once, from one instance,
  and the kernel's rows say who has the lower screen. Claim 4: of the lower rows,
  within as many periods as the scan has groups. The scan of the lower rows goes
  by groups. The screen has a lower part.
  The send sends its rows after the kernel's. A program's step is handed the
  keys, which answers what that page leaves open on typed input for programs.
- **`harts.md` and `spaces.md`**: five domains more for a program, with what each
  can touch; what an OS member's domain touches more, the program's references,
  its answers about the program and its hart's round number for it; each kernel's
  row for the program's round number and votes and for reading its own side's
  slot of the kernel's value at the vote, the step's hart's for the value, the
  stage and the input copies, and H0's for the value; each kernel writing the
  code and page tables of the program's pieces it enters, in repair; a program's
  seven blocks, and whether the order still fits a block's places; fourteen slices
  and six edges; fifteen laid images; the blocks the machine is given.
- **`simulator.md`**: the simulator runs two scopes, and judges what this page
  claims: above all that no fault of a program's things changes what the kernel's
  scope records.

## How it is built, in order

Each step is built red then green by a fresh builder and checked by a fresh reader.
The simulator comes first wherever a rule changes.

1. **Two scopes, in the simulator.** A program's shape as a type. A program's stored
   things, its ring's two looks, the OS members' entry for it, its gate, vote and
   record, the kernel's scope first in every shared slice. The program is a
   counter, shown always until the menu was built and since then when it is chosen. The judge holds claims 1 to 3, 5 and 6: for claim 2 the
   same run with the fault and its twin, what the kernel's scope records and the
   rows of its value alike: the twin is the run without the fault, for a fault
   of the program's things, and the same fault in the system with no program,
   for a fault of the kernel's scope. The fault run goes over the program's things.
2. **Two scopes, on the machine.** The program's five pieces in the image, its
   seven blocks, its page tables, its three slices and their edges. The tool holds the
   program's things to the simulator's.
3. **The menu.** What is shown, in the kernel's part. The keys in the menu, the end
   key, and the keys handed to a program's step. The step started, and the vote
   given, only where the program is shown.
4. **The lower screen.** A program's rows in its part, the rows that changed, the
   send under the program's permit, and the scan. The menu drawn. How many rows a
   send sends, and the out slice sized for that many, from measurement. The judge
   holds claim 4.
5. **bonk.**
6. **The lengths** of the program's slices, from measurement, and the presets
   measured again.

## Later, in stage 7

Kept from the fifth draft, as an outline, and not designed here:

- **Launching and removing.** A program starts afresh by a recorded round of the
  kernel's, and a stopped one can be started again.
- **Rings of coordinators.** With three programs, their coordinators check each
  other under one member of the OS's ring, and a connection is attached before the
  old one is let go.
- **Channels.** Numbered messages between programs, in parts the kernel owns.
- **Grants.** Typed values only the person at the console can give. What must
  never be allowed has no value in the type.

## What is not settled

- **The kernel's rows.** Six today, made for trying stage 5. How few say enough.
- **Which of H1, H2 and H3 does a program's step.**
- **A carriage return** is dropped by the emulator's input on Windows, so the
  tool chooses with a space or a newline. On Linux it arrives, through a pipe and
  through a terminal, and chooses.
- **A second program**, and with it whether two can be shown at once. Here one is.
- **What the judge takes from the code it judges** for a program's rows.
