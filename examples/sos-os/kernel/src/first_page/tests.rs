//! The design's own tests: every step at its place, from the first byte of the page to the
//! last; each place and number written out here from `harts.md`, `parts` and
//! `records/briefs`, not taken from the code under test. That the design is the page as the
//! build lays it is `built`'s tests', against a page the build laid.

extern crate alloc;

use super::*;
use crate::harts::CARRIERS;
use alloc::vec::Vec;
use sos_types::Hart;

fn h1() -> Handed {
    Handed::of(&CARRIERS, Hart::H1).unwrap()
}

fn steps(hypervisor: Hypervisor) -> Vec<Step> {
    page(&h1(), hypervisor).collect()
}

/// Every place a step names: where a step must begin, where zeros run to, and where a
/// comparison, a jump, a call or an address goes.
fn places(steps: &[Step]) -> Vec<usize> {
    steps
        .iter()
        .filter_map(|step| match step.is {
            Is::At(to)
            | Is::Zeros { to }
            | Is::Bne { to, .. }
            | Is::Jump { to }
            | Is::Call { to }
            | Is::Address { to, .. } => Some(to),
            _ => None,
        })
        .collect()
}

/// H1's kernel's own table's word, written out from where `parts` lays it: its first page,
/// in block 0, at 0x802c4000 (`records/briefs/83`, `95` and `133`: H0's table of nineteen
/// pages from 0x802b1000 before it).
const WORD: u64 = 0x8000_0000_0008_02C4;

/// The entry's stop on no stack, as linked.
const STOP_AT: u64 = 0x8020_0300;

/// The ordinary trap entry, as linked.
const ORDINARY: u64 = 0x8020_0200;

/// The top of every kernel's stack, as linked.
const TOP: u64 = 0x802A_1000;

#[test]
fn the_page_ends_with_zeros_to_its_last_byte() {
    for hypervisor in [Hypervisor::Present, Hypervisor::Absent] {
        let steps = steps(hypervisor);
        assert_eq!(
            steps.last(),
            Some(&Step {
                part: Part::Between,
                is: Is::Zeros { to: 4096 }
            })
        );
    }
    assert_eq!(LEN, 4096);
}

#[test]
fn the_places_the_page_is_walked_to_are_each_part_s_own_in_order() {
    let steps = steps(Hypervisor::Present);
    let walked: Vec<usize> = steps
        .iter()
        .filter_map(|step| match step.is {
            Is::At(to) | Is::Zeros { to } => Some(to),
            _ => None,
        })
        .collect();
    assert_eq!(
        walked,
        [
            0x7C, 0x80, 0x94, 0xB0, 0xC0, 0x180, 0x1A0, 0x200, 0x300, 0x380, 0x400, 0x500, 0x700,
            0x740, 0x780, 0x7C0, 0x800, 0x840, 0x880, 0x1000
        ]
    );
}

fn h0() -> Handed {
    Handed::of(&CARRIERS, Hart::H0).unwrap()
}

/// `ecall`, whole.
const ECALL: u32 = 0x0000_0073;

/// `a2`, `a6` and `a7`, by number.
const A2: Register = Register(12);
const A6: Register = Register(16);
const A7: Register = Register(17);

/// The steps of `part` in the page of the hart whose numbers are `handed`.
fn of_part(handed: &Handed, part: Part) -> Vec<Is> {
    page(handed, Hypervisor::Present)
        .filter(|step| step.part == part)
        .map(|step| step.is)
        .collect()
}

/// The firmware's calls, each a routine of its own at its place: a line to the console at
/// 0x780, the timer at 0x7c0, the end of the run at 0x800, and the read of what was typed
/// at 0x880, each setting the firmware's numbers by its own instructions, written out from
/// the RISC-V Supervisor Binary Interface (`records/briefs/63`, decided 3;
/// `records/briefs/113`). The timer's in every kernel; the line's, the end of the run's and
/// the read's in H0's alone, the device's hart's (`edge.md`, "The device, and its hart"); at
/// their places the kernels of H1, H2 and H3 hold a stop.
#[test]
fn every_call_of_the_firmware_is_a_routine_of_its_own_at_its_own_place() {
    let ecall = Is::Instruction(Instruction::of(ECALL.to_le_bytes()));
    let ret = Is::Instruction(Instruction::Jalr {
        rd: Register::ZERO,
        rs1: Register::RA,
        offset: 0,
    });
    assert_eq!(
        of_part(&h0(), Part::Line),
        [
            Is::Number {
                rd: A7,
                value: 0x4442_434E
            },
            Is::Number { rd: A6, value: 0 },
            Is::Number { rd: A2, value: 0 },
            ecall,
            ret
        ]
    );
    for handed in [h0(), h1()] {
        assert_eq!(
            of_part(&handed, Part::Timer),
            [
                Is::Number {
                    rd: A7,
                    value: 0x5449_4D45
                },
                Is::Number { rd: A6, value: 0 },
                ecall,
                ret
            ]
        );
    }
    assert_eq!(
        of_part(&h0(), Part::End),
        [
            Is::Number {
                rd: A7,
                value: 0x5352_5354
            },
            Is::Number { rd: A6, value: 0 },
            Is::Number {
                rd: Register::A0,
                value: 0
            },
            Is::Number {
                rd: Register::A1,
                value: 0
            },
            ecall,
            ret
        ]
    );
    // The read: the debug console's extension, its second function, the address's high
    // word zero, the call and back, as the line's but for the function.
    assert_eq!(
        of_part(&h0(), Part::Read),
        [
            Is::Number {
                rd: A7,
                value: 0x4442_434E
            },
            Is::Number { rd: A6, value: 1 },
            Is::Number { rd: A2, value: 0 },
            ecall,
            ret
        ]
    );
    // H1's: the stop, as every stop on no stack is.
    let stop: Vec<Is> = [
        0x1001_7073_u32,
        0x1040_1073,
        0x6040_1073,
        0x1050_0073,
        0xFFDF_F06F,
    ]
    .into_iter()
    .map(|word| Is::Instruction(Instruction::of(word.to_le_bytes())))
    .collect();
    for hart in [Hart::H1, Hart::H2, Hart::H3] {
        let handed = Handed::of(&CARRIERS, hart).unwrap();
        assert_eq!(of_part(&handed, Part::End), stop, "{hart:?}");
        assert_eq!(of_part(&handed, Part::Line), stop, "{hart:?}");
        assert_eq!(of_part(&handed, Part::Read), stop, "{hart:?}");
    }
    // Each begins at its place, after zeros.
    for handed in [h0(), h1()] {
        let zeros_to: Vec<(Part, usize)> = page(&handed, Hypervisor::Present)
            .zip(page(&handed, Hypervisor::Present).skip(1))
            .filter_map(|(step, next)| match step.is {
                Is::Zeros { to } => Some((next.part, to)),
                _ => None,
            })
            .filter(|(part, _)| matches!(part, Part::Line | Part::Timer | Part::End | Part::Read))
            .collect();
        assert_eq!(
            zeros_to,
            [
                (Part::Line, 0x780),
                (Part::Timer, 0x7C0),
                (Part::End, 0x800),
                (Part::Read, 0x880)
            ]
        );
    }
}

/// The silent stop, at its place in every kernel, the same in the four: the four words it is
/// handed in `a0` to `a3`, the C convention's first four, copied into `t3` to `t6`, the four
/// registers a stopped hart leaves its reason in; then every interrupt closed and the wait
/// for ever, as a stop on no stack closes and waits: `mv t3, a0`, `mv t4, a1`, `mv t5, a2`,
/// `mv t6, a3`, `csrci sstatus, 2`, `csrw sie, zero`, `csrw hie, zero` where the machine has
/// it, `wfi`, and `j` back, each written out by its word.
#[test]
fn the_silent_stop_loads_the_four_registers_and_waits_for_ever_at_its_own_place() {
    let words = |hypervisor| -> Vec<u32> {
        let hie: &[u32] = match hypervisor {
            Hypervisor::Present => &[0x6040_1073],
            Hypervisor::Absent => &[],
        };
        [
            &[0x0005_0E13_u32, 0x0005_8E93, 0x0006_0F13, 0x0006_8F93][..],
            &[0x1001_7073, 0x1040_1073],
            hie,
            &[0x1050_0073, 0xFFDF_F06F],
        ]
        .concat()
    };
    for hypervisor in [Hypervisor::Present, Hypervisor::Absent] {
        let want: Vec<Is> = words(hypervisor)
            .into_iter()
            .map(|word| Is::Instruction(Instruction::of(word.to_le_bytes())))
            .collect();
        for hart in Hart::ALL {
            let handed = Handed::of(&CARRIERS, hart).unwrap();
            let silent: Vec<Is> = page(&handed, hypervisor)
                .filter(|step| step.part == Part::Silent)
                .map(|step| step.is)
                .collect();
            assert_eq!(silent, want, "{hart:?} {hypervisor:?}");
            let before = page(&handed, hypervisor)
                .zip(page(&handed, hypervisor).skip(1))
                .find(|(_, next)| next.part == Part::Silent)
                .map(|(step, _)| step);
            assert_eq!(
                before,
                Some(Step {
                    part: Part::Between,
                    is: Is::Zeros { to: 0x840 }
                }),
                "{hart:?}"
            );
        }
    }
}

/// Where a hart waits for ever, written out from where each stop begins and its four-byte
/// instructions: the stop after the write at 0x80, act 3's at 0x94, act 6's at 0x180, act
/// 7's at 0x1a0, the entry's at 0x300, in H1's kernel the two at 0x780 and 0x800, the
/// silent stop at 0x840, past its four copies, and in H1's kernel the read's at 0x880; each
/// `wfi` after the closing, three instructions or two where the machine has no hypervisor's
/// registers.
#[test]
fn a_hart_waits_for_ever_at_the_wfi_of_each_stop_and_of_the_silent_stop() {
    let stops = |first: usize| {
        alloc::vec![
            (Part::Stop(Stop::AfterWrite), 0x80 + first),
            (Part::Stop(Stop::Act3), 0x94 + first),
            (Part::Stop(Stop::Act6), 0x180 + first),
            (Part::Stop(Stop::Act7), 0x1A0 + first),
            (Part::Stop(Stop::Entry), 0x300 + first),
        ]
    };
    for (hypervisor, closing) in [(Hypervisor::Present, 12), (Hypervisor::Absent, 8)] {
        let mut h1 = stops(closing);
        h1.extend([
            (Part::Line, 0x780 + closing),
            (Part::End, 0x800 + closing),
            (Part::Silent, 0x840 + 16 + closing),
            (Part::Read, 0x880 + closing),
        ]);
        let mut h0 = stops(closing);
        h0.push((Part::Silent, 0x840 + 16 + closing));
        for hart in Hart::ALL {
            let handed = Handed::of(&CARRIERS, hart).unwrap();
            let waits: Vec<(Part, usize)> = waits_for_ever(&handed, hypervisor).collect();
            let want = if hart == Hart::H0 { &h0 } else { &h1 };
            assert_eq!(&waits, want, "{hart:?} {hypervisor:?}");
            // Each lies where the page holds a `wfi`, and four bytes on its jump back.
            for (part, at) in waits {
                let wfi = page(&handed, hypervisor)
                    .filter(|step| step.part == part)
                    .any(|step| step.is == Is::Instruction(Instruction::Wfi));
                assert!(wfi && at % 4 == 0 && at < LEN, "{part:?} {at:#x}");
            }
        }
    }
}

/// No step of the page but those four routines calls the firmware, and in the kernels of
/// H1, H2 and H3 only the timer's: they cannot write to the console, end the run, nor read
/// what was typed.
#[test]
fn no_other_part_of_the_page_calls_the_firmware() {
    let ecall = Is::Instruction(Instruction::of(ECALL.to_le_bytes()));
    for handed in [h0(), h1()] {
        let calls: Vec<Part> = page(&handed, Hypervisor::Present)
            .filter(|step| step.is == ecall)
            .map(|step| step.part)
            .collect();
        let want: &[Part] = if handed.number == 0 {
            &[Part::Line, Part::Timer, Part::End, Part::Read]
        } else {
            &[Part::Timer]
        };
        assert_eq!(calls, want);
    }
}

#[test]
fn each_comparison_goes_to_its_own_act_s_stop() {
    let steps = steps(Hypervisor::Present);
    let mut each = Vec::new();
    for step in &steps {
        if let Is::Bne { to, .. } = step.is {
            each.push((step.part, to));
        }
    }
    let (three, six, seven) = (
        Part::Act(Act::Three),
        Part::Act(Act::Six),
        Part::Act(Act::Seven),
    );
    assert_eq!(
        each,
        [
            (three, 0x94),
            (six, 0x180),
            (six, 0x180),
            (six, 0x180),
            (six, 0x180),
            (seven, 0x1A0)
        ]
    );
}

#[test]
fn the_ways_out_of_the_page_are_where_hart_layout_puts_them_and_back_to_the_entry_s_stop() {
    let steps = steps(Hypervisor::Present);
    let outs: Vec<(Part, Is)> = steps
        .iter()
        .filter(|step| {
            matches!(
                step.is,
                Is::Jump { .. } | Is::Call { .. } | Is::Address { .. }
            )
        })
        .map(|step| (step.part, step.is))
        .collect();
    assert_eq!(
        outs,
        [
            (Part::Act(Act::Five), Is::Jump { to: 0x7C }),
            (Part::Act(Act::Nine), Is::Jump { to: 0x1000 }),
            (Part::Entry, Is::Call { to: 0x1800 }),
            (Part::Entry, Is::Jump { to: 0x300 }),
            (Part::Afresh, Is::Call { to: 0x1C00 }),
            (Part::Afresh, Is::Jump { to: 0x300 }),
        ]
    );
    assert!(places(&steps).iter().all(|to| *to <= 0x1C00));
}

#[test]
fn every_number_written_is_the_hart_s_own() {
    let steps = steps(Hypervisor::Present);
    let numbers: Vec<(Part, Register, u64)> = steps
        .iter()
        .filter_map(|step| match step.is {
            Is::Number { rd, value } => Some((step.part, rd, value)),
            _ => None,
        })
        .collect();
    let (t0, t1, sp) = (Register::T0, Register::T1, Register::SP);
    let act = |act| Part::Act(act);
    let list = |part| {
        [
            (part, t0, 0x2_0000_0000),
            (part, t0, 0x20),
            (part, t0, 0),
            (part, t0, 0),
            (part, t0, 0),
        ]
    };
    let head = |part| [(part, t0, STOP_AT), (part, t0, WORD)];
    let mut want = alloc::vec![
        (act(Act::One), t0, 0x8020_00C0),
        (act(Act::Two), t0, 0x2_0000_0000),
        (act(Act::Three), t0, 1),
        (act(Act::Five), t0, WORD),
        (act(Act::Six), t0, 1),
        (act(Act::Six), t1, 12),
        (act(Act::Six), t1, 0xA4DC_1080),
        (act(Act::Six), t1, 0x100),
        (act(Act::Seven), t1, WORD),
        (act(Act::Eight), t0, STOP_AT),
    ];
    want.extend(list(act(Act::Eight)));
    want.push((act(Act::Nine), sp, TOP));
    want.extend(head(Part::Entry));
    want.extend(list(Part::Entry));
    want.push((Part::Entry, sp, TOP));
    want.push((Part::Wait, t0, ORDINARY));
    want.extend(head(Part::Afresh));
    want.extend(list(Part::Afresh));
    want.push((Part::Afresh, sp, TOP));
    want.extend(head(Part::WayIn));
    want.extend(list(Part::WayIn));
    want.extend([
        (Part::WayIn, t0, TOP - 8),
        (Part::WayIn, t0, ORDINARY),
        (Part::Open, t0, ORDINARY),
        (Part::Close, t0, STOP_AT),
        (Part::Timer, Register(17), 0x5449_4D45),
        (Part::Timer, Register(16), 0),
    ]);
    assert_eq!(numbers, want);
}

/// Each write of the trap address, by the part that makes it, with the number the register
/// it writes from was set to just before.
fn trap_addresses(steps: &[Step]) -> Vec<(Part, u64)> {
    let mut held = None;
    let mut writes = Vec::new();
    for step in steps {
        match step.is {
            Is::Number {
                rd: Register::T0,
                value,
            } => held = Some(value),
            Is::Instruction(Instruction::Csr {
                csr: Csr::STVEC,
                op: CsrOp::Write,
                ..
            }) => writes.push((step.part, held.unwrap())),
            _ => {}
        }
    }
    writes
}

#[test]
fn the_trap_address_is_the_ordinary_entry_only_where_the_timer_is_opened_and_the_entry_s_stop_from_every_entry_and_in_every_stop(
) {
    let steps = steps(Hypervisor::Present);
    assert_eq!(
        trap_addresses(&steps),
        [
            (Part::Act(Act::One), 0x8020_00C0),
            (Part::Act(Act::Eight), STOP_AT),
            (Part::Entry, STOP_AT),
            (Part::Wait, ORDINARY),
            (Part::Afresh, STOP_AT),
            (Part::WayIn, STOP_AT),
            (Part::WayIn, ORDINARY),
            (Part::Open, ORDINARY),
            (Part::Close, STOP_AT),
        ]
    );
    // Interrupts are opened in two places alone, the wait and the opening, each just after
    // the ordinary entry is made the trap address; and the way into user mode returns
    // there, with the ordinary entry the trap address, as its last instruction.
    let opened: Vec<Part> = steps
        .iter()
        .filter(|step| step.is == Is::Instruction(interrupts(CsrOp::Set)))
        .map(|step| step.part)
        .collect();
    assert_eq!(opened, [Part::Wait, Part::Open]);
    let returns: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, step)| step.is == Is::Instruction(SRET))
        .map(|(at, _)| at)
        .collect();
    assert_eq!(returns.len(), 1);
    assert_eq!(steps[returns[0]].part, Part::WayIn);
    let last_trap_address = steps[..returns[0]]
        .iter()
        .rposition(|step| {
            matches!(
                step.is,
                Is::Instruction(Instruction::Csr {
                    csr: Csr::STVEC,
                    ..
                })
            )
        })
        .unwrap();
    // Between it and the return, only registers made zero.
    assert!(steps[last_trap_address + 1..returns[0]].iter().all(|step| {
        matches!(
            step.is,
            Is::Instruction(Instruction::Set {
                how: Set::AddNumber(Register::ZERO, 0),
                ..
            })
        )
    }));
}

#[test]
fn every_entry_closes_or_reads_first_then_writes_its_stop_and_its_table_s_word_before_any_load_or_store(
) {
    let steps = steps(Hypervisor::Present);
    for part in [Part::Entry, Part::Afresh, Part::WayIn] {
        let mine: Vec<&Step> = steps.iter().filter(|step| step.part == part).collect();
        let first = mine[0].is;
        let want = match part {
            Part::Entry => Is::Instruction(read(Register::A0, Csr::SSTATUS)),
            _ => Is::Instruction(interrupts(CsrOp::Clear)),
        };
        assert_eq!(first, want, "{part:?}");
        let table = mine
            .iter()
            .position(|step| step.is == Is::Instruction(write(Csr::SATP, Register::T0)))
            .unwrap();
        // The first four steps: the read or the close, the stop's address, its write, the
        // word; the fifth writes it.
        assert_eq!(table, 4, "{part:?}");
        let touches = mine.iter().position(|step| {
            matches!(
                step.is,
                Is::Instruction(
                    Instruction::Load(_) | Instruction::Store(_) | Instruction::Atomic(_)
                )
            )
        });
        assert!(touches.is_none_or(|at| at > table), "{part:?}");
    }
}

#[test]
fn every_register_is_made_zero_but_those_each_routine_hands_on() {
    let steps = steps(Hypervisor::Present);
    let zeroed = |part| {
        steps
            .iter()
            .filter(|step| step.part == part)
            .filter_map(|step| match step.is {
                Is::Instruction(Instruction::Set {
                    rd,
                    how: Set::AddNumber(Register::ZERO, 0),
                }) => Some(rd.0),
                _ => None,
            })
            .collect::<Vec<u8>>()
    };
    let all_but =
        |kept: &[u8]| -> Vec<u8> { (1..32).filter(|n| *n != 2 && !kept.contains(n)).collect() };
    // The entry keeps a0, the status; the routine between two pieces a0 to a2, the words;
    // the way into user mode none but the stack pointer.
    assert_eq!(zeroed(Part::Entry), all_but(&[10]));
    assert_eq!(zeroed(Part::Afresh), all_but(&[10, 11, 12]));
    assert_eq!(zeroed(Part::WayIn), all_but(&[]));
}

#[test]
fn the_stack_pointer_is_written_at_act_9_in_the_entry_in_the_routine_between_two_pieces_and_on_the_way_into_user_mode(
) {
    let steps = steps(Hypervisor::Present);
    let writes: Vec<Part> = steps
        .iter()
        .filter(|step| match step.is {
            Is::Number { rd, .. } | Is::Address { rd, .. } => rd == Register::SP,
            Is::Instruction(Instruction::Set { rd, .. }) => rd == Register::SP,
            _ => false,
        })
        .map(|step| step.part)
        .collect();
    assert_eq!(
        writes,
        [Part::Act(Act::Nine), Part::Entry, Part::Afresh, Part::WayIn]
    );
}

#[test]
fn a_machine_without_the_hypervisor_s_registers_has_no_write_of_a_guest_s() {
    let guest_s = |steps: &[Step]| {
        steps
            .iter()
            .filter(|step| {
                matches!(
                    step.is,
                    Is::Instruction(Instruction::Csr {
                        csr: Csr::HIE | Csr::HSTATUS,
                        ..
                    })
                )
            })
            .count()
    };
    // Act 2, the stops' five, H1's stops at the line's place, the end of the run and the
    // read's place, and the silent stop, and the list four times; and the hypervisor's status
    // on the way into user mode.
    assert_eq!(guest_s(&steps(Hypervisor::Present)), 1 + 5 + 3 + 1 + 4 + 1);
    assert_eq!(guest_s(&steps(Hypervisor::Absent)), 0);
    assert_eq!(
        steps(Hypervisor::Present).len() - steps(Hypervisor::Absent).len(),
        1 + 5 + 3 + 1 + 4 * 2 + 1
    );
}

#[test]
fn each_part_is_said_by_its_name() {
    use alloc::string::ToString;
    assert_eq!(Part::Act(Act::Three).to_string(), "act 3");
    assert_eq!(Part::Stop(Stop::Entry).to_string(), "the trap entry's stop");
    assert_eq!(Part::Wait.to_string(), "the wait");
    assert_eq!(Part::Afresh.to_string(), "the routine between two pieces");
    assert_eq!(Part::WayIn.to_string(), "the way into user mode");
    assert_eq!(Part::Line.to_string(), "the call that writes a line");
    assert_eq!(Part::Timer.to_string(), "the call that sets the timer");
    assert_eq!(Part::End.to_string(), "the place of the end of the run");
    assert_eq!(Part::Read.to_string(), "the call that reads");
}
