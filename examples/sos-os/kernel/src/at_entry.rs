//! What every entry to the kernel writes to the hart's registers, each whole: at boot's
//! start, at the trap entry, and in the routine between two pieces. `design.md`, "What
//! nothing watches": the hart's registers are checked by nothing, so the kernel sets the
//! ones it relies on again at every entry and reads none of them back. `spaces.md`, "A
//! piece runs in one domain, to its end, and nothing is kept": a piece begins with no
//! register that means anything.
//!
//! The values are worked out here, by plain functions of the names in `registers`, and the
//! machine's routines only write them. The hypervisor's register among them is written only
//! where `hypervisor::MACHINE` says the machine has it. Each is written whole, not one bit
//! into what was there, so nothing a piece, a fault or the firmware left in a register is
//! handed on.

use crate::cause::TIMER_BIT;
use crate::registers::UXL_64;

/// The status every entry to the kernel writes, whole: interrupts off, and nothing to
/// turn on at `sret`; floating point and vectors off; no leave for the supervisor to touch
/// user mode's pages, or to read as data what may only be run; and user mode 64 bits wide,
/// which is what the machine needs to stay in 64 bits. Every other bit is clear.
///
/// With floating point off no instruction can read or write the floating-point registers
/// or `fcsr`, in either mode: each traps as an illegal instruction. So what a piece left in
/// them reaches nothing, and they are not cleared.
pub const fn status() -> u64 {
    UXL_64
}

/// What the register of the interrupts that are open, `sie`, is written with: the timer's
/// bit, and no other. Its bit is made from the code the kernel's trap takes as the timer's
/// cause, and is the one it reads in `sip` for whether the timer has fired.
pub const OPEN: u64 = TIMER_BIT;

/// What the hypervisor's register of the interrupts that are open, `hie`, is written with,
/// where the machine has it: none. Those are a guest's interrupts and the guest external
/// interrupt, which the supervisor takes as its own, from either mode, only where their bit
/// here is set. With none set, which of them are given to a guest, which wait, and which
/// guest external interrupts are on cannot open any of them.
pub const GUEST_OPEN: u64 = 0;

/// What the supervisor's scratch register, `sscratch`, is written with: zero. The kernel
/// keeps nothing in it.
pub const SCRATCH: u64 = 0;

/// What the register of the interrupts that wait, `sip`, is written with: every flag the
/// supervisor may take down, down. The rest of it the supervisor cannot write: the timer's
/// flag goes down only when the timer is set, and the external interrupt's is the
/// machine's.
pub const PENDING: u64 = 0;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::registers::*;

    /// Every bit of `sstatus` that `registers` names.
    const NAMED: u64 = SIE | SPIE | UBE | SPP | VS | FS | XS | SUM | MXR | SPELP | SDT | UXL | SD;

    #[test]
    fn the_status_has_interrupts_off_and_nothing_to_turn_on_at_sret() {
        assert_eq!(status() & SIE, 0, "interrupts off");
        assert_eq!(status() & SPIE, 0, "nothing turned on at sret");
    }

    #[test]
    fn the_status_has_floating_point_and_vectors_off() {
        assert_eq!(status() & FS, 0, "floating point off");
        assert_eq!(status() & VS, 0, "vectors off");
        assert_eq!(status() & XS, 0, "no other unit");
        assert_eq!(status() & SD, 0, "nothing dirty");
    }

    #[test]
    fn the_status_gives_the_supervisor_no_leave_to_touch_user_pages_or_read_what_may_only_be_run() {
        assert_eq!(status() & SUM, 0, "no leave to touch user pages");
        assert_eq!(status() & MXR, 0, "no leave to read what may only be run");
    }

    #[test]
    fn the_status_keeps_user_mode_64_bits_wide_and_has_no_other_bit() {
        assert_eq!(status() & UXL, UXL_64, "64 bits");
        assert_eq!(status() & (UBE | SPP | SPELP | SDT), 0);
        assert_eq!(status() & !NAMED, 0, "a bit no name gives");
        assert_eq!(status(), UXL_64, "no other bit");
        assert_eq!(status(), 0x2_0000_0000);
    }

    #[test]
    fn the_status_a_user_piece_is_entered_with_differs_only_in_interrupts_on_there() {
        assert_eq!(crate::way_in::status(), status() | SPIE);
    }

    #[test]
    fn the_timer_alone_is_open() {
        assert_eq!(OPEN, TIMER_BIT);
        assert_eq!(OPEN.count_ones(), 1);
        assert_eq!(OPEN & (SSIP | LCOFIP), 0);
    }

    #[test]
    fn no_interrupt_of_a_guest_s_is_open() {
        assert_eq!(GUEST_OPEN & (VSSIE | VSTIE | VSEIE | SGEIE), 0);
        assert_eq!(GUEST_OPEN, 0);
    }

    #[test]
    fn the_scratch_register_holds_nothing_and_every_flag_the_supervisor_may_take_down_is_down() {
        assert_eq!(SCRATCH, 0);
        assert_eq!(PENDING & (SSIP | LCOFIP), 0);
        assert_eq!(PENDING, 0);
    }
}
