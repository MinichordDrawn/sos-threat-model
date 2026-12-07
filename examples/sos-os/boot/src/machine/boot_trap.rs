//! Boot's own trap entry: where the hart goes at a trap from boot's first call until boot's
//! last act, which makes the trap address the stop in boot's first code page before it
//! jumps to its own kernel's routine; so no hart comes here after boot is over.
//! `standards.md`, "Never past a fault"; `harts.md`, "Boot": a trap in boot stops the
//! machine with a line.
//!
//! Boot has no other trap entry: it runs no entry and takes no edge. This entry touches no
//! page table: it reads the hart's status, as every trap entry does first, sets the stack to
//! the top of boot's stack, reads why the hart trapped, prints the same line a hart's
//! kernel prints for a trap that is not the edge, and stops the machine. Nothing in boot is
//! the edge: interrupts are off throughout it, so any trap here is a fault. Boot runs with
//! translation off throughout, so the stack is the machine's memory itself.

use super::page_stop::page_stop;
use super::stopping::stop;
use sos_kernel::stop::Why;
use sos_machine::cause;

/// The first instructions the hart runs at a trap in boot.
///
/// SAFETY: the function is naked, so it has no prologue and needs no stack, and its only
/// body is the assembly below. It writes no register of the hart's but `a0`, with the
/// status, the stack pointer and what `boot_trapped` changes, and touches no page table.
/// `csrr` reads the status and touches no memory. The stack is set, not saved, to
/// `boot_stack_top`, which the build gives the script from `parts`: just past boot's
/// stack's pages, which nothing else uses while boot runs, and which are the machine's
/// memory itself with translation off, as boot runs throughout. Nothing that was running is
/// returned to, so no register it held is needed:
/// `boot_trapped` takes the status in `a0` by the C convention, and it and `page_stop`
/// never come back. Its section is
/// `.text.boot_trap`, which `boot.ld` places at a multiple of four, as the hart's trap
/// address must be, and checks; nothing else is in that section. Its name is not mangled,
/// so that the script can name it in that check; no other item has that name.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.boot_trap")]
pub extern "C" fn boot_trap_entry() -> ! {
    core::arch::naked_asm!(
        "csrr a0, sstatus",
        "la sp, boot_stack_top",
        "call {boot_trapped}",
        "tail {page_stop}",
        boot_trapped = sym boot_trapped,
        page_stop = sym page_stop,
    )
}

/// What the hart does at a trap in boot, handed `status`, the hart's status at the trap: it
/// prints what the trap was, by the line every trap that is not the edge stops with, and
/// stops.
extern "C" fn boot_trapped(status: u64) -> ! {
    let trap = cause::read(status);
    stop(Why::Trap {
        cause: trap.cause,
        at: trap.at,
        value: trap.value,
    })
}
