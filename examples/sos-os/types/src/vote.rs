//! A hart's vote: what it read from all eight answers of the period. `design.md`, "The
//! types"; `protocol.md`, "One period", steps 5 and 6.

use crate::bytes::{join, split};
use crate::{Round, Tick, ROUND_LEN, TICK_LEN};

/// The length of a say's byte form: a tag and a word, which holds the round or is zero.
pub const SAY_LEN: usize = 1 + ROUND_LEN;

/// The length of a vote's byte form: a tag, what it says, then the period.
pub const VOTE_LEN: usize = 1 + BODY_LEN;

/// What follows a vote's tag.
const BODY_LEN: usize = SAY_LEN + TICK_LEN;

/// The tag of a vote. At least four bits from each answer's tag, from zero, from `0xFF`
/// and from the pattern, so an answer's bytes in a vote's place do not decode.
pub(crate) const VOTE: u8 = 0xC3;

/// The tag of a yes.
pub(crate) const YES: u8 = 0x69;

/// The tag of a no. At least four bits from a yes.
pub(crate) const NO: u8 = 0x96;

/// What a hart's vote says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    /// All eight answers read were for this period and clear for this round.
    Yes {
        /// The round all eight answers were clear for.
        round: Round,
    },
    /// Some answer read was not clear.
    No,
}

impl Say {
    /// This say's byte form. A no's word is zero.
    pub fn encode(&self) -> [u8; SAY_LEN] {
        match *self {
            Say::Yes { round } => join([YES], round.encode()),
            Say::No => join([NO], [0; ROUND_LEN]),
        }
    }

    /// The say these bytes are, or `None` if they are not exactly one say's form.
    pub fn decode(bytes: &[u8; SAY_LEN]) -> Option<Say> {
        let ([tag], word): ([u8; 1], [u8; ROUND_LEN]) = split(*bytes);
        match tag {
            YES => Some(Say::Yes {
                round: Round::decode(&word),
            }),
            NO => (word == [0; ROUND_LEN]).then_some(Say::No),
            _ => None,
        }
    }
}

/// What one hart read from all eight answers of the period.
///
/// The period is last, low byte first, as in an answer: a write cut part-way names the
/// new period only once the tag and the say are whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vote {
    say: Say,
    tick: Tick,
}

impl Vote {
    /// The vote made in period `tick`, saying `say`.
    pub const fn new(tick: Tick, say: Say) -> Vote {
        Vote { say, tick }
    }

    /// The period the vote was made in.
    pub const fn tick(&self) -> Tick {
        self.tick
    }

    /// What the vote says.
    pub const fn say(&self) -> Say {
        self.say
    }

    /// This vote's byte form.
    pub fn encode(&self) -> [u8; VOTE_LEN] {
        let body: [u8; BODY_LEN] = join(self.say.encode(), self.tick.encode());
        join([VOTE], body)
    }

    /// The vote these bytes are, or `None` if they are not exactly one vote's form.
    pub fn decode(bytes: &[u8; VOTE_LEN]) -> Option<Vote> {
        let ([tag], body): ([u8; 1], [u8; BODY_LEN]) = split(*bytes);
        if tag != VOTE {
            return None;
        }
        let (say, tick) = split(body);
        Some(Vote::new(Tick::decode(&tick), Say::decode(&say)?))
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
    use crate::{check, First, Round, Second, Tick, Verdict, ANSWER_LEN};

    /// How many says `some_says` gives.
    const SAYS: usize = 5;

    fn some_says() -> [Say; SAYS] {
        [
            Say::No,
            Say::Yes { round: Round::ZERO },
            Say::Yes {
                round: Round::new(1),
            },
            Say::Yes {
                round: Round::new(0x0102_0304_0506_0708),
            },
            Say::Yes {
                round: Round::new(u64::MAX),
            },
        ]
    }

    fn some_votes() -> [Vote; 10] {
        let says = some_says();
        let mut votes = [Vote::new(Tick::BOOT, Say::No); 10];
        for (i, say) in says.iter().enumerate() {
            votes[i] = Vote::new(Tick::new(u64::try_from(i).unwrap() + 1), *say);
            votes[i + 5] = Vote::new(Tick::new(u64::MAX - u64::try_from(i).unwrap()), *say);
        }
        votes
    }

    #[test]
    fn a_vote_gives_back_its_period_and_what_it_says() {
        let say = Say::Yes {
            round: Round::new(4),
        };
        let vote = Vote::new(Tick::new(2), say);
        assert_eq!((vote.tick(), vote.say()), (Tick::new(2), say));
    }

    #[test]
    fn each_say_is_laid_out_as_its_tag_then_its_word() {
        let yes = Say::Yes {
            round: Round::new(0x0102_0304_0506_0708),
        };
        assert_eq!(
            yes.encode(),
            [0x69, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]
        );
        assert_eq!(Say::No.encode(), [0x96, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_vote_is_laid_out_as_its_tag_what_it_says_then_its_period() {
        let vote = Vote::new(
            Tick::new(0x3132_3334_3536_3738),
            Say::Yes {
                round: Round::new(5),
            },
        );
        assert_eq!(
            vote.encode(),
            [
                0xC3, 0x69, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x38, 0x37, 0x36, 0x35,
                0x34, 0x33, 0x32, 0x31
            ]
        );
    }

    #[test]
    fn a_say_is_a_tag_and_a_word_and_a_vote_a_tag_a_say_and_a_period() {
        assert_eq!(SAY_LEN, 9);
        assert_eq!(VOTE_LEN, 18);
    }

    #[test]
    fn a_say_has_one_byte_form() {
        check::byte_form(&some_says(), Say::encode, Say::decode);
    }

    #[test]
    fn a_vote_has_one_byte_form() {
        check::byte_form(&some_votes(), Vote::encode, Vote::decode);
    }

    /// How many votes `votes_across_carries` gives.
    const ACROSS: usize = check::PERIODS_ACROSS_CARRIES.len() * SAYS;

    /// Every say of `some_says` in every period across the carries.
    fn votes_across_carries() -> [Vote; ACROSS] {
        let says = some_says();
        core::array::from_fn(|i| {
            Vote::new(
                check::PERIODS_ACROSS_CARRIES[i / says.len()],
                says[i % says.len()],
            )
        })
    }

    #[test]
    fn a_vote_cut_part_way_is_of_its_period_only_whole() {
        check::cut_writes(
            &votes_across_carries(),
            Vote::encode,
            Vote::decode,
            Vote::tick,
        );
    }

    /// How many says `rewritten_says` gives.
    const REWRITTEN: usize = 6;

    /// The says a vote written again in its period is tried with: a no, and yeses whose
    /// rounds' bytes mix, the reader's 3 among them.
    fn rewritten_says() -> [Say; REWRITTEN] {
        let yes = |round| Say::Yes {
            round: Round::new(round),
        };
        [
            Say::No,
            yes(0),
            yes(1),
            yes(3),
            yes(0x0102_0304_0506_0708),
            yes(u64::MAX),
        ]
    }

    /// How many votes `rewritten_across_carries` gives.
    const REWRITTEN_ACROSS: usize = check::PERIODS_ACROSS_CARRIES.len() * REWRITTEN;

    /// Every say of `rewritten_says` in every period across the carries.
    fn rewritten_across_carries() -> [Vote; REWRITTEN_ACROSS] {
        let says = rewritten_says();
        core::array::from_fn(|i| {
            Vote::new(
                check::PERIODS_ACROSS_CARRIES[i / REWRITTEN],
                says[i % REWRITTEN],
            )
        })
    }

    /// The round a vote says yes for, or `None` for a no.
    fn yes_for(vote: &Vote) -> Option<Round> {
        match vote.say() {
            Say::Yes { round } => Some(round),
            Say::No => None,
        }
    }

    /// A vote written again in its own period, over another vote of that period, and cut
    /// part-way, is one of the kinds of `check::Mix`: not a vote, one of the two, or a yes
    /// for a round neither names. A no that is neither cannot be: a no has one form.
    ///
    /// The reader's case, a no written over by a yes for round 3 and cut at 2, reads a yes
    /// for round 0: a yes for a round that neither names. It is tried by itself last.
    #[test]
    fn a_vote_written_again_in_its_period_and_cut_is_one_of_the_two_or_a_yes_for_neither_s() {
        let met = check::rewrites(
            &rewritten_across_carries(),
            Vote::encode,
            Vote::decode,
            Vote::tick,
            yes_for,
        );
        assert_eq!(met.not_clear, 0);
        let now = Tick::new(5);
        let yes = |round| Say::Yes {
            round: Round::new(round),
        };
        let (old, new) = (Vote::new(now, Say::No), Vote::new(now, yes(3)));
        let read = Vote::decode(&check::cut_at(old.encode(), new.encode(), 2));
        assert_eq!(read, Some(Vote::new(now, yes(0))));
        let mix = check::mix_of(&old, &new, read, yes_for);
        assert_eq!(mix, Some(check::Mix::ClearForAnotherRound));
    }

    #[test]
    fn zero_ff_and_the_pattern_are_not_votes() {
        check::fills(Say::decode, None, None, None);
        check::fills(Vote::decode, None, None, None);
    }

    #[test]
    fn an_answer_s_bytes_are_not_a_vote_and_a_vote_s_are_not_an_answer() {
        assert_eq!(VOTE_LEN, ANSWER_LEN);
        let verdict = Verdict::Clear {
            round: Round::new(3),
        };
        for tick in [Tick::BOOT, Tick::new(3)] {
            assert_eq!(Vote::decode(&First::new(tick, verdict).encode()), None);
            assert_eq!(Vote::decode(&Second::new(tick, verdict).encode()), None);
        }
        for vote in some_votes() {
            assert_eq!(First::decode(&vote.encode()), None);
            assert_eq!(Second::decode(&vote.encode()), None);
        }
    }
}
