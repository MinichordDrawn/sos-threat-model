//! The holding of one reading of the machine to the simulator's state at the same moment,
//! name by name. `records/briefs/79`, decided 2: every part's every instance and slot,
//! every label, the four round numbers, every stage and its period, every answer and every
//! vote equal byte for byte at its length; and a fixed thing and a reference of one, which
//! are not the same bytes in the two by design, held by what can be held.
//!
//! A name that lies in one page is as long on the machine as in the simulator, and is held
//! byte for byte. A real thing, and each member's reference of one, is held by its change:
//! every byte of it that changed on the machine since the run's first reading, against
//! every byte of its eight in the simulator that changed since the same moment. The two
//! changes must be at the same places with the same bits turned over, and nothing else of
//! the run may change. And at the first reading every reference must be its thing
//! on the machine, byte for byte, as boot copies it; so after it, a reference equals its
//! thing exactly where the simulator's does.
//!
//! The holding gives back every difference, never the first alone.

use crate::difference::{At, Changed, Difference};
use crate::memory::Memory;
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;
use sos_sim::Machine;

/// A reading of the machine and the simulator at the same moment, with the run's first
/// reading of each, which a real thing's change is counted from.
#[derive(Clone, Copy, Debug)]
pub struct Beside<'a> {
    /// The machine, now.
    pub machine: &'a Memory,
    /// The machine at the run's first reading.
    pub machine_first: &'a Memory,
    /// The simulator, now.
    pub simulator: &'a Machine,
    /// The simulator at the moment of the machine's first reading.
    pub simulator_first: &'a Machine,
}

/// Every difference between the machine and the simulator at `at`: the kernel's scope's
/// names, and the program's (`records/briefs/135`, decided 9).
pub fn hold(at: At, beside: Beside<'_>) -> Vec<Difference> {
    let mut all = hold_kernel_s(at, beside);
    all.extend(hold_program_s(at, beside));
    all
}

/// Every difference of the program's names at `at`, held as the kernel's scope's are: a
/// name in one page byte for byte, and a piece's code or page table, and an OS member's
/// reference of one, by its change since the run's first reading.
fn hold_program_s(at: At, beside: Beside<'_>) -> Vec<Difference> {
    ProgramName::all()
        .filter_map(|name| {
            let machine = beside.machine.get_program(name);
            let simulator = beside.simulator.read_program(name).unwrap_or_default();
            if !name.is_large() {
                return (machine != simulator).then(|| Difference::ProgramBytes {
                    at,
                    name,
                    machine: machine.to_vec(),
                    simulator: simulator.to_vec(),
                });
            }
            let on_machine = changed(beside.machine_first.get_program(name), machine);
            let in_simulator = changed(
                beside
                    .simulator_first
                    .read_program(name)
                    .unwrap_or_default(),
                simulator,
            );
            (turns(&on_machine) != turns(&in_simulator)).then_some(Difference::ProgramChange {
                at,
                name,
                machine: on_machine,
                simulator: in_simulator,
            })
        })
        .collect()
}

/// Every difference of the kernel's scope's names at `at`.
fn hold_kernel_s(at: At, beside: Beside<'_>) -> Vec<Difference> {
    Name::all()
        .filter_map(|name| {
            let machine = beside.machine.get(name);
            let simulator = beside.simulator.read(name).unwrap_or_default();
            if name.real().is_none() {
                return (machine != simulator).then(|| Difference::Bytes {
                    at,
                    name,
                    machine: machine.to_vec(),
                    simulator: simulator.to_vec(),
                });
            }
            let on_machine = changed(beside.machine_first.get(name), machine);
            let in_simulator = changed(
                beside.simulator_first.read(name).unwrap_or_default(),
                simulator,
            );
            (turns(&on_machine) != turns(&in_simulator)).then_some(Difference::Change {
                at,
                name,
                machine: on_machine,
                simulator: in_simulator,
            })
        })
        .collect()
}

/// Every reference on the machine that is not its thing there, byte for byte, the kernel's
/// scope's and the OS members' of the program's things: held at the run's first reading.
pub fn references(at: At, first: &Memory) -> Vec<Difference> {
    let kernel_s = Name::all().filter_map(|name| {
        let Name::Reference { of, .. } = name else {
            return None;
        };
        let differ = changed(first.get(Name::Fixed(of)), first.get(name));
        (!differ.is_empty()).then_some(Difference::Reference { at, name, differ })
    });
    let program_s = ProgramName::all().filter_map(|name| {
        let ProgramName::Reference { of, .. } = name else {
            return None;
        };
        let differ = changed(
            first.get_program(ProgramName::Fixed(of)),
            first.get_program(name),
        );
        (!differ.is_empty()).then_some(Difference::ProgramReference { at, name, differ })
    });
    kernel_s.chain(program_s).collect()
}

/// Where each byte changed and the bits it turned: what two changes of different bytes are
/// held by, since a real thing's bytes on the machine are not its bytes in the simulator.
fn turns(changed: &[Changed]) -> Vec<(usize, u8)> {
    changed
        .iter()
        .map(|byte| (byte.at, byte.was ^ byte.is))
        .collect()
}

/// Every byte where `now` differs from `was`, in order. Bytes past the shorter of the two
/// are compared with a zero, so a length that differs is never passed over; on the machine
/// both are one name's whole run, and in the simulator both its eight bytes.
fn changed(was: &[u8], now: &[u8]) -> Vec<Changed> {
    if was == now {
        return Vec::new();
    }
    let length = was.len().max(now.len());
    (0..length)
        .filter_map(|at| {
            let was = was.get(at).copied().unwrap_or(0);
            let is = now.get(at).copied().unwrap_or(0);
            (was != is).then_some(Changed { at, was, is })
        })
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::double::Double;
    use crate::emulator::Emulator;
    use sos_parts::fixed::Fixed;
    use sos_types::{Hart, Third};
    use std::time::Duration;

    /// A double run to the rows of its period 2, its memory read, and the simulator inside.
    fn after_two() -> (Memory, Machine) {
        let mut double = Double::new(1, None);
        double.go_on().unwrap();
        // Boot's bytes, then period 1's rows, then period 2's.
        let mut sends = 0;
        while sends < 3 {
            let heard = double.heard(Duration::ZERO).unwrap();
            sends += usize::from(matches!(heard, crate::emulator::Heard::Bytes(_)));
        }
        double.stop().unwrap();
        (Memory::read(&mut double).unwrap(), double.sim().clone())
    }

    /// `memory` with byte `at` of `name` turned by `turn`.
    fn turned(memory: &Memory, name: Name, at: usize, turn: u8) -> Memory {
        let mut memory = memory.clone();
        for (one, bytes) in &mut memory.names {
            if *one == name {
                bytes[at] ^= turn;
            }
        }
        memory
    }

    fn beside<'a>(machine: &'a Memory, first: &'a Memory, sim: &'a Machine) -> Beside<'a> {
        Beside {
            machine,
            machine_first: first,
            simulator: sim,
            simulator_first: sim,
        }
    }

    #[test]
    fn the_double_s_machine_and_its_simulator_are_held_with_no_difference() {
        let (memory, sim) = after_two();
        assert_eq!(hold(At::Period(2), beside(&memory, &memory, &sim)), []);
        assert_eq!(references(At::Period(2), &memory), []);
    }

    #[test]
    fn a_byte_of_each_name_in_one_page_changed_on_the_machine_is_one_difference_that_names_it() {
        let (memory, sim) = after_two();
        for name in Name::all().filter(|name| name.real().is_none()) {
            let changed = turned(&memory, name, 0, 0x01);
            let found = hold(At::Period(2), beside(&changed, &memory, &sim));
            assert_eq!(
                found,
                [Difference::Bytes {
                    at: At::Period(2),
                    name,
                    machine: changed.get(name).to_vec(),
                    simulator: sim.read(name).unwrap().to_vec(),
                }],
                "{name:?}"
            );
        }
    }

    /// `records/briefs/104`, decided 8: the three input copies are held to the
    /// simulator's in every period, which types nothing, so both hold three copies of count
    /// zero of the period; and any byte of any copy changed on the machine, at any place, is
    /// a difference that names it.
    #[test]
    fn the_three_input_copies_are_held_count_zero_of_the_period_and_any_byte_changed_is_found() {
        use sos_parts::input::{CopyId, Count, InputCopy, INPUT_LEN, TYPED};
        let (memory, sim) = after_two();
        let want = InputCopy::new(Count::ZERO, &[0; TYPED], sos_types::Tick::new(2)).encode();
        for copy in CopyId::ALL {
            let name = Name::Input(copy);
            assert_eq!(memory.get(name), want, "{copy:?}");
            assert_eq!(sim.read(name).unwrap(), want, "{copy:?}");
            for at in 0..INPUT_LEN {
                let changed = turned(&memory, name, at, 0x40);
                let found = hold(At::Period(2), beside(&changed, &memory, &sim));
                assert!(
                    matches!(found[..], [Difference::Bytes { name: one, .. }] if one == name),
                    "{copy:?} {at}"
                );
            }
        }
    }

    /// `records/briefs/105`, decided 10: the tool gives the simulator no input, and holds the
    /// grown part, every slot of every instance and every stage, and every stage's period, as
    /// it holds every stored thing: any byte of any of them changed on the machine, at any
    /// place, is a difference that names it.
    #[test]
    fn the_grown_part_and_the_stages_periods_are_held_and_any_byte_changed_is_found() {
        use sos_parts::kernel_part::KERNEL_PART_LEN;
        let (memory, sim) = after_two();
        assert!(
            sim.device().held().is_empty(),
            "the simulator is typed nothing"
        );
        let names: Vec<Name> = Name::all()
            .filter(|name| {
                matches!(
                    name,
                    Name::Bytes { .. } | Name::Stage(_) | Name::StagePeriod(_)
                )
            })
            .collect();
        assert_eq!(names.len(), 5 * 2 + 2 + 2);
        for name in names {
            let length = memory.get(name).len();
            let want = match name {
                Name::StagePeriod(_) => 8,
                _ => KERNEL_PART_LEN,
            };
            assert_eq!(length, want, "{name:?}");
            for at in 0..length {
                let changed = turned(&memory, name, at, 0x08);
                let found = hold(At::Period(2), beside(&changed, &memory, &sim));
                assert!(
                    matches!(found[..], [Difference::Bytes { name: one, .. }] if one == name),
                    "{name:?} {at}"
                );
            }
        }
    }

    #[test]
    fn a_real_thing_changed_on_the_machine_past_its_eight_bytes_is_a_difference() {
        let (memory, sim) = after_two();
        let name = Name::Fixed(Fixed::all().nth(17).unwrap());
        let changed = turned(&memory, name, 5000, 0x80);
        let found = hold(At::Period(2), beside(&changed, &memory, &sim));
        let was = memory.get(name)[5000];
        assert_eq!(
            found,
            [Difference::Change {
                at: At::Period(2),
                name,
                machine: vec![Changed {
                    at: 5000,
                    was,
                    is: was ^ 0x80
                }],
                simulator: vec![],
            }]
        );
    }

    #[test]
    fn a_real_thing_is_held_by_its_change_the_same_on_both_sides_or_a_difference() {
        let (memory, sim) = after_two();
        let fixed = Fixed::all().nth(2).unwrap();
        for name in [
            Name::Fixed(fixed),
            Name::Reference {
                member: Third::One,
                of: fixed,
            },
        ] {
            let mut changed_sim = sim.clone();
            let mut bytes = sim.read(name).unwrap().to_vec();
            bytes[3] ^= 0x22;
            changed_sim.put_by_hand(name, &bytes).unwrap();
            let same = turned(&memory, name, 3, 0x22);
            let other = turned(&memory, name, 3, 0x02);
            let held = |machine: &Memory| {
                hold(
                    At::Period(2),
                    Beside {
                        machine,
                        machine_first: &memory,
                        simulator: &changed_sim,
                        simulator_first: &sim,
                    },
                )
            };
            assert_eq!(held(&same), [], "{name:?}");
            assert_eq!(held(&other).len(), 1, "{name:?}");
            assert_eq!(held(&memory).len(), 1, "{name:?}");
        }
    }

    #[test]
    fn a_reference_that_is_not_its_thing_at_the_first_reading_is_a_difference() {
        let (memory, _) = after_two();
        let fixed = Fixed::all().nth(19).unwrap();
        let name = Name::Reference {
            member: Third::Zero,
            of: fixed,
        };
        let changed = turned(&memory, name, 60_000, 0x04);
        let thing = memory.get(Name::Fixed(fixed))[60_000];
        assert_eq!(
            references(At::Period(1), &changed),
            [Difference::Reference {
                at: At::Period(1),
                name,
                differ: vec![Changed {
                    at: 60_000,
                    was: thing,
                    is: thing ^ 0x04
                }],
            }]
        );
    }

    #[test]
    fn every_difference_of_a_reading_is_given_not_the_first_alone() {
        let (memory, sim) = after_two();
        let mut changed = memory.clone();
        for hart in Hart::ALL {
            changed = turned(&changed, Name::Round(hart), 1, 0x10);
        }
        assert_eq!(
            hold(At::Period(2), beside(&changed, &memory, &sim)).len(),
            4
        );
    }

    /// `memory` with byte `at` of the program's `name` turned by `turn`.
    fn program_turned(memory: &Memory, name: ProgramName, at: usize, turn: u8) -> Memory {
        let mut memory = memory.clone();
        for (one, bytes) in &mut memory.program {
            if *one == name {
                bytes[at] ^= turn;
            }
        }
        memory
    }

    /// `records/briefs/135`, decided 9: every name of the program's table is held to the
    /// simulator's run of the machine's system, with Bonk (`records/briefs/141`). On the
    /// double's machine, two periods
    /// in, they are held with no difference; a byte of each that lies in one page, changed
    /// on the machine, is one difference that names it; and a byte of a piece's code or page
    /// table, or of an OS member's reference of one, changed past the simulator's eight
    /// bytes, is one difference of its change.
    #[test]
    fn every_name_of_the_program_s_is_held_and_a_byte_of_each_changed_is_one_difference_naming_it()
    {
        let (memory, sim) = after_two();
        assert!(sim.has_a_program());
        assert_eq!(hold(At::Period(2), beside(&memory, &memory, &sim)), []);
        let mut names = 0;
        for name in ProgramName::all() {
            let at = if name.is_large() { 5_000 } else { 0 };
            let changed = program_turned(&memory, name, at, 0x02);
            let found = hold(At::Period(2), beside(&changed, &memory, &sim));
            let named = match &found[..] {
                [Difference::ProgramBytes { name: one, .. }]
                | [Difference::ProgramChange { name: one, .. }] => *one == name,
                _ => false,
            };
            assert!(named, "{name:?}: {found:?}");
            names += 1;
        }
        assert_eq!(names, ProgramName::all().count());
    }

    /// At the run's first reading every OS member's reference of a program's thing must be
    /// its thing on the machine, byte for byte, as boot copies it.
    #[test]
    fn an_os_member_s_reference_of_a_program_s_thing_not_its_thing_at_the_first_reading_differs() {
        let (memory, _) = after_two();
        assert_eq!(references(At::Period(1), &memory), []);
        let of = sos_parts::program::Fixed::all().next().unwrap();
        let name = ProgramName::Reference {
            member: Third::One,
            of,
        };
        let changed = program_turned(&memory, name, 4_000, 0x04);
        let thing = memory.get_program(ProgramName::Fixed(of))[4_000];
        assert_eq!(
            references(At::Period(1), &changed),
            [Difference::ProgramReference {
                at: At::Period(1),
                name,
                differ: vec![Changed {
                    at: 4_000,
                    was: thing,
                    is: thing ^ 0x04
                }],
            }]
        );
    }
}
