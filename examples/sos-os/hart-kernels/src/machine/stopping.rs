//! Stopping this hart. `harts.md`, "A hart that stops": a fault of the machine in a hart's
//! kernel, or a panic, stops that hart alone: it closes its interrupts, sets its timer to an
//! edge that never comes, and waits for ever. The other harts go on. `edge.md`, "The device,
//! and its hart": a hart that stops sends nothing; every stop a kernel's own code makes on
//! its stack ends in one routine, which loads four registers and waits for ever.
//!
//! [`stop`] is the one way a hart's kernel stops, and it is `sos_kernel::stop`'s
//! `stop_hart`, over what stopping needs of this kernel's machine, [`Stopping`]: which hart
//! it is, which `handed.rs` says of it; its timer, set by the firmware's call in its first
//! code page to the edge the library hands it, the clock's never; and the place of the end
//! of the run in its first code page, which shuts the machine down in H0's kernel alone.
//! [`end`] is the one way the run ends, the library's `stop::end` of the end of the run
//! the order makes where H0's send asks it.
//! `Stopping` is no console: the library's stop takes no way to write, and gives back the
//! four registers of the reason, which [`stop`] hands to the silent stop, `silent::silent`,
//! the one routine every stop of this kernel's own code on its stack ends in. It takes
//! interrupts closed, the value only the closing makes, one at a time (`records/briefs/71`,
//! decided 1), so whatever stops has closed them first and holds no open value, and it is
//! handed no hart (`records/briefs/65`, decided 1).

use super::firmware;
use super::interrupts::Closed;
use super::silent::silent;
use sos_clock::EdgeAt;
use sos_kernel::order::RunEnds;
use sos_kernel::stop::{self, Stops, Why};

/// What this kernel's stop needs of its machine: the first code page's calls of the timer
/// and of the end of the run. Which hart it is, `handed.rs` says, by the library's
/// `routine::Whose`.
pub struct Stopping;

impl Stops for Stopping {
    type Closed = Closed;

    // Only a run shows it if this does not hand `at` to the firmware's call: a body that
    // called nothing compiles, no test reaches this file, and the build refuses only a time
    // made here (`records/briefs/65`, break 8). The stopped hart's wait then comes back for
    // a timer that fires, which its wait for ever takes back to waiting.
    fn set_timer(&mut self, closed: &Closed, at: EdgeAt) {
        let _ = firmware::timer_set(closed, at);
    }

    fn shut_down(&mut self, _closed: &Closed) {
        firmware::end();
    }
}

/// Stops this hart for `why`, its interrupts `closed`: the timer set to never, the four
/// registers of the reason loaded, and the wait for ever with every interrupt closed. It
/// sends nothing.
pub fn stop(closed: Closed, why: Why) -> ! {
    let (closed, registers) = stop::stop_hart(&mut Stopping, closed, why).parts();
    silent(closed, registers)
}

/// Ends the run, as `ends` asks, which only the order makes, of H0's send's end asked
/// (`records/briefs/115`, decided 1): the timer set to never, then the machine shut down by
/// the place of the end of the run in this kernel's first code page. A shutdown the
/// firmware refuses comes back, and the hart stops silent for that; in the kernels of H1,
/// H2 and H3 that place is a stop on no stack, as it always was.
pub fn end(ends: RunEnds<Closed>) -> ! {
    let (closed, registers) = stop::end(&mut Stopping, ends).parts();
    silent(closed, registers)
}
