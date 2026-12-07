//! Why the hart trapped: the registers the machine fills at a trap. `spaces.md`, "At a
//! trap", steps 2 and 4; `standards.md`, "Never past a fault": a trap that stops the
//! machine is printed. Boot's trap entry and a begun kernel's read a trap the same way.
//! Whether the timer has fired is a kernel's alone, its `fired`.
//!
//! Every register read here is written by the machine itself at the trap, and no mode but
//! machine mode and the kernel's can write it; but a user piece chooses what three of them
//! hold, by what it does: `scause`, by the exception it raises, `sepc`, the address it was
//! at, and `stval`, the address it faulted on or the bits of the instruction. `order` sorts
//! every cause from user mode to an act the design names, and `sepc` and `stval` are read
//! only into a stop's line, which from user mode is made only for an interrupt that is not
//! the timer's, which a user piece cannot raise.
//!
//! The status is not read here. Every entry writes it whole among its first acts, which
//! would lose the mode the machine wrote into it at the trap, so each trap entry reads it
//! as its first instruction, before anything writes it, and hands it to [`read`].

use sos_kernel::trapped::Trap;

/// The trap the hart took last, with `status` the hart's status as the machine wrote it
/// at the trap, which the trap entry read before anything wrote it.
pub fn read(status: u64) -> Trap {
    Trap {
        status,
        cause: scause(),
        at: sepc(),
        value: stval(),
    }
}

/// Why the hart trapped.
fn scause() -> u64 {
    let value: u64;
    // SAFETY: `csrr` reads `scause` into a register the compiler gives it, and changes
    // nothing else.
    unsafe { core::arch::asm!("csrr {}, scause", out(reg) value, options(nomem, nostack)) }
    value
}

/// Where the hart was when it trapped.
fn sepc() -> u64 {
    let value: u64;
    // SAFETY: `csrr` reads `sepc` into a register the compiler gives it, and changes
    // nothing else.
    unsafe { core::arch::asm!("csrr {}, sepc", out(reg) value, options(nomem, nostack)) }
    value
}

/// The value the machine gave with the trap.
fn stval() -> u64 {
    let value: u64;
    // SAFETY: `csrr` reads `stval` into a register the compiler gives it, and changes
    // nothing else.
    unsafe { core::arch::asm!("csrr {}, stval", out(reg) value, options(nomem, nostack)) }
    value
}
