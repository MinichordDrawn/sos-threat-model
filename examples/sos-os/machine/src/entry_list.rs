//! The one list of registers every entry to a kernel writes, as assembly, written once.
//! `design.md`, "What nothing watches": the hart's registers are checked by nothing, so a
//! kernel sets the ones it relies on again at every entry. `harts.md`, "The harts", how a
//! hart begins: the routine's act 8 writes every register the kernel's entry writes, by
//! the one list there is.
//!
//! Both programs use it: boot, whose `at_entry::write_registers` its first call reaches,
//! and each hart's kernel, whose routine a hart begins at, ordinary trap entry, routine
//! between two pieces and way into user mode each write it. The macro `with_entry_list!`
//! is a naked function's whole body: the assembly before the list, the list, the assembly
//! after it, and the operands, the list's own among them, so the list's registers, their
//! order and their values are in this one place, and each value is `sos_kernel::at_entry`'s,
//! worked out and tested on the host, held here as this module's constants, which the macro
//! names from the library wherever it is used. Each register is written whole, through
//! `t0`, after the trap address, which the caller writes in the assembly before: the
//! status, the interrupts that are open, a guest's interrupts that are open where the
//! machine has the hypervisor's registers, the scratch register and the interrupts that
//! wait. A program names the macro from the library's top, `sos_machine::with_entry_list`,
//! where every exported macro lies.

use sos_kernel::{at_entry, hypervisor};

/// The status every entry writes whole: `at_entry::status`.
pub const STATUS: u64 = at_entry::status();

/// The interrupts every entry opens in `sie`: `at_entry::OPEN`.
pub const OPEN: u64 = at_entry::OPEN;

/// Whether the machine has the hypervisor's registers, as the assembler's `.if` takes it:
/// `hypervisor::MACHINE`.
pub const HYPERVISOR: u64 = hypervisor::MACHINE.assembled();

/// A guest's interrupts every entry opens in `hie`, where the machine has it:
/// `at_entry::GUEST_OPEN`.
pub const GUEST_OPEN: u64 = at_entry::GUEST_OPEN;

/// What every entry writes to the scratch register: `at_entry::SCRATCH`.
pub const SCRATCH: u64 = at_entry::SCRATCH;

/// What every entry writes to the interrupts that wait: `at_entry::PENDING`.
pub const PENDING: u64 = at_entry::PENDING;

/// A naked function's body: `naked_asm!` of the assembly in the first brackets, then the
/// list, then the assembly in the second brackets, with the list's operands and then the
/// caller's. The list changes `t0` alone of the general registers and touches no memory.
/// It names its operands `entry_*`, which no caller names.
#[macro_export]
macro_rules! with_entry_list {
    ([$($before:expr),* $(,)?], [$($after:expr),* $(,)?] $(, $($operands:tt)*)?) => {
        core::arch::naked_asm!(
            $($before,)*
            "li t0, {entry_status}",
            "csrw sstatus, t0",
            "li t0, {entry_open}",
            "csrw sie, t0",
            ".if {entry_hypervisor}",
            "li t0, {entry_guest_open}",
            "csrw hie, t0",
            ".endif",
            "li t0, {entry_scratch}",
            "csrw sscratch, t0",
            "li t0, {entry_pending}",
            "csrw sip, t0",
            $($after,)*
            entry_status = const $crate::entry_list::STATUS,
            entry_open = const $crate::entry_list::OPEN,
            entry_hypervisor = const $crate::entry_list::HYPERVISOR,
            entry_guest_open = const $crate::entry_list::GUEST_OPEN,
            entry_scratch = const $crate::entry_list::SCRATCH,
            entry_pending = const $crate::entry_list::PENDING,
            $($($operands)*)?
        )
    };
}
