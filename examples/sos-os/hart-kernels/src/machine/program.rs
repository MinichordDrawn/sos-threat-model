//! What a hart's kernel says of itself to the library for the machine,
//! `sos_machine::program`: where bytes on its stack lie in the machine's memory, its call of
//! the firmware that writes a row, and its call that reads what was typed. `harts.md`, "The
//! harts": bytes are handed to the firmware by their place in the machine's memory. The
//! firmware reads and writes memory by the machine's addresses, and a hart's kernel's bytes
//! lie on its stack, which its table maps where every kernel's stack is linked and not where
//! it lies. So the kernel works the place out from where its stack lies, a number the
//! compiler works out from which hart the kernel is, by the library's `Handed::line_of`,
//! which takes the bytes themselves, so the kernel makes no pointer to find them
//! (`records/briefs/71`, decided 4). It writes by the routine of its first code page at the
//! write's place, `firmware::line`, and reads by the routine at the read's place,
//! `firmware::typed` (`records/briefs/113`), each the call in H0's kernel and a stop on no
//! stack in every other: no instruction of a kernel past that page calls the firmware
//! (`records/briefs/63`).
//!
//! A kernel says `Program` and `Reads` and nothing more of the library's. It does not say
//! `Halts`, the library's trait of a program that stops over a console of whole lines: so it
//! has no console of whole lines, no way to turn its interrupts off but from the value its
//! closing gives, and no stop but the library's `stop::stop_hart` through `stopping`, which
//! ends in the silent stop (`records/briefs/106`, item 4).
//!
//! [`Kernel`] is this kernel, as the library names a program; [`RowCall`] is the library's
//! call for a row of the screen, of this kernel's, which H0's send alone writes by; and
//! [`TypedCall`] is the library's way in over the read, of this kernel's, which H0's drain
//! alone asks.

use super::firmware;
use super::handed::HANDED;
use sos_machine::program::{Answer, Program, Reads};
use sos_parts::input::TYPED;

/// This hart's kernel, as the library for the machine names a program.
pub struct Kernel;

/// The firmware's call this kernel hands a row of the screen to, its bytes where they lie on
/// this kernel's stack: H0's send's way out.
pub type RowCall = sos_machine::screen::Call<Kernel>;

/// The firmware's read of what was typed, into the drain's bytes where they lie on this
/// kernel's stack: H0's drain's way in.
pub type TypedCall = sos_machine::typed::Typed<Kernel>;

// SAFETY: `Program`'s two conditions. First, that `line_at` gives where every byte of a
// row on this kernel's stack lies in the machine's memory, in order, or `None`.
// `Handed::line_of` takes the row's address and length and gives what `Handed::line_at`
// gives of them: `None` for bytes that do not lie wholly on this kernel's stack
// as linked, and otherwise the place of the first in this hart's own stack pages, at the
// same distance from their top as the bytes from the linked top. That is where they lie, in
// order, because the entries boot built in this kernel's table map each linked page of the
// stack to that page of this hart's stack pages in order, as `parts`' tables are built and
// their tests hold; and every byte of the kernel's that a row is made of is reached through
// that table, from the routine's act 5 on. Second, that `write` hands the firmware exactly
// the length and the place it is given, by the debug console's call that writes: it calls
// the routine of this kernel's first code page at `hart_layout::LINE`, whose `a0` and `a1`
// are those two, which sets the extension, the function and the address's high word by its
// own instructions, and which boot's build and boot hold to the page as designed.
unsafe impl Program for Kernel {
    /// Where `bytes` lie in the machine's memory, or `None` if they do not lie wholly on
    /// this kernel's stack.
    fn line_at(bytes: &[u8]) -> Option<usize> {
        HANDED.line_of(bytes)
    }

    /// The call of the firmware that writes, in this kernel's first code page: in H0's
    /// kernel the call, in every other a stop on no stack.
    unsafe fn write(len: usize, at: usize) -> Answer {
        // SAFETY: `firmware::line`'s condition is this function's own, which its caller
        // holds: `at` is where `len` bytes lie in the machine's memory that the caller holds
        // as they are for the call.
        unsafe { firmware::line(len, at) }
    }
}

// SAFETY: `Reads`'s condition, that `read` hands the firmware `into`'s own length and the
// place it is given, by the debug console's call that reads, and that `into` is the bytes at
// that place: it calls the routine of this kernel's first code page at `hart_layout::READ`,
// whose `a0` is `into`'s length, by its type, and `a1` the place, which sets the extension,
// the function and the address's high word by its own instructions, and which boot's build
// and boot hold to the page as designed; `into` is handed in `a2`, which the routine writes
// over with the high word, and its place is its caller's to give, by `line_at` above.
unsafe impl Reads for Kernel {
    /// The call of the firmware that reads, in this kernel's first code page: in H0's kernel
    /// the call, in every other a stop on no stack. It asks for as many bytes as `into` holds.
    unsafe fn read(at: usize, into: &mut [u8; TYPED]) -> Answer {
        // SAFETY: `firmware::typed`'s condition: `at` is where `into`'s bytes lie in the
        // machine's memory, which this function's caller holds; and the count is how many
        // they are, `into`'s own length, a number its type fixes.
        unsafe { firmware::typed(into.len(), at, into) }
    }
}
