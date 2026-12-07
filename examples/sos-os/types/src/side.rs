//! Which of the two doings. `design.md`, "The types" and "Why two sides".

use crate::{Hart, HARTS_PER_SIDE, SIDES};

// Every side's index is whole in the one byte a finding gives it.
const _: () = assert!(SIDES <= 1 << 8);

/// Which of the two doings. Everything a doing touches exists once for each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The first doing.
    A,
    /// The second doing.
    B,
}

impl Side {
    /// Every side, in index order.
    pub const ALL: [Side; SIDES] = [Side::A, Side::B];

    /// This side's place in [`Side::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Side::A => 0,
            Side::B => 1,
        }
    }

    /// The side at this place in [`Side::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<Side> {
        Side::ALL.get(index).copied()
    }

    /// This side's element of an array with one element for each side. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; SIDES]) -> &T {
        let [a, b] = array;
        match self {
            Side::A => a,
            Side::B => b,
        }
    }

    /// This side's element of an array with one element for each side, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; SIDES]) -> &mut T {
        let [a, b] = array;
        match self {
            Side::A => a,
            Side::B => b,
        }
    }

    /// The harts that do this side, in order. Each hart does one side.
    pub const fn harts(self) -> [Hart; HARTS_PER_SIDE] {
        match self {
            Side::A => [Hart::H0, Hart::H1],
            Side::B => [Hart::H2, Hart::H3],
        }
    }

    /// This side's byte inside a finding: its index, which is below [`SIDES`] and so is
    /// whole in one byte.
    pub(crate) const fn byte(self) -> u8 {
        let [low, ..] = self.index().to_le_bytes();
        low
    }

    /// The side this byte is inside a finding, or `None`.
    pub(crate) fn from_byte(byte: u8) -> Option<Side> {
        Side::from_index(usize::from(byte))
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
    use crate::{check, Hart, SIDES};

    #[test]
    fn all_sides_are_in_order_with_no_repeats() {
        check::small_enum(&Side::ALL, SIDES, Side::index, Side::from_index);
        assert_eq!(Side::ALL, [Side::A, Side::B]);
    }

    #[test]
    fn a_side_picks_its_own_element_of_an_array() {
        check::picks(&Side::ALL, Side::index, Side::pick, Side::pick_mut);
    }

    #[test]
    fn the_harts_of_a_side_are_every_hart_that_does_it() {
        for side in Side::ALL {
            let harts = side.harts();
            for (i, hart) in harts.iter().enumerate() {
                assert_eq!(hart.side(), side, "{hart:?}");
                assert!(!harts[i + 1..].contains(hart), "{hart:?} twice");
            }
            for hart in Hart::ALL {
                assert_eq!(harts.contains(&hart), hart.side() == side, "{hart:?}");
            }
        }
        assert_eq!(Side::A.harts(), [Hart::H0, Hart::H1]);
        assert_eq!(Side::B.harts(), [Hart::H2, Hart::H3]);
    }
}
