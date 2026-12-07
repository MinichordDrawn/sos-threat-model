# sos-user

The eleven user programs, the kernel's scope's six and the machine's program's five
(`records/briefs/133`), and what they do as plain functions. `spaces.md`, "A piece runs in
one domain, to its end, and nothing is kept" and "Code and page tables become real": each
owner is its own program, built knowing who it is and handed nothing, and a user program
is code and nothing else. The programs are built and measured here. Boot's build,
`sos-boot`'s, builds them as `cargo user` does, or for the unoptimised build `cargo
user-dev`, and its link puts each in its domain's code
pages, so boot as loaded has them all. The kernel enters every owner's piece in user mode, in
its owner's domain, so every step, every look and every member's step 4 of repair is run
by its program here, and the kernel runs none of them.

## The library

`src/lib.rs` holds what can be a plain function, built for the host and the machine
alike, and tested on the host.

- `mine`: which piece is an observer's now. For a seat and one reading of the counter, the
  piece in that observer's domain of the entry its hart runs in the slice the reading
  names, with the reading's period: a `Mine`, which only `mine` makes. None in period 0,
  none in a slice in which its hart runs no entry, the in and the out slice on H1 to H3
  among them, none where the entry has no piece of its, H0's drain and send among them. The slice and the period are `sos_clock`'s, and what the hart
  runs in the slice is the clock's slice's by `period`'s one function, as the kernel's
  are. So in a look's slice the four observers are each given their own look at once. A
  step is not asked: it has one thing to do and reads no clock. `program_mine` does the same
  for a piece of the machine's program's entries, a `ProgramMine`, which holds a
  `ProgramObserverPiece`: in a slice of two halves, the program's first look on a member's
  hart, the reading's half says which (`records/briefs/135`).
- `run`: running it. `observe` runs an observer's own piece by `period::run_observer`, or
  nothing: a `Mine` holds an `ObserverPiece`, which has no value for a kernel's or a step's
  piece, so an observer's image holds none of their code (`records/briefs/105`, where the
  grown part's step would have taken each observer's image past its sixteen code pages in
  the unoptimised build). `step` runs a doing's step by `period::run_step`, with no period:
  the step of the kernel's part reads its stage's period and the three input copies too,
  which its page table maps to read. Both run over the store of `sos_pages`, over any
  `Pages`. What the piece did is dropped. An OS member's `observe` runs its piece for the
  machine's program after its own, by `period::program::run_program_observer`, which runs
  no kernel's and no step's piece of the program either.
- `ending`: how a piece ends. `Ending::Done` is the one call; `Ending::Fault` is one
  instruction that is not one. A piece that ran to its end is done, whether or not its
  entry goes on; a piece the store or `period` stopped is a fault, so a step that was
  stopped has not said it is done.
- `program`: who a program is, `Program::Observer(seat)` or `Program::Step(step, side)`,
  or a piece of the machine's program, `Program::ProgramObserver(seat)` or
  `Program::ProgramStep`, and its whole work, `Program::run`, with the read of the counter
  handed in: an observer calls it once, a step never. An OS member's program also runs its
  entry for the program, where `mine` gives it one; a program's observer runs its piece by
  `period::program`, and the program's step by `period::program::run_program_step`. The
  machine's period gives each its piece in the slices `records/briefs/135` places: the
  program's first look, in its second half for a program member's look and in its first for
  an OS member's entry for the program; the program's work for the step; the program's
  second look; and an OS member's repair slice, where it runs its step 4 and then its
  references of the program's things in one entry.
- `layout`: where a user domain's code and stack lie, from `parts`, and the numbers the
  linker script is given.

The tests hold, on the host, that at every reading of a period, and at the first and last
reading of each slice of period 0 and of the counter's last whole period, each observer is
given the piece `harts.md`'s table of slices gives it, written out in the tests, and
nothing elsewhere; that three periods run entry by entry, each observer asked at the first
reading of its entry's slice and running what it gives, with the steps run by
their programs and the kernel's pieces by `period`, leave the tests' pages byte for byte as
`period` alone leaves them, clean and with any one name spoiled before any phase; that an
observer asked in a slice not its own writes nothing and calls; that a step program never
reads the counter; that a piece the store stops ends as a fault; and that periods with the
machine's program, run slice by slice and hart by hart as the machine runs them, each user
piece by the user program of its domain asked at a reading of its slice or its half, leave
the pages as `period` and `period::program` leave them run entry by entry
(`src/run/walked.rs`, `records/briefs/135`). The tests' memory is
booted as the kernel boots it, by `booted`: each real thing a byte of its own, every name
`OnePage` gives from `at_boot`, and each real thing copied to its references. The tests take the
pages' double from `sos-pages` by its feature `fake`, turned on in `[dev-dependencies]`.

## The programs

`src/bin/` has the eleven: `coordinator`, `member-0`, `member-1`, `member-2`, `step-a` and
`step-b`, and the program's `program-step`, `program-coordinator`, `program-member-0`,
`program-member-1` and `program-member-2`. Each is a few lines: on the machine, its `PROGRAM` and the machine half, which it
includes by its path; on the host, an empty `main`.

What is the machine's alone is in `src/machine/`, built only for the machine, when
`build.rs` sets the `machine` cfg: `entry`, the first instructions, `_start`, at the first
address of the image, which set the stack from `parts` and call `begin`; `counter`, the read
of the counter; `memory`, the program's pages through the table's region, the `Pages` the
store runs over; `end`, the call and the instruction that is not one; and `panic`, which
ends the piece as a fault. The reach is `write`'s `Shared` for each of the table's region's
stretches, one for each block that holds places: block 0's, the harts' kernels' page tables
past boot's pages; block 1's; each hart's, its kernel's code and stack and the code and
page tables of the user domains and the program's pieces it enters; and the program's
blocks 12 and 13 (`harts.md`, "A stray write, on four harts"; `records/briefs/73`, `80`,
`83` and `133`), made
by the module's one `unsafe` block, which says where the pages lie, held as `pages`'
`Stretches`, which alone makes where a place lies, and it holds no reference into them. It gives where a place lies to read, to write, and both at once for a copy, as an
`Apart` of `pages`, which is made only for two places that do not meet. Every load and store
is `write`'s: a small thing copied out twice onto the program's stack, a member's
comparisons of every real thing, each domain's code and page table, the four harts'
kernels' among them, made where they lie in the table's region, and its step 4's copy of a reference back
made where both lie, so nothing of a thing is on its stack. `begin` runs `PROGRAM` over the pages and ends the piece as its
work says. This is one of the five crates that may hold `unsafe`, with `machine`, `boot`,
`hart-kernels` and `write` (`standards.md`), and its lint table, in `Cargo.toml`, is
theirs: the workspace's lints with `unsafe` allowed, and two more that hold every `unsafe`
block to a comment and to one unsafe thing.

## How they are built

    cargo user

builds the eleven for `riscv64imac-unknown-none-elf` by the workspace's profile `user`: small,
with the checks of arithmetic kept, the whole program optimised as one unit. That is the
build the optimised kernel lays. `cargo user-dev` builds them by `user-dev`, the same with
debug assertions on, into `user-dev/`, for the unoptimised kernel: debug assertions choose
the clock a program takes its time from, `sos_clock::THIS_BUILD`, so a build's programs and
its kernels run by one clock (`records/briefs/87`). `build.rs` links
each by itself by `user.ld`, with the numbers it writes from `src/layout.rs` and `parts`,
into one ELF file, `target/riscv64imac-unknown-none-elf/user/<program>`, whose loaded bytes,
laid by boot's build as a flat file from the first, begin with the image's first byte, at
the one address every user domain's code runs from. The file carries the lengths of the
program's clock as symbols, made in the machine half (`src/machine/carried.rs`) by the
clock's `carry!` and asked for by name in the script, from the library's `carried`; boot's
build holds them to boot's own (`records/briefs/103`, decided 4). The steps' code reads no
clock, so their bytes are the same whatever the period; they carry the lengths all the same.
The link
fails if the first instructions are not at that address, if the image is longer than a
user domain's code pages, if there is any data the program writes, initialised or not, or
on any section the script does not place.

Measured on the build of brief 87, each observer's image is 12 of its 16 pages (48,648
bytes the coordinator's, 48,672 each member's) and each step's 3 (10,281 and 10,297 bytes)
by `user`, and by `user-dev` 13 pages (50,672 and 50,688) and 3 (10,385 and 10,401).
The deepest an observer's stack could go, by the frames along the deepest path of calls
read from the image itself, was 15,664 bytes, too near the 16,384 a user domain's stack
then had (the hand-back of brief 22 gives the numbers and how they were got), so a user
domain's stack is now eight pages, 32,768 bytes. Run by hand on the emulator with the
stack filled with a pattern first (brief 23), the deepest a step went was 1,224 bytes, an
observer's look 15,544, and a member's step 4 15,688.
