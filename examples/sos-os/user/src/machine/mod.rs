//! What is the machine's alone, for every program: built only for the machine, never on the
//! host. `spaces.md`, "Code and page tables become real": `user` holds `unsafe` for the
//! place a program begins, the call, the read of the counter, and the reading of its pages;
//! "A user program is code and nothing else"; "How a piece ends".
//!
//! Each program includes this module by its path, and names who it is in `PROGRAM`, at its
//! own top. The machine half is the same for all eleven.
//!
//! - [`entry`]: the first instructions, at the first address of the image: the stack set,
//!   and [`begin`] called.
//! - [`counter`]: the read of the counter, which only an observer makes.
//! - [`memory`]: the program's pages, reached through the table's region.
//! - [`end`]: the two ways a program ends a piece itself: the one call, and an instruction
//!   that is not one.
//! - [`panic`]: a panic ends the piece as a fault of the machine.
//! - `carried`: the symbols the program's file carries its clock's lengths by.

mod carried;
mod counter;
mod end;
mod entry;
mod memory;
mod panic;

use sos_user::ending::Ending;

/// The program's work, from its first instructions to its end: who it is, `PROGRAM`, run
/// over its pages, the counter read only if it is an observer, and the piece ended by the
/// call or by a fault, as the work says. It never returns: the kernel never comes back to
/// a piece.
extern "C" fn begin() -> ! {
    match memory::with(|pages| crate::PROGRAM.run(pages, counter::read)) {
        Ending::Done => end::call(),
        Ending::Fault => end::fault(),
    }
}
