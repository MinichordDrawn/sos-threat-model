//! The looks about a program: its bare ring's two, and the OS member's entry for it.
//! `programs.md`, "The bare ring".
//!
//! A bare ring does not look at the bytes of the program's value. Each of its four
//! observers, the coordinator and the members alike, checks what the protocol stands on:
//!
//! | Look | Each checks |
//! | --- | --- |
//! | first | the four harts hold one round number for the program; the slot for that round is labelled for it |
//! | second | the four round numbers again; the other slot is labelled for the next round and this period: a step was done |
//!
//! Each look is a function of the ring's [`Shape`], whose one variant now is the bare ring:
//! a deeper shape is a variant more, with checks of its own beside these.
//!
//! The OS's member, in its entry for the program, compares each of the program's pieces'
//! code and page tables with its own reference, and then each of its references with that
//! of the member it checks, in id order, and answers in the program's scope: clear for the
//! round its own hart holds for the program, or the first thing that differs. Its caller
//! makes the comparisons where the things lie and hands the rule what they came to.

use super::numbers;
use sos_types::program::{About, Finding, First, Label, Round, Second, Verdict, FIXED};
use sos_types::{Shape, Tick, HARTS, LABEL_LEN, SLOTS};

/// A label as its reader copied it out: its bytes, or `None` where the two copyings
/// differed and it is not there.
pub type Read = Option<[u8; LABEL_LEN]>;

/// The first look of an observer of a program's ring of shape `shape`, in `now`, from the
/// four round numbers for the program and the labels of the value's two slots, in slot
/// order.
pub fn first(shape: Shape, now: Tick, rounds: &[Round; HARTS], labels: &[Read; SLOTS]) -> First {
    let verdict = match shape {
        Shape::Bare => bare_first(rounds, labels),
    };
    First::new(now, verdict)
}

/// The second look of an observer of a program's ring of shape `shape`, in `now`.
pub fn second(shape: Shape, now: Tick, rounds: &[Round; HARTS], labels: &[Read; SLOTS]) -> Second {
    let verdict = match shape {
        Shape::Bare => bare_second(now, rounds, labels),
    };
    Second::new(now, verdict)
}

/// The OS member's answer about a program in `now`: clear for `held`, the round its own
/// hart holds for the program, where every one of the program's fixed things equals the
/// member's reference, `things`, and every reference equals that of the member it checks,
/// `references`, each in id order; or the first that does not.
pub fn about(now: Tick, held: Round, things: &[bool; FIXED], references: &[bool; FIXED]) -> About {
    let first_differing = |equal: &[bool; FIXED]| {
        (0..FIXED)
            .zip(equal)
            .find(|(_, equal)| !**equal)
            .and_then(|(at, _)| sos_types::program::FixedId::new(at))
    };
    let verdict = match (first_differing(things), first_differing(references)) {
        (Some(id), _) => Verdict::Found(Finding::FixedDiffers(id)),
        (None, Some(id)) => Verdict::Found(Finding::ReferenceDiffers(id)),
        (None, None) => Verdict::Clear { round: held },
    };
    About::new(now, verdict)
}

/// The bare ring's first look: one round on four harts, and the slot for it labelled for
/// it.
fn bare_first(rounds: &[Round; HARTS], labels: &[Read; SLOTS]) -> Verdict {
    let Some(round) = numbers::held_by_all(rounds) else {
        return Verdict::Found(Finding::RoundsDiffer);
    };
    if labelled(labels, round, |label| label.names(round)) {
        Verdict::Clear { round }
    } else {
        Verdict::Found(Finding::WrongLabel)
    }
}

/// The bare ring's second look: one round on four harts again, and the other slot labelled
/// for the next round and this period. At the largest round there is no next round, and no
/// step was done: the result is missing.
fn bare_second(now: Tick, rounds: &[Round; HARTS], labels: &[Read; SLOTS]) -> Verdict {
    let Some(round) = numbers::held_by_all(rounds) else {
        return Verdict::Found(Finding::RoundsDiffer);
    };
    let Some(next) = round.next() else {
        return Verdict::Found(Finding::ResultMissing);
    };
    let made = Label::For {
        round: next,
        made: now,
    };
    if labelled(labels, next, |label| label == made) {
        Verdict::Clear { round }
    } else {
        Verdict::Found(Finding::ResultMissing)
    }
}

/// Whether the slot that holds `round` has a label, there and a label's form, that `holds`.
fn labelled(labels: &[Read; SLOTS], round: Round, holds: impl Fn(Label) -> bool) -> bool {
    round
        .slot()
        .pick(labels)
        .as_ref()
        .and_then(Label::decode)
        .is_some_and(holds)
}
