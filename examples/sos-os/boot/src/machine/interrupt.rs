//! Interrupts as a whole turned off, for boot's stops. `spaces.md`, "Once in a period":
//! every way to a stop closes interrupts as its first act. Boot never turns them on. A
//! hart's kernel closes them by the closing in its own first code page, which makes the
//! trap address its stop on no stack too, and has no such instruction anywhere else.

use sos_kernel::registers::SIE;

/// Turns interrupts off, so that no trap of the timer is taken again.
pub fn off() {
    // SAFETY: `csrc` clears the one bit of `sstatus` named by `SIE` and changes no other bit
    // and no memory.
    unsafe { core::arch::asm!("csrc sstatus, {}", in(reg) SIE, options(nostack)) }
}
