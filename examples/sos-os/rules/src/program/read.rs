//! How a program's gate and its vote read the answers about it: the seven a gate reads, its
//! ring's four first answers and the OS members' three, and the ring's four second answers,
//! each as the one round they are all clear for, or the reason there is none. `programs.md`,
//! "The bare ring", the gate and the vote; `crate::read`, the kernel's of the same kind.
//!
//! The gate and the vote read the seven by the one function [`seven`], so they cannot read
//! one copy two ways. As the kernel's: a first pass asks of each, in order, whether it is
//! not there, of another period, or a finding; a second, whether each is clear for another
//! round than the first's.

use sos_types::program::{About, Finding, First, Round, Second, Verdict};
use sos_types::{Seat, Third, Tick, ANSWER_LEN, MEMBERS, OBSERVERS};

/// Whose answer about a program: an observer of its ring, or a member of the OS's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The observer of the program's ring in this seat.
    Ring(Seat),
    /// This member of the OS's ring, in its entry for the program.
    Member(Third),
}

/// Why answers about a program name no one round: the first, in order, that is not there,
/// of another period or a finding; failing that, the first clear for another round than the
/// first answer's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerReason {
    /// This answer is not there: its bytes are not that kind of answer, or its two
    /// copyings-out differed.
    NotThere(Whose),
    /// This answer is of another period.
    OtherPeriod(Whose),
    /// This answer found this.
    Found(Whose, Finding),
    /// This answer is clear for `round`, and the first for another.
    OtherRound {
        /// Whose answer.
        whose: Whose,
        /// The round it is clear for.
        round: Round,
        /// The round the first answer is clear for.
        first: Round,
    },
}

/// How many answers a program's gate reads: its ring's four first answers and the OS
/// members' three.
pub const SEVEN: usize = OBSERVERS + MEMBERS;

/// One answer, decoded: whose, and its period and verdict, or `None` if its bytes are not
/// that kind of answer.
type Decoded = (Whose, Option<(Tick, Verdict)>);

/// The seven answers a hart reads at its gate for a program in `now`, its ring's first
/// answers in seat order and then the OS members' in member order: the one round all seven
/// are clear for, or the reason there is none.
pub fn seven(
    now: Tick,
    first: &[[u8; ANSWER_LEN]; OBSERVERS],
    about: &[[u8; ANSWER_LEN]; MEMBERS],
) -> Result<Round, AnswerReason> {
    let firsts = Seat::ALL.into_iter().zip(first).map(|(seat, bytes)| {
        let decoded = First::decode(bytes).map(|answer| (answer.tick(), answer.verdict()));
        (Whose::Ring(seat), decoded)
    });
    let abouts = Third::ALL.into_iter().zip(about).map(|(member, bytes)| {
        let decoded = About::decode(bytes).map(|answer| (answer.tick(), answer.verdict()));
        (Whose::Member(member), decoded)
    });
    let mut all: [Decoded; SEVEN] = [(Whose::Ring(Seat::Coordinator), None); SEVEN];
    for (to, from) in all.iter_mut().zip(firsts.chain(abouts)) {
        *to = from;
    }
    one_round(now, &all)
}

/// The four second answers of a program's ring a hart reads at its vote in `now`, in seat
/// order: the one round all four are clear for, or the reason there is none.
pub fn seconds(now: Tick, second: &[[u8; ANSWER_LEN]; OBSERVERS]) -> Result<Round, AnswerReason> {
    let mut all: [Decoded; OBSERVERS] = [(Whose::Ring(Seat::Coordinator), None); OBSERVERS];
    for ((to, seat), bytes) in all.iter_mut().zip(Seat::ALL).zip(second) {
        let decoded = Second::decode(bytes).map(|answer| (answer.tick(), answer.verdict()));
        *to = (Whose::Ring(seat), decoded);
    }
    one_round(now, &all)
}

/// Answers read in `now`, in order, in the two passes the module says.
fn one_round<const N: usize>(now: Tick, answers: &[Decoded; N]) -> Result<Round, AnswerReason> {
    let mut clear = [Round::ZERO; N];
    for ((whose, answer), round) in answers.iter().zip(&mut clear) {
        *round = one(now, *whose, *answer)?;
    }
    let Some(first) = clear.first().copied() else {
        return Err(AnswerReason::NotThere(Whose::Ring(Seat::Coordinator)));
    };
    match answers.iter().zip(clear).find(|(_, round)| *round != first) {
        Some(((whose, _), round)) => Err(AnswerReason::OtherRound {
            whose: *whose,
            round,
            first,
        }),
        None => Ok(first),
    }
}

/// The first pass on one answer: not there, of another period, a finding, asked in that
/// order; or the round it is clear for.
fn one(now: Tick, whose: Whose, answer: Option<(Tick, Verdict)>) -> Result<Round, AnswerReason> {
    let Some((tick, verdict)) = answer else {
        return Err(AnswerReason::NotThere(whose));
    };
    if tick != now {
        return Err(AnswerReason::OtherPeriod(whose));
    }
    match verdict {
        Verdict::Clear { round } => Ok(round),
        Verdict::Found(finding) => Err(AnswerReason::Found(whose, finding)),
    }
}
