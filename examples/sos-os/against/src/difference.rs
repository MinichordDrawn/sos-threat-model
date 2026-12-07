//! A difference between the kernel and the simulator, said whole: when, the name, the bytes
//! on the machine and in the simulator, and what each says, decoded by the decoders of
//! `types` as the console decodes them. `records/briefs/79`, decided 3: a difference is a
//! finding of this program, and it is never passed over.
//!
//! A real thing, a piece of code or a page table, and a member's reference of one, are not
//! the same bytes on the machine and in the simulator, by design: on the machine each is
//! its whole run of pages, in the simulator eight bytes of its own. So each is held by how
//! it changed since the run's first reading, and a difference in one says every byte that
//! changed, where, from what and to what, on each side.

use crate::stopped::Halted;
use core::fmt;
use sos_console::{forms, said};
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;
use sos_parts::screen::row::Row;
use sos_types::Hart;

/// When a difference was seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// After a period, in its last slice.
    Period(u64),
    /// At a fault's place, before the fault was put in: the period and the slice the
    /// machine was stopped in.
    Place {
        /// The period.
        period: u64,
        /// The slice of the period.
        slice: u64,
    },
}

/// One byte that changed: where in the thing, what it was at the first reading, what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Changed {
    /// Which byte of the thing.
    pub at: usize,
    /// What it held at the run's first reading.
    pub was: u8,
    /// What it holds now.
    pub is: u8,
}

/// A difference between the kernel and the simulator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    /// A name that lies in one page whose bytes are not the simulator's.
    Bytes {
        /// When.
        at: At,
        /// The name.
        name: Name,
        /// Its bytes on the machine.
        machine: Vec<u8>,
        /// Its bytes in the simulator.
        simulator: Vec<u8>,
    },
    /// A real thing, or a reference of one, that did not change since the first reading
    /// as the simulator's did.
    Change {
        /// When.
        at: At,
        /// The name.
        name: Name,
        /// Every byte that changed on the machine.
        machine: Vec<Changed>,
        /// Every byte that changed in the simulator.
        simulator: Vec<Changed>,
    },
    /// A member's reference that is not its thing on the machine, byte for byte, at the
    /// run's first reading.
    Reference {
        /// When.
        at: At,
        /// The reference.
        name: Name,
        /// Every byte where it differs: `was` is the thing's, `is` the reference's.
        differ: Vec<Changed>,
    },
    /// A name of the program's that lies in one page whose bytes are not the simulator's
    /// (`records/briefs/135`, decided 9).
    ProgramBytes {
        /// When.
        at: At,
        /// The name.
        name: ProgramName,
        /// Its bytes on the machine.
        machine: Vec<u8>,
        /// Its bytes in the simulator.
        simulator: Vec<u8>,
    },
    /// A piece of the program's code or page table, or an OS member's reference of one, that
    /// did not change since the first reading as the simulator's did.
    ProgramChange {
        /// When.
        at: At,
        /// The name.
        name: ProgramName,
        /// Every byte that changed on the machine.
        machine: Vec<Changed>,
        /// Every byte that changed in the simulator.
        simulator: Vec<Changed>,
    },
    /// An OS member's reference of a program's thing that is not its thing on the machine,
    /// byte for byte, at the run's first reading.
    ProgramReference {
        /// When.
        at: At,
        /// The reference.
        name: ProgramName,
        /// Every byte where it differs: `was` is the thing's, `is` the reference's.
        differ: Vec<Changed>,
    },
    /// Bytes the machine sent where a period's rows were due that are no row: a byte more
    /// or fewer than a row's, a place the screen does not have, a cell that does not print,
    /// or bytes before the period's first row's code; or that it ended.
    Row {
        /// The period whose rows were due.
        due: u64,
        /// What it sent, every byte that does not print shown by its number; or that it
        /// ended.
        said: String,
    },
    /// Bytes the machine sent after boot's clear code and before the first row's code, which
    /// no boot and no kernel sends; or that boot sent no clear code before the first row.
    AfterBoot {
        /// What it sent there, every byte that does not print shown by its number.
        said: String,
    },
    /// The machine's end that is not the simulator's: no leaving after the rows of the send
    /// that asks the end, or an emulator that did not end by itself with success
    /// (`records/briefs/115`, decided 5).
    End {
        /// The last period.
        period: u64,
        /// What was not as the simulator's end has it.
        said: String,
    },
    /// Bytes the machine sent after the leaving of the last period's send, to the emulator's
    /// end: after it nothing is sent.
    AfterLast {
        /// The last period read.
        period: u64,
        /// What it sent that is no row, every byte that does not print shown by its number.
        said: String,
    },
    /// The rows the machine sent in a period that are not the rows the simulator sent in it,
    /// in order, each whole, at its place.
    Sent {
        /// The period.
        period: u64,
        /// The machine's rows.
        machine: Vec<Row>,
        /// The simulator's rows.
        simulator: Vec<Row>,
    },
    /// What two of a period's three input copies agreed on that is not the bytes the program
    /// typed next: a byte changed, added, left out between two taken or out of order
    /// (`records/briefs/123`, decided 1).
    Taken {
        /// The period.
        period: u64,
        /// What the copies agreed on.
        taken: Vec<u8>,
        /// How many bytes typed, from the first, the copies of earlier periods held.
        held: usize,
        /// How many bytes were typed in all, by then.
        typed: usize,
        /// The bytes typed next, after those held: sixteen at most, as many as a copy holds.
        next: Vec<u8>,
    },
    /// With nothing put in, a run that did not end by the key it typed: the last period's
    /// send asked no end (`records/briefs/123`, decided 2).
    NotByTheKey {
        /// The last period, whose send asked no end.
        period: u64,
        /// How many bytes typed the copies never held.
        never: usize,
        /// How many bytes were typed.
        typed: usize,
    },
    /// A run that ended by a key typed, the end key or a script's choosing `exit`, with
    /// bytes typed that the copies never held
    /// (`records/briefs/123`, decided 2 and 3).
    NeverHeld {
        /// The last period, whose send asked the end.
        period: u64,
        /// How many bytes typed the copies never held.
        never: usize,
        /// How many bytes were typed.
        typed: usize,
    },
    /// A hart that has stopped, where the simulator stops none: how, and for one stopped
    /// silent, its four registers and what they read back as (`records/briefs/101`, decided
    /// 5).
    Stopped {
        /// When.
        at: At,
        /// The hart.
        hart: Hart,
        /// How it stopped.
        how: Halted,
    },
}

impl fmt::Display for At {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            At::Period(period) => write!(out, "after period {period}"),
            At::Place { period, slice } => {
                write!(
                    out,
                    "at the fault's place in period {period}, slice {slice}"
                )
            }
        }
    }
}

impl fmt::Display for Halted {
    /// How a hart stopped, in one line: silent, with its four registers and what they read
    /// back as, and a panic's file where it was read; on no stack, at which stop; or at the
    /// stop of boot's first code page.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Halted::Silent { four, kept, file } => {
                let [number, first, second, third] = four;
                write!(
                    out,
                    "silent, its four registers {number:#x} {first:#x} {second:#x} {third:#x}"
                )?;
                match kept {
                    Some(kept) => write!(out, ", which read back as: {kept}")?,
                    None => write!(out, ", which hold no reason")?,
                }
                match file {
                    Some(file) => write!(out, "; the file is {file}"),
                    None => Ok(()),
                }
            }
            Halted::NoStack(part) => write!(out, "on no stack, at {part}"),
            Halted::BootPage => write!(
                out,
                "with translation off, at the stop of boot's first code page"
            ),
        }
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Difference::Stopped { at, hart, how } => {
                write!(out, "{at}, {hart:?} has stopped, {how}")
            }
            Difference::Bytes {
                at,
                name,
                machine,
                simulator,
            } => write!(
                out,
                "{at}, {}: on the machine {}, which says {}; in the simulator {}, which \
                 says {}",
                forms::name(*name),
                said::hex(machine),
                said::bytes(*name, machine),
                said::hex(simulator),
                said::bytes(*name, simulator)
            ),
            Difference::Change {
                at,
                name,
                machine,
                simulator,
            } => write!(
                out,
                "{at}, {}: changed since the first reading, on the machine {}; in the \
                 simulator {}",
                forms::name(*name),
                bytes(machine),
                bytes(simulator)
            ),
            Difference::Reference { at, name, differ } => {
                let each: Vec<String> = differ
                    .iter()
                    .map(|byte| {
                        format!(
                            "at byte {} the thing's {:02x}, the reference's {:02x}",
                            byte.at, byte.was, byte.is
                        )
                    })
                    .collect();
                write!(
                    out,
                    "{at}, {}: not its thing on the machine, {}",
                    forms::name(*name),
                    each.join(", ")
                )
            }
            Difference::ProgramBytes {
                at,
                name,
                machine,
                simulator,
            } => write!(
                out,
                "{at}, the program's {name:?}: on the machine {}; in the simulator {}",
                said::hex(machine),
                said::hex(simulator)
            ),
            Difference::ProgramChange {
                at,
                name,
                machine,
                simulator,
            } => write!(
                out,
                "{at}, the program's {name:?}: changed since the first reading, on the machine \
                 {}; in the simulator {}",
                bytes(machine),
                bytes(simulator)
            ),
            Difference::ProgramReference { at, name, differ } => {
                let each: Vec<String> = differ
                    .iter()
                    .map(|byte| {
                        format!(
                            "at byte {} the thing's {:02x}, the reference's {:02x}",
                            byte.at, byte.was, byte.is
                        )
                    })
                    .collect();
                write!(
                    out,
                    "{at}, the program's {name:?}: not its thing on the machine, {}",
                    each.join(", ")
                )
            }
            Difference::Row { due, said } => write!(
                out,
                "where period {due}'s rows were due, the machine sent no row: {said}"
            ),
            Difference::AfterBoot { said } => write!(
                out,
                "between boot's clear code and the first row, the machine sent what is no row: \
                 {said}"
            ),
            Difference::AfterLast { period, said } => write!(
                out,
                "after period {period}'s rows and the leaving, to the emulator's end, the \
                 machine sent: {said}"
            ),
            Difference::End { period, said } => {
                write!(out, "at the end, in period {period}: {said}")
            }
            Difference::Sent {
                period,
                machine,
                simulator,
            } => write!(
                out,
                "in period {period} the machine sent [{}] where the simulator sent [{}]",
                rows(machine),
                rows(simulator)
            ),
            Difference::Taken {
                period,
                taken,
                held,
                typed,
                next,
            } => write!(
                out,
                "in period {period}, the copies held {}, which are not the bytes typed next: of \
                 the {typed} typed, {held} were held before, and the next are {}",
                keys(taken),
                keys(next)
            ),
            Difference::NotByTheKey {
                period,
                never,
                typed,
            } => write!(
                out,
                "with nothing put in, period {period}'s send asked no end: the run did not end \
                 by the key it typed, and the copies never held {never} of the {typed} bytes \
                 typed"
            ),
            Difference::NeverHeld {
                period,
                never,
                typed,
            } => write!(
                out,
                "the run ended by a key typed in period {period}, and the copies never held \
                 {never} of the {typed} bytes typed"
            ),
        }
    }
}

/// Bytes typed or taken, each as two hex digits with nothing between, or that there are none.
fn keys(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "nothing".to_string();
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Rows, each by its place and its cells.
fn rows(rows: &[Row]) -> String {
    rows.iter()
        .map(said::row)
        .collect::<Vec<String>>()
        .join(" / ")
}

/// Every byte that changed, in words, or that none did.
fn bytes(changed: &[Changed]) -> String {
    if changed.is_empty() {
        return "nothing".to_string();
    }
    let each: Vec<String> = changed
        .iter()
        .map(|byte| format!("at byte {} {:02x} to {:02x}", byte.at, byte.was, byte.is))
        .collect();
    each.join(", ")
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_types::{Hart, Round};

    #[test]
    fn a_difference_of_bytes_says_when_the_name_and_both_sides_decoded() {
        let difference = Difference::Bytes {
            at: At::Period(3),
            name: Name::Round(Hart::H1),
            machine: Round::new(4).encode().to_vec(),
            simulator: Round::new(3).encode().to_vec(),
        };
        assert_eq!(
            difference.to_string(),
            "after period 3, round.h1: on the machine 0400000000000000, which says 4; \
             in the simulator 0300000000000000, which says 3"
        );
    }

    /// A hart of H1, H2 or H3 waiting at the read's place is said with that place, as one at
    /// the write's place is (`records/briefs/113`).
    #[test]
    fn a_hart_stopped_at_the_read_s_place_is_said_with_it() {
        use crate::stopped::Halted;
        use sos_kernel::first_page::Part;
        for (part, said) in [
            (Part::Line, "the call that writes a line"),
            (Part::Read, "the call that reads"),
        ] {
            let difference = Difference::Stopped {
                at: At::Period(4),
                hart: Hart::H2,
                how: Halted::NoStack(part),
            };
            assert_eq!(
                difference.to_string(),
                format!("after period 4, H2 has stopped, on no stack, at {said}")
            );
        }
    }

    #[test]
    fn a_difference_at_a_place_says_the_period_and_the_slice() {
        assert_eq!(
            At::Place {
                period: 2,
                slice: 4
            }
            .to_string(),
            "at the fault's place in period 2, slice 4"
        );
    }

    #[test]
    fn a_difference_of_change_says_every_byte_that_changed_on_each_side() {
        let difference = Difference::Change {
            at: At::Period(2),
            name: Name::Fixed(sos_parts::fixed::Fixed::all().nth(5).unwrap()),
            machine: vec![
                Changed {
                    at: 2,
                    was: 0x13,
                    is: 0x17,
                },
                Changed {
                    at: 4100,
                    was: 0,
                    is: 1,
                },
            ],
            simulator: vec![Changed {
                at: 2,
                was: 0x5a,
                is: 0x5e,
            }],
        };
        assert_eq!(
            difference.to_string(),
            "after period 2, fixed.5: changed since the first reading, on the machine at \
             byte 2 13 to 17, at byte 4100 00 to 01; in the simulator at byte 2 5a to 5e"
        );
    }

    #[test]
    fn a_reference_that_is_not_its_thing_says_where() {
        let difference = Difference::Reference {
            at: At::Period(1),
            name: Name::Reference {
                member: sos_types::Third::Two,
                of: sos_parts::fixed::Fixed::all().nth(3).unwrap(),
            },
            differ: vec![Changed {
                at: 7,
                was: 1,
                is: 0,
            }],
        };
        assert_eq!(
            difference.to_string(),
            "after period 1, ref.m2.3: not its thing on the machine, at byte 7 the \
             thing's 01, the reference's 00"
        );
    }

    #[test]
    fn bytes_that_are_no_row_say_what_was_sent() {
        let difference = Difference::Row {
            due: 7,
            said: "stopping\\x0d\\x0a".to_string(),
        };
        assert_eq!(
            difference.to_string(),
            "where period 7's rows were due, the machine sent no row: stopping\\x0d\\x0a"
        );
    }

    /// Bytes after the last period's rows say that period, the one read last, whole
    /// (`records/briefs/111-handback.md`, break 9); and bytes after boot's clear code say
    /// where they came.
    #[test]
    fn bytes_after_the_last_period_or_after_boot_say_where_whole() {
        let after_last = Difference::AfterLast {
            period: 6,
            said: "stopping\\x0d\\x0a".to_string(),
        };
        assert_eq!(
            after_last.to_string(),
            "after period 6's rows and the leaving, to the emulator's end, the machine sent: \
             stopping\\x0d\\x0a"
        );
        let end = Difference::End {
            period: 6,
            said: "the emulator did not end by itself with success".to_string(),
        };
        assert_eq!(
            end.to_string(),
            "at the end, in period 6: the emulator did not end by itself with success"
        );
        let after_boot = Difference::AfterBoot {
            said: "H0\\x0d\\x0a".to_string(),
        };
        assert_eq!(
            after_boot.to_string(),
            "between boot's clear code and the first row, the machine sent what is no row: \
             H0\\x0d\\x0a"
        );
    }

    #[test]
    fn rows_not_the_simulator_s_say_both_whole_each_by_its_place() {
        use sos_parts::screen::row::Place;
        let at = |place, text: &str| {
            let mut cells = [b' '; sos_parts::screen::COLUMNS];
            cells[..text.len()].copy_from_slice(text.as_bytes());
            Row::new(Place::new(place).unwrap(), &cells)
        };
        let difference = Difference::Sent {
            period: 3,
            machine: vec![at(0, "status a")],
            simulator: vec![at(0, "status b"), at(4, "value: c")],
        };
        assert_eq!(
            difference.to_string(),
            "in period 3 the machine sent [row 01: status a] where the simulator sent [row \
             01: status b / row 05: value: c]"
        );
    }
}
