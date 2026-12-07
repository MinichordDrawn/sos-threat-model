//! The kernel's plain logic, the library boot and every kernel share: what is built for the
//! host and the machine alike, and tested on the host. `design.md`, "How it is built and
//! tested", stage 2; `harts.md`, "The harts": what boot and the kernels share is a library
//! whose build builds nothing. Boot, `sos-boot`, the four harts' kernels, `sos-hart-kernels`, and
//! the library for the machine, `sos-machine`, use it.
//!
//! - [`report`]: what boot prints.
//! - [`stop`]: the ways boot and a kernel stop, interrupts off first: boot with its line,
//!   and a hart's kernel silent, giving back the four registers of its reason.
//! - [`silent`]: a stopped hart's reason as four registers, a number and three words, from
//!   the one table of reasons, and those four read back into the reason.
//! - [`cut`]: a stop's line, one line whatever its reason holds, cut to fit the console.
//! - [`boot`]: the memory filled with what every name holds at boot, but the real things
//!   and their references.
//! - [`references`]: boot's copy of every real thing to each member's reference of it.
//! - [`begin`]: what a hart's kernel begins, from one reading of the counter at the edge,
//!   and from a piece that has ended and a fresh reading: only its own hart's pieces.
//! - [`order`]: the order of a hart's kernel's acts at a trap, at the edge, for a piece, at
//!   the way into user mode, and between two pieces, over what it needs of the machine: the
//!   one order every hart's kernel runs the period by, for its own hart's entries.
//! - [`at_entry`]: what every entry to the kernel writes to the hart's registers.
//! - [`drain`]: H0's drain, its piece run over memory with its leave, which it spends.
//! - [`send`]: H0's send, its piece run over memory and its rows handed to a way out.
//! - [`layout`]: where boot and every page lie in the machine's memory, and the numbers
//!   boot's linker script is given.
//! - [`hart_layout`]: where each hart's kernel is linked to run from, and the numbers its
//!   own link is given.
//! - [`table`]: every domain's page table, built into its pages at boot: the fifteen of
//!   `parts`' domains, the four harts' kernels, the six user domains and the program's five
//!   pieces.
//! - [`cause`]: a trap's cause, by name.
//! - [`description`]: boot's look at the machine's description, which the firmware hands
//!   boot: two apart from every page, in a block that holds none, past every place a page
//!   has; which takes by value what boot's look at its own number gives, and gives the first
//!   link of boot's chain, with what boot's fill takes.
//! - [`trapped`]: what a trap is to a hart's kernel, by its cause and the mode it came from,
//!   and what the machine writes at one.
//! - [`mode`]: how a piece is begun, from the piece alone.
//! - [`named`]: a name of either scope's map, the kernel's or the program's: what boot's fill
//!   and its copy to the references say they could not make.
//! - [`run`]: a piece the kernel runs in its own mode, by type, and running it.
//! - [`runner`]: the check the build makes that the kernel names `period`'s ways to run a
//!   piece in one place.
//! - [`program_runner`]: the check each program's build makes that it names none of them.
//! - [`own_files`]: the check each program's build makes that it takes no file from outside
//!   its own sources: what the compiler says it read, held to the program's own folders,
//!   and the source read as text for the attribute `path`, the include macros and assembly
//!   text that names a file.
//! - [`held`]: boot's hold of every image it was laid with, whole, to the number its build
//!   worked out from the built file, a link of boot's chain before the copy to the
//!   references, and the one function of the bytes that number is.
//! - [`images`]: which image goes in which domain's code pages, the user programs' and the
//!   four harts' kernels', the builds that make them, and the parts of boot's linker script
//!   that lay each there.
//! - [`loaded`]: whether every user program is in its pages, as boot looks, at the
//!   machine's own addresses, once it has read the four harts' kernels, and as a hart's
//!   kernel looks at its own.
//! - [`agreed`]: the first of the two comparisons before a user piece is entered, its code
//!   and whole page table each equal to two or more of their references, by the rule a
//!   member's step 4 is entered by.
//! - [`first_table`]: the first table compared, every entry, the last comparison before a
//!   user piece is entered, and what the way in takes, made only from both.
//! - [`satp`]: what the machine's register for the page table is written with.
//! - [`registers`]: the bits of the supervisor's registers, and of the hypervisor's it
//!   writes, by name.
//! - [`hypervisor`]: whether the machine has the hypervisor's registers, said once.
//! - [`way_in`]: what the kernel writes to enter a user piece.
//! - [`harts`]: which of the machine's harts carries each of H0 to H3, data said once.
//! - [`routine`]: every number a hart's kernel's routine is handed, worked out where that
//!   kernel is compiled, where it begins in the machine's memory, where a hart's kernel's
//!   line lies there, and what its first code page holds where only the device's hart calls
//!   the firmware.
//! - [`instruction`]: one instruction of the machine's, read from its bytes by what it does,
//!   and written back as its word.
//! - [`first_page`]: a hart's kernel's first code page as designed, step by step, with that
//!   hart's numbers.
//! - [`built`]: a hart's kernel's first code page as built, read whole and held to the page
//!   as designed with that hart's numbers, and the rest of its image held to have no
//!   instruction only that page may hold; boot's build reads each built kernel with it.
//! - [`start`]: what the firmware's answer means when it is asked to start a hart.
//! - [`started`]: the hart that boots, carried through boot's chain from the one value the
//!   firmware hands boot's entry to its leaving, each step taking the one before by value:
//!   its look at its own number, its order and its lines, its asks of the firmware for the
//!   other three, and where it leaves for.
//! - [`boot_page`]: boot's own first code page as designed, byte for byte: a jump past the
//!   page and stops, which boot's build lays where the firmware enters.
//! - [`below`]: the page below boot's stack, laid with a pattern as boot's first act on its
//!   stack and held to it as its last act before it leaves.
//! - [`whole`]: a line held until its newline and handed out whole, so no line is cut
//!   into another hart's.
//!
//! Where a reading of the counter is in time is `sos_clock`'s, and a place in a page, the
//! memory as the pages, the one way to write a place and the store over them are
//! `sos_pages`'s: the user programs need them too.
//!
//! What is the machine's alone (the entries, the firmware's calls, the registers, the
//! console and the panic handlers) is in the library for the machine, `sos-machine`, where
//! boot and the kernels both need it, and otherwise in the program that needs it, and is
//! built only for the machine. This library holds no `unsafe`.
#![no_std]

pub mod agreed;
pub mod as_laid;
pub mod at_entry;
pub mod begin;
pub mod below;
pub mod boot;
pub mod boot_page;
pub mod built;
pub mod carried;
pub mod cause;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod changed;
#[cfg(test)]
mod compared;
pub mod cut;
pub mod description;
pub mod drain;
pub mod elf;

pub mod firmware;
pub mod first_page;
pub mod first_table;
pub mod hart_layout;
pub mod harts;
pub mod held;
pub mod hypervisor;
pub mod images;
pub mod instruction;
pub mod layout;

#[cfg(test)]
mod listed;
pub mod loaded;
pub mod mode;
pub mod named;
pub mod order;
pub mod own_files;
pub mod past;
pub mod program_runner;
pub mod references;
pub mod registers;
pub mod report;
pub mod routine;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod rows;
pub mod run;
pub mod runner;
pub mod satp;
pub mod send;
pub mod silent;
pub mod start;
pub mod started;
pub mod stop;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod stop_lines;
pub mod table;
#[cfg(test)]
mod text;
pub mod trapped;
pub mod way_in;
pub mod whole;

// The macro that makes the symbols a program carries its clock's lengths by, for boot and the
// four kernels, which take it through `sos-machine`, so neither names the clock.
pub use sos_clock::carry;
