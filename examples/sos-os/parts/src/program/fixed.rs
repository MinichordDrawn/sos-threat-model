//! A program's pieces, and their code and page tables: its fixed things. `programs.md`, "A
//! program": five pieces of code, each a user program in an address space of its own; "The
//! bare ring": the OS's members check all five pieces' code and page tables.
//!
//! A piece is named by what it is: the step, or an observer of the program's ring in its
//! seat. Which hart enters it is a function of that: the step's is [`STEP_HART`], and an
//! observer's the hart that carries its seat, as in the kernel's ring. That hart's kernel
//! writes the piece's code and page table in repair, from the references. A fixed thing is
//! a piece and which of its two things it is, with its id, given once in [`Fixed::all`].

use crate::fixed::Kind;
use sos_types::program::{FixedId, FIXED, PIECES};
use sos_types::{Hart, Seat, Side, CODE_AND_PAGE_TABLE};

/// The hart that does a program's step: H2. A hart that is not H0, of the side H0 is not
/// of, so that one side's reading of what is shown is the step's and the other's is the
/// send's (`records/briefs/130`, decided 8). Said once, here.
pub const STEP_HART: Hart = Hart::H2;

// The step is never H0's, and is of the side H0 is not of.
const _: () = assert!(
    !matches!(STEP_HART, Hart::H0) && matches!(STEP_HART.side(), Side::B),
    "a program's step is on a hart that is not H0, of the other side"
);

/// One of a program's five pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Its step.
    Step,
    /// The observer of its ring in this seat: a member, or the coordinator.
    Observer(Seat),
}

impl Piece {
    /// The five, in the order their fixed things' ids are given: the step, then the
    /// observers in seat order.
    pub const ALL: [Piece; PIECES] = [
        Piece::Step,
        Piece::Observer(Seat::Coordinator),
        Piece::Observer(Seat::Member(sos_types::Third::Zero)),
        Piece::Observer(Seat::Member(sos_types::Third::One)),
        Piece::Observer(Seat::Member(sos_types::Third::Two)),
    ];

    /// The hart that enters this piece: the step's hart, or the hart that carries the
    /// observer's seat.
    pub const fn hart(self) -> Hart {
        match self {
            Piece::Step => STEP_HART,
            Piece::Observer(seat) => seat.hart(),
        }
    }

    /// The piece at place `index` of [`Piece::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Piece> {
        Piece::ALL.get(index).copied()
    }

    /// Its place in [`Piece::ALL`]: the step first, then the observers in seat order. A
    /// piece's stack's block and its things' places on the machine are worked out from it.
    pub const fn index(self) -> usize {
        match self {
            Piece::Step => 0,
            Piece::Observer(seat) => seat.index().saturating_add(1),
        }
    }

    /// Its place among the pieces its hart enters, in the order of [`Piece::ALL`]: 0 for the
    /// first that hart enters. Worked out when compiled where it is asked there.
    pub const fn among_its_hart_s(self) -> usize {
        let mut before: usize = 0;
        let mut pieces: &[Piece] = &Piece::ALL;
        while let [piece, rest @ ..] = pieces {
            if piece.index() == self.index() {
                return before;
            }
            if piece.hart().index() == self.hart().index() {
                before = before.saturating_add(1);
            }
            pieces = rest;
        }
        before
    }

    /// How many of the pieces `hart` enters: worked out when compiled where it is asked
    /// there.
    pub const fn entered_by(hart: Hart) -> usize {
        let mut count: usize = 0;
        let mut pieces: &[Piece] = &Piece::ALL;
        while let [piece, rest @ ..] = pieces {
            if piece.hart().index() == hart.index() {
                count = count.saturating_add(1);
            }
            pieces = rest;
        }
        count
    }

    /// This piece's code and its page table, in that order.
    pub fn fixed(self) -> impl Iterator<Item = Fixed> {
        Fixed::all().filter(move |fixed| fixed.piece == self)
    }
}

/// A piece of code or a page table of a program, with its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixed {
    id: FixedId,
    piece: Piece,
    kind: Kind,
}

impl Fixed {
    /// Every fixed thing of a program, in the order of their ids, from zero: each piece of
    /// [`Piece::ALL`] in turn, its code and then its page table.
    pub fn all() -> impl Iterator<Item = Fixed> {
        (0..FIXED).filter_map(FixedId::new).map(Fixed::of)
    }

    /// The fixed thing of id `id`: worked out from the id, a piece and a kind for each.
    pub fn of(id: FixedId) -> Fixed {
        let piece = id.index().checked_div(CODE_AND_PAGE_TABLE).unwrap_or(0);
        let kind = id.index().checked_rem(CODE_AND_PAGE_TABLE).unwrap_or(0);
        Fixed {
            id,
            piece: Piece::ALL.get(piece).copied().unwrap_or(Piece::Step),
            kind: Kind::ALL.get(kind).copied().unwrap_or(Kind::Code),
        }
    }

    /// Its id.
    pub const fn id(self) -> FixedId {
        self.id
    }

    /// Whose it is.
    pub const fn piece(self) -> Piece {
        self.piece
    }

    /// Which of the piece's two things it is.
    pub const fn kind(self) -> Kind {
        self.kind
    }

    /// The hart whose kernel writes it in repair: the hart that enters its piece.
    pub const fn hart(self) -> Hart {
        self.piece.hart()
    }
}
