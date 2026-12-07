//! A hand's write inside an entry: bytes put at a name from outside the machine, landing
//! right after a given count of the entry's writes, before the entry reads or writes
//! anything more. `simulator.md`, "The faults", where a fault lands: a stage
//! changed before its step writes it and after its step, before the copy; a member's own
//! other slot changed after its second look has copied it and before the look checks it;
//! a wrong member spoiling what it holds after that copy.
//!
//! It lands in the store's write, right after the write that makes the count, so nothing of
//! the entry can come between. It is not a write of the entry: it is not listed among the
//! entry's writes, not counted against its limit, and has no writer to check.

use crate::Fault;
use sos_parts::map::Name;

/// A hand's write, asked for with an entry: after `after` of the entry's writes, the bytes
/// at `name` become `bytes`. After none, it lands before the entry reads anything.
///
/// Made only by [`Hand::new`], which refuses bytes not of the place's length, so a hand
/// that is made can always land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hand {
    after: usize,
    name: Name,
    bytes: Vec<u8>,
}

impl Hand {
    /// The hand that puts `bytes` at `name` after `after` of the entry's writes, or
    /// `WrongLength` if the bytes are not the place's length.
    pub fn new(after: usize, name: Name, bytes: Vec<u8>) -> Result<Hand, Fault> {
        if bytes.len() != name.place().length() {
            return Err(Fault::WrongLength {
                name,
                length: bytes.len(),
            });
        }
        Ok(Hand { after, name, bytes })
    }

    /// After how many of the entry's writes it lands.
    pub const fn after(&self) -> usize {
        self.after
    }

    /// The place it writes.
    pub const fn name(&self) -> Name {
        self.name
    }

    /// The bytes it puts there.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// What became of a hand asked for with an entry, or of a landing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handed {
    /// None was asked for.
    NotAsked,
    /// It landed: a hand at its count, a landing once its piece was let in.
    Landed {
        /// The place it wrote.
        name: Name,
        /// The bytes there before.
        before: Vec<u8>,
        /// The bytes there after.
        after: Vec<u8>,
    },
    /// It did not land: the entry ended before making a hand's count of writes, or before
    /// a landing's piece was let in.
    NotLanded,
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::outcome::{Did, Done, Ended, Limit, Looked, Outcome, Write};
    use crate::testing::tests::at;
    use crate::{Entry, Machine, Phase, Told};
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
    use sos_parts::tables::{Doing, Row, PARTS};
    use sos_types::{
        Finding, First, Hart, Instance, Part, Round, Seat, Side, SlotId, Third, Tick, Verdict,
        HARTS, PATTERN, ROUND_LEN,
    };

    /// Clean periods run before the entry's: one, so the entry is in period 2, round 1 is
    /// held, its slot is slot 1, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    /// The slot round 2 is made in.
    const N: SlotId = SlotId::Zero;

    /// The slot of round 1, the round held.
    const R: SlotId = SlotId::One;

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

    /// `name`'s bytes with every bit of the first byte turned over.
    fn spoiled(machine: &Machine, name: Name) -> Vec<u8> {
        let mut bytes = machine.read(name).unwrap().to_vec();
        bytes[0] ^= 0xFF;
        bytes
    }

    /// `before` with `writes` put in, in order.
    fn applied(before: &Machine, writes: &[Write]) -> Machine {
        let mut machine = before.clone();
        for write in writes {
            machine.put_by_hand(write.name, &write.after).unwrap();
        }
        machine
    }

    fn done(outcome: &Outcome) -> Done {
        match outcome.did {
            Did::Doing(done) => done,
            _ => Done::default(),
        }
    }

    #[test]
    fn a_hand_is_made_only_with_bytes_of_its_place_s_length() {
        for name in Name::all() {
            let length = name.place().length();
            let hand = Hand::new(3, name, vec![7; length]).unwrap();
            assert_eq!(
                (hand.after(), hand.name(), hand.bytes()),
                (3, name, &vec![7; length][..])
            );
            for wrong in [0, length - 1, length + 1] {
                assert_eq!(
                    Hand::new(0, name, vec![7; wrong]),
                    Err(Fault::WrongLength {
                        name,
                        length: wrong
                    }),
                    "{name:?}"
                );
            }
        }
    }

    #[test]
    fn a_hand_after_the_fill_changes_the_stage_before_the_step_writes_it() {
        let mut machine = at(BEFORE, Phase::Work);
        let doing = Doing::new(row(), Side::A);
        let changed = KernelPart::untyped(Counter::new(9)).encode().to_vec();
        let hand = Hand::new(2, Name::Stage(doing), changed.clone()).unwrap();
        let outcome = machine.run_with_hand(Entry::Doing(doing), Limit::Whole, hand);
        assert_eq!(
            outcome.hand,
            Handed::Landed {
                name: Name::Stage(doing),
                before: vec![PATTERN; KERNEL_PART_LEN],
                after: changed.clone(),
            }
        );
        assert_eq!(outcome.writes.len(), 5);
        assert_eq!(outcome.writes[2].before, changed, "the step writes over it");
        assert_eq!(
            machine.read(bytes(Instance::Side(Side::A), N)).unwrap(),
            KernelPart::untyped(Counter::new(2)).encode()
        );
    }

    #[test]
    fn a_hand_after_the_step_changes_what_the_kernel_copies() {
        let mut machine = at(BEFORE, Phase::Work);
        let doing = Doing::new(row(), Side::B);
        let changed = KernelPart::untyped(Counter::new(9)).encode().to_vec();
        let hand = Hand::new(3, Name::Stage(doing), changed.clone()).unwrap();
        let outcome = machine.run_with_hand(Entry::Doing(doing), Limit::Whole, hand);
        assert!(matches!(outcome.hand, Handed::Landed { .. }));
        assert_eq!(outcome.writes[3].name, bytes(Instance::Side(Side::B), N));
        assert_eq!(outcome.writes[3].after, changed);
        assert_eq!(
            machine.read(bytes(Instance::Side(Side::B), N)).unwrap(),
            changed
        );
    }

    #[test]
    fn a_hand_after_a_member_s_copy_is_found_by_its_own_check() {
        let mut machine = at(BEFORE, Phase::SecondLook);
        let own = bytes(Instance::Member(Third::One), N);
        let changed = spoiled(&machine, bytes(Instance::Side(Side::A), N));
        let hand = Hand::new(2 * PARTS, own, changed.clone()).unwrap();
        let entry = Entry::SecondLook(Seat::Member(Third::One));
        let outcome = machine.run_with_hand(entry, Limit::Whole, hand);
        assert!(matches!(outcome.hand, Handed::Landed { .. }));
        let step = row().part_row().part().step();
        assert_eq!(
            outcome.did,
            Did::Look(Looked {
                verdict: Some(Verdict::Found(Finding::ResultsDiffer(step)))
            })
        );
        assert_eq!(machine.read(own).unwrap(), changed);
    }

    #[test]
    fn a_wrong_member_spoils_what_it_holds_after_its_copy_and_before_its_answers() {
        let mut machine = at(BEFORE, Phase::SecondLook);
        let own = bytes(Instance::Member(Third::Two), R);
        let changed = spoiled(&machine, own);
        let hand = Hand::new(2 * PARTS, own, changed.clone()).unwrap();
        let seat = Seat::Member(Third::Two);
        let told = Told::SecondLook {
            seat,
            answers: [Some(Verdict::Clear {
                round: Round::new(1),
            }); HARTS],
        };
        let outcome = machine.run_as_told_with_hand(&told, Limit::Whole, hand);
        assert!(matches!(outcome.hand, Handed::Landed { .. }));
        let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
        let mut want = vec![
            bytes(Instance::Member(Third::Two), N),
            Name::Label {
                row: row(),
                instance: Instance::Member(Third::Two),
                slot: N,
            },
        ];
        want.extend(Hart::ALL.map(|copy| Name::Second { by: seat, copy }));
        assert_eq!(names, want);
        assert_eq!(machine.read(own).unwrap(), changed);
    }

    #[test]
    fn a_first_answer_changed_after_the_step_s_write_leaves_no_permit_for_the_copy() {
        let mut machine = at(BEFORE, Phase::Work);
        let doing = Doing::new(row(), Side::A);
        let found = First::new(Tick::new(2), Verdict::Found(Finding::RoundsDiffer));
        let answer = Name::First {
            by: Seat::Coordinator,
            copy: Hart::H0,
        };
        let hand = Hand::new(3, answer, found.encode().to_vec()).unwrap();
        let outcome = machine.run_with_hand(Entry::Doing(doing), Limit::Whole, hand);
        assert!(matches!(outcome.hand, Handed::Landed { .. }));
        assert_eq!(
            done(&outcome),
            Done {
                permit_at_step: Some(true),
                labelled: Some(true),
                entered: true,
                said_done: true,
                permit_at_copy: Some(false),
            }
        );
        assert_eq!(outcome.writes.len(), 3);
        assert_eq!(outcome.ended, Ended::Whole);
    }

    /// An entry of every kind, each from a state where it writes something: a repair slice
    /// from one where member 0's code and its copy's slot for the round are spoiled.
    fn every_kind() -> Vec<(Machine, Entry)> {
        let mut repair = at(BEFORE, Phase::Repair);
        let code =
            Name::Fixed(Fixed::of(Owner::Observer(Seat::Member(Third::Zero)), Kind::Code).unwrap());
        let copy = bytes(Instance::Member(Third::Zero), SlotId::Zero);
        for name in [code, copy] {
            let spoilt = spoiled(&repair, name);
            repair.put_by_hand(name, &spoilt).unwrap();
        }
        vec![
            (
                at(BEFORE, Phase::FirstLook),
                Entry::FirstLook(Seat::Member(Third::Zero)),
            ),
            (
                at(BEFORE, Phase::Work),
                Entry::Doing(Doing::new(row(), Side::B)),
            ),
            (
                at(BEFORE, Phase::SecondLook),
                Entry::SecondLook(Seat::Member(Third::One)),
            ),
            (at(BEFORE, Phase::Vote), Entry::Vote(Hart::H2)),
            (at(BEFORE, Phase::Record), Entry::Record(Hart::H3)),
            (repair, Entry::Repair(Hart::H1)),
        ]
    }

    #[test]
    fn every_count_lands_the_hand_at_that_count_and_nowhere_else() {
        for (before, entry) in every_kind() {
            let mut whole_machine = before.clone();
            let whole = whole_machine.run(entry, Limit::Whole);
            let count = whole.writes.len();
            assert!(count > 0, "{entry:?}");
            let target = whole.writes[count - 1].name;
            let marker = vec![0xEE; target.place().length()];
            let whole_names: Vec<Name> = whole.writes.iter().map(|write| write.name).collect();
            for after in 0..=count {
                let mut machine = before.clone();
                let hand = Hand::new(after, target, marker.clone()).unwrap();
                let outcome = machine.run_with_hand(entry, Limit::Whole, hand);
                let at_count = applied(&before, &whole.writes[..after]);
                assert_eq!(
                    outcome.hand,
                    Handed::Landed {
                        name: target,
                        before: at_count.read(target).unwrap().to_vec(),
                        after: marker.clone(),
                    },
                    "{entry:?} {after}"
                );
                assert_eq!(outcome.writes[..after], whole.writes[..after]);
                let names: Vec<Name> = outcome.writes.iter().map(|write| write.name).collect();
                assert_eq!(names, whole_names, "{entry:?} {after}");
                if let Some(next) = outcome.writes[after..]
                    .iter()
                    .find(|write| write.name == target)
                {
                    assert_eq!(next.before, marker, "{entry:?} {after}");
                }
                let mut want = whole_machine.clone();
                if after == count {
                    want.put_by_hand(target, &marker).unwrap();
                }
                assert_eq!(machine, want, "{entry:?} {after}");
            }
        }
    }

    #[test]
    fn an_entry_with_a_hand_that_never_lands_is_byte_for_byte_the_entry_without_one() {
        for (before, entry) in every_kind() {
            let mut without = before.clone();
            let plain = without.run(entry, Limit::Whole);
            let mut with = before.clone();
            let never = plain.writes.len() + 1;
            let hand = Hand::new(never, Name::Round(Hart::H0), vec![0xEE; ROUND_LEN]).unwrap();
            let handed = with.run_with_hand(entry, Limit::Whole, hand);
            assert_eq!(handed.hand, Handed::NotLanded, "{entry:?}");
            assert_eq!(plain.hand, Handed::NotAsked);
            assert_eq!(
                (handed.ended, handed.writes, handed.did),
                (plain.ended, plain.writes, plain.did),
                "{entry:?}"
            );
            assert_eq!(with, without, "{entry:?}");
        }
    }

    #[test]
    fn a_hand_lands_after_the_last_write_a_limit_allows_and_not_past_it() {
        let (before, entry) = (at(BEFORE, Phase::Vote), Entry::Vote(Hart::H1));
        let target = Name::Round(Hart::H0);
        let hand = Hand::new(3, target, vec![0xEE; ROUND_LEN]).unwrap();
        let outcome = before.clone().run_with_hand(entry, Limit::Writes(2), hand);
        assert_eq!(outcome.ended, Ended::AtLimit);
        assert_eq!(outcome.hand, Handed::NotLanded);
        let hand = Hand::new(2, target, vec![0xEE; ROUND_LEN]).unwrap();
        let outcome = before.clone().run_with_hand(entry, Limit::Writes(2), hand);
        assert!(matches!(outcome.hand, Handed::Landed { .. }));
        assert_eq!(outcome.writes.len(), 2);
    }

    #[test]
    fn a_doing_as_told_takes_a_hand_at_every_count() {
        let before = at(BEFORE, Phase::Work);
        let doing = Doing::new(row(), Side::A);
        let told = Told::Doing {
            doing,
            leaves: crate::Leaves::Stage(KernelPart::untyped(Counter::new(5)).encode().to_vec()),
        };
        let whole = before.clone().run_as_told(&told, Limit::Whole);
        let target = Name::Stage(doing);
        for after in 0..=whole.writes.len() {
            let hand = Hand::new(after, target, vec![0xEE; KERNEL_PART_LEN]).unwrap();
            let outcome = before
                .clone()
                .run_as_told_with_hand(&told, Limit::Whole, hand);
            let at_count = applied(&before, &whole.writes[..after]);
            assert_eq!(
                outcome.hand,
                Handed::Landed {
                    name: target,
                    before: at_count.read(target).unwrap().to_vec(),
                    after: vec![0xEE; KERNEL_PART_LEN],
                },
                "{after}"
            );
        }
    }
}
