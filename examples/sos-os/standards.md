# SOS OS: standards for building it

For whoever writes code here. Read `design.md` and `protocol.md` first. This page says how
the work is done. Those two say what is built.

The structure of this system is strict so that its logic can stay straightforward. Keep it
that way: when something is hard to write, look for the structure that makes it easy
before writing a procedure for it.

## Small steps

- Build one stage of the order in `design.md` at a time, and nothing beyond it.
- Make the smallest change that does the next thing. A change does one thing.
- If the design is wrong, unclear or silent on something you need, stop and say so. Do not
  quietly change the design to fit the code or the code to fit a guess.

## Red, then green

Every piece of behaviour is written test first.

1. Write the test. Its name says what must be true.
2. Run it and see it fail, for the reason you expect. A test that fails for another
   reason, or does not compile for an unrelated one, is not red yet.
3. Write the least code that makes it pass.
4. Run it and see it pass, with every other test.
5. Hand back both runs: the failing output and the passing output.

A rule that finds a fault gets a test that puts that fault in and is seen to go unfound
before the rule exists. A fix gets a test that fails without it.

Tests are hermetic. They touch nothing outside the build folder: no network, no files
elsewhere, no other program on the machine.

## Structure before procedure

- **Make the wrong thing impossible to write** before writing a check for it. A type with
  no value for it, a function that cannot be called without its token, memory that is not
  mapped.
- **Spend storage to save steps.** A second copy, a second buffer, a value kept once for
  each reader: all are cheap. A check should be one comparison of fixed size.
- **Do not store what can be worked out.** Who watches whom, where a thing runs, what
  period it is: these are functions.
- **Every stored thing is a row of the table in `protocol.md`**, with one writer. If you
  need to store something new, the row comes first.
- **Coordinators never redo their members' work.** They read fixed-size answers.

## Never past a fault

- On a value that is not what it should be, return a finding. Never carry on with it,
  never substitute a default, never retry silently.
- No setting, flag, feature or environment variable turns a check off or makes one
  optional.
- No fault-injection code in the kernel. Faults come from outside the machine.

## Code

**Where things go.**

| Crate | Holds | May depend on |
| --- | --- | --- |
| `types` | the types of `design.md` | nothing |
| `rules` | pure functions: the looks, the gate, the record, the repair, wiring, placement | `types` |
| `parts` | the part table, the kernel's steps, the programs and their rules | `types`, `rules` |
| `period` | one period's entries, run over any store: written once for the simulator and the kernel | all three above |
| `sim` | the simulator and the fault runs | all four above |
| `console` | a person's console on the simulator, in the terminal | all five above |
| `against` | the kernel held to the simulator: a host program that reads the emulated machine's memory after every period | `types`, `parts`, `period`, `clock`, `kernel`, `sim`, `console` |
| `kernel` | what boot and every kernel share, as plain logic: boot's order, the order of a trap, page tables, harts, the lines | all but `sim` and `console` |
| `machine` | what boot and the kernels both need of the machine: why a hart trapped, a row's one call, the pages in one view, the entry's list, the stop on no stack and the silent stop; and boot's console and stop, for a program that says `Halts`, which boot alone does. Its build builds nothing | `kernel` and what it uses |
| `boot` | boot, a program for the machine of its own and no kernel: its first instructions, its trap entry, its ask for order, the start of a hart, its link. Its build builds the user programs and the four kernels | `kernel`, `machine` and what they use |
| `hart-kernels` | the four kernels, one program for each hart, each knowing its hart | `kernel`, `machine` and what they use |
| `write` | every load and store of the machine's pages: the one write, the copy out made twice, the comparing and copying where things lie | nothing |
| `pages` | a place in a page, the memory as the pages, the one way to write a place, and the store over them | `parts`, `period`, `write`; its tests `types` |
| `clock` | where a reading of the counter is in time | `types`, `period` |
| `user` | the eleven user programs, and what they do as plain functions | `types`, `parts`, `period`, `pages`, `clock` |

`types`, `rules`, `parts` and `period` each hold a program's things in a module `program`, built for the host and the machine alike.

No crate from outside the project without asking first. Every crate but `sim`,
`console` and `against` is `#![no_std]`: `core` only, no `alloc`. Those three run on the host
and may use `std`. A test, and a double that is built only for tests, may use `alloc`:
neither is ever in a build for the machine. The packages that are programs for the
machine, `boot`, `hart-kernels` and `user`, are `no_std` when built for it;
built for the host each is an empty `main`, and `machine`, the library two of
them use, is empty.

**Rules the build enforces.** A standard that can be a lint is a lint. The lints are set
once, in the workspace's `Cargo.toml` under `[workspace.lints]`, and every crate takes
them with `[lints] workspace = true`. No crate sets its own but `machine`, `boot`,
`hart-kernels`, `write` and `user`, which must allow `unsafe_code` and repeat the
rest.

- `unsafe_code` forbidden in every crate but `machine`, `boot`, `hart-kernels`,
  `write` and `user`.
- `missing_docs` denied everywhere.
- Warnings are errors, Clippy's among them, and these Clippy lints are denied:
  `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`,
  `as_conversions`.
- `cargo fmt` clean.
- The kernel's build refuses its own source where anything but `run.rs` names the
  rules' running of a piece, and each program's build refuses its source where
  anything names one. They read the source as text, so a name made by a macro is
  not seen.
- The kernels' build has five rules. It refuses their source where any file but
  the one that says which hart the kernel is, and the four programs that hand
  it on, names a hart or makes a hart's numbers; where any file but the one
  that reads the counter makes a reading; where any file makes a value without
  its maker, by `transmute` or a pointer of its own; where any file but those
  that make the way out for a row and the one that sends by it names a way to
  the console, so that no stop reaches it; and where a file holds assembly but
  as the build's one table of files, macros and instructions says, or a string
  names a place of the first code page. These are rules of spellings: they read the source as text, and a name a
  macro builds is not seen.
- A program's build holds the compiler's own list of the files it read for
  the program to the program's own `src/`, and refuses a file named in
  assembly text. Boot's own list is from a second run of the compiler's
  front end on boot's sources, since boot is compiled after its build runs.
- The build of `kernel` starts no other build. Boot's build builds the
  user programs and the four kernels, so no build builds itself.

Each of these was seen to fail a build on this toolchain (Rust 1.98.1) before any code
was written.

**The one check.** Clippy's lints fail `cargo clippy` and not `cargo build`, so a change is
checked by these three, and all three must pass:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets
    cargo test --workspace

The kernel and the user programs are built for another machine than the one the tests
run on. So each is written to build for both: on the host its machine code is left out
and its plain logic is tested, and a change must also pass

    cargo clippy -p sos-kernel -p sos-machine -p sos-boot -p sos-hart-kernels -p sos-user --target riscv64imac-unknown-none-elf

Running the kernel in the emulator is no part of `cargo test`: tests start no other
program. It is run by hand in both its builds, with `cargo kernel`, the optimised
one, and `cargo kernel-dev`, the unoptimised, and what each printed is handed back.
Every period of the optimised build must record, on a machine doing nothing
else: beside other builds it has lost some. On this emulator the unoptimised
build's boot outlasts the first period or two, and it may record nothing in the first
period it runs: its pieces are slow the first time they run.

A test module may open with `#[allow(clippy::unwrap_used, clippy::indexing_slicing,
clippy::arithmetic_side_effects)]`. Nothing else may allow a lint.

**Rules a reader enforces.**

- Functions in `rules` are total: no recursion, no loop without a bound in a type, and
  everything they read is an argument.
- Stored bytes are compared as bytes. A typed value exists only after `decode`. Nothing is
  read by reinterpreting memory.
- `unsafe` appears only in `machine`, `boot`, `hart-kernels`, `write` and `user`, in the smallest block that needs it, under
  a comment that says why it is sound.
- One thing has one name, and it is the design's: scope, period, round, side, part,
  instance, slot, label, stage, step, doing, look, answer, vote, finding, permit,
  hart, ring, member, coordinator. Do not coin a second
  word for any of them.
- One idea to a module. A file that needs a table of contents is two files.

## Documentation

- Every crate has a `README.md`: what it holds and how it fits, in a few paragraphs. The
  detail lives in the code's own comments.
- Every module begins with a comment saying what it is and which part of `design.md` or
  row of `protocol.md` it carries out.
- Every public item has a doc comment in plain words: what it is for, not how it works
  line by line.
- A comment that explains a choice says what the choice removes.
- Documentation changes in the same change as the code it describes.
- Plain, short sentences. No machine-specific paths and no personal names in any file
  but a brief under `records/briefs/`, which says where its reader works.

## Handing work back

Say what was done, with the red run and the green run. Say what was not done. Say
anything in the design that turned out wrong or unclear. Claim only what was run: "the
tests pass" means they were run and passed, and the output is there to read.

Do not commit, push, install software or start an emulator unless the brief says to. A
fresh reader who has seen none of your reasoning will check the change.
