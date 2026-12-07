//! A hart's kernel's machine, as the library's order of acts needs it, and the act that ends
//! every try. `spaces.md`, "At a trap" and "How a piece ends"; `harts.md`, "One period, on
//! four harts": every kernel runs the period by the library's one order of acts, for its
//! own hart's entries alone.
//!
//! [`Machine`] makes `order`'s acts on the machine: which hart this kernel is it says by
//! the library's `routine::Whose`, which `handed.rs`, the one file that says it, implements
//! for it (`records/briefs/71`, decided 2); it reads the counter, the clock's `Reading`,
//! which only that read makes, and the timer's flag, sets the timer through the firmware
//! to an edge the clock reckoned from a reading, opens the timer's interrupt and closes
//! interrupts again, each from the one value there is of the other, runs a piece over the
//! memory, makes H0's drain with interrupts closed, spending its leave, over the memory
//! whose way in is the firmware's read, one call (`records/briefs/113`), makes H0's send
//! with interrupts closed, each of its rows one call of the firmware and the leaving one
//! more where it asks the end, and gives back the end it asks or not (`records/briefs/115`),
//! compares a user domain's code and page table with their references and its first table
//! with what this kernel expects, each where it lies, through this kernel's own table, and
//! looks at the programs its hart enters. `order` decides in which
//! order. [`with`] is the one place a try begins: it lends the pages through this kernel's
//! own table, hands `order` the machine and interrupts closed, and makes the one act
//! `order` gives back that never comes back: the wait, a stop of this hart, the end of the
//! run, the next piece begun afresh, or a user piece entered.

use super::afresh::afresh;
use super::interrupts::{self, Closed, Open};
use super::memory;
use super::program::{RowCall, TypedCall};
use super::stopping::{end, stop};
use super::wait::wait;
use super::{counter, fired, firmware, way_in};
use core::convert::Infallible;
use sos_clock::{EdgeAt, Reading};
use sos_kernel::agreed::{self, Agreement};
use sos_kernel::begin::{In, Out};
use sos_kernel::drain;
use sos_kernel::first_table::{self, Compared, Enters, Expected};
use sos_kernel::loaded::{self, Entered};
use sos_kernel::order::{Acts, Last, TimerRefused};
use sos_kernel::routine::Whose;
use sos_kernel::run::Run;
use sos_kernel::send::{self, Screen};
use sos_kernel::stop::Why;
use sos_kernel::trapped::Fired;
use sos_machine::memory::Reach;

use sos_pages::store::{Memory, Stop};
use sos_period::{End, Period, TheEnd};

/// The machine, with the pages through this kernel's own page table, lent for one try.
pub struct Machine<'r> {
    reach: &'r mut Reach,
}

/// Makes one try, with interrupts `closed`: lends `order`, by `try_`, the machine over the
/// pages through this kernel's own page table and those interrupts, and makes the act it
/// gives back. It never comes back. Every trap, every piece begun afresh, and the begun
/// kernel, is one try.
pub fn with(closed: Closed, try_: impl FnOnce(&mut Machine, Closed) -> Last<Closed>) -> ! {
    memory::with(closed, |reach, closed| -> Infallible {
        let mut machine = Machine { reach };
        let last = try_(&mut machine, closed);
        machine.last(last)
    })
}

impl Machine<'_> {
    /// Makes `last`, the act that ends the try. It never comes back. Each act takes what
    /// the order gave it and nothing else: the wait the order's `Waiting`, and the stop and
    /// the way into user mode interrupts closed.
    fn last(self, last: Last<Closed>) -> ! {
        // Only a run shows an arm that makes, of what it is given, an act the types allow
        // and that is not its own: a stop made another act, as the way in, does not compile,
        // and a stop made the wait does not either: the wait takes only the order's
        // `Waiting`. No wait for ever but the silent stop is there to make: the library's
        // park is gone and a kernel says no `Halts`, whose turning off of interrupts was one
        // (`records/briefs/65`, break 9, `records/briefs/71`, try N9, and
        // `records/briefs/106`, item 4).
        match last {
            Last::Wait(waiting) => wait(waiting),
            Last::Stop(why, closed) => stop(closed, why),
            Last::End(ends) => end(ends),
            Last::Afresh(words) => afresh(words),
            Last::Enter(admitted, closed) => way_in::leave(admitted, closed),
        }
    }
}

impl Acts for Machine<'_> {
    type Closed = Closed;
    type Open = Open;

    fn read_counter(&mut self) -> Reading {
        counter::read()
    }

    fn fired(&mut self) -> Fired {
        fired::fired()
    }

    // Only a run shows it if this act does not hand `ends` to the firmware's call: a body
    // that answered `Ok` and called nothing compiles, no test reaches this file, and the
    // build refuses only a time made here (`records/briefs/65`, break 6). The hart then
    // takes the timer's trap at every opening and runs nothing.
    fn set_timer(&mut self, closed: &Closed, ends: EdgeAt) -> Result<(), TimerRefused> {
        firmware::timer_set(closed, ends)
            .then_some(())
            .ok_or(TimerRefused)
    }

    fn open_timer(&mut self, closed: Closed) -> Open {
        interrupts::open(closed)
    }

    fn close(&mut self, open: Open) -> Closed {
        interrupts::close(open)
    }

    fn run(&mut self, _open: &Open, run: Run, now: Period) -> End<Stop> {
        run.run(&mut Memory::without_device(self.reach), now)
    }

    // The library's drain takes only a store whose way in reads a device: one made with no
    // device behind it, `Memory::without_device`, does not build here (`records/briefs/115`,
    // decided 4).
    fn drain(&mut self, _closed: &Closed, leave: In) -> Result<(), Why<'static>> {
        drain::drain(&mut Memory::reading(self.reach, TypedCall::new()), leave)
    }

    fn send(&mut self, _closed: &Closed, out: Out) -> Result<TheEnd, Why<'static>> {
        send::send_asking(
            &Memory::without_device(self.reach),
            out,
            &mut Screen(RowCall::new()),
        )
    }

    fn references(&mut self, _open: &Open, enters: &Enters) -> Agreement<Stop> {
        agreed::compared(&Memory::without_device(self.reach), enters)
    }

    fn first_table(&mut self, _open: &Open, expected: &Expected) -> Compared {
        first_table::compared(self.reach, expected)
    }

    fn programs(&mut self, _closed: &Closed) -> Result<Entered, Why<'static>> {
        loaded::entered(self.reach, self.own().hart())
    }
}
