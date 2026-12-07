//! Tests from states where the harts' copies, the two sides, the members' copies or the
//! references differ, so that an entry reading the wrong copy, side, hart or rule gives
//! other bytes than the right one. A clean state has them all alike, and there a wrong
//! reading cannot be seen. `protocol.md`, "One period"; the table under "One fault at a
//! time".

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Done, Ended, Limit, Looked, Outcome, Recorded, Repaired, Voted};
    use crate::testing::tests::at;
    use crate::{Entry, Leaves, Machine, Phase, Piece, Told};
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Part, Round, Say, Seat, Second, Side, SlotId, Third, Tick,
        Verdict, Vote, ANSWER_LEN, OBSERVERS, PATTERN,
    };

    /// Clean periods before the entry's: one, so the entry is in period 2, round 1 is held
    /// in slot 1, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    /// This period.
    const NOW: Tick = Tick::new(2);

    /// The round held.
    const HELD: Round = Round::new(1);

    /// The slot of the round held.
    const R: SlotId = SlotId::One;

    /// The slot the next round is made in.
    const N: SlotId = SlotId::Zero;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    fn bytes(instance: Instance, slot: SlotId) -> Name {
        Name::Bytes {
            row: row(),
            instance,
            slot,
        }
    }

    fn code_of(owner: Owner, kind: Kind) -> Fixed {
        Fixed::of(owner, kind).unwrap()
    }

    /// Turns over every bit of the first byte at `name`.
    fn spoil(machine: &mut Machine, name: Name) {
        let mut held = machine.read(name).unwrap().to_vec();
        held[0] ^= 0xFF;
        machine.put_by_hand(name, &held).unwrap();
    }

    fn verdict(outcome: &Outcome) -> Option<Verdict> {
        match outcome.did {
            Did::Look(Looked { verdict }) => verdict,
            _ => None,
        }
    }

    fn done(outcome: &Outcome) -> Done {
        match outcome.did {
            Did::Doing(done) => done,
            _ => Done::default(),
        }
    }

    fn voted(outcome: &Outcome) -> Voted {
        match outcome.did {
            Did::Vote(voted) => voted,
            _ => Voted::default(),
        }
    }

    fn recorded(outcome: &Outcome) -> Recorded {
        match outcome.did {
            Did::Record(recorded) => recorded,
            _ => Recorded::default(),
        }
    }

    fn repaired(outcome: &Outcome) -> Repaired {
        match outcome.did {
            Did::Repair(repaired) => repaired,
            _ => Repaired::default(),
        }
    }

    fn is_found(verdict: Option<Verdict>) -> bool {
        matches!(verdict, Some(Verdict::Found(_)))
    }

    // What the judging rests on.

    #[test]
    fn a_vote_gives_back_its_own_hart_s_copies_where_they_differ_from_the_others() {
        let mut machine = at(BEFORE, Phase::Vote);
        let found = Verdict::Found(Finding::RoundsDiffer);
        machine
            .put_by_hand(
                Name::First {
                    by: Seat::Member(Third::One),
                    copy: Hart::H2,
                },
                &First::new(NOW, found).encode(),
            )
            .unwrap();
        machine
            .put_by_hand(
                Name::Second {
                    by: Seat::Member(Third::Two),
                    copy: Hart::H2,
                },
                &Second::new(NOW, found).encode(),
            )
            .unwrap();
        let own = |second: bool| -> [[u8; ANSWER_LEN]; OBSERVERS] {
            Seat::ALL.map(|by| {
                let name = if second {
                    Name::Second { by, copy: Hart::H2 }
                } else {
                    Name::First { by, copy: Hart::H2 }
                };
                machine.read(name).unwrap().try_into().unwrap()
            })
        };
        let (first, second) = (own(false), own(true));
        let outcome = machine.clone().run(Entry::Vote(Hart::H2), Limit::Whole);
        let voted = voted(&outcome);
        assert_eq!(voted.first, Some(first));
        assert_eq!(voted.second, Some(second));
        assert_eq!(voted.vote, Some(Vote::new(NOW, Say::No)));
    }

    #[test]
    fn a_look_that_finds_something_writes_that_finding_to_every_hart() {
        let mut machine = at(BEFORE, Phase::FirstLook);
        spoil(&mut machine, bytes(Instance::Side(Side::A), R));
        for seat in Seat::ALL {
            let outcome = machine.clone().run(Entry::FirstLook(seat), Limit::Whole);
            let given = verdict(&outcome);
            assert!(is_found(given), "{seat:?}");
            for write in &outcome.writes {
                let written = First::decode(&write.after.clone().try_into().unwrap()).unwrap();
                assert_eq!(Some(written.verdict()), given, "{seat:?}");
            }
        }
        // The first looks are run and the doings are not, so every second look finds a
        // result missing.
        let missing = at(BEFORE, Phase::Work);
        for seat in Seat::ALL {
            let outcome = missing.clone().run(Entry::SecondLook(seat), Limit::Whole);
            let given = verdict(&outcome);
            assert!(is_found(given), "{seat:?}");
            for write in outcome
                .writes
                .iter()
                .filter(|write| matches!(write.name, Name::Second { .. }))
            {
                let written = Second::decode(&write.after.clone().try_into().unwrap()).unwrap();
                assert_eq!(Some(written.verdict()), given, "{seat:?}");
            }
        }
    }

    #[test]
    fn a_vote_reads_its_own_hart_s_copies_of_the_second_answers() {
        let mut machine = at(BEFORE, Phase::Vote);
        machine
            .put_by_hand(
                Name::Second {
                    by: Seat::Coordinator,
                    copy: Hart::H2,
                },
                &Second::new(NOW, Verdict::Found(Finding::RoundsDiffer)).encode(),
            )
            .unwrap();
        for hart in Hart::ALL {
            let outcome = machine.clone().run(Entry::Vote(hart), Limit::Whole);
            let say = voted(&outcome).vote.unwrap().say();
            let want = if hart == Hart::H2 {
                Say::No
            } else {
                Say::Yes { round: HELD }
            };
            assert_eq!(say, want, "{hart:?}");
        }
    }

    #[test]
    fn a_record_reads_its_own_hart_s_copies_of_the_votes() {
        let mut machine = at(BEFORE, Phase::Record);
        machine
            .put_by_hand(
                Name::Vote {
                    by: Hart::H1,
                    copy: Hart::H3,
                },
                &Vote::new(NOW, Say::No).encode(),
            )
            .unwrap();
        for hart in Hart::ALL {
            let outcome = machine.clone().run(Entry::Record(hart), Limit::Whole);
            let want = (hart != Hart::H3).then_some(Round::new(2));
            assert_eq!(recorded(&outcome).set, want, "{hart:?}");
        }
    }

    #[test]
    fn an_entry_run_as_told_keeps_its_limit_at_every_count() {
        let mut tolds = vec![(
            at(BEFORE, Phase::Work),
            Told::Doing {
                doing: Doing::new(row(), Side::B),
                leaves: Leaves::Stage(KernelPart::untyped(Counter::new(4)).encode().to_vec()),
            },
        )];
        for seat in Seat::ALL {
            let answers = [
                Some(Verdict::Clear { round: HELD }),
                None,
                Some(Verdict::Found(Finding::RoundsDiffer)),
                Some(Verdict::Clear {
                    round: Round::new(2),
                }),
            ];
            tolds.push((
                at(BEFORE, Phase::FirstLook),
                Told::FirstLook { seat, answers },
            ));
            tolds.push((
                at(BEFORE, Phase::SecondLook),
                Told::SecondLook { seat, answers },
            ));
        }
        for (before, told) in tolds {
            let whole = before.clone().run_as_told(&told, Limit::Whole);
            let all = whole.writes.len();
            for count in 0..=all {
                let mut cut = before.clone();
                let part = cut.run_as_told(&told, Limit::Writes(count));
                assert_eq!(part.writes, whole.writes[..count], "{told:?} {count}");
                let ended = if count < all {
                    Ended::AtLimit
                } else {
                    Ended::Whole
                };
                assert_eq!(part.ended, ended, "{told:?} {count}");
            }
        }
    }

    // The right rule and the right side.

    #[test]
    fn a_member_copies_side_a_s_result_where_the_sides_differ() {
        let mut machine = at(BEFORE, Phase::SecondLook);
        let side_b = bytes(Instance::Side(Side::B), N);
        machine
            .put_by_hand(side_b, &KernelPart::untyped(Counter::new(7)).encode())
            .unwrap();
        let side_a = machine
            .read(bytes(Instance::Side(Side::A), N))
            .unwrap()
            .to_vec();
        let seat = Seat::Member(Third::One);
        let outcome = machine.run(Entry::SecondLook(seat), Limit::Whole);
        assert_eq!(
            outcome.writes[0].name,
            bytes(Instance::Member(Third::One), N)
        );
        assert_eq!(outcome.writes[0].after, side_a);
        let step = row().part_row().part().step();
        assert_eq!(
            verdict(&outcome),
            Some(Verdict::Found(Finding::ResultsDiffer(step)))
        );
    }

    #[test]
    fn a_member_s_first_look_finds_a_changed_step_code_that_the_coordinator_does_not_look_at() {
        let mut machine = at(BEFORE, Phase::FirstLook);
        let code = code_of(Owner::Doing(Doing::new(row(), Side::A)), Kind::Code);
        spoil(&mut machine, Name::Fixed(code));
        let coordinator = machine
            .clone()
            .run(Entry::FirstLook(Seat::Coordinator), Limit::Whole);
        assert_eq!(verdict(&coordinator), Some(Verdict::Clear { round: HELD }));
        for third in Third::ALL {
            let outcome = machine
                .clone()
                .run(Entry::FirstLook(Seat::Member(third)), Limit::Whole);
            assert_eq!(
                verdict(&outcome),
                Some(Verdict::Found(Finding::FixedDiffers(code.id()))),
                "{third:?}"
            );
        }
    }

    #[test]
    fn a_member_s_second_look_finds_results_that_are_no_value_where_the_coordinator_does_not() {
        let mut machine = at(BEFORE, Phase::Work);
        for side in Side::ALL {
            let told = Told::Doing {
                doing: Doing::new(row(), side),
                leaves: Leaves::Stage(vec![PATTERN; KERNEL_PART_LEN]),
            };
            machine.run_as_told(&told, Limit::Whole);
        }
        let coordinator = machine
            .clone()
            .run(Entry::SecondLook(Seat::Coordinator), Limit::Whole);
        assert_eq!(verdict(&coordinator), Some(Verdict::Clear { round: HELD }));
        let step = row().part_row().part().step();
        for third in Third::ALL {
            let outcome = machine
                .clone()
                .run(Entry::SecondLook(Seat::Member(third)), Limit::Whole);
            assert_eq!(
                verdict(&outcome),
                Some(Verdict::Found(Finding::NotAValue(step))),
                "{third:?}"
            );
        }
    }

    #[test]
    fn each_member_looks_as_itself_where_one_member_s_copy_differs() {
        let mut machine = at(BEFORE, Phase::FirstLook);
        spoil(&mut machine, bytes(Instance::Member(Third::Zero), R));
        let part = row().part_row().part();
        let want = [
            (
                Third::Zero,
                Some(Verdict::Found(Finding::PartDiffers(
                    part,
                    Instance::Side(Side::A),
                ))),
            ),
            (
                Third::One,
                Some(Verdict::Found(Finding::PartDiffers(
                    part,
                    Instance::Member(Third::Zero),
                ))),
            ),
            (Third::Two, Some(Verdict::Clear { round: HELD })),
        ];
        for (third, verdict_wanted) in want {
            let outcome = machine
                .clone()
                .run(Entry::FirstLook(Seat::Member(third)), Limit::Whole);
            assert_eq!(verdict(&outcome), verdict_wanted, "{third:?}");
        }
    }

    /// A member whose own code differs from its references is not entered, as on the
    /// machine, and gives no verdict; the others find its code. That a member's look does
    /// not hold its own code to its reference is the rule's, held by `rules`' own tests:
    /// the machine never enters a member to meet it.
    #[test]
    fn a_member_whose_own_code_differs_is_not_entered_and_the_others_find_it() {
        let mut machine = at(BEFORE, Phase::FirstLook);
        let own = code_of(Owner::Observer(Seat::Member(Third::One)), Kind::Code);
        spoil(&mut machine, Name::Fixed(own));
        for third in Third::ALL {
            let seat = Seat::Member(third);
            let outcome = machine.clone().run(Entry::FirstLook(seat), Limit::Whole);
            let (want, not_entered) = if third == Third::One {
                (None, Some(Piece::FirstLook(seat)))
            } else {
                (Some(Verdict::Found(Finding::FixedDiffers(own.id()))), None)
            };
            assert_eq!(verdict(&outcome), want, "{third:?}");
            assert_eq!(outcome.not_entered, not_entered, "{third:?}");
        }
    }

    #[test]
    fn a_step_is_handed_its_own_side_s_slot_where_the_sides_differ() {
        let mut machine = at(BEFORE, Phase::Work);
        machine
            .put_by_hand(
                bytes(Instance::Side(Side::B), R),
                &KernelPart::untyped(Counter::new(7)).encode(),
            )
            .unwrap();
        machine.run(Entry::Doing(Doing::new(row(), Side::B)), Limit::Whole);
        machine.run(Entry::Doing(Doing::new(row(), Side::A)), Limit::Whole);
        assert_eq!(
            machine.read(bytes(Instance::Side(Side::B), N)).unwrap(),
            KernelPart::untyped(Counter::new(8)).encode()
        );
        assert_eq!(
            machine.read(bytes(Instance::Side(Side::A), N)).unwrap(),
            KernelPart::untyped(Counter::new(2)).encode()
        );
    }

    #[test]
    fn a_doing_reads_its_own_hart_s_round_number() {
        let mut machine = at(BEFORE, Phase::Work);
        machine
            .put_by_hand(Name::Round(Hart::H2), &Round::new(5).encode())
            .unwrap();
        let side_b = machine
            .clone()
            .run(Entry::Doing(Doing::new(row(), Side::B)), Limit::Whole);
        assert_eq!(done(&side_b).permit_at_step, Some(false));
        assert!(side_b.writes.is_empty());
        let side_a = machine.run(Entry::Doing(Doing::new(row(), Side::A)), Limit::Whole);
        assert_eq!(done(&side_a).permit_at_step, Some(true));
    }

    #[test]
    fn a_step_that_reads_no_value_leaves_the_pattern_the_kernel_filled() {
        let mut machine = at(BEFORE, Phase::Work);
        spoil(&mut machine, bytes(Instance::Side(Side::A), R));
        let doing = Doing::new(row(), Side::A);
        let outcome = machine.run(Entry::Doing(doing), Limit::Whole);
        assert_eq!(outcome.writes[2].name, Name::Stage(doing));
        assert_eq!(outcome.writes[2].after, vec![PATTERN; KERNEL_PART_LEN]);
        assert_eq!(
            machine.read(bytes(Instance::Side(Side::A), N)).unwrap(),
            vec![PATTERN; KERNEL_PART_LEN]
        );
    }

    // Repair.

    #[test]
    fn a_repair_slice_writes_no_other_hart_s_code() {
        let mut machine = at(BEFORE, Phase::Repair);
        let other = code_of(Owner::Observer(Seat::Member(Third::Zero)), Kind::Code);
        spoil(&mut machine, Name::Fixed(other));
        let outcome = machine.run(Entry::Repair(Hart::H0), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert!(outcome.writes.is_empty());
    }

    /// A machine at the repair phase of period 2, its round numbers two and two: H0 and H1
    /// hold round 2, H2 and H3 round 3.
    fn two_and_two() -> Machine {
        let mut machine = at(BEFORE, Phase::Repair);
        for hart in [Hart::H2, Hart::H3] {
            machine
                .put_by_hand(Name::Round(hart), &Round::new(3).encode())
                .unwrap();
        }
        machine
    }

    #[test]
    fn a_repair_slice_copies_no_slot_when_no_number_is_held_by_three() {
        let mut machine = two_and_two();
        spoil(&mut machine, bytes(Instance::Side(Side::A), N));
        let outcome = machine.run(Entry::Repair(Hart::H0), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert!(outcome.writes.is_empty());
    }

    #[test]
    fn a_hart_settles_its_own_number_at_two_and_two() {
        let machine = two_and_two();
        for hart in Hart::ALL {
            let outcome = machine.clone().run(Entry::Repair(hart), Limit::Whole);
            let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
            let want = match hart {
                Hart::H0 | Hart::H1 => vec![],
                Hart::H2 | Hart::H3 => vec![Name::Round(hart)],
            };
            assert_eq!(names, want, "{hart:?}");
            if let Some(write) = outcome.writes.first() {
                assert_eq!(write.after, Round::new(2).encode());
            }
        }
    }

    #[test]
    fn an_observer_whose_page_table_references_do_not_agree_is_not_entered() {
        let mut machine = at(BEFORE, Phase::Repair);
        let table = code_of(Owner::Observer(Seat::Member(Third::One)), Kind::PageTable);
        for (member, fill) in [(Third::Zero, 1), (Third::One, 2)] {
            machine
                .put_by_hand(Name::Reference { member, of: table }, &[fill; 8])
                .unwrap();
        }
        let outcome = machine.run(Entry::Repair(Hart::H2), Limit::Whole);
        assert_eq!(repaired(&outcome).entered, Some(false));
        assert!(outcome.writes.is_empty());
    }

    #[test]
    fn a_fixed_thing_is_copied_from_the_references_that_agree_not_the_odd_one() {
        let mut machine = at(BEFORE, Phase::Repair);
        let code = code_of(Owner::Observer(Seat::Coordinator), Kind::Code);
        let built = machine.read(Name::Fixed(code)).unwrap().to_vec();
        spoil(&mut machine, Name::Fixed(code));
        spoil(
            &mut machine,
            Name::Reference {
                member: Third::Zero,
                of: code,
            },
        );
        let outcome = machine.run(Entry::Repair(Hart::H0), Limit::Whole);
        assert_eq!(outcome.writes[0].name, Name::Fixed(code));
        assert_eq!(outcome.writes[0].after, built);
    }
}
