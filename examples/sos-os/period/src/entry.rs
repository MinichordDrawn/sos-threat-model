//! Entries, the phases they run in, and the schedule of one period. `protocol.md`, "One
//! period": an entry is an observer's look, a doing, a hart's vote, a hart's record or a
//! hart's repair slice; `edge.md`, "What this page changes": and H0's drain and send.
//!
//! The drain is H0's alone and lies in a slice of its own first in every period, before
//! the first look (`edge.md`, "A period, with the edge"). Its phase is the first look's, the
//! earliest `types` has: within that phase no entry reads what another writes, no look
//! reading an input copy and the drain reading nothing a look writes.
//!
//! The send is H0's alone and lies in a slice of its own after the work of every row and
//! before the second look (`edge.md`, "A period, with the edge"). Its phase is the work's,
//! the last phase that ends before it: within that phase no entry reads what another
//! writes, the send writing nothing stored and reading no slot a doing writes.
//!
//! The schedule is a function and not stored: every entry in the order of the phases, and
//! within a phase in one fixed order. Within a phase no entry reads what another writes, but
//! in repair, where the harts go one after another, H0 to H3. It is an iterator over the
//! fixed lists of `types` and the step table of `parts`, so it needs no heap and holds
//! exactly the entries those lists give: there is no length of its own to get wrong.

use crate::drain::IN;
use crate::send::OUT;
use core::iter::once;
use sos_parts::tables::{Doing, STEPS};
use sos_types::{Hart, Phase, Seat, HARTS, OBSERVERS, SIDES};

/// One entry of the period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// H0's drain, in the in slice.
    Drain,
    /// The first look of the observer in this seat.
    FirstLook(Seat),
    /// A doing: the kernel's check and fill, the step, and the kernel's copy.
    Doing(Doing),
    /// H0's send, in the out slice.
    Send,
    /// The second look of the observer in this seat.
    SecondLook(Seat),
    /// A hart's vote.
    Vote(Hart),
    /// A hart's record.
    Record(Hart),
    /// A hart's repair slice.
    Repair(Hart),
}

impl Entry {
    /// The phase this entry runs in.
    pub const fn phase(self) -> Phase {
        match self {
            Entry::Drain | Entry::FirstLook(_) => Phase::FirstLook,
            Entry::Doing(_) | Entry::Send => Phase::Work,
            Entry::SecondLook(_) => Phase::SecondLook,
            Entry::Vote(_) => Phase::Vote,
            Entry::Record(_) => Phase::Record,
            Entry::Repair(_) => Phase::Repair,
        }
    }

    /// The hart this entry runs on: an observer's carrier, the hart the step table names
    /// for a doing, H0 for the drain and the send, or the hart itself.
    pub const fn hart(self) -> Hart {
        match self {
            Entry::Drain => IN,
            Entry::FirstLook(seat) | Entry::SecondLook(seat) => seat.hart(),
            Entry::Doing(doing) => doing.hart(),
            Entry::Send => OUT,
            Entry::Vote(hart) | Entry::Record(hart) | Entry::Repair(hart) => hart,
        }
    }
}

/// How many entries a period has: the drain, two looks of each observer, a doing for each
/// step on each side, the send, and a vote, a record and a repair slice of each hart.
pub const ENTRIES: usize = 1 + OBSERVERS + STEPS * SIDES + 1 + OBSERVERS + HARTS + HARTS + HARTS;

/// Every entry of one period, in the order of the phases, and within a phase in its fixed
/// order: the drain before the first looks, observers in seat order, doings in table order
/// and then side order and the send after them, harts in hart order.
pub fn schedule() -> impl Iterator<Item = Entry> {
    once(Entry::Drain)
        .chain(Seat::ALL.map(Entry::FirstLook))
        .chain(Doing::all().map(Entry::Doing))
        .chain(once(Entry::Send))
        .chain(Seat::ALL.map(Entry::SecondLook))
        .chain(Hart::ALL.map(Entry::Vote))
        .chain(Hart::ALL.map(Entry::Record))
        .chain(Hart::ALL.map(Entry::Repair))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::tables::Row;
    use sos_types::{Side, Third};

    #[test]
    fn the_schedule_is_every_entry_in_the_order_of_the_phases() {
        let row = Row::all().next().unwrap();
        let seats = [
            Seat::Coordinator,
            Seat::Member(Third::Zero),
            Seat::Member(Third::One),
            Seat::Member(Third::Two),
        ];
        let harts = [Hart::H0, Hart::H1, Hart::H2, Hart::H3];
        let doings = [
            Entry::Doing(Doing::new(row, Side::A)),
            Entry::Doing(Doing::new(row, Side::B)),
        ];
        let want = [Entry::Drain]
            .into_iter()
            .chain(seats.map(Entry::FirstLook))
            .chain(doings)
            .chain([Entry::Send])
            .chain(seats.map(Entry::SecondLook))
            .chain(harts.map(Entry::Vote))
            .chain(harts.map(Entry::Record))
            .chain(harts.map(Entry::Repair));
        assert!(schedule().eq(want));
        assert_eq!(schedule().count(), ENTRIES);
    }

    #[test]
    fn the_phases_of_the_schedule_run_in_order_and_each_is_met() {
        let mut phases = Phase::ALL.into_iter();
        let mut at = phases.next().unwrap();
        for entry in schedule() {
            while entry.phase() != at {
                at = phases.next().unwrap();
            }
        }
        assert_eq!(at, Phase::Repair);
        assert_eq!(phases.next(), None);
        for phase in Phase::ALL {
            assert!(schedule().any(|entry| entry.phase() == phase), "{phase:?}");
        }
    }

    #[test]
    fn each_entry_runs_on_the_hart_the_page_gives() {
        let row = Row::all().next().unwrap();
        assert_eq!(Entry::FirstLook(Seat::Coordinator).hart(), Hart::H0);
        assert_eq!(Entry::SecondLook(Seat::Member(Third::Two)).hart(), Hart::H3);
        assert_eq!(Entry::FirstLook(Seat::Member(Third::Zero)).hart(), Hart::H1);
        assert_eq!(Entry::Doing(Doing::new(row, Side::A)).hart(), Hart::H0);
        assert_eq!(Entry::Doing(Doing::new(row, Side::B)).hart(), Hart::H2);
        assert_eq!(Entry::Send.hart(), Hart::H0);
        assert_eq!(Entry::Send.phase(), Phase::Work);
        assert_eq!(Entry::Drain.hart(), Hart::H0);
        assert_eq!(Entry::Drain.phase(), Phase::FirstLook);

        assert_eq!(Entry::Vote(Hart::H1).hart(), Hart::H1);
        assert_eq!(Entry::Record(Hart::H2).hart(), Hart::H2);
        assert_eq!(Entry::Repair(Hart::H3).hart(), Hart::H3);
    }
}
