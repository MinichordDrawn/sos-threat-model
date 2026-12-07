//! A hart, and the facts about it the design fixes. `design.md`, "The types";
//! `protocol.md`, "Who is where".
//!
//! Which side a hart does and which observer it carries are functions, not stored, so
//! nothing can hold a wrong one.

use crate::{Seat, Side, Third, HARTS};

/// A hart. There are four: two for each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hart {
    /// Hart 0: side A, the kernel ring's coordinator.
    H0,
    /// Hart 1: side A, the kernel ring's member 0.
    H1,
    /// Hart 2: side B, the kernel ring's member 1.
    H2,
    /// Hart 3: side B, the kernel ring's member 2.
    H3,
}

impl Hart {
    /// Every hart, in index order.
    pub const ALL: [Hart; HARTS] = [Hart::H0, Hart::H1, Hart::H2, Hart::H3];

    /// This hart's place in [`Hart::ALL`], which is its number.
    pub const fn index(self) -> usize {
        match self {
            Hart::H0 => 0,
            Hart::H1 => 1,
            Hart::H2 => 2,
            Hart::H3 => 3,
        }
    }

    /// The hart at this place in [`Hart::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Hart> {
        Hart::ALL.get(index).copied()
    }

    /// This hart's element of an array with one element for each hart. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; HARTS]) -> &T {
        let [h0, h1, h2, h3] = array;
        match self {
            Hart::H0 => h0,
            Hart::H1 => h1,
            Hart::H2 => h2,
            Hart::H3 => h3,
        }
    }

    /// This hart's element of an array with one element for each hart, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; HARTS]) -> &mut T {
        let [h0, h1, h2, h3] = array;
        match self {
            Hart::H0 => h0,
            Hart::H1 => h1,
            Hart::H2 => h2,
            Hart::H3 => h3,
        }
    }

    /// The side this hart does. No hart does both.
    pub const fn side(self) -> Side {
        match self {
            Hart::H0 | Hart::H1 => Side::A,
            Hart::H2 | Hart::H3 => Side::B,
        }
    }

    /// The seat of the observer this hart carries in the kernel's ring.
    pub const fn seat(self) -> Seat {
        match self {
            Hart::H0 => Seat::Coordinator,
            Hart::H1 => Seat::Member(Third::Zero),
            Hart::H2 => Seat::Member(Third::One),
            Hart::H3 => Seat::Member(Third::Two),
        }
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
    use crate::{check, Seat, Side, Third, HARTS};

    #[test]
    fn all_harts_are_in_order_with_no_repeats() {
        check::small_enum(&Hart::ALL, HARTS, Hart::index, Hart::from_index);
        assert_eq!(Hart::ALL, [Hart::H0, Hart::H1, Hart::H2, Hart::H3]);
    }

    #[test]
    fn a_hart_picks_its_own_element_of_an_array() {
        check::picks(&Hart::ALL, Hart::index, Hart::pick, Hart::pick_mut);
    }

    #[test]
    fn h0_and_h1_do_side_a_and_h2_and_h3_do_side_b() {
        assert_eq!(Hart::H0.side(), Side::A);
        assert_eq!(Hart::H1.side(), Side::A);
        assert_eq!(Hart::H2.side(), Side::B);
        assert_eq!(Hart::H3.side(), Side::B);
    }

    #[test]
    fn each_side_has_two_harts() {
        for side in Side::ALL {
            let harts = Hart::ALL.iter().filter(|h| h.side() == side).count();
            assert_eq!(harts, 2, "{side:?}");
        }
    }

    #[test]
    fn h0_carries_the_coordinator_and_h1_to_h3_members_zero_to_two() {
        assert_eq!(Hart::H0.seat(), Seat::Coordinator);
        assert_eq!(Hart::H1.seat(), Seat::Member(Third::Zero));
        assert_eq!(Hart::H2.seat(), Seat::Member(Third::One));
        assert_eq!(Hart::H3.seat(), Seat::Member(Third::Two));
    }

    #[test]
    fn every_seat_is_carried_by_exactly_one_hart() {
        for seat in Seat::ALL {
            let harts = Hart::ALL.iter().filter(|h| h.seat() == seat).count();
            assert_eq!(harts, 1, "{seat:?}");
        }
    }
}
