//! The round: the number of a recorded state. `design.md`, "The types";
//! `protocol.md`, "Slots and labels".

use crate::{SlotId, SLOTS};

/// [`SLOTS`] as a word, so that the slot of a round is its number modulo the count.
const SLOTS_WORD: u64 = {
    let [low, ..] = SLOTS.to_le_bytes();
    u64::from_le_bytes([low, 0, 0, 0, 0, 0, 0, 0])
};

// The count is whole in the one byte taken from it.
const _: () = assert!(SLOTS < 1 << 8);

/// The length of a round's byte form: one machine word.
pub const ROUND_LEN: usize = 8;

/// The number of a recorded state: round `r` means state number `r` is current. Each hart
/// holds one for each scope. It is one machine word, so it is never seen half written.
///
/// It is its own type, so a round cannot be passed where a tick or a bare number is
/// wanted, and it has no arithmetic but [`Round::next`].
///
/// ```compile_fail,E0308
/// let tick: sos_types::Tick = sos_types::Round::new(1);
/// ```
///
/// The same with the right type builds and runs:
///
/// ```
/// let round: sos_types::Round = sos_types::Round::new(1);
/// assert_eq!(round.get(), 1);
/// ```
///
/// ```compile_fail,E0308
/// let round: sos_types::Round = 1_u64;
/// ```
///
/// The same with the right type builds and runs:
///
/// ```
/// let round: sos_types::Round = sos_types::Round::new(1_u64);
/// assert_eq!(round.get(), 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round(u64);

impl Round {
    /// Round 0, which every hart holds at boot.
    pub const ZERO: Round = Round(0);

    /// The round of this state number.
    pub const fn new(number: u64) -> Round {
        Round(number)
    }

    /// This round's state number.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The round after this one, or `None` for the largest round: the count is refused,
    /// never wrapped back to a round already used.
    pub const fn next(self) -> Option<Round> {
        match self.0.checked_add(1) {
            Some(number) => Some(Round(number)),
            None => None,
        }
    }

    /// This round's byte form, little-endian, as a hart stores its round number.
    pub const fn encode(&self) -> [u8; ROUND_LEN] {
        self.0.to_le_bytes()
    }

    /// The round these bytes are. Total and never `None`: every word is a round, and all
    /// zero bytes are round 0, which every hart holds at boot.
    pub const fn decode(bytes: &[u8; ROUND_LEN]) -> Round {
        Round(u64::from_le_bytes(*bytes))
    }

    /// The slot that holds this round's value: slot `r mod 2`.
    pub const fn slot(self) -> SlotId {
        if self.0.is_multiple_of(SLOTS_WORD) {
            SlotId::Zero
        } else {
            SlotId::One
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
    use crate::{check, SlotId};

    const SOME_ROUNDS: [Round; 7] = [
        Round::ZERO,
        Round::new(1),
        Round::new(2),
        Round::new(0x0102_0304_0506_0708),
        Round::new(1 << 63),
        Round::new(u64::MAX - 1),
        Round::new(u64::MAX),
    ];

    #[test]
    fn a_round_is_eight_bytes_little_endian() {
        assert_eq!(ROUND_LEN, 8);
        assert_eq!(
            Round::new(0x0102_0304_0506_0708).encode(),
            [8, 7, 6, 5, 4, 3, 2, 1]
        );
    }

    #[test]
    fn a_round_has_one_byte_form() {
        check::byte_form(&SOME_ROUNDS, Round::encode, |b| Some(Round::decode(b)));
    }

    #[test]
    fn every_word_is_a_round_zero_is_round_0() {
        check::fills(
            |b| Some(Round::decode(b)),
            Some(Round::ZERO),
            Some(Round::new(u64::MAX)),
            Some(Round::new(0xA5A5_A5A5_A5A5_A5A5)),
        );
    }

    #[test]
    fn a_round_gives_back_its_number() {
        assert_eq!(Round::ZERO.get(), 0);
        assert_eq!(Round::new(7).get(), 7);
        assert_eq!(Round::new(u64::MAX).get(), u64::MAX);
    }

    #[test]
    fn the_next_round_is_one_more() {
        assert_eq!(Round::ZERO.next(), Some(Round::new(1)));
        assert_eq!(Round::new(41).next(), Some(Round::new(42)));
        assert_eq!(Round::new(u64::MAX - 1).next(), Some(Round::new(u64::MAX)));
    }

    #[test]
    fn the_next_round_of_the_largest_round_is_refused_not_wrapped() {
        assert_eq!(Round::new(u64::MAX).next(), None);
    }

    #[test]
    fn the_slot_for_round_r_is_slot_r_mod_2() {
        assert_eq!(Round::ZERO.slot(), SlotId::Zero);
        assert_eq!(Round::new(1).slot(), SlotId::One);
        assert_eq!(Round::new(2).slot(), SlotId::Zero);
        assert_eq!(Round::new(u64::MAX - 1).slot(), SlotId::Zero);
        assert_eq!(Round::new(u64::MAX).slot(), SlotId::One);
    }

    #[test]
    fn the_slots_for_r_and_r_plus_one_differ() {
        for r in [0, 1, 2, 3, 1000, u64::MAX - 2, u64::MAX - 1] {
            let round = Round::new(r);
            let next = round.next().unwrap();
            assert_ne!(round.slot(), next.slot());
            assert_eq!(round.slot().other(), next.slot());
        }
    }
}
