//! The send: H0's entry in the out slice, which reads what its gate read and gives back the
//! rows to send, and the one order in which any way out is handed them. `edge.md`, "The
//! send" and "A period, with the edge"; `records/briefs/94`.
//!
//! The piece reads first and sends after, in the page's order: H0's own copies of the four
//! votes and the four second answers, which at out are still those of the period before;
//! then its gate's permit, its round number and its own copies of the four first answers,
//! by the one function that gives the permit or the reason, a permit it spends as every
//! taker of one does, and only a permit spent makes a status with a permit (`rules`'
//! `gate::Spent`, `records/briefs/107`); then, with a permit for `r`,
//! side A's slot for `r` and side B's, every part, label and bytes, each copied out twice.
//! That last reading is `spent`'s, a module of its own, handed the permit spent: it reads
//! by the round the spent permit gives, the gate works the sides out of it, and it alone
//! makes the value's copyings-out, so neither comes of a permit unspent or of any other
//! reading (`records/briefs/120`, item 2).
//! Then, with a permit and the two sides agreeing, what the lower screen shows, by the
//! kernel's value (`records/briefs/141`, decided 5): the menu, whose rows are worked out at
//! hand-out, or a program, which `lower`'s `Program` reads, and for the machine's program
//! H0's own permit for it, by the program's gate, and the slot for that round, its label,
//! its rows that changed and its bytes.
//! It writes nothing stored. What it gives back is a [`Sent`]: nothing, where any first
//! answer it read names H0's own kernel's code or page table, whether or not that is the
//! reason, since what it would send goes through the thing found; otherwise the status,
//! made by `rules` from what was read, which says who has the lower screen, and with a
//! permit and the two sides agreeing, each side's own copying-out of its slot for the round
//! and what the lower screen sends.
//!
//! [`Sent::send`] hands the rows to a [`WayOut`] in order, and is the one place that
//! order is written, for the simulator and the kernel both: the status's rows, each a row
//! of the screen at its place, made from the status there; then the value's rows that
//! `parts`' scan gives for the send's period, in the scan's order, each worked out there
//! once from each side's bytes, the two compared as the last act before it is handed out;
//! a row whose two differ is not handed out, nor any after it in that send
//! (`records/briefs/121`, decided 2 and 3); then the lower rows, below the kernel's: with the
//! menu shown, the menu's rows and then the scan's group, each side's drawn apart from its
//! own value and compared as the value's rows are; with a program shown, its rows that
//! changed, four at most and the lowest first, and then the scan's group, a row of both once,
//! as its slot held them. A row is a value, its place and its cells: the
//! way out is handed the row, and makes its bytes by the row's one function
//! (`records/briefs/100`, decided 4).
//!
//! Handing out the rows gives back a [`TheEnd`]: whether the end of the run is asked
//! (`edge.md`, "The end"; `records/briefs/114`, decided 1). It is asked only after every
//! value's row the scan gave was handed out, so only with a permit and the two sides
//! agreeing, and only where each side's bytes, decoded apart, have the end set
//! (`records/briefs/121`, decided 4): the rows agreeing are cells, so each side is read for
//! the end again. Only the send makes one; it is used once, neither `Copy` nor `Clone`; and
//! it must be used, so a caller that leaves it as a statement does not build, though one
//! that binds it to `_` does (`records/briefs/122`, items 2 and 3).
//!
//! A send that asks the end hands out one thing more, after its rows and last: the
//! [`Leaving`], `parts`' fixed run of bytes that leaves the terminal below the screen
//! (`records/briefs/115`, decided 3). It is the one thing sent that is no row. Only the send
//! makes one, so no way out is handed it by any other code.

mod lower;
mod spent;

use crate::{read, there, Period, Store};
use lower::Lower;
use sos_parts::fixed::{Fixed, Owner};
use sos_parts::menu::{drawn, Shown};
use sos_parts::program::PROGRAMS;
use sos_parts::screen::lower::LowerSend;
use sos_parts::screen::row::Row;
use sos_parts::screen::{shown, LEAVING, LEAVING_LEN};
use sos_rules::gate;
use sos_rules::status::{self, Gate, Lower as Says, Sides, Status};
use sos_types::{Finding, First, Hart, Verdict, ANSWER_LEN, OBSERVERS};

pub use lower::ProgramRows;
pub(crate) use lower::{Alone, Program, With};
pub use spent::Twice;

/// The hart whose kernel sends: the device's hart, `parts`' `input::DEVICE`, said there
/// once. On every other hart the out slice is a wait.
pub const OUT: Hart = sos_parts::input::DEVICE;

/// What the send gives back to be sent, in order: nothing at all, where a first answer H0
/// read names its own kernel's code or page table; or the status's rows, and where there was
/// a permit and the two sides agreed, the value's rows, each to be worked out twice, and the
/// lower screen's. A struct over an option, and not an enum of the two, because the rows are
/// many times larger than nothing, which an enum of them may not be.
///
/// It is `Copy`, so one `Sent` can be handed out more than once, each time with its own
/// leaving where it asks the end. Since a program's rows are among it
/// (`records/briefs/141`), it no longer rides in `Did::Send`, which says only whether the
/// send read all it reads: whoever runs the send has its `Sent` from [`crate::run_send`]
/// or `program::run_send_with`. The kernel hands its one `Sent` out once, in
/// `send::send_asking`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sent {
    rows: Option<Rows>,
}

impl Sent {
    /// Nothing at all.
    pub const NOTHING: Sent = Sent { rows: None };

    /// These rows.
    pub const fn rows_of(rows: Rows) -> Sent {
        Sent { rows: Some(rows) }
    }

    /// Its rows, or `None` where it sends nothing at all.
    pub const fn rows(&self) -> Option<&Rows> {
        self.rows.as_ref()
    }
}

/// What the send's rows are made of: the status as a value, and with a permit and the two
/// sides agreeing, each side's own copying-out of its slot for the round. Made only by the
/// send; each row is worked out from it by [`Sent::send`], as the last acts before the
/// rows are handed out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    status: Status,
    value: Option<Twice>,
    lower: Lower,
}

impl Rows {
    /// The status, as a value.
    pub const fn status(&self) -> Status {
        self.status
    }

    /// The two sides' copyings-out of their slots for the round, where there are any.
    pub const fn value(&self) -> Option<Twice> {
        self.value
    }

    /// A program's rows the send read to send, where a program shown has any.
    pub const fn program_rows(&self) -> Option<&ProgramRows> {
        self.lower.program_rows()
    }
}

/// Whether the send asks the end of the run, as [`Sent::send`] gives it back once it has
/// handed out its rows (`edge.md`, "The end"; `records/briefs/114`, decided 1). It is asked
/// only where the send had a permit, the two sides agreed, every value's row the scan gave
/// was handed out, and each side's bytes, decoded apart, have the end set.
///
/// The end is asked by the send and by nothing else: its field is private and only
/// [`Sent::send`] makes one, so no other code can write an end asked:
///
/// ```compile_fail,E0451
/// let asked = sos_period::TheEnd { asked: true };
/// ```
///
/// One end is handed on once: it is neither `Copy` nor `Clone`, so whoever holds one cannot
/// hand it to the order's acting on it, `order::after_send` in `kernel`, twice, nor keep a
/// copy to hand on later (`records/briefs/122`, item 3).
///
/// ```compile_fail,E0382
/// fn twice(end: sos_period::TheEnd) -> [sos_period::TheEnd; 2] {
///     [end, end]
/// }
/// ```
///
/// ```compile_fail,E0599
/// fn kept(end: &sos_period::TheEnd) -> sos_period::TheEnd {
///     end.clone()
/// }
/// ```
///
/// It must be used: a caller that leaves it as a statement does not build.
///
/// ```compile_fail
/// #![deny(unused_must_use)]
/// fn lose(sent: &sos_period::Sent, out: &mut impl sos_period::WayOut) -> Option<()> {
///     sent.send(out).ok()?;
///     Some(())
/// }
/// ```
///
/// Its twin, which holds it, builds:
///
/// ```
/// #![deny(unused_must_use)]
/// fn hold(sent: &sos_period::Sent, out: &mut impl sos_period::WayOut) -> Option<bool> {
///     let end = sent.send(out).ok()?;
///     Some(end.asked())
/// }
/// ```
///
/// What `must_use` does not hold: a caller that binds it to `_`, or to a name it never
/// reads, drops it, and builds. No lint of the workspace refuses those
/// (`records/briefs/122`, item 2), so the kernel's one caller, the order's edge, which
/// hands it to `order::after_send`, is held by that module's tests.
///
/// ```
/// #![deny(unused_must_use)]
/// fn dropped(sent: &sos_period::Sent, out: &mut impl sos_period::WayOut) -> Option<()> {
///     let _ = sent.send(out).ok()?;
///     Some(())
/// }
/// ```
#[must_use = "the end, asked or not, is for the send's caller to act on"]
#[derive(Debug, PartialEq, Eq)]
pub struct TheEnd {
    asked: bool,
}

impl TheEnd {
    /// The end not asked: what every send but one that asks it gives back.
    const NOT_ASKED: TheEnd = TheEnd { asked: false };

    /// Whether the end of the run is asked.
    pub const fn asked(&self) -> bool {
        self.asked
    }
}

/// The leaving, as the send hands it out: `parts`' fixed run of bytes, said once beside the
/// screen, that leaves the terminal at the start of the line below the screen
/// (`records/briefs/115`, decided 3). Only a send that asks the end hands one out, once,
/// after its rows and last, and only [`Sent::send`] makes one, so no other code can hand a
/// way out the leaving:
///
/// ```compile_fail,E0423
/// let leaving = sos_period::Leaving(());
/// ```
///
/// Neither `Copy` nor `Clone`: one leaving is handed out once.
#[derive(Debug, PartialEq, Eq)]
pub struct Leaving(());

impl Leaving {
    /// Its bytes, by value, for the way out to hand on where it hands a row's: `parts`'
    /// leaving.
    pub const fn bytes(&self) -> [u8; LEAVING_LEN] {
        LEAVING
    }
}

/// A way out for the send's rows: the simulator's keeping of what was sent, or the
/// console on the machine.
pub trait WayOut {
    /// Why a row, or the leaving, was not handed out whole.
    type Refused;

    /// Hands out one row, whole, at its place: on the machine its bytes, in one call.
    fn row(&mut self, row: &Row) -> Result<(), Self::Refused>;

    /// Hands out the leaving, whole: on the machine its bytes, in one call, as a row's are.
    /// The send hands it out only where it asks the end, once, after its rows.
    fn leave(&mut self, leaving: Leaving) -> Result<(), Self::Refused>;
}

impl Sent {
    /// Hands the rows to `out` in order: the status's rows, from the first, each made from
    /// the status at its place; then, where there is a value, the rows of it that `parts`'
    /// scan gives for the status's period, in the scan's order, each worked out once from
    /// each side's bytes, the two compared as the last act before it is handed out: a row
    /// whose two differ, or a value either side's bytes are not, ends the sending there and
    /// asks no end (`records/briefs/121`, decided 3); then the lower rows, below the kernel's
    /// (`records/briefs/141`, decided 5): with the menu shown, the menu's rows and then the
    /// scan's group, each drawn apart from each side's own value and compared as the last act
    /// before it is handed out, a row whose two differ, or a side whose own value does not
    /// show the menu, ending the sending there and asking no end; with a program shown, every row the send read of it,
    /// in the order read, the rows that changed and then the scan's group; then, where the
    /// end is asked, the [`Leaving`], last (`records/briefs/115`, decided 3). The first thing
    /// refused ends the sending, and asks no end. Gives back whether the end is asked,
    /// [`TheEnd`].
    pub fn send<O: WayOut>(&self, out: &mut O) -> Result<TheEnd, O::Refused> {
        let Some(rows) = &self.rows else {
            return Ok(TheEnd::NOT_ASKED);
        };
        for row in &shown::status(&rows.status) {
            out.row(row)?;
        }
        let Some(twice) = rows.value else {
            return Ok(TheEnd::NOT_ASKED);
        };
        let (Some(a), Some(b)) = (twice.rows_of_a(), twice.rows_of_b()) else {
            return Ok(TheEnd::NOT_ASKED);
        };
        for which in shown::scan(rows.status.period()) {
            let (Some(a), Some(b)) = (a.get(which), b.get(which)) else {
                return Ok(TheEnd::NOT_ASKED);
            };
            if a != b {
                return Ok(TheEnd::NOT_ASKED);
            }
            out.row(a)?;
        }
        if let Some(names) = rows.lower.names() {
            // Each side's menu drawn apart, from its own value, and each row compared as the
            // last act before it is handed out, as the value's rows are.
            let (Some(a), Some(b)) = twice.menus() else {
                return Ok(TheEnd::NOT_ASKED);
            };
            let (a, b) = (drawn::cells(a, names), drawn::cells(b, names));
            let send = LowerSend::of(drawn::rows::<PROGRAMS>(), rows.status.period());
            for which in send.rows() {
                let (Some(a), Some(b)) = (a.get(which.index()), b.get(which.index())) else {
                    return Ok(TheEnd::NOT_ASKED);
                };
                if a != b {
                    return Ok(TheEnd::NOT_ASKED);
                }
                out.row(&Row::of_cells(which.place(), *a))?;
            }
        }
        if let Some(program) = rows.lower.program_rows() {
            for row in program.rows() {
                out.row(row)?;
            }
        }
        let end = twice.end();
        if end.asked() {
            out.leave(Leaving(()))?;
        }
        Ok(end)
    }
}

/// The send in period `now`, read from `store` in the page's order, in a system whose
/// program `program` says: what it gives back to be sent. It writes nothing.
pub(crate) fn send<S: Store, P: Program<S>>(
    store: &S,
    now: Period,
    program: &P,
) -> Result<Sent, S::Stop> {
    let votes = read::votes(store, OUT)?.map(there::vote);
    let seconds = read::seconds(store, OUT)?.map(there::answer);
    let held = read::round(store, OUT)?;
    let first = read::firsts(store, OUT)?.map(there::answer);
    let now = now.tick();
    let (gate, value) = match gate::permit_or_reason(now, OUT, held, &first) {
        // The send is a taker of a permit, its third, and spends it against the period, the
        // hart and the round it is entered with, as `gate` asks of every taker. A permit
        // that does not spend is no leave to send: nothing is sent. Made by the one function
        // from those three, it always spends.
        // The sides are read, the gate's sides worked out and the value's copyings-out made
        // by `spent::read` alone, which is handed the permit spent: so all three are of the
        // round it gives, and none is made before it is spent.
        Ok(permit) => {
            let Some(spent) = permit.spend(now, OUT, held) else {
                return Ok(Sent::NOTHING);
            };
            spent::read(store, spent)?
        }
        Err(reason) => (Gate::refused(reason), None),
    };
    // What is shown, by the kernel's value as the two sides agree on it; nothing of the
    // lower screen where they do not, or where their bytes are no value.
    let agree = matches!(gate, Gate::Permit(permitted) if permitted.sides() == Sides::Agree);
    let shown = value.and_then(|twice| twice.shown()).filter(|_| agree);
    let (gate, lower) = match shown {
        None => (gate, Lower::NOTHING),
        Some(Shown::Menu(_)) => (gate.with_lower(Says::Menu), Lower::menu(program.names())),
        Some(Shown::Program(at)) => {
            let (says, rows) = program.read(store, at, now, held, &first)?;
            let lower = rows.map_or(Lower::NOTHING, Lower::program);
            (gate.with_lower(says), lower)
        }
    };
    if names_own_kernel(&first) {
        return Ok(Sent::NOTHING);
    }
    Ok(Sent::rows_of(Rows {
        status: status::status(now, gate, &votes, &seconds),
        value,
        lower,
    }))
}

/// Whether any of the four first answers H0 read, of whatever period, is a finding that
/// H0's own kernel's code or page table differs.
fn names_own_kernel(first: &[[u8; ANSWER_LEN]; OBSERVERS]) -> bool {
    first.iter().any(|bytes| {
        First::decode(bytes).is_some_and(|answer| match answer.verdict() {
            Verdict::Found(Finding::FixedDiffers(id)) => {
                Fixed::from_id(id).is_some_and(|fixed| fixed.owner() == Owner::Kernel(OUT))
            }
            Verdict::Found(_) | Verdict::Clear { .. } => false,
        })
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
