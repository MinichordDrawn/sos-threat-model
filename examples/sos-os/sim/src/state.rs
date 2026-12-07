//! `S(r)`, the state of each round, worked out from the run under test. `edge.md`, "What
//! this page changes", "What the simulator tries": "`S(r)` is worked out from the inputs of
//! the periods in which a round was recorded or kept, in the run under test. Round 0 counts
//! as recorded"; `records/briefs/105`, decided 8.
//!
//! A period's input, for the judge, is the simulator's own reading of what is stored: the
//! three input copies as the period's end left them, taken in that period by the one taking,
//! `parts`' `take`, which the step calls too. It is never what a step returned. `S(0)` is the
//! kernel's part at boot; the state of a round made in a period is `KernelPart::next` of the
//! state of the round before and that period's input, the one function the step calls. A
//! round whose state cannot be worked out, because the round before has none, the period's
//! input is nothing, or the value has no next, has no state, and no instance holds it.
//!
//! A round is made in a period when it is recorded there, or kept there: three or more harts
//! hold it at the period's end and fewer than three did at the start of its record phase.
//! The simulator makes no late record, so keeping is met only where the page's rules would
//! meet it; the judge works it out all the same.
//!
//! What is shown in a period, for the judge of a system with a program, is what `S(r)` says
//! of the round held at its record phase's start: [`shown_in`] (`records/briefs/138`).

use crate::note::Note;
use sos_parts::input::{CopyId, Input, COPIES, INPUT_LEN};
use sos_parts::kernel_part::{KernelPart, KernelShown, KERNEL_PART_LEN};
use sos_parts::map::Name;
use sos_parts::menu::{Choice, Shown};
use sos_parts::take::take;
use sos_types::{Hart, Part, Round, Tick, HARTS, ROUND_LEN};

/// How many harts holding a round make it recorded.
const MOST: usize = 3;

/// The input of the period `note` keeps, by the simulator's own reading of the three copies
/// at its end and the one taking, in that period; `None` where no two copies of it agree, or
/// a copy was not kept.
pub fn input(note: &Note) -> Option<Input> {
    let mut copies = [[0; INPUT_LEN]; COPIES];
    for (id, copy) in CopyId::ALL.into_iter().zip(copies.iter_mut()) {
        *copy = note.at_end(Name::Input(id))?.try_into().ok()?;
    }
    take(note.period, &copies)
}

/// The round recorded in the period `note` keeps: the one three or more harts hold at the
/// end of its record phase when fewer than three held it at the start.
pub fn recorded(note: &Note) -> Option<Round> {
    newly_held(&note.record_start, &note.record_end)
}

/// The round made in the period `note` keeps: recorded there, or kept there, three or more
/// harts holding it at the period's end where fewer than three did at the start of its
/// record phase.
pub fn made(note: &Note) -> Option<Round> {
    recorded(note).or_else(|| newly_held(&note.record_start, &at_end(note)?))
}

/// The four round numbers at the period's end, as `note` kept them.
fn at_end(note: &Note) -> Option<[Round; HARTS]> {
    let mut rounds = [Round::ZERO; HARTS];
    for (hart, round) in Hart::ALL.into_iter().zip(rounds.iter_mut()) {
        let word: [u8; ROUND_LEN] = note.at_end(Name::Round(hart))?.try_into().ok()?;
        *round = Round::decode(&word);
    }
    Some(rounds)
}

/// The round three or more of `after` hold where fewer than three of `before` did.
fn newly_held(before: &[Round; HARTS], after: &[Round; HARTS]) -> Option<Round> {
    let holding = |rounds: &[Round; HARTS], round: Round| {
        rounds.iter().filter(|held| **held == round).count()
    };
    after
        .iter()
        .copied()
        .find(|round| holding(after, *round) >= MOST && holding(before, *round) < MOST)
}

/// The state of every round met so far in a run, as bytes: `S(0)` from boot, and each round
/// made in a period from the round before and that period's input. A round with no state
/// that can be worked out is held as none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct States {
    known: Vec<(Round, Option<[u8; KERNEL_PART_LEN]>)>,
}

impl States {
    /// `S(0)` alone: round 0 counts as recorded, with the kernel's part at boot.
    pub fn boot() -> States {
        States {
            known: vec![(Round::ZERO, Some(KernelPart::START.encode()))],
        }
    }

    /// Takes in the period `note` keeps: where a round other than 0 is made there, its state
    /// is the round before's taken on by the period's input, and replaces any it had.
    pub fn take_in(&mut self, note: &Note) {
        let Some(round) = made(note).filter(|round| *round != Round::ZERO) else {
            return;
        };
        let state = round
            .get()
            .checked_sub(1)
            .map(Round::new)
            .and_then(|before| self.of(before))
            .and_then(|before| KernelPart::decode(&before))
            .and_then(|before| before.next(&input(note)?))
            .map(|value| value.encode());
        self.known.retain(|(known, _)| *known != round);
        self.known.push((round, state));
    }

    /// The bytes of `S(round)`, or `None` where the round was not made or has no state.
    pub fn of(&self, round: Round) -> Option<[u8; KERNEL_PART_LEN]> {
        self.known
            .iter()
            .find(|(known, _)| *known == round)
            .and_then(|(_, state)| *state)
    }

    /// Every state worked out, after each period of `notes` in order: the states as the
    /// judge holds the period at index `i` to them are at index `i`.
    pub fn of_run(notes: &[Note]) -> Vec<States> {
        let mut states = States::boot();
        notes
            .iter()
            .map(|note| {
                states.take_in(note);
                states.clone()
            })
            .collect()
    }
}

/// The round three or more of `rounds` hold, if any.
fn held_by_most(rounds: &[Round; HARTS]) -> Option<Round> {
    rounds
        .iter()
        .copied()
        .find(|round| rounds.iter().filter(|held| *held == round).count() >= MOST)
}

/// What `S(r)` says is shown in each period of `notes`, in order: the round `r` is the one
/// three or more harts held at the start of the period's record phase, which a program's
/// vote reads, and what is shown is its state's, by the part's own decoding
/// (`records/briefs/138`, decided 4 and 7). `None` where no round is so held, or it has no
/// state.
pub fn shown_in(notes: &[Note]) -> Vec<Option<KernelShown>> {
    let mut states = States::boot();
    notes
        .iter()
        .map(|note| {
            let shown = held_by_most(&note.record_start)
                .and_then(|round| states.of(round))
                .and_then(|bytes| KernelPart::decode(&bytes))
                .map(|value| value.shown());
            states.take_in(note);
            shown
        })
        .collect()
}

/// Whether `S(r)` says a program is shown in the period `period` of `notes`, by
/// [`shown_in`]: false where the period is not among them or it says nothing.
pub fn program_shown_in(notes: &[Note], period: Tick) -> bool {
    notes
        .iter()
        .position(|note| note.period == period)
        .and_then(|at| shown_in(notes).get(at).copied().flatten())
        .is_some_and(|shown| matches!(shown, Shown::Program(_)))
}

/// Whether `S(r)` says the menu is shown in the period `period` of `notes` with its mark on
/// `exit`, by [`shown_in`] (`records/briefs/144`, "What to build", 3): false where the
/// period is not among them or it says nothing.
pub fn exit_marked_in(notes: &[Note], period: Tick) -> bool {
    notes
        .iter()
        .position(|note| note.period == period)
        .and_then(|at| shown_in(notes).get(at).copied().flatten())
        == Some(Shown::Menu(Choice::Exit))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
