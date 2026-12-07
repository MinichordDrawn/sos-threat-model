//! Every piece of every entry, for the tests, written out from the table of pieces in
//! `spaces.md`, "A piece runs in one domain, to its end, and nothing is kept", and not
//! worked out the way the code under test works it out, so that a test of that code can
//! find an error in it.

use sos_period::program::{with_a_program, Call, ProgramEntry, ProgramPiece, Scoped, ScopedPiece};
use sos_period::{Entry, Piece};
use sos_types::Seat;

/// The pieces of `entry`, in order: a doing's check and fill, step and copy; a repair
/// slice's kernel part and, for a member's hart, that member's step 4; and every other
/// entry its one piece.
pub fn pieces_of(entry: Entry) -> impl Iterator<Item = Piece> {
    let pieces = match entry {
        Entry::Drain => [Some(Piece::Drain), None, None],
        Entry::FirstLook(seat) => [Some(Piece::FirstLook(seat)), None, None],
        Entry::Doing(doing) => [
            Some(Piece::CheckAndFill(doing)),
            Some(Piece::Step(doing)),
            Some(Piece::Copy(doing)),
        ],
        Entry::Send => [Some(Piece::Send), None, None],
        Entry::SecondLook(seat) => [Some(Piece::SecondLook(seat)), None, None],
        Entry::Vote(hart) => [Some(Piece::Vote(hart)), None, None],
        Entry::Record(hart) => [Some(Piece::Record(hart)), None, None],
        Entry::Repair(hart) => match hart.seat() {
            Seat::Member(me) => [
                Some(Piece::Repair(hart)),
                Some(Piece::MemberRepair(me)),
                None,
            ],
            Seat::Coordinator => [Some(Piece::Repair(hart)), None, None],
        },
    };
    pieces.into_iter().flatten()
}

/// The pieces of the program's `entry`, in order, as the machine walks them, written out
/// from `programs.md`, "A period, with a program" and `records/briefs/135`: the OS member's
/// entry for the program and each look its one piece; the doing's check and fill, step and
/// copy, the copy as a call in the first half of the slice begins it; a vote and a record
/// their one piece; and a repair, on a member's hart that member's references and then the
/// hart's kernel's piece, on H0 the kernel's piece alone.
pub fn program_pieces_of(entry: ProgramEntry) -> impl Iterator<Item = ProgramPiece> {
    let pieces = match entry {
        ProgramEntry::About(me) => [Some(ProgramPiece::About(me)), None, None],
        ProgramEntry::FirstLook(seat) => [Some(ProgramPiece::FirstLook(seat)), None, None],
        ProgramEntry::Doing => [
            Some(ProgramPiece::CheckAndFill),
            Some(ProgramPiece::Step),
            Some(ProgramPiece::Copy(Call::InFirstHalf)),
        ],
        ProgramEntry::SecondLook(seat) => [Some(ProgramPiece::SecondLook(seat)), None, None],
        ProgramEntry::Vote(hart) => [Some(ProgramPiece::Vote(hart)), None, None],
        ProgramEntry::Record(hart) => [Some(ProgramPiece::Record(hart)), None, None],
        ProgramEntry::Repair(hart) => match hart.seat() {
            Seat::Member(me) => [
                Some(ProgramPiece::References(me)),
                Some(ProgramPiece::Repair(hart)),
                None,
            ],
            Seat::Coordinator => [Some(ProgramPiece::Repair(hart)), None, None],
        },
    };
    pieces.into_iter().flatten()
}

/// The pieces of `entry`, of either scope, in order.
pub fn scoped_pieces_of(entry: Scoped) -> impl Iterator<Item = ScopedPiece> {
    let (kernel, program) = match entry {
        Scoped::Kernel(entry) => (Some(entry), None),
        Scoped::Program(entry) => (None, Some(entry)),
    };
    kernel
        .into_iter()
        .flat_map(|entry| pieces_of(entry).map(ScopedPiece::Kernel))
        .chain(
            program
                .into_iter()
                .flat_map(|entry| program_pieces_of(entry).map(ScopedPiece::Program)),
        )
}

/// Every piece of every entry of the schedule with a program, in order.
pub fn every_scoped_piece() -> impl Iterator<Item = ScopedPiece> {
    with_a_program().flat_map(scoped_pieces_of)
}
