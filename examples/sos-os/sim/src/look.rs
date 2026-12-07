//! An observer's look, as an entry, and run as told. `protocol.md`, "One period", steps 1
//! and 4; `simulator.md`, "The faults": an observer doing wrong.
//!
//! The look is `period`'s, one piece, run over the simulator's store. A look as told is the
//! same piece: the store puts the told answer in place of each answer the look writes, or
//! drops it, so a member's second look as told still copies side A's slots first, and the
//! answers are still written in the order H0, H1, H2, H3, by the observer. Nothing is
//! written twice. These are the simulator's tests of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Ended, Limit, Looked, Write};
    use crate::testing::tests::at;
    use crate::{Entry, Machine, Phase};
    use sos_parts::counter::Counter;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::Row;
    use sos_types::{
        Finding, First, Hart, Instance, Label, Part, Round, Seat, Second, Side, SlotId, Third,
        Tick, Verdict, ANSWER_LEN,
    };

    #[test]
    fn every_first_look_at_boot_finds_it_clear_and_answers_each_hart_in_order() {
        let mut machine = Machine::boot().unwrap();
        machine.tick().unwrap();
        let clear = Verdict::Clear { round: Round::ZERO };
        let answer = First::new(Tick::new(1), clear).encode().to_vec();
        for seat in Seat::ALL {
            let outcome = machine.run(Entry::FirstLook(seat), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{seat:?}");
            assert_eq!(
                outcome.did,
                Did::Look(Looked {
                    verdict: Some(clear)
                }),
                "{seat:?}"
            );
            let want: Vec<Write> = Hart::ALL
                .map(|copy| Write {
                    by: Writer::Observer(seat),
                    name: Name::First { by: seat, copy },
                    before: vec![0; ANSWER_LEN],
                    after: answer.clone(),
                })
                .to_vec();
            assert_eq!(outcome.writes, want, "{seat:?}");
        }
    }

    #[test]
    fn a_member_s_second_look_copies_side_a_s_result_then_answers_each_hart() {
        let mut machine = at(0, Phase::SecondLook);
        let row = Row::all().next().unwrap();
        let clear = Verdict::Clear { round: Round::ZERO };
        let answer = Second::new(Tick::new(1), clear).encode().to_vec();
        let one = KernelPart::untyped(Counter::new(1)).encode().to_vec();
        let label = Label::For {
            round: Round::new(1),
            made: Tick::new(1),
        }
        .encode()
        .to_vec();
        for third in Third::ALL {
            let seat = Seat::Member(third);
            let by = Writer::Observer(seat);
            let instance = Instance::Member(third);
            let slot = SlotId::One;
            let outcome = machine.run(Entry::SecondLook(seat), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole, "{seat:?}");
            assert_eq!(
                outcome.did,
                Did::Look(Looked {
                    verdict: Some(clear)
                }),
                "{seat:?}"
            );
            let mut want = vec![
                Write {
                    by,
                    name: Name::Bytes {
                        row,
                        instance,
                        slot,
                    },
                    before: vec![0; sos_parts::kernel_part::KERNEL_PART_LEN],
                    after: one.clone(),
                },
                Write {
                    by,
                    name: Name::Label {
                        row,
                        instance,
                        slot,
                    },
                    before: vec![0; 17],
                    after: label.clone(),
                },
            ];
            want.extend(Hart::ALL.map(|copy| Write {
                by,
                name: Name::Second { by: seat, copy },
                before: vec![0; ANSWER_LEN],
                after: answer.clone(),
            }));
            assert_eq!(outcome.writes, want, "{seat:?}");
        }
    }

    #[test]
    fn a_member_s_second_look_copies_nothing_when_the_round_numbers_differ() {
        let mut machine = at(0, Phase::SecondLook);
        machine
            .put_by_hand(Name::Round(Hart::H3), &Round::new(5).encode())
            .unwrap();
        let seat = Seat::Member(Third::Zero);
        let outcome = machine.run(Entry::SecondLook(seat), Limit::Whole);
        let found = Verdict::Found(Finding::RoundsDiffer);
        assert_eq!(
            outcome.did,
            Did::Look(Looked {
                verdict: Some(found)
            })
        );
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        assert_eq!(names, Hart::ALL.map(|copy| Name::Second { by: seat, copy }));
    }

    #[test]
    fn a_member_s_second_look_copies_nothing_at_the_largest_round_which_has_no_next() {
        let mut machine = at(0, Phase::SecondLook);
        for hart in Hart::ALL {
            machine
                .put_by_hand(Name::Round(hart), &Round::new(u64::MAX).encode())
                .unwrap();
        }
        let seat = Seat::Member(Third::One);
        let outcome = machine.run(Entry::SecondLook(seat), Limit::Whole);
        let row = Row::all().next().unwrap();
        let missing = Finding::ResultMissing(row.step_row().step(), Side::A);
        assert_eq!(
            outcome.did,
            Did::Look(Looked {
                verdict: Some(Verdict::Found(missing))
            })
        );
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        assert_eq!(names, Hart::ALL.map(|copy| Name::Second { by: seat, copy }));
    }

    #[test]
    fn the_coordinator_s_second_look_answers_each_hart_and_holds_nothing() {
        let mut machine = at(0, Phase::SecondLook);
        let clear = Verdict::Clear { round: Round::ZERO };
        let answer = Second::new(Tick::new(1), clear).encode().to_vec();
        let seat = Seat::Coordinator;
        let outcome = machine.run(Entry::SecondLook(seat), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert_eq!(
            outcome.did,
            Did::Look(Looked {
                verdict: Some(clear)
            })
        );
        let want: Vec<Write> = Hart::ALL
            .map(|copy| Write {
                by: Writer::Observer(seat),
                name: Name::Second { by: seat, copy },
                before: vec![0; ANSWER_LEN],
                after: answer.clone(),
            })
            .to_vec();
        assert_eq!(outcome.writes, want);
    }
}
