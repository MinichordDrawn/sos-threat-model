//! Asking the firmware to start a hart. `harts.md`, "Boot", step 6: the firmware holds every
//! hart but the one it booted stopped, and boot asks it to start each of the other three at
//! its own kernel's routine. `design.md`, "What nothing watches": the firmware is the
//! machine's.
//!
//! [`ask`] takes one `started::Start`, which only the library's `started::start_others`
//! makes, once for each of the other three harts, from `parts` and the data of which hart
//! carries which: the hart's number and its own kernel's routine, one thing, laid out as
//! the two registers the firmware's call takes them in. No code here names a number or an
//! address: the start is handed to [`hart_start`] whole, by the C convention, in `a0` and
//! `a1`, where the call takes them. The word the firmware hands the hart beside its number
//! is zero, and the routine reads none. It follows the firmware's interface as boot's
//! `firmware` says: this call is boot's alone, and no kernel's (`records/briefs/63`,
//! decided 3).

use sos_kernel::start::Answer;
use sos_kernel::started::Start;

/// The hart state management extension, "HSM".
const HART_STATE: usize = 0x0048_534D;

/// The extension's function that starts a hart.
const HART_START: usize = 0;

/// The word handed to the started hart beside its number: none. The routine reads no word.
const NO_WORD: usize = 0;

/// Asks the firmware to start the hart `start` names, in supervisor mode, with translation
/// off, at its own kernel's routine, and gives back what the firmware answered:
/// [`Answer::started`] says whether the hart will begin.
pub fn ask(start: Start) -> Answer {
    Answer::of(hart_start(start))
}

/// The firmware's call to start a hart, handed `start` in `a0` and `a1`, the hart's number
/// and the address to start it at, as the call takes them; gives back the error code the
/// firmware answers in `a0`.
///
/// SAFETY: the function is naked, so it has no prologue and touches no stack, and its only
/// body is the assembly below, which ends in `ret`. By the C convention `start`, two words,
/// the number and then the routine, is in `a0` and `a1`; the body writes the word, the
/// function and the extension to `a2`, `a6` and `a7`, which the convention lets a callee
/// change, and calls the firmware, which reads and writes no memory of boot's, runs on its
/// own stack in machine mode, and changes no register but `a0` and `a1`, which the
/// convention lets a callee change too, the code in `a0` as this function's answer. The hart
/// it starts runs from its own kernel's routine with translation off: `start` is made only
/// by the library, which takes the hart's number from the data and the routine from where
/// `parts` lays that hart's kernel, for each of the three other harts once, and only once
/// boot read that kernel there whole, its first code page as designed with that hart's
/// numbers and nothing past the page that the two looks refuse, by `as_laid::read`, and
/// boot asked the machine for order after its last store of anything that hart
/// reads, which the library's chain holds. That is sound with four harts running because the
/// routine loads and stores nothing at all before its own page table is the machine's, and
/// from then it reaches only what that table maps: its own code, which no hart stores, its
/// own stack, which no other table maps and on which it alone stores, and the pages of its
/// row, of which it reads its programs' code and stores what its own pieces store, through
/// `write`. It is held to that by its code, and by its table, which boot built.
#[unsafe(naked)]
extern "C" fn hart_start(start: Start) -> u64 {
    core::arch::naked_asm!(
        "li a2, {word}",
        "li a6, {function}",
        "li a7, {extension}",
        "ecall",
        "ret",
        word = const NO_WORD,
        function = const HART_START,
        extension = const HART_STATE,
    )
}
