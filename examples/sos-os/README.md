# A Self-Observing Operating System: SOS OS

The kit in this repository audits a system against a model of self-observing systems. The
model holds that where an unnoticed failure would be catastrophic, everything that matters
has to be observed, by a ring of observers that watch each other, with the work stopped on
any detected fault. One Spider and One Agent, the examples beside this one, are systems
built on the model: a game in one program, and a tower of processes round a language model
in one container. Each stands on an operating system that is outside its scope.

This one is an operating system: a small one, built as a proof of concept, in which nothing
runs unwatched. Stored state is checked before any work is done, and the work's results after it.
Work is recorded only when every check came back clear. Anything found wrong stops the work,
is put right from the copies that still agree, and the work then goes on.

It runs on four processor cores, in an emulator: a program that imitates the machine on an
ordinary computer. It boots to a menu with one program on it, a ball game called bonk, and
runs until `exit` is chosen. Under that small surface each core has a kernel of its own,
every observer and every step of work runs in an address space of its own, and beside the
values the work makes, the observers check every kernel's and every program's code in every
period. bonk gives a person something to play. What is watched most closely is under it: the
system's own value, with what was typed and what is shown in it, and the code.

There is no backdoor. The examples beside this one each have one, through which a person puts
a fault in by hand and watches what becomes of it, because that is what they are for. This
one is closed, on purpose. The OS has no way in from outside but its typed input: no console
into it, no code that puts a fault in, and no path for a debugger. A program gets nothing by
default. The one grant there is, the lower part of the screen and the keys, is given by the
person choosing the program from the menu, and ends when they leave it. Faults are put in
from outside the machine instead, by tools beside it that are no part of the OS: a simulator
that runs the same rules, with a console of its own, and a tool that reads and writes the
emulated machine's memory through the emulator. The OS holds no code for either.

![The screen of SOS OS, white text on black, twenty-four rows. The top six rows are the system's own: the status of period 1127 with bonk on the lower screen in its round 1089, a permit for round 1126 with the sides agreeing, all yes for round 1125, an empty row, the counter at 1126, and 452 bytes typed with the last thirty-two of them. Below them is bonk: a line with the score, left 1 and right 0, and first to 9 wins; a court between two walls, with the ball near the top, the right paddle of three cells high on the right and the left paddle lower on the left; and a line with the keys.](sos-os.png)

The picture is the screen in the 1,127th period of one run. The top six rows are the
system's own, and no program can write them. They report on the checks: in this period all
four observers found nothing wrong and the work was allowed, the two sides hold the same
copy of round 1,126, and all four cores voted yes in the period before. The sixth row says
that 452 keys have been typed, and shows the last thirty-two. Below them is bonk, in its
round 1,089: the left side has a point, the two paddles stand where their players left
them, and the ball is the `\` near the top of the court.

## The result

One fault at a time is never recorded as true. A fault is one stored thing changed by
anything but the system's own work, one piece of work that ends early, one core slow for a
period, or one core that stops for good. The system then comes back to a state where every
copy agrees and rounds are recorded again, but for two faults that end in no work, by
design: a core that stops, and a changed byte of a core's own kernel code or page table.

One at a time means that after a fault lands, no other lands until a first look made after
it has found nothing and a round has been recorded from that look. A second fault before then
is outside it, and so is everything under "Where it ends".

For a program the claim is that nothing of it reaches outside it, that no fault in it changes
what the system records or when, that its work is done only on a clear look, and that its
rows are sent only at its own places on the screen.

This is tested: in a simulator that runs the same rules, by runs of single faults of every
kind the claim names, and on the emulated machine, which a tool holds to the simulator after
every period. Nothing about this OS is proved, and no model check of it was made. The model
has both, of its own, and the examples beside this one each have a Lean proof about a model
of theirs. This one has neither, on purpose: what is claimed here rests on what was run.
"What is established" says which claim rests on what.

## How safe it is

Within the scope, at any moment the system is in one of three conditions.

1. **Working as designed.** Every round was looked at by all four observers before it was
   worked, and checked after, and all four cores recorded it together.
2. **Not recording.** Something was found. No round is recorded, the writer of whatever was
   wrong puts its own copy right from the others, and the same round is tried again from the
   same recorded state. There is no halted flag to set or clear: work needs four clear
   answers every period, so the system never goes back to work unobserved, and goes back by
   itself once what was found is put right.
3. **Stopped.** A core has stopped, or a byte of a core's own kernel code or page table has
   changed. No round after the one in hand is recorded, nothing false is, and only beginning
   again from outside starts it. Or something outside the scope stopped it: the machine, or
   the emulator.

With one fault at a time there is no fourth condition, in which a round is recorded past a
reading that was not clear. Railway signals, air brakes and reactor control rods are built
for the same property, and One Spider's page sets them side by side. The comparison is of
structure, not of assurance.

## Overview

### Why an operating system

Every other program stands on the operating system, so a fault it does not notice is a
fault under everything. The foundation should be the part that watches itself most closely.

It is also a good place to try the model, because here the designer makes the rules. There is
no existing behaviour to fit round. So the system is shaped to make the checks easy: fixed
sizes, explicit types, one writer for every stored thing, and comparisons of bytes in place
of procedures. Where a problem can be removed by structure, it is removed by structure, and a
check is kept for what is left.

### A picture of it

The Eye of Sauron, from *The Lord of the Rings*, is called the Lidless Eye because
it never closes. Its purpose is a ring's purpose here: to see everything that
matters, all the time, and to act the moment something is off. An eye is itself a
ring, and Tolkien's is rimmed with fire, round a black pupil. Here the observers
together form the eye. If one of them were missing, the eye would have a blind spot.

Sauron's Eye had one, because it was a single watcher and could look only one way.
While it was turned on the army at his gate, the Ring was carried across his own
land to the one place it could be unmade. His tower's foundations are said to have
been made with that Ring's power, and they fell with it: the thing under everything
was the thing nobody was watching.

The One Ring was made for watching too: while its maker wore it, he could see
everything done with the other rings. But nothing watched it. It made its wearer
unseen, and its maker had put so much of his own power into that one thing that
when it was unmade, so was he.

Here the rings chain together: a program's ring stands under the ring the four
harts carry. The rings chained together are the one ring, observing itself.
Nothing in it goes unseen, and no one part of it holds what the rest cannot do
without: every value the system itself keeps is kept five times, and no single
copy decides anything.

So here nothing watches alone, every watcher is watched by the others, and the
foundation is watched most closely of all.

### The ring

The machine has four processor cores, called harts. Together they carry one ring:
three harts each carry a member of it, and the fourth carries the coordinator. The harts are
in two sides of two, and the sides share nothing stored but the three copies of what was
typed.

- **Every value the system's own work makes is kept five times.** Once on each side, and once
  with each member. No single copy decides anything.
- **Every step of that work is done twice**, once on each side, and the two results must be
  the same bytes. A fault in what one side reads is not worked on by both alike: either the
  two results differ and nothing is recorded, or they agree and the record is what it would
  have been with no fault.
- **The members and the coordinator** are the observers. A member holds a copy of every value
  and a full copy of every piece of code, and checks the two sides and the member before it
  in the cycle. The coordinator is generic code that holds nothing: it compares the two sides
  and each member's copies. Each member checks the coordinator's code.
- **Time is cut into periods**, and every period goes the same way:

| Phase | What happens |
| --- | --- |
| First look | Each observer compares the copies it can see and writes an answer for every hart: clear, or what it found. |
| Gate | A hart may work only if all four answers it holds are clear. |
| Work | Each side does the step and leaves a result. |
| Second look | Each observer compares the two results, and each member holds them to the value before. |
| Vote | A hart votes yes only if all eight answers it read were clear. |
| Record | A hart moves to the next round only on four yes votes, or to join three harts that did. |
| Repair | Each writer puts its own copies right from what the others agree on. |

One reading that is not clear stops the record on every hart. A period that records nothing
is followed by one that tries the same round again from the same recorded state.

The gate is the model's check before any work, made by each hart for itself. Its leave to
work, the permit, is a type that only the gate can make and that is never stored, and the
code that starts a step takes one, so that code cannot be called without the gate's leave.
`protocol.md` has every rule exactly, and `design.md` the reasons for the shape.

### The eight properties

The model asks eight things of a system's observers. This is how each is met here.

| Id | Property | What must be true | How it is met here |
| --- | --- | --- | --- |
| P1 | Liveness signal | an observer's silence triggers a response | An observer's answer for the period is its signal. Every hart reads all four for itself, and one that is missing, or of another period, is no permit and no yes vote. |
| P2 | Shared substrate | work cannot run where its observer cannot | An observer and the work on its hart share the hart. A hart that fails takes both, and the missing answer stops the rest. |
| P3 | State check | a state that goes bad without a sign is seen | Every copy of the system's own value, every round number, and every kernel's and program's code and page table, every period, by the members. A program's own value is looked at as deeply as its ring chooses, and of bonk's only the labels. |
| P4 | Propagation | one detection stops the whole system | Every hart reads all four answers of every ring that covers its work, and a record needs every hart's yes. One finding stops the record on every hart. A finding about a program stops that program alone. |
| P5 | No single-step removal | there is no sanctioned way to stop an observer checking | Nothing turns an observer or a check off. A step starts only with a permit. Faults are put in only from outside the machine. |
| P6 | Out-of-boundary signal | an observer's loss is seen from somewhere that survives it | An observer's loss is seen from the other three harts. The loss of the whole machine is seen only from outside it. |
| P7 | Automatic enrolment | nothing exists unobserved | Every stored thing is in one table or the short list under it, and the memory map is made from the two: memory in neither is not mapped. A program cannot be written without its ring. |
| P8 | Immediate response | the response has no window, and outpaces the fault | The look comes before the work in every period, and one finding stops the work it covers in that period. |

P5 and P7 are met by how the system is built. The other six are tested by faults. The
model's Lean proof covers a ring of three members and a coordinator, and this wiring has what
that ring has: every signal and finding reaches every hart, each member is checked by the
next and by the coordinator, the coordinator by all three, and any one finding or silence
stops the record. That is a reading, not a proof.

### Kernels, address spaces and code

**Each hart has a kernel of its own**, the code that runs with powers no program has, and it
can write only its own hart's things. Every observer and every step runs in user mode,
the processor's least powerful mode, in an address space of its own: its page table, the
table by which the processor decides what memory a program may reach, names the only pages it
may read or write. A kernel keeps nothing in its head between one piece of work and the next:
it begins each from what is stored, so a piece that was cut short or went wrong leaves
nothing behind but what the next look can see.

**Code is watched as values are.** The members keep a copy of every program's code and page
table, and of every kernel's, and compare the real thing with it at every first look. A
changed program is not entered, and repair copies it back. A changed byte of a kernel's own
code is found and not put right, since the one that would write it is the one that is
damaged, and then no work is done.

**A period is fourteen slices of fixed length**, one for each kind of work, and four of them
for repair, a hart at a time. Work that has not finished when its slice ends is cut off and
does not count, but for the two short pieces at the device, which begin only in the first half
of their slice. `spaces.md` has the address spaces, and `harts.md` the four harts.

### Keys and the screen

**What is typed and what is shown go through the same checks.** One hart, H0, holds the one
device a person types at and reads. It asks for what was typed once a period and writes it
into three stored copies, and the step takes what two of the three agree on. The same hart
sends the screen. The rows that report on the checks are sent in every period, and the rows
of a value only under a permit, with the two sides' copies agreeing, and only of a round that
a later first look has found clear. So the screen is one period behind what is recorded, on
purpose. Nothing remembers what was sent: every row is sent again within a few periods.
`edge.md` has the keys and the screen, and what is claimed of them.

### Programs, and bonk

**A program stands in a ring of its own**, of the same shape: three members and a
coordinator, one on each hart. How deeply a ring looks is its program's choice. A bare ring
watches the program's round numbers and the labels of its value, and no more. The
system's own members watch the program's code and page tables. The kernel is the only writer
of the program's value between its steps. And the step is started only on a clear look, while
the program is the one shown. The value itself is kept once and made once: a wrong byte in it
is a glitch in the game, and it stays in the game. A ring is made deeper by giving its
members rules, a second side or copies of their own, with no change to its shape.

**bonk** is for two people at one keyboard, or one person playing both sides: a ball, two
paddles of three cells, and a court of seventy-six columns and sixteen rows. The left
paddle moves on `w` and `s`, the right on `o` and `l`. The ball moves one cell a period, and
where it meets a paddle decides its way: the top cell sends it up, the bottom cell down, and
the middle keeps the way it had. Nothing in it is chance. A game is to nine, and `n` begins a
new one. Its ring is the barest there is, on purpose: nobody needs a ball game kept five
times. `programs.md` has programs, the menu and bonk.

## The scope

Everything on this page is claimed inside a scope. This section is the whole of what the page
says about it: what is inside, where it ends, and how it could be moved.

| The scope | What it is |
| --- | --- |
| Inside | One machine of four harts: the four kernels, the system's ring and its value, what was typed once it is in the three copies, what is sent, and one program in its own ring. |
| Held inside | One fault at a time: never recorded as true, and put right, but for the two that end in no work. |
| Outside | The hardware, the firmware and the emulator; the device and the person at it; the build; a hart whose own kernel does wrong; more than one fault at a time. |

### What is inside

- **One system.** The kernels, the observers, the steps and the program begin at boot and end
  when the machine stops. The system's ring and the program's share their four harts.
- **No state at rest.** Nothing is written to disk. Boot fills every stored thing from the
  image the emulator loads, and nothing of what was recorded outlasts a beginning again. What
  boot fills them with is looked at by nothing.

### Where it ends

- **Outward: the loss of the machine.** If the machine stops, or the emulator does, nothing
  wrong is done, because nothing is done, but nothing inside sees it. A hart that stops, or is
  stuck in its kernel, stops all recording, and no other hart can start it again: only
  beginning again from outside does.
- **Downward: the hardware**, which "The hardware scope" below has.
- **Inward: what is left unwatched.** A hart whose own kernel does wrong is bounded by the
  other three and cannot record alone, but nothing holds it while it runs. A hart's registers
  are checked by nothing. All four harts take their time from one counter: if it runs wrongly
  periods are the wrong length, and if it went back an old answer would read as this
  period's. One mistake in the one text of the rules, or in the one compiler, is in every
  member and in the simulator. H0 holds the device, and doing wrong it could hand both sides
  bytes nobody typed. Nothing keeps a record of what was found. And a step of the kernel's
  that its own rules keep refusing stops all work for good. `design.md` lists everything
  nothing watches.

### The hardware scope

SOS OS is one scope of the model: software, watching what software stores. Under it is
another scope, the hardware: the processor, the memory, the clock, the firmware, and the one
device a person types at and reads. The firmware is the code the machine starts in, below the
kernels. This design does not watch that scope, and says so wherever it leans on it.

By the model, the hardware needs a ring of its own.

- **The device is a trust boundary of its own.** A ring for it is three devices carrying the
  one typed line, each read by its own hart, and compared before a byte is taken. With one
  device, as here, that ring has one member.
- **The processor and the memory.** Safety hardware already builds this shape: processors run
  in step and compared, memory kept three times with a voter.
- **An observer built as hardware is still an observer**, and is itself to be observed. So it
  too is three and a coordinator, and not one.

Hardware built to do the observing would also make a period much shorter. A period is mostly
observers comparing copies, which a circuit can do all the time, beside the processor and at
no cost to it.

### How it could be moved

None of these edges is fixed. Each is where this example stops, and none of what follows is
built.

- **More faults at once: a larger ring.** Four members and a coordinator, for two faults at
  once. What holds this design to one fault is its counts for repair and work, five copies,
  three references and two sides, and those would grow with it.
- **A mistake in the rules: the rules written twice**, as One Spider's are, so that a mistake
  in one text is not in every member. That is an open decision.
- **Programs that come and go.** Starting and stopping programs, channels between them, and
  typed grants that only the person at the keyboard can give. Here the one program is there
  from boot, and leaving it pauses it. The rest is left for when there is a real board to
  work on.
- **The hardware: a real board**, a firmware of its own, and the hardware as a scope with a
  ring of its own. The machine has memory protection that can be locked until reset, and
  whether it could hold each hart to its own things waits until the firmware is its own.

Each is the same structure again: observers that watch each other, a check before the work,
and no work recorded past a fault.

## What is here

```
README.md            this page
sos-os.png           the picture on it
design.md            the big picture, the decisions, what nothing watches
protocol.md          one scope exactly: what is stored, one period, every single fault
simulator.md         which single faults the simulator tries, and how a run is judged
spaces.md            address spaces: domains, pieces, pages and addresses
harts.md             a kernel for each hart, how a hart begins, one period on four harts
edge.md              typed input and a screen at the one device, and what is claimed of
                     them
programs.md          a program, the bare ring it stands in, the menu and bonk
standards.md         how the code is written and checked
checks.md            the particulars of the checks
Cargo.toml           the workspace. Nothing outside it is a dependency
Cargo.lock
rust-toolchain.toml  the Rust it is built with
.cargo/config.toml   the commands, `cargo kernel` and `cargo console` among them, and how
                     the emulator is started
types/               the types of the design
rules/               the looks, the gate, the vote, the record and the repair, as pure
                     functions
parts/               the table of stored things, the memory map, the system's own value,
                     the menu, the screen, and bonk
period/              one period, piece by piece, over any store: one text for the
                     simulator and the kernel
clock/               where a reading of the counter is in time, and how long each kind of
                     slice is, from measurement
pages/               a stored thing's place in its page, and the one way to read and
                     write it
write/               the one routine every write of the machine goes through, so that a
                     write cut short leaves a known shape
kernel/              what every kernel shares, as plain logic tested on an ordinary computer
machine/             what boot and the four kernels both need of the machine
boot/                the program `cargo kernel` runs: it fills memory, builds every page
                     table, checks that every kernel and program is in its place, and
                     starts the harts
hart-kernels/        the four kernels, one for each hart
user/                the eleven programs that run in user mode: the system's six and
                     bonk's five
sim/                 the simulator, and the fault runs
console/             the console on the simulator
against/             the kernel held to the simulator, and the measure of a period
```

The kernel calls the same `types`, `rules`, `parts` and `period` the simulator does, so a
rule is written once. Only `machine`, `boot`, `hart-kernels`, `write` and `user` may hold
`unsafe` code. Each folder has a `README.md` of its own. The pages and the code's comments
cite files under `records/` in places: those are the working notes each part was built from
and checked by, and they are not published with this example.

## Running it

You need Rust, its target for the machine, and QEMU's `qemu-system-riscv64` on the path. From
the top of the repository:

```
rustup target add riscv64imac-unknown-none-elf
cargo kernel
```

Built with Rust 1.98.1, which `rust-toolchain.toml` names. The emulator runs four harts. The
firmware starts one of them, a different one from run to run. That hart boots, starts the
other three, and goes to its own kernel. Boot's lines flash by, the screen is cleared, and
from then on it is updated in place, once a period. The menu, in the third period of a
run:

```
status of period 00000000000000000003 lower: menu
permit for 00000000000000000002, sides agree
before: all yes for 00000000000000000001

value: counter 00000000000000000002
value: typed 00000000000000000000 last ................................ end no
SOS OS

> bonk <
> exit
```

`w` and `s` move the menu's mark, and space or Enter chooses. Choosing `exit` ends the run,
and so does Ctrl-D typed at the menu. Choosing `bonk` gives it the lower screen and the keys.
Ctrl-D in bonk brings the menu back and pauses the game where it is.

The first of the six rows gives the period and who has the lower screen. The second says
whether there is a permit and for which round, and whether the two sides' copies of that
round agreed. The third is what was read of the period before: here, that all four harts
voted yes. The fourth is empty unless a vote was not yes, and then says what the second looks
found. The fifth and sixth are the system's own value: a counter of rounds, and how many
bytes were ever typed, with the last thirty-two of them. With no permit the second row says
whose answer kept one from being made, and no value is sent.

Where the system has stopped, no key ends the run: Ctrl-A and then x leaves the emulator.
`cargo kernel-dev` runs the unoptimised build, which is slow on an emulator.
`kernel/README.md` and `boot/README.md` have more.

**If the game feels slow**, that is the cautious default: about two periods a second, so the
ball takes over half a minute to cross the court. A build can be faster, by `SOS_PERIOD`,
which "How fast it runs" explains:

```
SOS_PERIOD=fast cargo kernel                  # a POSIX shell
$env:SOS_PERIOD = "fast"; cargo kernel        # PowerShell
```

**The simulator** runs the same rules with no emulator, and has a console to drive it by
hand. It is a tool beside the OS, and what it changes is the simulator's memory, not the
machine's:

```
cargo console
```

Then:

```
period
poke counter.A.1.bytes 0 ff
period
period
```

The first period is a clean one. The poke changes one byte of one copy by hand. In the next
period all four observers find it, no work is done, every hart votes no, and the writer of
that copy puts it back. The period after records the round. `help` lists the other commands,
and `console/README.md` has more.

To put faults in by the thousand and have each run judged:

```
cargo run --release -p sos-sim --bin faults
cargo run --release -p sos-sim --bin faults stored
```

The first prints every kind of fault and how many there are. The second runs one kind for
about a minute, from a seed it prints first, and reports every fault that did not pass.
`faults-counter` does the same for the system with a program. `simulator.md` says which faults
are tried and how a run is judged. To hold the kernel to the simulator on the emulated
machine, run `cargo run --release -p sos-against -- kernel 6`, and see `against/README.md`.

## How fast it runs

All of this is on an emulator, QEMU 11.1.0. The figures were measured on an idle server: an
AMD Ryzen 7 7700X, 8 cores, with 61 GB of memory, under Ubuntu 24.04, the emulator held to
three cores' worth of time. Each run was thirteen periods, typed by a script that chooses
bonk, plays it, leaves it and ends by `exit`.

| Build | `SOS_PERIOD` | One period | Runs that recorded every period | bonk's round moved, from one period to the next |
| --- | --- | --- | --- | --- |
| optimised | `fast` | 143 thousandths of a second, seven a second | 300 of 300, after the first period a hart ran | 1,799 times of 1,800 |
| optimised | unset, `cautious` | 450 thousandths of a second | 100 of 100 | 600 of 600 |
| unoptimised | unset, `cautious` | 1,313 thousandths of a second | 100 of 100 | 600 of 600 |

No run sent a byte that was not a row of the screen, or a row that was wrong.

**A period has to be longer than its work.** A slice is made longer than its work should
need, and the time left empty on purpose is the margin. Measured on the same server, the
longest each kind of work was seen to take after a hart's first period comes to about 73
thousandths of a second for a whole period of the optimised build. So about half of a `fast`
period is margin, and five sixths of a `cautious` one. One `fast` slice has none: the repair's
is shorter than the longest repair seen, one of 3,000, and what a repair cut short does when
there is something to put right has not been measured at that preset.

**A hart's first period is the slow one.** There the emulator runs each piece of code for the
first time, which takes it several times as long for some kinds of work. The `cautious`
lengths are sized for that: the longest a kind's work was seen to take and the latest its
timer was seen to fire, added and doubled. The `fast` lengths are not sized for it: they are
the ones that held best in six trials on the server, and they give the first period up. In
296 of the 300 runs in the table the first period a hart ran recorded nothing, and in one
run bonk stood still for a period, the first after it was chosen. Neither shows anything
false: the next period goes on from the same round.

**On your own machine, expect it slower.** The `cautious` lengths were set on a slower
machine than the server, a Windows PC with an AMD Ryzen 7 5800X, so that every period records
there too. `fast` was measured on the server alone, and on a slower machine it may lose
periods: a lost period records nothing, and the game stands still for it. Nothing has been
run on a real board, and an emulator's timing says nothing of how fast one would be.

**The period is an argument of the build.** `SOS_PERIOD` is the name of a preset, `cautious`
or `fast`, or a whole number of thousandths of a second, four at the least, which scales the
cautious lengths.
Anything else does not build. The build is outside the ring, so the argument is not fenced: a
period too short for the machine stops safely, with work running past its slices and nothing
recorded. `clock/README.md` has the measure and every length.

## The checks

`checks.md` has the particulars of each.

- **The fault runs in the simulator.** The simulator has two fault runs: one of the system
  alone, and one of the system with a program beside it, a counter in a bare ring. Each tries
  its small kinds of fault whole and draws from its large kinds at random, a different draw
  each time it is run, and judges every run by the claims. The first lists about 1.2
  billion single faults and the second about 14.4 billion. In one run of each on the code as
  it stands, on the server named under "How fast it runs", about 1.4 million and 2.2 million
  runs were made, of one fault each, and every one passed. About 91,000 of them were ended by
  `exit` before the system could be seen to come back, and passed on every rule that could be
  judged. That is evidence and not proof: fewer than one fault in eight hundred of the first
  list has been tried, and fewer than one in six thousand of the second.
- **The kernel held to the simulator.** On the emulated machine itself, a tool beside it put
  in a hundred faults, one a run, and held every stored thing to the simulator's after every
  period: all hundred agreed. It also holds every row the machine sends to what the
  simulator sends.
- **Runs on the server.** The 500 runs in the table under "How fast it runs", each typed to
  its end.
- **Fresh readers.** Nearly every step of the build was read by a fresh reader who had seen
  none of the builder's reasoning, and who broke a copy of the code on purpose to see whether
  the tests would notice. Most also ran it and put faults in by hand. The readers of
  programs and bonk broke the code in 133 ways. The tests failed for 116 of them, and tests
  for the other 17 were added.
- **Readers of the design.** Every design page went through several fresh reviews, and each
  draft answers what the review before it found. The first two of `design.md` each found a
  fault the draft recorded as true.
- **The kit.** The first two passes of this repository's kit were run on an earlier draft of
  the design. They scored four gaps. Three came from a round recorded on three votes of four,
  and from harts going forward two and two, and are closed: a record now needs every hart's
  yes. The fourth is a hart whose own kernel does wrong, which is outside the claim.
- **Tests.** The code is written test first: each test is seen to fail before the code
  exists. Every change must pass the four commands `standards.md` gives, and the kernel is then
  run in the emulator in both its builds.
- **The builders.** The code was written by Claude Opus agents working to written standards,
  and read by fresh ones. The design, the briefs they worked from and these pages were made
  with Claude Fable. A mistake that all of them make consistently would pass.

## What is established

- **Tested whole, kind by kind, in the simulator.** The kinds of single fault that are run
  whole: every fault of the kind was tried, and none got a false value recorded, or kept the
  system from coming back but where it ends in no work by design. In the run with a program,
  none broke any of the program's claims.
- **Tested by random draws, in the simulator.** The kinds too large to run whole were drawn
  from, and every fault drawn passed: what share was tried is under "The checks".
- **Tested on the emulated machine.** A hundred faults put into the running kernel from
  outside it, with every stored thing equal to the simulator's after every period; and the
  runs of the table, with no wrong byte sent.
- **Measured.** How long each kind of work takes on the emulator, and so the margin in a
  period: the sum of the longest work seen, against the length of the period.
- **Reviewed.** The code, by fresh readers who broke it on purpose and put faults in by hand,
  all of it but the tool's mode that measures a period; and each design page, by fresh
  reviewers.
- **Argued.** That the wiring has what the model's ring has. How each of the eight properties
  is met, and that P5 and P7 hold by how the system is built. What bounds a hart whose own
  kernel does wrong.

## What is not established

- **Anything proved.** The model has a model check and Lean statements of its own. Those are
  about the model. Nothing about this OS is proved in Lean, and no model check of it was
  made.
- **Every single fault tried.** The larger kinds are drawn from, and a run that passes says
  that no fault tried got through. It does not say none can.
- **Two faults at once.** They are outside the claim. Two wrong copies of five that a first
  look meets are found and not put right. Two faults that land alike after the look, one on
  each side, can record a false value, and one run by hand did.
- **A hart whose own kernel does wrong.** It is bounded by the other three and cannot record
  alone, but nothing holds it while it runs, and the simulator does not try it.
- **A program that runs right code wrongly.** The kernel will not enter a program whose code
  or page table is changed, so the one way a program can do wrong from one fault is a change
  that lands while it runs. The simulator tries that, and no fault of its run records
  anything false. A program that does wrong with its code unchanged, the hart running it
  wrongly, is not tried.
- **That bonk's own value is right.** Its ring is bare. Nobody needs a ball game kept five
  times.
- **The processor, the clock and the firmware.** They are below what this design can watch.
  "The hardware scope" says what would watch them.
- **That every test would notice.** Tests were added for every break the readers found that
  the tests missed, but the readers broke the code only in the ways they thought of.
- **Any other machine, or a board.** Everything on this page was run in the emulator or the
  simulator, on the two machines named. Nothing has been run on a real board.

`design.md` lists everything nothing watches, and `protocol.md` ends with what is not settled.

## Licence

The documents and the picture in this folder are under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), and the operating system, its
simulator, its tools and its tests under the MIT licence. See `LICENSE`, at the top of this
repository.
