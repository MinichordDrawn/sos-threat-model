//! Two scopes in the simulator: the kernel's, as built, and a program's beside it.
//! `programs.md`, "How it is built, in order", step 1; `records/briefs/130` and `132`.
//!
//! A machine begun with a system that has a program, `Machine::boot_system`, lays the
//! program's memory beside the kernel's, by `parts`' map of a program, and runs a period with
//! both: the kernel's entries as built, by `Machine::run`, and the program's among them in
//! `period`'s order, by `Machine::run_program`. A program's piece runs over [`store`]'s store,
//! which lends the kernel's memory to be read alone, so nothing a piece does can write a
//! byte of the kernel's scope. The fault run's own hand is not a piece: the landing of an OS
//! member doing wrong in its entry for the program changes a byte of the member's own code
//! or page table, a thing of the kernel's scope, put by the runner between the comparison
//! and the piece (`run`). A machine begun alone, `Machine::boot`, has no
//! program, runs the schedule as built, and refuses a program's entry, `NoProgram`.
//!
//! What a program's entry gives back is a [`ProgramOutcome`], plain data: how it ended, what
//! each piece did, the user piece not entered if one was not, every write with the bytes
//! before and after, the limit it ran under, and what became of a hand and a landing. How it
//! is run is a [`ProgramHow`] (`records/briefs/132`, item 1): its limit of writes, a
//! [`ProgramHand`] landing after a count of them, a [`ProgramLanding`] landing in a user
//! piece just after the comparison lets it in, what it is told, [`ProgramTold`], and how its
//! step ends, [`StepEnds`]: it calls in the first half of its slice, as in a clean period, or
//! late, or never. A change to a program's things is a [`ProgramChange`].

mod change;
mod hand;
mod landing;
mod memory;
pub(crate) mod reading;
mod store;
mod told;

pub use change::{ProgramByte, ProgramChange, ProgramLabel};
pub use hand::{ProgramHand, ProgramHanded};
pub use landing::{LandingChange, ProgramLanding};
pub(crate) use memory::Program;
pub use told::{Body, ProgramHow, ProgramTold};

use crate::memory::Memory;
use crate::outcome::Limit;
use crate::writes::Stop;
use crate::{Ended, Fault, Outcome};
use sos_parts::program::{Name, Writer};
pub use sos_period::program::ProgramDid;
use sos_period::program::{program_begins, run_program_piece};
use sos_period::{Begins, End, Period};
use store::{Both, Kept};

pub use sos_period::program::{with_a_program, Call, ProgramEntry, ProgramPiece, Scoped};

/// How a program's step ends, in a run of its doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepEnds {
    /// It says it is done, by its one call, which came as `Call` says.
    Calls(Call),
    /// It never says it is done: it is ended at its slice's edge, and nothing is copied.
    Never,
}

/// One write a program's entry made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramWrite {
    /// Who wrote.
    pub by: Writer,
    /// The place written.
    pub name: Name,
    /// Its bytes before.
    pub before: Vec<u8>,
    /// Its bytes after.
    pub after: Vec<u8>,
}

/// Everything one run of one program's entry gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramOutcome {
    /// The entry run.
    pub entry: ProgramEntry,
    /// The limit of writes it was run with.
    pub limit: Limit,
    /// How it ended.
    pub ended: Ended,
    /// What each piece run did, in order.
    pub did: Vec<ProgramDid>,
    /// The user piece not entered, if one was not.
    pub not_entered: Option<ProgramPiece>,
    /// Every write it made, in order.
    pub writes: Vec<ProgramWrite>,
    /// What became of a hand asked for with it.
    pub hand: ProgramHanded,
    /// What became of a landing asked for with it.
    pub landed: ProgramHanded,
    /// How many times a piece of it asked the store for a write, a copy or the way in of
    /// the kernel's scope: each refused, and counted whether or not the piece went on.
    pub reached_out: usize,
}

impl ProgramOutcome {
    /// The outcome of an entry that began no piece, for `fault`.
    pub(crate) const fn refused(entry: ProgramEntry, fault: Fault) -> ProgramOutcome {
        ProgramOutcome {
            entry,
            limit: Limit::Whole,
            ended: Ended::Fault(fault),
            did: Vec::new(),
            not_entered: None,
            writes: Vec::new(),
            hand: ProgramHanded::NotAsked,
            landed: ProgramHanded::NotAsked,
            reached_out: 0,
        }
    }
}

/// What a clean period of both scopes gives back: each scope's outcomes, in the order they
/// ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scopes {
    /// The kernel's scope's entries, as built.
    pub kernel: Vec<Outcome>,
    /// The program's entries: none, for a system alone.
    pub program: Vec<ProgramOutcome>,
}

/// Runs `entry` of the program over `program`'s memory and the kernel's `kernel`, in period
/// `now`, as `how` says: its pieces one after another, each asked first how it is begun,
/// each over a store that lends the kernel's memory to be read alone. A landing that waits
/// on a piece lands between the comparison that lets the piece in and the piece, put by the
/// runner and not by any piece: in the program's memory, or, for an OS member's entry, in
/// the kernel's.
pub(crate) fn run(
    kernel: &mut Memory,
    program: &mut Program,
    now: Period,
    entry: ProgramEntry,
    how: ProgramHow,
) -> ProgramOutcome {
    let row = program.row();
    let ProgramHow {
        limit,
        hand,
        mut landing,
        told,
        ends,
    } = how;
    let mut kept = Kept::new(limit, hand, told, now.tick());
    let mut landed = ProgramHanded::asked(landing.is_some());
    let mut did = Vec::new();
    let mut not_entered = None;
    // A hand due before any write lands before the entry reads anything.
    let started = Both::new(kernel, program, &mut kept).start();
    let mut next = started.is_ok().then_some(entry.first_piece());
    let ended = loop {
        if let Err(stop) = started {
            break ended_at(stop);
        }
        let Some(piece) = next else {
            break Ended::Whole;
        };
        let begun = match program_begins(&Both::new(kernel, program, &mut kept), piece) {
            Err(stop) => break ended_at(stop),
            Ok(Begins::NotEntered) => {
                not_entered = Some(piece);
                break Ended::Whole;
            }
            Ok(begun) => begun,
        };
        if begun == Begins::Entered {
            if let Some(lands) = landing.take_if(|one| one.piece() == piece) {
                match land(kernel, program, lands.change()) {
                    Ok(handed) => landed = handed,
                    Err(fault) => break Ended::Fault(fault),
                }
            }
        }
        let ran = run_program_piece(&mut Both::new(kernel, program, &mut kept), now, row, piece);
        did.push(ran.did);
        next = match ran.end {
            End::GoesOn if piece == ProgramPiece::Step => match ends {
                StepEnds::Calls(call) => Some(ProgramPiece::Copy(call)),
                StepEnds::Never => None,
            },
            End::GoesOn => piece.next(),
            End::Ends => None,
            End::Stopped(stop) => break ended_at(stop),
        };
    };
    let (limit, writes, hand, reached_out) = kept.finish();
    ProgramOutcome {
        entry,
        limit,
        ended,
        did,
        not_entered,
        writes,
        hand,
        landed,
        reached_out,
    }
}

/// Lands `change` with no writer check, between the comparison that let its piece in and
/// the piece: in the program's memory, or in the kernel's for an OS member's entry.
fn land(
    kernel: &mut Memory,
    program: &mut Program,
    change: LandingChange,
) -> Result<ProgramHanded, Fault> {
    let (before, after) = match change {
        LandingChange::Program(byte) => {
            let after = byte.applied(program.read(byte.name())?);
            (program.put(byte.name(), &after)?, after)
        }
        LandingChange::Kernel(byte) => {
            let after = byte.applied(kernel.read(byte.name())?);
            (kernel.put(byte.name(), &after)?, after)
        }
    };
    Ok(ProgramHanded::Landed { before, after })
}

/// How an entry ended, from where it stopped.
const fn ended_at(stop: Stop) -> Ended {
    match stop {
        Stop::Limit => Ended::AtLimit,
        Stop::Fault(fault) => Ended::Fault(fault),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod how_tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod lower_tests;
