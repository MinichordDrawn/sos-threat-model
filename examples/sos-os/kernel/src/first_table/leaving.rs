//! The seven words the way into user mode is handed, each a type of its own. `spaces.md`,
//! "Entering user mode": the kernel writes whole every register a user piece or the trap
//! back depends on, each time, from what it was handed. `records/briefs/65`, decided 3:
//! words that travel together are each a type of their own, made where its value is made
//! and laid in the register the first code page reads it from, so that two cannot be
//! changed over and compile.
//!
//! Each is made only here, from the one [`Admitted`] the second comparison gives, by the
//! method of its own name, which reads the register of that name of the `Registers` the
//! admission holds and nothing else. [`WayIn`] is the way into user mode as a hart's kernel
//! has it, each word in its place in the C convention: the first code page reads `satp` from
//! `a0`, the status from `a1`, what user mode may count from `a2`, what else it may turn on
//! from `a3`, where it begins from `a4`, its stack's top from `a5` and the hypervisor's
//! status from `a6` (`first_page`'s way in). Each type says its register, and a test holds
//! each to the page as designed and to its place in [`WayIn`]. Changed over, they do not
//! compile:
//!
//! ```compile_fail,E0308
//! use sos_kernel::first_table::leaving::WayIn;
//! use sos_kernel::first_table::Admitted;
//!
//! fn changed_over(admitted: &Admitted, way_in: WayIn) -> ! {
//!     way_in(
//!         admitted.satp(),
//!         admitted.status(),
//!         admitted.counteren(),
//!         admitted.envcfg(),
//!         admitted.stack_top(),
//!         admitted.begin_at(),
//!         admitted.hstatus(),
//!     )
//! }
//! ```
//!
//! and none is made but here:
//!
//! ```compile_fail,E0423
//! let begin_at = sos_kernel::first_table::leaving::BeginAt(0x1000);
//! ```
//!
//! Each is laid as a register's word alone, so a hart's kernel hands it in that register as
//! it handed the number: the first code page does not change.

use super::Admitted;
use crate::instruction::Register;

/// The way into user mode, as a hart's kernel has it: each word in the register the first
/// code page reads it from, `a0` to `a6` in this order. It never comes back: the piece's end
/// is a trap.
pub type WayIn = extern "C" fn(Satp, Status, Counteren, Envcfg, BeginAt, StackTop, Hstatus) -> !;

/// The user domain's page table's word, written to `satp` last of the registers.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Satp(u64);

/// The status, written whole to `sstatus`, which sends `sret` to user mode with interrupts
/// on there.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status(u64);

/// What user mode may count, written to `scounteren`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counteren(u64);

/// What else user mode may turn on, written to `senvcfg`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Envcfg(u64);

/// Where the piece begins, written to `sepc`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeginAt(u64);

/// The top of the user domain's stack, copied to the stack pointer.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackTop(u64);

/// The hypervisor's status, written to `hstatus` where the machine has it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hstatus(u64);

impl Satp {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A0;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl Status {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A1;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl Counteren {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A2;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl Envcfg {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A3;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl BeginAt {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A4;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl StackTop {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A5;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl Hstatus {
    /// The register the first code page reads it from.
    pub const REGISTER: Register = Register::A6;

    /// The word.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl Admitted {
    /// The user domain's page table's word.
    pub const fn satp(&self) -> Satp {
        Satp(self.registers.satp())
    }

    /// The status.
    pub const fn status(&self) -> Status {
        Status(self.registers.status())
    }

    /// What user mode may count.
    pub const fn counteren(&self) -> Counteren {
        Counteren(self.registers.counteren())
    }

    /// What else user mode may turn on.
    pub const fn envcfg(&self) -> Envcfg {
        Envcfg(self.registers.envcfg())
    }

    /// Where the piece begins.
    pub const fn begin_at(&self) -> BeginAt {
        BeginAt(self.registers.begin_at())
    }

    /// The top of the user domain's stack.
    pub const fn stack_top(&self) -> StackTop {
        StackTop(self.registers.stack_top())
    }

    /// The hypervisor's status.
    pub const fn hstatus(&self) -> Hstatus {
        Hstatus(self.registers.hstatus())
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
