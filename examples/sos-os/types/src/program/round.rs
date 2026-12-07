//! A program's round: the number of a recorded state of the program. `programs.md`,
//! "Everything stored for a program", the row for its round number.

use crate::{SlotId, ROUND_LEN};

/// The number of a recorded state of a program: round `r` means the program's state number
/// `r` is current. Each hart holds one, beside its round for the kernel's scope. It is one
/// machine word, so it is never seen half written, and it has the kernel's round's byte
/// form, its next and its slot: what differs is its scope.
///
/// It is its own type, so it cannot be handed where the kernel's round is taken, nor back:
///
/// ```compile_fail,E0308
/// let round: sos_types::Round = sos_types::program::Round::new(1);
/// ```
///
/// The same with the right type builds and runs:
///
/// ```
/// let round: sos_types::program::Round = sos_types::program::Round::new(1);
/// assert_eq!(round.get(), 1);
/// ```
///
/// ```compile_fail,E0308
/// let round: sos_types::program::Round = sos_types::Round::new(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Round(u64);

impl Round {
    /// Round 0, which every hart holds for the program at boot.
    pub const ZERO: Round = Round(0);

    /// The round of this state number.
    pub const fn new(number: u64) -> Round {
        Round(number)
    }

    /// This round's state number.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The round after this one, or `None` for the largest round.
    pub const fn next(self) -> Option<Round> {
        match self.0.checked_add(1) {
            Some(number) => Some(Round(number)),
            None => None,
        }
    }

    /// This round's byte form, little-endian: the kernel's round's.
    pub const fn encode(&self) -> [u8; ROUND_LEN] {
        self.0.to_le_bytes()
    }

    /// The round these bytes are. Total: every word is a round, and all zero is round 0.
    pub const fn decode(bytes: &[u8; ROUND_LEN]) -> Round {
        Round(u64::from_le_bytes(*bytes))
    }

    /// The slot that holds this round's value: slot `r mod 2`, as the kernel's.
    pub const fn slot(self) -> SlotId {
        self.as_kernel().slot()
    }

    /// The kernel's round of the same number: one of the two functions by which a round
    /// crosses from one scope to the other, where a rule said once over the kernel's round
    /// reads a program's. Nothing else makes a kernel's round of a program's.
    pub const fn as_kernel(self) -> crate::Round {
        crate::Round::new(self.0)
    }

    /// The program's round of the same number as the kernel's round `round`: the other
    /// function of the crossing, by which a rule's answer comes back as a program's.
    pub const fn of_kernel(round: crate::Round) -> Round {
        Round(round.get())
    }
}
