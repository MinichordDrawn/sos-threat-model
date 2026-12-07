//! What the firmware's answer means when it is asked to start a hart. `harts.md`, "The
//! harts": the firmware starts one hart in the kernel and holds the others stopped, and boot
//! asks it to start the other three.
//!
//! The ask is the RISC-V Supervisor Binary Interface's call to start a hart, of its hart
//! state management extension. The firmware answers in `a0` with one of the interface's
//! error codes, a negative number as a word. [`Answer::of`] names each by the interface's
//! own name for its code, and [`Answer::started`] says whether the hart will begin: only
//! the one answer that the call was done says so. Every other answer, and a code the
//! interface does not give for this call, is a start refused.

/// What the firmware answered when asked to start a hart, each named as the interface
/// names its code. What the interface says each means for a start is from the interface
/// as remembered, not read in this tree; what the firmware was seen to give is said where
/// it was seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// `SBI_SUCCESS`: the call was done, and the firmware will start the hart at the
    /// address it was given.
    Success,
    /// `SBI_ERR_ALREADY_AVAILABLE`: the hart is started already. Seen when the booting
    /// hart asked for itself, and when a hart was asked for a third time.
    AlreadyAvailable,
    /// `SBI_ERR_INVALID_PARAM`: a parameter is not one the call takes; for a start, the
    /// hart's number is not one of a hart that can be started. Seen for a number no hart
    /// has, and for a hart already asked for and still on its way to starting, which the
    /// firmware counts as a hart that cannot be started now.
    InvalidParam,
    /// `SBI_ERR_INVALID_ADDRESS`: the address to start the hart at is not one supervisor
    /// mode may run from. Never seen.
    InvalidAddress,
    /// `SBI_ERR_FAILED`: the call failed, for a reason the firmware does not give.
    Failed,
    /// A code the interface does not give for this call, as a signed number.
    Other(i64),
}

/// The interface's code that a call was done.
const SUCCESS: i64 = 0;
/// The interface's code that a call failed for a reason it does not give.
const ERR_FAILED: i64 = -1;
/// The interface's code that a parameter was not one the call takes.
const ERR_INVALID_PARAM: i64 = -3;
/// The interface's code that an address was not one the caller may use.
const ERR_INVALID_ADDRESS: i64 = -5;
/// The interface's code that what was asked for is there already.
const ERR_ALREADY_AVAILABLE: i64 = -6;

impl Answer {
    /// What the firmware's code `error`, the word it gave back in `a0`, is.
    pub fn of(error: u64) -> Answer {
        match error.cast_signed() {
            SUCCESS => Answer::Success,
            ERR_ALREADY_AVAILABLE => Answer::AlreadyAvailable,
            ERR_INVALID_PARAM => Answer::InvalidParam,
            ERR_INVALID_ADDRESS => Answer::InvalidAddress,
            ERR_FAILED => Answer::Failed,
            other => Answer::Other(other),
        }
    }

    /// Whether the hart will begin: only if the call was done. Every other answer is a
    /// start refused.
    pub fn started(self) -> bool {
        self == Answer::Success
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

    /// A negative code as the word the firmware leaves in `a0`.
    fn word(code: i64) -> u64 {
        code.cast_unsigned()
    }

    #[test]
    fn each_code_the_interface_gives_for_a_start_means_what_it_says() {
        for (code, answer) in [
            (0, Answer::Success),
            (-1, Answer::Failed),
            (-3, Answer::InvalidParam),
            (-5, Answer::InvalidAddress),
            (-6, Answer::AlreadyAvailable),
        ] {
            assert_eq!(Answer::of(word(code)), answer, "{code}");
        }
    }

    #[test]
    fn each_answer_is_named_as_the_interface_names_its_code() {
        use crate::text::Text;
        use core::fmt::Write;
        for (code, name) in [
            (0, "Success"),
            (-1, "Failed"),
            (-3, "InvalidParam"),
            (-5, "InvalidAddress"),
            (-6, "AlreadyAvailable"),
        ] {
            let mut text = Text::new();
            write!(text, "{:?}", Answer::of(word(code))).unwrap();
            assert_eq!(text.as_str(), name, "{code}");
        }
    }

    #[test]
    fn a_code_the_interface_does_not_give_for_a_start_is_kept_as_it_is() {
        for code in [-2, -4, -7, -8, -9, -10, -14, -15, 1, 2, i64::MIN, i64::MAX] {
            assert_eq!(Answer::of(word(code)), Answer::Other(code), "{code}");
        }
    }

    #[test]
    fn only_a_call_that_was_done_starts_the_hart() {
        assert!(Answer::of(0).started());
        for code in [-1, -2, -3, -4, -5, -6, -7, 1, i64::MIN] {
            assert!(!Answer::of(word(code)).started(), "{code}");
        }
    }
}
