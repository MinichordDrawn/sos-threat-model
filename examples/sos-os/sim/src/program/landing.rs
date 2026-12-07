//! A change that lands inside a user piece of a program's entry, just after the comparison
//! before the piece has let it in and before the piece does anything. `records/briefs/132`,
//! decided 6: a piece doing wrong lands after the comparison has let it in: the program's
//! step, an observer of the program's ring, or an OS member in its entry for the program.
//!
//! A piece of the program's own runs on the program's code and page table of that piece;
//! an OS member's entry for the program runs on the member's own code and page table, which
//! are the kernel's scope's things. So a landing is one of the two, and is made only of the
//! thing its piece runs on: a landing that changes anything else, or that waits on a piece
//! no comparison lets in, cannot be written.

use super::change::ProgramByte;
use crate::change::ByteChange;
use sos_parts::fixed::Owner;
use sos_parts::program::Piece;
use sos_period::program::ProgramPiece;
use sos_types::Seat;

/// What a landing changes: a byte of a program's own code or page table, or of an OS
/// member's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandingChange {
    /// A byte of one of the program's fixed things.
    Program(ProgramByte),
    /// A byte of one of the kernel's scope's fixed things: an OS member's code or page table.
    Kernel(ByteChange),
}

/// A change to the code or page table a user piece of a program's entry runs on, landing
/// just after the comparison has let the piece in. Made only by [`ProgramLanding::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramLanding {
    piece: ProgramPiece,
    change: LandingChange,
}

impl ProgramLanding {
    /// `change` landing in `piece` just after the comparison lets it in; `None` where
    /// `piece` is the kernel's, which no comparison lets in, or where `change` is not of the
    /// code or page table `piece` runs on.
    pub fn new(piece: ProgramPiece, change: LandingChange) -> Option<ProgramLanding> {
        let fits = match (piece, change) {
            (ProgramPiece::Step, LandingChange::Program(byte)) => byte
                .fixed()
                .is_some_and(|fixed| fixed.piece() == Piece::Step),
            (
                ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat),
                LandingChange::Program(byte),
            ) => byte
                .fixed()
                .is_some_and(|fixed| fixed.piece() == Piece::Observer(seat)),
            (
                ProgramPiece::About(member) | ProgramPiece::References(member),
                LandingChange::Kernel(byte),
            ) => byte.owner() == Some(Owner::Observer(Seat::Member(member))),
            _ => false,
        };
        fits.then_some(ProgramLanding { piece, change })
    }

    /// The user piece it lands in.
    pub const fn piece(self) -> ProgramPiece {
        self.piece
    }

    /// The change it makes.
    pub const fn change(self) -> LandingChange {
        self.change
    }
}
