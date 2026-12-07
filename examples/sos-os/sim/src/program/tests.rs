//! The tests of two scopes in the simulator, `records/briefs/130`, item 6: a clean run of
//! both, each check of the bare ring's looks by a thing changed by hand, the program's code
//! and page tables changed before entry, one copy of each kind of answer and of a vote about
//! the program changed, what is shown said otherwise on one side, a step that never says it
//! is done or says so late, and a finding in the kernel's ring.

use super::*;
use crate::{Machine, Outcome};
use sos_parts::map::Name as KernelName;
use sos_parts::program::value::state_of;
use sos_parts::program::{Counter, Fixed, Name, VALUE_LEN, WITH_A_COUNTER};
use sos_parts::screen::lower::{Changed, LowerRow, CHANGED_LEN};
use sos_parts::tables::Row;
use sos_period::program::{Call, ProgramEntry, Scoped};
use sos_types::program::{self as ours, Finding, Label, Verdict};
use sos_types::SlotId;
use sos_types::{Hart, Instance, Seat, Side, Third, HARTS};

/// The kernel's four round numbers.
fn kernel_rounds(machine: &Machine) -> [u64; HARTS] {
    Hart::ALL.map(|hart| {
        let bytes: [u8; 8] = machine
            .read(KernelName::Round(hart))
            .unwrap()
            .try_into()
            .unwrap();
        u64::from_le_bytes(bytes)
    })
}

/// The program's four round numbers.
fn program_rounds(machine: &Machine) -> [u64; HARTS] {
    Hart::ALL.map(|hart| {
        let bytes: [u8; 8] = machine
            .read_program(Name::Round(hart))
            .unwrap()
            .try_into()
            .unwrap();
        u64::from_le_bytes(bytes)
    })
}

/// Whether a round was recorded between two readings of four numbers: three or more harts
/// hold one at the end that fewer held at the start, a round above the start's.
fn recorded(before: [u64; HARTS], after: [u64; HARTS]) -> bool {
    let most = |numbers: [u64; HARTS]| {
        numbers
            .into_iter()
            .find(|n| numbers.iter().filter(|m| *m == n).count() >= HARTS - 1)
    };
    match (most(before), most(after)) {
        (Some(before), Some(after)) => after > before,
        _ => false,
    }
}

/// Every byte of the kernel's scope, name by name.
fn kernel_bytes(machine: &Machine) -> Vec<(KernelName, Vec<u8>)> {
    KernelName::all()
        .map(|name| (name, machine.read(name).unwrap().to_vec()))
        .collect()
}

/// A machine with the counter beside the kernel's scope after its first period: a space
/// typed in it chooses the counter from the menu shown at boot, so that it is shown from
/// the kernel's round 1; the program records nothing in that period, and from the next
/// on (`records/briefs/138`).
fn with_a_counter() -> Machine {
    let mut machine = Machine::boot_system(WITH_A_COUNTER).unwrap();
    machine.type_in(b" ");
    let (kernel, program, _) = clean(&mut machine);
    assert!(kernel && !program, "chosen, and not yet shown");
    machine
}

/// One period of `machine`, entry by entry, with `act` done just before the entry
/// `before`, if it is met, and the program's step ending as `ends` says. What each scope
/// recorded: the kernel's and the program's.
fn period_with(
    machine: &mut Machine,
    before: Option<Scoped>,
    act: &mut dyn FnMut(&mut Machine),
    ends: StepEnds,
) -> (bool, bool, Vec<ProgramOutcome>) {
    let (kernel, program) = (kernel_rounds(machine), program_rounds(machine));
    machine.tick().unwrap();
    let mut outcomes = Vec::new();
    for entry in sos_period::program::with_a_program() {
        if Some(entry) == before {
            act(machine);
        }
        match entry {
            Scoped::Kernel(entry) => {
                let outcome: Outcome = machine.run(entry, crate::Limit::Whole);
                assert_eq!(outcome.ended, crate::Ended::Whole, "{entry:?}");
            }
            Scoped::Program(entry) => {
                let outcome = machine.run_program(entry, ends);
                assert_eq!(outcome.ended, crate::Ended::Whole, "{entry:?}");
                outcomes.push(outcome);
            }
        }
    }
    (
        recorded(kernel, kernel_rounds(machine)),
        recorded(program, program_rounds(machine)),
        outcomes,
    )
}

/// One clean period: nothing done by hand, the step calling in time.
fn clean(machine: &mut Machine) -> (bool, bool, Vec<ProgramOutcome>) {
    period_with(
        machine,
        None,
        &mut |_| {},
        StepEnds::Calls(Call::InFirstHalf),
    )
}

/// The verdicts of the program's looks of a period, in the order they ran.
fn verdicts(outcomes: &[ProgramOutcome], of: fn(ProgramEntry) -> bool) -> Vec<Verdict> {
    outcomes
        .iter()
        .filter(|outcome| of(outcome.entry))
        .flat_map(|outcome| outcome.did.iter())
        .filter_map(|did| match did {
            ProgramDid::Look(Some(verdict)) => Some(*verdict),
            _ => None,
        })
        .collect()
}

fn ring_first(entry: ProgramEntry) -> bool {
    matches!(entry, ProgramEntry::FirstLook(_))
}

fn ring_second(entry: ProgramEntry) -> bool {
    matches!(entry, ProgramEntry::SecondLook(_))
}

fn members(entry: ProgramEntry) -> bool {
    matches!(entry, ProgramEntry::About(_))
}

/// `outcome` as claim 2 holds it to its twin's in the system alone: the send's rows and
/// leavings the kernel's own, and the simulator's note of what the send read without what it
/// read of the system's table and program (`records/briefs/141`, decided 5 and 6).
fn as_alone(outcome: &Outcome) -> Outcome {
    let mut outcome = outcome.clone();
    let (sent, leaving) = crate::scoped::judge::kernel_s_own(&outcome.sent, &outcome.leaving);
    outcome.sent = sent;
    outcome.leaving = leaving;
    if let Some(read) = outcome.send_read.as_mut() {
        read.names = [b"".as_slice()];
        read.program = None;
    }
    outcome
}

/// The bytes typed before each of the twenty periods: none in some, up to sixteen in
/// others, none of them the end key.
fn typed(period: usize) -> Vec<u8> {
    let count = [0, 3, 16, 0, 1, 7, 0, 0, 12, 5][period % 10];
    (0..count)
        .map(|i| u8::try_from((period * 31 + i * 7) % 250 + 5).unwrap())
        .collect()
}

#[test]
fn a_clean_run_of_twenty_periods_with_keys_records_both_scopes_and_the_kernel_s_bytes_are_as_alone()
{
    let mut alone = Machine::boot().unwrap();
    let mut both = Machine::boot_system(WITH_A_COUNTER).unwrap();
    assert_eq!(kernel_bytes(&alone), kernel_bytes(&both), "at boot");
    // A space first, in the first period, chooses the counter: it is shown from round 1,
    // and records from the second period. The keys it is handed are those of the
    // periods it steps in.
    let mut keys = 0_u64;
    for period in 0..20 {
        let mut bytes = typed(period);
        if period == 0 {
            bytes.insert(0, b' ');
        }
        if period > 0 {
            keys += u64::try_from(bytes.len()).unwrap();
        }
        alone.type_in(&bytes);
        both.type_in(&bytes);
        let alone_outcomes = alone.clean_period().unwrap();
        let (k_before, p_before) = (kernel_rounds(&both), program_rounds(&both));
        let scopes = both.clean_scopes().unwrap();
        assert_eq!(
            scopes.kernel.iter().map(as_alone).collect::<Vec<_>>(),
            alone_outcomes.iter().map(as_alone).collect::<Vec<_>>(),
            "period {period}: entry by entry"
        );
        assert_eq!(kernel_bytes(&alone), kernel_bytes(&both), "period {period}");
        assert!(recorded(k_before, kernel_rounds(&both)), "period {period}");
        let p = u64::try_from(period).unwrap() + 1;
        assert_eq!(
            recorded(p_before, program_rounds(&both)),
            period > 0,
            "period {period}"
        );
        assert_eq!(program_rounds(&both), [p - 1; HARTS]);
        assert_eq!(kernel_rounds(&both), [p; HARTS]);
    }
    let round = ours::Round::new(19);
    let label = Label::decode(
        &both
            .read_program(Name::Label(round.slot()))
            .unwrap()
            .try_into()
            .unwrap(),
    );
    assert!(label.unwrap().names(round));
    let value: [u8; VALUE_LEN] = both
        .read_program(Name::Bytes(round.slot()))
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(Counter::read(&state_of(&value)), Counter::new(19, keys));
}

/// `records/briefs/141`, decided 3: the rows that changed are empty at boot, and the copy
/// writes, after the bytes and before the label, the rows of the body that differ from the
/// slot for the round. The counter draws its two numbers in the first row alone, and its
/// steps change in every step, so in a clean run each round's rows that changed are the
/// first alone.
#[test]
fn the_copy_writes_the_rows_that_changed_from_the_slot_for_the_round_and_none_at_boot() {
    let changed_of = |machine: &Machine, slot| {
        let bytes: [u8; CHANGED_LEN] = machine
            .read_program(Name::Changed(slot))
            .unwrap()
            .try_into()
            .unwrap();
        Changed::decode(&bytes)
    };
    let mut machine = with_a_counter();
    assert_eq!(changed_of(&machine, SlotId::Zero), Changed::NONE);
    let first = LowerRow::new(0).unwrap();
    for period in 1..=3 {
        let (kernel, program, _) = clean(&mut machine);
        assert!(kernel && program, "period {period}");
        let round = ours::Round::new(period);
        let changed = changed_of(&machine, round.slot());
        assert_eq!(
            changed.rows().collect::<Vec<_>>(),
            [first],
            "round {period}"
        );
    }
}

/// A program that stops is one whose round does not move again in the periods after.
fn stays_stopped(machine: &mut Machine, periods: usize) {
    for _ in 0..periods {
        let (kernel, program, _) = clean(machine);
        assert!(kernel, "the kernel goes on");
        assert!(!program, "the program stays stopped");
    }
}

/// A program that comes back records again within two periods.
fn comes_back(machine: &mut Machine) {
    let (kernel, program, _) = clean(machine);
    assert!(kernel);
    if !program {
        let (kernel, program, _) = clean(machine);
        assert!(kernel && program, "the program comes back");
    }
}

/// A machine run clean for `periods` periods.
fn run_clean(periods: usize) -> Machine {
    let mut machine = with_a_counter();
    for _ in 0..periods {
        let (kernel, program, _) = clean(&mut machine);
        assert!(kernel && program);
    }
    machine
}

#[test]
fn a_round_number_for_the_program_changed_is_found_by_its_first_look_and_put_right() {
    for hart in Hart::ALL {
        let mut machine = run_clean(2);
        let at = Some(Scoped::Program(ProgramEntry::About(Third::Zero)));
        let (kernel, program, outcomes) = period_with(
            &mut machine,
            at,
            &mut |machine| {
                machine
                    .put_by_hand_program(Name::Round(hart), &7_u64.to_le_bytes())
                    .unwrap();
            },
            StepEnds::Calls(Call::InFirstHalf),
        );
        assert!(kernel, "the kernel's scope records");
        assert!(!program, "the program records nothing");
        let found = verdicts(&outcomes, ring_first);
        assert_eq!(found.len(), 4);
        assert!(found
            .iter()
            .all(|v| *v == Verdict::Found(Finding::RoundsDiffer)));
        assert_eq!(program_rounds(&machine), [2; HARTS], "{hart:?} put right");
        comes_back(&mut machine);
    }
}

#[test]
fn the_label_of_the_slot_for_the_round_changed_is_found_and_the_program_stays_stopped() {
    let mut machine = run_clean(3);
    let slot = ours::Round::new(3).slot();
    let at = Some(Scoped::Program(ProgramEntry::About(Third::Zero)));
    let (kernel, program, outcomes) = period_with(
        &mut machine,
        at,
        &mut |machine| {
            machine
                .put_by_hand_program(Name::Label(slot), &Label::Empty.encode())
                .unwrap();
        },
        StepEnds::Calls(Call::InFirstHalf),
    );
    assert!(kernel && !program);
    let found = verdicts(&outcomes, ring_first);
    assert!(found
        .iter()
        .all(|v| *v == Verdict::Found(Finding::WrongLabel)));
    assert_eq!(found.len(), 4);
    stays_stopped(&mut machine, 3);
}

#[test]
fn the_label_of_the_other_slot_changed_after_the_step_is_found_by_the_second_look() {
    let mut machine = run_clean(2);
    let other = ours::Round::new(3).slot();
    let at = Some(Scoped::Program(ProgramEntry::SecondLook(Seat::Coordinator)));
    let (kernel, program, outcomes) = period_with(
        &mut machine,
        at,
        &mut |machine| {
            machine
                .put_by_hand_program(Name::Label(other), &Label::Empty.encode())
                .unwrap();
        },
        StepEnds::Calls(Call::InFirstHalf),
    );
    assert!(kernel && !program);
    let found = verdicts(&outcomes, ring_second);
    assert_eq!(found.len(), 4);
    assert!(found
        .iter()
        .all(|v| *v == Verdict::Found(Finding::ResultMissing)));
    comes_back(&mut machine);
}

#[test]
fn no_step_done_is_found_by_the_second_look_and_the_kernel_s_scope_records() {
    for ends in [StepEnds::Never, StepEnds::Calls(Call::Late)] {
        let mut machine = run_clean(2);
        let (kernel, program, outcomes) = period_with(&mut machine, None, &mut |_| {}, ends);
        assert!(kernel, "{ends:?}: the kernel's scope records");
        assert!(!program, "{ends:?}: no result");
        let found = verdicts(&outcomes, ring_second);
        assert!(found
            .iter()
            .all(|v| *v == Verdict::Found(Finding::ResultMissing)));
        assert_eq!(found.len(), 4);
        comes_back(&mut machine);
    }
}

#[test]
fn a_program_s_code_or_page_table_changed_before_entry_is_found_by_the_os_members_and_put_right() {
    for fixed in Fixed::all() {
        let mut machine = run_clean(1);
        let boot = machine.read_program(Name::Fixed(fixed)).unwrap().to_vec();
        let mut changed = boot.clone();
        changed[2] ^= 0x10;
        let at = Some(Scoped::Program(ProgramEntry::About(Third::Zero)));
        let (kernel, program, outcomes) = period_with(
            &mut machine,
            at,
            &mut |machine| {
                machine
                    .put_by_hand_program(Name::Fixed(fixed), &changed)
                    .unwrap();
            },
            StepEnds::Calls(Call::InFirstHalf),
        );
        assert!(kernel, "{fixed:?}: the kernel's scope records");
        assert!(!program, "{fixed:?}: the program records nothing");
        let found = verdicts(&outcomes, members);
        assert_eq!(found.len(), 3, "{fixed:?}");
        assert!(
            found
                .iter()
                .all(|v| *v == Verdict::Found(Finding::FixedDiffers(fixed.id()))),
            "{fixed:?} {found:?}"
        );
        let not_entered: Vec<_> = outcomes.iter().filter_map(|o| o.not_entered).collect();
        let stepped = outcomes
            .iter()
            .flat_map(|o| o.did.iter())
            .any(|did| matches!(did, ProgramDid::Stepped { .. }));
        match fixed.piece() {
            // The step is not reached: the OS members' answers give no permit.
            sos_parts::program::Piece::Step => {
                assert!(!stepped, "{fixed:?}: the step is not run");
                assert!(not_entered.is_empty(), "{fixed:?}");
            }
            // The observer's looks are not entered, the first and the second.
            sos_parts::program::Piece::Observer(seat) => assert_eq!(
                not_entered,
                vec![
                    ProgramPiece::FirstLook(seat),
                    ProgramPiece::SecondLook(seat)
                ],
                "{fixed:?}"
            ),
        }
        assert_eq!(
            machine.read_program(Name::Fixed(fixed)).unwrap(),
            &boot[..],
            "{fixed:?} is put right"
        );
        comes_back(&mut machine);
    }
}

#[test]
fn the_step_s_code_or_page_table_changed_after_the_looks_is_not_entered_and_put_right() {
    for fixed in sos_parts::program::Piece::Step.fixed() {
        let mut machine = run_clean(1);
        let boot = machine.read_program(Name::Fixed(fixed)).unwrap().to_vec();
        let mut changed = boot.clone();
        changed[5] ^= 0x80;
        let at = Some(Scoped::Program(ProgramEntry::Doing));
        let (kernel, program, outcomes) = period_with(
            &mut machine,
            at,
            &mut |machine| {
                machine
                    .put_by_hand_program(Name::Fixed(fixed), &changed)
                    .unwrap();
            },
            StepEnds::Calls(Call::InFirstHalf),
        );
        assert!(kernel && !program, "{fixed:?}");
        let doing = outcomes
            .iter()
            .find(|o| o.entry == ProgramEntry::Doing)
            .unwrap();
        assert_eq!(doing.not_entered, Some(ProgramPiece::Step), "{fixed:?}");
        assert_eq!(machine.read_program(Name::Fixed(fixed)).unwrap(), &boot[..]);
        comes_back(&mut machine);
    }
}

#[test]
fn one_copy_of_an_answer_about_the_program_changed_records_nothing_for_it_and_the_kernel_records() {
    let names: Vec<(Name, Scoped)> = Hart::ALL
        .into_iter()
        .flat_map(|copy| {
            let vote = Scoped::Kernel(sos_period::Entry::Vote(Hart::H0));
            [
                (
                    Name::First {
                        by: Seat::Coordinator,
                        copy,
                    },
                    vote,
                ),
                (
                    Name::First {
                        by: Seat::Member(Third::Two),
                        copy,
                    },
                    vote,
                ),
                (
                    Name::Second {
                        by: Seat::Member(Third::One),
                        copy,
                    },
                    vote,
                ),
                (
                    Name::About {
                        by: Third::Zero,
                        copy,
                    },
                    vote,
                ),
                (
                    Name::About {
                        by: Third::Two,
                        copy,
                    },
                    vote,
                ),
            ]
        })
        .collect();
    for (name, before) in names {
        let mut machine = run_clean(2);
        let (kernel, program, _) = period_with(
            &mut machine,
            Some(before),
            &mut |machine| {
                let mut bytes = machine.read_program(name).unwrap().to_vec();
                bytes[0] ^= 0x01;
                machine.put_by_hand_program(name, &bytes).unwrap();
            },
            StepEnds::Calls(Call::InFirstHalf),
        );
        assert!(kernel, "{name:?}: the kernel's scope records");
        assert!(!program, "{name:?}: the program records nothing");
        comes_back(&mut machine);
    }
}

#[test]
fn one_copy_of_a_vote_for_the_program_changed_leaves_one_hart_behind_and_it_joins() {
    for copy in Hart::ALL {
        for by in [Hart::H0, Hart::H3] {
            let mut machine = run_clean(2);
            let name = Name::Vote { by, copy };
            let before = Some(Scoped::Kernel(sos_period::Entry::Record(Hart::H0)));
            let (kernel, program, _) = period_with(
                &mut machine,
                before,
                &mut |machine| {
                    let mut bytes = machine.read_program(name).unwrap().to_vec();
                    bytes[0] ^= 0x01;
                    machine.put_by_hand_program(name, &bytes).unwrap();
                },
                StepEnds::Calls(Call::InFirstHalf),
            );
            assert!(kernel, "{name:?}: the kernel's scope records");
            assert!(program, "{name:?}: three record the program's round");
            assert_eq!(program_rounds(&machine), [3; HARTS], "{name:?}: it joins");
        }
    }
}

/// Side A's slot of the kernel's value for the round held saying the menu is shown, the
/// rest of it as it was: what is shown said otherwise on that side alone
/// (`records/briefs/138`, decided 4: a side's slot changed). The shown word is the part's
/// last.
fn menu_on_side_a(machine: &mut Machine) {
    use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
    use sos_parts::menu::{Shown, SHOWN_LEN};
    use sos_types::Part;
    let held = sos_types::Round::new(kernel_rounds(machine)[0]);
    let name = KernelName::Bytes {
        row: Row::all().next().unwrap(),
        instance: Instance::Side(Side::A),
        slot: held.slot(),
    };
    let mut bytes: [u8; KERNEL_PART_LEN] = machine.read(name).unwrap().try_into().unwrap();
    let menu = Shown::<{ sos_parts::program::PROGRAMS }>::START.encode();
    bytes[KERNEL_PART_LEN - SHOWN_LEN..].copy_from_slice(&menu);
    let value = KernelPart::decode(&bytes).unwrap();
    assert!(value.shown() == Shown::START);
    machine.put_by_hand(name, &bytes).unwrap();
}

#[test]
fn what_is_shown_said_otherwise_on_one_side_parts_the_votes_and_the_program_records_nothing() {
    // Side A's slot is changed after the kernel's looks have read it, before the votes.
    let mut machine = run_clean(2);
    let at = Some(Scoped::Program(ProgramEntry::Vote(Hart::H0)));
    {
        let (kernel, program, outcomes) = period_with(
            &mut machine,
            at,
            &mut menu_on_side_a,
            StepEnds::Calls(Call::InFirstHalf),
        );
        assert!(kernel, "the kernel's scope records");
        assert!(!program, "the program records nothing");
        let votes: Vec<(Hart, bool)> = outcomes
            .iter()
            .filter_map(|outcome| match (outcome.entry, outcome.did.first()) {
                (ProgramEntry::Vote(hart), Some(ProgramDid::Voted(vote))) => {
                    Some((hart, matches!(vote.say(), ours::Say::Yes { .. })))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            votes,
            vec![
                (Hart::H0, false),
                (Hart::H1, false),
                (Hart::H2, true),
                (Hart::H3, true)
            ]
        );
    }
}

#[test]
fn a_finding_in_the_kernel_s_ring_stops_both_scopes() {
    let mut machine = run_clean(2);
    let row = Row::all().next().unwrap();
    // Side A's slot for the kernel's round held.
    let name = KernelName::Bytes {
        row,
        instance: Instance::Side(Side::A),
        slot: sos_types::Round::new(kernel_rounds(&machine)[0]).slot(),
    };
    let at = Some(Scoped::Kernel(sos_period::Entry::Drain));
    let (kernel, program, outcomes) = period_with(
        &mut machine,
        at,
        &mut |machine| {
            let mut bytes = machine.read(name).unwrap().to_vec();
            bytes[0] ^= 0x01;
            machine.put_by_hand(name, &bytes).unwrap();
        },
        StepEnds::Calls(Call::InFirstHalf),
    );
    assert!(!kernel, "the kernel's scope records nothing");
    assert!(!program, "nor does the program");
    let filled = outcomes
        .iter()
        .find_map(|outcome| match outcome.did.first() {
            Some(ProgramDid::Filled(filled)) => Some(*filled),
            _ => None,
        });
    assert_eq!(filled.map(|filled| filled.kernel_permit), Some(false));
    comes_back(&mut machine);
}

#[test]
fn a_machine_alone_has_no_program_and_runs_none() {
    let mut machine = Machine::boot().unwrap();
    assert!(machine.read_program(Name::Round(Hart::H0)).is_none());
    machine.tick().unwrap();
    let outcome = machine.run_program(ProgramEntry::Vote(Hart::H0), StepEnds::Never);
    assert_eq!(outcome.ended, crate::Ended::Fault(crate::Fault::NoProgram));
    assert_eq!(
        machine.put_by_hand_program(Name::Round(Hart::H0), &[0; 8]),
        Err(crate::Fault::NoProgram)
    );
}
