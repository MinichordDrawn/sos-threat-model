//! How a piece is begun, from the piece alone. `spaces.md`, "Domains", "What each domain
//! can touch", and "How it is built, in order", steps 9 to 12: every owner's piece runs in
//! user mode, in its own domain, and the kernel runs nothing but its own pieces.
//!
//! [`way`] says how: a piece of a hart's kernel, its own hart's, of either scope, is run in
//! the kernel's mode, as a `begin::Kernel`, with its `Run` and its period; every other
//! piece, a step, a look, a member's step 4 of repair, an OS member's entry for the program
//! or its references, or a piece of the program's own, is entered in user mode in its
//! domain, as a [`User`]. `way` reads no piece: which domain a piece runs in is the piece's
//! own `domain`, read once, by `Run::of`, when the piece is begun, and `way` only says how
//! each kind of begin is begun. A `Run` has no value for a piece entered in user mode, and a
//! [`User`] has none for a hart's kernel.

use crate::begin::{Begin, Kernel, Which};
use sos_parts::domain::Domain;
use sos_parts::fixed::Owner;
use sos_parts::program::Piece;
use sos_parts::tables::Doing;
use sos_types::Seat;

/// A domain that runs in user mode: an observer's, a doing's step's, or a piece of the
/// program's, never the kernel's, which has no value here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum User {
    /// The observer in this seat.
    Observer(Seat),
    /// This doing's step.
    Step(Doing),
    /// This piece of the machine's program: its step, or an observer of its ring
    /// (`records/briefs/135`, decided 4).
    Program(Piece),
}

impl User {
    /// Every user domain, in the order of `Domain::entered`: each observer in seat order,
    /// each doing's step, then each piece of the program in the order of its pieces. Each is
    /// made from its seat, its doing or its piece, not from a domain, so no user domain can
    /// be dropped on the way, as one could be by [`User::of`].
    pub fn all() -> impl Iterator<Item = User> {
        Seat::ALL
            .map(User::Observer)
            .into_iter()
            .chain(Doing::all().map(User::Step))
            .chain(Piece::ALL.map(User::Program))
    }

    /// `domain` as a user domain, or `None` for a hart's kernel.
    pub const fn of(domain: Domain) -> Option<User> {
        match domain {
            Domain::HartKernel(_) => None,
            Domain::Observer(seat) => Some(User::Observer(seat)),
            Domain::Step(doing) => Some(User::Step(doing)),
            Domain::Program(piece) => Some(User::Program(piece)),
        }
    }

    /// The domain.
    pub const fn domain(self) -> Domain {
        match self {
            User::Observer(seat) => Domain::Observer(seat),
            User::Step(doing) => Domain::Step(doing),
            User::Program(piece) => Domain::Program(piece),
        }
    }

    /// Whose code and page table of the kernel's scope the domain runs on: the observer's,
    /// or the doing's step's. `None` for a piece of the program's, whose code and page table
    /// are the program's own things, named by its piece.
    pub const fn owner(self) -> Option<Owner> {
        match self {
            User::Observer(seat) => Some(Owner::Observer(seat)),
            User::Step(doing) => Some(Owner::Doing(doing)),
            User::Program(_) => None,
        }
    }

    /// Its place in [`User::all`], the order of `Domain::entered`: what a stop's words say
    /// of it, and where `first_table`'s words for it lie.
    pub fn number(self) -> Option<usize> {
        User::all().position(|user| user == self)
    }
}

/// How a piece is begun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Run in the kernel's mode: a piece of the kernel's own, with its period.
    Kernel(Kernel),
    /// Entered in user mode, in this domain.
    User(User),
}

/// How `begin` is begun: a piece of the kernel's own, in its hart's kernel's domain, run in
/// the kernel's mode in its period; a step, a look, a member's step 4, an OS member's entry
/// for the program or its references, and a piece of the program's entered in user mode in
/// its domain.
pub const fn way(begin: Begin) -> Way {
    match begin.which() {
        Which::Kernel(kernel) => Way::Kernel(kernel),
        Which::Observer(seat, _) => Way::User(User::Observer(seat)),
        Which::Step(doing) => Way::User(User::Step(doing)),
        Which::ProgramObserver(seat, _) => Way::User(User::Program(Piece::Observer(seat))),
        Which::ProgramStep => Way::User(User::Program(Piece::Step)),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
