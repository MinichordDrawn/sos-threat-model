//! The way into user mode, in a hart's kernel: the one small routine that writes whole
//! every register of the machine a user piece or the trap back depends on, and leaves for
//! the piece. `spaces.md`, "Entering user mode": the kernel writes them each time, and reads
//! none of them back.
//!
//! Whether a piece is entered at all, and with which values, is decided before this:
//! `order` compares the domain's code and page table with their references and then its
//! first table, every entry, and gives back an `Admitted`, which holds the registers, from
//! `way_in`'s plain functions, only where both pass, with interrupts closed again. [`leave`]
//! takes nothing else, and hands the seven words the admission gives to [`way_in`], each a
//! type of its own, the library's `first_table::leaving`, laid in the register the first
//! code page reads it from, so no two can be changed over and compile (`records/briefs/65`,
//! decided 3); the routine is held to the library's one type of the way in,
//! `leaving::WayIn`. It is an entry, as the trap entry is: it closes interrupts, makes the
//! trap address the entry's stop on no stack and writes its own table's word and the one
//! list before it touches memory; then it writes the user piece's registers, its page table
//! last of them, forgets the instructions read, and, as its last act before it returns to
//! user mode, makes the ordinary trap entry the trap address, together with the opening
//! `sret` makes. Nothing is passed to the piece, and the timer is not set: the one set when
//! the slice began stands. It lies in the kernel's first code page, at
//! `hart_layout::WAY_IN`.
//!
//! Every entry also tells the hart to forget the instructions it has read: repair copies a
//! user domain's code back, and a real processor may keep instructions it read before the
//! copy. It is done at every entry and not only after a copy, so nothing has to say whether
//! a copy was made.

use super::handed::HANDED;
use super::interrupts::Closed;
use sos_kernel::first_table::leaving::{
    BeginAt, Counteren, Envcfg, Hstatus, Satp, StackTop, Status, WayIn,
};
use sos_kernel::first_table::Admitted;
use sos_kernel::hart_layout::TRAP_STOP;
use sos_kernel::hypervisor;
use sos_kernel::registers::SIE;
use sos_machine::with_entry_list;
use sos_parts::paged::WORD_LEN;

// The way into user mode, held to the library's one type of it, which says the register
// each word is laid in. Nothing calls through this.
const _: WayIn = way_in;

/// Leaves for user mode with the registers `admitted` holds, each written whole, interrupts
/// `closed`: what only the first table's comparison makes, after the comparison with the
/// references. It never comes back: the piece's end is a trap.
pub fn leave(admitted: Admitted, _closed: Closed) -> ! {
    way_in(
        admitted.satp(),
        admitted.status(),
        admitted.counteren(),
        admitted.envcfg(),
        admitted.begin_at(),
        admitted.stack_top(),
        admitted.hstatus(),
    )
}

/// Leaves for user mode with the values worked out for the piece: the domain's page table
/// in `satp`, the status, what user mode may count, what else it may turn on, the place to
/// begin, the top of the stack and the hypervisor's status. It never comes back: the
/// piece's end is a trap.
///
/// SAFETY: the function is naked, so it has no prologue and needs no stack, and its only
/// body is the assembly below, which ends in `sret` and returns to nothing. It reads no
/// register of the machine back. Its first act closes interrupts, by one write of the
/// status, so it rests on nothing of how it was entered: entered with them closed, as its
/// one caller is, no trap comes before that; entered with them open, the trap address is the
/// ordinary entry, which the one thing that opens writes with them, and a trap before that
/// write goes there, which sets everything again: nothing here is needed after one. Then,
/// as at every entry, the trap address is the entry's stop on no stack,
/// this kernel's own table's word is written, translations forgotten, and the one list; each
/// from a number in its instructions, through `t0` alone, so the seven values in `a0` to
/// `a6` are kept. Then each register is written whole from them: the status, which sends
/// `sret` to user mode with interrupts on there and floating point and vectors off; the
/// hypervisor's status, where `hypervisor::MACHINE` says the machine has it, so that `sret`
/// goes to user mode and not to a guest, and user mode cannot run the hypervisor's loads and
/// stores, which would reach memory past its own page table; where the machine has none,
/// that write is not assembled; what user mode may count; what else it may turn on; and the
/// place to begin. The `sc.d` gives up any reservation the hart holds, which the
/// specification lets `sret` keep: it stores a zero only if a reservation is held on the
/// top word of this kernel's stack, which its own table maps to it to write, which is this
/// hart's own stack, and which is written before it is read. The stack pointer is then the
/// user domain's, which this routine never uses again. The domain's page table is written
/// last of those registers, with every remembered translation forgotten before and after.
/// The code goes on there, because that domain's first table's entry for the kernel's
/// region, compared before this with the rest of the table, every entry, points at this
/// hart's own kernel's lower tables, which map this code to run in supervisor mode at the
/// same address. This rests on that word not changing after it was compared: the
/// comparison made it with the timer open, and from then to here no instruction of this
/// hart's writes it, no other hart's kernel has leave to write a user domain's page table,
/// and the domain itself runs nowhere; a change made then by a fault, or by another hart's
/// user domain whose own entry has changed, is met by nothing (`harts.md`, "Before any user
/// piece is entered"), and the hart goes on under the changed word. The
/// `fence.i` then makes the hart forget every instruction it has read, so the piece runs its
/// code as memory holds it now: the stores before it, repair's among them, are ordered
/// before every instruction read after it, and it touches no register and no memory. Last,
/// the trap address is the ordinary trap entry, which that domain's table maps as this
/// kernel's own code, and every general register but the stack pointer is made zero, so
/// nothing is passed to the piece; `sret` enters it, with interrupts on there. A fault
/// between the write of the trap address and `sret` comes to the ordinary entry from the
/// supervisor, which stops this hart alone, silent. Its section is `.text.way_in`,
/// which `hart.ld` places at `hart_layout::WAY_IN` in the kernel's first code page; nothing
/// else is in that section, and boot's build holds every instruction of it
/// there, by reading that page as built.
#[unsafe(naked)]
#[unsafe(link_section = ".text.way_in")]
extern "C" fn way_in(
    satp: Satp,
    status: Status,
    counteren: Counteren,
    envcfg: Envcfg,
    begin_at: BeginAt,
    stack_top: StackTop,
    hstatus: Hstatus,
) -> ! {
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
            // The user piece's registers, each whole, from what was handed.
            "csrw sstatus, a1",
            ".if {hypervisor}",
            "csrw hstatus, a6",
            ".endif",
            "csrw scounteren, a2",
            "csrw senvcfg, a3",
            "csrw sepc, a4",
            // Any reservation given up, on the top word of this kernel's stack.
            "li t0, {top} - {word_len}",
            ".option push",
            ".option arch, +a",
            "sc.d zero, zero, (t0)",
            ".option pop",
            // The user domain's stack, and its page table, translations forgotten.
            "mv sp, a5",
            "sfence.vma zero, zero",
            "csrw satp, a0",
            "sfence.vma zero, zero",
            // Every instruction read forgotten. Zifencei is named for this one instruction,
            // as A is for `sc.d` above, so the text does not rest on the assembler taking
            // either unnamed.
            ".option push",
            ".option arch, +zifencei",
            "fence.i",
            ".option pop",
            // The one thing that opens, with `sret`: the ordinary trap entry the trap
            // address.
            "li t0, {ordinary}",
            "csrw stvec, t0",
            // Every general register zero but the stack pointer, in the order of their
            // numbers.
            "li ra, 0",
            "li gp, 0",
            "li tp, 0",
            "li t0, 0",
            "li t1, 0",
            "li t2, 0",
            "li s0, 0",
            "li s1, 0",
            "li a0, 0",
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
            "sret",
            ".option pop",
        ],
        ordinary = const HANDED.ordinary,
        stop_at = const TRAP_STOP,
        word = const HANDED.word,
        top = const HANDED.top,
        word_len = const WORD_LEN,
        interrupts = const SIE,
        hypervisor = const hypervisor::MACHINE.assembled(),
    )
}
