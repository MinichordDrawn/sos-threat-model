//! How the gate, the vote, the record and the send read what a hart holds: four answers, or
//! four votes, as the one round they name, or the reason they name none. `protocol.md`,
//! "One period", steps 2, 5 and 6; `edge.md`, "The send": one function gives the permit or
//! the reason, and the vote and the record take their readings from functions of the same
//! kind, so no two readers of one copy read it two ways.
//!
//! There is one copy, so the gate and the vote cannot read a first answer two ways.
//!
//! [`firsts`] and [`seconds`] read four answers in observer order, in two passes. The
//! first pass asks of each answer, in this order, whether it is not there, which is bytes
//! that do not decode as that look's answer, of another period, or a finding: so a finding
//! of another period is an answer of another period. The first answer that is any of them
//! is the reason. The second pass gives the first answer clear for another round than the
//! coordinator's, with both rounds, since either may be the wrong one. Failing both, the
//! four are clear for the coordinator's round. An answer never written in a period is one
//! of another period. The votes' reading is one pass, in `record`.

use sos_types::{Finding, First, Round, Seat, Second, Tick, Verdict, ANSWER_LEN, OBSERVERS};

/// Why four answers name no one round: the first of them, in observer order, that is not
/// there, of another period or a finding, with whose it is and all a finding names; failing
/// that, the first clear for another round than the coordinator's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerReason {
    /// The answer of the observer in this seat is not there: its bytes do not decode as the
    /// look's answer, or its two copyings-out differed.
    NotThere(Seat),
    /// The answer of the observer in this seat is of another period.
    OtherPeriod(Seat),
    /// The observer in this seat found this.
    Found(Seat, Finding),
    /// The observer in this seat is clear for `round`, and the coordinator for another.
    OtherRound {
        /// The observer.
        seat: Seat,
        /// The round its answer is clear for.
        round: Round,
        /// The round the coordinator's answer is clear for.
        coordinator: Round,
    },
}

/// The four first answers read in period `now`: the one round all four are clear for, or
/// the reason there is none.
pub fn firsts(now: Tick, first: &[[u8; ANSWER_LEN]; OBSERVERS]) -> Result<Round, AnswerReason> {
    four(now, first.each_ref().map(first_answer))
}

/// The four second answers read in period `now`: the one round all four are clear for, or
/// the reason there is none.
pub fn seconds(now: Tick, second: &[[u8; ANSWER_LEN]; OBSERVERS]) -> Result<Round, AnswerReason> {
    four(now, second.each_ref().map(second_answer))
}

/// One answer, decoded: the period it was made in and its verdict, or `None` if its bytes
/// are not that look's answer.
type Decoded = Option<(Tick, Verdict)>;

/// A first answer's period and verdict.
fn first_answer(bytes: &[u8; ANSWER_LEN]) -> Decoded {
    First::decode(bytes).map(|answer| (answer.tick(), answer.verdict()))
}

/// A second answer's period and verdict.
fn second_answer(bytes: &[u8; ANSWER_LEN]) -> Decoded {
    Second::decode(bytes).map(|answer| (answer.tick(), answer.verdict()))
}

/// Four decoded answers read in period `now`, in observer order, in the two passes the
/// module says.
fn four(now: Tick, answers: [Decoded; OBSERVERS]) -> Result<Round, AnswerReason> {
    let mut clear = [Round::ZERO; OBSERVERS];
    for ((seat, answer), round) in Seat::ALL.into_iter().zip(answers).zip(&mut clear) {
        *round = one(now, seat, answer)?;
    }
    let [coordinator, ..] = clear;
    match Seat::ALL
        .into_iter()
        .zip(clear)
        .find(|(_, round)| *round != coordinator)
    {
        Some((seat, round)) => Err(AnswerReason::OtherRound {
            seat,
            round,
            coordinator,
        }),
        None => Ok(coordinator),
    }
}

/// The first pass on one answer, of the observer in `seat`: not there, of another period, a
/// finding, asked in that order; or the round it is clear for.
fn one(now: Tick, seat: Seat, answer: Decoded) -> Result<Round, AnswerReason> {
    let Some((tick, verdict)) = answer else {
        return Err(AnswerReason::NotThere(seat));
    };
    if tick != now {
        return Err(AnswerReason::OtherPeriod(seat));
    }
    match verdict {
        Verdict::Clear { round } => Ok(round),
        Verdict::Found(finding) => Err(AnswerReason::Found(seat, finding)),
    }
}

/// The one list of the ways a place can be refused, for the tests of the gate, the vote
/// and the record, so that a row dropped from one is dropped from all.
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod refused {
    use sos_types::{
        Finding, First, Round, Say, Second, Tick, Verdict, Vote, ANSWER_LEN, PATTERN, ROUND_LEN,
        TICK_LEN, VOTE_LEN,
    };

    /// An answer's or a vote's bytes. They are one length, so each can be put in the
    /// other's place.
    pub(crate) type Bytes = [u8; ANSWER_LEN];
    const _: () = assert!(ANSWER_LEN == VOTE_LEN);

    /// The bits of a period, and of a round.
    pub(crate) const BITS: usize = 8 * TICK_LEN;
    const _: () = assert!(TICK_LEN == ROUND_LEN);

    /// What a rule wants in a place.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Kind {
        First,
        Second,
        Vote,
    }

    const KINDS: [Kind; 3] = [Kind::First, Kind::Second, Kind::Vote];

    /// The bytes of a `kind` made in period `tick`: clear, or yes, for `round`, or with
    /// `None` not clear: a finding, or a no.
    pub(crate) fn made(kind: Kind, tick: Tick, round: Option<Round>) -> Bytes {
        let verdict = round.map_or(Verdict::Found(Finding::RoundsDiffer), |round| {
            Verdict::Clear { round }
        });
        let say = round.map_or(Say::No, |round| Say::Yes { round });
        match kind {
            Kind::First => First::new(tick, verdict).encode(),
            Kind::Second => Second::new(tick, verdict).encode(),
            Kind::Vote => Vote::new(tick, say).encode(),
        }
    }

    /// The periods and rounds the tests start from, each a granted case: ordinary values,
    /// all zero, the largest period with a round that still has a next, and mixed bytes.
    pub(crate) const GRANTED: [(Tick, Round); 4] = [
        (Tick::new(7), Round::new(12)),
        (Tick::BOOT, Round::ZERO),
        (Tick::new(u64::MAX), Round::new(u64::MAX - 1)),
        (
            Tick::new(0x0123_4567_89AB_CDEF),
            Round::new(0xFEDC_BA98_7654_3210),
        ),
    ];

    /// Every period one bit away from `now`.
    pub(crate) fn periods_one_bit_off(now: Tick) -> [Tick; BITS] {
        core::array::from_fn(|bit| Tick::new(now.get() ^ (1 << bit)))
    }

    /// Every round one bit away from `round`.
    pub(crate) fn rounds_one_bit_off(round: Round) -> [Round; BITS] {
        core::array::from_fn(|bit| Round::new(round.get() ^ (1 << bit)))
    }

    /// One way the bytes in a place can be other than wanted.
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Way {
        pub(crate) what: &'static str,
        pub(crate) bit: Option<usize>,
        pub(crate) bytes: Bytes,
    }

    /// How many ways there are.
    pub(crate) const WAYS: usize = 3 + 2 + BITS + 1 + 2 + BITS + 2 * (KINDS.len() - 1);

    /// Every way the bytes in one place, wanted as a `kind` made in `now` naming `round`,
    /// can be otherwise. A rule given any of them in that place, and what it wants in
    /// every other, refuses.
    pub(crate) fn one_place(kind: Kind, now: Tick, round: Round) -> [Way; WAYS] {
        let mut ways = [Way {
            what: "",
            bit: None,
            bytes: [0; ANSWER_LEN],
        }; WAYS];
        let mut n = 0;
        let mut put = |what: &'static str, bit: Option<usize>, bytes: Bytes| {
            ways[n] = Way { what, bit, bytes };
            n += 1;
        };
        put("all zero", None, [0; ANSWER_LEN]);
        put("all 0xFF", None, [0xFF; ANSWER_LEN]);
        put("the pattern", None, [PATTERN; ANSWER_LEN]);
        let before = Tick::new(now.get().wrapping_sub(1));
        let after = Tick::new(now.get().wrapping_add(1));
        put("the period before", None, made(kind, before, Some(round)));
        put("the period after", None, made(kind, after, Some(round)));
        for (bit, tick) in periods_one_bit_off(now).into_iter().enumerate() {
            put(
                "a period one bit off",
                Some(bit),
                made(kind, tick, Some(round)),
            );
        }
        put("not clear: a finding, or a no", None, made(kind, now, None));
        let before = Round::new(round.get().wrapping_sub(1));
        let after = Round::new(round.get().wrapping_add(1));
        put("the round before", None, made(kind, now, Some(before)));
        put("the round after", None, made(kind, now, Some(after)));
        for (bit, other) in rounds_one_bit_off(round).into_iter().enumerate() {
            put(
                "a round one bit off",
                Some(bit),
                made(kind, now, Some(other)),
            );
        }
        for other in KINDS.into_iter().filter(|other| *other != kind) {
            put(
                "another kind's, clear or yes",
                None,
                made(other, now, Some(round)),
            );
            put("another kind's, not clear", None, made(other, now, None));
        }
        assert_eq!(n, WAYS);
        ways
    }

    #[test]
    fn every_way_differs_from_what_is_wanted() {
        for kind in KINDS {
            for (now, round) in GRANTED {
                let wanted = made(kind, now, Some(round));
                for way in one_place(kind, now, round) {
                    assert_ne!(
                        way.bytes, wanted,
                        "{kind:?}: {}, bit {:?}",
                        way.what, way.bit
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests;
