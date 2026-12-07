//! An observer's place in its ring. `design.md`, "The types" and "The structure";
//! `protocol.md`, "Who is where".

use crate::{Hart, MEMBERS, OBSERVERS};

/// Which member of a ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Third {
    /// Member 0.
    Zero,
    /// Member 1.
    One,
    /// Member 2.
    Two,
}

impl Third {
    /// Every member, in index order.
    pub const ALL: [Third; MEMBERS] = [Third::Zero, Third::One, Third::Two];

    /// This member's place in [`Third::ALL`], which is its number.
    pub const fn index(self) -> usize {
        match self {
            Third::Zero => 0,
            Third::One => 1,
            Third::Two => 2,
        }
    }

    /// The member at this place in [`Third::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Third> {
        Third::ALL.get(index).copied()
    }

    /// This member's element of an array with one element for each member. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; MEMBERS]) -> &T {
        let [zero, one, two] = array;
        match self {
            Third::Zero => zero,
            Third::One => one,
            Third::Two => two,
        }
    }

    /// This member's element of an array with one element for each member, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; MEMBERS]) -> &mut T {
        let [zero, one, two] = array;
        match self {
            Third::Zero => zero,
            Third::One => one,
            Third::Two => two,
        }
    }

    /// The member this one checks: the one before it in the cycle. Member 1 checks
    /// member 0, member 2 checks member 1, and member 0 checks member 2.
    pub const fn checks(self) -> Third {
        match self {
            Third::Zero => Third::Two,
            Third::One => Third::Zero,
            Third::Two => Third::One,
        }
    }

    /// The member that checks this one: the one after it in the cycle. Member 0 is
    /// checked by member 1, member 1 by member 2, and member 2 by member 0.
    pub const fn checked_by(self) -> Third {
        match self {
            Third::Zero => Third::One,
            Third::One => Third::Two,
            Third::Two => Third::Zero,
        }
    }
}

/// An observer's place in its ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// The ring's one coordinator.
    Coordinator,
    /// One of the ring's members.
    Member(Third),
}

impl Seat {
    /// Every seat, in index order: the coordinator, then the members in theirs.
    pub const ALL: [Seat; OBSERVERS] = [
        Seat::Coordinator,
        Seat::Member(Third::Zero),
        Seat::Member(Third::One),
        Seat::Member(Third::Two),
    ];

    /// This seat's place in [`Seat::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Seat::Coordinator => 0,
            Seat::Member(Third::Zero) => 1,
            Seat::Member(Third::One) => 2,
            Seat::Member(Third::Two) => 3,
        }
    }

    /// The seat at this place in [`Seat::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Seat> {
        Seat::ALL.get(index).copied()
    }

    /// The hart that carries this seat's observer in the kernel's ring.
    pub const fn hart(self) -> Hart {
        match self {
            Seat::Coordinator => Hart::H0,
            Seat::Member(Third::Zero) => Hart::H1,
            Seat::Member(Third::One) => Hart::H2,
            Seat::Member(Third::Two) => Hart::H3,
        }
    }

    /// This seat's element of an array with one element for each seat. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; OBSERVERS]) -> &T {
        let [coordinator, zero, one, two] = array;
        match self {
            Seat::Coordinator => coordinator,
            Seat::Member(Third::Zero) => zero,
            Seat::Member(Third::One) => one,
            Seat::Member(Third::Two) => two,
        }
    }

    /// This seat's element of an array with one element for each seat, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; OBSERVERS]) -> &mut T {
        let [coordinator, zero, one, two] = array;
        match self {
            Seat::Coordinator => coordinator,
            Seat::Member(Third::Zero) => zero,
            Seat::Member(Third::One) => one,
            Seat::Member(Third::Two) => two,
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
    use crate::{check, Hart, MEMBERS, OBSERVERS};

    #[test]
    fn all_thirds_are_in_order_with_no_repeats() {
        check::small_enum(&Third::ALL, MEMBERS, Third::index, Third::from_index);
        assert_eq!(Third::ALL, [Third::Zero, Third::One, Third::Two]);
    }

    #[test]
    fn a_member_picks_its_own_element_of_an_array() {
        check::picks(&Third::ALL, Third::index, Third::pick, Third::pick_mut);
    }

    #[test]
    fn a_seat_picks_its_own_element_of_an_array() {
        check::picks(&Seat::ALL, Seat::index, Seat::pick, Seat::pick_mut);
    }

    #[test]
    fn the_hart_of_every_seat_carries_it_and_back() {
        for seat in Seat::ALL {
            assert_eq!(seat.hart().seat(), seat, "{seat:?}");
        }
        for hart in Hart::ALL {
            assert_eq!(hart.seat().hart(), hart, "{hart:?}");
        }
    }

    #[test]
    fn the_member_that_checks_a_member_is_checks_the_other_way() {
        for member in Third::ALL {
            assert_eq!(member.checked_by().checks(), member, "{member:?}");
            assert_eq!(member.checks().checked_by(), member, "{member:?}");
        }
    }

    #[test]
    fn all_seats_are_in_order_with_no_repeats() {
        check::small_enum(&Seat::ALL, OBSERVERS, Seat::index, Seat::from_index);
        assert_eq!(
            Seat::ALL,
            [
                Seat::Coordinator,
                Seat::Member(Third::Zero),
                Seat::Member(Third::One),
                Seat::Member(Third::Two),
            ]
        );
    }

    #[test]
    fn member_1_checks_0_member_2_checks_1_member_0_checks_2() {
        assert_eq!(Third::One.checks(), Third::Zero);
        assert_eq!(Third::Two.checks(), Third::One);
        assert_eq!(Third::Zero.checks(), Third::Two);
    }

    #[test]
    fn each_member_checks_one_other_and_is_checked_by_exactly_one() {
        for member in Third::ALL {
            assert_ne!(member.checks(), member);
            let checkers = Third::ALL
                .iter()
                .filter(|other| other.checks() == member)
                .count();
            assert_eq!(checkers, 1, "{member:?}");
        }
    }

    #[test]
    fn the_checking_cycle_goes_through_every_member() {
        let mut seen = [false; MEMBERS];
        let mut at = Third::Zero;
        for _ in 0..MEMBERS {
            assert!(!seen[at.index()], "{at:?} is reached twice");
            seen[at.index()] = true;
            at = at.checks();
        }
        assert_eq!(at, Third::Zero);
        assert!(seen.iter().all(|s| *s));
    }
}
