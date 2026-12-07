//! Beginning a piece afresh, between two pieces of one entry, in a hart's kernel, and where
//! that enters Rust. `spaces.md`, "A piece runs in one domain, to its end, and nothing is
//! kept": a piece begins with an empty stack and no register that means anything, and a next
//! piece is begun only if the one reading the kernel makes when the piece before has ended
//! still names the same entry's slice in the same period.
//!
//! The kernel does not call the next piece from inside the last. [`afresh`] hands the three
//! words of `begin::Words` to the routine between two pieces, an entry, as the trap entry
//! is: it closes interrupts, which the piece before had open; makes the trap address the
//! entry's stop on no stack; writes its own table's word and the one list; makes every
//! general register zero but the three words that say which piece; and sets its stack
//! afresh before [`at_afresh`] is entered, handed the words and interrupts closed. There the
//! kernel makes of those the value the library takes, `interrupts::entered`, which closes
//! them again by the closing, makes a reading of its own and begins the
//! piece the words name only if it is this hart's and the clock agrees, by `order::afresh`.
//! The routine lies in the kernel's first code page, at `hart_layout::AFRESH`.
//!
//! Each word is a type of its own, the library's, made only where the library makes the
//! words (`records/briefs/65`, decided 3), and the routine and `at_afresh` are held to the
//! library's types of the two, `begin::Between` and `begin::AtAfresh`, which take the words
//! in one order: the words cannot be changed over where they are handed on, nor where they
//! are taken back, and compile.

use super::acts;
use super::handed::HANDED;
use super::interrupts::{self, ClosedByEntry};
use sos_kernel::begin::{AtAfresh, Between, EntryWord, PeriodWord, PlaceWord, Words};
use sos_kernel::hart_layout::TRAP_STOP;
use sos_kernel::order;
use sos_kernel::registers::SIE;
use sos_machine::with_entry_list;

// The routine between two pieces and where it enters Rust, each held to the library's type
// of it, so both take the words in one order. Nothing calls through these.
const _: Between = between;
const _: AtAfresh<ClosedByEntry> = at_afresh;

/// Begins afresh the piece `words` name, which are all the routine between two pieces is
/// handed. It never comes back.
pub fn afresh(words: Words) -> ! {
    between(words.entry, words.place, words.period)
}

/// The routine between two pieces, handed the three words.
///
/// SAFETY: the function is naked, so it has no prologue and needs no stack, and its only
/// body is the assembly below. It returns to nothing: nothing that was running is gone back
/// to, so no register it held is needed, and the stack it ran on is set again, not saved.
/// It is entered from a piece's end with the timer's interrupt open, so its first act closes
/// interrupts, by one write of the status; a trap before that comes to the trap entry, which
/// begins afresh what the clock names, and nothing here is needed after it. Until it sets
/// the stack pointer it loads, stores and calls nothing, and writes only general registers
/// and the hart's own registers of control: the trap address, the entry's stop on no stack;
/// this kernel's own table's word, every remembered translation forgotten; the one list,
/// each from a number in its instructions; and every general register but `a0` to `a2`,
/// which hold the three words, zero. A hart's registers are its own, so nothing another hart
/// does reaches any of them. The stack pointer is then set to the top of this kernel's
/// stack as linked, which this kernel's table maps to this hart's own stack and no other's.
/// `at_afresh` takes the three words by the C convention and never comes back; if it did,
/// the jump goes to the entry's stop on no stack. Whatever the piece before left on the stack
/// is below the pointer, and is not read before it is written only because the Rust code
/// that follows reads no stack slot it has not written. Its section is `.text.afresh`,
/// which `hart.ld` places at `hart_layout::AFRESH` in the kernel's first code page; nothing
/// else is in that section, and boot's build holds every instruction of it
/// there, by reading that page as built.
#[unsafe(naked)]
#[unsafe(link_section = ".text.afresh")]
extern "C" fn between(entry: EntryWord, place: PlaceWord, period: PeriodWord) -> ! {
    with_entry_list!(
        [
            ".option push",
            ".option norvc",
            ".option norelax",
            // Interrupts closed, first.
            "csrci sstatus, {interrupts}",
            // The trap address: the entry's stop on no stack.
            "li t0, {ordinary} + {stop_at}",
            "csrw stvec, t0",
            // This kernel's own table's word, every remembered translation forgotten.
            "li t0, {word}",
            "csrw satp, t0",
            "sfence.vma zero, zero",
        ],
        [
            // Every general register zero but the three words, in the order of their
            // numbers.
            "li ra, 0",
            "li gp, 0",
            "li tp, 0",
            "li t0, 0",
            "li t1, 0",
            "li t2, 0",
            "li s0, 0",
            "li s1, 0",
            "li a3, 0",
            "li a4, 0",
            "li a5, 0",
            "li a6, 0",
            "li a7, 0",
            "li s2, 0",
            "li s3, 0",
            "li s4, 0",
            "li s5, 0",
            "li s6, 0",
            "li s7, 0",
            "li s8, 0",
            "li s9, 0",
            "li s10, 0",
            "li s11, 0",
            "li t3, 0",
            "li t4, 0",
            "li t5, 0",
            "li t6, 0",
            // The stack afresh, and on to the piece the words name.
            "li sp, {top}",
            "call {at_afresh}",
            "j kernel_trap_stop",
            ".option pop",
        ],
        ordinary = const HANDED.ordinary,
        stop_at = const TRAP_STOP,
        word = const HANDED.word,
        top = const HANDED.top,
        at_afresh = sym at_afresh,
        interrupts = const SIE,
    )
}

/// Where the routine between two pieces enters Rust, with the words of the piece and
/// nothing else, and with interrupts closed by the routine, `by`, which it hands in `a3`,
/// a register it made zero and which nothing reads (`records/briefs/71`, decided 1).
///
/// It is where the routine's call goes, a place of its own past the kernel's first code
/// page, `hart_layout::AT_AFRESH`: its section is `.text.at_afresh`, which `hart.ld` places
/// there and which nothing else is in, and its name is not mangled, so that the script can
/// hold its label there. No other item has that name. It holds no more than a call of
/// [`begun_afresh`], which is never inlined.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.at_afresh")]
extern "C" fn at_afresh(
    entry: EntryWord,
    place: PlaceWord,
    period: PeriodWord,
    by: ClosedByEntry,
) -> ! {
    begun_afresh(
        Words {
            entry,
            place,
            period,
        },
        by,
    )
}

/// The kernel makes of the interrupts the routine closed, `by`, the value the library takes,
/// `interrupts::entered`, which closes them again, reads the counter and begins the piece
/// `words` name only if it is this hart's and that reading agrees; otherwise it waits or
/// stops.
#[inline(never)]
fn begun_afresh(words: Words, by: ClosedByEntry) -> ! {
    let closed = interrupts::entered(by);
    acts::with(closed, |machine, closed| {
        order::afresh(machine, closed, words)
    })
}
