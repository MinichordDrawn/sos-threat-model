//! A slot's label. `design.md`, "The types"; `protocol.md`, "Slots and labels".

use crate::bytes::{join, split};
use crate::{Round, Tick, ROUND_LEN, TICK_LEN};

/// The length of a label's byte form: a tag, the round, the period.
pub const LABEL_LEN: usize = 1 + BODY_LEN;

/// The length of what follows the tag.
const BODY_LEN: usize = ROUND_LEN + TICK_LEN;

/// The tag of `Empty`. A slot that was never written is all zero, so `Empty` is too.
pub(crate) const EMPTY: u8 = 0x00;

/// The tag of a label for a round. At least four bits from zero, from `0xFF` and from the
/// pattern, so no one changed bit makes a slot labelled out of an empty one.
pub(crate) const FOR: u8 = 0x3C;

/// What a slot's value is for: nothing yet, or a round and the period it was made in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// The slot holds no value. Its bytes are all zero.
    Empty,
    /// The slot holds the value for a round.
    For {
        /// The round the value is for.
        round: Round,
        /// The period the value was made in.
        made: Tick,
    },
}

impl Label {
    /// Whether this label names `round`, whatever period it names. This is what
    /// "labelled for the round" means. `Empty` names no round.
    pub const fn names(&self, round: Round) -> bool {
        match *self {
            Label::Empty => false,
            Label::For { round: own, .. } => own.get() == round.get(),
        }
    }

    /// This label's byte form. `Empty` is all zero bytes.
    pub fn encode(&self) -> [u8; LABEL_LEN] {
        match *self {
            Label::Empty => [EMPTY; LABEL_LEN],
            Label::For { round, made } => {
                let body: [u8; BODY_LEN] = join(round.encode(), made.encode());
                join([FOR], body)
            }
        }
    }

    /// The label these bytes are, or `None` if they are not exactly one label's form.
    /// All zero bytes are `Empty`, and nothing else is.
    pub fn decode(bytes: &[u8; LABEL_LEN]) -> Option<Label> {
        let (tag, body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
        match tag {
            [EMPTY] => (body == [EMPTY; BODY_LEN]).then_some(Label::Empty),
            [FOR] => {
                let (round, made) = split(body);
                Some(Label::For {
                    round: Round::decode(&round),
                    made: Tick::decode(&made),
                })
            }
            _ => None,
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
    use crate::{check, Round, Tick};

    const SOME_LABELS: [Label; 6] = [
        Label::Empty,
        Label::For {
            round: Round::ZERO,
            made: Tick::BOOT,
        },
        Label::For {
            round: Round::new(1),
            made: Tick::new(1),
        },
        Label::For {
            round: Round::new(0x0102_0304_0506_0708),
            made: Tick::new(0x1112_1314_1516_1718),
        },
        Label::For {
            round: Round::new(u64::MAX),
            made: Tick::BOOT,
        },
        Label::For {
            round: Round::new(u64::MAX),
            made: Tick::new(u64::MAX),
        },
    ];

    #[test]
    fn a_label_names_its_round_whatever_period_it_names_and_empty_names_none() {
        for label in SOME_LABELS {
            for r in [0, 1, 2, 0x0102_0304_0506_0708, u64::MAX - 1, u64::MAX] {
                let round = Round::new(r);
                let names = match label {
                    Label::Empty => false,
                    Label::For { round: own, .. } => own == round,
                };
                assert_eq!(label.names(round), names, "{label:?} {r}");
            }
        }
        for made in [Tick::BOOT, Tick::new(1), Tick::new(u64::MAX)] {
            let label = Label::For {
                round: Round::new(3),
                made,
            };
            assert!(label.names(Round::new(3)));
            assert!(!label.names(Round::new(4)));
        }
        assert!(!Label::Empty.names(Round::ZERO));
    }

    #[test]
    fn empty_is_all_zero_bytes() {
        assert_eq!(Label::Empty.encode(), [0; LABEL_LEN]);
    }

    #[test]
    fn a_label_for_a_round_is_a_tag_then_the_round_then_the_period() {
        assert_eq!(LABEL_LEN, 17);
        let bytes = Label::For {
            round: Round::new(0x0102_0304_0506_0708),
            made: Tick::new(0x1112_1314_1516_1718),
        }
        .encode();
        assert_ne!(bytes[0], 0);
        assert_eq!(bytes[1..9], Round::new(0x0102_0304_0506_0708).encode());
        assert_eq!(bytes[9..17], Tick::new(0x1112_1314_1516_1718).encode());
    }

    #[test]
    fn the_boot_label_of_slot_0_is_not_empty() {
        let boot = Label::For {
            round: Round::ZERO,
            made: Tick::BOOT,
        };
        assert_ne!(boot.encode(), [0; LABEL_LEN]);
        assert_eq!(Label::decode(&boot.encode()), Some(boot));
    }

    #[test]
    fn a_label_has_one_byte_form() {
        check::byte_form(&SOME_LABELS, Label::encode, Label::decode);
    }

    #[test]
    fn zero_is_empty_and_ff_and_the_pattern_are_not_labels() {
        check::fills(Label::decode, Some(Label::Empty), None, None);
    }
}
