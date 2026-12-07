# SOS OS: design

A small operating system built on the model of self-observing systems. The `README.md`
says what is built.

This is the seventh draft. Earlier ones were each checked by a reader who had seen none of
the reasoning, and the reports are kept, in `records/reviews/`. The first two each
found a fault the draft recorded as true. The later ones found none, and found edges the
draft had no rule for, one of which stopped the system for good. The first two passes of
the threat-model kit were then run on the design, and are kept in `records/audit/`. This draft is
changed for all of them.

| File | What it holds |
| --- | --- |
| `design.md` | this page: the idea, the choices, the stages, the limits |
| `protocol.md` | one scope exactly: every stored thing, the period phase by phase, the faults |
| `simulator.md` | which single faults the simulator tries, and how a run is judged |
| `spaces.md` | stage 3: observers and steps in user mode, each in an address space of its own |
| `harts.md` | stage 4: four harts, each with a kernel of its own, and how each step of it was built |
| `edge.md` | stage 5: typed input and a screen at the one device |
| `programs.md` | stage 6: a program, the bare ring it stands in, the menu, and bonk |
| `standards.md` | how the code is written |

## The idea

An ordinary operating system lets work run and checks on it now and then. This one does no
work that has not been looked at first, and records no work that has not been looked at
after.

An operating system owns the scheduler, the memory map and the shape of a program. So it
can choose all three to suit the model. The rule for every choice: where a problem can be
removed by structure, it is removed by structure, and a check is kept for what is left.
Storage is spent freely to make a check one comparison of fixed size.

## The structure

**Everything is a scope, and every scope has one shape.** A scope is a ring of three
members and a coordinator, the parts they watch, the steps that make those parts' next
values, and the round it is on. The kernel is a scope. Each program is a scope. The ring's
shape is the same in each, and how deep it looks is the scope's own choice: the kernel's
keeps every value five times and does every step twice, and a bare program's keeps its
value once and looks only at its rounds and labels (`programs.md`).

**The rings are the minimal ring, and they tower.** The ring is the one the Lean proof
covers: the members check each other in a cycle, the coordinator checks each member, and
each member checks the coordinator. The coordinator is generic code that holds nothing and
knows no rules. Program coordinators form rings under the members of the OS ring. An
observer compares only its own ring's parts, and no observer walks the whole system.

**Observers check state, and gates read answers.** Each hart's kernel has a gate, which
reads every observer's answers and decides whether its hart works and how it votes. So
signals and findings go from every observer to every hart in the period they are made, as
a few bytes each, and the comparing of state follows the ring.

## What the system controls, and what each choice removes

| It controls | The choice | What that removes |
| --- | --- | --- |
| When things run | Periods of the clock, cut into phases by edges. Every step runs to its end inside one phase. Nothing is preempted and resumed. | The system's own interleavings of work and observation. |
| What a program is | A step: a function from the state it may read to the next value of the part it owns. It keeps no stack and no registers between rounds. | Saved contexts, stacks and registers as state. |
| Where state lives | A fixed table of typed parts. No allocator. Memory in no row of the table is not mapped. | State that exists unobserved. |
| How work is done | Twice, on two sides that share nothing stored but, since stage 5, the three input copies, which neither writes and each takes by two of three. Each side has its own state, code and page tables, and its own two harts. | A fault in anything the work reads being worked on by both doings alike. |
| How work is written | A step writes a stage of its own. The kernel copies it into the slot for the next round, which is found by the round's number and never searched for. | Any program writing recorded state, and a page table that changes. |
| How a round is recorded | The next state sits beside the current one. Recording is each hart setting its round number, when all four harts vote yes. | A half-written state, and a round recorded past a reading that was not clear. |
| Who may write | Every stored instance has one writer, in repair as in work. | Races, locks, and a repair that needs someone else's memory. |
| How a fault is put right | In a phase of its own, at the end of every period. Each writer copies back what the others agree on, and writes nothing where nothing differs. | A repair that races a look. |
| What a program may do | Its own parts by default. Anything more is a typed grant from the user. What must never happen has no value in the grant's type. | The OS judging a program, and a program reaching the OS. |
| The machine | RISC-V, where the machine's own settings are a handful of registers. | Hidden machine tables that would each need watching. |

## One period

`protocol.md` has this exactly. In short, for one scope on four harts:

1. **First look.** Each member compares the two sides and the member it checks with its
   own copy. The coordinator compares side B and each member's copy with side A.
2. **Gate.** Every hart reads the four answers for itself. All must be for this period,
   clear, and for the round the hart holds. That is its permit.
3. **Work.** Every step is done twice, once on each side.
4. **Second look.** Each member compares the two results with each other, holds them to
   the scope's rules, and keeps what it looked at.
5. **Vote and record.** A hart votes yes only if all eight answers it read were clear.
   When all four vote yes, each hart sets its round to the next. One reading that is not
   clear stops the record on every hart.
6. **Repair.** Each writer puts its own instances right from what the others agree on. A
   hart whose round differs from three others takes theirs. No hart goes forward but by
   its own count of four yes votes, or to join three.

Since stage 5 H0's drain of what was typed comes before the first look. It is no work on
a record: it writes the three input copies, and no step takes one before the look
(`edge.md`).

A period that records nothing is followed by one that tries the same round again, from the
same state. There is no halted flag to set or clear. Work needs four
clear answers every period, so the system never goes back to work unobserved, and goes
back by itself once what was found is put right.

## Why two sides

Rounds remove the system's own interleavings. They do not stop a fault landing between the
look and the work. If both doings read the same state, a change to it after the first look
is worked on by both alike, their results agree, and it is recorded as true.

So the two doings share nothing stored but, since stage 5, the three input copies, which
neither writes and each takes by two of three: one changed copy is the one left out. One
stored fault is in one side, or in one copy. Either the two
results differ and nothing is recorded, or they agree and the record is what a round with
no fault would have made. What is left of the fault is found at the next first look, or,
of a copy, written over by the next drain.

## The types

Rust, `no_std`. The point of each type is that the wrong thing cannot be written down.

```rust
/// Which of the two doings. Everything a doing touches exists once for each side.
pub enum Side { A, B }

/// A hart. There are four: two for each side.
pub enum Hart { H0, H1, H2, H3 }

/// A count of clock periods. Read from the clock. Stored in labels, answers
/// and votes, to say which period they are of, beside each stage, to say
/// which period it was filled in, and since stage 5 in each input copy, to
/// say which period it was written in. A stage's period no observer
/// compares: its readers are its hart's fill and copy and, since stage 5,
/// the step of the kernel's part, and a wrong one costs one side's result
/// for a period or two.
pub struct Tick(u64);

/// The number of a recorded state. Each hart holds one for each scope. It is
/// one machine word, so it is never seen half written.
pub struct Round(u64);

/// An observer's place in its ring.
pub enum Seat { Coordinator, Member(Third) }
pub enum Third { Zero, One, Two }

/// A part of the state: one row of the part table. N is its size in bytes. A part's
/// two slots fit one page, and a thing too large for that is more than one part.
pub trait Part<const N: usize>: Sized {
    const ID: PartId;
    const START: [u8; N];                        // its bytes at boot
    fn decode(bytes: &[u8; N]) -> Option<Self>;  // total: bad bytes are None
    fn encode(&self) -> [u8; N];                 // one byte form for each value
    fn allowed(before: &Self, after: &Self) -> bool;  // the scope's rule
}

/// A slot as stored: its label and its bytes. An instance of a part is two.
pub struct Slot<const N: usize> { label: Label, bytes: [u8; N] }
/// Empty, or the round the value is for and the period it was made in.
pub enum Label { Empty, For { round: Round, made: Tick } }

/// The two answers of a period are two types, kept in two places.
pub struct First  { verdict: Verdict, tick: Tick }
pub struct Second { verdict: Verdict, tick: Tick }
/// A clear answer names the round it is clear for. A finding names none.
pub enum Verdict { Clear { round: Round }, Found(Finding) }

/// What one hart read from all eight answers of the period.
pub struct Vote { say: Say, tick: Tick }
pub enum Say { Yes { round: Round }, No }

/// Everything that can be found. No strings, no codes.
pub enum Finding {
    RoundsDiffer,                   // the four round numbers are not all equal
    WrongLabel(PartId, Instance),   // an instance's slot for the round is not labelled for it
    PartDiffers(PartId, Instance),  // an instance is not the copy it is held to
    FixedDiffers(FixedId),          // code or a page table is not my reference
    ReferenceDiffers(FixedId),      // the reference of the member I check is not mine
    ResultMissing(StepId, Side),    // a doing left nothing made this period
    ResultsDiffer(StepId),          // the two doings disagree
    NotAValue(StepId),              // a result does not decode
    NotAllowed(StepId),             // it may not follow the value before
}

/// Leave to work in one period, on one hart, for one round. Made only by the
/// gate, in the gate's own module. It cannot be copied and is never stored:
/// every entry to the kernel in the work phase makes its own from the four
/// answers. The function that starts a doing takes one, and so does the copy
/// of a stage into a slot. Since stage 5 it has a third taker, H0's send.
pub struct Permit { tick: Tick, hart: Hart, round: Round, _private: () }
```

Rules that go with them.

- **Stored bytes are compared as bytes, and a typed value exists only after a total
  decode.** A fault can write any byte. Nothing is read by reinterpreting memory.
- **A part holds no pointers and no padding**, and where it refers to another part it
  holds a typed index with a fixed range.
- **Nothing is sized at run time.** Every array has its length in its type. No heap.
- **The counts are in one place.** How many members, harts, sides and instances there are
  is said once, in the types, and nothing else assumes three or four.
- **No part's value is the pattern** the kernel fills a stage with. `decode` refuses it,
  and a test for each part shows that.
- **The rules are total functions**, given everything they read as arguments.
- **What can be worked out is not stored.** Who watches whom, where an observer runs,
  where a new program goes and what period it is are functions.
- **One changed byte is one fault, and no single stored copy decides anything.** One
  byte can turn one copy of a finding into a clear answer, or one copy of a no into a
  yes. A record needs every hart's yes, each given on eight answers, so that changes one
  hart's reading and no more. Tags are one byte wide for that reason.
- **A missing answer needs no finding of its own.** An answer that is absent, or does not
  decode, or is for another period, is simply not a clear answer.

## The checks

| Check | Made by | What is compared |
| --- | --- | --- |
| The harts agree on the round | every observer, at both looks | the four round numbers are equal |
| The slot read is the round's | every reader of a slot | its label names the round |
| Every instance of a part is as it was left | each member | its own slot for the round with side A's, side B's and that of the member it checks |
| The sides agree, and the members hold what they hold | the coordinator | side B's slot for the round, and each member's, with side A's |
| Code and page tables are as built | each member | each with its own reference, and its reference with that of the member it checks |
| Leave to work | each hart, for itself, at every entry | four first answers: for this period, clear, for its own round |
| A step was done, and done right | each member and the coordinator, at the second look | both results labelled for the next round and this period, and equal |
| A value is one the scope allows | each member | `decode` gives a value, and `allowed(before, it)` |
| A hart's vote | each hart, for itself | all eight answers: for this period, clear, for one round |
| Leave to record | each hart, for itself | all four votes say yes for one round |

All but one are comparisons of fixed size. The one that is not is the scope's own rule.

## Programs

`programs.md` has this. In short:

- **A program is a scope**, with a ring whose form the OS supplies and whose rules the
  program supplies. The OS does not judge a program. The least ring is bare: it looks
  at the program's rounds and labels and not at its memory, which only the kernel can
  write between steps. Rules, a second side and copies are each an addition.
- **A program's work is stopped by its own ring and by the kernel's**, read directly by
  every hart. A finding in a program stops that program and nothing else. A program cannot
  stop the OS.
- **The coordinator is the OS's own code inside each program's ring**, and the tower is
  who checks it from outside the program. Program coordinators form minimal rings, three
  at a time, under the OS ring's members. One or two in a group are checked by all the OS
  members. Connections are attached before the old ones are let go.
- **Programs talk through numbered messages** in channels the kernel owns.
- **Permissions are typed grants** that only the user can give, at the console. What must
  never be allowed has no value in the type.

## What the proof covers, and what it does not

The Lean model's round has three phases: faults land, the monitors look, the work is done.
Its faults land before the look. It has no second look, no recording, and no repair.

- **The ring.** Lean proves that the ring of three members and a coordinator, with one
  work process checked and halted by all four, has no gap exactly when at most three
  faults land in a round (statement 69). With any number of work processes, each with a
  checker and halted by all four, Theorem J gives no gap up to three (statement 63). In
  that ring the coordinator and each member check each other's state.
- **How this design stands to it.** The model has one layer: monitors flag, and work
  halts. This design has two: observers answer, gates vote, and a round is recorded when
  all four vote yes. Reading the model's work step as a round being recorded, the wiring has
  what the Lean ring has: every signal and finding reaches every hart, each member is
  checked by the next member and by the coordinator, the coordinator by all three
  members, and any one observer's finding or silence stops the record. That is a reading
  and not a proof. The Lean ring is a guide to the wiring here, and no more is claimed
  from it.
- **A fault after the first look.** The model has none. That such a fault is never
  recorded as true rests on the two sides, the second look and the vote, which are this
  design's own. They are tried in the simulator's run of single faults.
- **Repair and going back to work.** Outside the model. The nearest Lean result is the
  restart model, and it is not near.
- **Harts.** In the model's terms a hart that carries an observer and a doing is a
  substrate, and four harts that each carry an observer of every ring are shared
  boundaries. The Lean result that allows both is statement 35, at one fault per round.
  Its conditions have not been checked for this wiring, and a reader found that an earlier
  wiring did not meet them.
- **Programs.** Scopes, joins with work, and wiring that changes are covered by the model
  check in part and by Lean hardly at all. `programs.md` lists each.

The model checker takes a system as data. The shapes above were not put through it for
this OS, and no Lean proof of the OS's own model was made: the model's own stand for
the model, and what is claimed here rests on what was run.

What is claimed for the program is a different kind of claim from the model's, which has
no repair and ends at the first response. It is this: one fault at a time is found before
it is recorded as true, and put right. One at a time means that no second fault lands
until a first look made after the first has found nothing and a round has been recorded
from it. The claim rests on
the simulator's run of single faults, each kind run whole or drawn from at random as
`protocol.md` says.

## The eight properties

| Id | Property | How it is met |
| --- | --- | --- |
| P1 | Liveness signal | An observer's answer for the period is its signal. Every hart reads it for itself, and one that is missing is no permit. |
| P2 | Shared substrate | An observer and the doings on its hart share the hart. A hart that fails takes both, and the missing answer stops the rest. |
| P3 | State check | Every instance of every part, every period, by every member of its ring. |
| P4 | Propagation | Every hart reads all four answers of every ring that covers a step. One finding stops that work in its period. |
| P5 | No single-step removal | Nothing turns an observer or a check off. Starting a doing takes a `Permit`, so the program cannot be built with a way round the gate. Faults are put in from outside the machine. |
| P6 | Out-of-boundary signal | An observer's loss is seen from the other three harts. The loss of the whole machine is seen only from outside it. |
| P7 | Automatic enrolment | Every stored thing is a row of the table in `protocol.md`, and the memory map is made from the table. A program cannot be written without its ring. |
| P8 | Immediate response | The look comes before the work in every period, and any one finding stops the work it covers in that period. |

P5 and P7 are met by how the system is built, which a test must show: the memory map is
the table and nothing else. The others are tested by faults.

The first two passes of the threat-model kit were run on the fifth draft, and are in
`records/audit/`. They scored four gaps in one scope. Three came from the record being made on
three votes of four and from harts going forward two and two, and both are gone: a record
now needs every hart's yes, and no hart goes forward but by its own count of four yes votes or to join
three. The fourth is a hart whose own kernel does wrong, which is under what nothing
watches below. Seven more waited on things `programs.md` had not said, and it now says
them or lists them.

A sixth reader then checked those changes. Four held. The fifth, which had each hart hold
the period beside its round number, let one slow hart leave the pair half written and
the harts apart for good. It was taken out. A seventh reader found that revision sound,
and asked for five things to be said exactly, which they now are.

## How it is built and tested

| Crate | What it holds | `unsafe` |
| --- | --- | --- |
| `types` | the types above | forbidden |
| `rules` | the two looks, the gate, the vote, the repair, the wiring and placement functions. Of two pieces of code, page tables or references it is told whether they are equal, and is not handed their bytes | forbidden |
| `parts` | the part table, the kernel's steps, the programs and their rules; the pages, addresses and domains page tables are built from | forbidden |
| `period` | one period's entries, run over any store: the same code in the simulator and the kernel. The phases, and which entry each hart runs in each slice | forbidden |
| `sim` | the simulator and the fault runs | forbidden |
| `console` | a person's console on the simulator, in the terminal | forbidden |
| `against` | the kernel held to the simulator: a program on the host that reads the emulated machine's memory after every period | forbidden |
| `kernel` | what boot and every kernel share, as plain logic: boot's order, the order of a trap, page tables, the harts, the lines | forbidden |
| `machine` | what boot and the kernels both need of the machine | allowed |
| `boot` | boot, a program of its own and no kernel | allowed |
| `hart-kernels` | the four kernels, one for each hart, each knowing its hart | allowed |
| `write` | the one routine every write of the machine goes through, and the routines that copy out, compare and copy | allowed, for its loads and stores |
| `pages` | a place in a page, the memory as the pages, the one way to write a place, and the store over them, for the kernel and the user programs | forbidden |
| `clock` | where a reading of the counter is in time: the period, the slice and its phase, and the slice's end, for the kernel and the observers | forbidden |
| `user` | the eleven user programs, and what they do in each phase, as plain functions | allowed, for the machine half of its programs |

The simulator runs the same rules and steps on an ordinary machine, over a plain array of
bytes laid out by the same table. The system is deterministic given its input.

1. **Single faults, in the simulator.** `simulator.md` says exactly which, and which
   subsets and faults it leaves out: every stored
   byte and label, at every edge and with every subset of a phase's entries having
   already run, and every entry ended after every count of its writes. A kind too large
   to run whole is drawn from at random. It says how a run is judged, by five things. The first three: nothing false is
   recorded, no round is recorded past a reading that was not clear, and the system comes
   back.
2. **The kernel against the simulator.** In QEMU with four harts. After every period,
   every stored thing is held to the simulator's: built for a kernel with nothing wrong
   and for faults of a stored thing changed (`harts.md`, step 10); and what the input
   copies held, over a run, to what the tool typed (`records/briefs/123-handback.md`).
3. **Faults in the real kernel.** The tool beside the machine puts them in through
   QEMU's debugger, which writes any byte at any instant, and readers put them in by
   hand through the same debugger. The kernel holds no code for it. The console on the
   host that was planned for this was not built.
4. **The model check**, for the shapes named above. Not made for this OS.
5. **Independent review**, by readers who put faults in and have seen none of the
   reasoning.

Code is written by Opus agents working red then green, to `standards.md`. Every change is
checked by a fresh reader given the change and nothing else.

### The stages

1. The types, the rules and the simulator, for one scope, with one step: a counter. The
   single-fault run.
2. A kernel on one hart that boots, prints, takes the clock, and runs the period with the
   four observers one after another. All four share one boundary at this stage, and
   statement 20 says that is not enough.
3. Address spaces: observers and steps in user mode, each seeing only what it may.
4. Four harts, two to a side. The comparison with the simulator, round by round. The
   model check of this ring with harts as substrates was not made.
5. Input and output, made exact first. The host console and the faults from the debugger.
6. Programs as scopes, present from boot: the bare ring, the menu, and one program, bonk
   (`programs.md`).
7. Launching and removing programs. Rings that form and let go. Channels and grants.
   Not built: left for a real board.
8. Later: a firmware of our own. A real board. The
   hardware as a scope with a ring of its own, and hardware built to do the
   observing. A larger ring, four members and a coordinator, for two faults at once: Lean statement 89 gives
   the ring of `k` members no gap up to `k` faults a round. What holds this design to one
   fault is its counts for repair and work, five instances, three references and two
   sides, and those would grow with it.

## What nothing watches

- **The processor, and the kernel's instructions while they run.** Each hart has its own
  copy of the kernel's code, so one changed byte is one hart's, and it is found. A hart
  that then executes wrongly can keep a round from being recorded and cannot record one
  alone, is one side of two, and can write only
  what its own page table lets it, while it leaves that table alone, maps nothing more by
  the tables it may write, and asks the firmware for nothing more (`protocol.md`, "One
  hart doing wrong"). The machine has
  memory protection that can be locked until reset and then binds the kernel too. Whether
  it can hold each hart to its own things is not found out in stage 4, and is put off
  until the firmware is ours.
- **A hart's own code and page table** are found when changed and are not put right from
  inside. **Its registers** are checked by nothing. The kernel sets the ones it relies on
  again at every entry. Of what it set it reads back only its table's word, once: the
  routine a hart begins at stops if that is not its own. What it reads at a trap, why it
  was entered and from which mode, the machine wrote.
- **What all four share.** One text of the rules and one compiler: a mistake in a rule is
  in every member and in the simulator. One memory: a single event that changes two
  instances at once defeats the count.
- **What the kernel stands on.** The firmware, the emulator, the host. What the machine
  keeps for itself: cached translations, the interrupt controller, the timer.
- **The clock.** All four harts take their time from one counter. If it stops, every hart
  stops, which is safe and is not seen from inside. If it runs wrongly, periods are the
  wrong length. If its count went back, an old answer would read as this period's:
  answers and votes are dead by their period count and nothing erases them.
- **A hart that stops, or is stuck in the kernel.** No other hart can start it again. No
  work is done until the system is begun again from outside.
- **Beginning.** Whatever fills the instances at boot is looked at by nothing. Boot
  fills them from the image the emulator loads, and nothing of the recorded state
  outlasts a beginning again.
- **What happened.** Nothing keeps a finding, a period that recorded nothing or what
  repair wrote beyond its period. Stage 5 builds no stored record: no step can read an
  answer, so a record that is a part cannot be made by these rules. H0's status row
  shows what its gate read in this period and of the one before, and nothing keeps it
  after (`edge.md`, "What nothing watches here").
- **The edge of the machine.** `edge.md` has input and output exactly, and says what
  nothing watches there and what is not settled. The three logs and the mark of what
  has gone, which this page spoke of, are not built. One hart, H0, holds the one device.
  It drains what was typed into three input copies before the first look, and keys
  drained in a period that records nothing are gone. It sends the status's rows in
  every period, and the value's rows only under a permit with the two sides compared
  first, and nothing remembers what was sent. A typed byte exists
  once until H0 has written two copies, and a row once from its comparison until the
  firmware has read it. H0 doing wrong can hand both sides bytes nobody typed and send
  bytes that are no row.
- **A scope's own rules and steps.** They are taken as written. A step of the kernel's
  that its own rules keep refusing stops all work for good.
- **The person at the console**, who is whoever holds it.

## Decisions

Taken:

1. RISC-V, on QEMU's `virt` machine with four harts.
2. Programs as steps, written in Rust against a few traits.
3. Every step done twice, on two sides that share nothing stored but, since stage 5,
   the three input copies.
4. The simulator first, and a counter as the first step.
5. Each program brings its own ring, which holds what the program knows as healthy for
   itself. The OS checks that ring's coordinator and does not judge the program.
6. The minimal ring everywhere, relying on the tower. Program coordinators watched by all
   the OS members until three can form a ring. Attach before detach.
7. Strict permissions: nothing by default, typed grants from the user, and things no
   grant can express.
8. Opus agents, red then green, to written standards.
9. A record needs every hart's yes, and no hart goes forward but by its own count of four yes votes or to
   join three. Taken from the kit's passes, under the user's leave to hold the structure
   to the model.
10. The first real program is a ball game with two paddles, drawn as text, named bonk. A program's
    screen is a part, a fixed grid of character cells.
11. Closed. The finished OS has no way in from outside but its typed input: no console
    that reads or changes its state, no code that puts a fault in, no path for a
    debugger. Faults are put in from outside the machine, through the emulator, and only
    in testing. The simulator and its console are tools beside the OS, no part of it,
    and get no more work than testing the OS needs. The work goes to leaving no gap in
    the scope.

Open, with no recommendation ready:

- Whether the rules should be written twice, as One Spider's were, so that a mistake in
  one text is not in every member.
- The offsets of the edges, and what a busy host does to them.
- The open points at the end of `protocol.md` and of `programs.md`.
