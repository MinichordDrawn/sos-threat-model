//! The hart's registers boot writes first, each whole: the machine's half of
//! `sos_kernel::at_entry`. `design.md`, "What nothing watches": the hart's registers are
//! checked by nothing, so boot sets the ones it relies on first, as a kernel does again at
//! every entry, and reads none of them back.
//!
//! [`write_registers`] writes the trap address it is handed, boot's own trap entry, then the
//! one list of what is written, the library's `entry_list`, which every entry of each hart's
//! kernel writes too: the status, the interrupts that are open, a guest's interrupts that
//! are open where the machine has the hypervisor's registers, the scratch register and the
//! interrupts that wait, each whole, to `at_entry`'s values. So nothing the firmware left in them is kept:
//! the timer is the only interrupt open, interrupts as a whole are off, floating point and
//! vectors are off, and the supervisor has no leave to touch user pages.

use sos_machine::with_entry_list;

/// The trap address handed in `t0`, then the one list of what every entry writes, each
/// whole: the status, the interrupts that are open, a guest's interrupts that are open, the
/// scratch register and the interrupts that wait, to `at_entry`'s values.
///
/// # Safety
///
/// Reached only by a jump from `trap_address::boot_registers`, with boot's trap entry's
/// address in `t0` and its caller's return address in `ra`, which it returns to.
///
/// SAFETY of the body: the function is naked, so it has no prologue and touches no stack;
/// its body is the assembly below and ends in `ret`. It changes `t0` alone of the general
/// registers and no memory. The trap address comes first, so from the next instruction any
/// trap goes to the entry it names. The status is written next, whole, with interrupts
/// off, so opening the timer's interrupt in `sie` lets no trap be taken until interrupts
/// are turned on, and closing any other can only keep one from being taken. `hie` is
/// written only where `hypervisor::MACHINE` says the machine has it, where it closes every
/// interrupt of a guest's to the supervisor; where it has none, that write is not
/// assembled, since it would be an illegal instruction, and no such interrupt exists.
/// Floating point goes off with the status: from here no instruction can read or write the
/// floating-point registers or `fcsr`, each traps as an illegal instruction, so what a
/// piece left in them reaches nothing, and they are not cleared. Writing `sip` takes down
/// every flag the supervisor may take down; the rest of it is not the supervisor's to
/// write, and is left as the machine holds it.
#[unsafe(naked)]
pub unsafe extern "C" fn write_registers() {
    with_entry_list!(["csrw stvec, t0"], ["ret"])
}
