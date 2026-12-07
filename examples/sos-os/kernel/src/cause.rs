//! A trap's cause: the codes the kernel sorts a trap by, and every cause's name for the
//! line it stops with. `spaces.md`, "At a trap", step 3, and "Once in a period": a fault of
//! the machine in the kernel's own domain stops the machine.
//!
//! The names and codes are the RISC-V privileged specification's, for the supervisor's
//! cause register: its top bit says an interrupt, and the rest is the code. The codes the
//! kernel sorts by, and those of the interrupts, have names here; [`named`] is the
//! specification's table of exceptions, code by code, and a code in it is its row's own.
//! A breakpoint, and a fault of an address, a misaligned one, an access fault or a page
//! fault, gives the address it faulted on as the value that comes with it; the line calls
//! that value the address. The tests hold the whole table to the specification, written
//! down there and not taken from here.

/// The top bit of the cause, which says the trap is an interrupt.
pub const INTERRUPT: u64 = 1 << 63;

/// The supervisor timer interrupt's code. Its bit in the register of the interrupts that
/// are open and its cause are both made from it, so the two cannot name different
/// interrupts.
pub const TIMER: u64 = 5;

/// The cause of the timer's interrupt: the top bit, which says it is an interrupt, and the
/// timer's code.
pub const TIMER_CAUSE: u64 = INTERRUPT | TIMER;

/// The timer's bit in the register of the interrupts that are open, `sie`, and in the
/// register of those that wait, `sip`: the bit of its code.
pub const TIMER_BIT: u64 = 1 << TIMER;

/// The cause of a call from user mode, `ecall`: the one call a user piece can make.
pub const CALL: u64 = 8;

/// The cause of a fetch of a page the table does not map to run: the fault a hart's
/// routine takes on the instruction after it writes its own table's word.
pub const FETCH_PAGE_FAULT: u64 = 12;

/// The supervisor software interrupt's code.
const SOFTWARE: u64 = 1;

/// The supervisor external interrupt's code.
const EXTERNAL: u64 = 9;

/// The counter overflow interrupt's code.
const COUNTER_OVERFLOW: u64 = 13;

/// The cause of the supervisor software interrupt.
const SOFTWARE_CAUSE: u64 = INTERRUPT | SOFTWARE;

/// The cause of the supervisor external interrupt.
const EXTERNAL_CAUSE: u64 = INTERRUPT | EXTERNAL;

/// The cause of the counter overflow interrupt.
const COUNTER_OVERFLOW_CAUSE: u64 = INTERRUPT | COUNTER_OVERFLOW;

/// A trap's cause, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    /// Its name.
    pub name: &'static str,
    /// Whether the value that comes with it is the address it faulted on.
    pub on_address: bool,
}

/// The cause `code` names, or `None` for a code the specification gives no cause to.
pub const fn named(code: u64) -> Option<Cause> {
    let (name, on_address) = match code {
        0 => ("an instruction address misaligned", true),
        1 => ("an instruction access fault", true),
        2 => ("an illegal instruction", false),
        3 => ("a breakpoint", true),
        4 => ("a load address misaligned", true),
        5 => ("a load access fault", true),
        6 => ("a store address misaligned", true),
        7 => ("a store access fault", true),
        CALL => ("a call from user mode", false),
        9 => ("a call from supervisor mode", false),
        FETCH_PAGE_FAULT => ("an instruction page fault", true),
        13 => ("a load page fault", true),
        15 => ("a store page fault", true),
        18 => ("a software check", false),
        19 => ("a hardware error", false),
        SOFTWARE_CAUSE => ("the supervisor software interrupt", false),
        TIMER_CAUSE => ("the supervisor timer interrupt", false),
        EXTERNAL_CAUSE => ("the supervisor external interrupt", false),
        COUNTER_OVERFLOW_CAUSE => ("the counter overflow interrupt", false),
        _ => return None,
    };
    Some(Cause { name, on_address })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// The supervisor's causes as the RISC-V privileged specification gives them, written
    /// down here and not taken from the code: the code, the name, and whether `stval` holds
    /// an address with it. The specification writes the faulting virtual address for a
    /// breakpoint and for every misaligned address, access fault and page fault; for an
    /// illegal instruction its bits, for a software check a code, and nothing for the rest.
    const SPECIFICATION: [(u64, &str, bool); 19] = [
        (0, "an instruction address misaligned", true),
        (1, "an instruction access fault", true),
        (2, "an illegal instruction", false),
        (3, "a breakpoint", true),
        (4, "a load address misaligned", true),
        (5, "a load access fault", true),
        (6, "a store address misaligned", true),
        (7, "a store access fault", true),
        (8, "a call from user mode", false),
        (9, "a call from supervisor mode", false),
        (12, "an instruction page fault", true),
        (13, "a load page fault", true),
        (15, "a store page fault", true),
        (18, "a software check", false),
        (19, "a hardware error", false),
        (1 << 63 | 1, "the supervisor software interrupt", false),
        (1 << 63 | 5, "the supervisor timer interrupt", false),
        (1 << 63 | 9, "the supervisor external interrupt", false),
        (1 << 63 | 13, "the counter overflow interrupt", false),
    ];

    /// The cause the specification gives `code`, or `None`.
    fn specified(code: u64) -> Option<Cause> {
        SPECIFICATION
            .iter()
            .find(|(each, _, _)| *each == code)
            .map(|(_, name, on_address)| Cause {
                name,
                on_address: *on_address,
            })
    }

    #[test]
    fn every_code_is_named_as_the_specification_names_it_and_no_other() {
        // Every exception code a cause register can hold below the first reserved for
        // later standards, and the same of interrupts, and the far ends.
        let exceptions = 0..64;
        let interrupts = (0..64).map(|code| 1 << 63 | code);
        let ends = [64, 1 << 62, (1 << 63) - 1, 1 << 63 | 64, u64::MAX];
        for code in exceptions.chain(interrupts).chain(ends) {
            assert_eq!(named(code), specified(code), "{code:#x}");
        }
    }

    #[test]
    fn the_timer_s_cause_is_the_specification_s() {
        assert_eq!((INTERRUPT, TIMER, TIMER_CAUSE), (1 << 63, 5, 1 << 63 | 5));
    }

    #[test]
    fn each_other_interrupt_s_code_is_the_specification_s() {
        assert_eq!((SOFTWARE, EXTERNAL, COUNTER_OVERFLOW), (1, 9, 13));
        for (cause, name) in [
            (SOFTWARE_CAUSE, "the supervisor software interrupt"),
            (EXTERNAL_CAUSE, "the supervisor external interrupt"),
            (COUNTER_OVERFLOW_CAUSE, "the counter overflow interrupt"),
        ] {
            assert_eq!(specified(cause).map(|cause| cause.name), Some(name));
        }
    }
}
