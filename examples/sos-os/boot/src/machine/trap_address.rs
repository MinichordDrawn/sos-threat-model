//! Boot's trap address. `standards.md`, "Never past a fault"; `harts.md`, "Boot": a trap in
//! boot comes to boot's own trap entry, which stops the machine with a line.
//!
//! On the hart the firmware boots, from boot's first call, [`boot_registers`] makes the trap
//! address boot's own trap entry, which touches no page table, and it stays so until boot's
//! last act, `leave`, makes it the stop in boot's first code page, just before boot jumps to
//! its own hart's kernel, whose routine writes its trap addresses itself, as every hart's
//! does. It ends in `at_entry::write_registers`, which writes the address it hands first and
//! then the one list of what every entry writes. Boot has no other trap entry: it runs no
//! entry and takes no edge.
//!
//! What a trap address must be a multiple of, `registers::TRAP_ADDRESS_MULTIPLE`, the code
//! carries to `boot.ld`, which places boot's trap entry by a number of its own and holds it
//! to this one.

use super::at_entry::write_registers;
use super::boot_trap::boot_trap_entry;
use sos_kernel::registers::TRAP_ADDRESS_MULTIPLE;

/// Writes the registers boot relies on, each whole: first the trap address,
/// at boot's own trap entry in direct mode, then the rest, by `write_registers`. It needs
/// no stack, so the first entry calls it before it sets one.
///
/// # Safety
///
/// Only at boot, from its first instructions past its first code page: `entry::boot_start`
/// alone calls it, from assembly.
///
/// SAFETY of the body: the function is naked, so it has no prologue and touches no stack;
/// its body is the assembly below. It puts boot's trap entry's address in `t0`, which the
/// C convention lets a callee change, and jumps to `write_registers`, which writes it to
/// `stvec` first and returns to this function's caller, as that function's `# Safety` asks.
/// `boot.ld` places that entry at a multiple of four and checks it against the number this
/// assembly carries, `registers::TRAP_ADDRESS_MULTIPLE`, so the address's two low bits, the
/// mode, are zero: direct. That number is an absolute symbol, and no instruction.
#[unsafe(naked)]
pub unsafe extern "C" fn boot_registers() {
    core::arch::naked_asm!(
        ".globl trap_address_multiple",
        ".set trap_address_multiple, {multiple}",
        "la t0, {entry}",
        "j {write}",
        entry = sym boot_trap_entry,
        write = sym write_registers,
        multiple = const TRAP_ADDRESS_MULTIPLE,
    )
}
