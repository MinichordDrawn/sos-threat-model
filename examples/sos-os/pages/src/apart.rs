//! Two places that share no byte: the place a copy reads and the place it writes.
//! `spaces.md`, "Code and page tables become real": a copy back is one write of the whole
//! thing, from where the reference lies, through the one routine.
//!
//! The memory hands a copy both places at once, one to read and one to write, and those two
//! slices may not share a byte. An [`Apart`] is the only thing [`Pages::pair`] takes for
//! them, and it is made only here, by [`Apart::of`], after asking [`Place::meets`]: so no
//! memory, the machine's or the tests', is ever asked for two places that meet, and that is
//! said once, here, where the tests on the host run it, and not in each memory.
//!
//! [`Pages::pair`]: crate::pages::Pages::pair

use crate::place::Place;

/// Two places that share no byte: `from`, which a copy reads, and `to`, which it writes.
/// Made only by [`Apart::of`], in this crate, and neither `Clone` nor `Copy`, so it is good
/// for the one asking it was made for. Nothing outside the crate can make one:
///
/// ```compile_fail,E0624
/// use sos_pages::apart::Apart;
/// use sos_pages::place::Place;
/// use sos_parts::map::Name;
/// let place = Place::of(Name::Round(sos_types::Hart::H0));
/// let _ = Apart::of(place, place);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Apart {
    from: Place,
    to: Place,
}

impl Apart {
    /// `from` and `to`, if they share no byte, or `None` where they meet.
    pub(crate) fn of(from: Place, to: Place) -> Option<Apart> {
        (!from.meets(to)).then_some(Apart { from, to })
    }

    /// The place a copy reads.
    pub const fn from(&self) -> Place {
        self.from
    }

    /// The place a copy writes, which shares no byte with [`Apart::from`].
    pub const fn to(&self) -> Place {
        self.to
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::domain::Domain;
    use sos_parts::map::Name;
    use sos_parts::page::PAGE_TABLE_PAGES;

    /// Every place there is: every name's, and every page of every domain's page table.
    fn every_place() -> impl Iterator<Item = Place> {
        let tables = Domain::all().flat_map(|domain| {
            (0..PAGE_TABLE_PAGES).map(move |nth| Place::of_table(domain, nth).unwrap())
        });
        Name::all().map(Place::of).chain(tables)
    }

    #[test]
    fn two_places_are_apart_exactly_where_they_do_not_meet_and_keep_their_order() {
        for from in every_place() {
            for to in every_place() {
                match Apart::of(from, to) {
                    Some(apart) => {
                        assert!(!from.meets(to), "{from:?} {to:?}");
                        assert_eq!((apart.from(), apart.to()), (from, to));
                    }
                    None => assert!(from.meets(to), "{from:?} {to:?}"),
                }
            }
        }
    }
}
