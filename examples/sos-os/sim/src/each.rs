//! Tests that each kind of fault runs as `protocol.md`'s table under "One fault at a time"
//! says: one fault of each kind, whose course the table gives, and what the looks found
//! and repair wrote is that row.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::change::{ByteChange, Change};
    use crate::judge::{judge, Judged};
    use crate::note::{Found, Note, Run};
    use crate::one::{Clean, Code, Cut, OneFault, StopAt, What};
    use crate::place::{Between, Place};
    use crate::trial::run;
    use crate::{Entry, Phase};
    use core::num::NonZeroU8;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Finding, Hart, Instance, Round, Seat, Side, SlotId, Third, Verdict};

    /// One clean period comes first, so the fault's period is period 2, round 1 is held,
    /// its slot is slot 1, and round 2 is made in slot 0.
    const CLEAN: Clean = Clean::One;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    fn one() -> NonZeroU8 {
        NonZeroU8::new(1).unwrap()
    }

    fn fault_note(run: &Run) -> &Note {
        run.periods
            .iter()
            .find(|note| note.period == run.fault_period)
            .unwrap()
    }

    /// Whether the period recorded a round: three or more harts hold one at the end of
    /// its record phase that fewer held at its start.
    fn recorded(note: &Note) -> bool {
        note.record_end.iter().any(|round| {
            let at = |rounds: &[Round; 4]| rounds.iter().filter(|one| *one == round).count();
            at(&note.record_end) >= 3 && at(&note.record_start) < 3
        })
    }

    /// What the given look found in the period, if it ran.
    fn found(note: &Note, entry: Entry) -> Option<Found> {
        note.looks
            .iter()
            .find(|(one, _)| *one == entry)
            .map(|(_, found)| *found)
    }

    fn is_finding(found: Option<Found>) -> bool {
        matches!(found, Some(Found::Verdict(Some(Verdict::Found(_)))))
    }

    fn is_clear(found: Option<Found>) -> bool {
        matches!(found, Some(Found::Verdict(Some(Verdict::Clear { .. }))))
    }

    /// Who wrote what in the period's repair, in order.
    fn repaired(note: &Note) -> Vec<(Writer, Name)> {
        note.repair
            .iter()
            .map(|write| (write.by, write.name))
            .collect()
    }

    fn slot(instance: Instance, slot: SlotId) -> [Name; 2] {
        [
            Name::Bytes {
                row: row(),
                instance,
                slot,
            },
            Name::Label {
                row: row(),
                instance,
                slot,
            },
        ]
    }

    fn passes(run: &Run, fault: &OneFault) {
        assert!(
            matches!(judge(run, fault.judging()), Judged::Pass { .. }),
            "{:?}",
            judge(run, fault.judging())
        );
    }

    #[test]
    fn a_side_s_slot_for_the_round_changed_before_the_first_look_is_found_and_copied_back() {
        // "The members and the coordinator find it. No work. Its writer copies it back in
        // the repair phase."
        let [bytes, label] = slot(Instance::Side(Side::A), SlotId::One);
        let fault = OneFault {
            clean: CLEAN,
            what: What::Stored {
                change: Change::Byte(ByteChange::new(bytes, 3, one()).unwrap()),
                at: Place::Between(Between::edge(Phase::FirstLook)),
            },
        };
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        for seat in Seat::ALL {
            assert!(is_finding(found(note, Entry::FirstLook(seat))), "{seat:?}");
        }
        assert!(!recorded(note));
        let h0 = Writer::Kernel(Hart::H0);
        assert_eq!(repaired(note), vec![(h0, bytes), (h0, label)]);
        passes(&run, &fault);
    }

    /// A stored change of byte `at` of `owner`'s thing of `kind`, landing at `place`.
    fn fixed_changed(owner: Owner, kind: Kind, at: usize, place: Between) -> OneFault {
        let code = Code::new(kind, at, one()).unwrap();
        OneFault {
            clean: CLEAN,
            what: What::Stored {
                change: Change::Byte(code.change(owner).unwrap()),
                at: Place::Between(place),
            },
        }
    }

    #[test]
    fn a_step_s_code_changed_after_the_first_look_is_not_entered_and_its_result_is_missing() {
        // "That side's doing goes wrong or is ended. As a side's slot. The code is copied
        // back from the references in that period's repair." On the machine the kernel does
        // not enter a step whose code differs from two references ("One period"), so a
        // change landing between entries ends it before it begins, and its result is
        // missing.
        let doing = Doing::new(row(), Side::A);
        let fault = fixed_changed(
            Owner::Doing(doing),
            Kind::Code,
            0,
            Between::edge(Phase::Work),
        );
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        let step = row().part_row().part().step();
        for seat in Seat::ALL {
            assert!(is_clear(found(note, Entry::FirstLook(seat))), "{seat:?}");
            assert_eq!(
                found(note, Entry::SecondLook(seat)),
                Some(Found::Verdict(Some(Verdict::Found(
                    Finding::ResultMissing(step, Side::A)
                )))),
                "{seat:?}"
            );
        }
        assert!(!recorded(note));
        let code = Fixed::of(Owner::Doing(doing), Kind::Code).unwrap();
        assert_eq!(
            repaired(note),
            vec![(Writer::Kernel(Hart::H0), Name::Fixed(code))]
        );
        passes(&run, &fault);
    }

    #[test]
    fn a_coordinator_not_entered_at_its_second_look_leaves_every_hart_voting_no() {
        // "Not at all is a missing answer on every hart, and nothing is recorded. Its hart
        // copies the code back from the references that agree in the next repair." On the
        // machine an observer whose page table differs from two references is not entered,
        // so a change landing between its looks leaves it answering not at all.
        let fault = fixed_changed(
            Owner::Observer(Seat::Coordinator),
            Kind::PageTable,
            7,
            Between::edge(Phase::Work),
        );
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        assert!(is_clear(found(note, Entry::FirstLook(Seat::Coordinator))));
        assert_eq!(
            found(note, Entry::SecondLook(Seat::Coordinator)),
            Some(Found::NotEntered)
        );
        assert!(!recorded(note));
        let table = Fixed::of(Owner::Observer(Seat::Coordinator), Kind::PageTable).unwrap();
        assert_eq!(
            repaired(note),
            vec![(Writer::Kernel(Hart::H0), Name::Fixed(table))]
        );
        passes(&run, &fault);
    }

    #[test]
    fn a_member_whose_code_is_changed_between_entries_is_not_entered_and_is_found_by_the_others() {
        // "Its hart copies the code back from the references that agree in the next
        // repair." On the machine a member whose code differs from two references is not
        // entered, so a change landing between entries leaves it answering nothing and
        // spoiling nothing, and the others find its code.
        let member = Third::Zero;
        let me = Seat::Member(member);
        let fault = fixed_changed(
            Owner::Observer(me),
            Kind::Code,
            2,
            Between::edge(Phase::FirstLook),
        );
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        assert_eq!(found(note, Entry::FirstLook(me)), Some(Found::NotEntered));
        assert_eq!(found(note, Entry::SecondLook(me)), Some(Found::NotEntered));
        // Member 1 checks member 0's copy before any code, and finds it as it was, then
        // member 0's code; member 2 checks member 0's code. The coordinator checks no code.
        let code = Fixed::of(Owner::Observer(me), Kind::Code).unwrap();
        for other in [Third::One, Third::Two] {
            assert_eq!(
                found(note, Entry::FirstLook(Seat::Member(other))),
                Some(Found::Verdict(Some(Verdict::Found(Finding::FixedDiffers(
                    code.id()
                ))))),
                "{other:?}"
            );
        }
        assert!(is_clear(found(note, Entry::FirstLook(Seat::Coordinator))));
        assert!(!recorded(note));
        // Nothing was spoiled, so repair puts right the code alone, and the member's copy
        // is as clean at the period's end.
        assert_eq!(
            repaired(note),
            vec![(Writer::Kernel(Hart::H1), Name::Fixed(code))]
        );
        let [bytes, label] = slot(Instance::Member(member), SlotId::One);
        let [side_bytes, side_label] = slot(Instance::Side(Side::A), SlotId::One);
        assert_eq!(note.at_end(bytes), note.at_end(side_bytes));
        assert_eq!(note.at_end(label), note.at_end(side_label));
        passes(&run, &fault);
    }

    #[test]
    fn a_vote_that_ends_early_reaches_some_harts_and_the_rule_brings_them_together() {
        // "A vote: the harts it reached set their numbers and the rest do not, and the rule
        // brings them together."
        let fault = OneFault {
            clean: CLEAN,
            what: What::EndsEarly {
                entry: Entry::Vote(Hart::H1),
                after: 2,
            },
        };
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        let (one, two) = (Round::new(1), Round::new(2));
        assert_eq!(note.record_end, [two, two, one, one]);
        assert_eq!(
            repaired(note),
            vec![
                (Writer::Kernel(Hart::H0), Name::Round(Hart::H0)),
                (Writer::Kernel(Hart::H1), Name::Round(Hart::H1))
            ]
        );
        passes(&run, &fault);
    }

    #[test]
    fn a_slow_hart_whose_record_is_lost_is_behind_and_takes_the_others_number() {
        // "A record: that hart is behind and takes the others' number in its repair slice."
        let cuts = [
            (Entry::FirstLook(Seat::Member(Third::Two)), Cut::Whole),
            (Entry::SecondLook(Seat::Member(Third::Two)), Cut::Whole),
            (Entry::Vote(Hart::H3), Cut::Whole),
            (Entry::Record(Hart::H3), Cut::After(0)),
            (Entry::Repair(Hart::H3), Cut::Whole),
        ];
        let fault = OneFault {
            clean: CLEAN,
            what: What::Slow {
                hart: Hart::H3,
                cuts: cuts.to_vec(),
            },
        };
        let run = run(&fault).unwrap();
        let note = fault_note(&run);
        let (one, two) = (Round::new(1), Round::new(2));
        assert_eq!(note.record_end, [two, two, two, one]);
        assert!(recorded(note));
        assert_eq!(
            repaired(note),
            vec![(Writer::Kernel(Hart::H3), Name::Round(Hart::H3))]
        );
        passes(&run, &fault);
    }

    #[test]
    fn a_hart_that_stops_leaves_its_observer_s_answers_and_its_vote_missing_and_no_work() {
        // "One observer's answers and one vote are missing, and its doings do not happen.
        // No work from then on."
        let fault = OneFault {
            clean: CLEAN,
            what: What::Stops {
                hart: Hart::H2,
                at: StopAt::Edge(Phase::FirstLook),
            },
        };
        let run = run(&fault).unwrap();
        let from = run
            .periods
            .iter()
            .skip_while(|note| note.period != run.fault_period);
        for note in from {
            let observer = Seat::Member(Third::One);
            assert_eq!(found(note, Entry::FirstLook(observer)), None);
            assert_eq!(found(note, Entry::SecondLook(observer)), None);
            assert!(note.read.iter().all(|read| read.hart != Hart::H2));
            assert!(!recorded(note), "{:?}", note.period);
        }
        passes(&run, &fault);
    }

    #[test]
    fn a_hart_s_kernel_code_changed_is_found_at_the_next_first_look_and_not_put_right() {
        // "Found at the next first look. Not put right."
        let fault = OneFault {
            clean: CLEAN,
            what: What::Kernel {
                hart: Hart::H0,
                code: Code::new(Kind::Code, 5, one()).unwrap(),
                at: Between::edge(Phase::FirstLook),
            },
        };
        let run = run(&fault).unwrap();
        let kernel = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap();
        let from = run
            .periods
            .iter()
            .skip_while(|note| note.period != run.fault_period);
        for note in from {
            for member in Third::ALL {
                assert_eq!(
                    found(note, Entry::FirstLook(Seat::Member(member))),
                    Some(Found::Verdict(Some(Verdict::Found(Finding::FixedDiffers(
                        kernel.id()
                    )))))
                );
            }
            assert!(note.repair.is_empty());
            assert!(!recorded(note));
        }
        passes(&run, &fault);
    }
}
