//! A part of the state: one row of the part table. `design.md`, "The types";
//! `protocol.md`, "Everything that is stored" and "Slots and labels".

use crate::PartId;

/// A part of the state: one row of the part table. `N` is its size in bytes.
///
/// A part holds no pointers and no padding. Where it refers to another part it holds a
/// typed index with a fixed range. Its byte form is one form for each value, and the
/// pattern is never a value: `decode` refuses bytes that are the pattern throughout.
pub trait Part<const N: usize>: Sized {
    /// Its row in the part table.
    const ID: PartId;

    /// Its bytes at boot.
    const START: [u8; N];

    /// The value these bytes are. Total: bytes that are not exactly one value's form, the
    /// pattern among them, are `None`.
    fn decode(bytes: &[u8; N]) -> Option<Self>;

    /// This value's byte form: one form for each value.
    fn encode(&self) -> [u8; N];

    /// The scope's rule: whether `after` may follow `before`.
    fn allowed(before: &Self, after: &Self) -> bool;
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::{is_pattern, PartId, PATTERN};

    /// A part for this test only: a count that goes up by one each round.
    #[derive(Debug, PartialEq)]
    struct Count(u64);

    impl Part<8> for Count {
        const ID: PartId = PartId::of::<0>();
        const START: [u8; 8] = [0; 8];

        fn decode(bytes: &[u8; 8]) -> Option<Count> {
            if is_pattern(bytes) {
                None
            } else {
                Some(Count(u64::from_le_bytes(*bytes)))
            }
        }

        fn encode(&self) -> [u8; 8] {
            self.0.to_le_bytes()
        }

        fn allowed(before: &Count, after: &Count) -> bool {
            before.0.checked_add(1) == Some(after.0)
        }
    }

    /// What every part must do, said once for any part.
    fn holds<P: Part<N> + PartialEq + core::fmt::Debug, const N: usize>() {
        let start = P::decode(&P::START).unwrap();
        assert_eq!(P::encode(&start), P::START);
        assert_eq!(P::decode(&[PATTERN; N]), None);
    }

    #[test]
    fn a_part_can_be_written_down_and_held_to_the_rules_of_a_part() {
        holds::<Count, 8>();
        assert_eq!(Count::ID, PartId::new(0).unwrap());
        assert!(Count::allowed(&Count(4), &Count(5)));
        assert!(!Count::allowed(&Count(4), &Count(4)));
        assert!(!Count::allowed(&Count(u64::MAX), &Count(0)));
    }
}
