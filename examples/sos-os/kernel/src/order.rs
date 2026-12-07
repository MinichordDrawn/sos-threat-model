//! The order of a hart's kernel's acts: once its routine has ended, at a trap, at the edge,
//! for a piece, and where the routine between two pieces enters Rust. `harts.md`, "One
//! period, on four harts": every hart's kernel runs the period by this one order, for its
//! own hart's entries alone, the harts of a phase at once, and a slice in which its hart
//! runs nothing is a wait; "How a hart
//! begins", act 9: a begun kernel looks at its programs, sets its timer to the start of the
//! next whole period and waits, a first wait that takes what the look gave; it prints no
//! line (`edge.md`, "The device, and its hart"). `spaces.md`, "At a trap": from user mode
//! the kernel reads the counter, and then whether the timer has fired, and each kind of
//! trap leads to its own act; at the edge it reads the counter, sets the timer to the end
//! of the slice that reading names, and begins that slice's first piece; a kernel piece
//! opens the timer's interrupt as its first act, before it reads memory or the clock;
//! "Entering user mode", and `harts.md`, "Before any user piece is entered": before every
//! entry of every user piece the domain's code and whole page table are compared with their
//! references, and then, last, its first table, every entry, and if either is refused the
//! piece is not entered; and "How a piece ends": every try that ends with no next piece
//! ends in the wait for the edge.
//!
//! Each is a plain function over [`Acts`], what it needs of the machine, as a kernel's stop
//! is over `stop::Stops`. It makes the acts that come back, in their order, and gives back
//! the one that never does, a [`Last`], for the machine to make. So the order is held on
//! the host by a test double that records it, and the machine's files only read its
//! registers, call one of these, and make the act it gives back.
//!
//! **No call names a hart** (`records/briefs/65`, decided 1). The machine says which hart it
//! is, by [`Whose`], with that hart's numbers, where its own middle table lies among them,
//! made in one place from the one constant its kernel is built with. So a kernel cannot ask
//! as another hart by changing a call.
//!
//! **The counter is read as a reading** (`records/briefs/71`, decided 3):
//! [`Acts::read_counter`] gives the clock's `Reading`, and every reckoning here is of one,
//! so no edge is reckoned from a number. The timer is set only to the clock's `EdgeAt`, and a kernel's routine
//! that sets it is held to [`Timer`].
//!
//! **Interrupts open and closed are values** (decided 4 of brief 65, and 1 of brief 71).
//! Every function here is handed the machine's [`Acts::Closed`], which the machine makes
//! one at a time, of what its entry handed it or of an open one, as the entry that came here
//! closed them. A piece's first act opens the timer, which takes it and gives an
//! [`Acts::Open`]; a piece of the kernel's own, and the two comparisons before an owner's,
//! are made with that, and what must be made with interrupts closed takes the closed one,
//! given back by the machine's closing: the drain, the send, the timer, the wait, the way
//! into user mode and every stop. So nothing that must be made closed can be made after the opening
//! and before a closing, and a wait is made only of [`Waiting`], which only this order
//! makes: a stop cannot be made a wait.
//!
//! A piece is begun by `mode::way`, from the piece alone: a piece of the kernel's own, of
//! either scope, is run here, and every owner's is entered in user mode. What follows a
//! piece of the kernel's own is read from how `period` says it ended, its `End`: its entry
//! goes on, and the clock says whether the next piece is begun, the next of its entry or
//! the first of the hart's entry after it in the slice; its entry ends with it, and the
//! clock says whether the hart's entry after it in the slice is begun, the program's after
//! the kernel's scope's in the vote, the record and a repair (`records/briefs/135`,
//! decided 3), or the hart waits for the edge; or the store stopped it. A user piece the
//! comparisons refuse ends its entry the same way. A store's stop is never about what is
//! stored: it is the kernel's own map, table or writer found wrong, so it is held to the
//! rule for a fault of the machine in the kernel's own domain, and the hart stops alone,
//! with a line that gives the reason. So is a store's stop in the comparison with the
//! references before a user piece.

use crate::agreed::Agreement;
use crate::begin::{self, Afresh, Begin, Edge, In, Out, Words};
use crate::first_table::{Admitted, Compared, Enters, Expected};
use crate::loaded::Entered;
use crate::mode::{self, User, Way};
use crate::routine::Whose;
use crate::run::Run;
use crate::stop::Why;
use crate::trapped::{self, Fired, Mode, Origin, Taken, Trap};
use sos_clock::{EdgeAt, Reading};
use sos_pages::store::Stop;
use sos_period::{End, Period, TheEnd};

/// The firmware refused to set the timer.
pub struct TimerRefused;

/// The routine of a hart's kernel's first code page that sets the timer, as the kernel has
/// it: handed the edge in `a0`, the first register of the C convention, and giving back the
/// firmware's answer, the machine's own type, `Answer`. Each kernel's routine is held to
/// this type, as the way into user mode is to `first_table::leaving::WayIn` and the routine
/// between two pieces to `begin::Between` (`records/briefs/71`, decided 3), so it is handed
/// no bare number:
///
/// ```compile_fail,E0308
/// use sos_kernel::order::Timer;
///
/// extern "C" fn timer(at: u64) -> u64 {
///     at
/// }
///
/// const _: Timer<u64> = timer;
/// ```
pub type Timer<Answer> = extern "C" fn(EdgeAt) -> Answer;

/// What the order of acts needs of the machine: which hart it is, [`Whose`], and its acts.
pub trait Acts: Whose {
    /// Interrupts closed: what the machine's closing gives, or its entry, one at a time,
    /// and nothing else. Neither `Copy` nor `Clone` on the machine, so each is used once.
    type Closed;

    /// The timer's interrupt open: what the machine's opening gives, from a closed one.
    type Open;

    /// Reads the counter: a reading, which only the machine's read makes.
    fn read_counter(&mut self) -> Reading;

    /// Reads whether the timer has fired: its flag.
    fn fired(&mut self) -> Fired;

    /// Sets the timer to interrupt the hart when the counter reaches `ends`, an edge the
    /// clock reckoned, which also takes down its flag. Made with interrupts closed.
    fn set_timer(&mut self, closed: &Self::Closed, ends: EdgeAt) -> Result<(), TimerRefused>;

    /// Opens the timer's interrupt, from closed. From here the edge can end what runs at
    /// any instruction.
    fn open_timer(&mut self, closed: Self::Closed) -> Self::Open;

    /// Closes interrupts again, from open.
    fn close(&mut self, open: Self::Open) -> Self::Closed;

    /// Runs `run`, a piece of the kernel's own, in the kernel's mode, over the memory, in
    /// period `now`, with the timer open, and gives back how it ended.
    fn run(&mut self, open: &Self::Open, run: Run, now: Period) -> End<Stop>;

    /// Makes H0's drain, spending `leave`, with interrupts closed: its piece run over the
    /// memory, its one ask of the way in among it, by `drain::drain`. A store's stop, a way
    /// in that answered more than was asked among them, is the reason the hart stops.
    fn drain(&mut self, closed: &Self::Closed, leave: In) -> Result<(), Why<'static>>;

    /// Makes H0's send, `out`, with interrupts closed: its piece run over the memory and
    /// its rows handed to the console, by `send::send_asking`, and gives back what it gives,
    /// whether the end of the run is asked, `period`'s [`TheEnd`], which the order carries
    /// to [`after_send`]. A row the console refuses, or a store's stop, is the reason the
    /// hart stops.
    fn send(&mut self, closed: &Self::Closed, out: Out) -> Result<TheEnd, Why<'static>>;

    /// Compares the code and the whole page table of the domain `enters` holds with their
    /// references, where they lie, through the kernel's own page table, by
    /// `agreed::compared`: the first comparison, anew, with the timer open.
    fn references(&mut self, open: &Self::Open, enters: &Enters) -> Agreement<Stop>;

    /// Compares the first table of the domain `expected` is for, every entry, with
    /// `expected`, where it lies, through the kernel's own page table, by
    /// `first_table::compared`: the second and last comparison, with the timer open. A table
    /// that cannot be read differs.
    fn first_table(&mut self, open: &Self::Open, expected: &Expected) -> Compared;

    /// Looks, through the kernel's own table, at each program this hart enters, by
    /// `loaded::entered`: an `Entered` if each is in its pages, and otherwise why the hart
    /// stops. Made with interrupts closed, once the routine has ended.
    fn programs(&mut self, closed: &Self::Closed) -> Result<Entered, Why<'static>>;
}

/// The wait for the edge, as the order gives it: interrupts closed, which the wait takes
/// as it opens them. Made only here, by the order, so the machine can make a wait of
/// nothing but what the order said is one: not of a stop, nor of interrupts closed alone.
///
/// ```compile_fail,E0423
/// use sos_kernel::order::Waiting;
///
/// fn by_hand<C>(closed: C) -> Waiting<C> {
///     Waiting(closed)
/// }
/// ```
///
/// ```compile_fail,E0308
/// use sos_kernel::order::{Last, Waiting};
///
/// fn a_stop_made_a_wait<C>(last: Last<C>, wait: fn(Waiting<C>) -> !) -> ! {
///     match last {
///         Last::Stop(_, closed) => wait(closed),
///         _ => loop {},
///     }
/// }
/// ```
pub struct Waiting<C>(C);

/// The act that ends a try, which never comes back, with the machine's interrupts closed,
/// `C`, where the act must be made closed.
///
/// A user piece is entered only with what the second comparison makes, from the first's
/// answer: registers alone, however made, enter nothing.
///
/// ```compile_fail,E0308
/// use sos_kernel::order::Last;
/// use sos_kernel::way_in::Registers;
///
/// fn without_either_comparison(registers: Registers) -> Last<()> {
///     Last::Enter(registers, ())
/// }
/// ```
///
/// and only with interrupts closed:
///
/// ```compile_fail,E0308
/// use sos_kernel::first_table::Admitted;
/// use sos_kernel::order::Last;
///
/// fn entered_open<C, O>(admitted: Admitted, open: O) -> Last<C> {
///     Last::Enter(admitted, open)
/// }
/// ```
///
/// It carries the [`Admitted`] to the way in, so it is neither `Copy` nor `Clone`: the act
/// is made once, and no second entry is made with what one entry was admitted with.
///
/// ```compile_fail,E0382
/// use sos_kernel::order::Last;
///
/// fn twice(last: Last<()>) -> (Last<()>, Last<()>) {
///     (last, last)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use sos_kernel::order::Last;
///
/// fn kept(last: &Last<()>) -> Last<()> {
///     last.clone()
/// }
/// ```
pub enum Last<C> {
    /// The wait for the edge, which opens the timer.
    Wait(Waiting<C>),
    /// A stop, for this reason, with interrupts closed.
    Stop(Why<'static>, C),
    /// The end of the run, which H0's send asked: the machine shut down, by the place of the
    /// end of the run in the kernel's first code page, with interrupts closed.
    End(RunEnds<C>),
    /// The next piece of the entry, begun afresh by the routine between two pieces, handed
    /// these words and nothing else. That routine closes interrupts as its first act.
    Afresh(Words),
    /// A user piece, entered in user mode with interrupts closed until its return there,
    /// with the registers this holds, each written whole. Its domain's code and page table
    /// were found just now to each equal two or more of their references, and then its
    /// first table, every entry, to be what `parts` and the link give for it.
    Enter(Admitted, C),
}

/// The wait, with interrupts closed.
const fn wait<C>(closed: C) -> Last<C> {
    Last::Wait(Waiting(closed))
}

/// The end of the run, with interrupts closed: made only by [`after_send`], of a send's end
/// that asks it, so nothing but H0's send can end the run (`records/briefs/115`, decided 1).
/// No count of periods makes one.
///
/// ```compile_fail,E0423
/// use sos_kernel::order::RunEnds;
///
/// fn by_hand<C>(closed: C) -> RunEnds<C> {
///     RunEnds(closed)
/// }
/// ```
///
/// Neither `Copy` nor `Clone`: the run ends once.
pub struct RunEnds<C>(C);

impl<C> RunEnds<C> {
    /// The interrupts closed, for the stop that ends the run, `stop::end`.
    pub(crate) fn closed(self) -> C {
        self.0
    }
}

/// What H0's send's end leads to, with interrupts `closed`: the end of the run where it is
/// asked, and the wait where it is not. The one place the end is acted on
/// (`records/briefs/115`, decided 1): the order hands it `period`'s [`TheEnd`], which only
/// the send makes and which must be used, and the machine makes the act it gives back. It
/// takes the end by value, and an end is neither `Copy` nor `Clone`, so one end is acted on
/// once (`records/briefs/122`, item 3):
///
/// ```compile_fail,E0382
/// use sos_kernel::order::{after_send, Last};
/// use sos_period::TheEnd;
///
/// fn twice<C>(end: TheEnd, closed: C, again: C) -> [Last<C>; 2] {
///     [after_send(end, closed), after_send(end, again)]
/// }
/// ```
pub fn after_send<C>(end: TheEnd, closed: C) -> Last<C> {
    if end.asked() {
        Last::End(RunEnds(closed))
    } else {
        wait(closed)
    }
}

/// A begun kernel's first wait: the wait, made only of what its look at its programs gives,
/// `loaded::Entered`, which it takes. What the begun kernel's line took, its first wait
/// takes, so the look comes before the first wait by the types (`records/briefs/101`,
/// decided 1). Neither `Copy` nor `Clone`, and made only here.
///
/// ```compile_fail,E0423
/// use sos_kernel::order::{FirstWait, Waiting};
///
/// fn without_the_look<C>(waiting: Waiting<C>) -> FirstWait<C> {
///     FirstWait(waiting)
/// }
/// ```
pub struct FirstWait<C>(Waiting<C>);

impl<C> FirstWait<C> {
    /// The first wait, with interrupts `closed`, of what the look at the programs gave.
    const fn after(closed: C, entered: Entered) -> FirstWait<C> {
        let _ = entered;
        FirstWait(Waiting(closed))
    }
}

/// What a begun kernel's acts end in: its first wait, which only its look at its programs
/// makes, or a stop. A begun kernel gives no other act, and no wait but that one:
///
/// ```compile_fail,E0308
/// use sos_kernel::order::{Begun, Waiting};
///
/// fn a_wait_without_the_look<C>(waiting: Waiting<C>) -> Begun<C> {
///     Begun::Wait(waiting)
/// }
/// ```
pub enum Begun<C> {
    /// The first wait.
    Wait(FirstWait<C>),
    /// A stop, for this reason, with interrupts closed.
    Stop(Why<'static>, C),
}

impl<C> Begun<C> {
    /// The act that ends the begun kernel's try.
    pub fn last(self) -> Last<C> {
        match self {
            Begun::Wait(FirstWait(waiting)) => Last::Wait(waiting),
            Begun::Stop(why, closed) => Last::Stop(why, closed),
        }
    }
}

/// What the edge goes on to, once the timer is set.
enum Then {
    /// The wait: period 0, in which no piece runs.
    Wait,
    /// H0's drain, begun in the first half of its slice, with its leave.
    Drain(In),
    /// H0's send, begun in the first half of its slice.
    Send(Out),
    /// This piece.
    Piece(Begin),
}

/// What a begun kernel does, once its routine has ended, with interrupts `closed`: it looks
/// at each program its hart enters and stops unless each is in its pages; reads the counter
/// once; sets its timer to the start of the next whole period, `sos_clock::start_after`;
/// and waits for the edge, a wait that takes what only that look gives. It says nothing:
/// once boot is over a kernel sends rows and nothing else (`edge.md`). A timer the firmware
/// refuses stops it.
pub fn begun<A: Acts>(acts: &mut A, closed: A::Closed) -> Begun<A::Closed> {
    let entered = match acts.programs(&closed) {
        Ok(entered) => entered,
        Err(why) => return Begun::Stop(why, closed),
    };
    let first = sos_clock::start_after(acts.read_counter());
    match acts.set_timer(&closed, first) {
        Ok(()) => Begun::Wait(FirstWait::after(closed, entered)),
        Err(TimerRefused) => Begun::Stop(Why::RefusedTimer, closed),
    }
}

/// What `trap`, as the machine wrote it, leads to on the hart whose kernel `acts` is, with
/// interrupts `closed`. From user mode the counter is read first, and then the timer's
/// flag, so a timer that fires between the two makes the trap the edge; from supervisor
/// mode neither is read. Then `trapped::taken` says what the trap is, and each kind leads to
/// its own act and no other: the edge to [`edge`]; the kernel's piece a call begins, a
/// doing's copy or the hart's repair for the program, to [`piece`]; the wait, after a call
/// that begins nothing or a piece ended, to the wait; and a stop to a stop with the trap's
/// cause, address and value.
///
/// It is handed no hart: the machine says which it is.
///
/// ```compile_fail,E0061
/// use sos_kernel::order::{self, Acts, Last};
/// use sos_kernel::trapped::Trap;
/// use sos_types::Hart;
///
/// fn as_h0<A: Acts>(acts: &mut A, closed: A::Closed, trap: Trap) -> Last<A::Closed> {
///     order::trap(acts, Hart::H0, closed, trap)
/// }
/// ```
pub fn trap<A: Acts>(acts: &mut A, closed: A::Closed, trap: Trap) -> Last<A::Closed> {
    let origin = match Mode::before(trap.status) {
        Mode::Supervisor => Origin::Supervisor,
        Mode::User => {
            let reading = acts.read_counter();
            let fired = acts.fired();
            Origin::User { reading, fired }
        }
    };
    match trapped::taken(acts.own().hart(), trap.cause, origin) {
        Taken::Edge => edge(acts, closed),
        Taken::Next(next) => piece(acts, closed, next),
        Taken::Wait | Taken::Ended => wait(closed),
        Taken::Stop => Last::Stop(
            Why::Trap {
                cause: trap.cause,
                at: trap.at,
                value: trap.value,
            },
            closed,
        ),
    }
}

/// The edge, on the hart whose kernel `acts` is, with interrupts `closed`: one reading of
/// the counter, the timer set to the end of the slice that reading names, and only then
/// what it names begun on that hart: nothing in period 0 or in a slice in which this hart
/// runs nothing, nor in the in or the out slice past its first half; H0's drain or its
/// send in the first half of that slice, with interrupts closed, never ended at its edge,
/// the drain spending its leave; or the first piece of
/// this hart's own entry of the slice, by [`piece`]. Every hart does this at every edge, so
/// the harts of a phase begin their entries at once, and none waits for another. What
/// H0's send gives back is carried to [`after_send`]. No period is a stop: only an entry
/// the schedule does not hold, which the clock never names, stops the hart, with nothing
/// set. The slice is the one the counter is in when the trap is taken, not the one
/// the timer was set for: a slice whose trap is late runs with what is left of it, and a
/// slice wholly missed is not run.
pub fn edge<A: Acts>(acts: &mut A, closed: A::Closed) -> Last<A::Closed> {
    let (ends, then) = match begin::at_edge(acts.own().hart(), acts.read_counter()) {
        Edge::Unscheduled => return Last::Stop(Why::Unscheduled, closed),
        Edge::Nothing { ends } | Edge::Wait { ends } => (ends, Then::Wait),
        Edge::Drain { leave, ends } => (ends, Then::Drain(leave)),
        Edge::Send { out, ends } => (ends, Then::Send(out)),
        Edge::Begin { begin, ends } => (ends, Then::Piece(begin)),
    };
    if let Err(TimerRefused) = acts.set_timer(&closed, ends) {
        return Last::Stop(Why::RefusedTimer, closed);
    }
    match then {
        Then::Wait => wait(closed),
        Then::Drain(leave) => match acts.drain(&closed, leave) {
            Ok(()) => wait(closed),
            Err(why) => Last::Stop(why, closed),
        },
        Then::Send(out) => match acts.send(&closed, out) {
            Ok(end) => after_send(end, closed),
            Err(why) => Last::Stop(why, closed),
        },
        Then::Piece(begin) => piece(acts, closed, begin),
    }
}

/// Begins `begin`, a piece the clock named, with interrupts `closed`. Its first act opens
/// the timer's interrupt, before it reads memory or the clock, so that the edge ends it
/// wherever it is. Then `mode::way` says how, from the piece alone: an owner's piece entered
/// in user mode in its domain, by [`enter`]; or a piece of the kernel's own run here, in its
/// period, after which a fresh reading is made, and only then is the next piece chosen, by
/// how this one ended and that reading: where its entry goes on, the next piece of the
/// entry, or the first of the hart's entry after it in the slice, begun afresh, while the
/// reading still names the slice; where its entry ends, the first piece of the hart's entry
/// after it in the slice, begun afresh, while the reading names the slice; the wait, where
/// there is none or the reading has left the slice; and a stop, with the piece's words and
/// the store's reason, where the store stopped it. Interrupts are closed again before the
/// wait and the stop; the routine between two pieces closes them itself.
pub fn piece<A: Acts>(acts: &mut A, closed: A::Closed, begin: Begin) -> Last<A::Closed> {
    let open = acts.open_timer(closed);
    match mode::way(begin) {
        Way::User(user) => enter(acts, open, begin, user),
        Way::Kernel(kernel) => {
            let end = acts.run(&open, kernel.run(), kernel.now());
            let reading = acts.read_counter();
            match end {
                End::GoesOn => match begin::after(kernel, reading) {
                    Some(next) => Last::Afresh(next.words()),
                    None => wait(acts.close(open)),
                },
                End::Ends => past(acts, open, begin, reading),
                End::Stopped(stop) => {
                    Last::Stop(Why::Stopped(begin.words(), stop), acts.close(open))
                }
            }
        }
    }
}

/// Enters `user`'s piece, `begin`, with the timer `open`, only on both comparisons, in this
/// order, each made anew: first, its code and its whole page table each equal two or more of
/// their references, `agreed`; then, last, its first table, every entry, is what `parts`
/// and the link give for it, `first_table`. The way in takes what only the second makes
/// from the first's answer, `first_table::Admitted`, with interrupts closed again.
///
/// Both are made only of a domain this kernel's hart enters, a `first_table::Enters`, which
/// its own holds: a domain another hart enters is no way in, and the hart stops, with
/// nothing compared. A domain refused by either comparison enters nothing, no register
/// written, and what the piece would have written is missing; refused by the first, its
/// first table is not read. Its entry ends there, as `period` ends the entry of a user
/// piece not entered: the first piece of the hart's entry after it in the slice is begun
/// afresh, from a fresh reading that still names the slice, or the hart waits. Registers
/// that cannot be worked out stop the hart, and so does a store that stops the first
/// comparison, with the piece's words: the kernel's own map or table found wrong.
fn enter<A: Acts>(acts: &mut A, open: A::Open, begin: Begin, user: User) -> Last<A::Closed> {
    let Some(enters) = Enters::of(acts.own(), user) else {
        return Last::Stop(Why::NoWayIn(user), acts.close(open));
    };
    let agreed = match acts.references(&open, &enters) {
        Agreement::Agreed(agreed) => agreed,
        Agreement::Refused => {
            let reading = acts.read_counter();
            return past(acts, open, begin, reading);
        }
        Agreement::NoWayIn => return Last::Stop(Why::NoWayIn(user), acts.close(open)),
        Agreement::Stopped(stop) => {
            return Last::Stop(Why::Stopped(begin.words(), stop), acts.close(open))
        }
    };
    let expected = Expected::of(agreed);
    match acts.first_table(&open, &expected) {
        Compared::Differs => {
            let reading = acts.read_counter();
            past(acts, open, begin, reading)
        }
        Compared::Same(admitted) => Last::Enter(admitted, acts.close(open)),
    }
}

/// What follows `begin`, whose entry ended with it, at `reading`, with the timer `open`: the
/// first piece of the hart's entry after it in the slice, begun afresh by the routine
/// between two pieces, which closes interrupts itself; or, where there is none or the
/// reading has left the slice, the wait, with interrupts closed again.
fn past<A: Acts>(acts: &mut A, open: A::Open, begin: Begin, reading: Reading) -> Last<A::Closed> {
    match begin::past(begin, reading) {
        Some(next) => Last::Afresh(next.words()),
        None => wait(acts.close(open)),
    }
}

/// Where the routine between two pieces enters Rust on the hart whose kernel `acts` is,
/// handed `words`, with interrupts `closed`: the kernel makes a reading of its own, and
/// begins the piece the words name only if it is this hart's and that reading agrees, by
/// `begin::afresh`, by [`piece`]. Behind the clock, the wait; ahead of it, or naming no
/// piece of this hart's the routine may begin, a stop.
pub fn afresh<A: Acts>(acts: &mut A, closed: A::Closed, words: Words) -> Last<A::Closed> {
    match begin::afresh(acts.own().hart(), words, acts.read_counter()) {
        Afresh::Begin(begin) => piece(acts, closed, begin),
        Afresh::Wait => wait(closed),
        Afresh::Stop(why) => Last::Stop(Why::Unbegun(words, why), closed),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
