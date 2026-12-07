//! The record: a hart sets its round number when all four votes are yes for one round.
//! `protocol.md`, "One period", step 6, and "Why a vote"; `design.md`, "The checks",
//! leave to record.
//!
//! The votes are taken as the stored bytes the hart holds, and decoding them is part of
//! the rule. The hart's own number is not an argument: it is set to the next round
//! whatever it held, or left alone.

use sos_types::{Hart, Round, Say, Tick, Vote, HARTS, VOTE_LEN};

/// The round number the hart is to set after reading its own copies of the four votes in
/// period `now`, or `None` if it is to leave its number alone.
///
/// It is `r + 1` if and only if all four votes decode, are for `now`, and say yes for one
/// same round `r`. If `r` is the largest round, which has no next, it is `None`: the count
/// is refused, never wrapped back to a round already used.
pub fn record(now: Tick, votes: &[[u8; VOTE_LEN]; HARTS]) -> Option<Round> {
    reading(now, votes).ok()?.next()
}

/// Why four votes name no one round: the first of them, in hart order, that is not there,
/// of another period, a no, or a yes for another round than H0's, asked in that order, with
/// whose it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VotesReason {
    /// This hart's vote is not there: its bytes do not decode as a vote, or its two
    /// copyings-out differed.
    NotThere(Hart),
    /// This hart's vote is of another period.
    OtherPeriod(Hart),
    /// This hart's vote is a no.
    No(Hart),
    /// This hart's vote is a yes for `round`, and H0's for another.
    OtherRound {
        /// The hart.
        hart: Hart,
        /// The round its yes is for.
        round: Round,
        /// The round H0's yes is for.
        h0: Round,
    },
}

/// The record's reading of the four votes in `now`, in one pass in hart order: the one
/// round all four say yes for, or the reason there is none. H0's vote is read first, so
/// when a later vote is asked whether its yes is for H0's round, H0's is a yes.
pub fn reading(now: Tick, votes: &[[u8; VOTE_LEN]; HARTS]) -> Result<Round, VotesReason> {
    let mut h0: Option<Round> = None;
    for (hart, bytes) in Hart::ALL.into_iter().zip(votes) {
        let round = one(now, hart, bytes)?;
        match h0 {
            None => h0 = Some(round),
            Some(h0) if h0 != round => return Err(VotesReason::OtherRound { hart, round, h0 }),
            Some(_) => {}
        }
    }
    // Four harts were read, so H0's is there: the arm for none is never met.
    h0.ok_or(VotesReason::NotThere(Hart::H0))
}

/// One vote of `hart`'s, read in `now`: not there, of another period, a no, asked in that
/// order; or the round its yes is for.
fn one(now: Tick, hart: Hart, bytes: &[u8; VOTE_LEN]) -> Result<Round, VotesReason> {
    let Some(vote) = Vote::decode(bytes) else {
        return Err(VotesReason::NotThere(hart));
    };
    if vote.tick() != now {
        return Err(VotesReason::OtherPeriod(hart));
    }
    match vote.say() {
        Say::Yes { round } => Ok(round),
        Say::No => Err(VotesReason::No(hart)),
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
    use crate::read::refused::{made, one_place, periods_one_bit_off, Kind, GRANTED};

    const NOW: Tick = Tick::new(7);
    const ROUND: Round = Round::new(12);

    fn yes_vote(round: Round) -> [u8; VOTE_LEN] {
        Vote::new(NOW, Say::Yes { round }).encode()
    }

    /// Four yes votes for `ROUND`, with the one at `at` put as `bytes`.
    fn four_with_one(at: usize, bytes: [u8; VOTE_LEN]) -> [[u8; VOTE_LEN]; HARTS] {
        let mut votes = [yes_vote(ROUND); HARTS];
        votes[at] = bytes;
        votes
    }

    #[test]
    fn any_one_vote_that_is_not_yes_for_the_round_now_records_nothing() {
        for (now, round) in GRANTED {
            for at in 0..HARTS {
                for way in one_place(Kind::Vote, now, round) {
                    let mut votes = [made(Kind::Vote, now, Some(round)); HARTS];
                    votes[at] = way.bytes;
                    assert_eq!(
                        record(now, &votes),
                        None,
                        "{} (bit {:?}) at {at}, from {now:?} {round:?}",
                        way.what,
                        way.bit
                    );
                }
            }
        }
    }

    #[test]
    fn four_votes_alike_for_another_period_record_nothing() {
        for (now, round) in GRANTED {
            for (bit, tick) in periods_one_bit_off(now).into_iter().enumerate() {
                let votes = [made(Kind::Vote, tick, Some(round)); HARTS];
                assert_eq!(record(now, &votes), None, "bit {bit}");
            }
        }
    }

    #[test]
    fn three_yes_and_one_no_record_nothing() {
        for at in 0..HARTS {
            let votes = four_with_one(at, Vote::new(NOW, Say::No).encode());
            assert_eq!(record(NOW, &votes), None, "no at {at}");
        }
    }

    #[test]
    fn three_yes_and_one_missing_record_nothing() {
        for at in 0..HARTS {
            for (what, bytes) in [
                ("never written", [0; VOTE_LEN]),
                (
                    "last period's yes",
                    Vote::new(Tick::new(6), Say::Yes { round: ROUND }).encode(),
                ),
            ] {
                assert_eq!(
                    record(NOW, &four_with_one(at, bytes)),
                    None,
                    "{what} at {at}"
                );
            }
        }
    }

    #[test]
    fn four_yes_votes_for_two_different_rounds_record_nothing() {
        for other in [Round::new(11), Round::new(13), Round::ZERO] {
            for at in 0..HARTS {
                let votes = four_with_one(at, yes_vote(other));
                assert_eq!(record(NOW, &votes), None, "{other:?} at {at}");
            }
            let two_and_two = [
                yes_vote(ROUND),
                yes_vote(other),
                yes_vote(ROUND),
                yes_vote(other),
            ];
            assert_eq!(record(NOW, &two_and_two), None, "{other:?}, two and two");
            let two_and_two = [
                yes_vote(other),
                yes_vote(other),
                yes_vote(ROUND),
                yes_vote(ROUND),
            ];
            assert_eq!(record(NOW, &two_and_two), None, "{other:?}, two and two");
        }
    }

    #[test]
    fn four_yes_votes_for_the_largest_round_record_nothing() {
        let largest = Round::new(u64::MAX);
        assert_eq!(record(NOW, &[yes_vote(largest); HARTS]), None);
    }

    #[test]
    fn four_yes_votes_for_one_round_in_this_period_record_the_next_round() {
        for (now, round) in GRANTED {
            let votes = [made(Kind::Vote, now, Some(round)); HARTS];
            assert_eq!(record(now, &votes), round.next(), "{now:?} {round:?}");
            assert!(round.next().is_some());
        }
        for (round, next) in [
            (Round::ZERO, Round::new(1)),
            (ROUND, Round::new(13)),
            (Round::new(u64::MAX - 1), Round::new(u64::MAX)),
        ] {
            assert_eq!(
                record(NOW, &[yes_vote(round); HARTS]),
                Some(next),
                "{round:?}"
            );
        }
    }

    /// What one vote can be, as the page's words tell them apart.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum State {
        NotThere,
        OldYes,
        OldNo,
        No,
        YesR,
        YesS,
    }

    const STATES: [State; 6] = [
        State::NotThere,
        State::OldYes,
        State::OldNo,
        State::No,
        State::YesR,
        State::YesS,
    ];

    fn other(r: Round) -> Round {
        Round::new(r.get().wrapping_add(1))
    }

    fn bytes(state: State, now: Tick, r: Round) -> [u8; VOTE_LEN] {
        let old = Tick::new(now.get().wrapping_sub(1));
        match state {
            State::NotThere => [sos_types::PATTERN; VOTE_LEN],
            State::OldYes => made(Kind::Vote, old, Some(r)),
            State::OldNo => made(Kind::Vote, old, None),
            State::No => made(Kind::Vote, now, None),
            State::YesR => made(Kind::Vote, now, Some(r)),
            State::YesS => made(Kind::Vote, now, Some(other(r))),
        }
    }

    /// What the page says four votes in `states` read as: the first, in hart order, not
    /// there, of another period, a no, or a yes for another round than H0's.
    fn said(states: [State; HARTS], r: Round) -> Result<Round, VotesReason> {
        let round = |state| if state == State::YesR { r } else { other(r) };
        let mut h0 = None;
        for (hart, state) in Hart::ALL.into_iter().zip(states) {
            match state {
                State::NotThere => return Err(VotesReason::NotThere(hart)),
                State::OldYes | State::OldNo => return Err(VotesReason::OtherPeriod(hart)),
                State::No => return Err(VotesReason::No(hart)),
                State::YesR | State::YesS => match h0 {
                    None => h0 = Some(round(state)),
                    Some(h0) if h0 != round(state) => {
                        return Err(VotesReason::OtherRound {
                            hart,
                            round: round(state),
                            h0,
                        })
                    }
                    Some(_) => {}
                },
            }
        }
        Ok(h0.unwrap())
    }

    #[test]
    fn every_set_of_four_votes_reads_as_the_page_says() {
        for (now, r) in GRANTED {
            for n in 0..STATES.len().pow(4) {
                let states: [State; HARTS] = core::array::from_fn(|at| {
                    STATES[n / 6_usize.pow(u32::try_from(at).unwrap()) % 6]
                });
                let votes = states.map(|state| bytes(state, now, r));
                assert_eq!(reading(now, &votes), said(states, r), "{states:?}");
                assert_eq!(
                    record(now, &votes),
                    said(states, r).ok().and_then(Round::next),
                    "{states:?}"
                );
            }
        }
    }
}
