//! The booting hart leaving boot for its own kernel. `harts.md`, "Boot", step 7: once it has
//! asked the firmware for the other three, boot goes to its own kernel's routine, as they
//! do; "How a hart begins": every hart begins the same way, whether boot asked the firmware
//! for it or it is the booting hart going on from boot, with translation off, at the place
//! in the machine's memory where its own kernel's routine lies, with its number in the
//! register the firmware hands it in.
//!
//! [`to_own_kernel`] takes the `started::HeldBelow` that only the hold of the page below
//! boot's stack gives, once asking the firmware for all three other harts has given what that
//! takes, by value, and from the one hart that boots inside it the library gives
//! the `started::Leaving`: that hart's own kernel's routine and its own number, so that
//! neither can be another hart's. Translation has been off all along, so it goes straight
//! there: its last act makes the hart's trap address the stop in boot's first code page,
//! and then it jumps to the routine with the number in `a0`. It comes back to nothing in
//! boot, and from its jump no trap of this hart comes to boot's trap entry or runs on boot's
//! stack: a trap before the routine's first act writes its own trap address comes to that
//! stop, which needs no stack.

use super::page_stop::STOP_AT;
use super::stopping::stop;
use sos_kernel::started::{HeldBelow, Leaving};

/// Leaves boot for the booting hart's own kernel's routine, with the machine's number for
/// the hart, as the firmware handed it to boot and would hand it to a hart it starts there,
/// once all three other harts are asked for and every byte of the page below boot's stack
/// is held to the pattern, which `held` shows. It never comes back. A routine `parts` gives
/// no place, which it always gives, stops the machine with a line.
pub fn to_own_kernel(held: HeldBelow) -> ! {
    match held.leaving() {
        Ok(to) => leaving(to),
        Err(why) => stop(why),
    }
}

/// Makes the trap address the first code page's stop, and goes to `to`'s routine with `to`'s
/// number in `a0`.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below, which never returns. By the C convention `to`, two words, the number and then the
/// routine, is in `a0` and `a1`. It loads, stores and calls nothing, and writes no register
/// of the hart's but `t0` and the trap address: `t0` is a temporary nothing after reads.
/// It is entered from boot, on the one hart that runs boot, with translation off, as boot has
/// it from its first instruction, and interrupts closed, as boot has them from its first
/// call. Its instructions before the jump make the trap address the stop in boot's first
/// code page, which the build lays from the library's `boot_page` and the link holds to this
/// number, `leaving_stop`: on a multiple of four, so the address's mode is direct, and a stop
/// on no stack, which closes every interrupt and waits for ever, touching no memory. So from
/// here a trap of this hart prints no line and does not shut the machine down while three
/// other harts run, and no hart runs on boot's stack again. The jump goes to `to`'s routine,
/// the place in the machine's memory where this hart's own kernel's routine lies, which
/// `parts` gives and boot read, holding that kernel's image to its build's number and its
/// first code page whole to the page as designed with this hart's numbers; with translation
/// off, as the firmware starts a hart there, and with `to`'s number in `a0`, as the firmware
/// hands it. Both are the library's,
/// from the one hart that boots. Boot asked the machine for order after its last store of
/// anything the routine's hart reads, and stored nothing such after. The routine loads and
/// stores nothing until its own table is the machine's, and from then it reaches only what
/// that table maps, so with three other harts running nothing here touches anything of
/// theirs. The absolute symbol it defines is a number and no instruction.
#[unsafe(naked)]
extern "C" fn leaving(to: Leaving) -> ! {
    core::arch::naked_asm!(
        ".globl leaving_stop",
        ".set leaving_stop, {stop}",
        "li t0, {stop}",
        "csrw stvec, t0",
        "jr a1",
        stop = const STOP_AT,
    )
}
