//! Reading the counter: the `time` register. `design.md`, "What nothing watches", the
//! clock: all four harts take their time from this one counter, and nothing watches it.
//!
//! [`read`] is the kernel's one read of the counter, and the one place in the kernel a
//! reading is made: the clock's `Reading`, by its maker, `Reading::from_counter`, which the
//! kernels' build refuses in every other file of theirs (`records/briefs/71`, decided 3).
//! The clock reckons an edge from a reading alone, so every time the timer is set to comes
//! from this read.

use sos_clock::Reading;

/// The counter's reading now, as the clock's `Reading`. It counts at the clock's rate, ten
/// million a second, from the machine's reset.
pub fn read() -> Reading {
    let reading: u64;
    // SAFETY: `rdtime` reads the counter into a register the compiler gives it. It reads
    // and writes no memory, and the firmware lets supervisor mode read the counter.
    unsafe { core::arch::asm!("rdtime {}", out(reg) reading, options(nomem, nostack)) }
    Reading::from_counter(reading)
}
