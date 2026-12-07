//! What each program that uses this library says of itself, which the rest of the library
//! asks. `harts.md`, "The harts": a line is handed to the firmware by its place in the
//! machine's memory; "A hart that stops": a stop closes its interrupts first.
//! `records/briefs/63`, decided 3: every call of the firmware a kernel makes is in its first
//! code page, and what only boot asks of the firmware is boot's, so this library makes no
//! call of the firmware itself.
//!
//! Three traits, so that each program says what it uses and no more. [`Program`] is what a
//! line or a row on the program's stack needs: where it lies in the machine's memory, and the
//! call of the firmware that writes it. Boot and every hart's kernel say it. [`Reads`] is the
//! call of the firmware that reads what was typed into bytes on the program's stack, which
//! H0's drain asks once a period (`records/briefs/113`): every hart's kernel says it, and its
//! call is a stop in every kernel but H0's; boot does not, and reads nothing. [`Halts`] is
//! what the library's stop of a program over its console of whole lines needs: how it turns
//! interrupts off, and its calls of the firmware that set the timer and shut the machine
//! down. Boot alone says it: a hart's kernel stops by the library's `stop::stop_hart`, over a
//! machine of its own that is no console, and ends in the silent stop, so it has no way to
//! turn its interrupts off but from the value its closing gives, and no stop that waits
//! anywhere but in the silent stop (`records/briefs/106`, item 4).
//!
//! Boot runs with translation off from its first instruction to its last, so a line on its
//! stack lies at its own address, it closes interrupts by clearing the status's bit, and it
//! makes its calls of the firmware by its own instructions. A hart's kernel runs under its
//! own table, which maps its stack where every kernel's stack is linked and not where it
//! lies, so it works the place out from where its stack lies, and it writes by the routine of
//! its first code page at the write's place, which is a stop in every kernel but H0's.

use sos_parts::input::TYPED;

/// What the firmware answered a call: its error, as `a0` comes back, and a value, as `a1`
/// does, in that order, so that a routine that follows the C convention gives it back as
/// two registers.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The firmware's error: `sos_kernel::firmware::SUCCESS` where the call was done.
    pub error: u64,
    /// The value it gives with it.
    pub value: u64,
}

// The routines that give an `Answer` back give it as `a0` and `a1`, a struct of two words in
// the order of its fields: so the firmware's error must be the first word and its value the
// second, and nothing more. With the fields in the other order every test passed and the
// kernel built, and a run sent one row and never ended (`records/briefs/111-handback.md`,
// break 20). The library is empty on the host, so no test reaches this: it does not build for
// the machine with the fields anywhere else.
const _: () = assert!(
    core::mem::offset_of!(Answer, error) == 0
        && core::mem::offset_of!(Answer, value) == core::mem::size_of::<u64>()
        && core::mem::size_of::<Answer>() == core::mem::size_of::<[u64; 2]>(),
    "the firmware's answer is its error, in a0, then its value, in a1, and nothing more"
);

/// Where a program's bytes on its stack lie in the machine's memory, and its call of the
/// firmware that writes them.
///
/// # Safety
///
/// [`Program::line_at`] must give, for a line that lies on the program's own stack, the
/// place in the machine's memory where every one of its bytes lies, in order, or `None`:
/// the firmware reads that many bytes there, in machine mode, with no page table between,
/// and prints them. [`Program::write`] must hand the firmware exactly the length and the
/// place it is given, by the debug console's call that writes, and nothing else.
pub unsafe trait Program {
    /// Where `line`, which lies on this program's stack, lies in the machine's memory, or
    /// `None` if it does not lie wholly on that stack, which the firmware is then not
    /// handed.
    fn line_at(line: &[u8]) -> Option<usize>;

    /// Asks the firmware to write the `len` bytes that lie at `at` in the machine's memory
    /// to the console in one call, and gives back its answer, whose value is how many bytes
    /// it wrote.
    ///
    /// # Safety
    ///
    /// `at` must be where `len` bytes lie in the machine's memory that the caller holds, and
    /// keeps as they are, for the call.
    unsafe fn write(len: usize, at: usize) -> Answer;
}

/// A program's call of the firmware that reads what was typed into bytes on its stack.
///
/// The call is handed no count: how many bytes it asks for is `into`'s own length, by its
/// type, `[u8; TYPED]`, so no second number exists to ask fewer than the bytes hold, or
/// more (`records/briefs/123-handback.md`, part 3; `records/briefs/125`, item 5). That the
/// bytes are as many as a copy holds is the type too: `TYPED` is `parts`' one constant, the
/// length of an input copy's bytes, of the way in's bytes in `pages` and of the drain's in
/// `period`.
///
/// # Safety
///
/// [`Reads::read`] must hand the firmware `into`'s own length and the place it is given, by
/// the debug console's call that reads, and nothing else; and `into` must be the bytes that
/// lie at that place, so that what the firmware writes there is what `into` holds after the
/// call.
pub unsafe trait Reads: Program {
    /// Asks the firmware to write up to as many typed bytes as `into` holds at `at` in the
    /// machine's memory, in one call, and gives back its answer, whose value is how many it
    /// wrote. `into` is borrowed for the call, so the compiler takes its bytes as changed by
    /// it: the firmware writes them by their place, which the compiler does not see.
    ///
    /// # Safety
    ///
    /// `at` must be where `into`'s bytes lie in the machine's memory.
    unsafe fn read(at: usize, into: &mut [u8; TYPED]) -> Answer;
}

/// What the library's stop of a program over its console needs of it, besides its writing:
/// boot's alone.
pub trait Halts: Program {
    /// Turns interrupts off, so that no trap of the timer is taken again.
    fn interrupts_off();

    /// Asks the firmware to set the timer to interrupt the hart when the counter reaches
    /// `at`, and gives back its answer.
    fn set_timer(at: u64) -> Answer;

    /// Asks the firmware to shut the machine down; it comes back only if the firmware
    /// refused.
    fn shut_down();
}
