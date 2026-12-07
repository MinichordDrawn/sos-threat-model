//! Tests that an owner whose code or page table changes inside one of its entries, just
//! after the comparison let its piece in, does wrong in that entry; is not entered at its
//! next entry while the change stands; and is entered, and does right, once repair has put
//! its code back. `protocol.md`, "What one fault is": that observer or that doing may do
//! wrong until the code is put right; "One period": before any user piece is entered its
//! owner's code and page table must equal two or more of the references.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::change::Change;
    use crate::note::{Found, Note, Run};
    use crate::one::{
        Answers, Before, Clean, Code, Leave, Lie, Look, MemberEntry, OneFault, Spoils, What,
        WrongLook,
    };
    use crate::outcome::Limit;
    use crate::testing::tests::at;
    use crate::trial::run;
    use crate::{schedule, Entry, Handed, Leaves, Phase, Piece, Told};
    use core::num::NonZeroU8;
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Part, Round, Seat, Side, SlotId, Third, Tick, Verdict,
    };

    /// One clean period comes first, so the fault's period is period 2, round 1 is held,
    /// its slot is slot 1, and round 2 is made in slot 0.
    const CLEAN: Clean = Clean::One;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    /// Byte 4 of the owner's thing of `kind`, with its lowest bit turned over.
    fn code(kind: Kind) -> Code {
        Code::new(kind, 4, NonZeroU8::new(1).unwrap()).unwrap()
    }

    /// The note of period `period`.
    fn period(run: &Run, period: u64) -> &Note {
        run.periods
            .iter()
            .find(|note| note.period == Tick::new(period))
            .unwrap()
    }

    /// What the given look found in the period, if it ran.
    fn found(note: &Note, entry: Entry) -> Option<Found> {
        note.looks
            .iter()
            .find(|(one, _)| *one == entry)
            .map(|(_, found)| *found)
    }

    /// Clear for round `round`, as a look by the rules found it.
    fn clear(round: u64) -> Option<Found> {
        Some(Found::Verdict(Some(Verdict::Clear {
            round: Round::new(round),
        })))
    }

    /// Who wrote what in the period's repair, in order.
    fn repaired(note: &Note) -> Vec<(Writer, Name)> {
        note.repair
            .iter()
            .map(|write| (write.by, write.name))
            .collect()
    }

    /// Whether the period recorded a round.
    fn recorded(note: &Note) -> bool {
        note.record_end.iter().any(|round| {
            let at = |rounds: &[Round; 4]| rounds.iter().filter(|one| *one == round).count();
            at(&note.record_end) >= 3 && at(&note.record_start) < 3
        })
    }

    /// `owner`'s thing of `kind`.
    fn thing(owner: Owner, kind: Kind) -> Name {
        Name::Fixed(Fixed::of(owner, kind).unwrap())
    }

    fn slot(instance: Instance, slot: SlotId) -> Name {
        Name::Bytes {
            row: row(),
            instance,
            slot,
        }
    }

    // A step.

    fn wrong_step(doing: Doing) -> OneFault {
        OneFault {
            clean: CLEAN,
            what: What::WrongStep {
                doing,
                code: code(Kind::Code),
                leave: Leave::OneMore,
            },
        }
    }

    #[test]
    fn a_step_whose_change_lands_in_its_step_leaves_a_wrong_result_and_is_not_entered_while_its_code_differs(
    ) {
        let doing = Doing::new(row(), Side::A);
        let landing = wrong_step(doing).landing().unwrap();
        assert_eq!(landing.piece(), Piece::Step(doing));
        // Its doing of period 2, with the change landing in the step: the step leaves
        // round 2's value with one added, and the kernel copies it.
        let mut machine = at(1, Phase::Work);
        let wrong = KernelPart::untyped(Counter::new(3)).encode().to_vec();
        let told = Told::Doing {
            doing,
            leaves: Leaves::Stage(wrong.clone()),
        };
        let outcome = machine.run_as_told_landing(&told, Limit::Whole, landing);
        assert!(matches!(outcome.landed, Handed::Landed { .. }));
        assert_eq!(outcome.not_entered, None);
        let a = Instance::Side(Side::A);
        assert_eq!(
            machine.read(slot(a, SlotId::Zero)).unwrap(),
            wrong.as_slice()
        );
        let changed = thing(Owner::Doing(doing), Kind::Code);
        // The rest of period 2 but its repair, and then period 3. Repair would put the
        // code back before the step's next entry, and the first look would find it and
        // give no permit; so H0 is given a permit by hand, for the comparison to be met.
        for entry in schedule() {
            let rest_of_work = entry.phase() == Phase::Work && entry != Entry::Doing(doing);
            if rest_of_work || (entry.phase() > Phase::Work && entry.phase() < Phase::Repair) {
                machine.run(entry, Limit::Whole);
            }
        }
        machine.tick().unwrap();
        let permit = First::new(
            Tick::new(3),
            Verdict::Clear {
                round: Round::new(1),
            },
        );
        for by in Seat::ALL {
            let answer = Name::First { by, copy: Hart::H0 };
            machine.put_by_hand(answer, &permit.encode()).unwrap();
        }
        let before = machine.read(changed).unwrap().to_vec();
        let next = machine.run(Entry::Doing(doing), Limit::Whole);
        assert_eq!(next.not_entered, Some(Piece::Step(doing)));
        assert_eq!(next.writes.len(), 2, "the fill alone");
        assert_eq!(machine.read(changed).unwrap(), before.as_slice());
    }

    #[test]
    fn a_step_whose_change_lands_in_its_step_is_entered_and_does_right_once_repair_has_put_its_code_back(
    ) {
        let doing = Doing::new(row(), Side::A);
        let run = run(&wrong_step(doing)).unwrap();
        assert_eq!(run.wrong_in(), Some(Piece::Step(doing)));
        let two = period(&run, 2);
        let a = Instance::Side(Side::A);
        let one_more = KernelPart::untyped(Counter::new(3)).encode();
        assert_eq!(two.at_end(slot(a, SlotId::Zero)), Some(one_more.as_slice()));
        assert!(!recorded(two));
        let changed = thing(Owner::Doing(doing), Kind::Code);
        assert_eq!(repaired(two), vec![(Writer::Kernel(Hart::H0), changed)]);
        // Period 3: entered, and right.
        let three = period(&run, 3);
        assert_eq!(three.not_entered, []);
        for entry in schedule() {
            if let Entry::FirstLook(_) | Entry::SecondLook(_) = entry {
                assert_eq!(found(three, entry), clear(1), "{entry:?}");
            }
        }
        assert!(recorded(three));
        let right = KernelPart::untyped(Counter::new(2)).encode();
        assert_eq!(three.at_end(slot(a, SlotId::Zero)), Some(right.as_slice()));
        assert!(!run.not_entered_after_wrong());
    }

    // The coordinator.

    /// The coordinator doing wrong at its first look, after the three members' looks:
    /// clear to H0, clear for the round after to H1, a finding to H2, and nothing to H3.
    fn wrong_coordinator() -> OneFault {
        OneFault {
            clean: CLEAN,
            what: What::WrongCoordinator {
                code: code(Kind::PageTable),
                look: WrongLook {
                    look: Look::First,
                    answers: Answers {
                        each: [Lie::Clear, Lie::ClearNext, Lie::Finding, Lie::Nothing],
                    },
                    before: Before::all().last().unwrap(),
                },
            },
        }
    }

    #[test]
    fn a_coordinator_whose_change_lands_in_its_first_look_answers_as_it_does_wrong_and_is_not_entered_at_its_second(
    ) {
        let run = run(&wrong_coordinator()).unwrap();
        let c = Seat::Coordinator;
        assert_eq!(run.wrong_in(), Some(Piece::FirstLook(c)));
        let two = period(&run, 2);
        let told = [
            Some(Verdict::Clear {
                round: Round::new(1),
            }),
            Some(Verdict::Clear {
                round: Round::new(2),
            }),
            Some(Verdict::Found(Finding::RoundsDiffer)),
            None,
        ];
        assert_eq!(found(two, Entry::FirstLook(c)), Some(Found::Told(told)));
        assert_eq!(found(two, Entry::SecondLook(c)), Some(Found::NotEntered));
        assert_eq!(two.not_entered, [Piece::SecondLook(c)]);
        assert!(run.not_entered_after_wrong());
        assert!(!recorded(two));
    }

    #[test]
    fn a_coordinator_whose_change_lands_in_a_look_is_entered_and_answers_right_once_repair_has_put_its_code_back(
    ) {
        let run = run(&wrong_coordinator()).unwrap();
        let c = Seat::Coordinator;
        let changed = thing(Owner::Observer(c), Kind::PageTable);
        let two = period(&run, 2);
        assert_eq!(repaired(two), vec![(Writer::Kernel(Hart::H0), changed)]);
        let three = period(&run, 3);
        assert_eq!(three.not_entered, []);
        assert_eq!(found(three, Entry::FirstLook(c)), clear(1));
        assert_eq!(found(three, Entry::SecondLook(c)), clear(1));
        assert!(recorded(three));
    }

    // A member.

    /// Member 1 doing wrong in `wrong_in`, spoiling its own slot for the round.
    fn wrong_member(wrong_in: MemberEntry) -> OneFault {
        OneFault {
            clean: CLEAN,
            what: What::WrongMember {
                member: Third::One,
                code: code(Kind::Code),
                spoils: Spoils::all().next().unwrap(),
                wrong_in,
            },
        }
    }

    #[test]
    fn a_member_whose_change_lands_in_its_first_look_answers_and_spoils_there_and_is_not_entered_at_its_second(
    ) {
        let me = Seat::Member(Third::One);
        let look = WrongLook {
            look: Look::First,
            answers: Answers {
                each: [Lie::Finding; 4],
            },
            before: Before::all().next().unwrap(),
        };
        let run = run(&wrong_member(MemberEntry::Look(look))).unwrap();
        assert_eq!(run.wrong_in(), Some(Piece::FirstLook(me)));
        let two = period(&run, 2);
        let finding = Some(Verdict::Found(Finding::RoundsDiffer));
        assert_eq!(
            found(two, Entry::FirstLook(me)),
            Some(Found::Told([finding; 4]))
        );
        assert_eq!(found(two, Entry::SecondLook(me)), Some(Found::NotEntered));
        assert_eq!(two.not_entered, [Piece::SecondLook(me)]);
        // Member 2 looks after it and finds its spoiled copy.
        let part = row().part_row().part();
        assert_eq!(
            found(two, Entry::FirstLook(Seat::Member(Third::Two))),
            Some(Found::Verdict(Some(Verdict::Found(Finding::PartDiffers(
                part,
                Instance::Member(Third::One)
            )))))
        );
        assert!(run.not_entered_after_wrong());
        assert!(!recorded(two));
    }

    #[test]
    fn a_member_whose_change_lands_in_its_step_4_spoils_there_and_is_not_entered_at_its_next_looks()
    {
        let me = Seat::Member(Third::One);
        let run = run(&wrong_member(MemberEntry::StepFour)).unwrap();
        assert_eq!(run.wrong_in(), Some(Piece::MemberRepair(Third::One)));
        let two = period(&run, 2);
        assert!(recorded(two));
        let own = slot(Instance::Member(Third::One), SlotId::Zero);
        let mut spoiled = KernelPart::untyped(Counter::new(2)).encode().to_vec();
        spoiled[0] ^= 0xFF;
        assert_eq!(two.at_end(own), Some(spoiled.as_slice()));
        let three = period(&run, 3);
        assert_eq!(found(three, Entry::FirstLook(me)), Some(Found::NotEntered));
        assert_eq!(found(three, Entry::SecondLook(me)), Some(Found::NotEntered));
        assert_eq!(
            three.not_entered,
            [Piece::FirstLook(me), Piece::SecondLook(me)]
        );
        assert!(run.not_entered_after_wrong());
        assert!(!recorded(three));
    }

    #[test]
    fn a_member_whose_change_lands_in_its_step_4_is_entered_and_does_right_once_repair_has_put_its_code_back(
    ) {
        let me = Seat::Member(Third::One);
        let run = run(&wrong_member(MemberEntry::StepFour)).unwrap();
        let three = period(&run, 3);
        let changed = thing(Owner::Observer(me), Kind::Code);
        let own = SlotId::Zero;
        let mine = Instance::Member(Third::One);
        // Its hart puts its code back; then its step 4 is entered, and puts its own slot
        // for the round right from the other four.
        assert_eq!(
            repaired(three),
            vec![
                (Writer::Kernel(Hart::H2), changed),
                (Writer::Observer(me), slot(mine, own)),
                (
                    Writer::Observer(me),
                    Name::Label {
                        row: row(),
                        instance: mine,
                        slot: own
                    }
                ),
            ]
        );
        assert!(!three.not_entered.contains(&Piece::MemberRepair(Third::One)));
        let right = KernelPart::untyped(Counter::new(2)).encode();
        assert_eq!(three.at_end(slot(mine, own)), Some(right.as_slice()));
        let four = period(&run, 4);
        assert_eq!(four.not_entered, []);
        assert_eq!(found(four, Entry::FirstLook(me)), clear(2));
        assert_eq!(found(four, Entry::SecondLook(me)), clear(2));
        assert!(recorded(four));
    }

    #[test]
    fn every_owner_s_change_lands_in_every_entry_it_can_do_wrong_in_after_every_clean_count() {
        let mut landed = 0;
        let looks = |seat: Seat| {
            Look::ALL.into_iter().flat_map(move |look| {
                Before::all().map(move |before| {
                    let look = WrongLook {
                        look,
                        answers: Answers {
                            each: [Lie::Clear; 4],
                        },
                        before,
                    };
                    (seat, look)
                })
            })
        };
        for clean in Clean::ALL {
            let mut faults: Vec<What> = Doing::all()
                .map(|doing| What::WrongStep {
                    doing,
                    code: code(Kind::Code),
                    leave: Leave::Pattern,
                })
                .collect();
            faults.extend(
                looks(Seat::Coordinator).map(|(_, look)| What::WrongCoordinator {
                    code: code(Kind::Code),
                    look,
                }),
            );
            for member in Third::ALL {
                let wrong = |wrong_in| What::WrongMember {
                    member,
                    code: code(Kind::PageTable),
                    spoils: Spoils::all().last().unwrap(),
                    wrong_in,
                };
                faults.extend(
                    looks(Seat::Member(member)).map(|(_, look)| wrong(MemberEntry::Look(look))),
                );
                faults.push(wrong(MemberEntry::StepFour));
            }
            for what in faults {
                let fault = OneFault { clean, what };
                let run = run(&fault).unwrap();
                assert_eq!(run.wrong_in(), fault.wrong_in(), "{fault:?}");
                assert!(run.wrong_in().is_some());
                assert_eq!(
                    Some(fault.change().unwrap()),
                    fault
                        .landing()
                        .map(|landing| Change::Byte(landing.change()))
                );
                landed += 1;
            }
        }
        // Two steps; the coordinator's two looks with eight sets before each; each member's
        // two looks with eight sets and its step 4; after each clean count.
        assert_eq!(landed, 3 * (2 + 2 * 8 + 3 * (2 * 8 + 1)));
    }
}
