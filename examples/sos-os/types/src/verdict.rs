//! What a look says: clear for a round, or what it found. `design.md`, "The types".

use crate::bytes::{join, split};
use crate::{Finding, Round, FINDING_LEN, ROUND_LEN};

/// The length of a verdict's byte form: a tag and a word, which holds the round or the
/// finding. What a finding does not use of the word is zero.
pub const VERDICT_LEN: usize = 1 + ROUND_LEN;

/// What is left of the word after a finding.
const FINDING_PAD: usize = ROUND_LEN - FINDING_LEN;

/// The tag of a clear verdict. At least four bits from the other tag, from zero, from
/// `0xFF` and from the pattern.
pub(crate) const CLEAR: u8 = 0x69;

/// The tag of a verdict that found something.
pub(crate) const FOUND: u8 = 0x96;

/// A clear answer names the round it is clear for. A finding names none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing was found, for this round.
    Clear {
        /// The round the look was made for.
        round: Round,
    },
    /// Something was found.
    Found(Finding),
}

impl Verdict {
    /// This verdict's byte form.
    pub fn encode(&self) -> [u8; VERDICT_LEN] {
        match *self {
            Verdict::Clear { round } => join([CLEAR], round.encode()),
            Verdict::Found(finding) => {
                let word: [u8; ROUND_LEN] = join(finding.encode(), [0; FINDING_PAD]);
                join([FOUND], word)
            }
        }
    }

    /// The verdict these bytes are, or `None` if they are not exactly one verdict's form.
    pub fn decode(bytes: &[u8; VERDICT_LEN]) -> Option<Verdict> {
        let ([tag], word): ([u8; 1], [u8; ROUND_LEN]) = split(*bytes);
        match tag {
            CLEAR => Some(Verdict::Clear {
                round: Round::decode(&word),
            }),
            FOUND => {
                let (finding, pad): ([u8; FINDING_LEN], [u8; FINDING_PAD]) = split(word);
                if pad == [0; FINDING_PAD] {
                    Finding::decode(&finding).map(Verdict::Found)
                } else {
                    None
                }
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
    use crate::{check, FixedId, Instance, PartId, Round, Side, StepId};

    fn some_verdicts() -> [Verdict; 8] {
        [
            Verdict::Clear { round: Round::ZERO },
            Verdict::Clear {
                round: Round::new(1),
            },
            Verdict::Clear {
                round: Round::new(u64::MAX),
            },
            Verdict::Found(Finding::RoundsDiffer),
            Verdict::Found(Finding::WrongLabel(
                PartId::new(3).unwrap(),
                Instance::Member(crate::Third::Two),
            )),
            Verdict::Found(Finding::FixedDiffers(FixedId::new(9).unwrap())),
            Verdict::Found(Finding::ResultMissing(StepId::new(0).unwrap(), Side::B)),
            Verdict::Found(Finding::NotAllowed(StepId::new(1).unwrap())),
        ]
    }

    #[test]
    fn each_verdict_is_laid_out_as_its_tag_then_its_word() {
        let clear = Verdict::Clear {
            round: Round::new(0x0102_0304_0506_0708),
        };
        assert_eq!(
            clear.encode(),
            [0x69, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]
        );
        let found = Verdict::Found(Finding::PartDiffers(
            PartId::new(0x12).unwrap(),
            Instance::Member(crate::Third::One),
        ));
        assert_eq!(
            found.encode(),
            [0x96, 0x03, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn a_verdict_is_a_tag_and_a_word() {
        assert_eq!(VERDICT_LEN, 9);
    }

    #[test]
    fn a_verdict_has_one_byte_form() {
        check::byte_form(&some_verdicts(), Verdict::encode, Verdict::decode);
    }

    #[test]
    fn zero_ff_and_the_pattern_are_not_verdicts() {
        check::fills(Verdict::decode, None, None, None);
    }
}
