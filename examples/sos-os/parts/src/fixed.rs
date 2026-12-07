//! The fixed things: every piece of code and every page table of the scope, each with its
//! `FixedId`, and what a member's first look is handed of them. `protocol.md`, "Everything
//! that is stored", the last three rows, and "One period", step 1; `design.md`, "The
//! checks".
//!
//! A fixed thing is named by whose it is and which of the two it is. Its id is given once,
//! when [`Fixed::all`] goes through them in their fixed order, and a `Fixed` carries it, so
//! the id of a name is a field read and cannot miss. Only this module makes a `Fixed`, so
//! every one is a thing of the scope with its own id.

use crate::domain::Domain;
use crate::map::cell;
use crate::tables::{Doing, Row, STEPS};
use sos_rules::looks;
use sos_rules::view::FixedView;
use sos_types::{
    FixedId, Hart, Seat, Side, Third, CODE_AND_PAGE_TABLE, FIXED_IDS, HARTS, OBSERVERS, SIDES,
};

/// How many fixed things the scope has: a piece of code and a page table for each
/// observer, for each step on each side, and for each hart's kernel.
pub const FIXED: usize = CODE_AND_PAGE_TABLE * (OBSERVERS + SIDES * STEPS + HARTS);

// Every fixed thing of the scope has a `FixedId`.
const _: () = assert!(
    FIXED <= FIXED_IDS,
    "the scope has more fixed things than ids"
);

/// Which of an owner's two fixed things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Its code.
    Code,
    /// Its page table.
    PageTable,
}

impl Kind {
    /// Both kinds, in the order their ids are given.
    pub const ALL: [Kind; CODE_AND_PAGE_TABLE] = [Kind::Code, Kind::PageTable];
}

/// Whose a fixed thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// An observer of the kernel's ring.
    Observer(Seat),
    /// A step, on one side.
    Doing(Doing),
    /// A hart's kernel.
    Kernel(Hart),
}

impl Owner {
    /// Every owner, in the order their fixed things' ids are given: the observers in seat
    /// order, then the doings in table order and side order, then the harts' kernels.
    pub fn all() -> impl Iterator<Item = Owner> {
        Seat::ALL
            .into_iter()
            .map(Owner::Observer)
            .chain(Doing::all().map(Owner::Doing))
            .chain(Hart::ALL.into_iter().map(Owner::Kernel))
    }

    /// The owner of the kernel's scope whose code and page table `domain` runs on: an
    /// observer's, a doing's step's or a hart's kernel's, each its own. `None` for a
    /// program's domain, whose code and page table are a program's fixed things, with ids of
    /// their own (`program::Fixed`).
    pub const fn of(domain: Domain) -> Option<Owner> {
        match domain {
            Domain::HartKernel(hart) => Some(Owner::Kernel(hart)),
            Domain::Observer(seat) => Some(Owner::Observer(seat)),
            Domain::Step(doing) => Some(Owner::Doing(doing)),
            Domain::Program(_) => None,
        }
    }

    /// The domain that runs on its code and page table, the other way of [`Owner::of`].
    pub const fn domain(self) -> Domain {
        match self {
            Owner::Kernel(hart) => Domain::HartKernel(hart),
            Owner::Observer(seat) => Domain::Observer(seat),
            Owner::Doing(doing) => Domain::Step(doing),
        }
    }

    /// The owner at place `number` of [`Owner::all`], or `None` past its end: worked out
    /// from the counts of each kind of owner, in the same order, and not by going through
    /// them. A test holds the two to each other.
    fn nth(number: usize) -> Option<Owner> {
        if let Some(seat) = Seat::from_index(number) {
            return Some(Owner::Observer(seat));
        }
        let doing = number.checked_sub(OBSERVERS)?;
        let doings = SIDES.saturating_mul(STEPS);
        if doing < doings {
            let (row, side) = cell(doing, SIDES)?;
            let doing = Doing::new(Row::all().nth(row)?, Side::from_index(side)?);
            return Some(Owner::Doing(doing));
        }
        Hart::from_index(doing.checked_sub(doings)?).map(Owner::Kernel)
    }
}

/// A piece of code or a page table of the scope, with its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixed {
    id: FixedId,
    owner: Owner,
    kind: Kind,
}

impl Fixed {
    /// Every fixed thing, in the order of their ids, from zero: each owner of
    /// [`Owner::all`] in turn, its code and then its page table.
    pub fn all() -> impl Iterator<Item = Fixed> {
        Owner::all()
            .flat_map(|owner| Kind::ALL.map(|kind| (owner, kind)))
            .zip((0..FIXED_IDS).map_while(FixedId::new))
            .map(|((owner, kind), id)| Fixed { id, owner, kind })
    }

    /// The fixed thing whose id is `id`, or `None` if the scope has none: an id at or past
    /// [`FIXED`]. A thing's id is its place in [`Fixed::all`], each owner's code and then its
    /// page table, so its owner and its kind are worked out from the id, by the same order,
    /// with no search: the step a look and a page table's building take for every page.
    pub fn from_id(id: FixedId) -> Option<Fixed> {
        let (owner, kind) = cell(id.index(), CODE_AND_PAGE_TABLE)?;
        let kind = *Kind::ALL.get(kind)?;
        let owner = Owner::nth(owner)?;
        Some(Fixed { id, owner, kind })
    }

    /// The fixed thing of `owner` of kind `kind`, or `None` if the scope has no such
    /// owner.
    pub fn of(owner: Owner, kind: Kind) -> Option<Fixed> {
        Fixed::all().find(|fixed| fixed.owner == owner && fixed.kind == kind)
    }

    /// Its id.
    pub const fn id(self) -> FixedId {
        self.id
    }

    /// Whose it is.
    pub const fn owner(self) -> Owner {
        self.owner
    }

    /// Which of its owner's two it is.
    pub const fn kind(self) -> Kind {
        self.kind
    }

    /// The observer this thing is its own for, if any: an observer's code and page table
    /// are its own, and a member checks every fixed thing but its own.
    pub const fn own_of(self) -> Option<Seat> {
        match self.owner {
            Owner::Observer(seat) => Some(seat),
            Owner::Doing(_) | Owner::Kernel(_) => None,
        }
    }

    /// The hart that writes this thing in repair, or `None` where nobody does. In work
    /// nobody writes a fixed thing. In repair an observer's are written by the hart that
    /// carries it, and a step's on a side by the hart the step table names for that side.
    /// A hart's own kernel code and page table are never written from inside.
    pub const fn repair_writer(self) -> Option<Hart> {
        match self.owner {
            Owner::Observer(seat) => Some(seat.hart()),
            Owner::Doing(doing) => Some(doing.hart()),
            Owner::Kernel(_) => None,
        }
    }
}

/// What a member's first look is handed: the views of every fixed thing of the scope, in
/// id order, each marked as the member's own or not, from [`Fixed::own_of`]. The member's
/// own code and page table are marked `Own`, and every other thing `Other`.
///
/// The caller hands the views and this gives the marks, so no caller has a word of its
/// own for which things are a member's. The array's length is [`FIXED`], so the look is
/// handed every fixed thing of the scope and no other. Each view is marked by its own id,
/// so a view handed out of order is still marked as its own thing is.
pub fn handed<'a>(member: Third, views: [FixedView<'a>; FIXED]) -> [looks::Fixed<'a>; FIXED] {
    let seat = Seat::Member(member);
    views.map(|view| {
        let own = Fixed::from_id(view.id()).and_then(Fixed::own_of) == Some(seat);
        if own {
            looks::Fixed::Own(view)
        } else {
            looks::Fixed::Other(view)
        }
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::tables::Row;
    use sos_rules::view::Compare;
    use sos_types::Side;

    #[test]
    fn the_scope_has_a_code_and_a_page_table_for_each_observer_doing_and_kernel() {
        let (observers, steps, sides, harts) = (4, 1, 2, 4);
        assert_eq!(FIXED, 2 * (observers + sides * steps + harts));
        assert_eq!(FIXED, 20);
    }

    #[test]
    fn every_id_from_zero_to_their_number_is_named_once_in_the_fixed_order() {
        let mut expected = [None; FIXED];
        let mut at = 0;
        let doings = Row::all().flat_map(|row| Side::ALL.map(|side| Doing::new(row, side)));
        let owners = Seat::ALL
            .map(Owner::Observer)
            .into_iter()
            .chain(doings.map(Owner::Doing))
            .chain(Hart::ALL.map(Owner::Kernel));
        for owner in owners {
            for kind in [Kind::Code, Kind::PageTable] {
                expected[at] = Some((owner, kind));
                at += 1;
            }
        }
        assert_eq!(at, FIXED);
        let mut count = 0;
        for (index, fixed) in Fixed::all().enumerate() {
            assert_eq!(fixed.id().index(), index);
            assert_eq!(Some((fixed.owner(), fixed.kind())), expected[index]);
            let named = Fixed::all()
                .filter(|other| other.id() == fixed.id())
                .count();
            assert_eq!(named, 1, "{fixed:?}");
            count += 1;
        }
        assert_eq!(count, FIXED);
    }

    #[test]
    fn each_owner_worked_out_from_its_place_is_the_one_at_that_place() {
        let mut count = 0;
        for (number, owner) in Owner::all().enumerate() {
            assert_eq!(Owner::nth(number), Some(owner), "{number}");
            count += 1;
        }
        assert_eq!(Owner::nth(count), None);
        assert_eq!(Owner::nth(usize::MAX), None);
        for index in 0..FIXED_IDS {
            let id = FixedId::new(index).unwrap();
            assert_eq!(Fixed::from_id(id), Fixed::all().nth(index), "{index}");
        }
    }

    /// Every domain of the kernel's scope runs on its own owner's code and table, and a
    /// program's domain on none of the kernel's scope's: its code and table are the
    /// program's fixed things.
    #[test]
    fn every_domain_runs_on_its_own_owner_s_code_and_table_and_every_owner_has_its_domain() {
        let mut met = 0;
        for domain in crate::domain::Domain::all() {
            let Some(owner) = Owner::of(domain) else {
                assert!(
                    matches!(domain, crate::domain::Domain::Program(_)),
                    "{domain:?}"
                );
                continue;
            };
            assert_eq!(owner.domain(), domain, "{domain:?}");
            assert!(Owner::all().any(|each| each == owner), "{domain:?}");
            met += 1;
        }
        assert_eq!(met, Owner::all().count());
        for owner in Owner::all() {
            assert_eq!(Owner::of(owner.domain()), Some(owner), "{owner:?}");
        }
    }

    #[test]
    fn the_name_and_the_id_undo_each_other() {
        for fixed in Fixed::all() {
            assert_eq!(Fixed::from_id(fixed.id()), Some(fixed));
            assert_eq!(Fixed::of(fixed.owner(), fixed.kind()), Some(fixed));
        }
        for index in 0..FIXED {
            let id = FixedId::new(index).unwrap();
            assert_eq!(Fixed::from_id(id).map(Fixed::id), Some(id));
        }
        for past in FIXED..FIXED_IDS {
            assert_eq!(Fixed::from_id(FixedId::new(past).unwrap()), None, "{past}");
        }
    }

    #[test]
    fn each_observer_has_exactly_two_that_are_its_own_its_code_and_its_page_table() {
        for seat in Seat::ALL {
            let own = Fixed::all().filter(|fixed| fixed.own_of() == Some(seat));
            let mut kinds = own.map(|fixed| (fixed.owner(), fixed.kind()));
            assert_eq!(kinds.next(), Some((Owner::Observer(seat), Kind::Code)));
            assert_eq!(kinds.next(), Some((Owner::Observer(seat), Kind::PageTable)));
            assert_eq!(kinds.next(), None, "{seat:?}");
        }
        for fixed in Fixed::all() {
            let is_an_observer_s = matches!(fixed.owner(), Owner::Observer(_));
            assert_eq!(fixed.own_of().is_some(), is_an_observer_s, "{fixed:?}");
        }
    }

    /// A fixed thing whose copies are all equal: the look is handed what it asks, and these
    /// tests ask it nothing.
    struct Alike;

    impl Compare for Alike {
        fn thing_equals(&self, _: Third) -> bool {
            true
        }

        fn references_equal(&self, _: Third, _: Third) -> bool {
            true
        }
    }

    /// A view of every fixed thing, in id order.
    fn views() -> [FixedView<'static>; FIXED] {
        let mut things = Fixed::all();
        core::array::from_fn(|_| FixedView::new(things.next().unwrap().id(), &Alike))
    }

    #[test]
    fn a_member_s_first_look_is_handed_its_own_two_things_marked_as_its_own_and_no_other() {
        for me in Third::ALL {
            let handed = handed(me, views());
            let mut own = 0;
            for (thing, given) in Fixed::all().zip(handed) {
                let (marked_own, view) = match given {
                    looks::Fixed::Own(view) => (true, view),
                    looks::Fixed::Other(view) => (false, view),
                };
                assert_eq!(view.id(), thing.id(), "{me:?}");
                let is_own = thing.own_of() == Some(Seat::Member(me));
                assert_eq!(marked_own, is_own, "{me:?} {thing:?}");
                own += usize::from(marked_own);
            }
            assert_eq!(own, CODE_AND_PAGE_TABLE, "{me:?}");
        }
    }

    #[test]
    fn every_kernel_s_code_and_page_table_have_no_writer() {
        for hart in Hart::ALL {
            for kind in Kind::ALL {
                let fixed = Fixed::of(Owner::Kernel(hart), kind).unwrap();
                assert_eq!(fixed.repair_writer(), None, "{fixed:?}");
            }
        }
    }

    #[test]
    fn every_other_fixed_thing_is_written_by_the_hart_that_carries_its_observer_or_does_its_doing()
    {
        let mut others = 0;
        for fixed in Fixed::all() {
            let writer = match fixed.owner() {
                Owner::Observer(seat) => {
                    let carriers = Hart::ALL.iter().filter(|h| h.seat() == seat).count();
                    assert_eq!(carriers, 1, "{seat:?}");
                    Hart::ALL.into_iter().find(|h| h.seat() == seat)
                }
                Owner::Doing(doing) => Some(doing.row().step_row().hart(doing.side())),
                Owner::Kernel(_) => continue,
            };
            assert!(writer.is_some());
            assert_eq!(fixed.repair_writer(), writer, "{fixed:?}");
            others += 1;
        }
        assert_eq!(others, FIXED - CODE_AND_PAGE_TABLE * HARTS);
    }
}
