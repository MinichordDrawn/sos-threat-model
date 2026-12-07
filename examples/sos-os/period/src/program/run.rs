//! Running a program's piece, and how it is begun. `spaces.md`, "A piece runs in one
//! domain, to its end, and nothing is kept"; `programs.md`, "The bare ring": each hart's
//! kernel compares a piece with the references before it enters it.
//!
//! [`run_program_piece`] runs one piece over a store, in a period, for the program of a
//! row, and gives back what it did and how it ended. Which piece comes next is the piece's
//! own fixed `next`; the copy follows the step on the step's call, which the runner takes.
//! [`run_program_kernel`] runs a piece a hart's kernel runs, [`ProgramKernelPiece`], and
//! [`run_program_observer`] one an observer's program runs, [`ProgramObserverPiece`], each
//! and no other, so an image that runs the one holds none of the other's code; the first
//! runs every piece through the two, or as the step (`records/briefs/135`).
//! [`program_begins`] says how a piece is begun, asked just before it: a kernel's piece is
//! run; the OS member's entry for the program and its references are entered by the
//! kernel's rule for the member's own code; and a piece of the program's, an observer of
//! its ring or its step, by the same rule for the program's piece, against the OS members'
//! references of it.

use super::did::{Filled, ProgramDid, Repaired};
use super::entry::{Call, ProgramPiece};
use super::store::{ProgramStore, Running};
use super::{doing, look, repair, vote};
use crate::{Begins, End, MayEnter, Period};
use sos_parts::fixed::Owner;
use sos_parts::program::{Piece, ProgramRow};
use sos_types::{Hart, Seat, Shape, Third};

/// What running one piece of a program gives back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct ProgramRan<Stop> {
    /// What it did beyond its writes.
    pub did: ProgramDid,
    /// How it ended.
    pub end: End<Stop>,
}

/// A piece of the program's that a user program runs in an observer's domain: an OS
/// member's entry for the program or its references, in that member's own domain, or a
/// look of an observer of the program's ring, in its domain. A type with no value for a
/// kernel's piece or the step, so the image of a program that runs one holds none of their
/// code, as `period::run_observer` does for the kernel's scope (`records/briefs/135`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramObserverPiece {
    /// The OS member's entry for the program.
    About(Third),
    /// The first look of the observer of the program's ring in this seat.
    FirstLook(Seat),
    /// The second look of the observer of the program's ring in this seat.
    SecondLook(Seat),
    /// The OS member's references of the program's things, in repair.
    References(Third),
}

impl ProgramObserverPiece {
    /// `piece` as a piece an observer's program runs, or `None` for a kernel's piece or the
    /// step.
    pub const fn of(piece: ProgramPiece) -> Option<ProgramObserverPiece> {
        match piece.runs() {
            ProgramRuns::Observer(piece) => Some(piece),
            ProgramRuns::Kernel(_) | ProgramRuns::Step => None,
        }
    }

    /// The piece it is.
    pub const fn piece(self) -> ProgramPiece {
        match self {
            ProgramObserverPiece::About(me) => ProgramPiece::About(me),
            ProgramObserverPiece::FirstLook(seat) => ProgramPiece::FirstLook(seat),
            ProgramObserverPiece::SecondLook(seat) => ProgramPiece::SecondLook(seat),
            ProgramObserverPiece::References(me) => ProgramPiece::References(me),
        }
    }
}

/// Runs `piece`, a piece an observer's program runs, of a program of ring shape `shape`,
/// over `store` in period `now`, from memory alone, as [`run_program_piece`] runs it: what
/// an OS member's program and an observer of the program's ring's program run, and no other
/// piece, so their images hold no kernel's and no step's code of the program's.
pub fn run_program_observer<S: ProgramStore>(
    store: &mut S,
    now: Period,
    shape: Shape,
    piece: ProgramObserverPiece,
) -> ProgramRan<S::Stop> {
    let running = Running::of(piece.piece());
    match piece {
        ProgramObserverPiece::About(me) => {
            let given = look::about(store, &running, now, me);
            ran(given.map(ProgramDid::Look), Ok(false))
        }
        ProgramObserverPiece::FirstLook(seat) => {
            let given = look::first(store, &running, now, shape, seat);
            ran(given.map(ProgramDid::Look), Ok(false))
        }
        ProgramObserverPiece::SecondLook(seat) => {
            let given = look::second(store, &running, now, shape, seat);
            ran(given.map(ProgramDid::Look), Ok(false))
        }
        ProgramObserverPiece::References(me) => {
            let done = repair::references(store, &running, me);
            ran(done.map(|_| ProgramDid::Nothing), Ok(true))
        }
    }
}

/// A piece of the program's that a hart's kernel runs in its own mode: its doing's check
/// and fill and its copy, and a hart's vote, record and repair for it. A type with no value
/// for a piece entered in user mode, so a kernel's image holds none of their code
/// (`records/briefs/135`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramKernelPiece {
    /// The doing's check and fill.
    CheckAndFill,
    /// The doing's copy, on the step's call as it came.
    Copy(Call),
    /// A hart's vote for the program.
    Vote(Hart),
    /// A hart's record for the program.
    Record(Hart),
    /// A hart's kernel's repair for the program.
    Repair(Hart),
}

impl ProgramKernelPiece {
    /// `piece` as a piece a hart's kernel runs, or `None` for a piece entered in user mode.
    pub const fn of(piece: ProgramPiece) -> Option<ProgramKernelPiece> {
        match piece.runs() {
            ProgramRuns::Kernel(piece) => Some(piece),
            ProgramRuns::Observer(_) | ProgramRuns::Step => None,
        }
    }

    /// The piece it is.
    pub const fn piece(self) -> ProgramPiece {
        match self {
            ProgramKernelPiece::CheckAndFill => ProgramPiece::CheckAndFill,
            ProgramKernelPiece::Copy(call) => ProgramPiece::Copy(call),
            ProgramKernelPiece::Vote(hart) => ProgramPiece::Vote(hart),
            ProgramKernelPiece::Record(hart) => ProgramPiece::Record(hart),
            ProgramKernelPiece::Repair(hart) => ProgramPiece::Repair(hart),
        }
    }
}

/// Runs `piece`, a piece a hart's kernel runs, of the program over `store` in period `now`,
/// from memory alone, as [`run_program_piece`] runs it: what a hart's kernel runs of the
/// program's, and no other piece. None of them reads the program's row: what is shown is
/// read from the kernel's value.
pub fn run_program_kernel<S: ProgramStore>(
    store: &mut S,
    now: Period,
    piece: ProgramKernelPiece,
) -> ProgramRan<S::Stop> {
    let running = Running::of(piece.piece());
    match piece {
        ProgramKernelPiece::CheckAndFill => {
            let mut filled = Filled::default();
            let goes_on = doing::check_and_fill(store, &running, now, &mut filled);
            ran(Ok(ProgramDid::Filled(filled)), goes_on)
        }
        ProgramKernelPiece::Copy(call) => {
            let copied = doing::copy(store, &running, now, call);
            ran(copied.map(ProgramDid::Copied), Ok(false))
        }
        ProgramKernelPiece::Vote(hart) => {
            let said = vote::vote(store, &running, now, hart);
            ran(said.map(ProgramDid::Voted), Ok(false))
        }
        ProgramKernelPiece::Record(hart) => {
            let set = vote::record(store, &running, now, hart);
            ran(set.map(ProgramDid::Recorded), Ok(false))
        }
        ProgramKernelPiece::Repair(hart) => {
            let mut repaired = Repaired::default();
            let done = repair::kernel(store, &running, hart, &mut repaired);
            ran(done.map(|()| ProgramDid::Repaired(repaired)), Ok(false))
        }
    }
}

/// What runs a piece of the program's: a hart's kernel, an observer's program, or the step's
/// own program. Every piece is one of the three, by [`ProgramPiece::runs`], a total
/// function, so whoever runs pieces sorts them once and has no case left over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramRuns {
    /// A piece a hart's kernel runs.
    Kernel(ProgramKernelPiece),
    /// A piece an observer's program runs.
    Observer(ProgramObserverPiece),
    /// The step, which its own program runs.
    Step,
}

impl ProgramPiece {
    /// What runs this piece.
    pub const fn runs(self) -> ProgramRuns {
        match self {
            ProgramPiece::CheckAndFill => ProgramRuns::Kernel(ProgramKernelPiece::CheckAndFill),
            ProgramPiece::Copy(call) => ProgramRuns::Kernel(ProgramKernelPiece::Copy(call)),
            ProgramPiece::Vote(hart) => ProgramRuns::Kernel(ProgramKernelPiece::Vote(hart)),
            ProgramPiece::Record(hart) => ProgramRuns::Kernel(ProgramKernelPiece::Record(hart)),
            ProgramPiece::Repair(hart) => ProgramRuns::Kernel(ProgramKernelPiece::Repair(hart)),
            ProgramPiece::About(me) => ProgramRuns::Observer(ProgramObserverPiece::About(me)),
            ProgramPiece::FirstLook(seat) => {
                ProgramRuns::Observer(ProgramObserverPiece::FirstLook(seat))
            }
            ProgramPiece::SecondLook(seat) => {
                ProgramRuns::Observer(ProgramObserverPiece::SecondLook(seat))
            }
            ProgramPiece::References(me) => {
                ProgramRuns::Observer(ProgramObserverPiece::References(me))
            }
            ProgramPiece::Step => ProgramRuns::Step,
        }
    }
}

/// Runs `piece` of `row`'s program over `store` in period `now`, from memory alone: a
/// kernel's piece by [`run_program_kernel`], a piece an observer's program runs by
/// [`run_program_observer`], and the step as its own program runs it, so each piece is run
/// by one function, said once.
pub fn run_program_piece<S: ProgramStore>(
    store: &mut S,
    now: Period,
    row: &ProgramRow,
    piece: ProgramPiece,
) -> ProgramRan<S::Stop> {
    match piece.runs() {
        ProgramRuns::Kernel(kernel) => run_program_kernel(store, now, kernel),
        ProgramRuns::Observer(observer) => run_program_observer(store, now, row.shape, observer),
        ProgramRuns::Step => {
            let running = Running::of(piece);
            match doing::step(store, &running, row) {
                Ok((labelled, wrote)) => ProgramRan {
                    did: ProgramDid::Stepped { labelled, wrote },
                    end: End::GoesOn,
                },
                Err(stop) => ProgramRan {
                    did: ProgramDid::Nothing,
                    end: End::Stopped(stop),
                },
            }
        }
    }
}

/// What a piece gave back, with whether its entry goes on.
fn ran<Stop>(did: Result<ProgramDid, Stop>, goes_on: Result<bool, Stop>) -> ProgramRan<Stop> {
    match (did, goes_on) {
        (Ok(did), Ok(true)) => ProgramRan {
            did,
            end: End::GoesOn,
        },
        (Ok(did), Ok(false)) => ProgramRan {
            did,
            end: End::Ends,
        },
        (Err(stop), _) | (Ok(_), Err(stop)) => ProgramRan {
            did: ProgramDid::Nothing,
            end: End::Stopped(stop),
        },
    }
}

/// Whether the program's piece `piece` may be entered now, over `store`: its code and its
/// page table each equal two or more of the OS members' references of them, by the kernel's
/// rule of entering. The one check [`program_begins`] asks of an observer of the program's
/// ring and of its step, and that a hart's kernel asks before it enters either
/// (`records/briefs/135`, decided 4).
pub fn may_enter<S: ProgramStore>(store: &S, piece: Piece) -> Result<MayEnter, S::Stop> {
    Ok(if look::may_enter(store, piece)? {
        MayEnter::Yes
    } else {
        MayEnter::No
    })
}

/// How `piece` is begun now, over `store`, asked just before it and of memory as it is:
/// run, if a kernel's piece; entered or not, if a user piece, by the kernel's rule of
/// entering asked of its owner's code and page table.
pub fn program_begins<S: ProgramStore>(store: &S, piece: ProgramPiece) -> Result<Begins, S::Stop> {
    let entered = match piece {
        ProgramPiece::About(me) | ProgramPiece::References(me) => {
            crate::may_enter(store, Owner::Observer(Seat::Member(me)))? == MayEnter::Yes
        }
        ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
            may_enter(store, Piece::Observer(seat))? == MayEnter::Yes
        }
        ProgramPiece::Step => may_enter(store, Piece::Step)? == MayEnter::Yes,
        ProgramPiece::CheckAndFill
        | ProgramPiece::Copy(_)
        | ProgramPiece::Vote(_)
        | ProgramPiece::Record(_)
        | ProgramPiece::Repair(_) => return Ok(Begins::Runs),
    };
    Ok(if entered {
        Begins::Entered
    } else {
        Begins::NotEntered
    })
}

/// Runs H0's send over `store` in period `now`, from memory alone, in a system with the
/// program of `row`: as [`crate::run_send`] runs it in the system alone, and reading the
/// program shown for the lower screen (`records/briefs/141`, decided 5). It writes
/// nothing; whoever runs it hands what it gives back to its way out by `Sent::send`.
pub fn run_send_with<S: ProgramStore>(
    store: &S,
    now: Period,
    row: &'static ProgramRow,
) -> Result<crate::Sent, S::Stop> {
    crate::send::send(store, now, &crate::send::With(row))
}
