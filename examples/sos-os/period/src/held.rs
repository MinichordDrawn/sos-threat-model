//! A piece of code or a page table as the rules ask of it: each question whether two of its
//! copies are equal is put to the store, which compares them where they lie. `harts.md`,
//! "No reference into the pages": a large thing is never copied out, and the rules ask
//! whether two are equal and are answered.
//!
//! A rule's answer is a plain `bool`, and a store can stop a piece. So a [`Held`] notes the
//! first stop any comparison meets in an [`Asked`] the piece owns, answers that comparison
//! as not equal, and asks the store nothing more; and the piece, once the rule has
//! answered, ends with that stop and makes nothing of the rule's answer. A rule's answer
//! is used only where every comparison it asked was made.

use crate::Store;
use core::cell::Cell;
use sos_parts::fixed::Fixed;
use sos_parts::map::Name;
use sos_rules::view::{Compare, FixedView};
use sos_types::Third;

/// The first stop met by a comparison a piece asked of its store, if any.
pub(crate) struct Asked<Stop> {
    stop: Cell<Option<Stop>>,
    met: Cell<bool>,
}

impl<Stop> Asked<Stop> {
    /// Nothing met yet.
    pub(crate) const fn new() -> Asked<Stop> {
        Asked {
            stop: Cell::new(None),
            met: Cell::new(false),
        }
    }

    /// Whether a stop has been met.
    fn met(&self) -> bool {
        self.met.get()
    }

    /// Notes `stop`, if it is the first.
    fn note(&self, stop: Stop) {
        if !self.met.get() {
            self.met.set(true);
            self.stop.set(Some(stop));
        }
    }

    /// The first stop met, which ends the piece, or nothing, and the rule's answer stands.
    pub(crate) fn end(self) -> Result<(), Stop> {
        match self.stop.into_inner() {
            Some(stop) => Err(stop),
            None => Ok(()),
        }
    }
}

/// A fixed thing, whose copies' comparisons are put to `store`.
pub(crate) struct Held<'s, S: Store> {
    store: &'s S,
    thing: Fixed,
    asked: &'s Asked<S::Stop>,
}

// Made by hand, so that a `Held` is `Copy` whatever the store is: it holds two borrows and
// a name.
impl<S: Store> Clone for Held<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Store> Copy for Held<'_, S> {}

impl<'s, S: Store> Held<'s, S> {
    /// `thing`, compared by `store`, any stop noted in `asked`.
    pub(crate) const fn new(store: &'s S, thing: Fixed, asked: &'s Asked<S::Stop>) -> Held<'s, S> {
        Held {
            store,
            thing,
            asked,
        }
    }

    /// The thing as the rules see it.
    pub(crate) fn view(&self) -> FixedView<'_> {
        FixedView::new(self.thing.id(), self)
    }

    /// Whether `a` and `b` are equal, as the store answers; not equal, with the stop noted,
    /// where it stops, or where a stop was met before.
    fn ask(&self, a: Name, b: Name) -> bool {
        if self.asked.met() {
            return false;
        }
        match self.store.equal(a, b) {
            Ok(equal) => equal,
            Err(stop) => {
                self.asked.note(stop);
                false
            }
        }
    }

    /// `member`'s reference of the thing.
    const fn reference(&self, member: Third) -> Name {
        Name::Reference {
            member,
            of: self.thing,
        }
    }
}

impl<S: Store> Compare for Held<'_, S> {
    fn thing_equals(&self, member: Third) -> bool {
        self.ask(Name::Fixed(self.thing), self.reference(member))
    }

    fn references_equal(&self, a: Third, b: Third) -> bool {
        self.ask(self.reference(a), self.reference(b))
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
    use crate::plain::{Plain, Stop};

    /// The first real thing: its references are copies of it at boot.
    fn thing() -> Fixed {
        Fixed::all().next().unwrap()
    }

    #[test]
    fn a_comparison_the_store_answers_is_its_answer_and_no_stop_is_noted() {
        let store = Plain::boot();
        let asked = Asked::new();
        let held = Held::new(&store, thing(), &asked);
        assert!(held.references_equal(Third::One, Third::Two));
        assert!(held.thing_equals(Third::Zero));
        assert_eq!(store.asked(), 2);
        assert_eq!(asked.end(), Ok(()));
    }

    #[test]
    fn a_comparison_the_store_stops_is_not_equal_and_the_store_is_asked_nothing_more() {
        let misread = Name::Fixed(thing());
        let store = Plain::boot().misreading(misread);
        let asked = Asked::new();
        let held = Held::new(&store, thing(), &asked);
        assert!(!held.thing_equals(Third::Zero));
        assert_eq!(store.asked(), 1);
        // The store would answer these two equal, as it does above: after a stop, neither
        // is asked of it, and each is not equal.
        assert!(!held.references_equal(Third::One, Third::Two));
        assert!(!held.thing_equals(Third::One));
        assert_eq!(store.asked(), 1);
        assert_eq!(asked.end(), Err(Stop::Place(misread)));
    }
}
