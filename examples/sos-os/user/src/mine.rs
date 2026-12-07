//! Which piece is an observer's to run, from one reading of the counter. `spaces.md`, "How a
//! user piece knows what to do": an observer has three things to do, its first look, its
//! second look, and for a member step 4 of repair; it reads the counter, and the slice says
//! which; in a slice that is none of its own it does nothing. "At a trap": no piece runs
//! in period 0. `harts.md`, "One period, on four harts": in a phase every hart's observer
//! looks at once.
//!
//! [`mine`] takes the observer's seat, which its program is built with, and a reading, and
//! gives the piece in that observer's domain of the entry its hart runs in the slice the
//! reading names, with the reading's period: a [`Mine`]. What its hart runs there is the
//! clock's slice's to say, by `period`'s one function, as it is for the kernel. Only `mine`
//! makes a `Mine`, so a piece that is not the seat's own cannot be asked for or run as its.
//! A step is not asked: it has one thing to do and reads no clock, and `mine` takes no step.

use crate::program::Program;
use core::iter::successors;
use sos_clock::Reading;
use sos_period::program::{ProgramObserverPiece, ProgramPiece, Scoped};
use sos_period::{Domain, ObserverPiece, Period, Piece, Runs};
use sos_types::Seat;

/// A piece an observer is to run now, and the period it runs in. Made only by [`mine`]. Its
/// piece is an observer's piece, of a type with no value for any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mine {
    piece: ObserverPiece,
    now: Period,
}

impl Mine {
    /// The piece: the observer's first look, its second look, or a member's step 4.
    pub const fn piece(self) -> Piece {
        self.piece.piece()
    }

    /// The piece, as the observer's piece it is: what `period::run_observer` runs.
    pub const fn observer(self) -> ObserverPiece {
        self.piece
    }

    /// The period it runs in: the reading's.
    pub const fn now(self) -> Period {
        self.now
    }
}

/// The piece the observer in `seat` has to run at `reading`, with that reading's period:
/// the piece in its domain of the entry its hart runs in the slice the reading names.
/// `None` in period 0, in a slice in which its hart runs no entry, the in and the out slice
/// on H1 to H3 among them, and in the slice of an entry with no piece in its domain, H0's
/// drain and send among them.
pub fn mine(seat: Seat, reading: Reading) -> Option<Mine> {
    let when = sos_clock::at(reading);
    let now = Period::new(when.period)?;
    // What the seat's hart runs in the slice is the clock's to say, as it is for the
    // kernel: an entry of its own, or nothing.
    let entry = match when.slice.runs(seat.hart()) {
        Runs::One(Scoped::Kernel(entry)) | Runs::Then(entry, _) => entry,
        Runs::One(Scoped::Program(_)) | Runs::Halves(..) | Runs::Nothing => return None,
    };
    let domain = Domain::Observer(seat);
    let piece = successors(Some(entry.first_piece()), |piece: &Piece| piece.next())
        .find(|piece| piece.domain() == domain)?;
    Some(Mine {
        piece: ObserverPiece::of(piece)?,
        now,
    })
}

/// A piece of a program's entries a user program is to run now, and the period it runs in:
/// an observer of the program's ring's look, or an OS member's entry for the program or its
/// references in repair (`programs.md`, "A period, with a program"). Made only by
/// [`ProgramMine::of`], which refuses every other piece: a kernel's, and the program's step,
/// which reads no clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramMine {
    piece: ProgramObserverPiece,
    now: Period,
}

impl ProgramMine {
    /// `piece` in period `now`, if it is a piece an observer runs in its own domain: an
    /// observer of the program's ring's first or second look, or an OS member's entry for
    /// the program or its references. `None` for every other piece.
    pub const fn of(piece: ProgramPiece, now: Period) -> Option<ProgramMine> {
        match ProgramObserverPiece::of(piece) {
            Some(piece) => Some(ProgramMine { piece, now }),
            None => None,
        }
    }

    /// The piece.
    pub const fn piece(self) -> ProgramPiece {
        self.piece.piece()
    }

    /// The piece, as the piece an observer's program runs it is: what
    /// `period::program::run_program_observer` runs.
    pub const fn observer(self) -> ProgramObserverPiece {
        self.piece
    }

    /// The period it runs in.
    pub const fn now(self) -> Period {
        self.now
    }
}

/// The piece of a program's entries `program`, an observer of the program's ring or a member
/// of the OS's, has to run at `reading`, with that reading's period: the piece in its
/// domain of the program's entry its hart runs in the slice the reading names, or of two in
/// the slice's halves, in the half the reading is in. What its hart runs there is the
/// clock's slice's to say, by `period`'s one function, as it is for the kernel
/// (`records/briefs/135`, decided 4). So an OS member is given its entry for the program in
/// the first half of the program's first look and its references in its hart's repair
/// slice, and an observer of the program's ring its two looks in the program's two looks.
/// `None` in period 0, for a step, and in a slice in which the program's entries of its
/// hart have no piece in its domain.
pub fn program_mine(program: Program, reading: Reading) -> Option<ProgramMine> {
    let domain = match program {
        Program::Observer(seat) => Domain::Observer(seat),
        Program::ProgramObserver(seat) => {
            Domain::Program(sos_parts::program::Piece::Observer(seat))
        }
        Program::Step(..) | Program::ProgramStep => return None,
    };
    let hart = domain.entered_by()?;
    let when = sos_clock::at(reading);
    let now = Period::new(when.period)?;
    let entry = match when.slice.runs(hart) {
        Runs::Halves(first, _) if sos_clock::in_first_half(reading) => first,
        Runs::Halves(_, second) => second,
        Runs::Then(_, program) | Runs::One(Scoped::Program(program)) => program,
        Runs::One(Scoped::Kernel(_)) | Runs::Nothing => return None,
    };
    let piece = successors(Some(entry.first_piece()), |piece: &ProgramPiece| {
        piece.next()
    })
    .find(|piece| piece.domain() == domain)?;
    ProgramMine::of(piece, now)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
