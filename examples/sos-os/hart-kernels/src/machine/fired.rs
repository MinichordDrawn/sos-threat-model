//! Whether the timer has fired: its flag in the register of the interrupts that wait.
//! `spaces.md`, "At a trap", step 4. The counter and the timer's flag are read from user
//! mode only, and in that order, by `order::trap`, through [`fired`] and `counter`.

use sos_kernel::trapped::Fired;

/// Whether the timer has fired: its flag in `sip`.
pub fn fired() -> Fired {
    Fired::of(sip())
}

/// The interrupts that wait, among them the timer's flag.
fn sip() -> u64 {
    let value: u64;
    // SAFETY: `csrr` reads `sip` into a register the compiler gives it, and changes
    // nothing else.
    unsafe { core::arch::asm!("csrr {}, sip", out(reg) value, options(nomem, nostack)) }
    value
}
