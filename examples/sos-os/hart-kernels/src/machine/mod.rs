//! What is the machine's alone, for every hart's kernel: built only for the machine, never on
//! the host. `harts.md`, "How it is built, in order", steps 6 and 7: every hart, the booting
//! one too, begins in its own kernel by the routine and runs its own entries there, taking
//! every edge, the harts of a phase at once, and waiting through a slice in which it runs
//! nothing.
//!
//! Each kernel includes this module by its path, and names which hart it is, at its own
//! top, in one constant. The machine half is the same for all four, so they differ in what
//! that constant gives and in nothing else: every number the kernel uses follows from it as
//! the kernel is compiled, in one file, [`handed`], the one file of this half that names the
//! hart, which this package's build holds. No call of the library names a hart: the machine
//! this half hands the library says which it is (`records/briefs/65`, decided 1).
//!
//! Every instruction of a kernel that writes the trap address, the table's word or the
//! status, or returns to user mode, lies in its first code page, each at a named place, and
//! is read there as built by boot's build:
//!
//! - [`routine`]: the routine a hart begins at, at the start of the image, with its three
//!   places, its four stops on no stack, and the word that says the kernel's number and its
//!   complement.
//! - [`trap_entry`]: the ordinary trap entry, which makes the trap address its stop on no
//!   stack, writes the table's word and the one list, makes every register zero, sets the
//!   stack afresh, and hands the trap to the library's order of acts; and that stop.
//! - [`wait`]: the wait for the edge, which opens interrupts with the ordinary trap entry the
//!   trap address.
//! - [`afresh`]: the routine between two pieces, an entry of its own, and where it enters
//!   Rust.
//! - [`way_in`]: the way into user mode, an entry of its own that leaves for the piece.
//! - [`interrupts`]: the opening of the timer for a kernel's piece, and the closing of
//!   interrupts, each using up one value and giving the other, one at a time: interrupts
//!   open, or closed; and the closed value each entry's routine hands its Rust half.
//! - [`silent`]: the silent stop, the one routine every stop of this kernel's own code on
//!   its stack ends in, which loads the four registers of the reason and waits for ever.
//!
//! The rest is this kernel's ordinary code:
//!
//! - [`handed`]: which hart the kernel is, every number it uses, and where it is linked, as
//!   the compiler works them out from that hart; and whose each machine it hands the
//!   library is.
//! - [`begun`]: where the routine goes on into the kernel's ordinary code, which hands the
//!   library's order of a begun kernel its machine: the look at its programs, a stop of
//!   this hart alone unless each is in its pages, the timer set to the start of
//!   the next whole period, and the wait for the edge.
//! - [`acts`]: the machine as the library's order of acts needs it, and the act that ends
//!   every try.
//! - [`stopping`]: stopping this hart alone, silent; and the end of the run H0's send asked,
//!   the machine shut down.
//! - [`panic`]: a panic stops this hart alone, silent.
//! - [`memory`]: the pages through this kernel's own table, its one way to them.
//! - [`program`]: what this kernel says of itself to the library for the machine: where
//!   bytes on its stack lie in the machine's memory, its call that writes a row, the
//!   routine at the write's place, and its call that reads what was typed, the routine at
//!   the read's place; and its call for a row, and the drain's way in.
//! - [`counter`] and [`fired`]: the counter read, the one place a reading is made, and
//!   whether the timer has fired.
//!
//! What every kernel needs of the machine as boot does is the library for the machine,
//! `sos_machine`, which both use: why a hart trapped, a row handed to the firmware in one
//! call, the pages in one view, the one list of registers every entry writes, the stop on
//! no stack and the silent stop. A kernel takes no file by its path from another package, which
//! its build holds.

mod acts;
mod afresh;
mod begun;
mod counter;
mod fired;
mod firmware;
mod handed;
mod interrupts;
mod memory;
mod panic;
mod program;
mod routine;
mod silent;
mod stopping;
mod trap_entry;
mod wait;
mod way_in;
