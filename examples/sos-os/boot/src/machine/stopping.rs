//! Stopping the machine. `standards.md`, "Never past a fault"; `design.md`, "What nothing
//! watches": a hart that stops is started again by nothing.
//!
//! [`stop`] is the one way boot stops, and it is `sos_kernel::stop`'s, over the machine as
//! the library for the machine gives it to boot: interrupts off first, so nothing ends the
//! stop part way, then the timer set to an edge that never comes, then its line, then the
//! machine shut down. If the firmware refuses, the hart goes to the stop in boot's first
//! code page, `page_stop`, and waits there for ever, every interrupt closed. Only the hart
//! that boots runs boot. A stop before boot's asks for the other harts is of a machine only
//! boot runs; a stop during them, at a refusal, or after them, where `parts` gave the
//! booting hart's own kernel no place, comes with some or all of the other three started,
//! and shuts the machine down under them.

use super::page_stop::page_stop;
use super::program::Console;
use sos_kernel::stop::{self, Why};

/// Stops for `why`: interrupts off, the timer set to never, its line, and the machine shut
/// down. If the firmware refuses to shut it down, this hart waits for ever at the stop in
/// boot's first code page and runs nothing again; any hart boot asked the firmware for runs
/// on.
pub fn stop(why: Why) -> ! {
    stop::stop(&mut Console::new(), why);
    page_stop()
}
