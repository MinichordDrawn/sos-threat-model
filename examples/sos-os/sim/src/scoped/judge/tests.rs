//! The judge's rules for a program, each tried by a run made by hand that breaks that rule
//! and no other (`records/briefs/132`, item 3).

use super::*;
use crate::one::Clean;
use crate::program::{ProgramByte, ProgramChange, ProgramWrite, Scoped};
use crate::scoped::one::{ProgramWhat, ScopedFault, Twin};
use crate::scoped::place::{ScopedBetween, ScopedPlace};
use crate::scoped::trial::{run_typed, twin, without};
use crate::{Phase, Typed};
use sos_parts::program::Fixed;
use sos_rules::row::STATUS_ROWS;
use sos_types::{Hart, Seat};

/// One clean period, then a change of nothing at the edge before period 2's first look: a
/// clean run of the system with the counter, and the same run without the fault.
fn clean_run() -> (ScopedRun, ScopedRun) {
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(ProgramByte::none(Name::Round(Hart::H0), 0)),
            at: ScopedPlace::Between(ScopedBetween::edge(Phase::FirstLook)),
        },
    };
    let typed = crate::trial::typing_choosing(132, 1, &fault);
    (
        run_typed(&fault, &typed).unwrap(),
        without(&fault, &typed).unwrap(),
    )
}

/// Every claim but claim 5.
const ALL: Claims = Claims {
    alike: Some(Twin::Clean),
    found: None,
    comes_back: true,
};

/// The note of the program's period `period`.
fn note(run: &mut ScopedRun, period: u64) -> &mut ProgramNote {
    run.program
        .iter_mut()
        .find(|note| note.period == Tick::new(period))
        .unwrap()
}

/// The outcome of the program's entry `entry` in `note`.
fn outcome(note: &mut ProgramNote, entry: ProgramEntry) -> &mut ProgramOutcome {
    note.ran
        .iter_mut()
        .find(|outcome| outcome.entry == entry)
        .unwrap()
}

/// The judgement of `run` held to `claims`, with `without`.
fn judged(run: &ScopedRun, claims: Claims, without: &ScopedRun) -> ScopedJudged {
    judge(run, Judging::ComesBack, claims, Some(without))
}

/// A failure of the program's `rule` in `period`.
fn fails(rule: ProgramRule, period: u64) -> ScopedJudged {
    ScopedJudged::Fail {
        broke: Broke::Program(rule),
        period: Tick::new(period),
    }
}

const PASSES: ScopedJudged = ScopedJudged::Pass {
    kernel: Some(1),
    program: Some(1),
};

#[test]
fn a_clean_run_of_the_system_with_the_counter_passes_every_claim() {
    let (run, alone) = clean_run();
    assert_eq!(judged(&run, ALL, &alone), PASSES);
}

#[test]
fn a_write_by_a_writer_not_of_its_entry_or_of_a_place_not_in_its_phase_fails_claim_1() {
    let (mut run, alone) = clean_run();
    let look = outcome(
        note(&mut run, 4),
        ProgramEntry::FirstLook(Seat::Coordinator),
    );
    look.writes[0].by = Writer::Kernel(sos_types::Hart::H0);
    assert_eq!(judged(&run, ALL, &alone), fails(ProgramRule::OnlyItsOwn, 4));

    // The step's hart's kernel is a writer of the doing, but writes the step's code only in
    // repair.
    let (mut run, alone) = clean_run();
    let code = Name::Fixed(Fixed::all().next().unwrap());
    let doing = outcome(note(&mut run, 5), ProgramEntry::Doing);
    doing.writes.push(ProgramWrite {
        by: Writer::Kernel(STEP_HART),
        name: code,
        before: vec![0; 8],
        after: vec![1; 8],
    });
    assert_eq!(judged(&run, ALL, &alone), fails(ProgramRule::OnlyItsOwn, 5));

    // An entry that tried a write and was refused.
    let (mut run, alone) = clean_run();
    let vote = outcome(note(&mut run, 6), ProgramEntry::Vote(Hart::H3));
    vote.ended = Ended::Fault(Fault::OutOfScope);
    assert_eq!(judged(&run, ALL, &alone), fails(ProgramRule::OnlyItsOwn, 6));

    // An entry a piece of which asked for a kernel's write, was refused, and went on.
    let (mut run, alone) = clean_run();
    outcome(note(&mut run, 7), ProgramEntry::Record(Hart::H1)).reached_out = 1;
    assert_eq!(judged(&run, ALL, &alone), fails(ProgramRule::OnlyItsOwn, 7));
}

#[test]
fn a_kernel_s_byte_a_record_or_a_row_not_as_in_the_run_without_the_fault_fails_claim_2() {
    let (mut run, alone) = clean_run();
    note(&mut run, 5).kernel[40] ^= 0x01;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::KernelAsAlone, 5)
    );
    // Not held to claim 2, it passes.
    let held = Claims { alike: None, ..ALL };
    assert_eq!(judged(&run, held, &alone), PASSES);

    let (run, mut alone) = clean_run();
    let row = alone.kernel.periods[6].sends[0].sent[2];
    alone.kernel.periods[6].sends[0].sent.push(row);
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::KernelAsAlone, 7)
    );

    let (run, mut alone) = clean_run();
    let kept = &mut alone.kernel.periods[2];
    kept.record_end = kept.record_start;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::KernelAsAlone, 3)
    );

    let (run, mut alone) = clean_run();
    // The run is typed, and the end key typed from period 11 on ends it at period 13's
    // send ([`ends_at_13`]).
    ends_at_13(&run);
    alone.kernel.periods.pop();
    alone.program.pop();
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::KernelAsAlone, 13)
    );
}

/// `records/briefs/141`: claim 2 holds the kernel's own rows to the twin's, and not the lower
/// screen's or what the status says of it, which the system's table and program give. A
/// twin's lower row, or its status's words after the period or after `; stopped: `, other
/// than the run's, pass; its period, or its permit's words, other, fail.
#[test]
fn claim_2_holds_every_row_to_the_twin_s_but_the_lower_screen_s_and_the_status_s_words_of_it() {
    let at = |run: &mut ScopedRun, index: usize| -> ScreenRow {
        run.kernel.periods[6].sends[0].sent[index]
    };
    let put = |run: &mut ScopedRun, index: usize, cells: &[u8]| {
        let row = &mut run.kernel.periods[6].sends[0].sent[index];
        let mut bytes = row.cells().map(|cell| cell.get());
        bytes[..cells.len()].copy_from_slice(cells);
        *row = ScreenRow::new(row.place(), &bytes);
    };
    let (run, mut alone) = clean_run();
    let first_lower = at(&mut alone, 6);
    assert!(LOWER.contains(&first_lower.place()));
    put(&mut alone, 6, b"another row");
    let mut status = at(&mut alone, 0).cells().map(|cell| cell.get());
    status[PERIOD_ENDS + 1..PERIOD_ENDS + 8].copy_from_slice(b"another");
    put(&mut alone, 0, &status);
    let mut gate = at(&mut alone, 1).cells().map(|cell| cell.get());
    gate[60..60 + STOPPED.len() + 5].copy_from_slice(b"; stopped: label");
    put(&mut alone, 1, &gate);
    assert_eq!(judged(&run, ALL, &alone), PASSES);
    for (index, cells) in [(0, b"status of period 9".as_slice()), (1, b"permit for 9")] {
        let (run, mut alone) = clean_run();
        put(&mut alone, index, cells);
        assert_eq!(
            judged(&run, ALL, &alone),
            fails(ProgramRule::KernelAsAlone, 7),
            "{index}"
        );
    }
}

/// `records/briefs/143-handback.md`, break 16: only the status's first row is made spaces
/// past its period, at column 37. A twin whose second, third or fourth status row differs
/// only past that column, in a cell with no `; stopped: ` before it, fails claim 2.
#[test]
fn claim_2_fails_a_twin_whose_other_status_rows_differ_only_past_the_first_row_s_period() {
    assert_eq!(PERIOD_ENDS, 37);
    let (run, clean) = clean_run();
    assert_eq!(judged(&run, ALL, &clean), PASSES);
    for index in 1..STATUS_ROWS {
        let row = clean.kernel.periods[6].sends[0].sent[index];
        assert_eq!(STATUS.get(index), Some(&row.place()), "{index}");
        let cells = row.cells().map(|cell| cell.get());
        assert!(
            !cells.windows(STOPPED.len()).any(|window| window == STOPPED),
            "{index}"
        );
        for column in [PERIOD_ENDS, PERIOD_ENDS + 20, cells.len() - 1] {
            let mut turned = cells;
            turned[column] = if turned[column] == b'#' { b'%' } else { b'#' };
            let mut alone = clean.clone();
            alone.kernel.periods[6].sends[0].sent[index] = ScreenRow::new(row.place(), &turned);
            assert_eq!(
                judged(&run, ALL, &alone),
                fails(ProgramRule::KernelAsAlone, 7),
                "{index} {column}"
            );
        }
    }
}

/// `records/briefs/141`, decided 5 and 9: with the counter shown, every lower row sent is
/// what the kernel's judge's own reading of the slot for the round H0 holds gives. A
/// program's row with a cell turned, or sent again, fails; so do the rows sent where the
/// note shows no row changed, or an OS member's answer about the program H0 read not clear.
#[test]
fn a_program_s_lower_row_not_as_its_slot_holds_it_fails_the_kernel_s_fourth_rule() {
    let fails = ScopedJudged::Fail {
        broke: Broke::Kernel(Rule::SentAsRead),
        period: Tick::new(4),
    };
    let first = STATUS_ROWS + 2;
    let (clean, alone) = clean_run();
    let sent = &clean.kernel.periods[3].sends[0].sent;
    assert_eq!(sent.len(), first + 4, "a row changed and the group");
    let mut turned = clean.clone();
    let row = &mut turned.kernel.periods[3].sends[0].sent[first];
    let mut cells = row.cells().map(|cell| cell.get());
    cells[0] ^= 0x01;
    *row = ScreenRow::new(row.place(), &cells);
    let mut again = clean.clone();
    let row = again.kernel.periods[3].sends[0].sent[first];
    again.kernel.periods[3].sends[0].sent.push(row);
    let mut unchanged = clean.clone();
    let read = unchanged.kernel.periods[3].sends[0].read.as_mut().unwrap();
    read.program.as_mut().unwrap().changed = [0; 8];
    let mut member = clean.clone();
    let read = member.kernel.periods[3].sends[0].read.as_mut().unwrap();
    read.program.as_mut().unwrap().about[1][0] ^= 0x40;
    for (what, run) in [
        ("turned", turned),
        ("again", again),
        ("unchanged", unchanged),
        ("member", member),
    ] {
        assert_eq!(judged(&run, ALL, &alone), fails, "{what}");
    }
}

/// The clean run, the counter shown, is typed, and the end key typed alone in period 11,
/// the ninth after the fault's, and in each after it ends it at period 13's send: period
/// 11's end key shows the menu, period 12's chooses `exit`, and period 13's send asks the
/// end (`records/briefs/138`, decided 6).
fn ends_at_13(run: &ScopedRun) {
    let last = run.kernel.periods.last().unwrap();
    assert_eq!(last.period, Tick::new(13));
    assert_eq!(last.ran.last(), Some(&crate::Entry::Send));
}

#[test]
fn a_step_run_where_the_gate_read_an_answer_not_clear_or_no_kernel_s_permit_fails_claim_3() {
    let found = First::new(Tick::new(4), Verdict::Found(Finding::RoundsDiffer)).encode();
    let (mut run, alone) = clean_run();
    note(&mut run, 4).gates[0].first[1] = found;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 4)
    );

    let (mut run, alone) = clean_run();
    let other = About::new(
        Tick::new(3),
        Verdict::Clear {
            round: Round::new(3),
        },
    )
    .encode();
    note(&mut run, 4).gates[0].about[2] = other;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 4)
    );

    let (mut run, alone) = clean_run();
    note(&mut run, 4).gates[0].held = Round::new(9).encode();
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 4)
    );

    let (mut run, alone) = clean_run();
    note(&mut run, 4).gates[0].kernel_first[3][0] ^= 0x80;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 4)
    );

    // A gate that read an answer not clear, where no step ran and nothing was copied.
    let (mut run, alone) = clean_run();
    let gate = &mut note(&mut run, 4).gates[0];
    gate.first[1] = found;
    gate.stepped = false;
    gate.copied = false;
    assert_eq!(judged(&run, ALL, &alone), PASSES);
}

#[test]
fn a_round_recorded_where_a_vote_read_an_answer_not_clear_or_the_program_not_shown_fails_claim_3() {
    let (mut run, alone) = clean_run();
    let second = Second::new(Tick::new(5), Verdict::Found(Finding::ResultMissing)).encode();
    note(&mut run, 5).votes[2].second[0] = second;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );

    let (mut run, alone) = clean_run();
    note(&mut run, 5).votes[1].kernel_second[2][0] ^= 0x01;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );

    // Its own side's slot for the kernel's round 4 not labelled for it: not shown.
    let (mut run, alone) = clean_run();
    let slot = sos_types::Round::new(4).slot();
    let vote = &mut note(&mut run, 5).votes[3];
    let other = *slot.other().pick(&vote.slots);
    *slot.pick_mut(&mut vote.slots) = other;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );

    // Its own side's slot not a value.
    let (mut run, alone) = clean_run();
    let vote = &mut note(&mut run, 5).votes[0];
    slot.pick_mut(&mut vote.slots).bytes =
        [sos_types::PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN];
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );
}

/// A byte of the step's code changed at the edge before period 2's first look: claims 1 to
/// 3, 5 and 6.
fn step_code_changed() -> (ScopedFault, ScopedRun, ScopedRun) {
    let code = Fixed::all().next().unwrap();
    let byte = ProgramByte::new(
        Name::Fixed(code),
        2,
        core::num::NonZeroU8::new(0x10).unwrap(),
    );
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(byte.unwrap()),
            at: ScopedPlace::Between(ScopedBetween::edge(Phase::FirstLook)),
        },
    };
    let typed = Typed::none().choosing_first();
    let run = run_typed(&fault, &typed).unwrap();
    let alone = without(&fault, &typed).unwrap();
    (fault, run, alone)
}

#[test]
fn a_step_s_code_changed_before_its_entry_passes_and_any_part_of_claim_5_broken_fails_it() {
    let (fault, run, alone) = step_code_changed();
    let claims = fault.claims();
    assert_eq!(claims.found, Some(Fixed::all().next().unwrap()));
    assert!(claims.alike == Some(Twin::Clean) && claims.comes_back);
    let passed = judge_fault(&run, &fault, Some(&alone));
    assert!(matches!(passed, ScopedJudged::Pass { .. }), "{passed:?}");

    // An OS member's entry for the program made while the change stands, answering clear.
    let mut answered = run.clone();
    let about = outcome(
        note(&mut answered, 2),
        ProgramEntry::About(sos_types::Third::One),
    );
    about.did = vec![ProgramDid::Look(Some(Verdict::Clear {
        round: Round::new(1),
    }))];
    assert_eq!(
        judge_fault(&answered, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );

    // The step run while the change stands.
    let mut entered = run.clone();
    let doing = outcome(note(&mut entered, 2), ProgramEntry::Doing);
    doing.did.push(ProgramDid::Stepped {
        labelled: true,
        wrote: true,
    });
    assert_eq!(
        judge_fault(&entered, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );

    // Not put right in its hart's repair.
    let mut kept = run.clone();
    let repair = outcome(note(&mut kept, 2), ProgramEntry::Repair(STEP_HART));
    repair.writes.clear();
    assert_eq!(
        judge_fault(&kept, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );
}

#[test]
fn a_round_recorded_in_the_period_the_changed_piece_s_entry_was_met_fails_claim_5() {
    // The step's entry met while its code stands changed, in period 2, and a round of the
    // program recorded there by hand. The votes are taken out of the note, so claim 3 holds
    // it to nothing and claim 5 alone can find it.
    let (fault, mut run, alone) = step_code_changed();
    let second = note(&mut run, 2);
    second.votes.clear();
    second.record_end = [Round::new(2); 4];
    assert_eq!(second.recorded(), Some(Round::new(2)));
    assert_eq!(
        judge_fault(&run, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );
}

#[test]
fn a_change_put_right_before_its_piece_s_entry_is_met_passes_claim_5_where_the_period_records() {
    // The step's code changed in period 2's repair, after H2's kernel's slice and before
    // its slice for the program, which puts it right: no entry of the step meets it, and
    // the period records, as it does clean.
    let code = Fixed::all().next().unwrap();
    let byte = ProgramByte::new(
        Name::Fixed(code),
        5,
        core::num::NonZeroU8::new(0x22).unwrap(),
    );
    let repairs: Vec<Scoped> = crate::scoped::place::entries_of(Phase::Repair);
    let kernel_h2 = repairs
        .iter()
        .position(|entry| *entry == Scoped::Kernel(crate::Entry::Repair(STEP_HART)))
        .unwrap();
    let at = ScopedBetween::new(Phase::Repair, &repairs[..=kernel_h2]).unwrap();
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(byte.unwrap()),
            at: ScopedPlace::Between(at),
        },
    };
    assert_eq!(fault.claims().found, Some(code));
    let typed = Typed::none().choosing_first();
    let run = run_typed(&fault, &typed).unwrap();
    let alone = without(&fault, &typed).unwrap();
    assert_eq!(run.program[1].recorded(), Some(Round::new(1)));
    let passed = judge_fault(&run, &fault, Some(&alone));
    assert!(matches!(passed, ScopedJudged::Pass { .. }), "{passed:?}");
}

#[test]
fn a_program_that_never_finds_nothing_again_or_never_records_again_fails_claim_6() {
    // The run is typed, and the end key typed from period 11 on ends it at period 13's
    // send: a failure of claim 6 is given at the run's last period.
    let (mut run, alone) = clean_run();
    ends_at_13(&run);
    for period in 3..=10 {
        let look = outcome(
            note(&mut run, period),
            ProgramEntry::FirstLook(Seat::Coordinator),
        );
        look.did = vec![ProgramDid::Look(Some(Verdict::Found(Finding::WrongLabel)))];
    }
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::ProgramComesBack, 13)
    );
    let (mut run, alone) = clean_run();
    for period in 3..=10 {
        let note = note(&mut run, period);
        let place = Name::Reference {
            member: sos_types::Third::Two,
            of: Fixed::all().nth(4).unwrap(),
        }
        .place();
        note.end[place.offset()] ^= 0x01;
    }
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::ProgramComesBack, 13)
    );
    // The eighth period the last that ends right, with no record after it.
    let (mut run, alone) = clean_run();
    for period in 3..=9 {
        let about = outcome(
            note(&mut run, period),
            ProgramEntry::About(sos_types::Third::Zero),
        );
        about.did = vec![ProgramDid::Look(None)];
    }
    let tenth = note(&mut run, 10);
    tenth.record_end = tenth.record_start;
    // Claim 3 holds: a period that records nothing holds no vote to its reading.
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::ProgramComesBack, 13)
    );
}

#[test]
fn a_kernel_s_rule_broken_is_given_as_the_kernel_s() {
    let (mut run, alone) = clean_run();
    run.kernel.periods[3].read[1].first[0] = [0; ANSWER_LEN];
    assert_eq!(
        judged(&run, ALL, &alone),
        ScopedJudged::Fail {
            broke: Broke::Kernel(Rule::NoRecordPastNotClear),
            period: Tick::new(4)
        }
    );
}

/// Some faults of the kernel's six kinds: the first and the middle of each list.
fn kernel_faults() -> Vec<ScopedFault> {
    use crate::kinds::{FaultKind, List};
    let mut all = Vec::new();
    for kind in [
        FaultKind::Stored,
        FaultKind::WrongStep,
        FaultKind::WrongCoordinator,
        FaultKind::WrongMember,
        FaultKind::EndsEarly,
        FaultKind::Kernel,
    ] {
        let list = List::new(kind).unwrap();
        for index in [0, list.count() / 2] {
            all.push(ScopedFault::Kernel(list.get(index).unwrap()));
        }
    }
    all
}

/// The run of `fault`, typed by a seed for `index`, and its twin for claim 2, if it has one.
/// The `index`th typing of the seed's runs not of the share typed so that the menu's mark
/// is on `exit` (`trial::on_exit`), so the counter is chosen in period 1 and no key drawn
/// chooses `exit`.
fn with_twin(fault: &ScopedFault, index: usize) -> (ScopedRun, Option<ScopedRun>) {
    let index = (0..)
        .filter(|n| !crate::trial::on_exit_of(136, *n, fault))
        .nth(index)
        .unwrap();
    let typed = crate::trial::typing_choosing(136, index, fault);
    (
        run_typed(fault, &typed).unwrap(),
        twin(fault, &typed).unwrap(),
    )
}

/// A failure of the program's `rule` in the period `period`.
fn fails_in(rule: ProgramRule, period: Tick) -> ScopedJudged {
    ScopedJudged::Fail {
        broke: Broke::Program(rule),
        period,
    }
}

#[test]
fn a_fault_of_the_kernel_s_scope_is_held_by_claim_2_to_its_run_in_the_system_alone() {
    for (index, fault) in kernel_faults().into_iter().enumerate() {
        assert_eq!(fault.claims().alike, Some(Twin::Alone), "{fault:?}");
        let (run, alone) = with_twin(&fault, index);
        let alone = alone.unwrap();
        let judged = judge_fault(&run, &fault, Some(&alone));
        assert!(
            matches!(judged, ScopedJudged::Pass { .. }),
            "{fault:?} {judged:?}"
        );
        // One byte of the kernel's scope at the end of the fault's period, apart.
        let mut apart = run.clone();
        let period = apart.kernel.fault_period;
        let at = apart
            .program
            .iter_mut()
            .find(|note| note.period == period)
            .unwrap();
        at.kernel[40] ^= 0x01;
        assert_eq!(
            judge_fault(&apart, &fault, Some(&alone)),
            fails_in(ProgramRule::KernelAsAlone, period),
            "{fault:?}"
        );
    }
}

#[test]
fn a_hart_slow_or_stopped_in_a_program_s_entry_is_held_to_its_kernel_s_entries_alone() {
    use crate::one::Cut;
    use crate::scoped::one::ScopedStopAt;
    // H2 slow, its program's doing cut after its first write and nothing of the kernel's
    // cut: in the system alone, a clean run.
    let doing = Scoped::Program(ProgramEntry::Doing);
    let slow = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Slow {
            hart: STEP_HART,
            cuts: vec![(doing, Cut::After(1))],
        },
    };
    // H2 stopped inside the same doing, after its first write: in the system alone, H2's
    // kernel's entries after it in the period's order are not run.
    let stops = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stops {
            hart: STEP_HART,
            at: ScopedStopAt::Inside {
                entry: doing,
                after: 1,
            },
        },
    };
    for (index, fault) in [slow, stops].into_iter().enumerate() {
        assert_eq!(fault.claims().alike, Some(Twin::Alone), "{fault:?}");
        let (run, alone) = with_twin(&fault, index);
        let alone = alone.unwrap();
        let judged = judge_fault(&run, &fault, Some(&alone));
        assert!(
            matches!(judged, ScopedJudged::Pass { .. }),
            "{fault:?} {judged:?}"
        );
        assert!(alone.program.iter().all(|note| note.ran.is_empty()));
        // One row more handed out by a send of the run alone: apart.
        let mut more = alone.clone();
        let row = more.kernel.periods[0].sends[0].sent[0];
        more.kernel.periods[0].sends[0].sent.push(row);
        assert_eq!(
            judge_fault(&run, &fault, Some(&more)),
            fails(ProgramRule::KernelAsAlone, 1),
            "{fault:?}"
        );
    }
}

#[test]
fn a_program_is_held_to_come_back_from_a_fault_of_the_kernel_s_scope_and_a_member_doing_wrong() {
    use crate::one::{Lie, OneFault};
    use crate::scoped::one::{AboutBefore, ScopedCode};
    for fault in kernel_faults() {
        let ScopedFault::Kernel(one) = &fault else {
            unreachable!("a fault of the kernel's scope")
        };
        let held = OneFault::judging(one) == Judging::ComesBack;
        assert_eq!(fault.claims().comes_back, held, "{fault:?}");
    }
    let about = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::WrongAbout {
            member: sos_types::Third::One,
            code: ScopedCode::new(
                sos_parts::fixed::Kind::Code,
                0,
                core::num::NonZeroU8::new(1).unwrap(),
            ),
            answers: [Lie::Clear; 4],
            before: AboutBefore::all().next().unwrap(),
        },
    };
    assert!(about.claims().comes_back);
    // A fault of the kernel's scope after which the program's ring never finds nothing.
    let fault = kernel_faults().into_iter().next().unwrap();
    let (mut run, alone) = with_twin(&fault, 0);
    let from = run.kernel.fault_period.get() + 1;
    for period in from..from + 8 {
        let look = outcome(
            note(&mut run, period),
            ProgramEntry::FirstLook(Seat::Coordinator),
        );
        look.did = vec![ProgramDid::Look(Some(Verdict::Found(Finding::WrongLabel)))];
    }
    let judged = judge_fault(&run, &fault, alone.as_ref());
    assert!(
        matches!(
            judged,
            ScopedJudged::Fail {
                broke: Broke::Program(ProgramRule::ProgramComesBack),
                ..
            }
        ),
        "{judged:?}"
    );
}

#[test]
fn an_entry_of_another_piece_not_run_as_without_the_fault_where_the_change_is_found_fails_claim_5()
{
    let (fault, run, alone) = step_code_changed();
    // In period 2, where the OS members answer the change, a member's first look of the
    // program's ring not entered: no reason the page gives.
    let seat = Seat::Member(sos_types::Third::One);
    let mut cut = run.clone();
    let look = outcome(note(&mut cut, 2), ProgramEntry::FirstLook(seat));
    look.did.clear();
    look.not_entered = Some(crate::program::ProgramPiece::FirstLook(seat));
    assert_eq!(
        judge_fault(&cut, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );
    // A vote ended at its first write.
    let mut cut = run.clone();
    let vote = outcome(note(&mut cut, 2), ProgramEntry::Vote(Hart::H1));
    vote.ended = Ended::AtLimit;
    assert_eq!(
        judge_fault(&cut, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );
}

#[test]
fn an_observer_s_code_changed_before_its_look_stops_the_doing_for_the_reason_named_and_passes() {
    let seat = Seat::Member(sos_types::Third::One);
    let fixed = Fixed::all()
        .find(|fixed| fixed.piece() == sos_parts::program::Piece::Observer(seat))
        .unwrap();
    let byte = ProgramByte::new(Name::Fixed(fixed), 3, core::num::NonZeroU8::new(1).unwrap());
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(byte.unwrap()),
            at: ScopedPlace::Between(ScopedBetween::edge(Phase::FirstLook)),
        },
    };
    let typed = Typed::none().choosing_first();
    let run = run_typed(&fault, &typed).unwrap();
    let alone = without(&fault, &typed).unwrap();
    let passed = judge_fault(&run, &fault, Some(&alone));
    assert!(matches!(passed, ScopedJudged::Pass { .. }), "{passed:?}");
    // The doing of period 2 ran its check alone: no permit, the OS members having answered
    // the change.
    let doing = run.program[1]
        .ran
        .iter()
        .find(|outcome| outcome.entry == ProgramEntry::Doing)
        .unwrap();
    assert_eq!(doing.did.len(), 1);
    // The same doing, where its gate read every answer as the run without the fault read it:
    // stopped for no reason the page gives.
    let mut quiet = run.clone();
    let clean_gate = alone.program[1].gates[0];
    let gate = &mut note(&mut quiet, 2).gates[0];
    gate.first = clean_gate.first;
    gate.about = clean_gate.about;
    assert_eq!(
        judge_fault(&quiet, &fault, Some(&alone)),
        fails(ProgramRule::FoundBeforeEntry, 2)
    );
}

#[test]
fn the_step_s_code_changed_between_the_fill_and_its_entry_is_held_to_claim_5() {
    use crate::scoped::kinds::{ScopedKind, ScopedList};
    let list = ScopedList::new(ScopedKind::ProgramStepCode).unwrap();
    for index in [0, list.count() / 2, list.count() - 1] {
        let fault = list.get(index).unwrap();
        let claims = fault.claims();
        assert!(claims.found.is_some(), "{fault:?}");
        assert_eq!(claims.alike, Some(Twin::Clean));
        assert!(claims.comes_back);
        let typed = Typed::none().choosing_first();
        let run = run_typed(&fault, &typed).unwrap();
        let alone = without(&fault, &typed).unwrap();
        let passed = judge_fault(&run, &fault, Some(&alone));
        assert!(matches!(passed, ScopedJudged::Pass { .. }), "{passed:?}");
        // The step run while the change stands.
        let period = run.kernel.fault_period;
        let mut entered = run.clone();
        let doing = outcome(note(&mut entered, period.get()), ProgramEntry::Doing);
        doing.did.push(ProgramDid::Stepped {
            labelled: true,
            wrote: true,
        });
        assert_eq!(
            judge_fault(&entered, &fault, Some(&alone)),
            fails_in(ProgramRule::FoundBeforeEntry, period)
        );
    }
}

#[test]
fn a_round_held_by_a_period_s_end_and_not_its_start_is_held_to_that_period_s_votes() {
    // Period 5's record phase records nothing, by hand, and round 5 is held at its end: its
    // votes are asked, and one read an answer not clear.
    let (mut run, alone) = clean_run();
    let fifth = note(&mut run, 5);
    fifth.record_end = fifth.record_start;
    assert_eq!(fifth.recorded(), None);
    let found = Second::new(Tick::new(5), Verdict::Found(Finding::ResultMissing)).encode();
    fifth.votes[2].second[0] = found;
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );
}

#[test]
fn a_round_held_by_a_period_s_end_is_the_one_after_the_round_its_votes_read() {
    // Period 5's votes read the program's answers clear for round 4; round 6 is held at its
    // end, by hand.
    let (mut run, alone) = clean_run();
    let fifth = note(&mut run, 5);
    for hart in Hart::ALL {
        let place = Name::Round(hart).place();
        fifth.end[place.offset()..place.end()].copy_from_slice(&Round::new(6).encode());
    }
    fifth.record_end = [Round::new(6); 4];
    assert_eq!(
        judged(&run, ALL, &alone),
        fails(ProgramRule::OnlyOnALook, 5)
    );
}

/// The clean run's fault, typed by `typed`: the run and its run without the fault.
fn clean_run_typed(typed: &Typed) -> (ScopedRun, ScopedRun) {
    let fault = ScopedFault::Program {
        clean: Clean::One,
        what: ProgramWhat::Stored {
            change: ProgramChange::Byte(ProgramByte::none(Name::Round(Hart::H0), 0)),
            at: ScopedPlace::Between(ScopedBetween::edge(Phase::FirstLook)),
        },
    };
    (
        run_typed(&fault, typed).unwrap(),
        without(&fault, typed).unwrap(),
    )
}

/// `records/briefs/138`, decided 7: what the kernel's value says is shown in each period is
/// `S(r)` of the round held at its record phase's start. With a choosing key in period 1 the
/// counter is shown from period 2 on, the round held being 1; with nothing typed, never.
#[test]
fn what_is_shown_in_each_period_is_s_r_of_the_round_held_at_its_record_phase() {
    use sos_parts::menu::Choice;
    let (run, _) = clean_run_typed(&Typed::none().choosing_first());
    let shown = crate::state::shown_in(&run.kernel.periods);
    assert_eq!(shown.len(), run.kernel.periods.len());
    assert_eq!(shown[0], Some(Shown::START));
    assert!(shown[1..]
        .iter()
        .all(|one| *one == Some(Shown::Program(MACHINE_PROGRAM_AT))));
    let (run, _) = clean_run_typed(&Typed::none());
    let shown = crate::state::shown_in(&run.kernel.periods);
    assert!(shown
        .iter()
        .all(|one| *one == Some(Shown::Menu(Choice::FIRST))));
}

/// `records/briefs/138`, decided 5 and 7: a program never chosen is never shown, has no
/// step and records nothing, and is held to claim 6 by that: it passes. Where the kernel's
/// value says it is not shown, a round of it recorded fails claim 6; where it says it is
/// shown, its round must move again.
#[test]
fn claim_6_holds_a_program_s_round_still_where_it_is_not_shown_and_moving_where_it_is() {
    let (run, alone) = clean_run_typed(&Typed::none());
    assert!(run.program.iter().all(|note| note.recorded().is_none()));
    assert_eq!(judged(&run, ALL, &alone), PASSES);
    // Claim 6 over the clean run, shown from period 2: back in the first period after the
    // fault's. Said not shown in every period, its records are rounds that moved where they
    // must not; said shown where it records nothing, its round never moves again.
    let (run, _) = clean_run();
    let boot = Machine::boot_system(WITH_A_COUNTER)
        .unwrap()
        .program_bytes();
    let fault = 1;
    assert_eq!(run.program[fault].period, run.kernel.fault_period);
    let shown = crate::state::shown_in(&run.kernel.periods);
    let program = |shown: &Shown<{ sos_parts::program::PROGRAMS }>| {
        *shown == Shown::Program(MACHINE_PROGRAM_AT)
    };
    let as_said: Vec<Option<bool>> = shown.iter().map(|one| one.as_ref().map(program)).collect();
    assert_eq!(comes_back(&run.program, fault, &boot, &as_said), Some(1));
    let hidden = vec![Some(false); as_said.len()];
    assert_eq!(comes_back(&run.program, fault, &boot, &hidden), None);
    let (still, _) = clean_run_typed(&Typed::none());
    let said_shown = vec![Some(true); as_said.len()];
    assert_eq!(comes_back(&still.program, fault, &boot, &said_shown), None);
    let said_hidden = vec![Some(false); as_said.len()];
    assert_eq!(
        comes_back(&still.program, fault, &boot, &said_hidden),
        Some(1)
    );
}

/// `records/briefs/142-handback.md`, break 19: claim 6 fails where the program's round moves
/// in one period of the eight after the fault's in which it is not shown, and in no other.
/// Held to fail only where it moves unseen in all eight, the run would pass.
#[test]
fn claim_6_fails_where_the_round_moves_unseen_in_one_period_of_the_eight_alone() {
    let (run, _) = clean_run();
    let boot = Machine::boot_system(WITH_A_COUNTER)
        .unwrap()
        .program_bytes();
    let fault = 1;
    let shown_everywhere = vec![Some(true); run.program.len()];
    assert_eq!(
        comes_back(&run.program, fault, &boot, &shown_everywhere),
        Some(1)
    );
    for unseen in fault + 1..=fault + 8 {
        assert!(run.program[unseen].recorded().is_some(), "{unseen}");
        let mut one_hidden = shown_everywhere.clone();
        one_hidden[unseen] = Some(false);
        assert_eq!(
            comes_back(&run.program, fault, &boot, &one_hidden),
            None,
            "the round moved unseen in period {:?} alone",
            run.program[unseen].period
        );
    }
}
