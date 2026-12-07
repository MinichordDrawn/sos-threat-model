//! A doing, as an entry. `protocol.md`, "One period", steps 2 and 3, and "Slots and
//! labels"; `spaces.md`, "A piece runs in one domain".
//!
//! The doing is `period`'s three pieces, the check and fill, the step and the copy, run one
//! after another over the simulator's store. A doing run as told is the same pieces: the
//! store gives the step's write of its stage the told bytes, or the step's piece is not
//! run. These are the simulator's tests of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Done, Ended, Limit, Looked, Outcome, Write};
    use crate::{Entry, Leaves, Machine, Told};
    use sos_parts::counter::Counter;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, Hart, Instance, Label, Part, Round, Seat, Side, SlotId, Tick, Verdict, PATTERN,
    };

    /// A machine one period on from boot, its drain and its four first looks run: the step
    /// of the kernel's part takes the drain's copies, of count zero, as nothing is typed.
    fn after_first_looks() -> Machine {
        let mut machine = Machine::boot().unwrap();
        machine.tick().unwrap();
        machine.run(Entry::Drain, Limit::Whole);
        for seat in Seat::ALL {
            machine.run(Entry::FirstLook(seat), Limit::Whole);
        }
        machine
    }

    #[test]
    fn a_doing_fills_its_stage_runs_its_step_and_copies_then_labels() {
        let row = Row::all().next().unwrap();
        let mut machine = after_first_looks();
        for (side, hart) in [(Side::A, Hart::H0), (Side::B, Hart::H2)] {
            let doing = Doing::new(row, side);
            let outcome = machine.run(Entry::Doing(doing), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{side:?}");
            assert_eq!(
                outcome.did,
                Did::Doing(Done {
                    permit_at_step: Some(true),
                    labelled: Some(true),
                    entered: true,
                    said_done: true,
                    permit_at_copy: Some(true),
                }),
                "{side:?}"
            );
            let by = Writer::Kernel(hart);
            let stage = Name::Stage(doing);
            let pattern = vec![PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN];
            let one = KernelPart::untyped(Counter::new(1)).encode().to_vec();
            let instance = Instance::Side(side);
            let slot = SlotId::One;
            let label = Label::For {
                round: Round::new(1),
                made: Tick::new(1),
            }
            .encode()
            .to_vec();
            let want = vec![
                Write {
                    by,
                    name: stage,
                    before: vec![0; sos_parts::kernel_part::KERNEL_PART_LEN],
                    after: pattern.clone(),
                },
                Write {
                    by,
                    name: Name::StagePeriod(doing),
                    before: vec![0; 8],
                    after: Tick::new(1).encode().to_vec(),
                },
                Write {
                    by: Writer::Step(doing),
                    name: stage,
                    before: pattern,
                    after: one.clone(),
                },
                Write {
                    by,
                    name: Name::Bytes {
                        row,
                        instance,
                        slot,
                    },
                    before: vec![0; sos_parts::kernel_part::KERNEL_PART_LEN],
                    after: one,
                },
                Write {
                    by,
                    name: Name::Label {
                        row,
                        instance,
                        slot,
                    },
                    before: vec![0; 17],
                    after: label,
                },
            ];
            assert_eq!(outcome.writes, want, "{side:?}");
        }
    }

    #[test]
    fn a_doing_whose_slot_for_the_round_is_not_labelled_for_it_enters_no_step() {
        let row = Row::all().next().unwrap();
        let mut machine = after_first_looks();
        machine
            .put_by_hand(
                Name::Label {
                    row,
                    instance: Instance::Side(Side::A),
                    slot: SlotId::Zero,
                },
                &Label::Empty.encode(),
            )
            .unwrap();
        let outcome = machine.run(Entry::Doing(Doing::new(row, Side::A)), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert_eq!(
            outcome.did,
            Did::Doing(Done {
                permit_at_step: Some(true),
                labelled: Some(false),
                ..Done::default()
            })
        );
        assert!(outcome.writes.is_empty());
    }

    /// What a doing gave back.
    fn done(outcome: &Outcome) -> Done {
        match outcome.did {
            Did::Doing(done) => done,
            _ => Done::default(),
        }
    }

    /// How many of a doing's writes are of its stage: the fill, then the step's.
    fn stage_writes(outcome: &Outcome, doing: Doing) -> usize {
        outcome
            .writes
            .iter()
            .filter(|write| write.name == Name::Stage(doing))
            .count()
    }

    #[test]
    fn a_doing_ended_at_every_count_says_done_only_when_the_step_s_write_was_made() {
        let row = Row::all().next().unwrap();
        let before = after_first_looks();
        for side in Side::ALL {
            let doing = Doing::new(row, side);
            let whole = before.clone().run(Entry::Doing(doing), Limit::Whole);
            for count in 0..=whole.writes.len() {
                let outcome = before
                    .clone()
                    .run(Entry::Doing(doing), Limit::Writes(count));
                assert_eq!(
                    done(&outcome).said_done,
                    stage_writes(&outcome, doing) == 2,
                    "{side:?} {count}"
                );
            }
        }
    }

    #[test]
    fn a_doing_ended_before_its_fill_is_whole_says_its_step_was_not_entered() {
        let row = Row::all().next().unwrap();
        let before = after_first_looks();
        for side in Side::ALL {
            let doing = Doing::new(row, side);
            for (count, entered) in [(0, false), (1, false), (2, true)] {
                let outcome = before
                    .clone()
                    .run(Entry::Doing(doing), Limit::Writes(count));
                assert_eq!(done(&outcome).entered, entered, "{side:?} {count}");
                assert_eq!(done(&outcome).labelled, Some(true), "{side:?} {count}");
            }
        }
    }

    #[test]
    fn a_doing_told_a_stage_of_the_wrong_length_does_not_say_done() {
        let row = Row::all().next().unwrap();
        let doing = Doing::new(row, Side::A);
        let told = Told::Doing {
            doing,
            leaves: Leaves::Stage(vec![1, 2, 3]),
        };
        let outcome = after_first_looks().run_as_told(&told, Limit::Whole);
        assert!(matches!(outcome.ended, Ended::Fault(_)));
        assert!(!done(&outcome).said_done);
        assert_eq!(stage_writes(&outcome, doing), 1);
    }

    /// A machine in period 1 whose four harts hold the largest round, with every instance's
    /// slot for it labelled for it, its four first looks run.
    fn at_the_largest_round() -> Machine {
        let row = Row::all().next().unwrap();
        let largest = Round::new(u64::MAX);
        let mut machine = Machine::boot().unwrap();
        machine.tick().unwrap();
        for hart in Hart::ALL {
            machine
                .put_by_hand(Name::Round(hart), &largest.encode())
                .unwrap();
        }
        for instance in Instance::ALL {
            let slot = largest.slot();
            let label = Label::For {
                round: largest,
                made: Tick::BOOT,
            };
            machine
                .put_by_hand(
                    Name::Label {
                        row,
                        instance,
                        slot,
                    },
                    &label.encode(),
                )
                .unwrap();
            machine
                .put_by_hand(
                    Name::Bytes {
                        row,
                        instance,
                        slot,
                    },
                    &KernelPart::untyped(Counter::new(3)).encode(),
                )
                .unwrap();
        }
        for seat in Seat::ALL {
            let outcome = machine.run(Entry::FirstLook(seat), Limit::Whole);
            assert_eq!(
                outcome.did,
                Did::Look(Looked {
                    verdict: Some(Verdict::Clear { round: largest })
                }),
                "{seat:?}"
            );
        }
        machine
    }

    #[test]
    fn at_the_largest_round_a_doing_enters_no_step_and_writes_nothing() {
        let row = Row::all().next().unwrap();
        for side in Side::ALL {
            let mut machine = at_the_largest_round();
            let before = machine.clone();
            let outcome = machine.run(Entry::Doing(Doing::new(row, side)), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{side:?}");
            assert_eq!(
                outcome.did,
                Did::Doing(Done {
                    permit_at_step: Some(true),
                    labelled: Some(false),
                    ..Done::default()
                }),
                "{side:?}"
            );
            assert!(outcome.writes.is_empty(), "{side:?}");
            assert_eq!(machine, before, "{side:?}");
        }
    }

    #[test]
    fn at_the_largest_round_a_member_copies_nothing_and_finds_the_result_missing() {
        let row = Row::all().next().unwrap();
        let mut machine = at_the_largest_round();
        for side in Side::ALL {
            machine.run(Entry::Doing(Doing::new(row, side)), Limit::Whole);
        }
        for seat in Seat::ALL {
            let outcome = machine.clone().run(Entry::SecondLook(seat), Limit::Whole);
            assert_eq!(
                outcome.did,
                Did::Look(Looked {
                    verdict: Some(Verdict::Found(Finding::ResultMissing(
                        row.part_row().part().step(),
                        Side::A
                    )))
                }),
                "{seat:?}"
            );
            assert!(
                outcome
                    .writes
                    .iter()
                    .all(|write| matches!(write.name, Name::Second { .. })),
                "{seat:?}"
            );
        }
    }

    #[test]
    fn a_doing_with_no_permit_writes_nothing() {
        let row = Row::all().next().unwrap();
        let mut machine = Machine::boot().unwrap();
        machine.tick().unwrap();
        let outcome = machine.run(Entry::Doing(Doing::new(row, Side::A)), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert_eq!(
            outcome.did,
            Did::Doing(Done {
                permit_at_step: Some(false),
                ..Done::default()
            })
        );
        assert!(outcome.writes.is_empty());
    }
}
