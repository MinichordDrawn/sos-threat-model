//! What boot says of itself to the library for the machine, `sos_machine::program`: where a
//! line on its stack lies in the machine's memory, how it turns interrupts off, and how it
//! calls the firmware. `harts.md`, "The harts": boot runs with translation off from its
//! first instruction to its last, so every address it has is the machine's own, and a line
//! is handed to the firmware by its place in the machine's memory. `records/briefs/63`,
//! decided 3: boot calls the firmware by its own instructions, `firmware`.
//!
//! [`Boot`] is boot, as the library names a program, and says both of the library's
//! traits: `Program`, where its lines lie and its call that writes them, and `Halts`, what
//! its stop needs, which only boot says. [`Console`] is the library's console of boot's,
//! which boot's lines and its stops write to.

use super::{firmware, interrupt};
use sos_machine::program::{Answer, Halts, Program};

/// Boot, as the library for the machine names a program.
pub struct Boot;

/// The console boot writes its lines and its stops' lines to.
pub type Console = sos_machine::console::Console<Boot>;

// SAFETY: `Program`'s two conditions. First, that `line_at` gives where every byte of a line
// on boot's stack lies in the machine's memory, in order. Boot runs with translation off
// from its first instruction to its last: nothing of boot's ever writes the table's word,
// and the firmware starts it with translation off. So the address of each of the line's
// bytes is the place in the machine's memory where it lies, and the line's own address is
// where the first lies, the rest after it in order. Second, that `write` hands the firmware
// exactly the length and the place it is given, by the debug console's call that writes:
// `firmware::line` puts them in `a0` and `a1`, with that call's numbers beside them, and
// does nothing else.
unsafe impl Program for Boot {
    /// Where `line` lies in the machine's memory: its own address, with translation off.
    fn line_at(line: &[u8]) -> Option<usize> {
        Some(line.as_ptr().addr())
    }

    /// Boot's own call of the firmware that writes a line.
    unsafe fn write(len: usize, at: usize) -> Answer {
        // SAFETY: `firmware::line`'s condition is this function's own, which its caller
        // holds: `at` is where `len` bytes lie in the machine's memory that the caller holds
        // as they are for the call.
        unsafe { firmware::line(len, at) }
    }
}

/// Boot stops over its console of whole lines, and is the one program that does.
impl Halts for Boot {
    /// Clears the status's interrupt bit: boot never opens interrupts, and this is boot's
    /// one way to close them.
    fn interrupts_off() {
        interrupt::off();
    }

    /// Boot's own call of the firmware that sets the timer.
    fn set_timer(at: u64) -> Answer {
        firmware::timer(at)
    }

    /// Boot's own call of the firmware that shuts the machine down: a stop in boot stops the
    /// machine.
    fn shut_down() {
        firmware::shut_down();
    }
}
