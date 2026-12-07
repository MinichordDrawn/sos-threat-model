//! Running a piece, and running a whole entry piece by piece. `spaces.md`, "A piece runs in
//! one domain, to its end, and nothing is kept"; `protocol.md`, "One period": an entry is
//! ended whole at its edge, and what it had written stays written.
//!
//! [`run_piece`] runs one piece and gives back, by value, what it did and how it ended: at
//! its end, saying whether its entry goes on, or stopped. Which piece comes next is no
//! piece's to say: it is [`Piece::next`], a fixed function of the piece. Nothing passes
//! from one piece to the next. [`run_step`] runs a doing's step, which takes no period: in
//! user mode a step may not read a clock.
//!
//! The piece a write is made as is the piece being run. [`Running`] names it, and only this
//! module makes one, here, for the piece it was asked to run; every write is made through
//! it.
//!
//! [`run_entry`] runs an entry's pieces one after another, following `Piece::next`, for a
//! caller with no user mode, asking `begins` just before each piece, as the kernel asks
//! before it enters one: a user piece whose owner's code or page table differs from two or
//! more of the references is not run, and its entry ends there. A kernel that leaves for
//! user mode must not call it: it would run every piece in the caller's own domain.

use crate::{
    begins, doing, drain, look, record, repair, send, vote, Begins, Did, Entry, ObserverPiece,
    Period, Piece, Sent, Store,
};
use sos_parts::tables::Doing;

/// How a piece ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum End<Stop> {
    /// It ran to its end, and its entry goes on to [`Piece::next`].
    GoesOn,
    /// It ran to its end, which may be a rule's no, and its entry ends with it.
    Ends,
    /// It was stopped, by the store or by a fault of `period`'s, and made no further write.
    Stopped(Stop),
}

/// What running one piece gives back: what it did and how it ended, by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct Ran<Stop> {
    /// What it did beyond its writes.
    pub did: Did,
    /// How it ended.
    pub end: End<Stop>,
}

/// The piece being run, which every write of the piece is made as. Only this module makes
/// one, for the piece it was asked to run, and hands it down; it is neither `Clone` nor
/// `Copy`, so no function below can name another piece to write as.
#[derive(Debug)]
pub(crate) struct Running {
    piece: Piece,
}

impl Running {
    /// The piece being run.
    pub(crate) const fn piece(&self) -> Piece {
        self.piece
    }
}

/// A `Running` for `piece`, for the crate's tests of the one write.
#[cfg(test)]
pub(crate) const fn running(piece: Piece) -> Running {
    Running { piece }
}

/// Runs `piece` over `store` in period `now`, from memory alone. A doing's step takes no
/// period, and is run as [`run_step`] runs it.
pub fn run_piece<S: Store>(store: &mut S, now: Period, piece: Piece) -> Ran<S::Stop> {
    let running = Running { piece };
    match piece {
        // An observer's pieces, by `run_observer`, which is what an observer's program runs.
        Piece::FirstLook(seat) => run_observer(store, now, ObserverPiece::FirstLook(seat)),
        Piece::SecondLook(seat) => run_observer(store, now, ObserverPiece::SecondLook(seat)),
        Piece::MemberRepair(me) => run_observer(store, now, ObserverPiece::MemberRepair(me)),
        Piece::Drain => {
            let mut drained = Default::default();
            let end = drain::drain(store, &running, now, &mut drained);
            ran(Did::Drain(drained), ends(end))
        }
        Piece::CheckAndFill(one) => {
            let mut filled = Default::default();
            let end = doing::check_and_fill(store, &running, now, one, &mut filled);
            ran(Did::CheckAndFill(filled), end)
        }
        Piece::Step(one) => run_step(store, one),
        Piece::Copy(one) => {
            let mut copied = Default::default();
            let end = doing::copy(store, &running, now, one, &mut copied);
            ran(Did::Copy(copied), ends(end))
        }
        Piece::Vote(hart) => {
            let mut voted = Default::default();
            let end = vote::vote(store, &running, now, hart, &mut voted);
            ran(Did::Vote(voted), ends(end))
        }
        Piece::Record(hart) => {
            let mut recorded = Default::default();
            let end = record::record(store, &running, now, hart, &mut recorded);
            ran(Did::Record(recorded), ends(end))
        }
        Piece::Repair(hart) => {
            let mut repaired = Default::default();
            let end = repair::kernel(store, &running, hart, &mut repaired);
            ran(Did::Repair(repaired), end)
        }
        // The send as the system alone runs it: what it gives to be sent is handed out by
        // whoever runs it by `run_send` or `program::run_send_with`, which give it back;
        // here only whether it read all it reads.
        Piece::Send => match run_send(store, now) {
            Ok(_) => ran(Did::Send(true), Ok(false)),
            Err(stop) => ran(Did::Send(false), Err(stop)),
        },
    }
}

/// Runs the observer's piece `piece` over `store` in period `now`, from memory alone, as
/// [`run_piece`] runs it: what an observer's program runs, and no other piece, so its image
/// holds no kernel's and no step's code.
pub fn run_observer<S: Store>(store: &mut S, now: Period, piece: ObserverPiece) -> Ran<S::Stop> {
    let running = Running {
        piece: piece.piece(),
    };
    match piece {
        ObserverPiece::FirstLook(seat) => {
            let mut looked = Default::default();
            let end = look::first(store, &running, now, seat, &mut looked);
            ran(Did::Look(looked), ends(end))
        }
        ObserverPiece::SecondLook(seat) => {
            let mut looked = Default::default();
            let end = look::second(store, &running, now, seat, &mut looked);
            ran(Did::Look(looked), ends(end))
        }
        ObserverPiece::MemberRepair(me) => {
            let end = repair::member(store, &running, me);
            ran(Did::MemberRepair, ends(end))
        }
    }
}

/// Runs H0's drain over `store` in period `now`, from memory alone: its one piece, which
/// reads the third copy, asks the store's way in once unless that copy is of this period,
/// and writes the three copies. Whoever runs it on the machine runs it with interrupts
/// closed, from the leave only the edge of the in slice makes, and not ended at its edge
/// (`edge.md`, "A period, with the edge"); what it did is dropped.
pub fn run_drain<S: Store>(store: &mut S, now: Period) -> End<S::Stop> {
    // The drain alone, as `run_piece` runs it, and not through `run_piece`: so a store that
    // reads a device, which the drain alone is run over, makes the code of no other piece
    // (`records/briefs/135`: the unoptimised kernel's instructions then fit their pages).
    let running = Running {
        piece: Piece::Drain,
    };
    let mut drained = Default::default();
    let end = drain::drain(store, &running, now, &mut drained);
    ran(Did::Drain(drained), ends(end)).end
}

/// Runs H0's send over `store` in period `now`, from memory alone, in the system with no
/// program, and gives back what it gives to be sent. It writes nothing, so it needs no
/// `Running`; whoever runs it hands what it gives back to its way out by [`Sent::send`], the
/// simulator to its keeping. The kernel, whose system has a program, runs
/// `program::run_send_with` instead (`records/briefs/141`).
pub fn run_send<S: Store>(store: &S, now: Period) -> Result<Sent, S::Stop> {
    send::send(store, now, &send::Alone)
}

/// Runs the step of `doing` over `store`, from memory alone, with no period.
pub fn run_step<S: Store>(store: &mut S, doing: Doing) -> Ran<S::Stop> {
    let running = Running {
        piece: Piece::Step(doing),
    };
    let mut stepped = Default::default();
    let end = doing::step(store, &running, doing, &mut stepped);
    ran(Did::Step(stepped), end)
}

/// A piece's end from what its function gave back: whether its entry goes on, or what
/// stopped it.
fn ran<Stop>(did: Did, end: Result<bool, Stop>) -> Ran<Stop> {
    let end = match end {
        Ok(true) => End::GoesOn,
        Ok(false) => End::Ends,
        Err(stop) => End::Stopped(stop),
    };
    Ran { did, end }
}

/// The end of a piece after which its entry never goes on.
fn ends<Stop>(end: Result<(), Stop>) -> Result<bool, Stop> {
    end.map(|()| false)
}

/// Runs `entry` over `store` in period `now`, its pieces one after another from its first,
/// each the [`Piece::next`] of the one before while that one says its entry goes on, and
/// gives back only whether it ran to its end or what stopped it. Just before each piece it
/// asks [`begins`] how the piece is begun, anew, as the kernel asks before it enters a user
/// piece: a user piece not entered is not run, and the entry ends there, as on the
/// machine, with the kernel's pieces before it run and nothing after. A stopped piece runs
/// no later piece. What each piece did is dropped.
///
/// For a caller with no user mode only. A kernel that leaves for user mode must not call
/// it: it runs every piece in the caller's own domain, a step and an observer's looks
/// among them.
pub fn run_entry<S: Store>(store: &mut S, now: Period, entry: Entry) -> Result<(), S::Stop> {
    let mut next = Some(entry.first_piece());
    while let Some(piece) = next {
        if begins(store, piece)? == Begins::NotEntered {
            return Ok(());
        }
        next = match run_piece(store, now, piece).end {
            End::GoesOn => piece.next(),
            End::Ends => None,
            End::Stopped(stop) => return Err(stop),
        };
    }
    Ok(())
}
