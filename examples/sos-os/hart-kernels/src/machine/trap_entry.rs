//! A hart's kernel's ordinary trap entry, and its stop on no stack. `harts.md`, "The harts":
//! at every entry a kernel writes its table's word to the machine, as it writes every
//! register it relies on, before it touches memory; "A hart that stops": a fault of the
//! machine in a hart's kernel stops that hart alone. `spaces.md`, "At a trap", step 1:
//! nothing is saved and nothing is resumed.
//!
//! The ordinary trap entry is the trap address exactly while a trap may be an edge: in a
//! user piece, in a kernel's piece with the timer open, and in the wait. So it is reached
//! by the edge, by a call or a fault of a user piece, and by a fault in a kernel's piece.
//! At every trap it reads the status, as every trap entry does first; makes the trap
//! address its stop on no stack, which lies in the kernel's first code page; writes its own
//! table's word, every remembered translation forgotten, and the one list of registers
//! every entry writes, `entry_list`; makes every general register zero but the status it
//! read, so nothing a user piece left in one reaches the kernel; and only then sets the
//! stack, to the top of this kernel's stack, afresh: nothing that was running is gone back
//! to. Until the timer is opened again, any trap, a fault in the kernel's own code or in a
//! stop's, ends at the stop on no stack, which closes every interrupt and waits for ever:
//! where the hart ended says what happened.
//!
//! Then, on the stack, [`at_trap`] reads what the machine wrote, makes of the interrupts the
//! trap closed the value the library takes, `interrupts::entered`, which closes them again
//! by the closing, and hands both to the library's order of
//! acts, `order::trap`, by `acts::with`, which makes the one act it gives back: the edge, a
//! doing's copy, the wait, or a stop of this hart alone, silent. Which hart it is,
//! the machine says.

//!
//! The entry and its stop lie in the kernel's first code page, at `hart_layout::TRAP` and
//! `TRAP_STOP` past it; and `at_trap`, where the entry's call goes, at its own place past
//! that page, `hart_layout::AT_TRAP`. The link holds the entry where the ordinary trap
//! address the wait and the opening write says, a number the code carries,
//! `trap_entry_ordinary`, against the script's own number that placed it; and `at_trap`'s
//! label at its place. Boot's build reads the first code page whole, as built,
//! by the library's `built`, and refuses a kernel whose entry or stop is not as designed
//! with its hart's numbers.

use super::acts;
use super::handed::HANDED;
use super::interrupts::{self, ClosedByEntry};
use sos_kernel::hart_layout::TRAP_STOP;
use sos_kernel::hypervisor;
use sos_kernel::order;
use sos_kernel::registers::SIE;
use sos_machine::cause;
use sos_machine::{no_stack_stop, with_entry_list};

/// The first instructions a hart's kernel's hart runs at a trap, and the stop on no stack
/// they make the trap address.
///
/// SAFETY: the function is naked, so it has no prologue, and its only body is the assembly
/// below. Until it sets the stack pointer it loads, stores and calls nothing, and writes
/// only general registers and the hart's own registers of control: it reads the status into
/// `a0` before anything writes it; writes the trap address, then this kernel's own table's
/// word and forgets every remembered translation, then the one list, each from a number in
/// its instructions; and makes every general register but `a0` zero. A hart's registers are
/// its own, so nothing another hart does reaches any of them. The trap may come from a user
/// piece, under that domain's table, whose entry for the kernel's region points at this
/// hart's own kernel's lower tables, compared before the piece was entered: so these
/// instructions are this kernel's own, at the addresses it is linked to. That rests on the
/// word not changing after it was compared: no instruction of this hart's writes it while
/// the piece runs, no other hart's kernel has leave to write a user domain's page table,
/// and the domain runs on this hart alone; a change made then by a fault, or by another
/// hart's user domain whose own entry has changed, is met by nothing until the piece ends
/// (`harts.md`, "Before any user piece is entered"), and the hart comes here under the
/// changed word, or does not come here. The table's word
/// is this kernel's own, so from the next instruction the hart walks this kernel's table,
/// which maps its code and its stack and no other kernel's. The stack pointer is then set,
/// not saved, to the top of this kernel's stack as linked, which that table maps to this
/// hart's own stack and to no other's, so a fault that came from a stack pointer gone wrong
/// still begins on a good stack. Nothing that was running is returned to, so no register it
/// held is needed: `at_trap` takes the status by the C convention and never comes back.
/// The trap address it writes first is the stop below, which loads, stores and calls
/// nothing, so a fault from there on, in the entry, in `at_trap` before the timer is
/// opened again, or in a stop's code, ends on no stack and touches nothing of any other
/// hart's. A fault of its own first five instructions, the read of the status, the three
/// that build the stop's address and the write of it, comes round to the entry for ever,
/// the trap address still being the entry's own; a fault of the stop's own instructions
/// comes to the stop for ever. Each touches no memory.
///
/// Its section is `.text.trap`, which `hart.ld` places at the ordinary trap address the
/// wait and the opening write, a multiple of four, and checks against the number this code
/// carries; the stop lies at `TRAP_STOP` past it, which the assembler refuses if the entry
/// runs past, and its label is global so that the routine between two pieces can jump to
/// it. That the trap address the entry writes is where its stop lies, and every other
/// instruction of the entry and the stop, boot's build holds by reading the first
/// code page as built. Nothing else is in that section. Its name is not mangled, so that
/// the script can name it; no other item has that name, nor the stop's.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.trap")]
pub extern "C" fn trap_entry() -> ! {
    with_entry_list!(
        [
            ".option push",
            ".option norvc",
            ".option norelax",
            // The status, as the machine wrote it at the trap.
            "csrr a0, sstatus",
            // The trap address: the stop on no stack below.
            "li t0, {ordinary} + {stop_at}",
            "csrw stvec, t0",
            // This kernel's own table's word, every remembered translation forgotten.
            "li t0, {word}",
            "csrw satp, t0",
            "sfence.vma zero, zero",
        ],
        [
            // Every general register zero but the status read, in the order of their
            // numbers.
            "li ra, 0",
            "li gp, 0",
            "li tp, 0",
            "li t0, 0",
            "li t1, 0",
            "li t2, 0",
            "li s0, 0",
            "li s1, 0",
            "li a1, 0",
            "li a2, 0",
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
            // The stack afresh, and on to what the trap is.
            "li sp, {top}",
            "call {at_trap}",
            "j kernel_trap_stop",
            // The stop on no stack: every interrupt closed, and the wait for ever.
            ".org {stop_at}",
            ".globl kernel_trap_stop",
            "kernel_trap_stop:",
            no_stack_stop!(),
            // The number the link checks the entry by, carried by the code.
            ".globl trap_entry_ordinary",
            ".set trap_entry_ordinary, {ordinary}",
            ".option pop",
        ],
        ordinary = const HANDED.ordinary,
        stop_at = const TRAP_STOP,
        word = const HANDED.word,
        top = const HANDED.top,
        at_trap = sym at_trap,
        interrupts = const SIE,
        hypervisor = const hypervisor::MACHINE.assembled(),
    )
}

/// What the hart does at a trap, handed `status`, its status at the trap, and `by`,
/// interrupts closed by the trap: the library's order of acts says what the trap is, for
/// this kernel's hart, and the act it gives back is made. The entry hands `by` in `a1`, the
/// second register of the C convention, which it made zero and which nothing reads
/// (`records/briefs/71`, decided 1).
///
/// It is where the entry's call goes, a place of its own past the kernel's first code page,
/// `hart_layout::AT_TRAP`: its section is `.text.at_trap`, which `hart.ld` places there and
/// which nothing else is in, and its name is not mangled, so that the script can hold its
/// label there. No other item has that name. It holds no more than a call of [`trapped`],
/// which is never inlined, so that what lies here ends before the next place, which the
/// script holds.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.at_trap")]
extern "C" fn at_trap(status: u64, by: ClosedByEntry) -> ! {
    trapped(status, by)
}

/// What the hart does at a trap, handed its status at the trap and interrupts closed by
/// it, `by`: what the machine wrote read first, then the value the library takes made of
/// `by`, `interrupts::entered`, which closes them again.
#[inline(never)]
fn trapped(status: u64, by: ClosedByEntry) -> ! {
    let trap = cause::read(status);
    let closed = interrupts::entered(by);
    acts::with(closed, |machine, closed| order::trap(machine, closed, trap))
}
