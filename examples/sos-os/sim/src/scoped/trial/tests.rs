//! The tests of the run of one fault of a system with a program.

use super::*;
use crate::kinds::{FaultKind, List};
use crate::one::{Before, Clean, OneFault};
use crate::program::{ProgramByte, ProgramChange};
use crate::scoped::judge::{judge_fault, ScopedJudged};
use crate::scoped::one::ScopedCode;
use crate::scoped::place::ScopedBetween;
use core::num::NonZeroU8;
use sos_parts::fixed::Kind;

/// A stored fault of the program's that sets byte 0 of hart 1's round number for the
/// program to the value it has, landing at `at`.
fn nothing_at(clean: Clean, at: ScopedBetween) -> ScopedFault {
    ScopedFault::Program {
        clean,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(ProgramByte::none(Name::Round(Hart::H1), 0)),
            at: ScopedPlace::Between(at),
        },
    }
}

/// A sample of the places between entries: every edge and every seventh place.
fn some_places() -> Vec<ScopedBetween> {
    ScopedBetween::all()
        .into_iter()
        .enumerate()
        .filter(|(index, place)| index % 61 == 0 || place.ran().is_empty())
        .map(|(_, place)| place)
        .collect()
}

#[test]
fn a_run_with_a_fault_that_changes_nothing_records_both_scopes_every_period_and_passes() {
    for clean in Clean::ALL {
        for at in some_places() {
            let fault = nothing_at(clean, at);
            let run = run_typed(&fault, &Typed::none().choosing_first()).unwrap();
            let periods = clean.periods() + 1 + GIVEN;
            assert_eq!(run.kernel.last, Tick::new(periods));
            assert_eq!(run.program.len(), usize::try_from(periods).unwrap());
            // The counter, chosen in period 1, is shown from round 1: from period 2 on it
            // steps and records, a round behind the kernel's scope.
            for (number, note) in (1..=periods).zip(&run.program) {
                assert_eq!(note.period, Tick::new(number));
                let shown = number > 1;
                let round = shown.then(|| Round::new(number - 1));
                assert_eq!(note.recorded(), round, "{at:?} {number}");
                assert_eq!(note.gates.len(), 1);
                assert_eq!(note.gates[0].stepped, shown);
                assert_eq!(note.gates[0].copied, shown);
                assert_eq!(note.votes.len(), 4);
            }
            for (number, note) in (1..=periods).zip(&run.kernel.periods) {
                assert_eq!(note.record_end, [sos_types::Round::new(number); 4]);
            }
            let without = without(&fault, &Typed::none().choosing_first()).unwrap();
            assert_eq!(
                judge_fault(&run, &fault, Some(&without)),
                ScopedJudged::Pass {
                    kernel: Some(1),
                    program: Some(1)
                },
                "{clean:?} {at:?}"
            );
        }
    }
}

#[test]
fn a_fault_of_the_program_s_lands_after_exactly_the_entries_its_place_names() {
    for at in some_places() {
        let fault = nothing_at(Clean::One, at);
        let run = run_typed(&fault, &Typed::none().choosing_first()).unwrap();
        let note = &run.program[1];
        let before: Vec<ProgramEntry> = note.ran[..note.landed_after.unwrap()]
            .iter()
            .map(|outcome| outcome.entry)
            .collect();
        let want: Vec<ProgramEntry> = with_a_program()
            .filter(|entry| phase_of(*entry) < at.phase() || at.has_run(*entry))
            .filter_map(|entry| match entry {
                Scoped::Program(entry) => Some(entry),
                Scoped::Kernel(_) => None,
            })
            .collect();
        assert_eq!(before, want, "{at:?}");
        let kernel_before: Vec<Entry> = run
            .kernel
            .order
            .iter()
            .take_while(|step| **step != Step::Landed)
            .filter_map(|step| match step {
                Step::Ran(entry) if entry.phase() == at.phase() => Some(*entry),
                _ => None,
            })
            .collect();
        let kernel_want: Vec<Entry> = at
            .ran()
            .into_iter()
            .filter_map(|entry| match entry {
                Scoped::Kernel(entry) => Some(entry),
                Scoped::Program(_) => None,
            })
            .collect();
        assert_eq!(kernel_before, kernel_want, "{at:?}");
    }
}

#[test]
fn the_run_without_the_fault_is_a_clean_run_typed_alike() {
    let changed = ProgramByte::new(Name::Round(Hart::H2), 0, NonZeroU8::new(3).unwrap()).unwrap();
    let fault = ScopedFault::Program {
        clean: Clean::Two,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(changed),
            at: ScopedPlace::Between(ScopedBetween::edge(Phase::Vote)),
        },
    };
    let typed = crate::trial::typing_choosing(132, 5, &fault);
    let clean = nothing_at(Clean::Two, ScopedBetween::edge(Phase::FirstLook));
    let with = run_typed(&fault, &typed).unwrap();
    let alone = without(&fault, &typed).unwrap();
    let mut plain = run_typed(&clean, &typed).unwrap();
    // A change of nothing lands, and the note says where; the run without it lands none.
    assert_eq!(plain.program[2].landed_after, Some(0));
    plain.program[2].landed_after = None;
    assert!(alone.program == plain.program);
    assert!(alone.kernel.periods == plain.kernel.periods);
    assert!(with.program != plain.program);
    assert_eq!(
        with.program
            .iter()
            .map(|note| &note.kernel)
            .collect::<Vec<_>>(),
        alone
            .program
            .iter()
            .map(|note| &note.kernel)
            .collect::<Vec<_>>()
    );
}

/// `note` without what the pieces touched, and as claim 2 holds it to its twin's in the
/// system alone: each send's rows and leavings the kernel's own, and the simulator's note
/// of what it read without what it read of the system's table and program
/// (`records/briefs/141`, decided 5 and 6).
fn as_alone(note: &crate::note::Note) -> crate::note::Note {
    let mut note = note.clone();
    note.touched.clear();
    for send in &mut note.sends {
        (send.sent, send.leaving) = crate::scoped::judge::kernel_s_own(&send.sent, &send.leaving);
        if let Some(read) = send.read.as_mut() {
            read.names = [b"".as_slice()];
            read.program = None;
        }
    }
    note
}

/// `records/briefs/132`, decided 5: a fault of the kernel's scope's things, with a program
/// beside it, lands where it lands now, and the kernel's scope's run is the one the run
/// without a program makes of it, note for note, but for the lower screen.
#[test]
fn a_fault_of_the_kernel_s_scope_makes_the_kernel_s_run_the_run_without_a_program_makes() {
    for kind in [
        FaultKind::Stored,
        FaultKind::WrongStep,
        FaultKind::WrongCoordinator,
        FaultKind::WrongMember,
        FaultKind::EndsEarly,
        FaultKind::Kernel,
    ] {
        let list = List::new(kind).unwrap();
        let count = list.count();
        for index in [0, count / 3, count / 2 + 7, count - 1] {
            let one: OneFault = list.get(index).unwrap();
            let scoped_fault = ScopedFault::Kernel(one.clone());
            let typed = crate::trial::typing_choosing(132, index, &scoped_fault);
            let alone = crate::trial::run_typed(&one, &typed).unwrap();
            let scoped = run_typed(&scoped_fault, &typed).unwrap();
            assert_eq!(scoped.kernel.order, alone.order, "{kind:?} {index}");
            for (with, without) in scoped.kernel.periods.iter().zip(&alone.periods) {
                let (with, without) = (as_alone(with), as_alone(without));
                assert_eq!(with, without, "{kind:?} {index}");
            }
            assert_eq!(scoped.kernel.periods.len(), alone.periods.len());
        }
    }
}

/// `records/briefs/136`, item 3: the twin claim 2 holds a fault of the kernel's scope to is
/// the run of the same fault in the system alone, which the run without a program makes of
/// it note for note, and holds no program.
#[test]
fn the_twin_of_a_fault_of_the_kernel_s_scope_is_the_run_the_system_alone_makes_of_it() {
    for kind in [
        FaultKind::Stored,
        FaultKind::WrongStep,
        FaultKind::WrongCoordinator,
        FaultKind::WrongMember,
        FaultKind::EndsEarly,
        FaultKind::Kernel,
    ] {
        let list = List::new(kind).unwrap();
        let count = list.count();
        for index in [0, count / 3, count - 1] {
            let one: OneFault = list.get(index).unwrap();
            let typed = crate::trial::typing(136, index, one.clean);
            let built = crate::trial::run_typed(&one, &typed).unwrap();
            let fault = ScopedFault::Kernel(one);
            let alone = twin(&fault, &typed).unwrap().unwrap();
            assert_eq!(alone.kernel.order, built.order, "{kind:?} {index}");
            assert_eq!(alone.kernel.periods.len(), built.periods.len());
            for (with, without) in alone.kernel.periods.iter().zip(&built.periods) {
                let mut with = with.clone();
                let mut without = without.clone();
                with.touched.clear();
                without.touched.clear();
                assert_eq!(with, without, "{kind:?} {index}");
            }
            for note in &alone.program {
                assert!(note.ran.is_empty() && note.end.is_empty() && !note.kernel.is_empty());
            }
        }
    }
}

#[test]
fn a_wrong_observer_s_look_runs_after_exactly_the_ring_s_other_looks_its_fault_names() {
    for seat in Seat::ALL {
        for look in Look::ALL {
            for before in Before::all() {
                let fault = ScopedFault::Program {
                    clean: Clean::One,
                    what: ProgramWhat::WrongObserver {
                        seat,
                        code: ScopedCode::new(Kind::Code, 0, NonZeroU8::new(1).unwrap()),
                        look,
                        answers: [Lie::Clear; 4],
                        before,
                    },
                };
                let run = run_typed(&fault, &Typed::none().choosing_first()).unwrap();
                let looks: Vec<Seat> = run.program[1]
                    .ran
                    .iter()
                    .filter_map(|outcome| match (outcome.entry, look) {
                        (ProgramEntry::FirstLook(one), Look::First)
                        | (ProgramEntry::SecondLook(one), Look::Second) => Some(one),
                        _ => None,
                    })
                    .collect();
                let at = looks.iter().position(|one| *one == seat).unwrap();
                let others = || Seat::ALL.into_iter().filter(|one| *one != seat);
                let want_before: Vec<Seat> =
                    others().filter(|one| before.has(seat, *one)).collect();
                let want_after: Vec<Seat> =
                    others().filter(|one| !before.has(seat, *one)).collect();
                assert_eq!(looks[..at], want_before[..], "{seat:?} {look:?} {before:?}");
                assert_eq!(
                    looks[at + 1..],
                    want_after[..],
                    "{seat:?} {look:?} {before:?}"
                );
            }
        }
    }
}

#[test]
fn a_hand_inside_the_doing_lands_on_the_stage_and_a_landing_in_its_piece() {
    let typed = Typed::none().choosing_first();
    let turned = ProgramByte::new(Name::Head, 0, NonZeroU8::new(1).unwrap()).unwrap();
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(turned),
            at: ScopedPlace::Within(crate::scoped::place::ScopedWithin::StageBeforeStep),
        },
    };
    let run = run_typed(&fault, &typed).unwrap();
    let doing = run.program[1]
        .ran
        .iter()
        .find(|outcome| outcome.entry == ProgramEntry::Doing)
        .unwrap();
    assert!(doing.hand.is_landed());
    // A count of one key with no bytes: the step is handed one key nobody typed. The
    // counter's first step, in period 2: chosen in period 1, it is shown from round 1.
    let slot = Round::new(1).slot();
    let value = run.program[1].at_end(Name::Bytes(slot)).unwrap();
    let value = sos_parts::program::value::state_of(&value.try_into().unwrap());
    let counter = sos_parts::program::Counter::read(&value);
    assert_eq!(counter, sos_parts::program::Counter::new(1, 1));
    let wrong = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::WrongStep {
            code: ScopedCode::new(Kind::PageTable, 2, NonZeroU8::new(9).unwrap()),
            leave: super::super::one::StepLeave::NotTheStep,
        },
    };
    let run = run_typed(&wrong, &typed).unwrap();
    let doing = run.program[1]
        .ran
        .iter()
        .find(|outcome| outcome.entry == ProgramEntry::Doing)
        .unwrap();
    assert!(doing.landed.is_landed());
    assert_eq!(doing.not_entered, None);
    // Its result turned is copied and recorded, a glitch of the program's; the page table
    // is put right in the same period's repair, and the doing of the period after runs.
    let value = run.program[1].at_end(Name::Bytes(slot)).unwrap();
    let mut want = sos_parts::program::Counter::new(1, 0).value().encode();
    want[0] = !want[0];
    assert!(value == want.as_slice());
    assert_eq!(run.program[1].recorded(), Some(Round::new(1)));
    assert!(run.program[2].gates[0].stepped);
}
