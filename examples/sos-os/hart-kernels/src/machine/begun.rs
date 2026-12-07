//! A hart's kernel's ordinary code once its routine has ended: what a hart does once its
//! routine has made this kernel's table the machine's and set its stack. `harts.md`, "How
//! it is built, in order", step 6: it sets its own timer to the start of the next whole
//! period and waits for the edge, and from there runs its own entries. `edge.md`, "The
//! device, and its hart": it prints no line.
//!
//! [`begun`] is handed interrupts closed by the routine, which it makes the value the
//! library takes, `interrupts::entered`, and hands its machine to
//! the library's `order::begun`, which decides what follows: it looks, through this
//! kernel's own table, at each program this hart enters, by `loaded::entered`, and stops
//! this hart alone, silent, with the first named in its four registers, unless each begins
//! with an instruction in its pages; then reads the counter once, sets its timer to the
//! start of the next whole period, an edge only the clock reckons, and waits for the edge,
//! a first wait that takes what only that look gives. Its interrupts stay closed until that
//! wait opens them, so the timer's flag, which the firmware starts a hart with up, takes the
//! hart nowhere before then, and setting the timer takes it down; and until then the trap
//! address is the entry's stop on no stack, so a fault here ends there. A timer the firmware
//! will not set stops this hart alone, silent. It writes nothing stored.

use super::acts;
use super::interrupts::{self, ClosedByEntry};
use sos_kernel::order;

/// What a hart does once its routine has ended: its programs looked at through its own
/// table, its timer set to the start of the next whole period, and the wait for the edge;
/// or a stop of this hart alone, silent.
///
/// The routine closed interrupts at its act 2 and hands `by` in `a0`, the first register
/// of the C convention, which holds the machine's number for the hart there and which
/// nothing reads (`records/briefs/71`, decided 1).
///
/// It is where the routine's last jump goes, a place of its own past the kernel's first code
/// page, `hart_layout::BEGUN`: its section is `.text.begun`, which `hart.ld` places there and
/// which nothing else is in, and its name is not mangled, so that the script can hold its
/// label there. No other item has that name. It holds no more than a call of
/// [`begun_hart`], which is never inlined, so that what lies here ends before the next
/// place, which the script holds.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.begun")]
pub extern "C" fn begun(by: ClosedByEntry) -> ! {
    begun_hart(by)
}

/// What a hart does once its routine has ended, by the library's order, with interrupts
/// closed by the routine, `by`.
#[inline(never)]
fn begun_hart(by: ClosedByEntry) -> ! {
    let closed = interrupts::entered(by);
    acts::with(closed, |machine, closed| {
        order::begun(machine, closed).last()
    })
}
