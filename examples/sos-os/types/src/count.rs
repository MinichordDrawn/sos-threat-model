//! How many of each thing there are. `design.md`, "The types": the counts are in one place.
//!
//! Nothing else in the crate writes these numbers. The enums beside this module size their
//! `ALL` arrays by them, so a count that changes without its enum does not compile. A ring
//! of four members is a change here and in those enums, and nowhere else.

/// How many harts there are: two for each side.
pub const HARTS: usize = SIDES * HARTS_PER_SIDE;

/// How many sides there are: the two doings, A and B.
pub const SIDES: usize = 2;

/// How many harts do each side.
pub const HARTS_PER_SIDE: usize = 2;

/// How many members a ring has.
pub const MEMBERS: usize = 3;

/// How many observers a ring has: its members and its one coordinator.
pub const OBSERVERS: usize = MEMBERS + 1;

/// How many instances a part has: one for each side and a copy with each member.
pub const INSTANCES: usize = SIDES + MEMBERS;

/// How many slots an instance has: the slot for the round, and the one where the next
/// round is made. Fixed by "slot `r mod 2`", and does not grow with the ring.
pub const SLOTS: usize = 2;

/// How many phases a period has: the first look, the work, the second look, the vote, the
/// record and the repair. Fixed by "One period", and does not grow with the ring.
pub const PHASES: usize = 6;

/// How many fixed things each observer, each step on each side, and each hart's kernel
/// has: a piece of code and a page table.
pub const CODE_AND_PAGE_TABLE: usize = 2;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_counts_are_the_designs() {
        assert_eq!(
            (HARTS, SIDES, MEMBERS, OBSERVERS, INSTANCES),
            (4, 2, 3, 4, 5)
        );
    }

    #[test]
    fn a_period_has_six_phases() {
        assert_eq!(PHASES, 6);
    }

    #[test]
    fn an_instance_has_two_slots() {
        assert_eq!(SLOTS, 2);
    }

    #[test]
    fn a_piece_of_code_and_a_page_table_are_two() {
        assert_eq!(CODE_AND_PAGE_TABLE, 2);
    }

    #[test]
    fn harts_are_two_for_each_side() {
        assert_eq!(HARTS_PER_SIDE, 2);
        assert_eq!(HARTS, SIDES * HARTS_PER_SIDE);
    }

    #[test]
    fn instances_are_sides_plus_members() {
        assert_eq!(INSTANCES, SIDES + MEMBERS);
    }

    #[test]
    fn observers_are_members_plus_one() {
        assert_eq!(OBSERVERS, MEMBERS + 1);
    }
}
