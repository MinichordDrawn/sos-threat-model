//! A program's entry run as told, and how it is run: its limit, a hand, a landing, what it
//! is told and how its step ends. `records/briefs/132`, decided 6 and item 1.
//!
//! Only the told part is replaced, as for the kernel's (`told`): the writes are still made
//! by the entry's own writer, in its own order, through `period`'s one-writer check. A look
//! about the program is told what it answers each hart, or that it gives a hart none; a
//! step is told to write nothing, so its stage's body stays the pattern of the fill, or to
//! write its own result with the first byte turned over, a value that is not the step's.

use super::hand::ProgramHand;
use super::landing::ProgramLanding;
use super::StepEnds;
use crate::outcome::Limit;
use sos_period::program::{Call, ProgramEntry};
use sos_types::program::Verdict;
use sos_types::HARTS;

/// What a step run as told writes into its stage's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Nothing: its write is dropped, and the body holds the pattern of the fill.
    Pattern,
    /// Its own result with every bit of the first byte turned over.
    Turned,
}

/// What a program's entry is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramTold {
    /// Nothing: every write is as its piece makes it.
    Nothing,
    /// A look about the program, `entry`, an OS member's entry or a look of the program's
    /// ring, answering each hart, in hart order, what `answers` gives; `None` is no answer.
    Answers {
        /// The look.
        entry: ProgramEntry,
        /// What it answers each hart.
        answers: [Option<Verdict>; HARTS],
    },
    /// The step writes `Body` in place of its result.
    Body(Body),
}

/// How a program's entry is run: at most `limit` of its writes, with a hand or none, a
/// landing or none, told something or nothing, and its step ending as `ends` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramHow {
    /// How many of its writes it may make.
    pub limit: Limit,
    /// A hand to land after its count of writes.
    pub hand: Option<ProgramHand>,
    /// A change to land in one of its user pieces once the comparison lets it in.
    pub landing: Option<ProgramLanding>,
    /// What it is told.
    pub told: ProgramTold,
    /// How its step ends.
    pub ends: StepEnds,
}

impl ProgramHow {
    /// Whole, by the rules, the step calling in the first half of its slice: a clean entry.
    pub const WHOLE: ProgramHow = ProgramHow {
        limit: Limit::Whole,
        hand: None,
        landing: None,
        told: ProgramTold::Nothing,
        ends: StepEnds::Calls(Call::InFirstHalf),
    };
}
