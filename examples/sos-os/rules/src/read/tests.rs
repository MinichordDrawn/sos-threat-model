//! The reading of four answers held to `edge.md`, "The send", written out here from its
//! words as states of each answer, every set of four states tried, each to one outcome.

use super::*;
use crate::read::refused::{made, Kind, GRANTED};
use sos_types::{FixedId, PATTERN};

/// What one answer can be, as the page's words tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Bytes that do not decode as the look's answer.
    NotThere,
    /// Clear, of another period.
    OldClear,
    /// A finding, of another period.
    OldFound,
    /// A finding, of this period.
    Found,
    /// Clear for round `r`, of this period.
    ClearR,
    /// Clear for another round, `s`, of this period.
    ClearS,
}

/// Every state.
pub(crate) const STATES: [State; 6] = [
    State::NotThere,
    State::OldClear,
    State::OldFound,
    State::Found,
    State::ClearR,
    State::ClearS,
];

/// The finding a found answer names: one that names an id, so that all a finding names is
/// seen to be carried.
pub(crate) fn finding() -> Finding {
    Finding::FixedDiffers(FixedId::new(9).unwrap())
}

/// The other round of a case: one past `r`.
pub(crate) fn other(r: Round) -> Round {
    Round::new(r.get().wrapping_add(1))
}

/// The bytes of a `kind` of answer in `state`, read in `now` with `r` the case's round.
pub(crate) fn bytes(kind: Kind, state: State, now: Tick, r: Round) -> [u8; ANSWER_LEN] {
    let old = Tick::new(now.get().wrapping_sub(1));
    let found = |tick| match kind {
        Kind::First => First::new(tick, Verdict::Found(finding())).encode(),
        Kind::Second | Kind::Vote => Second::new(tick, Verdict::Found(finding())).encode(),
    };
    match state {
        State::NotThere => [PATTERN; ANSWER_LEN],
        State::OldClear => made(kind, old, Some(r)),
        State::OldFound => found(old),
        State::Found => found(now),
        State::ClearR => made(kind, now, Some(r)),
        State::ClearS => made(kind, now, Some(other(r))),
    }
}

/// Every set of four states, in observer order, the coordinator's first.
pub(crate) fn every_four() -> impl Iterator<Item = [State; OBSERVERS]> {
    (0..STATES.len().pow(4)).map(|n| {
        core::array::from_fn(|at| STATES[n / STATES.len().pow(u32::try_from(at).unwrap()) % 6])
    })
}

/// What the page says four answers in `states` read as: the first, in observer order, not
/// there, of another period or a finding, a finding of another period being of another
/// period; failing that the first clear for another round than the coordinator's, with
/// both; failing that the round all four are clear for.
pub(crate) fn said(states: [State; OBSERVERS], r: Round) -> Result<Round, AnswerReason> {
    for (seat, state) in Seat::ALL.into_iter().zip(states) {
        match state {
            State::NotThere => return Err(AnswerReason::NotThere(seat)),
            State::OldClear | State::OldFound => return Err(AnswerReason::OtherPeriod(seat)),
            State::Found => return Err(AnswerReason::Found(seat, finding())),
            State::ClearR | State::ClearS => {}
        }
    }
    let round = |state| if state == State::ClearR { r } else { other(r) };
    let coordinator = round(states[0]);
    for (seat, state) in Seat::ALL.into_iter().zip(states) {
        if round(state) != coordinator {
            return Err(AnswerReason::OtherRound {
                seat,
                round: round(state),
                coordinator,
            });
        }
    }
    Ok(coordinator)
}

#[test]
fn every_set_of_four_first_answers_reads_as_the_page_says() {
    for (now, r) in GRANTED {
        for states in every_four() {
            let first = states.map(|state| bytes(Kind::First, state, now, r));
            assert_eq!(
                firsts(now, &first),
                said(states, r),
                "{states:?} {now:?} {r:?}"
            );
        }
    }
}

#[test]
fn every_set_of_four_second_answers_reads_as_the_page_says() {
    for (now, r) in GRANTED {
        for states in every_four() {
            let second = states.map(|state| bytes(Kind::Second, state, now, r));
            assert_eq!(
                seconds(now, &second),
                said(states, r),
                "{states:?} {now:?} {r:?}"
            );
        }
    }
}

#[test]
fn a_second_answer_is_not_there_to_the_first_reading_and_back() {
    for (now, r) in GRANTED {
        let second = [made(Kind::Second, now, Some(r)); OBSERVERS];
        assert_eq!(
            firsts(now, &second),
            Err(AnswerReason::NotThere(Seat::Coordinator))
        );
        let first = [made(Kind::First, now, Some(r)); OBSERVERS];
        assert_eq!(
            seconds(now, &first),
            Err(AnswerReason::NotThere(Seat::Coordinator))
        );
    }
}
