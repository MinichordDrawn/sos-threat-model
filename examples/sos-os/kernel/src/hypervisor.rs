//! Whether the machine has the hypervisor's registers: one piece of data, said once.
//! `spaces.md`, "Entering user mode": the machine has registers of a hypervisor's, and one
//! bit of one of them lets user mode read and write past its own page table, so the kernel
//! writes that register itself and does not rest on the firmware for it.
//!
//! Where the machine has them, the way into user mode writes the hypervisor's status whole,
//! and every entry to the kernel writes which of a guest's interrupts are open. Where it has
//! none, none is written and nothing else changes: the machine's routines do not assemble
//! those writes, each of which would be an illegal instruction there.

/// Whether a machine has the hypervisor's registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hypervisor {
    /// It has them, and the kernel writes those it rests on.
    Present,
    /// It has none, and none is written.
    Absent,
}

/// The machine the kernel is built for: QEMU's `virt` machine, whose hart has the
/// hypervisor's extension, as the firmware's line of its instruction set says (`h`).
pub const MACHINE: Hypervisor = Hypervisor::Present;

impl Hypervisor {
    /// What the assembler's `.if` is given: 1 where the hypervisor's registers are written,
    /// and 0 where they are not.
    pub const fn assembled(self) -> u64 {
        match self {
            Hypervisor::Present => 1,
            Hypervisor::Absent => 0,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_machine_the_kernel_is_built_for_has_the_hypervisor_s_registers() {
        assert_eq!(MACHINE, Hypervisor::Present);
    }

    #[test]
    fn the_assembler_writes_them_where_the_machine_has_them_and_nowhere_else() {
        assert_eq!(Hypervisor::Present.assembled(), 1);
        assert_eq!(Hypervisor::Absent.assembled(), 0);
    }
}
