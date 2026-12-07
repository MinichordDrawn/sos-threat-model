//! What is counted of a run of a system with a program, and not judged. `records/briefs/132`,
//! decided 4 and 5: for every fault, whether the program's value at the end is the counter's
//! own function of the rounds it recorded and the keys it was handed, and whether the
//! program's round was still being recorded in the last two of the eight periods after the
//! fault's. No claim of `programs.md` says a bare program's value is right, nor that a
//! program comes back from a changed label of its value: the counts are how we learn what
//! it does. That it comes back from a fault of the kernel's scope was counted here first,
//! and is judged now, by claim 6 (`records/briefs/136`, item 3).
//!
//! The program's state of each round is worked out from the run under test as the kernel's
//! `S(r)` is: its value at boot for round 0, and for a round made in a period, the program's
//! own step of the state of the round before and that period's keys, the period's input by
//! the simulator's own reading of the three copies at its end and the one taking, written in
//! a head as the kernel of the step's hart writes it.

use super::note::ScopedRun;
use crate::state::input;
use sos_parts::program::value::state_of;
use sos_parts::program::{head_of, keys_of, Name, ProgramRow, VALUE_LEN};
use sos_types::program::{Label, Round};
use sos_types::HARTS;

/// The program's value at the run's end, against the counter's own function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Value {
    /// The value of the round three or more harts hold is the function's.
    Right,
    /// It is a value the function does not give.
    Wrong,
    /// The function gives that round no value: a round before it has none, or a period it
    /// was made in has no keys that can be taken.
    NoState,
    /// The slot for the round is not labelled for it.
    NotLabelled,
    /// No round is held by three or more harts.
    NoRound,
}

/// Whether the program's round was recorded in the seventh and the eighth period after the
/// fault's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lately {
    /// In both.
    Both,
    /// In the seventh alone.
    SeventhAlone,
    /// In the eighth alone.
    EighthAlone,
    /// In neither.
    Neither,
    /// The run ended before the eighth.
    NotRun,
}

/// What is counted of one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Counted {
    /// The program's value at the end.
    pub value: Value,
    /// Its round in the last two of the eight.
    pub lately: Lately,
}

/// The program's state of every round made in `run`, as bytes, by `row`'s step.
fn states(run: &ScopedRun, row: &ProgramRow) -> Vec<(Round, Option<[u8; VALUE_LEN]>)> {
    let mut known = vec![(Round::ZERO, Some((row.start)().encode()))];
    for (note, kernel) in run.program.iter().zip(&run.kernel.periods) {
        let Some(round) = made(note) else {
            continue;
        };
        if round == Round::ZERO {
            continue;
        }
        let before = round.get().checked_sub(1).map(Round::new);
        let before = known
            .iter()
            .find(|(one, _)| Some(*one) == before)
            .and_then(|(_, state)| *state);
        // The keys as the step is handed them: written in a head and read back from it.
        let state = before.zip(input(kernel)).map(|(before, keys)| {
            (row.step)(&state_of(&before), &keys_of(&head_of(&keys))).encode()
        });
        known.retain(|(one, _)| *one != round);
        known.push((round, state));
    }
    known
}

/// The program's round made in the period `note` keeps: recorded there, or three or more
/// harts holding it at the period's end where fewer did at the start of its record phase.
fn made(note: &super::note::ProgramNote) -> Option<Round> {
    note.recorded().or_else(|| {
        let end = note.rounds_at_end()?;
        held_by_most(&end)
            .filter(|round| note.record_start.iter().filter(|one| *one == round).count() < 3)
    })
}

/// The round three or more of `rounds` hold.
fn held_by_most(rounds: &[Round; HARTS]) -> Option<Round> {
    rounds
        .iter()
        .copied()
        .find(|round| rounds.iter().filter(|one| *one == round).count() >= 3)
}

/// What is counted of `run`, of the program of `row`, a fault's run whose fault's period is
/// the kernel's run's.
pub fn count(run: &ScopedRun, row: &ProgramRow) -> Counted {
    Counted {
        value: value(run, row),
        lately: lately(run),
    }
}

/// The program's value at the run's end.
fn value(run: &ScopedRun, row: &ProgramRow) -> Value {
    let Some(last) = run.program.last() else {
        return Value::NoRound;
    };
    let Some(round) = last
        .rounds_at_end()
        .and_then(|rounds| held_by_most(&rounds))
    else {
        return Value::NoRound;
    };
    let label = last
        .at_end(Name::Label(round.slot()))
        .and_then(|bytes| bytes.try_into().ok())
        .and_then(|bytes| Label::decode(&bytes));
    if !label.is_some_and(|label| label.names(round)) {
        return Value::NotLabelled;
    }
    let Some(state) = states(run, row)
        .into_iter()
        .find(|(one, _)| *one == round)
        .and_then(|(_, state)| state)
    else {
        return Value::NoState;
    };
    if last.at_end(Name::Bytes(round.slot())) == Some(state.as_slice()) {
        Value::Right
    } else {
        Value::Wrong
    }
}

/// Whether the program's round was recorded in the seventh and eighth periods after the
/// fault's.
fn lately(run: &ScopedRun) -> Lately {
    let Some(fault) = run
        .program
        .iter()
        .position(|note| note.period == run.kernel.fault_period)
    else {
        return Lately::NotRun;
    };
    let at = |after: usize| {
        fault
            .checked_add(after)
            .and_then(|index| run.program.get(index))
            .map(|note| note.recorded().is_some())
    };
    match (at(7), at(8)) {
        (Some(true), Some(true)) => Lately::Both,
        (Some(true), Some(false)) => Lately::SeventhAlone,
        (Some(false), Some(true)) => Lately::EighthAlone,
        (Some(false), Some(false)) => Lately::Neither,
        _ => Lately::NotRun,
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
    use crate::one::Clean;
    use crate::program::{ProgramByte, ProgramChange, ProgramLabel};
    use crate::scoped::one::{ProgramWhat, ScopedFault};
    use crate::scoped::place::{ScopedBetween, ScopedPlace};
    use crate::scoped::trial::run_typed;
    use crate::Phase;
    use core::num::NonZeroU8;
    use sos_parts::program::COUNTER;
    use sos_types::SlotId;

    /// The count of a run of `change` at the edge before period 2's vote, typed by a seed.
    fn counted(change: ProgramChange) -> Counted {
        let fault = ScopedFault::Program {
            clean: Clean::One,
            what: ProgramWhat::Stored {
                change,
                at: ScopedPlace::Between(ScopedBetween::edge(Phase::Vote)),
            },
        };
        let typed = crate::trial::typing_choosing(132, 3, &fault);
        count(&run_typed(&fault, &typed).unwrap(), &COUNTER)
    }

    #[test]
    fn a_run_that_changes_nothing_ends_with_the_counter_s_value_still_recording() {
        let nothing = ProgramByte::none(Name::Round(sos_types::Hart::H0), 0);
        assert_eq!(
            counted(ProgramChange::Byte(nothing)),
            Counted {
                value: Value::Right,
                lately: Lately::Both
            }
        );
    }

    #[test]
    fn a_changed_byte_of_the_value_is_a_glitch_the_counter_goes_on_from() {
        // Round 1's value, made in period 2's work, before its vote: the counter, chosen in
        // period 1, is shown from period 2.
        let slot = Round::new(1).slot();
        let byte = ProgramByte::new(Name::Bytes(slot), 9, NonZeroU8::new(0x04).unwrap()).unwrap();
        assert_eq!(
            counted(ProgramChange::Byte(byte)),
            Counted {
                value: Value::Wrong,
                lately: Lately::Both
            }
        );
    }

    #[test]
    fn a_changed_label_of_the_slot_for_the_round_stops_the_program_for_good() {
        // Round 0's slot, the round held, before period 2's vote: recorded in period 2, the
        // slot for round 1 then holds round 1, and round 0's label is what period 3 reads
        // no more.
        let label = ProgramLabel::new(SlotId::Zero, Label::Empty);
        let counted = counted(ProgramChange::Label(label));
        assert_eq!(counted.lately, Lately::Both);
        let other = ProgramLabel::new(Round::new(1).slot(), Label::Empty);
        assert_eq!(
            super::tests::counted(ProgramChange::Label(other)),
            Counted {
                value: Value::NotLabelled,
                lately: Lately::Neither
            }
        );
    }
}
