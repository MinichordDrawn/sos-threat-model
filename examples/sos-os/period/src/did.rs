//! What a piece did, beyond its writes, given back by value: a fresh value for each piece,
//! so that nothing can be read from a piece before. `protocol.md`, "One period";
//! `spaces.md`, "A piece runs in one domain, to its end, and nothing is kept".
//!
//! These are plain values. The kernel drops them: nothing the system does depends on
//! them, and nothing of them is kept from one piece to the next. The simulator reads them
//! to say what each entry did. A field left `None` or `false` was not reached.

use crate::Drained;
use sos_types::{Round, Verdict, Vote};

/// What a piece did, by its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    /// H0's drain: what it read and what the way in answered.
    Drain(Drained),
    /// A first or a second look.
    Look(Looked),

    /// A doing's check and fill.
    CheckAndFill(Filled),
    /// A doing's step.
    Step(Stepped),
    /// A doing's copy.
    Copy(Copied),
    /// A vote.
    Vote(Voted),
    /// A record.
    Record(Recorded),
    /// A repair slice's kernel part.
    Repair(Repaired),
    /// A member's step 4 of repair: its writes are all it did.
    MemberRepair,
    /// H0's send: whether it read all it reads. What it gives back to be sent is given back
    /// by `run_send`, not here: with a program's rows among it, it is too large to ride in
    /// a plain value every piece gives back (`records/briefs/141`).
    Send(bool),
}

/// What a look did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// The verdict the rules gave, or `None` if the look stopped before it had one, or was
    /// made whole in this period already and did nothing.
    pub verdict: Option<Verdict>,
}

/// What a doing's check and fill did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filled {
    /// Whether the kernel had a permit.
    pub permit: Option<bool>,
    /// Whether the kernel's check before the step, the rule of `work`, let it enter: the
    /// stage not filled in this period already, its side's slot for the round of every
    /// part labelled for the round, and a round after the one held. At the largest round,
    /// which has no next, it does not enter, however the labels stand.
    pub enters: Option<bool>,
}

/// What a doing's step did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stepped {
    /// Whether every slot of its side for the round its hart holds was labelled for that
    /// round, the rule of `work` it asks of itself.
    pub labelled: Option<bool>,
    /// Whether its write of its stage was made.
    pub wrote: bool,
}

/// What a doing's copy did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Copied {
    /// Whether the kernel had a permit.
    pub permit: Option<bool>,
    /// Whether the copy's check of `work`, asked from that permit's round, said to copy:
    /// the stage filled in this period, and a slot named to copy into.
    pub copies: Option<bool>,
}

/// What a vote did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Voted {
    /// The vote the rule gave, noted before any copy of it is written.
    pub vote: Option<Vote>,
}

/// What a record did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Recorded {
    /// The round number the hart set: `Some` only when the write of it was made.
    pub set: Option<Round>,
}

/// What a repair slice's kernel part did, beyond its writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repaired {
    /// Whether the hart's observer may be entered for step 4, or `None` if not reached.
    pub may_enter: Option<bool>,
}
