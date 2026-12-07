//! An instance of a part: a side's, or a member's copy. `protocol.md`, "Everything that is
//! stored", the first row.

use crate::{Side, Third, INSTANCES};

// Every instance's index is whole in the one byte a finding gives it.
const _: () = assert!(INSTANCES <= 1 << 8);

/// One of a part's instances: a side's, or the copy a member holds. Each is two slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instance {
    /// The instance a side's doing works on.
    Side(Side),
    /// The copy a member holds.
    Member(Third),
}

impl Instance {
    /// Every instance, in index order: the sides', then the members' copies.
    pub const ALL: [Instance; INSTANCES] = [
        Instance::Side(Side::A),
        Instance::Side(Side::B),
        Instance::Member(Third::Zero),
        Instance::Member(Third::One),
        Instance::Member(Third::Two),
    ];

    /// This instance's place in [`Instance::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Instance::Side(Side::A) => 0,
            Instance::Side(Side::B) => 1,
            Instance::Member(Third::Zero) => 2,
            Instance::Member(Third::One) => 3,
            Instance::Member(Third::Two) => 4,
        }
    }

    /// The instance at this place in [`Instance::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Instance> {
        Instance::ALL.get(index).copied()
    }

    /// This instance's element of an array with one element for each instance. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; INSTANCES]) -> &T {
        let [a, b, zero, one, two] = array;
        match self {
            Instance::Side(Side::A) => a,
            Instance::Side(Side::B) => b,
            Instance::Member(Third::Zero) => zero,
            Instance::Member(Third::One) => one,
            Instance::Member(Third::Two) => two,
        }
    }

    /// This instance's element of an array with one element for each instance, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; INSTANCES]) -> &mut T {
        let [a, b, zero, one, two] = array;
        match self {
            Instance::Side(Side::A) => a,
            Instance::Side(Side::B) => b,
            Instance::Member(Third::Zero) => zero,
            Instance::Member(Third::One) => one,
            Instance::Member(Third::Two) => two,
        }
    }

    /// This instance's byte inside a finding: its index, which is below [`INSTANCES`] and
    /// so is whole in one byte.
    pub(crate) const fn byte(self) -> u8 {
        let [low, ..] = self.index().to_le_bytes();
        low
    }

    /// The instance this byte is inside a finding, or `None`.
    pub(crate) fn from_byte(byte: u8) -> Option<Instance> {
        Instance::from_index(usize::from(byte))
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
    use crate::{check, Side, Third, INSTANCES};

    #[test]
    fn all_instances_are_in_order_with_no_repeats() {
        check::small_enum(
            &Instance::ALL,
            INSTANCES,
            Instance::index,
            Instance::from_index,
        );
        assert_eq!(
            Instance::ALL,
            [
                Instance::Side(Side::A),
                Instance::Side(Side::B),
                Instance::Member(Third::Zero),
                Instance::Member(Third::One),
                Instance::Member(Third::Two),
            ]
        );
    }

    #[test]
    fn an_instance_picks_its_own_element_of_an_array() {
        check::picks(
            &Instance::ALL,
            Instance::index,
            Instance::pick,
            Instance::pick_mut,
        );
    }

    #[test]
    fn every_side_and_every_member_has_one_instance() {
        for side in Side::ALL {
            let n = Instance::ALL
                .iter()
                .filter(|i| **i == Instance::Side(side))
                .count();
            assert_eq!(n, 1);
        }
        for member in Third::ALL {
            let n = Instance::ALL
                .iter()
                .filter(|i| **i == Instance::Member(member))
                .count();
            assert_eq!(n, 1);
        }
    }
}
