//! What a trap is to the kernel, by why the hart was entered, from which mode, and, from
//! user mode, the counter and whether the timer has fired. `spaces.md`, "At a trap",
//! steps 2 to 4, 6 and 7, and "How a piece ends".
//!
//! From supervisor mode the timer's interrupt is the edge, and anything else stops the
//! hart. From user mode, an interrupt that is not the timer's stops the hart, as from
//! supervisor mode: none is open. Then the kernel reads the counter, and then
//! whether the timer has fired. Fired: the edge, whatever else the trap was. Not fired, a
//! call: the kernel's piece that follows the hart's user piece in the slice that reading
//! names, with that reading's period, a doing's copy, the program's copy in the first half
//! of its slice, or the hart's repair for the program after a member's step 4 and its
//! references (`records/briefs/135`); and otherwise the wait for the edge. Anything else:
//! the piece is ended, the machine does not stop, and the hart waits for the edge. The
//! reading and the flag are read only for a trap from user mode, so [`Origin`] holds them
//! only there. In which order they are read, and what each kind of trap leads to, is
//! `order`'s; [`Trap`] is what the machine wrote at the trap.
//!
//! Each hart's kernel asks it of its own hart: a call begins only a piece that is that
//! hart's own (`harts.md`, "One period, on four harts").

use crate::begin::{self, Begin};
use crate::cause::{CALL, INTERRUPT, TIMER_BIT, TIMER_CAUSE};
use crate::registers::SPP;
use sos_clock::Reading;
use sos_types::Hart;

/// What the machine writes at a trap, as the kernel reads it before anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trap {
    /// The status, as the machine wrote it at the trap: it holds the mode the trap came
    /// from. The trap entry reads it as its first instruction, before anything writes it.
    pub status: u64,
    /// Why the hart trapped, as `scause` holds it.
    pub cause: u64,
    /// The address it was at, as `sepc` holds it.
    pub at: u64,
    /// The value the machine gives with it, as `stval` holds it: a bad address or an
    /// instruction's bits, or zero.
    pub value: u64,
}

/// The mode the hart was in when it trapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Supervisor mode: the kernel's own.
    Supervisor,
    /// User mode.
    User,
}

impl Mode {
    /// The mode `sstatus`, as the hart holds it at a trap, says the trap came from.
    pub const fn before(sstatus: u64) -> Mode {
        if sstatus & SPP == SPP {
            Mode::Supervisor
        } else {
            Mode::User
        }
    }
}

/// Whether the timer has fired: its flag in `sip`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fired {
    /// The flag is up: the slice's edge has come.
    Yes,
    /// The flag is down.
    No,
}

impl Fired {
    /// Whether `sip`, as the hart holds it, says the timer has fired.
    pub const fn of(sip: u64) -> Fired {
        if sip & TIMER_BIT == TIMER_BIT {
            Fired::Yes
        } else {
            Fired::No
        }
    }
}

/// Where a trap came from, with what the kernel reads for a trap from user mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Supervisor mode.
    Supervisor,
    /// User mode, with the counter's reading, read first, and then the timer's flag.
    User {
        /// The counter, read at the trap: a reading, which only the read of the counter
        /// makes.
        reading: Reading,
        /// Whether the timer had fired, read after the counter.
        fired: Fired,
    },
}

/// What a trap is to the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// The edge: the timer's interrupt from supervisor mode, or anything from user mode
    /// once the timer has fired.
    Edge,
    /// A stop: an interrupt that is not the timer's, from either mode, or anything from
    /// supervisor mode but the timer's interrupt.
    Stop,
    /// A call from user mode, the timer not fired, where a kernel's piece follows the
    /// hart's user piece in the slice: that piece, with the reading's period.
    Next(Begin),
    /// A call from user mode, the timer not fired, where nothing follows the hart's user
    /// piece in the slice, or its half: nothing more runs there, and the hart waits for the
    /// edge.
    Wait,
    /// Anything else from user mode, the timer not fired: the piece is ended, the machine
    /// does not stop, and the hart waits for the edge.
    Ended,
}

/// What a trap with cause `cause`, as `scause` holds it, from `origin`, is to `hart`'s
/// kernel: a call begins only a piece that is `hart`'s.
pub fn taken(hart: Hart, cause: u64, origin: Origin) -> Taken {
    let timer = cause == TIMER_CAUSE;
    let another_interrupt = cause & INTERRUPT == INTERRUPT && !timer;
    match origin {
        Origin::Supervisor if timer => Taken::Edge,
        Origin::Supervisor => Taken::Stop,
        Origin::User { .. } if another_interrupt => Taken::Stop,
        Origin::User {
            fired: Fired::Yes, ..
        } => Taken::Edge,
        Origin::User {
            reading,
            fired: Fired::No,
        } if cause == CALL => begin::at_call(hart, reading).map_or(Taken::Wait, Taken::Next),
        Origin::User {
            fired: Fired::No, ..
        } => Taken::Ended,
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
    use sos_clock::{start_of, Reading, Slice, THIS_BUILD};
    use sos_period::program::{Call, ProgramPiece, ScopedPiece};
    use sos_period::{schedule, Entry, Piece};
    use sos_types::Tick;

    /// What `sstatus` held at a timer trap from supervisor mode, read on the emulator.
    const SEEN: u64 = 0x8000_0002_0000_6120;

    /// What `sstatus` held at every trap from user mode, read on the emulator.
    const SEEN_FROM_USER: u64 = 0x2_0000_0020;

    /// What `sip` held at a timer trap from user mode, read on the emulator.
    const SIP_FIRED: u64 = 0x20;

    /// Every exception's code the specification has room for: the ones it gives, the ones
    /// it reserves, and the ones it leaves to a machine's own use; and some above them,
    /// which are none of its codes, among them the call's code with a higher bit set.
    fn exceptions() -> impl Iterator<Item = u64> {
        (0..64).chain([64, CALL | 64, CALL | 1 << 32, (1 << 63) - 1])
    }

    /// Every interrupt that is not the timer's: every code the specification has room for
    /// up to the counter overflow interrupt and past it, and the largest cause.
    fn not_the_timer() -> impl Iterator<Item = u64> {
        (0..64)
            .filter(|code| *code != crate::cause::TIMER)
            .map(|code| INTERRUPT | code)
            .chain([u64::MAX])
    }

    /// A reading in every slice of periods that run and of period 0, the seventh among them,
    /// which once stopped the kernel: the first, a middle and the last of each.
    fn readings() -> impl Iterator<Item = u64> {
        [0, 1, 3, 6, 7].into_iter().flat_map(|period| {
            Slice::every().flat_map(move |slice| {
                let begins = start_of(Tick::new(period));
                let start = begins + THIS_BUILD.start(slice);
                let end = begins + THIS_BUILD.end(slice);
                [start, (start + end) / 2, end - 1]
            })
        })
    }

    /// A trap from user mode, at the counter's reading `count`, as the machine's read of
    /// the counter makes it.
    fn user(count: u64, fired: Fired) -> Origin {
        let reading = Reading::from_counter(count);
        Origin::User { reading, fired }
    }

    /// The kernel's piece a call `hart` makes at `reading` begins, in a period that runs,
    /// written out from `programs.md`, "A period, with a program", and the step table: in
    /// the work's slice, the fourth of the period, the copy of the doing of the one row the
    /// step table names `hart` for, side A's on H0 and side B's on H2; in the program's work,
    /// the fifth, on its step's hart, H2, the program's copy, where the call comes in the
    /// slice's first half; in a member's hart's repair slice, its kernel's repair for the
    /// program; and none anywhere else.
    fn begun_by_a_call(hart: Hart, reading: u64) -> Option<ScopedPiece> {
        let reading = Reading::from_counter(reading);
        let when = sos_clock::at(reading);
        if when.period.get() == 0 {
            return None;
        }
        match when.slice.get() {
            3 => schedule().find_map(|entry| match entry {
                Entry::Doing(doing) if doing.hart() == hart => {
                    Some(ScopedPiece::Kernel(Piece::Copy(doing)))
                }
                _ => None,
            }),
            4 if hart == Hart::H2 && sos_clock::in_first_half(reading) => {
                Some(ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf)))
            }
            k @ 11..=13 if usize::try_from(k - 10).unwrap() == hart.index() => {
                Some(ScopedPiece::Program(ProgramPiece::Repair(hart)))
            }
            _ => None,
        }
    }

    #[test]
    fn the_mode_is_the_bit_the_hart_sets_for_supervisor_mode() {
        assert_eq!(Mode::before(SEEN), Mode::Supervisor);
        assert_eq!(Mode::before(SEEN_FROM_USER), Mode::User);
        assert_eq!(Mode::before(SEEN & !SPP), Mode::User);
        assert_eq!(Mode::before(SPP), Mode::Supervisor);
        assert_eq!(Mode::before(0), Mode::User);
        assert_eq!(Mode::before(!SPP), Mode::User);
    }

    #[test]
    fn the_timer_has_fired_when_its_flag_is_up_whatever_else_is() {
        assert_eq!(Fired::of(SIP_FIRED), Fired::Yes);
        assert_eq!(Fired::of(u64::MAX), Fired::Yes);
        assert_eq!(Fired::of(0), Fired::No);
        assert_eq!(Fired::of(!SIP_FIRED), Fired::No);
        assert_eq!(TIMER_BIT, SIP_FIRED);
    }

    #[test]
    fn from_supervisor_mode_the_timer_s_interrupt_is_the_edge_and_anything_else_stops() {
        for hart in Hart::ALL {
            assert_eq!(taken(hart, TIMER_CAUSE, Origin::Supervisor), Taken::Edge);
        }
        assert_eq!(TIMER_CAUSE, 0x8000_0000_0000_0005);
        for cause in exceptions().chain(not_the_timer()) {
            for hart in Hart::ALL {
                let got = taken(hart, cause, Origin::Supervisor);
                assert_eq!(got, Taken::Stop, "{cause:#x}");
            }
        }
    }

    #[test]
    fn from_user_mode_an_interrupt_that_is_not_the_timer_s_stops_fired_or_not() {
        for cause in not_the_timer() {
            for fired in [Fired::Yes, Fired::No] {
                for reading in readings() {
                    let origin = user(reading, fired);
                    for hart in Hart::ALL {
                        let got = taken(hart, cause, origin);
                        assert_eq!(got, Taken::Stop, "{cause:#x} {origin:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn from_user_mode_once_the_timer_has_fired_any_exception_or_the_timer_is_the_edge() {
        for cause in exceptions().chain([TIMER_CAUSE]) {
            for reading in readings() {
                let origin = user(reading, Fired::Yes);
                for hart in Hart::ALL {
                    let got = taken(hart, cause, origin);
                    assert_eq!(got, Taken::Edge, "{cause:#x} {origin:?}");
                }
            }
        }
    }

    #[test]
    fn a_call_from_user_mode_begins_the_kernel_s_piece_after_its_user_piece_in_that_period() {
        let mut begun = 0;
        for reading in readings() {
            for hart in Hart::ALL {
                let got = taken(hart, CALL, user(reading, Fired::No));
                match begun_by_a_call(hart, reading) {
                    Some(piece) => {
                        let next = match got {
                            Taken::Next(begin) => Some(begin),
                            _ => None,
                        };
                        let begin = next.unwrap();
                        assert_eq!(begin.piece(), piece, "{reading}");
                        let period = sos_clock::at(Reading::from_counter(reading)).period;
                        assert_eq!(begin.period().map(|now| now.tick()), Some(period));
                        begun += 1;
                    }
                    None => assert_eq!(got, Taken::Wait, "{hart:?} {reading}"),
                }
            }
        }
        // Two doings' copies and three members' repairs for the program, three readings
        // each, and the program's copy at the first reading of its slice, in four periods
        // that run: the seventh runs as every other does (`records/briefs/115`, decided 2).
        assert_eq!(begun, (2 * 3 + 3 * 3 + 1) * 4);
    }

    #[test]
    fn anything_else_from_user_mode_with_the_timer_not_fired_ends_the_piece() {
        for cause in exceptions()
            .filter(|cause| *cause != CALL)
            .chain([TIMER_CAUSE])
        {
            for reading in readings() {
                let origin = user(reading, Fired::No);
                for hart in Hart::ALL {
                    let got = taken(hart, cause, origin);
                    assert_eq!(got, Taken::Ended, "{cause:#x} {origin:?}");
                }
            }
        }
        assert_eq!(CALL, 8, "a call from user mode");
    }
}
