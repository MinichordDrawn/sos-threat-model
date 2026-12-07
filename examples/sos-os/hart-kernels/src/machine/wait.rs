//! A hart's kernel's wait for the edge. `spaces.md`, "A piece runs in one domain, to its
//! end, and nothing is kept": every try that ends with no next piece ends in the wait for the
//! slice's edge, in the kernel, with only the timer open; "At a trap": the wait for the edge
//! opens the timer's interrupt. `harts.md`, "One period, on four harts": a hart with no
//! entry in a slice waits through it.
//!
//! [`wait`] is the one way a hart's kernel waits for an edge, and it takes the one thing
//! the library's order gives a wait by, `order::Waiting`, which holds interrupts closed:
//! nothing else, a stop's reason and interrupts closed among them, makes a wait. It keeps
//! nothing: the edge begins what the clock names, from the trap entry. As one act, it makes
//! the ordinary trap entry the trap address again, which every entry and the closing made a
//! stop on no stack; opens interrupts, of which the timer's alone is open in `sie`, as every
//! entry writes it; and waits. It lies in the kernel's first code page, at
//! `hart_layout::WAIT`.

use super::handed::HANDED;
use super::interrupts::Closed;
use sos_kernel::order::Waiting;
use sos_kernel::registers::SIE;

/// Waits for the edge, as the order said, with the ordinary trap entry the trap address and
/// the timer's interrupt open. The timer's trap takes the hart away from here, to the trap
/// entry, and nothing comes back.
pub fn wait(_waiting: Waiting<Closed>) -> ! {
    for_the_edge()
}

/// The wait itself.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below, which never returns. It loads, stores and calls nothing, so it touches no memory
/// of any hart's, and it writes `t0` alone of the general registers, which the C convention
/// lets a callee change; it returns to nothing, so nothing relies on any register. It writes
/// the trap address with the ordinary trap entry's address as linked, a number the compiler
/// works out from which hart the kernel is, which this kernel's own table maps to this
/// kernel's own code; and then sets the one bit of the status that opens interrupts. Every
/// entry wrote the register of open interrupts with the timer's bit alone, so only the
/// timer's trap can be taken, and from there on at any instruction, which is only the `wfi`
/// and the jump back to it, and it comes to the trap entry, which begins afresh. It rests on
/// nothing of how it was entered: entered with interrupts closed, as its one caller is, no
/// trap comes before it opens them; entered with them open, the trap address is already the
/// ordinary entry, which the one thing that opens writes with them, so a trap before its
/// first instruction comes there too, and begins afresh. It is assembled with no compressed
/// instruction and nothing the linker may shorten. Its section is `.text.wait`, which
/// `hart.ld` places at the wait's own distance in the kernel's first code page,
/// `hart_layout::WAIT`; nothing else is in that section, and boot's build holds every
/// instruction of it there, by reading that page as built.
#[unsafe(naked)]
#[unsafe(link_section = ".text.wait")]
extern "C" fn for_the_edge() -> ! {
    core::arch::naked_asm!(
        ".option push",
        ".option norvc",
        ".option norelax",
        // The one thing that opens: the ordinary trap entry the trap address, and interrupts
        // open, together.
        "li t0, {ordinary}",
        "csrw stvec, t0",
        "csrsi sstatus, {interrupts}",
        "1:",
        "wfi",
        "j 1b",
        ".option pop",
        ordinary = const HANDED.ordinary,
        interrupts = const SIE,
    )
}
