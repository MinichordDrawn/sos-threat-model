//! Tests that the rules decide and the machine only carries their decisions: two single
//! faults from `protocol.md`'s table under "One fault at a time", put in by hand, to show
//! the pieces fit. The full run of every fault is the next brief's.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Done, Outcome, Recorded, Voted};
    use crate::testing::tests::{at, run_phases_from};
    use crate::{Entry, Machine, Phase};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Round, Say, Seat, Side, SlotId, Third, Tick, Verdict, Vote,
    };

    fn did(outcomes: &[Outcome], entry: Entry) -> &Outcome {
        outcomes
            .iter()
            .find(|outcome| outcome.entry == entry)
            .unwrap()
    }

    /// The vote a vote entry gave, if it ran.
    fn vote_of(outcome: &Outcome) -> Option<Vote> {
        match outcome.did {
            Did::Vote(Voted { vote, .. }) => vote,
            _ => None,
        }
    }

    /// The round number a record entry set, if it ran and set one.
    fn set_by(outcome: &Outcome) -> Option<Option<Round>> {
        match outcome.did {
            Did::Record(Recorded { set, .. }) => Some(set),
            _ => None,
        }
    }

    /// The verdict a look entry gave, if it ran and had one.
    fn verdict_of(outcome: &Outcome) -> Option<Verdict> {
        match outcome.did {
            Did::Look(looked) => looked.verdict,
            _ => None,
        }
    }

    fn rounds(machine: &Machine) -> Vec<Round> {
        Hart::ALL
            .map(|hart| {
                Round::decode(&machine.read(Name::Round(hart)).unwrap().try_into().unwrap())
            })
            .to_vec()
    }

    #[test]
    fn one_first_answer_changed_to_a_finding_on_one_hart_stops_that_hart_and_every_record() {
        let mut machine = at(1, Phase::Work);
        let now = Tick::new(2);
        machine
            .put_by_hand(
                Name::First {
                    by: Seat::Member(Third::One),
                    copy: Hart::H2,
                },
                &First::new(now, Verdict::Found(Finding::RoundsDiffer)).encode(),
            )
            .unwrap();
        let outcomes = run_phases_from(&mut machine, Phase::Work);
        let row = Row::all().next().unwrap();
        let side_b = did(&outcomes, Entry::Doing(Doing::new(row, Side::B)));
        assert_eq!(
            side_b.did,
            Did::Doing(Done {
                permit_at_step: Some(false),
                ..Done::default()
            })
        );
        assert!(side_b.writes.is_empty());
        let vote = vote_of(did(&outcomes, Entry::Vote(Hart::H2))).unwrap();
        assert_eq!(vote.say(), Say::No);
        for hart in Hart::ALL {
            let set = set_by(did(&outcomes, Entry::Record(hart)));
            assert_eq!(set, Some(None), "{hart:?}");
        }
        assert_eq!(rounds(&machine), vec![Round::new(1); 4]);
        for outcome in machine.clean_period().unwrap() {
            if let Entry::Repair(_) = outcome.entry {
                assert!(outcome.writes.is_empty(), "{:?}", outcome.entry);
            }
        }
        assert_eq!(rounds(&machine), vec![Round::new(2); 4]);
    }

    #[test]
    fn one_byte_of_side_a_s_slot_for_the_round_changed_is_found_and_copied_back() {
        let mut machine = at(1, Phase::FirstLook);
        let row = Row::all().next().unwrap();
        let instance = Instance::Side(Side::A);
        let slot = SlotId::One;
        let bytes = Name::Bytes {
            row,
            instance,
            slot,
        };
        let label = Name::Label {
            row,
            instance,
            slot,
        };
        let held = machine.read(bytes).unwrap().to_vec();
        let mut changed = held.clone();
        changed[3] ^= 0x10;
        machine.put_by_hand(bytes, &changed).unwrap();
        let outcomes = run_phases_from(&mut machine, Phase::FirstLook);
        for seat in Seat::ALL {
            let verdict = verdict_of(did(&outcomes, Entry::FirstLook(seat)));
            assert!(
                matches!(verdict, Some(Verdict::Found(_))),
                "{seat:?}: {verdict:?}"
            );
        }
        for hart in Hart::ALL {
            let set = set_by(did(&outcomes, Entry::Record(hart)));
            assert_eq!(set, Some(None), "{hart:?}");
        }
        assert_eq!(rounds(&machine), vec![Round::new(1); 4]);
        let repair = did(&outcomes, Entry::Repair(Hart::H0));
        let names: Vec<Name> = repair.writes.iter().map(|write| write.name).collect();
        assert_eq!(names, vec![bytes, label]);
        assert!(repair
            .writes
            .iter()
            .all(|write| write.by == Writer::Kernel(Hart::H0)));
        assert_eq!(repair.writes[0].after, held);
        for hart in [Hart::H1, Hart::H2, Hart::H3] {
            assert!(did(&outcomes, Entry::Repair(hart)).writes.is_empty());
        }
        assert_eq!(machine.read(bytes).unwrap(), held);
        machine.clean_period().unwrap();
        assert_eq!(rounds(&machine), vec![Round::new(2); 4]);
    }

    #[test]
    fn the_last_copy_of_a_second_answer_turned_to_this_period_leaves_that_look_unmade() {
        // H3's copy of member 1's second answer, made this period's before the second
        // look: the look does nothing, the other harts lack its answer, and nothing is
        // recorded. The next period records.
        let mut machine = at(1, Phase::SecondLook);
        let seat = Seat::Member(Third::One);
        let clear = Verdict::Clear {
            round: Round::new(1),
        };
        let last = Name::Second {
            by: seat,
            copy: Hart::H3,
        };
        machine
            .put_by_hand(last, &sos_types::Second::new(Tick::new(2), clear).encode())
            .unwrap();
        let outcomes = run_phases_from(&mut machine, Phase::SecondLook);
        assert!(did(&outcomes, Entry::SecondLook(seat)).writes.is_empty());
        for hart in Hart::ALL {
            assert_eq!(
                set_by(did(&outcomes, Entry::Record(hart))),
                Some(None),
                "{hart:?}"
            );
        }
        assert_eq!(rounds(&machine), vec![Round::new(1); 4]);
        machine.clean_period().unwrap();
        assert_eq!(rounds(&machine), vec![Round::new(2); 4]);
    }

    #[test]
    fn a_stage_s_period_turned_to_this_period_before_its_fill_leaves_that_doing_undone() {
        let mut machine = at(1, Phase::Work);
        let row = Row::all().next().unwrap();
        let doing = Doing::new(row, Side::B);
        machine
            .put_by_hand(Name::StagePeriod(doing), &Tick::new(2).encode())
            .unwrap();
        let outcomes = run_phases_from(&mut machine, Phase::Work);
        let doing_b = did(&outcomes, Entry::Doing(doing));
        assert!(doing_b.writes.is_empty());
        assert_eq!(
            doing_b.did,
            Did::Doing(Done {
                permit_at_step: Some(true),
                labelled: Some(false),
                ..Done::default()
            })
        );
        for hart in Hart::ALL {
            assert_eq!(
                set_by(did(&outcomes, Entry::Record(hart))),
                Some(None),
                "{hart:?}"
            );
        }
        machine.clean_period().unwrap();
        assert_eq!(rounds(&machine), vec![Round::new(2); 4]);
    }
}
