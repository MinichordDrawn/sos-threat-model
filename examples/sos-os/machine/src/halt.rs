//! What stopping boot, and the machine, needs of boot's console. `sos_kernel::stop`'s stop
//! of the machine needs the console, the hart's interrupts and its timer, and the machine's
//! shutdown. `harts.md`, "Boot": a stop in boot prints its line and shuts the machine down.
//!
//! The program closes its interrupts and calls the firmware its own way, which it says by
//! `Halts`: boot by clearing the status's bit and by its own instructions. Only a program
//! that says `Halts` has these, and a hart's kernel says it not: it stops by
//! `sos_kernel::stop::stop_hart`, over a machine of its own that writes nothing, and every
//! stop of its code on its stack ends in the silent stop, which leaves no line
//! (`records/briefs/106`, item 4).

use crate::console::Console;
use crate::program::Halts;
use sos_kernel::started;
use sos_kernel::stop::{Halt, Machine};

/// What stopping the hart that runs boot needs of it: the firmware's console, the hart's
/// interrupts, closed as the program `P` closes them, and its timer.
impl<P: Halts> Halt for Console<P> {
    fn interrupts_off(&mut self) {
        P::interrupts_off();
    }

    /// Asks the firmware to set the timer to `started::NEVER`. A refusal is not said: the
    /// hart is stopping already, with interrupts off, and its line follows; a timer left
    /// as it was can only make its wait come back, which the wait takes back to waiting.
    fn timer_never(&mut self) {
        let _ = P::set_timer(started::NEVER);
    }
}

/// What stopping the machine needs: what stopping one hart needs, and the machine shut
/// down. `stop::stop` asks it of boot.
impl<P: Halts> Machine for Console<P> {
    fn shut_down(&mut self) {
        P::shut_down();
    }
}
