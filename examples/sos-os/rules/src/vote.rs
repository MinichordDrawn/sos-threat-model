//! A hart's vote, from all eight answers of the period. `protocol.md`, "One period", step
//! 5, and "Why a vote"; `design.md`, "The checks", a hart's vote.
//!
//! The answers are taken as the stored bytes the hart holds, and decoding them is part of
//! the rule. The vote does not take the round number the hart holds, so it cannot depend
//! on it.

use sos_types::{Round, Say, Tick, Vote, ANSWER_LEN, OBSERVERS};

use crate::read::{self, AnswerReason};

/// The vote of a hart in period `now`, read from its own copies of the four first answers
/// and the four second answers.
///
/// It is yes for round `r` if and only if all eight decode, the four in `first` as first
/// answers and the four in `second` as second answers, are for `now`, and are clear for
/// the same round `r`. Anything else is no. Either way the vote is for `now`.
pub fn vote(
    now: Tick,
    first: &[[u8; ANSWER_LEN]; OBSERVERS],
    second: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Vote {
    let say = match reading(now, first, second) {
        Ok(round) => Say::Yes { round },
        Err(_) => Say::No,
    };
    Vote::new(now, say)
}

/// Why a hart's eight answers are not a yes: the four first answers' reason, else the four
/// second answers', else that the two looks are clear for two rounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteReason {
    /// The four first answers name no one round, for this reason.
    First(AnswerReason),
    /// The four second answers name no one round, for this reason.
    Second(AnswerReason),
    /// The four first answers are clear for `first`, and the four second for `second`.
    TwoRounds {
        /// The round of the first look.
        first: Round,
        /// The round of the second.
        second: Round,
    },
}

/// The vote's reading of the eight answers in `now`: the one round all eight are clear
/// for, or the reason there is none. The first answers are read first, by `read::firsts`,
/// then the second, by `read::seconds`, each in observer order.
pub fn reading(
    now: Tick,
    first: &[[u8; ANSWER_LEN]; OBSERVERS],
    second: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Result<Round, VoteReason> {
    let first = read::firsts(now, first).map_err(VoteReason::First)?;
    let second = read::seconds(now, second).map_err(VoteReason::Second)?;
    if first == second {
        Ok(first)
    } else {
        Err(VoteReason::TwoRounds { first, second })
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
    use crate::read::refused::{
        made, one_place, periods_one_bit_off, rounds_one_bit_off, Bytes, Kind, GRANTED,
    };
    use crate::read::tests::{bytes, every_four, other, said};

    /// The two looks, in the order a hart reads them.
    const LOOKS: [Kind; 2] = [Kind::First, Kind::Second];

    type Answers = [[u8; ANSWER_LEN]; OBSERVERS];

    /// The four answers of `look`, made in `now`, clear for `round`.
    fn look_clear(look: Kind, now: Tick, round: Round) -> Answers {
        [made(look, now, Some(round)); OBSERVERS]
    }

    /// The eight answers of a granted case, with the one at `at` in `look` put as `bytes`.
    fn eight_with_one(
        now: Tick,
        round: Round,
        look: Kind,
        at: usize,
        bytes: Bytes,
    ) -> (Answers, Answers) {
        let mut first = look_clear(Kind::First, now, round);
        let mut second = look_clear(Kind::Second, now, round);
        if look == Kind::First {
            first[at] = bytes;
        } else {
            second[at] = bytes;
        }
        (first, second)
    }

    #[test]
    fn all_eight_clear_for_one_round_in_this_period_is_a_yes_for_that_round_now() {
        let ends = [(Tick::new(7), Round::new(u64::MAX))];
        for (now, round) in GRANTED.into_iter().chain(ends) {
            let first = look_clear(Kind::First, now, round);
            let second = look_clear(Kind::Second, now, round);
            assert_eq!(
                vote(now, &first, &second),
                Vote::new(now, Say::Yes { round }),
                "{now:?} {round:?}"
            );
        }
    }

    #[test]
    fn each_of_the_eight_alone_not_clear_makes_the_vote_no() {
        for (now, round) in GRANTED {
            for look in LOOKS {
                for at in 0..OBSERVERS {
                    let (first, second) =
                        eight_with_one(now, round, look, at, made(look, now, None));
                    assert_eq!(
                        vote(now, &first, &second),
                        Vote::new(now, Say::No),
                        "a finding at {look:?} {at}"
                    );
                }
            }
        }
    }

    #[test]
    fn any_one_of_the_eight_not_clear_for_the_round_now_makes_the_vote_no() {
        for (now, round) in GRANTED {
            for look in LOOKS {
                for at in 0..OBSERVERS {
                    for way in one_place(look, now, round) {
                        let (first, second) = eight_with_one(now, round, look, at, way.bytes);
                        assert_eq!(
                            vote(now, &first, &second),
                            Vote::new(now, Say::No),
                            "{} (bit {:?}) at {look:?} {at}, from {now:?} {round:?}",
                            way.what,
                            way.bit
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn all_eight_alike_for_another_period_make_the_vote_no() {
        for (now, round) in GRANTED {
            for (bit, tick) in periods_one_bit_off(now).into_iter().enumerate() {
                let first = look_clear(Kind::First, tick, round);
                let second = look_clear(Kind::Second, tick, round);
                assert_eq!(
                    vote(now, &first, &second),
                    Vote::new(now, Say::No),
                    "bit {bit}"
                );
            }
        }
    }

    #[test]
    fn the_four_firsts_and_the_four_seconds_clear_for_two_rounds_make_the_vote_no() {
        for (now, round) in GRANTED {
            let ends = [Round::ZERO, Round::new(u64::MAX)];
            let others = rounds_one_bit_off(round).into_iter().chain(ends);
            for other in others.filter(|other| *other != round) {
                for (first, second) in [
                    (
                        look_clear(Kind::First, now, round),
                        look_clear(Kind::Second, now, other),
                    ),
                    (
                        look_clear(Kind::First, now, other),
                        look_clear(Kind::Second, now, round),
                    ),
                ] {
                    assert_eq!(
                        vote(now, &first, &second),
                        Vote::new(now, Say::No),
                        "{round:?} and {other:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_set_of_four_first_answers_beside_four_clear_seconds_reads_as_the_firsts() {
        for (now, r) in GRANTED {
            let second = look_clear(Kind::Second, now, r);
            for states in every_four() {
                let first = states.map(|state| bytes(Kind::First, state, now, r));
                let want = said(states, r)
                    .map_err(VoteReason::First)
                    .and_then(|round| {
                        if round == r {
                            Ok(r)
                        } else {
                            Err(VoteReason::TwoRounds {
                                first: round,
                                second: r,
                            })
                        }
                    });
                assert_eq!(reading(now, &first, &second), want, "{states:?}");
            }
        }
    }

    #[test]
    fn every_set_of_four_second_answers_beside_four_clear_firsts_reads_as_the_seconds() {
        for (now, r) in GRANTED {
            let first = look_clear(Kind::First, now, r);
            for states in every_four() {
                let second = states.map(|state| bytes(Kind::Second, state, now, r));
                let want = said(states, r)
                    .map_err(VoteReason::Second)
                    .and_then(|round| {
                        if round == r {
                            Ok(r)
                        } else {
                            Err(VoteReason::TwoRounds {
                                first: r,
                                second: round,
                            })
                        }
                    });
                assert_eq!(reading(now, &first, &second), want, "{states:?}");
            }
        }
    }

    #[test]
    fn a_reason_in_the_first_answers_is_the_vote_s_whatever_the_second_answers_hold() {
        for (now, r) in GRANTED {
            let first = [made(Kind::First, now, None); OBSERVERS];
            for states in every_four() {
                let second = states.map(|state| bytes(Kind::Second, state, now, r));
                let want = Err(VoteReason::First(AnswerReason::Found(
                    sos_types::Seat::Coordinator,
                    sos_types::Finding::RoundsDiffer,
                )));
                assert_eq!(reading(now, &first, &second), want, "{states:?}");
            }
        }
    }

    #[test]
    fn the_vote_is_yes_exactly_where_its_reading_names_a_round() {
        for (now, r) in GRANTED {
            for states in every_four() {
                let first = states.map(|state| bytes(Kind::First, state, now, r));
                let second = look_clear(Kind::Second, now, other(r));
                let said = match reading(now, &first, &second) {
                    Ok(round) => Say::Yes { round },
                    Err(_) => Say::No,
                };
                assert_eq!(vote(now, &first, &second), Vote::new(now, said));
            }
        }
    }
}
