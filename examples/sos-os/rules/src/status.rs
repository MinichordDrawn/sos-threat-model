//! The status row as a value: what H0's gate read, made by a total function of what the
//! send read. `edge.md`, "The send": the period; the permit for `r`, or the reason; with a
//! permit, whether the two sides were labelled, equal and a value, or which of the three
//! failed; and of the period before, the votes' reading and, where they were not all yes,
//! the second answers' reading.
//!
//! It is H0's own reading of its own copies and is not recorded state. A [`Status`] is made
//! only by [`status`], from a [`Gate`] and the votes and second answers as stored. A gate
//! with a permit is made only from a [`Spent`], a permit spent, and a permit only the
//! gate's one function makes, so no status says there was a permit where that function
//! gave none, nor one its taker did not spend. The gate works out the sides itself, from
//! the slots it is handed, for the round the permit spent gives: so no status says sides
//! that were not worked out, or worked out for another round (`records/briefs/120`, item
//! 2). Its rows' cells are `row`'s.

use crate::gate::{Reason, Spent};
use crate::program;
use crate::program::read::{AnswerReason as ProgramReason, Whose};
use crate::read::{self, AnswerReason};
use crate::record::{self, VotesReason};
use crate::view::{PartRow, SlotView};
use sos_types::{Round, Tick, ANSWER_LEN, HARTS, OBSERVERS, VOTE_LEN};

/// The longest name of a program the status's rows say has the lower screen, in a field of
/// fixed width: a program's name is no longer, or its table does not build.
pub const NAME_LEN: usize = 7;

/// What H0's gate read in one period's send, and what its copies say of the period before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    period: Tick,
    gate: Gate,
    before: Before,
}

impl Status {
    /// The period of the send.
    pub const fn period(&self) -> Tick {
        self.period
    }

    /// The permit, with what the sides were found to be, or the reason.
    pub const fn gate(&self) -> Gate {
        self.gate
    }

    /// The votes' reading of the period before, and the second answers' where they were
    /// not all yes.
    pub const fn before(&self) -> Before {
        self.before
    }
}

/// The permit for a round, with the sides as the send found them, or the reason there is
/// no permit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// A permit, and the sides.
    Permit(Permitted),
    /// No permit, for this reason.
    Reason(Reason),
}

impl Gate {
    /// A gate with a permit the send has spent, `spent`, which it takes, and the sides it
    /// works out of `a` and `b`, side A's and side B's slots of the parts of `rows`, for the
    /// round the permit spent gives, by `sides`: so the round the sides are judged for is the
    /// spent permit's, and no other, and no gate says sides that were not worked out
    /// (`records/briefs/120`, item 2).
    ///
    /// It takes a permit spent, and no permit read and not spent (`records/briefs/107`):
    ///
    /// ```compile_fail,E0308
    /// use sos_rules::gate::permit;
    /// use sos_rules::status::Gate;
    /// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
    /// let (now, held) = (Tick::new(7), Round::new(12));
    /// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
    /// let given = permit(now, Hart::H0, held, &first).unwrap();
    /// let gate = Gate::permitted(given, &[], &[], &[]);
    /// ```
    ///
    /// and its twin, the same but for that one line, builds and runs:
    ///
    /// ```
    /// use sos_rules::gate::permit;
    /// use sos_rules::status::Gate;
    /// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
    /// let (now, held) = (Tick::new(7), Round::new(12));
    /// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
    /// let given = permit(now, Hart::H0, held, &first).unwrap();
    /// let gate = Gate::permitted(given.spend(now, Hart::H0, held).unwrap(), &[], &[], &[]);
    /// ```
    ///
    /// One permit spent makes one gate:
    ///
    /// ```compile_fail,E0382
    /// use sos_rules::gate::permit;
    /// use sos_rules::status::Gate;
    /// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
    /// let (now, held) = (Tick::new(7), Round::new(12));
    /// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
    /// let spent = permit(now, Hart::H0, held, &first).unwrap().spend(now, Hart::H0, held).unwrap();
    /// let (one, two) = (Gate::permitted(spent, &[], &[], &[]), Gate::permitted(spent, &[], &[], &[]));
    /// ```
    ///
    /// and its twin, with a second permit read and spent, builds and runs:
    ///
    /// ```
    /// use sos_rules::gate::permit;
    /// use sos_rules::status::Gate;
    /// use sos_types::{First, Hart, Round, Tick, Verdict, OBSERVERS};
    /// let (now, held) = (Tick::new(7), Round::new(12));
    /// let first = [First::new(now, Verdict::Clear { round: held }).encode(); OBSERVERS];
    /// let spent = permit(now, Hart::H0, held, &first).unwrap().spend(now, Hart::H0, held).unwrap();
    /// let again = permit(now, Hart::H0, held, &first).unwrap().spend(now, Hart::H0, held).unwrap();
    /// let (one, two) = (Gate::permitted(spent, &[], &[], &[]), Gate::permitted(again, &[], &[], &[]));
    /// ```
    pub fn permitted<const N: usize>(
        spent: Spent,
        rows: &[PartRow; N],
        a: &[SlotView<'_>; N],
        b: &[SlotView<'_>; N],
    ) -> Gate {
        let round = spent.round();
        Gate::Permit(Permitted {
            round,
            sides: sides(round, rows, a, b),
            lower: None,
        })
    }

    /// A gate with no permit, for `reason`.
    pub const fn refused(reason: Reason) -> Gate {
        Gate::Reason(reason)
    }

    /// This gate saying who has the lower screen, `lower`, where it is a permit whose two
    /// sides agree; any other gate as it is, since what is shown is read from the kernel's
    /// value only as the two sides agree on it (`records/briefs/141`, decided 5 and 6).
    #[must_use]
    pub const fn with_lower(self, lower: Lower) -> Gate {
        match self {
            Gate::Permit(Permitted {
                round,
                sides: Sides::Agree,
                ..
            }) => Gate::Permit(Permitted {
                round,
                sides: Sides::Agree,
                lower: Some(lower),
            }),
            Gate::Permit(_) | Gate::Reason(_) => self,
        }
    }
}

/// A permit's round and the sides as the send found them for it, and where they agree, who
/// has the lower screen. Made only from a permit spent, by [`Gate::permitted`], which works
/// the sides out for that round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permitted {
    round: Round,
    sides: Sides,
    lower: Option<Lower>,
}

impl Permitted {
    /// The round the permit was for.
    pub const fn round(&self) -> Round {
        self.round
    }

    /// What the two sides' slots for that round were found to be.
    pub const fn sides(&self) -> Sides {
        self.sides
    }

    /// Who has the lower screen, where the sides agree and the send said: `None` otherwise.
    pub const fn lower(&self) -> Option<Lower> {
        self.lower
    }
}

/// Who has the lower screen, by H0's own reading at its send (`programs.md`, "A program's
/// screen"; `records/briefs/141`, decided 6): what the kernel's value as compared shows,
/// and for a program what H0 read of it. Not recorded state, as the status is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lower {
    /// The menu: the kernel's.
    Menu,
    /// A program.
    Program {
        /// Its name, as the menu draws it: [`NAME_LEN`] bytes at most, which its table holds.
        name: &'static [u8],
        /// The program's round H0 holds, or `None` where the system has no such program.
        held: Option<sos_types::program::Round>,
        /// Why H0 sends nothing of its rows, or `None` where it sends them.
        stopped: Option<Stopped>,
    },
}

/// Why H0 sends nothing of the rows of the program shown: whose answer stopped it, or what
/// else did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// H0's kernel's permit, made again for the program's, said no.
    Kernel,
    /// This answer about the program, of its ring or of an OS member, was not clear for one
    /// round with the rest: the first that was not, as the program's gate reads them.
    Answer(Whose),
    /// The seven were clear for a round of the program that H0 does not hold.
    NotHeld,
    /// H0 had its permit, and the slot for its round was not labelled for it.
    Label,
    /// The system has no program at that place of its table.
    NoProgram,
}

impl Stopped {
    /// Why a program's gate gave H0 no permit, as the status says it.
    pub const fn of(reason: program::gate::Reason) -> Stopped {
        match reason {
            program::gate::Reason::Kernel => Stopped::Kernel,
            program::gate::Reason::NotHeld { .. } => Stopped::NotHeld,
            program::gate::Reason::Answer(
                ProgramReason::NotThere(whose)
                | ProgramReason::OtherPeriod(whose)
                | ProgramReason::Found(whose, _)
                | ProgramReason::OtherRound { whose, .. },
            ) => Stopped::Answer(whose),
        }
    }
}

/// What side A's slot for the round and side B's were found to be, part by part in table
/// order, the three asked in this order: both labelled for the round; equal, label and
/// bytes; and the bytes a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sides {
    /// Both labelled for the round, equal, and a value: they agree.
    Agree,
    /// One or both not labelled for the round: a slot not there is not labelled.
    NotLabelled,
    /// Both labelled, and not equal.
    Differ,
    /// Equal, and not a value.
    NotAValue,
}

/// The votes of the period before, as the record reads them, and where they were not all
/// yes, the second answers of that period as the first answers are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Before {
    /// All four were yes for this round.
    Yes {
        /// The round.
        round: Round,
    },
    /// They were not all yes.
    Not {
        /// Why, as the record reads them.
        votes: VotesReason,
        /// The second answers' reading: the round all four were clear for, or the reason.
        seconds: Result<Round, AnswerReason>,
    },
}

/// The status of the send in period `now`: `gate`, and the four votes and the four second
/// answers H0 holds, read under the period before. Total: every argument has a status.
pub fn status(
    now: Tick,
    gate: Gate,
    votes: &[[u8; VOTE_LEN]; HARTS],
    seconds: &[[u8; ANSWER_LEN]; OBSERVERS],
) -> Status {
    let was = Tick::new(now.get().saturating_sub(1));
    let before = match record::reading(was, votes) {
        Ok(round) => Before::Yes { round },
        Err(votes) => Before::Not {
            votes,
            seconds: read::seconds(was, seconds),
        },
    };
    Status {
        period: now,
        gate,
        before,
    }
}

/// What side A's slots `a` and side B's `b` for `round` are, part by part in the order of
/// `rows`, the part table: the first part either is not labelled for the round, else the
/// first whose two are not equal, label and bytes, else the first whose bytes are not a
/// value; or that they agree. A slot not there is labelled for no round. Asked only by
/// [`Gate::permitted`], for the round of a permit spent.
fn sides<const N: usize>(
    round: Round,
    rows: &[PartRow; N],
    a: &[SlotView<'_>; N],
    b: &[SlotView<'_>; N],
) -> Sides {
    let parts = || rows.iter().zip(a.iter().zip(b));
    if !parts().all(|(_, (a, b))| a.names_round(round) && b.names_round(round)) {
        Sides::NotLabelled
    } else if !parts().all(|(_, (a, b))| a.same(b)) {
        Sides::Differ
    } else if !parts().all(|(row, (a, _))| row.is_value(a.bytes())) {
        Sides::NotAValue
    } else {
        Sides::Agree
    }
}

/// A status of any parts, for the tests of the row alone.
#[cfg(test)]
pub(crate) const fn status_of(period: Tick, gate: Gate, before: Before) -> Status {
    Status {
        period,
        gate,
        before,
    }
}

/// A gate with a permit for `round` and `sides`, for the tests of the row alone.
#[cfg(test)]
pub(crate) const fn permitted_for(round: Round, sides: Sides) -> Gate {
    Gate::Permit(Permitted {
        round,
        sides,
        lower: None,
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
