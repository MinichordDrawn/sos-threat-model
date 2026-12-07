//! The phases of a period. `protocol.md`, "One period": phases are cut by edges at fixed
//! offsets from the start of the period, taken from the one clock.
//!
//! The phases are the design's, so the simulator and the kernel name them alike. Their
//! order is the order of the period, and `Ord` follows it.

use crate::PHASES;

/// A phase of the period, cut from the next by an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// Step 1: each observer's first look. The gate, step 2, is made inside every kernel
    /// entry of the work phase and is no phase of its own.
    FirstLook,
    /// Step 3: the doings, one slice each.
    Work,
    /// Step 4: each observer's second look.
    SecondLook,
    /// Step 5: each hart's vote.
    Vote,
    /// Step 6: each hart's record.
    Record,
    /// Step 7: each hart's repair slice, H0 to H3.
    Repair,
}

impl Phase {
    /// Every phase, in the order of the period, which is index order.
    pub const ALL: [Phase; PHASES] = [
        Phase::FirstLook,
        Phase::Work,
        Phase::SecondLook,
        Phase::Vote,
        Phase::Record,
        Phase::Repair,
    ];

    /// This phase's place in [`Phase::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Phase::FirstLook => 0,
            Phase::Work => 1,
            Phase::SecondLook => 2,
            Phase::Vote => 3,
            Phase::Record => 4,
            Phase::Repair => 5,
        }
    }

    /// The phase at this place in [`Phase::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Phase> {
        Phase::ALL.get(index).copied()
    }

    /// This phase's element of an array with one element for each phase. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; PHASES]) -> &T {
        let [first_look, work, second_look, vote, record, repair] = array;
        match self {
            Phase::FirstLook => first_look,
            Phase::Work => work,
            Phase::SecondLook => second_look,
            Phase::Vote => vote,
            Phase::Record => record,
            Phase::Repair => repair,
        }
    }

    /// This phase's element of an array with one element for each phase, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; PHASES]) -> &mut T {
        let [first_look, work, second_look, vote, record, repair] = array;
        match self {
            Phase::FirstLook => first_look,
            Phase::Work => work,
            Phase::SecondLook => second_look,
            Phase::Vote => vote,
            Phase::Record => record,
            Phase::Repair => repair,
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
    use crate::{check, PHASES};

    #[test]
    fn all_phases_are_in_order_with_no_repeats() {
        check::small_enum(&Phase::ALL, PHASES, Phase::index, Phase::from_index);
        assert_eq!(
            Phase::ALL,
            [
                Phase::FirstLook,
                Phase::Work,
                Phase::SecondLook,
                Phase::Vote,
                Phase::Record,
                Phase::Repair,
            ]
        );
    }

    #[test]
    fn a_phase_picks_its_own_element_of_an_array() {
        check::picks(&Phase::ALL, Phase::index, Phase::pick, Phase::pick_mut);
    }

    #[test]
    fn each_phase_comes_after_the_ones_before_it_in_the_period() {
        for (i, earlier) in Phase::ALL.iter().enumerate() {
            for later in &Phase::ALL[i + 1..] {
                assert!(earlier < later, "{earlier:?} {later:?}");
            }
        }
    }
}
