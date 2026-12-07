//! The firmware's numbers for the four calls a kernel makes of it: a line to the console,
//! the timer, the end of the run, and the read of what was typed. `design.md`, "What
//! nothing watches": boot and the kernels stand on the firmware, OpenSBI.
//! `records/briefs/63`, decided 3: every call of the firmware a kernel makes is a small
//! routine at a named place of its own in its first code page, which sets these numbers by
//! its own instructions; boot makes the first three with the same numbers, and its own
//! start of a hart besides. The read is H0's drain's alone (`records/briefs/113`): boot
//! makes none.
//!
//! Every call follows the RISC-V Supervisor Binary Interface: the extension's id in `a7`,
//! the function's in `a6`, the arguments from `a0`, and the firmware's error back in `a0`
//! and a value in `a1`. The firmware keeps every other register as it was. Each number is
//! said once here, so the routines a kernel's first code page holds, the page as designed
//! that the reader holds them to, and boot's own calls take them from one place.

use sos_pages::store::Unanswered;

/// The firmware's answer that a call was done.
pub const SUCCESS: u64 = 0;

/// The count a read of the debug console gave, from the firmware's answer, its `error` and
/// its `value`: the value, as the firmware gave it, where the call was done, more than
/// sixteen among them, which the drain refuses; and [`Unanswered`] where the firmware refused
/// it, whatever its value, or gave a value that is no count of this machine's. The drain's
/// way in on the machine gives what this gives (`records/briefs/113`).
pub fn read_count(error: u64, value: u64) -> Result<usize, Unanswered> {
    if error != SUCCESS {
        return Err(Unanswered);
    }
    usize::try_from(value).map_err(|_| Unanswered)
}

/// The debug console extension, "DBCN".
pub const DEBUG_CONSOLE: u64 = 0x4442_434E;

/// The debug console's function that writes a run of bytes from memory: the length in `a0`,
/// the low word of the address in `a1`, its high word in `a2`.
pub const WRITE: u64 = 0;

/// The debug console's function that reads typed bytes into memory: how many it may write
/// in `a0`, the low word of the address in `a1`, its high word in `a2`. Its value back is how
/// many it wrote, from the first byte; it waits for nothing, and with nothing typed writes
/// nothing and gives 0 (`records/briefs/93-handback.md`, try 1).
pub const READ: u64 = 1;

/// The high word of the address a line, or the place a read writes into, is handed at:
/// zero. On a machine whose words are 64 bits the low word holds the whole address, so each
/// routine writes the high word zero itself and the code that calls it hands no high word.
pub const HIGH_WORD: u64 = 0;

/// The time extension, "TIME".
pub const TIME: u64 = 0x5449_4D45;

/// The time extension's function that sets the timer: the reading in `a0`.
pub const SET_TIMER: u64 = 0;

/// The system reset extension, "SRST".
pub const SYSTEM_RESET: u64 = 0x5352_5354;

/// The system reset extension's one function, which resets the system: its type in `a0`,
/// its reason in `a1`.
pub const RESET: u64 = 0;

/// The type of reset that shuts the machine down.
pub const SHUTDOWN: u64 = 0;

/// The reason given for the reset: none.
pub const NO_REASON: u64 = 0;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    //! Each number written out from the RISC-V Supervisor Binary Interface as remembered:
    //! each extension's id is its name's four letters, as ASCII, first letter highest.

    use super::*;

    /// The id of an extension named by four letters.
    fn id(name: &[u8; 4]) -> u64 {
        u64::from(u32::from_be_bytes(*name))
    }

    #[test]
    fn each_extension_s_id_is_its_name_s_four_letters() {
        assert_eq!(DEBUG_CONSOLE, id(b"DBCN"));
        assert_eq!(TIME, id(b"TIME"));
        assert_eq!(SYSTEM_RESET, id(b"SRST"));
    }

    /// The debug console's function that reads is its second: 1, after the write's 0.
    #[test]
    fn the_debug_console_s_read_is_its_second_function() {
        assert_eq!(READ, 1);
        assert_eq!(READ, WRITE + 1);
    }

    /// A read's answer is the count the firmware gave where the call was done, as it gave
    /// it, more than sixteen among them, which the drain refuses; and no count where the
    /// firmware refused the call, by any error, whatever its value.
    #[test]
    fn a_read_s_answer_is_its_count_where_the_call_was_done_and_none_where_it_was_refused() {
        for value in [0, 1, 15, 16, 17, 33, u64::MAX] {
            assert_eq!(
                read_count(SUCCESS, value),
                Ok(usize::try_from(value).unwrap())
            );
        }
        // The interface's errors: failed, not supported, an invalid parameter, denied, an
        // invalid address; and an error it does not name.
        for error in [-1_i64, -2, -3, -4, -5, 1, i64::MIN] {
            for value in [0, 5, 16] {
                assert_eq!(
                    read_count(error.cast_unsigned(), value),
                    Err(Unanswered),
                    "{error}"
                );
            }
        }
    }

    #[test]
    fn each_function_type_and_reason_is_the_first_and_a_call_done_is_zero() {
        assert_eq!(
            (SUCCESS, WRITE, HIGH_WORD, SET_TIMER, RESET, SHUTDOWN, NO_REASON),
            (0, 0, 0, 0, 0, 0, 0)
        );
    }
}
