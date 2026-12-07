//! The slices of a period, and what each hart runs in each. `protocol.md`, "One period":
//! phases are cut by edges from the one clock, within a phase no entry reads what another
//! entry of that phase writes, and the repair phase is the one exception, where the harts go
//! one after another; `harts.md`, "One period, on four harts", and its table: in a phase
//! each hart runs its own entry, the four at once, and a hart with no entry in a phase
//! waits for the next edge. `programs.md`, "A period, with a program": every entry of a
//! program runs in a slice of the program's own, after the kernel's of that phase, and in
//! the vote, the record and each repair the kernel's scope's entry comes first and the
//! program's after it, in the same slice (`records/briefs/135`, decided 1 and 3).
//!
//! [`SliceFor`] says what a slice is for: H0's drain, the first look, the program's first
//! look, the work of one row of the step table, the program's work, H0's send, the second
//! look, the program's second look, the vote, the record, or one hart's repair. `edge.md`,
//! "A period, with the edge": in is first in every period, before the first look; out lies
//! after the work and before the second look.
//! [`slices`] gives every slice of a period in its order, and [`SLICES`] how many there are,
//! each worked out from the lists of `types`, the step table of `parts` and the machine's
//! one program, and written nowhere else. Where a slice lies in time is the clock's, which
//! makes a slice only from a reading of the counter and asks this module what it is for.
//!
//! [`SliceFor::runs`] is the one function that says what a hart runs in a slice, a
//! [`Runs`]: nothing; one entry; the kernel's scope's entry and then the program's, the
//! second begun where the first ends; or, in the program's first look on H1, H2 and H3, two
//! of the program's entries in two domains, the OS member's entry for the program in the
//! slice's first half and the program's member's first look in its second. A kernel learns
//! nothing at a user piece's end but the clock, so where one hart enters two domains in one
//! slice the clock, and not the end of the first, says when the second begins. No table of
//! it is stored. The kernel and the observers' programs both take it from here, through the
//! clock's slice. Its tests hold it to `programs.md`'s table and to the schedule with a
//! program: run slice by slice and hart by hart, the entries are the period's with a
//! program, each in one slice and one hart's, its own.

use crate::program::{ProgramEntry, Scoped};
use crate::{Entry, IN, OUT};

use sos_parts::program::{PROGRAMS, STEP_HART};
use sos_parts::tables::{Doing, Row, STEPS};
use sos_types::{Hart, Seat, Side, HARTS};

/// What a slice of a period is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliceFor {
    /// The in slice: H0's drain, and nothing on the others.
    In,
    /// The first look: every hart's observer.
    FirstLook,
    /// The program's first look: its coordinator's on H0, and on H1, H2 and H3 the OS
    /// member's entry for the program and then the program's member.
    ProgramFirstLook,
    /// The work, for this row of the step table: every hart the step table names for it.
    Work(Row),
    /// The program's work: its doing, on its step's hart alone.
    ProgramWork,
    /// The out slice: H0's send, and nothing on the others.
    Out,
    /// The second look: every hart's observer.
    SecondLook,
    /// The program's second look: its four observers.
    ProgramSecondLook,
    /// The vote: every hart, for the kernel's scope and then for the program.
    Vote,
    /// The record: every hart, for the kernel's scope and then for the program.
    Record,
    /// This hart's repair, for the kernel's scope and then for the program, and nothing on
    /// the others.
    Repair(Hart),
}

/// What a hart runs in a slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    /// Nothing: the hart waits for the next edge.
    Nothing,
    /// This entry, of either scope, alone.
    One(Scoped),
    /// The kernel's scope's entry, begun at the slice's edge, and then the program's, begun
    /// where the kernel's ends, in the same slice: the vote, the record and a repair.
    Then(Entry, ProgramEntry),
    /// Two of the program's entries in two domains: the first begun at the slice's edge and
    /// run in its first half, the second begun at its middle and run in its second half.
    /// The program's first look on H1, H2 and H3: the OS member's entry for the program and
    /// then the program's member.
    Halves(ProgramEntry, ProgramEntry),
}

impl Runs {
    /// Its entries in the order the hart runs them: none, one, or two.
    pub fn entries(self) -> impl Iterator<Item = Scoped> {
        let (first, second) = match self {
            Runs::Nothing => (None, None),
            Runs::One(entry) => (Some(entry), None),
            Runs::Then(kernel, program) => {
                (Some(Scoped::Kernel(kernel)), Some(Scoped::Program(program)))
            }
            Runs::Halves(first, second) => {
                (Some(Scoped::Program(first)), Some(Scoped::Program(second)))
            }
        };
        first.into_iter().chain(second)
    }
}

/// The slices of a phase that has one, the in slice and the out slice, and each of a
/// program's three for its one program.
const ONE: usize = 1;

/// The program's slices: its first look, its work and its second look, for each program.
const PROGRAM_SLICES: usize = 3 * PROGRAMS;

// The slices are said for the machine's one program. A second program is three slices
// more, and how its entries share them is not built.
const _: () = assert!(PROGRAMS == 1, "the slices are said for one program");

/// How many slices a period has: one for the drain, one for the first look, one for each
/// row of the step table, one for the send, one for the second look, one for the vote, one
/// for the record, one for each hart's repair, and the program's three. A test holds it to
/// the count of [`slices`].
pub const SLICES: usize = ONE + ONE + STEPS + ONE + ONE + ONE + ONE + HARTS + PROGRAM_SLICES;

/// Every slice of a period, in order: in, the first look, the program's first look, the
/// work of each row in table order, the program's work, the send, the second look, the
/// program's second look, the vote, the record, and last the repair of each hart in hart
/// order. An iterator over the fixed lists, so it needs no heap and holds exactly the
/// slices those lists give.
pub fn slices() -> impl Iterator<Item = SliceFor> {
    [
        SliceFor::In,
        SliceFor::FirstLook,
        SliceFor::ProgramFirstLook,
    ]
    .into_iter()
    .chain(Row::all().map(SliceFor::Work))
    .chain([
        SliceFor::ProgramWork,
        SliceFor::Out,
        SliceFor::SecondLook,
        SliceFor::ProgramSecondLook,
        SliceFor::Vote,
        SliceFor::Record,
    ])
    .chain(Hart::ALL.map(SliceFor::Repair))
}

impl SliceFor {
    /// What `hart` runs in this slice: the one function of the slice and the hart, total,
    /// that the kernel and the observers' programs take what a hart runs from. Every entry
    /// of the period with a program is run in one slice by one hart, its own, which the
    /// tests hold.
    pub fn runs(self, hart: Hart) -> Runs {
        let kernel = |entry| Runs::One(Scoped::Kernel(entry));
        let program = |entry| Runs::One(Scoped::Program(entry));
        match self {
            SliceFor::FirstLook => kernel(Entry::FirstLook(hart.seat())),
            SliceFor::ProgramFirstLook => match hart.seat() {
                Seat::Coordinator => program(ProgramEntry::FirstLook(Seat::Coordinator)),
                Seat::Member(member) => Runs::Halves(
                    ProgramEntry::About(member),
                    ProgramEntry::FirstLook(Seat::Member(member)),
                ),
            },
            SliceFor::Work(row) => {
                own_doing(row, hart).map_or(Runs::Nothing, |doing| kernel(Entry::Doing(doing)))
            }
            SliceFor::ProgramWork if hart == STEP_HART => program(ProgramEntry::Doing),
            SliceFor::SecondLook => kernel(Entry::SecondLook(hart.seat())),
            SliceFor::ProgramSecondLook => program(ProgramEntry::SecondLook(hart.seat())),
            SliceFor::Vote => Runs::Then(Entry::Vote(hart), ProgramEntry::Vote(hart)),
            SliceFor::Record => Runs::Then(Entry::Record(hart), ProgramEntry::Record(hart)),
            SliceFor::In if hart == IN => kernel(Entry::Drain),
            SliceFor::Out if hart == OUT => kernel(Entry::Send),
            SliceFor::Repair(own) if own == hart => {
                Runs::Then(Entry::Repair(hart), ProgramEntry::Repair(hart))
            }
            SliceFor::In | SliceFor::Out | SliceFor::ProgramWork | SliceFor::Repair(_) => {
                Runs::Nothing
            }
        }
    }
}

/// The doing of `row` the step table names `hart` for, on either side, or `None` where it
/// names that hart for neither.
fn own_doing(row: Row, hart: Hart) -> Option<Doing> {
    Side::ALL
        .into_iter()
        .map(|side| Doing::new(row, side))
        .find(|doing| doing.hart() == hart)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
