//! What a piece touched, noted for the simulator's tests: every name it read and every name
//! it wrote, through the store it ran over. `spaces.md`, "What each domain can touch";
//! `harts.md`, "What each kernel can touch". Built for the tests alone: the simulator keeps
//! none of it when it runs faults.
//!
//! A [`Noting`] is made for one piece, over the store that piece runs over, and hands every
//! read, comparison, write and copy on to that store, noting each name first. It is made
//! with the piece, so every name it notes is that piece's, and it gives back one [`Touched`]
//! when it is used up. A write or copy is noted as it is asked, before the store makes it,
//! so a piece is held to what it asks, a write the store then cuts at its limit among it.
//! Nothing the simulator reads for its own notes, and no hand, goes through it.

use core::cell::RefCell;
use sos_parts::map::Name;
use sos_parts::paged::WORD_LEN;
use sos_period::{Copying, Piece, Seen, Store, Writing};

/// What one piece read and wrote, each name in the order it was met.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Touched {
    /// The piece.
    pub(crate) piece: Piece,
    /// Every name it read: a word, a copy out, either side of a comparison, or the place a
    /// copy was made from.
    pub(crate) read: Vec<Name>,
    /// Every name it wrote: a write, or the place a copy was made to.
    pub(crate) written: Vec<Name>,
}

/// A store over another, for one piece, that notes every name the piece touches through it.
pub(crate) struct Noting<'s, S: Store> {
    /// The store the piece runs over.
    store: &'s mut S,
    /// The piece.
    piece: Piece,
    /// The names read so far. A read takes the store by shared reference, so the list is in
    /// a cell.
    read: RefCell<Vec<Name>>,
    /// The names written so far.
    written: Vec<Name>,
}

impl<'s, S: Store> Noting<'s, S> {
    /// A store over `store` for `piece`, which has touched nothing yet.
    pub(crate) fn new(store: &'s mut S, piece: Piece) -> Noting<'s, S> {
        Noting {
            store,
            piece,
            read: RefCell::new(Vec::new()),
            written: Vec::new(),
        }
    }

    /// What the piece touched, used up.
    pub(crate) fn touched(self) -> Touched {
        Touched {
            piece: self.piece,
            read: self.read.into_inner(),
            written: self.written,
        }
    }

    /// Notes `name` as read.
    fn reads(&self, name: Name) {
        self.read.borrow_mut().push(name);
    }
}

impl<S: Store> Store for Noting<'_, S> {
    type Stop = S::Stop;
    type Layout = S::Layout;

    fn word(&self, name: Name) -> Result<[u8; WORD_LEN], S::Stop> {
        self.reads(name);
        self.store.word(name)
    }

    fn twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, S::Stop> {
        self.reads(name);
        self.store.twice(name, into)
    }

    fn equal(&self, a: Name, b: Name) -> Result<bool, S::Stop> {
        self.reads(a);
        self.reads(b);
        self.store.equal(a, b)
    }

    fn write(&mut self, writing: Writing<'_>) -> Result<(), S::Stop> {
        self.written.push(writing.name());
        self.store.write(writing)
    }

    fn copy(&mut self, copying: Copying) -> Result<(), S::Stop> {
        self.reads(copying.from());
        self.written.push(copying.to());
        self.store.copy(copying)
    }

    fn way_in(&mut self, into: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, S::Stop> {
        self.store.way_in(into)
    }
}

/// Tests of the store that notes, itself: each way it is asked to read notes every name it
/// is handed; one known piece in one clean period is noted reading and writing every place
/// `protocol.md` gives it, written out here by hand, and no other; and a copy is noted
/// writing the place it copies to.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::outcome::Limit;
    use crate::{Entry, Machine};
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::layout::Packed;
    use sos_parts::tables::{Doing, Row};
    use sos_period::Fault;
    use sos_types::{Hart, Instance, Seat, Side, SlotId, Third, ANSWER_LEN};

    /// A store that answers every read and makes every write and copy with nothing behind
    /// it, so that what is noted is the noting store's alone.
    struct Answering;

    impl Store for Answering {
        type Stop = Fault;
        type Layout = Packed;

        fn word(&self, _: Name) -> Result<[u8; WORD_LEN], Fault> {
            Ok([0; WORD_LEN])
        }

        fn twice(&self, _: Name, _: &mut [u8]) -> Result<Seen, Fault> {
            Ok(Seen::There)
        }

        fn equal(&self, _: Name, _: Name) -> Result<bool, Fault> {
            Ok(true)
        }

        fn write(&mut self, _: Writing<'_>) -> Result<(), Fault> {
            Ok(())
        }

        fn copy(&mut self, _: Copying) -> Result<(), Fault> {
            Ok(())
        }

        fn way_in(&mut self, _: &mut [u8; sos_parts::input::TYPED]) -> Result<usize, Fault> {
            Ok(0)
        }
    }

    /// Any piece: the store notes for whichever it is made with.
    const PIECE: Piece = Piece::Vote(Hart::H0);

    #[test]
    fn a_word_read_through_the_store_is_noted_as_read() {
        let mut answering = Answering;
        let noting = Noting::new(&mut answering, PIECE);
        let round = Name::Round(Hart::H1);
        noting.word(round).unwrap();
        let touched = noting.touched();
        assert_eq!(touched.read, vec![round]);
        assert_eq!(touched.written, Vec::new());
    }

    #[test]
    fn a_copy_out_made_twice_through_the_store_is_noted_as_read() {
        let mut answering = Answering;
        let noting = Noting::new(&mut answering, PIECE);
        let answer = Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        assert_eq!(noting.twice(answer, &mut [0; ANSWER_LEN]), Ok(Seen::There));
        let touched = noting.touched();
        assert_eq!(touched.read, vec![answer]);
        assert_eq!(touched.written, Vec::new());
    }

    #[test]
    fn both_names_a_comparison_is_asked_of_are_noted_as_read() {
        let mut answering = Answering;
        let noting = Noting::new(&mut answering, PIECE);
        let thing = Fixed::all().next().unwrap();
        let (a, b) = (
            Name::Fixed(thing),
            Name::Reference {
                member: Third::One,
                of: thing,
            },
        );
        assert_eq!(noting.equal(a, b), Ok(true));
        let touched = noting.touched();
        assert_eq!(touched.read, vec![a, b]);
        assert_eq!(touched.written, Vec::new());
    }

    /// Side A's doing of the one part, which the step table gives H0, as `protocol.md`,
    /// "Who is where", has side A on H0 and H1.
    fn side_a() -> Doing {
        Doing::new(Row::all().next().unwrap(), Side::A)
    }

    /// `names`, in the order of their places in the map, each as often as it is there.
    fn in_map_order(mut names: Vec<Name>) -> Vec<Name> {
        names.sort_by_key(|name| name.place().offset());
        names
    }

    #[test]
    fn the_copy_of_side_a_in_a_clean_period_is_noted_reading_and_writing_every_place_protocol_md_gives(
    ) {
        let doing = side_a();
        let mut machine = Machine::boot().unwrap();
        let outcomes = machine.clean_period().unwrap();
        let outcome = outcomes
            .iter()
            .find(|outcome| outcome.entry == Entry::Doing(doing))
            .unwrap();
        let copy = outcome
            .touched
            .iter()
            .find(|touched| touched.piece == Piece::Copy(doing))
            .unwrap();
        // Period 1 from boot: every hart holds round 0, whose slot is slot 0, and the copy
        // writes slot 1. Written out from `protocol.md`, "One period", steps 2 and 3, and
        // not from the store.
        let (r, next) = (SlotId::Zero, SlotId::One);
        let side = Instance::Side(Side::A);
        // The gate: H0's round number and its own copies of the four first answers. Then
        // the label of side A's slot r of each part, the stage's period, and the stage.
        let mut read = vec![Name::Round(Hart::H0)];
        read.extend(Seat::ALL.map(|by| Name::First { by, copy: Hart::H0 }));
        read.extend(Row::all().map(|row| Name::Label {
            row,
            instance: side,
            slot: r,
        }));
        read.push(Name::StagePeriod(doing));
        read.push(Name::Stage(doing));
        assert_eq!(in_map_order(copy.read.clone()), in_map_order(read));
        // Side A's slot r + 1 of the doing's part: its bytes first, then its label.
        let row = doing.row();
        let written = vec![
            Name::Bytes {
                row,
                instance: side,
                slot: next,
            },
            Name::Label {
                row,
                instance: side,
                slot: next,
            },
        ];
        assert_eq!(copy.written, written);
    }

    #[test]
    fn the_place_a_repair_copies_a_step_s_code_back_to_is_noted_as_written() {
        let doing = side_a();
        let mut machine = Machine::boot().unwrap();
        let boot = machine.clone();
        machine.clean_period().unwrap();
        // Side A's step's code, one byte turned over by hand after a clean period.
        let code = Name::Fixed(Fixed::of(Owner::Doing(doing), Kind::Code).unwrap());
        let mut changed = machine.read(code).unwrap().to_vec();
        changed[0] ^= 0xFF;
        machine.put_by_hand(code, &changed).unwrap();
        machine.tick().unwrap();
        // H0, which does side A, puts it right in its repair slice, from the references,
        // and writes nothing else: `protocol.md`, "One period", step 7.
        let outcome = machine.run(Entry::Repair(Hart::H0), Limit::Whole);
        assert_eq!(machine.read(code), boot.read(code), "not copied back");
        let repair = outcome
            .touched
            .iter()
            .find(|touched| touched.piece == Piece::Repair(Hart::H0))
            .unwrap();
        assert_eq!(repair.written, vec![code]);
    }
}
