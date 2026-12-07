//! The pieces of a period: an entry is one or more pieces, and a piece runs in one domain,
//! to its end, and nothing of it is kept but what it wrote. `spaces.md`, "A piece runs in
//! one domain, to its end, and nothing is kept", and its table of pieces; `protocol.md`,
//! "One period".
//!
//! A piece knows its entry, and so its phase and its hart, and its domain. The domain's type
//! is in `parts`, beside the pages each domain may touch. A kernel's piece runs in its own
//! hart's kernel, `Domain::HartKernel`, which holds that hart.
//! Who a piece writes as is its domain's writer, `Domain::writer`, worked out from the
//! piece and from nothing it is handed: so a piece cannot write as another hart, another
//! observer or another doing's step, whatever it is handed.

use crate::Entry;
use sos_parts::domain::Domain;
use sos_parts::map::Writer;
use sos_parts::tables::Doing;
use sos_types::{Hart, Phase, Seat, Third};

/// One piece of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// H0's drain, its one piece.
    Drain,
    /// The first look of the observer in this seat.
    FirstLook(Seat),
    /// A doing's first piece: the kernel's gate, its check before the step, and the fill
    /// of the stage.
    CheckAndFill(Doing),
    /// A doing's second piece: its step.
    Step(Doing),
    /// A doing's third piece: the kernel's copy of the stage.
    Copy(Doing),
    /// H0's send, its one piece.
    Send,
    /// The second look of the observer in this seat, a member's copy of side A's slots
    /// first.
    SecondLook(Seat),
    /// A hart's vote.
    Vote(Hart),
    /// A hart's record.
    Record(Hart),
    /// A repair slice's first piece: the kernel's steps 1 to 3, and whether its observer
    /// may be entered.
    Repair(Hart),
    /// A repair slice's second piece: step 4, by this member.
    MemberRepair(Third),
}

impl Piece {
    /// The entry this piece is of.
    pub const fn entry(self) -> Entry {
        match self {
            Piece::Drain => Entry::Drain,
            Piece::FirstLook(seat) => Entry::FirstLook(seat),
            Piece::CheckAndFill(doing) | Piece::Step(doing) | Piece::Copy(doing) => {
                Entry::Doing(doing)
            }
            Piece::Send => Entry::Send,
            Piece::SecondLook(seat) => Entry::SecondLook(seat),
            Piece::Vote(hart) => Entry::Vote(hart),
            Piece::Record(hart) => Entry::Record(hart),
            Piece::Repair(hart) => Entry::Repair(hart),
            Piece::MemberRepair(me) => Entry::Repair(Seat::Member(me).hart()),
        }
    }

    /// The phase this piece runs in: its entry's.
    pub const fn phase(self) -> Phase {
        self.entry().phase()
    }

    /// The hart this piece runs on: its entry's.
    pub const fn hart(self) -> Hart {
        self.entry().hart()
    }

    /// The domain this piece runs in: an observer's piece in its observer's, a step in its
    /// doing's step's, and each of the kernel's own pieces in the kernel of the piece's own
    /// hart. On the machine each hart's kernel runs its own hart's pieces, under its own
    /// table.
    pub const fn domain(self) -> Domain {
        match self {
            Piece::FirstLook(seat) | Piece::SecondLook(seat) => Domain::Observer(seat),
            Piece::Step(doing) => Domain::Step(doing),
            Piece::MemberRepair(me) => Domain::Observer(Seat::Member(me)),
            Piece::Drain
            | Piece::CheckAndFill(_)
            | Piece::Copy(_)
            | Piece::Send
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_) => Domain::HartKernel(self.hart()),
        }
    }

    /// The piece that follows this one in its entry, when this one says its entry goes on:
    /// a doing's step after its check and fill, its copy after its step, and a member's
    /// step 4 after the kernel's part of its hart's repair slice. No other piece has one.
    /// It is a fixed function of the piece, so no piece can name another to follow it, and
    /// a kernel entered by a call from user mode finds the next piece here.
    pub const fn next(self) -> Option<Piece> {
        match self {
            Piece::CheckAndFill(doing) => Some(Piece::Step(doing)),
            Piece::Step(doing) => Some(Piece::Copy(doing)),
            Piece::Repair(hart) => match hart.seat() {
                Seat::Member(me) => Some(Piece::MemberRepair(me)),
                Seat::Coordinator => None,
            },
            Piece::Drain
            | Piece::FirstLook(_)
            | Piece::Copy(_)
            | Piece::Send
            | Piece::SecondLook(_)
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::MemberRepair(_) => None,
        }
    }

    /// Who this piece writes as: its domain's writer, `Domain::writer`. A kernel piece writes
    /// as the kernel of the hart its domain holds, which is the piece's own hart.
    pub(crate) const fn writer(self) -> Writer {
        self.domain().writer()
    }
}

/// An observer's piece: its first look, its second look, or a member's step 4 of repair, and
/// no other. What an observer's program runs, by `run_observer`: a type with no value for a
/// piece of a kernel or a step, so an observer's program cannot be asked to run one, and its
/// image holds none of their code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObserverPiece {
    /// The first look of the observer in this seat.
    FirstLook(Seat),
    /// The second look of the observer in this seat.
    SecondLook(Seat),
    /// Step 4 of repair, by this member.
    MemberRepair(Third),
}

impl ObserverPiece {
    /// The observer's piece `piece` is, or `None` for a piece of a kernel or a step.
    pub const fn of(piece: Piece) -> Option<ObserverPiece> {
        match piece {
            Piece::FirstLook(seat) => Some(ObserverPiece::FirstLook(seat)),
            Piece::SecondLook(seat) => Some(ObserverPiece::SecondLook(seat)),
            Piece::MemberRepair(me) => Some(ObserverPiece::MemberRepair(me)),
            Piece::Drain
            | Piece::CheckAndFill(_)
            | Piece::Step(_)
            | Piece::Copy(_)
            | Piece::Send
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_) => None,
        }
    }

    /// The piece this is.
    pub const fn piece(self) -> Piece {
        match self {
            ObserverPiece::FirstLook(seat) => Piece::FirstLook(seat),
            ObserverPiece::SecondLook(seat) => Piece::SecondLook(seat),
            ObserverPiece::MemberRepair(me) => Piece::MemberRepair(me),
        }
    }
}

impl Entry {
    /// The first piece of this entry, which every run of it begins with.
    pub const fn first_piece(self) -> Piece {
        match self {
            Entry::Drain => Piece::Drain,
            Entry::FirstLook(seat) => Piece::FirstLook(seat),
            Entry::Doing(doing) => Piece::CheckAndFill(doing),
            Entry::Send => Piece::Send,
            Entry::SecondLook(seat) => Piece::SecondLook(seat),
            Entry::Vote(hart) => Piece::Vote(hart),
            Entry::Record(hart) => Piece::Record(hart),
            Entry::Repair(hart) => Piece::Repair(hart),
        }
    }
}

/// Every piece an entry can run, in order, for the crate's tests.
#[cfg(test)]
pub(crate) fn pieces_of(entry: Entry) -> impl Iterator<Item = Piece> {
    let more: [Option<Piece>; 2] = match entry {
        Entry::Doing(doing) => [Some(Piece::Step(doing)), Some(Piece::Copy(doing))],
        Entry::Repair(hart) => match hart.seat() {
            Seat::Member(me) => [Some(Piece::MemberRepair(me)), None],
            Seat::Coordinator => [None, None],
        },
        Entry::Drain
        | Entry::FirstLook(_)
        | Entry::Send
        | Entry::SecondLook(_)
        | Entry::Vote(_)
        | Entry::Record(_) => [None, None],
    };
    core::iter::once(entry.first_piece()).chain(more.into_iter().flatten())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::schedule;
    use sos_parts::tables::Row;
    use sos_types::Side;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    #[test]
    fn an_observer_piece_is_exactly_a_piece_run_in_an_observer_s_domain_and_gives_it_back() {
        let mut met = 0;
        for piece in schedule().flat_map(pieces_of) {
            let observer = ObserverPiece::of(piece);
            assert_eq!(
                observer.is_some(),
                matches!(piece.domain(), Domain::Observer(_)),
                "{piece:?}"
            );
            if let Some(observer) = observer {
                assert_eq!(observer.piece(), piece);
                met += 1;
            }
        }
        // Four first looks, four second looks, three members' step 4.
        assert_eq!(met, 4 + 4 + 3);
    }

    #[test]
    fn each_piece_is_of_its_entry_and_runs_in_the_domain_spaces_md_gives() {
        let a = Doing::new(row(), Side::A);
        let m1 = Seat::Member(Third::One);
        // Side A's doing of the counter is H0's, by the step table: its kernel's pieces run
        // in H0's kernel.
        let cases = [
            (
                Piece::FirstLook(m1),
                Entry::FirstLook(m1),
                Domain::Observer(m1),
            ),
            (
                Piece::CheckAndFill(a),
                Entry::Doing(a),
                Domain::HartKernel(Hart::H0),
            ),
            (Piece::Step(a), Entry::Doing(a), Domain::Step(a)),
            (
                Piece::Copy(a),
                Entry::Doing(a),
                Domain::HartKernel(Hart::H0),
            ),
            (
                Piece::SecondLook(m1),
                Entry::SecondLook(m1),
                Domain::Observer(m1),
            ),
            (
                Piece::Vote(Hart::H3),
                Entry::Vote(Hart::H3),
                Domain::HartKernel(Hart::H3),
            ),
            (
                Piece::Record(Hart::H1),
                Entry::Record(Hart::H1),
                Domain::HartKernel(Hart::H1),
            ),
            (
                Piece::Repair(Hart::H2),
                Entry::Repair(Hart::H2),
                Domain::HartKernel(Hart::H2),
            ),
            (
                Piece::MemberRepair(Third::One),
                Entry::Repair(Hart::H2),
                Domain::Observer(m1),
            ),
        ];
        for (piece, entry, domain) in cases {
            assert_eq!(piece.entry(), entry, "{piece:?}");
            assert_eq!(piece.phase(), entry.phase(), "{piece:?}");
            assert_eq!(piece.hart(), entry.hart(), "{piece:?}");
            assert_eq!(piece.domain(), domain, "{piece:?}");
        }
    }

    /// Whether `piece` is one of the kernel's own, written out from the table of pieces in
    /// `spaces.md` and not taken from the code: a doing's check and fill and its copy, a
    /// vote, a record, and repair's steps 1 to 3; and from `edge.md`, H0's drain and send.
    fn a_kernel_s(piece: Piece) -> bool {
        match piece {
            Piece::Drain
            | Piece::CheckAndFill(_)
            | Piece::Copy(_)
            | Piece::Send
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_) => true,
            Piece::FirstLook(_)
            | Piece::Step(_)
            | Piece::SecondLook(_)
            | Piece::MemberRepair(_) => false,
        }
    }

    /// Every piece runs in a hart's kernel or a user domain: there is no other kind of
    /// domain for one to run in.
    #[test]
    fn every_kernel_piece_runs_in_its_own_hart_s_kernel_and_every_other_in_a_user_domain() {
        let mut kernel_pieces = [0; 4];
        for entry in schedule() {
            for piece in pieces_of(entry) {
                if a_kernel_s(piece) {
                    assert_eq!(
                        piece.domain(),
                        Domain::HartKernel(piece.hart()),
                        "{piece:?}"
                    );
                    kernel_pieces[piece.hart().index()] += 1;
                } else {
                    assert!(piece.domain().is_user(), "{piece:?}");
                }
            }
        }
        // Each hart's vote, record and repair slice; H0 and H2 each a doing's check and fill
        // and its copy; H0 the drain and the send.
        assert_eq!(kernel_pieces, [7, 3, 5, 3]);
    }

    #[test]
    fn a_piece_writes_as_its_domain_on_its_own_hart() {
        for entry in schedule() {
            for piece in pieces_of(entry) {
                let writer = piece.writer();
                assert_eq!(writer.hart(), Some(piece.hart()), "{piece:?}");
                // No piece of the kernel's scope is in a program's domain.
                let want = match piece.domain() {
                    Domain::HartKernel(hart) => Writer::Kernel(hart),
                    Domain::Observer(seat) => Writer::Observer(seat),
                    Domain::Step(doing) => Writer::Step(doing),
                    Domain::Program(_) => Writer::Nobody,
                };
                assert_eq!(writer, want, "{piece:?}");
            }
        }
    }

    #[test]
    fn following_next_from_an_entry_s_first_piece_gives_its_pieces_in_order_and_ends() {
        for entry in schedule() {
            let want: [Option<Piece>; 4] = {
                let mut want = [None; 4];
                for (place, piece) in want.iter_mut().zip(pieces_of(entry)) {
                    *place = Some(piece);
                }
                want
            };
            let walked: [Option<Piece>; 4] = {
                let mut walked = [None; 4];
                let mut next = Some(entry.first_piece());
                for place in &mut walked {
                    *place = next;
                    next = next.and_then(Piece::next);
                }
                walked
            };
            assert_eq!(walked, want, "{entry:?}");
            for piece in pieces_of(entry) {
                assert!(
                    piece.next().is_none_or(|next| next.entry() == entry),
                    "{piece:?}"
                );
            }
        }
    }

    #[test]
    fn every_entry_begins_with_its_first_piece() {
        for entry in schedule() {
            let first = entry.first_piece();
            assert_eq!(first.entry(), entry);
            let first_domain_is_its_hart_s_kernel =
                first.domain() == Domain::HartKernel(entry.hart());
            let kernel_entry = matches!(
                entry,
                Entry::Drain
                    | Entry::Doing(_)
                    | Entry::Send
                    | Entry::Vote(_)
                    | Entry::Record(_)
                    | Entry::Repair(_)
            );
            assert_eq!(first_domain_is_its_hart_s_kernel, kernel_entry, "{entry:?}");
        }
    }
}
