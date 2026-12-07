//! Reading the counter: the `time` register. `spaces.md`, "Entering user mode": an observer
//! reads the clock itself and takes the period from the machine's counter by the same
//! function the kernel uses; "Only an observer may read a clock": the kernel gives user mode
//! leave to read the counter at every entry to an observer and takes it away at every entry
//! to a step. A step's program never calls this.

use sos_clock::Reading;

/// The counter's reading now: the clock's `Reading`, which this read makes. It counts at
/// [`sos_clock::RATE`] a second from the machine's reset.
pub fn read() -> Reading {
    let reading: u64;
    // SAFETY: `rdtime` reads the counter into a register the compiler gives it. It reads
    // and writes no memory. In user mode the machine lets it run only where the kernel has
    // given an observer that leave; anywhere else it is an instruction user mode may not
    // run, and the piece ends as a fault, which is where nothing goes on past it.
    unsafe { core::arch::asm!("rdtime {}", out(reg) reading, options(nomem, nostack)) }
    Reading::from_counter(reading)
}
