//! The two answers of a period, from the first look and the second. `design.md`, "The
//! types"; `protocol.md`, "One period", steps 1 and 4.

use crate::bytes::{join, split};
use crate::{Tick, Verdict, TICK_LEN, VERDICT_LEN};

/// The length of an answer's byte form: which look, the verdict, then the period.
pub const ANSWER_LEN: usize = 1 + BODY_LEN;

/// What follows the look's tag.
const BODY_LEN: usize = VERDICT_LEN + TICK_LEN;

/// Writes out one answer type. The two answers have one shape and are two types, so one
/// cannot be passed where the other is wanted. Each carries its look's tag in its bytes,
/// so one answer's bytes in the other's place do not decode.
///
/// The period is last, low byte first. A write cut part-way leaves the first so many bytes
/// new and the rest old, so the period becomes the new one only when the last byte that
/// differs is written, and by then the tag and the verdict are whole. With the period
/// first, a cut write could leave this period over an old verdict.
macro_rules! answer {
    ($(#[$doc:meta])* $name:ident, $tag:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name {
            verdict: Verdict,
            tick: Tick,
        }

        impl $name {
            /// The answer made in period `tick`, saying `verdict`.
            pub const fn new(tick: Tick, verdict: Verdict) -> $name {
                $name { verdict, tick }
            }

            /// The period the answer was made in.
            pub const fn tick(&self) -> Tick {
                self.tick
            }

            /// What the answer says.
            pub const fn verdict(&self) -> Verdict {
                self.verdict
            }

            /// This answer's byte form.
            pub fn encode(&self) -> [u8; ANSWER_LEN] {
                let body: [u8; BODY_LEN] = join(self.verdict.encode(), self.tick.encode());
                join([$tag], body)
            }

            /// The answer these bytes are, or `None` if they are not exactly one form of
            /// this look's answer.
            pub fn decode(bytes: &[u8; ANSWER_LEN]) -> Option<$name> {
                let ([tag], body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
                if tag != $tag {
                    return None;
                }
                let (verdict, tick) = split(body);
                Some($name::new(Tick::decode(&tick), Verdict::decode(&verdict)?))
            }
        }
    };
}

answer!(
    /// The answer of the first look, for one period.
    ///
    /// A second answer cannot be passed where a first is wanted:
    ///
    /// ```compile_fail,E0308
    /// use sos_types::{First, Round, Second, Tick, Verdict};
    /// fn wants_a_first(_: First) {}
    /// wants_a_first(Second::new(Tick::BOOT, Verdict::Clear { round: Round::ZERO }));
    /// ```
    ///
    /// The same with the right type builds and runs:
    ///
    /// ```
    /// use sos_types::{First, Round, Second, Tick, Verdict};
    /// fn wants_a_first(_: First) {}
    /// wants_a_first(First::new(Tick::BOOT, Verdict::Clear { round: Round::ZERO }));
    /// ```
    First,
    FIRST
);

answer!(
    /// The answer of the second look, for one period.
    Second,
    SECOND
);

/// The tag of a first answer. At least four bits from the other answer's tag, from a
/// vote's, from zero, from `0xFF` and from the pattern.
pub(crate) const FIRST: u8 = 0x69;

/// The tag of a second answer.
pub(crate) const SECOND: u8 = 0x96;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::{
        check, Finding, FixedId, Instance, PartId, Round, Side, StepId, Third, Tick, Verdict,
    };

    /// How many verdicts `some_verdicts` gives.
    const VERDICTS: usize = 4;

    fn some_verdicts() -> [Verdict; VERDICTS] {
        [
            Verdict::Clear { round: Round::ZERO },
            Verdict::Clear {
                round: Round::new(u64::MAX),
            },
            Verdict::Found(Finding::RoundsDiffer),
            Verdict::Found(Finding::ResultsDiffer(StepId::new(2).unwrap())),
        ]
    }

    fn some_firsts() -> [First; 8] {
        let [v0, v1, v2, v3] = some_verdicts();
        [
            First::new(Tick::BOOT, v0),
            First::new(Tick::new(1), v1),
            First::new(Tick::new(1), v2),
            First::new(Tick::new(u64::MAX), v3),
            First::new(Tick::new(0x0102_0304_0506_0708), v0),
            First::new(Tick::new(5), v1),
            First::new(Tick::new(5), v2),
            First::new(Tick::new(5), v3),
        ]
    }

    fn some_seconds() -> [Second; 8] {
        some_firsts().map(|first| Second::new(first.tick(), first.verdict()))
    }

    #[test]
    fn an_answer_gives_back_its_period_and_verdict() {
        let verdict = Verdict::Clear {
            round: Round::new(3),
        };
        let first = First::new(Tick::new(9), verdict);
        assert_eq!((first.tick(), first.verdict()), (Tick::new(9), verdict));
        let second = Second::new(Tick::new(9), verdict);
        assert_eq!((second.tick(), second.verdict()), (Tick::new(9), verdict));
    }

    #[test]
    fn each_answer_is_laid_out_as_its_look_its_verdict_then_its_period() {
        let first = First::new(
            Tick::new(0x1112_1314_1516_1718),
            Verdict::Clear {
                round: Round::new(0x0102_0304_0506_0708),
            },
        );
        assert_eq!(
            first.encode(),
            [
                0x69, 0x69, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x18, 0x17, 0x16, 0x15,
                0x14, 0x13, 0x12, 0x11
            ]
        );
        let second = Second::new(
            Tick::new(0x2122_2324_2526_2728),
            Verdict::Found(Finding::RoundsDiffer),
        );
        assert_eq!(
            second.encode(),
            [
                0x96, 0x96, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x28, 0x27, 0x26, 0x25,
                0x24, 0x23, 0x22, 0x21
            ]
        );
    }

    #[test]
    fn an_answer_is_a_look_a_verdict_and_a_period() {
        assert_eq!(ANSWER_LEN, 18);
    }

    #[test]
    fn a_first_answer_s_bytes_are_not_a_second_answer_and_back() {
        for first in some_firsts() {
            assert_eq!(Second::decode(&first.encode()), None, "{first:?}");
        }
        for second in some_seconds() {
            assert_eq!(First::decode(&second.encode()), None, "{second:?}");
        }
    }

    #[test]
    fn a_first_answer_has_one_byte_form() {
        check::byte_form(&some_firsts(), First::encode, First::decode);
    }

    #[test]
    fn a_second_answer_has_one_byte_form() {
        check::byte_form(&some_seconds(), Second::encode, Second::decode);
    }

    /// Every verdict of `some_verdicts` in every period across the carries.
    fn answers_across_carries<T>(answer: fn(Tick, Verdict) -> T) -> [T; ACROSS] {
        let verdicts = some_verdicts();
        core::array::from_fn(|i| {
            answer(
                check::PERIODS_ACROSS_CARRIES[i / verdicts.len()],
                verdicts[i % verdicts.len()],
            )
        })
    }

    /// How many answers that is.
    const ACROSS: usize = check::PERIODS_ACROSS_CARRIES.len() * VERDICTS;

    #[test]
    fn a_first_answer_cut_part_way_is_of_its_period_only_whole() {
        check::cut_writes(
            &answers_across_carries(First::new),
            First::encode,
            First::decode,
            First::tick,
        );
    }

    #[test]
    fn a_second_answer_cut_part_way_is_of_its_period_only_whole() {
        check::cut_writes(
            &answers_across_carries(Second::new),
            Second::encode,
            Second::decode,
            Second::tick,
        );
    }

    /// How many verdicts `rewritten_verdicts` gives.
    const REWRITTEN: usize = 11;

    /// The verdicts an answer written again in its period is tried with: clears whose
    /// rounds' bytes mix, the reader's 1 and 512 among them, and a finding of each shape.
    fn rewritten_verdicts() -> [Verdict; REWRITTEN] {
        let clear = |round| Verdict::Clear {
            round: Round::new(round),
        };
        [
            clear(0),
            clear(1),
            clear(512),
            clear(0x0102_0304_0506_0708),
            clear(u64::MAX),
            Verdict::Found(Finding::RoundsDiffer),
            Verdict::Found(Finding::ResultsDiffer(StepId::new(2).unwrap())),
            Verdict::Found(Finding::ResultMissing(StepId::new(0).unwrap(), Side::B)),
            Verdict::Found(Finding::WrongLabel(
                PartId::new(3).unwrap(),
                Instance::Member(Third::Two),
            )),
            Verdict::Found(Finding::PartDiffers(
                PartId::new(0x12).unwrap(),
                Instance::Member(Third::One),
            )),
            Verdict::Found(Finding::FixedDiffers(FixedId::new(9).unwrap())),
        ]
    }

    /// How many answers `rewritten_across_carries` gives.
    const REWRITTEN_ACROSS: usize = check::PERIODS_ACROSS_CARRIES.len() * REWRITTEN;

    /// Every verdict of `rewritten_verdicts` in every period across the carries.
    fn rewritten_across_carries<T>(answer: fn(Tick, Verdict) -> T) -> [T; REWRITTEN_ACROSS] {
        let verdicts = rewritten_verdicts();
        core::array::from_fn(|i| {
            answer(
                check::PERIODS_ACROSS_CARRIES[i / REWRITTEN],
                verdicts[i % REWRITTEN],
            )
        })
    }

    /// The round a verdict is clear for, or `None` for a finding.
    fn clear_for(verdict: Verdict) -> Option<Round> {
        match verdict {
            Verdict::Clear { round } => Some(round),
            Verdict::Found(_) => None,
        }
    }

    /// An answer written again in its own period, over another answer of that period, and
    /// cut part-way, is one of the kinds of `check::Mix`: not an answer, one of the two,
    /// clear for a round neither names, or a finding neither is.
    ///
    /// The reader's case, a first answer clear for round 1 written over by one clear for
    /// round 512 and cut at 3, reads clear for round 0: a clear for a round that neither
    /// names. It is tried by itself last.
    #[test]
    fn an_answer_written_again_in_its_period_and_cut_is_one_of_the_two_or_not_clear_for_theirs() {
        check::rewrites(
            &rewritten_across_carries(First::new),
            First::encode,
            First::decode,
            First::tick,
            |first| clear_for(first.verdict()),
        );
        check::rewrites(
            &rewritten_across_carries(Second::new),
            Second::encode,
            Second::decode,
            Second::tick,
            |second| clear_for(second.verdict()),
        );
        let now = Tick::new(5);
        let clear = |round| Verdict::Clear {
            round: Round::new(round),
        };
        let (old, new) = (First::new(now, clear(1)), First::new(now, clear(512)));
        let read = First::decode(&check::cut_at(old.encode(), new.encode(), 3));
        assert_eq!(read, Some(First::new(now, clear(0))));
        let mix = check::mix_of(&old, &new, read, |first| clear_for(first.verdict()));
        assert_eq!(mix, Some(check::Mix::ClearForAnotherRound));
    }

    #[test]
    fn zero_ff_and_the_pattern_are_not_answers() {
        check::fills(First::decode, None, None, None);
        check::fills(Second::decode, None, None, None);
    }
}
