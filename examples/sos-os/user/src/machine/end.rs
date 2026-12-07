//! The two ways a program ends a piece itself. `spaces.md`, "How a piece ends": a piece
//! that is done makes the one call it can make to the kernel; a fault of the machine in a
//! user piece, an instruction it may not run among them, ends the piece, and the machine
//! does not stop. "The call, and what the copy trusts": the call carries nothing and gives
//! nothing back, and for a step it is the step saying it is done.
//!
//! Neither comes back. The kernel never goes back into a piece: after the call it begins
//! the next piece of the entry or waits for the edge, and after a fault it ends the piece.
//! The instruction that is not one is `c.unimp`, the half-word of zeros, which the machine
//! defines as never an instruction. On the emulator a word of zeros came to the kernel as
//! an illegal instruction when user mode was first tried (`records/briefs/20-handback.md`).

/// Ends the piece as done: the one call.
pub fn call() -> ! {
    // SAFETY: `ecall` from user mode traps to the kernel, which never comes back to this
    // piece. Were it to, the next instruction is one that is not one, and the piece ends as
    // a fault there: nothing goes on past the call. It passes nothing and reads nothing back.
    // The block may read and write memory, as far as the compiler knows, so every write the
    // piece made is in memory before the call.
    unsafe { core::arch::asm!("ecall", "c.unimp", options(noreturn, nostack)) }
}

/// Ends the piece as a fault of the machine: one instruction that is not one. A step that
/// ends this way has not said it is done.
pub fn fault() -> ! {
    // SAFETY: `c.unimp` is never an instruction: the hart traps at it, and the kernel ends
    // the piece and never comes back to it. The block may read and write memory, as far as
    // the compiler knows, so every write the piece made is in memory before it.
    unsafe { core::arch::asm!("c.unimp", options(noreturn, nostack)) }
}
