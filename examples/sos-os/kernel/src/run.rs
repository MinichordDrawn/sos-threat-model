//! A piece the kernel runs in its own mode, by type, and running it. `spaces.md`, "Domains"
//! and "A piece runs in one domain, to its end, and nothing is kept": the kernel runs the
//! gate, the fill and the copy of a stage, the vote, the record and repair's steps 1 to 3;
//! every other piece is an owner's, and runs in user mode, in the owner's own domain.
//! `programs.md`, "A period, with a program": and of a program's, the check and fill and the
//! copy of its doing, its vote, its record and its hart's repair for it, each by its hart's
//! kernel (`records/briefs/135`, decided 4).
//!
//! A [`Run`] is the one thing the kernel's mode can run. It is a piece of either scope whose
//! domain is a kernel's, and it is made only by [`Run::of`], which asks the piece's domain,
//! `ScopedPiece::domain`, and nothing else, but first refuses H0's drain and send: so which
//! pieces are the kernel's is said once, in `period`, and no pair of a run and a piece is
//! written here. Each kernel piece is of its own hart's kernel, `Domain::HartKernel`, which
//! runs it on its own hart. An owner's piece makes no run, and `Run::of` gives back the
//! user domain it is entered in instead. The drain and the send make none either, and
//! `Run::of` says so, [`NoRun::Edge`]: each is begun only by its edge, with the leave that
//! edge makes, so neither can be begun as an open piece, by the type (`records/briefs/107`).
//!
//! [`Run::run`] runs one over a store, in a period: a piece of the kernel's scope by
//! `period`'s way, and one of the machine's program's by `period::program`'s: a piece of
//! the kernel's domain for it, which needs no row of the program. [`sent`] runs H0's send, spending its
//! leave, and gives back what it would send rather than writing, for the act that sends
//! with interrupts closed (`edge.md`, "The send"). [`drained`] runs H0's drain, spending its leave, for the
//! act that drains with interrupts closed (`edge.md`, "Input"). This file is the one place
//! the kernel names any of `period`'s ways to run a piece, each of the four once, and the
//! build holds it so: `build.rs` refuses a kernel whose code names one anywhere else, by
//! `runner`.
//!
//! [`drained`] spends the drain's leave over any store, so it is the crate's alone: outside
//! the crate the drain is made only by `drain::drain`, which takes only a store whose way in
//! reads a device (`records/briefs/115`, decided 4; `records/briefs/122`, item 4).
//!
//! ```compile_fail,E0603
//! use sos_kernel::begin::In;
//! use sos_pages::pages::Pages;
//! use sos_pages::store::Memory;
//!
//! fn with_no_device(pages: &mut dyn Pages, leave: In) {
//!     let _end = sos_kernel::run::drained(&mut Memory::without_device(pages), leave);
//! }
//! ```

use crate::begin::{In, Out};
use crate::mode::User;
use sos_parts::program::{Piece as ProgramDomain, MACHINE_PROGRAM};
use sos_period::program::{
    ProgramKernelPiece, ProgramObserverPiece, ProgramRan, ProgramRuns, ProgramStore, ScopedPiece,
};
use sos_period::{End, Period, Piece, Ran, Sent, Store};
use sos_types::Seat;

/// A piece of a hart's kernel, of either scope, which the kernel runs in its own mode: the
/// kernel's part of a doing or of a repair slice, a vote, or a record. Made only by
/// [`Run::of`], which makes none of H0's drain or send, so neither is ever begun as an open
/// piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run(Runs);

/// What a run runs: a piece of the kernel's scope's own, or one of the program's that a
/// hart's kernel runs, of a type with no value for a piece entered in user mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runs {
    /// A piece of the kernel's scope's.
    Kernel(Piece),
    /// A piece of the program's.
    Program(ProgramKernelPiece),
}

/// Why a piece makes no run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoRun {
    /// An owner's piece, entered in user mode, in this domain.
    User(User),
    /// H0's drain or its send, which only the edge of its slice begins, with interrupts
    /// closed, by the leave that edge makes: a `begin::In` or a `begin::Out`.
    Edge(AtEdge),
}

/// A piece of H0's kernel that only the edge of its slice begins, and never as a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtEdge {
    /// The drain, in the in slice.
    Drain,
    /// The send, in the out slice.
    Send,
}

impl Run {
    /// `piece` as a run, if its domain is a kernel's, its own hart's, and it is not the
    /// drain or the send; otherwise the user domain it is entered in, or that only its edge
    /// begins it (`records/briefs/107`).
    pub const fn of(piece: ScopedPiece) -> Result<Run, NoRun> {
        match piece {
            ScopedPiece::Kernel(Piece::Drain) => Err(NoRun::Edge(AtEdge::Drain)),
            ScopedPiece::Kernel(Piece::Send) => Err(NoRun::Edge(AtEdge::Send)),
            ScopedPiece::Kernel(kernel) => match User::of(piece.domain()) {
                Some(user) => Err(NoRun::User(user)),
                None => Ok(Run(Runs::Kernel(kernel))),
            },
            // A program's piece by what runs it, `period::program`'s one sorting, which its
            // tests hold to the piece's domain.
            ScopedPiece::Program(program) => match program.runs() {
                ProgramRuns::Kernel(kernel) => Ok(Run(Runs::Program(kernel))),
                ProgramRuns::Observer(observer) => Err(NoRun::User(observer_s(observer))),
                ProgramRuns::Step => Err(NoRun::User(User::Program(ProgramDomain::Step))),
            },
        }
    }

    /// The piece of `period` this is.
    pub const fn piece(self) -> ScopedPiece {
        match self.0 {
            Runs::Kernel(piece) => ScopedPiece::Kernel(piece),
            Runs::Program(piece) => ScopedPiece::Program(piece.piece()),
        }
    }

    /// Runs the piece over `store` in period `now`, from memory alone, and gives back how
    /// it ended: a piece of the kernel's scope by `period`'s way, and one of the program's
    /// by `period::program`'s, for the machine's program. What it did is dropped: nothing
    /// the kernel does depends on it.
    pub fn run<S: ProgramStore>(self, store: &mut S, now: Period) -> End<S::Stop> {
        match self.0 {
            Runs::Kernel(piece) => {
                let Ran { did: _, end } = sos_period::run_piece(store, now, piece);
                end
            }
            Runs::Program(piece) => {
                let ProgramRan { did: _, end } =
                    sos_period::program::run_program_kernel(store, now, piece);
                end
            }
        }
    }
}

/// The user domain a piece of the program's that an observer's program runs is entered
/// in: an OS member's entry for the program and its references in that member's own, and a
/// look of the program's ring in the program's domain of that observer.
const fn observer_s(piece: ProgramObserverPiece) -> User {
    match piece {
        ProgramObserverPiece::About(me) | ProgramObserverPiece::References(me) => {
            User::Observer(Seat::Member(me))
        }
        ProgramObserverPiece::FirstLook(seat) | ProgramObserverPiece::SecondLook(seat) => {
            User::Program(ProgramDomain::Observer(seat))
        }
    }
}

/// H0's send, its one piece run over `store` in the period of its leave, which it takes and
/// spends: what it gives back to be sent, in the machine's system, with its program, which
/// the send reads where it is shown (`records/briefs/141`, decided 5). It writes nothing
/// stored.
pub fn sent<S: ProgramStore>(store: &S, out: Out) -> Result<Sent, S::Stop> {
    sos_period::program::run_send_with(store, out.now(), MACHINE_PROGRAM)
}

/// H0's drain, its one piece run over `store` in the period of its leave, which it takes
/// and spends: how it ended. The crate's alone: `drain::drain` is its one caller, and the
/// one way outside the crate to make the drain, over a store that reads a device.
pub(crate) fn drained<S: Store>(store: &mut S, leave: In) -> End<S::Stop> {
    sos_period::run_drain(store, leave.now())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
