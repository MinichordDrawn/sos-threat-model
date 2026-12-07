//! A program's period, run over any store that has a program's things: written once for
//! the simulator and, from step 2, the kernel. `programs.md`, "A period, with a program",
//! "The bare ring" and "Keys"; `records/briefs/130`, decided 5 to 9.
//!
//! - [`ProgramEntry`], [`ProgramPiece`], [`Call`], [`Scoped`], [`ScopedPiece`] and
//!   [`with_a_program`]: a program's entries and pieces, how its step's call came, an entry
//!   and a piece of either scope, and a period with a program, the kernel's entries as built
//!   and the program's among them in the page's order.
//! - [`ProgramStore`], [`Writing`], [`Copying`] and [`ProgramFault`]: what a program's
//!   piece needs of memory beyond the kernel's names, and the one write of a program's
//!   things, held to `parts`' map of a program.
//! - [`run_program_piece`], [`ProgramRan`], [`program_begins`] and [`may_enter`]: running a
//!   piece, and how it is begun, entered by the kernel's rule against the references, which
//!   a hart's kernel asks before it enters a program's piece; [`run_program_kernel`] and
//!   [`ProgramKernelPiece`], the pieces a hart's kernel runs, and [`run_program_observer`]
//!   and [`ProgramObserverPiece`], those an observer's program runs, each run alone.
//! - [`ProgramDid`], [`Filled`] and [`Repaired`]: what each piece did, as plain values.
//! - [`program_at_boot`]: what every name of a program holds at boot.
//! - [`run_program_step`]: the program's step run with no period, as its own user program
//!   runs it (`records/briefs/133`).
//! - [`run_send_with`]: H0's send in a system with a program, which reads the program
//!   shown for the lower screen (`records/briefs/141`).
//!
//! A program's piece reads the kernel's things through `Store` and writes none of them: the
//! kernel's one write is made only as a kernel's piece. The kernel's scope's pieces are as
//! built and know nothing of a program. Built for the host and the machine alike.

mod boot;
mod did;
mod doing;
mod entry;
mod look;
mod read;
mod repair;
mod run;
pub(crate) mod shown;
mod step;
mod store;
mod vote;

pub use boot::program_at_boot;
pub use did::{Filled, ProgramDid, Repaired};
pub use entry::{with_a_program, Call, ProgramEntry, ProgramPiece, Scoped, ScopedPiece};
pub use run::{
    may_enter, program_begins, run_program_kernel, run_program_observer, run_program_piece,
    run_send_with, ProgramKernelPiece, ProgramObserverPiece, ProgramRan, ProgramRuns,
};
pub use step::run_program_step;
pub use store::{Copying, ProgramFault, ProgramStore, Writing};

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;

#[cfg(test)]
mod both;
#[cfg(test)]
mod pieces;
#[cfg(test)]
mod screen;
