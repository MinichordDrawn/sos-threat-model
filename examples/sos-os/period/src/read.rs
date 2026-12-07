//! How a piece reads memory for the rules, through its store: the round numbers, a hart's
//! own copies of the answers and votes, its stage, the slots of the parts, and the pieces of
//! code and page tables. `design.md`, "The types": stored bytes are compared as bytes, and a
//! typed value exists only after `decode`; `harts.md`, "No reference into the pages".
//!
//! Nothing here is handed a reference into memory. A thing of one word, a round number or
//! a stage's period, is read once, by [`word`]. Every other small thing is copied out twice
//! into memory the piece owns, on its stack, by [`small`] and [`carried`], and comes back
//! as an [`Out`]: there, or not there where the two copies differ. What a thing not there
//! is, each reader says, in `there`. A piece of code, a page table or a reference of one is
//! never copied out: [`fixed`] gives what the rules ask whether two copies are equal,
//! answered by the store where they lie.
//!
//! Every read is of its place's length in the store's layout, and of no other: [`word`]
//! takes a place of one word, [`small`] one of its array's length, which is never one word,
//! [`carried`] one no longer than the largest part, which is never one word either, since a
//! part of one word does not build (`carry`), and a place of another length is
//! `WrongLength` before the store is reached. The largest copy out is the largest small thing, an answer or a vote,
//! eighteen bytes, or the largest part's bytes, whichever is longer: `carry::LARGEST` and
//! the counts of `types` bound every one when compiled.

use crate::carry::{pattern_of, Carried};
use crate::every::every;
use crate::held::{Asked, Held};
use crate::wanted::{Take, Wanted};
use crate::{Fault, Seen, Store};
use sos_parts::fixed::{Fixed, FIXED};
use sos_parts::layout::Layout;
use sos_parts::map::Name;
use sos_parts::paged::WORD_LEN;
use sos_parts::tables::{Row, PARTS};
use sos_rules::view::{PartView, SlotView};
use sos_types::{
    Hart, Instance, Round, Seat, Side, SlotId, Third, ANSWER_LEN, HARTS, INSTANCES, LABEL_LEN,
    OBSERVERS, SLOTS, VOTE_LEN,
};

/// A small thing copied out twice to memory the reader owns: there, where the two copies
/// agree, or not there, where they differ. What a thing not there is, its reader says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub(crate) enum Out<T> {
    /// The two copies agree, and this is the thing.
    There(T),
    /// The two copies differ.
    NotThere,
}

/// `WrongLength` unless `name`'s place is `length` bytes in the store's layout.
fn of_length<S: Store>(name: Name, length: usize) -> Result<(), Fault> {
    let place = S::Layout::length(name);
    if place == length {
        Ok(())
    } else {
        Err(Fault::WrongLength {
            name,
            length: place,
        })
    }
}

/// The thing of one word at `name`, read once: `WrongLength` if its place is not one word.
pub(crate) fn word<S: Store>(store: &S, name: Name) -> Result<[u8; WORD_LEN], S::Stop> {
    of_length::<S>(name, WORD_LEN)?;
    store.word(name)
}

/// The small thing at `name`, of `N` bytes, copied out twice: `WrongLength` if its place is
/// not `N` bytes. A thing of one word is read by [`word`], once.
pub(crate) fn small<S: Store, const N: usize>(
    store: &S,
    name: Name,
) -> Result<Out<[u8; N]>, S::Stop> {
    const { assert!(N != WORD_LEN, "a thing of one word is read once") };
    of_length::<S>(name, N)?;
    let mut into = [0; N];
    Ok(match store.twice(name, &mut into)? {
        Seen::There => Out::There(into),
        Seen::NotThere => Out::NotThere,
    })
}

/// The small thing at `name`, as long as its place, copied out twice into storage for the
/// largest part: `WrongLength` if its place is longer.
pub(crate) fn carried<S: Store>(store: &S, name: Name) -> Result<Out<Carried>, S::Stop> {
    let mut carried = Carried::empty(name, S::Layout::length(name))?;
    Ok(match store.twice(name, carried.of_mut(name)?)? {
        Seen::There => Out::There(carried),
        Seen::NotThere => Out::NotThere,
    })
}

/// The four round numbers, in hart order.
pub(crate) fn rounds<S: Store>(store: &S) -> Result<[Round; HARTS], S::Stop> {
    every(Hart::ALL.map(|hart| round(store, hart)))
}

/// `hart`'s round number.
pub(crate) fn round<S: Store>(store: &S, hart: Hart) -> Result<Round, S::Stop> {
    Ok(Round::decode(&word(store, Name::Round(hart))?))
}

/// `hart`'s own copies of the four first answers, in seat order.
pub(crate) fn firsts<S: Store>(
    store: &S,
    hart: Hart,
) -> Result<[Out<[u8; ANSWER_LEN]>; OBSERVERS], S::Stop> {
    every(Seat::ALL.map(|by| small(store, Name::First { by, copy: hart })))
}

/// `hart`'s own copies of the four second answers, in seat order.
pub(crate) fn seconds<S: Store>(
    store: &S,
    hart: Hart,
) -> Result<[Out<[u8; ANSWER_LEN]>; OBSERVERS], S::Stop> {
    every(Seat::ALL.map(|by| small(store, Name::Second { by, copy: hart })))
}

/// `hart`'s own copies of the four votes, in hart order.
pub(crate) fn votes<S: Store>(
    store: &S,
    hart: Hart,
) -> Result<[Out<[u8; VOTE_LEN]>; HARTS], S::Stop> {
    every(Hart::ALL.map(|by| small(store, Name::Vote { by, copy: hart })))
}

/// A slot as a piece copied it out: its label and its bytes, each copied twice where the
/// piece copied it, and its part's row, whose size its bytes are.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlotCopy {
    row: Row,
    label: Option<Out<[u8; LABEL_LEN]>>,
    bytes: Option<Out<Carried>>,
}

impl SlotCopy {
    /// The slot as the rules see it, over the copies. A slot whose label was not copied
    /// out, or whose label or bytes are not there, is a slot not there, which `there` says;
    /// bytes not copied out under a label that was are the pattern, which no rule that
    /// looks only at the label reads. `NoView` where its bytes are past the largest part,
    /// which the map never gives.
    pub(crate) fn view(&self) -> Result<SlotView<'_>, Fault> {
        let part = self.row.part_row();
        let size = part.size();
        let view = match (&self.label, &self.bytes) {
            (Some(Out::There(label)), Some(Out::There(bytes))) => {
                bytes.bytes().map(|bytes| SlotView::new(label, bytes))
            }
            (Some(Out::There(label)), None) => {
                pattern_of(size).map(|bytes| SlotView::new(label, bytes))
            }
            _ => crate::there::slot(size),
        };
        view.ok_or(Fault::NoView(part.part()))
    }

    /// The label's bytes and the slot's bytes, where both were copied out and are there.
    pub(crate) fn there(&self) -> Option<(&[u8; LABEL_LEN], &[u8])> {
        match (&self.label, &self.bytes) {
            (Some(Out::There(label)), Some(Out::There(bytes))) => Some((label, bytes.bytes()?)),
            _ => None,
        }
    }
}

/// Slot `slot` of `instance` of `row`'s part, copied out as `take` says: nothing, its
/// label, or its label and then its bytes.
pub(crate) fn slot<S: Store>(
    store: &S,
    (row, instance, slot): (Row, Instance, SlotId),
    take: Take,
) -> Result<SlotCopy, S::Stop> {
    let label_name = Name::Label {
        row,
        instance,
        slot,
    };
    let bytes_name = Name::Bytes {
        row,
        instance,
        slot,
    };
    let (label, bytes) = match take {
        Take::Nothing => (None, None),
        Take::Label => (Some(small(store, label_name)?), None),
        Take::Whole => (
            Some(small(store, label_name)?),
            Some(carried(store, bytes_name)?),
        ),
    };
    Ok(SlotCopy { row, label, bytes })
}

/// `side`'s slot `slot` of every part, in table order, copied out whole: what a step reads.
pub(crate) fn side_slots<S: Store>(
    store: &S,
    side: Side,
    slot: SlotId,
) -> Result<[SlotCopy; PARTS], S::Stop> {
    every(Row::all().map(|row| self::slot(store, (row, Instance::Side(side), slot), Take::Whole)))
}

/// The views of `slots`, in their order.
pub(crate) fn slot_views<const N: usize>(
    slots: &[SlotCopy; N],
) -> Result<[SlotView<'_>; N], Fault> {
    every(slots.iter().map(SlotCopy::view))
}

/// A part copied out: its row, and both slots of all its instances.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PartCopy {
    row: Row,
    slots: [[SlotCopy; SLOTS]; INSTANCES],
}

impl PartCopy {
    /// The part as the rules see it, over the copies: `NoView` if a slot's bytes are not
    /// the part's size, which the layout never gives.
    pub(crate) fn view(&self) -> Result<PartView<'_>, Fault> {
        let slots = every(
            self.slots
                .iter()
                .map(|pair| every(pair.iter().map(SlotCopy::view))),
        )?;
        let row = *self.row.part_row();
        PartView::new(row, slots).ok_or(Fault::NoView(row.part()))
    }

    /// Slot `slot` of `instance`, as it was copied out: the same copy the rules were
    /// handed in [`PartCopy::view`].
    pub(crate) fn slot(&self, instance: Instance, slot: SlotId) -> Option<&SlotCopy> {
        self.slots.get(instance.index())?.get(slot.index())
    }
}

/// `row`'s part, each slot of each instance copied out as `wanted` says, and no other.
pub(crate) fn part<S: Store>(store: &S, row: Row, wanted: &Wanted) -> Result<PartCopy, S::Stop> {
    let slots = every(Instance::ALL.map(|instance| {
        every(
            SlotId::ALL
                .map(|which| slot(store, (row, instance, which), wanted.take(instance, which))),
        )
    }))?;
    Ok(PartCopy { row, slots })
}

/// Every part, in table order, each copied out as `wanted` says.
pub(crate) fn parts<S: Store>(store: &S, wanted: &Wanted) -> Result<[PartCopy; PARTS], S::Stop> {
    every(Row::all().map(|row| part(store, row, wanted)))
}

/// The views of `parts`, in their order.
pub(crate) fn part_views(parts: &[PartCopy; PARTS]) -> Result<[PartView<'_>; PARTS], Fault> {
    every(parts.iter().map(PartCopy::view))
}

/// A fixed thing as the rules ask of it: `held`, answered by the store where its copies
/// lie, any stop noted in `asked`. `WrongLength` unless the thing and every member's
/// reference of it are one length in the store's layout: no comparison is made of two
/// lengths.
pub(crate) fn fixed<'s, S: Store>(
    store: &'s S,
    thing: Fixed,
    asked: &'s Asked<S::Stop>,
) -> Result<Held<'s, S>, S::Stop> {
    let length = S::Layout::length(Name::Fixed(thing));
    for member in Third::ALL {
        of_length::<S>(Name::Reference { member, of: thing }, length)?;
    }
    Ok(Held::new(store, thing, asked))
}

/// Every fixed thing as `fixed` gives it, in id order.
pub(crate) fn every_fixed<'s, S: Store>(
    store: &'s S,
    asked: &'s Asked<S::Stop>,
) -> Result<[Held<'s, S>; FIXED], S::Stop> {
    every(Fixed::all().map(|thing| fixed(store, thing, asked)))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::plain::{Plain, Stop};
    use sos_parts::input::INPUT_LEN;

    #[test]
    fn a_read_of_a_place_its_store_holds_at_another_length_is_refused() {
        let before = Plain::boot();
        let mut refused = 0;
        for name in Name::all() {
            for store in [before.misreading(name), before.overreading(name)] {
                let got = match name {
                    Name::Round(_) | Name::StagePeriod(_) => word(&store, name).map(|_| ()),
                    Name::Label { .. } => small::<Plain, LABEL_LEN>(&store, name).map(|_| ()),
                    Name::First { .. } | Name::Second { .. } => {
                        small::<Plain, ANSWER_LEN>(&store, name).map(|_| ())
                    }
                    Name::Vote { .. } => small::<Plain, VOTE_LEN>(&store, name).map(|_| ()),
                    Name::Bytes { .. } | Name::Stage(_) => carried(&store, name).map(|_| ()),
                    Name::Input(_) => small::<Plain, INPUT_LEN>(&store, name).map(|_| ()),
                    Name::Fixed(thing) | Name::Reference { of: thing, .. } => {
                        store.equal(Name::Fixed(thing), name).map(|_| ())
                    }
                };
                assert_eq!(got, Err(Stop::Place(name)), "{name:?}");
                refused += 1;
            }
        }
        assert_eq!(refused, 2 * Name::all().count());
    }

    #[test]
    fn a_place_not_of_the_length_asked_is_refused_before_the_store_is_reached() {
        let store = Plain::boot();
        let round = Name::Round(Hart::H0);
        let answer = Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        assert_eq!(
            word(&store, answer),
            Err(Stop::Fault(Fault::WrongLength {
                name: answer,
                length: ANSWER_LEN
            }))
        );
        assert_eq!(
            small::<Plain, VOTE_LEN>(
                &store,
                Name::Label {
                    row: Row::all().next().unwrap(),
                    instance: Instance::Side(Side::A),
                    slot: SlotId::Zero
                }
            )
            .map(|_| ()),
            Err(Stop::Fault(Fault::WrongLength {
                name: Name::Label {
                    row: Row::all().next().unwrap(),
                    instance: Instance::Side(Side::A),
                    slot: SlotId::Zero
                },
                length: LABEL_LEN
            }))
        );
        assert_eq!(store.asked(), 0);
        assert!(word(&store, round).is_ok());
        assert_eq!(store.asked(), 1);
    }

    #[test]
    fn a_small_thing_whose_two_copies_differ_is_not_there_and_one_word_is_read_once() {
        let answer = Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        let store = Plain::boot().not_there(answer);
        assert_eq!(
            small::<Plain, ANSWER_LEN>(&store, answer),
            Ok(Out::NotThere)
        );
        let other = Name::Second {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        assert!(matches!(
            small::<Plain, ANSWER_LEN>(&store, other),
            Ok(Out::There(_))
        ));
        assert_eq!(
            store.last_asked(),
            Some(crate::plain::Asked::Twice(other, ANSWER_LEN))
        );
        let round = Name::Round(Hart::H2);
        assert!(word(&store, round).is_ok());
        assert_eq!(store.last_asked(), Some(crate::plain::Asked::Word(round)));
    }
}
