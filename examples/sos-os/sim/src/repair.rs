//! A hart's repair slice, as an entry. `protocol.md`, "One period", step 7, "Round numbers
//! that differ", and the column "Put right, in the repair phase" of the table under
//! "Everything that is stored".
//!
//! The entry is `period`'s, [`sos_period::repair`], run over the simulator's store. These
//! are the simulator's tests of it.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Ended, Limit, Outcome, Repaired};
    use crate::testing::tests::at;
    use crate::{Entry, Machine, Phase};
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Hart, Instance, Round, Seat, Side, SlotId, Third};

    /// A machine one clean period on, at the start of its second period's repair phase:
    /// every hart holds round 1, whose slot is slot 1.
    fn at_repair() -> Machine {
        at(0, Phase::Repair)
    }

    /// The first byte of `name` turned over.
    fn spoil(machine: &mut Machine, name: Name) {
        let mut bytes = machine.read(name).unwrap().to_vec();
        bytes[0] ^= 0xFF;
        machine.put_by_hand(name, &bytes).unwrap();
    }

    fn fixed(owner: Owner, kind: Kind) -> Fixed {
        Fixed::of(owner, kind).unwrap()
    }

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    fn slot_names(instance: Instance) -> [Name; 2] {
        let (row, slot) = (row(), SlotId::One);
        [
            Name::Bytes {
                row,
                instance,
                slot,
            },
            Name::Label {
                row,
                instance,
                slot,
            },
        ]
    }

    /// Runs `hart`'s repair slice whole, and checks that it ended whole and that every
    /// write it made left its place as the machine `clean` has it.
    fn repair(machine: &mut Machine, hart: Hart, clean: &Machine) -> Outcome {
        let outcome = machine.run(Entry::Repair(hart), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        for write in &outcome.writes {
            assert_eq!(
                Some(write.after.as_slice()),
                clean.read(write.name),
                "{:?}",
                write.name
            );
        }
        outcome
    }

    fn names(outcome: &Outcome) -> Vec<Name> {
        outcome.writes.iter().map(|write| write.name).collect()
    }

    fn writers(outcome: &Outcome) -> Vec<Writer> {
        outcome.writes.iter().map(|write| write.by).collect()
    }

    #[test]
    fn a_clean_repair_slice_writes_nothing_and_enters_its_observer() {
        let mut machine = at_repair();
        for hart in Hart::ALL {
            let outcome = machine.run(Entry::Repair(hart), Limit::Whole);
            assert_eq!(outcome.ended, Ended::Whole);
            assert!(outcome.writes.is_empty(), "{hart:?}");
            assert_eq!(
                outcome.did,
                Did::Repair(Repaired {
                    entered: Some(true)
                })
            );
        }
    }

    #[test]
    fn step_1_a_hart_whose_number_differs_from_three_takes_theirs() {
        let clean = at_repair();
        let mut machine = clean.clone();
        machine
            .put_by_hand(Name::Round(Hart::H1), &Round::new(7).encode())
            .unwrap();
        let outcome = repair(&mut machine, Hart::H1, &clean);
        assert_eq!(names(&outcome), vec![Name::Round(Hart::H1)]);
        assert_eq!(writers(&outcome), vec![Writer::Kernel(Hart::H1)]);
        assert_eq!(machine, clean);
    }

    #[test]
    fn step_2_a_side_s_writer_copies_its_slot_for_the_round_back_bytes_then_label() {
        let clean = at_repair();
        let mut machine = clean.clone();
        let [bytes, label] = slot_names(Instance::Side(Side::A));
        spoil(&mut machine, bytes);
        let outcome = repair(&mut machine, Hart::H0, &clean);
        assert_eq!(names(&outcome), vec![bytes, label]);
        assert_eq!(writers(&outcome), vec![Writer::Kernel(Hart::H0); 2]);
        assert_eq!(machine, clean);
    }

    #[test]
    fn step_3_a_hart_copies_the_code_and_page_tables_it_writes_from_the_references() {
        let clean = at_repair();
        let mut machine = clean.clone();
        let code = Name::Fixed(fixed(Owner::Observer(Seat::Coordinator), Kind::Code));
        let table = Name::Fixed(fixed(
            Owner::Doing(Doing::new(row(), Side::A)),
            Kind::PageTable,
        ));
        spoil(&mut machine, table);
        spoil(&mut machine, code);
        let outcome = repair(&mut machine, Hart::H0, &clean);
        assert_eq!(names(&outcome), vec![code, table]);
        assert_eq!(writers(&outcome), vec![Writer::Kernel(Hart::H0); 2]);
        assert_eq!(machine, clean);
    }

    #[test]
    fn step_4_an_entered_member_copies_its_slot_back_then_sets_its_references() {
        let clean = at_repair();
        let mut machine = clean.clone();
        let [bytes, label] = slot_names(Instance::Member(Third::Two));
        let reference = Name::Reference {
            member: Third::Two,
            of: fixed(Owner::Kernel(Hart::H0), Kind::Code),
        };
        spoil(&mut machine, reference);
        spoil(&mut machine, label);
        let outcome = repair(&mut machine, Hart::H3, &clean);
        assert_eq!(names(&outcome), vec![bytes, label, reference]);
        assert_eq!(
            writers(&outcome),
            vec![Writer::Observer(Seat::Member(Third::Two)); 3]
        );
        assert_eq!(
            outcome.did,
            Did::Repair(Repaired {
                entered: Some(true)
            })
        );
        assert_eq!(machine, clean);
    }

    #[test]
    fn step_4_a_member_whose_code_two_references_do_not_agree_on_is_not_entered() {
        let clean = at_repair();
        let mut machine = clean.clone();
        let code = fixed(Owner::Observer(Seat::Member(Third::Two)), Kind::Code);
        machine
            .put_by_hand(
                Name::Reference {
                    member: Third::Zero,
                    of: code,
                },
                &[1; 8],
            )
            .unwrap();
        machine
            .put_by_hand(
                Name::Reference {
                    member: Third::One,
                    of: code,
                },
                &[2; 8],
            )
            .unwrap();
        let [bytes, _] = slot_names(Instance::Member(Third::Two));
        spoil(&mut machine, bytes);
        let before = machine.clone();
        let outcome = machine.run(Entry::Repair(Hart::H3), Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole);
        assert!(outcome.writes.is_empty());
        assert_eq!(
            outcome.did,
            Did::Repair(Repaired {
                entered: Some(false)
            })
        );
        assert_eq!(machine, before);
    }

    #[test]
    fn a_repair_slice_runs_steps_1_to_3_then_its_observer_for_step_4() {
        let clean = at_repair();
        let mut machine = clean.clone();
        // One part has five instances, and a slot is copied back only when the other four
        // agree, so only one instance is spoiled here: side B's. The member's own step 2 is
        // the test above.
        let side = slot_names(Instance::Side(Side::B));
        let own_code = Name::Fixed(fixed(Owner::Observer(Seat::Member(Third::One)), Kind::Code));
        let step_code = Name::Fixed(fixed(Owner::Doing(Doing::new(row(), Side::B)), Kind::Code));
        let reference = Name::Reference {
            member: Third::One,
            of: fixed(Owner::Kernel(Hart::H3), Kind::PageTable),
        };
        for name in [reference, step_code, own_code, side[1]] {
            spoil(&mut machine, name);
        }
        machine
            .put_by_hand(Name::Round(Hart::H2), &Round::new(0).encode())
            .unwrap();
        let outcome = repair(&mut machine, Hart::H2, &clean);
        let kernel = Writer::Kernel(Hart::H2);
        let member = Writer::Observer(Seat::Member(Third::One));
        assert_eq!(
            names(&outcome),
            vec![
                Name::Round(Hart::H2),
                side[0],
                side[1],
                own_code,
                step_code,
                reference,
            ]
        );
        assert_eq!(
            writers(&outcome),
            vec![kernel, kernel, kernel, kernel, kernel, member]
        );
        assert_eq!(machine, clean);
    }
}
