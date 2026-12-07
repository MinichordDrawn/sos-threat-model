//! Boot's own calls of the firmware: a line to the console, the timer, which boot sets only
//! in a stop, to an edge that never comes, and the machine shut down, by a stop of boot's.
//! `design.md`, "What nothing watches": boot stands on the firmware, OpenSBI.
//! `records/briefs/63`, decided 3: what only boot asks of the firmware is boot's, and no
//! longer in the library boot and the kernels both use; a kernel makes its own three calls in
//! its first code page. Boot's fourth, to start a hart, is `hsm`'s. These two modules hold
//! every `ecall` of boot's.
//!
//! Each call follows the RISC-V Supervisor Binary Interface, with the numbers the library
//! says once, `sos_kernel::firmware`, which the kernels' routines take too: the extension's
//! id in `a7`, the function's in `a6`, the arguments from `a0`, and the firmware's error
//! back in `a0` and a value in `a1`. The firmware keeps every other register as it was.

use sos_kernel::firmware;
use sos_machine::program::Answer;

/// Hands the firmware the `len` bytes that lie at `at` in the machine's memory, to write to
/// the console in one call, and gives back its answer: its error, and how many bytes it
/// wrote.
///
/// # Safety
///
/// `at` must be where `len` bytes lie in the machine's memory that the caller holds, and
/// keeps as they are, for the call: the firmware reads them there, in machine mode.
pub unsafe fn line(len: usize, at: usize) -> Answer {
    let error: u64;
    let value: u64;
    // SAFETY: the debug console's write call takes the length and the address of the bytes
    // in registers, with the address's high word zero, and only reads them, in machine
    // mode, at that address in the machine's memory, where the caller holds them unchanged
    // for the call, by this function's own condition. It writes no memory of boot's and
    // changes no register but `a0` and `a1`, which are named as written. The firmware runs
    // on its own stack. Only the hart that boots runs boot, and the bytes lie on boot's
    // stack, which no page table maps. Boot does not always run alone: at a stop during or
    // after its asks for the other harts, some of them may run, each in its own kernel.
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("a0") len => error,
            inlateout("a1") at => value,
            in("a2") firmware::HIGH_WORD,
            in("a6") firmware::WRITE,
            in("a7") firmware::DEBUG_CONSOLE,
            options(nostack, readonly),
        );
    }
    Answer { error, value }
}

/// Asks the firmware to set the timer to interrupt the hart when the counter reaches `at`,
/// and gives back its answer.
pub fn timer(at: u64) -> Answer {
    let error: u64;
    let value: u64;
    // SAFETY: the set-timer call takes the reading in a register, reads and writes no
    // memory of boot's, and changes no register but `a0` and `a1`, which are named as
    // written. The firmware runs on its own stack, in machine mode.
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("a0") at => error,
            lateout("a1") value,
            in("a6") firmware::SET_TIMER,
            in("a7") firmware::TIME,
            options(nostack),
        );
    }
    Answer { error, value }
}

/// Asks the firmware to shut the machine down. It comes back only if the firmware refused,
/// and then the machine is still running.
pub fn shut_down() {
    // SAFETY: the system reset call takes its type and reason in registers and reads and
    // writes no memory of boot's. If it comes back, it has changed no register but `a0`
    // and `a1`, which are named as written. The firmware runs on its own stack, in machine
    // mode.
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("a0") firmware::SHUTDOWN => _,
            inlateout("a1") firmware::NO_REASON => _,
            in("a6") firmware::RESET,
            in("a7") firmware::SYSTEM_RESET,
            options(nostack),
        );
    }
}
