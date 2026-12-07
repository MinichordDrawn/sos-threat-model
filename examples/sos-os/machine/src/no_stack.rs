//! A stop on no stack, as assembly, written once. `harts.md`, "The harts", how a hart
//! begins: a stop on no stack prints nothing; it closes every interrupt and waits for
//! ever.
//!
//! Each hart's kernel uses it, whose routine stops a hart this way at each of its stops, and
//! whose every entry, and every stop, makes such a stop its hart's trap address until the
//! timer is opened. Boot does not: the stop where a trap in a hart's routine before its
//! table's word is written comes is boot's first code page's own, the library's
//! `boot_page`, which does the same in bytes of its own. The macro `no_stack_stop!`
//! is the stop's text, for a naked function's assembly: it clears the status's interrupt
//! bit, writes zero to the register of open interrupts and, where the machine has the
//! hypervisor's registers, to a guest's, and waits for ever at `wfi`. It loads, stores and
//! calls nothing, and no instruction of it can fault. It uses the local label `1`, and the
//! caller's operands `interrupts`, the status's interrupt bit, and `hypervisor`, whether
//! the machine has the hypervisor's registers. A program names it from the library's top,
//! `sos_machine::no_stack_stop`, where every exported macro lies.

/// The text of a stop on no stack, for a naked function's assembly: every interrupt closed,
/// then `wfi` for ever. It uses the caller's operands `interrupts` and `hypervisor`.
#[macro_export]
macro_rules! no_stack_stop {
    () => {
        concat!(
            "csrci sstatus, {interrupts}\n",
            "csrw sie, zero\n",
            ".if {hypervisor}\n",
            "csrw hie, zero\n",
            ".endif\n",
            "1:\n",
            "wfi\n",
            "j 1b\n",
        )
    };
}
