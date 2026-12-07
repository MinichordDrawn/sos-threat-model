//! The silent stop, as assembly, written once: the routine every stop a kernel's own code
//! makes on its stack ends in. `edge.md`, "The device, and its hart": a hart that stops sends
//! nothing; every stop a kernel's own code makes on its stack ends in one routine, in
//! assembly, that loads four registers named once and waits for ever.
//!
//! The macro `silent_stop!` is a naked function's whole body: it copies the four words the
//! routine is handed, in `a0` to `a3`, the C convention's first four registers, each into its
//! own of the four registers `sos_kernel::silent::REGISTERS` names; then closes every
//! interrupt and waits for ever, as a stop on no stack does, by `no_stack_stop!`. The four are
//! named there once, and this module takes their numbers as the assembler's `x` names
//! them, so the routine's text names none of them itself: the design of the first code page,
//! `sos_kernel::first_page`, and the tool beside the machine take them from the same place.
//! It loads, stores and calls nothing, and no instruction of it can fault. Each hart's kernel
//! lays it at `hart_layout::SILENT` in its first code page, which boot's build and boot read
//! as designed. A program names it from the library's top, `sos_machine::silent_stop`, where
//! every exported macro lies.

use sos_kernel::silent::REGISTERS;
use sos_kernel::{hypervisor, registers};

/// The register the routine leaves the number in, by its number: `silent::REGISTERS`' first.
pub const NUMBER: u64 = REGISTERS[0].number();

/// The register the routine leaves the first word in, by its number.
pub const FIRST: u64 = REGISTERS[1].number();

/// The register the routine leaves the second word in, by its number.
pub const SECOND: u64 = REGISTERS[2].number();

/// The register the routine leaves the third word in, by its number.
pub const THIRD: u64 = REGISTERS[3].number();

/// The status's bit that opens interrupts, which the routine clears: `registers::SIE`.
pub const INTERRUPTS: u64 = registers::SIE;

/// Whether the machine has the hypervisor's registers, as the assembler's `.if` takes it:
/// `hypervisor::MACHINE`.
pub const HYPERVISOR: u64 = hypervisor::MACHINE.assembled();

/// A naked function's body: the silent stop. It copies `a0`, `a1`, `a2` and `a3` into the
/// four registers `sos_kernel::silent::REGISTERS` names, in that order; then closes every
/// interrupt and waits for ever. It is assembled with no compressed instruction and nothing
/// the linker may shorten.
#[macro_export]
macro_rules! silent_stop {
    () => {
        core::arch::naked_asm!(
            ".option push",
            ".option norvc",
            ".option norelax",
            "mv x{number}, a0",
            "mv x{first}, a1",
            "mv x{second}, a2",
            "mv x{third}, a3",
            $crate::no_stack_stop!(),
            ".option pop",
            number = const $crate::silent::NUMBER,
            first = const $crate::silent::FIRST,
            second = const $crate::silent::SECOND,
            third = const $crate::silent::THIRD,
            interrupts = const $crate::silent::INTERRUPTS,
            hypervisor = const $crate::silent::HYPERVISOR,
        )
    };
}
