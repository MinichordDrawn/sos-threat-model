//! A program's four round numbers, read together by the kernel's scope's rule. `programs.md`,
//! "Repair": a hart whose round number for the program differs from three others takes
//! theirs, by the kernel's scope's rule.
//!
//! The rule is said once, in `crate::numbers`, over the kernel's rounds. A program's are
//! numbers of the same kind in a type of their own, so each function here hands the rule
//! the four as the kernel's rounds of the same numbers, and gives its answer back as a
//! program's: the rule cannot be said a second way for a program. The two types cross only
//! by `program::Round`'s two functions, `as_kernel` and `of_kernel`, as the record's do.

use crate::numbers::{self as rule, NumberRepair as Decided};
use sos_types::program::Round;
use sos_types::{Hart, HARTS};

/// The four numbers as the kernel's rounds, for the rule.
fn numbers(numbers: &[Round; HARTS]) -> [sos_types::Round; HARTS] {
    numbers.map(Round::as_kernel)
}

/// The program's round three or more harts hold, if there is one: `numbers::held_by_most`.
pub fn held_by_most(held: &[Round; HARTS]) -> Option<Round> {
    rule::held_by_most(&numbers(held)).map(Round::of_kernel)
}

/// The program's round all four harts hold, or `None`: `numbers::held_by_all`. Each look
/// of a program's ring takes it as its round.
pub fn held_by_all(held: &[Round; HARTS]) -> Option<Round> {
    rule::held_by_all(&numbers(held)).map(Round::of_kernel)
}

/// What hart `own` does with its round number for the program in its repair, from the four
/// it reads: `numbers::settle`.
pub fn settle(own: Hart, held: &[Round; HARTS]) -> NumberRepair {
    match rule::settle(own, &numbers(held)) {
        Decided::Keep => NumberRepair::Keep,
        Decided::Take(round) => NumberRepair::Take(Round::of_kernel(round)),
    }
}

/// What the rule decides for a hart's round number for a program: keep it, or take another,
/// a program's round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum NumberRepair {
    /// Keep the number held: write nothing.
    Keep,
    /// Take this round, which is not the one held: write it as the hart's number.
    Take(Round),
}
