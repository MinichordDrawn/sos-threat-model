//! Tests of each kind of entry alone: from a clean state in the middle of a period, it
//! writes exactly the places `protocol.md` says, in the order it says, and no other byte;
//! and run with every count of writes from none to all, what it writes is exactly the first
//! so many of the whole run's. `protocol.md`, "One period", the writes and the entries.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Ended, Limit, Write};
    use crate::testing::tests::at;
    use crate::{Entry, Machine, Phase};
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Hart, Instance, Round, Seat, Side, SlotId, Third};

    /// Clean periods run before the one the entry is in: two, so the entry's period is
    /// period 3, both slots have been written, and the round is 2, whose slot is slot 0.
    const BEFORE: u64 = 2;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    /// `before` with `writes` put in, in order.
    fn applied(before: &Machine, writes: &[Write]) -> Machine {
        let mut machine = before.clone();
        for write in writes {
            machine.put_by_hand(write.name, &write.after).unwrap();
        }
        machine
    }

    /// Runs `entry` on `before` whole, and with every count of writes, and holds it to
    /// writing exactly `want`, in order, and nothing else.
    fn alone(before: &Machine, entry: Entry, want: &[Name]) {
        let mut whole = before.clone();
        let outcome = whole.run(entry, Limit::Whole);
        assert_eq!(outcome.ended, Ended::Whole, "{entry:?}");
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        assert_eq!(names, want, "{entry:?}");
        assert_eq!(whole, applied(before, &outcome.writes), "{entry:?}");
        let all = outcome.writes.len();
        for count in 0..=all {
            let mut cut = before.clone();
            let part = cut.run(entry, Limit::Writes(count));
            assert_eq!(part.writes, outcome.writes[..count], "{entry:?} {count}");
            let ended = if count < all {
                Ended::AtLimit
            } else {
                Ended::Whole
            };
            assert_eq!(part.ended, ended, "{entry:?} {count}");
            assert_eq!(
                cut,
                applied(before, &outcome.writes[..count]),
                "{entry:?} {count}"
            );
        }
    }

    fn slot(instance: Instance, slot: SlotId) -> [Name; 2] {
        let row = row();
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

    fn answers(seat: Seat, second: bool) -> Vec<Name> {
        Hart::ALL
            .map(|copy| {
                if second {
                    Name::Second { by: seat, copy }
                } else {
                    Name::First { by: seat, copy }
                }
            })
            .to_vec()
    }

    #[test]
    fn a_first_look_alone_writes_its_four_answers_in_hart_order() {
        let before = at(BEFORE, Phase::FirstLook);
        for seat in Seat::ALL {
            alone(&before, Entry::FirstLook(seat), &answers(seat, false));
        }
    }

    #[test]
    fn a_doing_alone_writes_its_stage_twice_then_its_slot_s_bytes_then_its_label() {
        let before = at(BEFORE, Phase::Work);
        for side in Side::ALL {
            let doing = Doing::new(row(), side);
            let mut want = vec![
                Name::Stage(doing),
                Name::StagePeriod(doing),
                Name::Stage(doing),
            ];
            want.extend(slot(Instance::Side(side), SlotId::One));
            alone(&before, Entry::Doing(doing), &want);
        }
    }

    #[test]
    fn a_second_look_alone_writes_what_it_holds_then_its_four_answers() {
        let before = at(BEFORE, Phase::SecondLook);
        alone(
            &before,
            Entry::SecondLook(Seat::Coordinator),
            &answers(Seat::Coordinator, true),
        );
        for third in Third::ALL {
            let seat = Seat::Member(third);
            let mut want = slot(Instance::Member(third), SlotId::One).to_vec();
            want.extend(answers(seat, true));
            alone(&before, Entry::SecondLook(seat), &want);
        }
    }

    #[test]
    fn a_vote_alone_writes_its_four_copies_in_hart_order() {
        let before = at(BEFORE, Phase::Vote);
        for hart in Hart::ALL {
            let want = Hart::ALL.map(|copy| Name::Vote { by: hart, copy });
            alone(&before, Entry::Vote(hart), &want);
        }
    }

    #[test]
    fn a_record_alone_writes_its_round_number() {
        let before = at(BEFORE, Phase::Record);
        for hart in Hart::ALL {
            alone(&before, Entry::Record(hart), &[Name::Round(hart)]);
        }
    }

    #[test]
    fn a_clean_repair_slice_alone_writes_nothing() {
        let before = at(BEFORE, Phase::Repair);
        for hart in Hart::ALL {
            alone(&before, Entry::Repair(hart), &[]);
        }
    }

    fn fixed(owner: Owner, kind: Kind) -> Name {
        Name::Fixed(Fixed::of(owner, kind).unwrap())
    }

    fn reference(member: Third) -> Name {
        Name::Reference {
            member,
            of: Fixed::of(Owner::Kernel(Hart::H1), Kind::Code).unwrap(),
        }
    }

    /// The first byte of `name` turned over.
    fn spoil(machine: &mut Machine, name: Name) {
        let mut bytes = machine.read(name).unwrap().to_vec();
        bytes[0] ^= 0xFF;
        machine.put_by_hand(name, &bytes).unwrap();
    }

    #[test]
    fn a_repair_slice_alone_writes_its_number_its_side_its_fixed_things_then_its_member_s() {
        let clean = at(BEFORE, Phase::Repair);
        let round = Name::Round;
        let observer = |seat| Owner::Observer(seat);
        let step = |side| Owner::Doing(Doing::new(row(), side));
        let member = |third| Seat::Member(third);
        // By the repair phase round 3 is recorded, so the slot for the round is slot 1.
        // Slot 0 is scratch now, and repair never touches it.
        let r = SlotId::One;
        let cases: [(Hart, Vec<Name>, Vec<Name>); 4] = [
            (
                Hart::H0,
                vec![
                    slot(Instance::Side(Side::A), r)[0],
                    fixed(observer(Seat::Coordinator), Kind::Code),
                    fixed(step(Side::A), Kind::PageTable),
                ],
                vec![
                    round(Hart::H0),
                    slot(Instance::Side(Side::A), r)[0],
                    slot(Instance::Side(Side::A), r)[1],
                    fixed(observer(Seat::Coordinator), Kind::Code),
                    fixed(step(Side::A), Kind::PageTable),
                ],
            ),
            (
                Hart::H1,
                vec![
                    fixed(observer(member(Third::Zero)), Kind::Code),
                    slot(Instance::Member(Third::Zero), r)[1],
                    reference(Third::Zero),
                ],
                vec![
                    round(Hart::H1),
                    fixed(observer(member(Third::Zero)), Kind::Code),
                    slot(Instance::Member(Third::Zero), r)[0],
                    slot(Instance::Member(Third::Zero), r)[1],
                    reference(Third::Zero),
                ],
            ),
            (
                Hart::H2,
                vec![
                    slot(Instance::Side(Side::B), r)[1],
                    fixed(observer(member(Third::One)), Kind::PageTable),
                    fixed(step(Side::B), Kind::Code),
                    reference(Third::One),
                ],
                vec![
                    round(Hart::H2),
                    slot(Instance::Side(Side::B), r)[0],
                    slot(Instance::Side(Side::B), r)[1],
                    fixed(observer(member(Third::One)), Kind::PageTable),
                    fixed(step(Side::B), Kind::Code),
                    reference(Third::One),
                ],
            ),
            (
                Hart::H3,
                vec![
                    fixed(observer(member(Third::Two)), Kind::PageTable),
                    slot(Instance::Member(Third::Two), r)[0],
                    reference(Third::Two),
                ],
                vec![
                    round(Hart::H3),
                    fixed(observer(member(Third::Two)), Kind::PageTable),
                    slot(Instance::Member(Third::Two), r)[0],
                    slot(Instance::Member(Third::Two), r)[1],
                    reference(Third::Two),
                ],
            ),
        ];
        for (hart, spoiled, want) in cases {
            let mut before = clean.clone();
            for name in spoiled {
                spoil(&mut before, name);
            }
            before
                .put_by_hand(Name::Round(hart), &Round::new(9).encode())
                .unwrap();
            alone(&before, Entry::Repair(hart), &want);
            let mut after = before.clone();
            after.run(Entry::Repair(hart), Limit::Whole);
            assert_eq!(after, clean, "{hart:?}");
        }
    }
}
