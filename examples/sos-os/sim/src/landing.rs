//! A change that lands inside a user piece: one byte of the piece's own owner's code or
//! page table changed just after the comparison before the piece has let it in, and before
//! the piece does anything. `protocol.md`, "What one fault is": an observer's or a step's
//! code or page table changed, by which that observer or that doing may do wrong until the
//! code is put right; "One period": before any user piece is entered, its owner's code and
//! page table must equal two or more of the references.
//!
//! On the machine a changed owner can do wrong only by such a change: one that lands
//! between entries is met by the comparison at the owner's next entry, and the owner is not
//! entered. One that lands while its piece runs, after the comparison, is met by nothing in
//! that piece.
//!
//! A landing is made only for a user piece, and only of a thing of that piece's own owner,
//! so a landing that changes anything else, or that waits on a piece no comparison lets in,
//! cannot be written. It lands in the store with no writer check, is not one of the entry's
//! writes, is not counted against its limit, and lands once.

use crate::change::ByteChange;
use crate::Piece;
use sos_parts::domain::Domain;
use sos_parts::fixed::Owner;

/// A change to a user piece's own owner's code or page table, landing just after the
/// comparison has let the piece in. Made only by [`Landing::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landing {
    piece: Piece,
    change: ByteChange,
}

impl Landing {
    /// `change` landing in `piece` just after the comparison lets it in; `None` where
    /// `piece` is one of the kernel's own, which no comparison lets in, or where `change`
    /// is not of the code or page table `piece` runs on.
    pub fn new(piece: Piece, change: ByteChange) -> Option<Landing> {
        let owner = match piece.domain() {
            Domain::Observer(seat) => Owner::Observer(seat),
            Domain::Step(doing) => Owner::Doing(doing),
            // No piece of the kernel's scope is in a program's domain.
            Domain::HartKernel(_) | Domain::Program(_) => return None,
        };
        (change.owner() == Some(owner)).then_some(Landing { piece, change })
    }

    /// The user piece it lands in.
    pub const fn piece(self) -> Piece {
        self.piece
    }

    /// The change it makes.
    pub const fn change(self) -> ByteChange {
        self.change
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::outcome::{Did, Done, Ended, Limit, LookedAsTold, Repaired};
    use crate::testing::tests::at;
    use crate::{schedule, Entry, Handed, Leaves, Machine, Phase, Told};
    use core::num::NonZeroU8;
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind};
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Hart, Instance, Part, Round, Seat, SlotId, Third, Verdict, HARTS, PATTERN};

    /// Period 2 of a clean run: round 1 is held, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    /// `owner`'s thing of `kind`.
    fn thing(owner: Owner, kind: Kind) -> Name {
        Name::Fixed(Fixed::of(owner, kind).unwrap())
    }

    /// Byte 3 of `owner`'s thing of `kind`, with bit 6 turned over.
    fn change(owner: Owner, kind: Kind) -> ByteChange {
        ByteChange::new(thing(owner, kind), 3, NonZeroU8::new(0x40).unwrap()).unwrap()
    }

    /// Every piece of every entry of the schedule, each once.
    fn pieces() -> Vec<Piece> {
        let mut all = Vec::new();
        for entry in schedule() {
            let mut next = Some(entry.first_piece());
            while let Some(piece) = next {
                all.push(piece);
                next = piece.next();
            }
        }
        all
    }

    /// Every owner of a code and a page table: each observer, each doing's step, and each
    /// hart's kernel.
    fn owners() -> Vec<Owner> {
        Seat::ALL
            .map(Owner::Observer)
            .into_iter()
            .chain(Doing::all().map(Owner::Doing))
            .chain(Hart::ALL.map(Owner::Kernel))
            .collect()
    }

    /// The owner each user piece runs on, written out from `protocol.md`'s "Who is where"
    /// and `spaces.md`'s pieces: a look and a member's step 4 on its observer's code, a
    /// step on its doing's. `None` for the kernel's own pieces.
    fn runs_on(piece: Piece) -> Option<Owner> {
        match piece {
            Piece::FirstLook(seat) | Piece::SecondLook(seat) => Some(Owner::Observer(seat)),
            Piece::MemberRepair(member) => Some(Owner::Observer(Seat::Member(member))),
            Piece::Step(doing) => Some(Owner::Doing(doing)),
            Piece::Drain
            | Piece::CheckAndFill(_)
            | Piece::Copy(_)
            | Piece::Send
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_) => None,
        }
    }

    #[test]
    fn a_landing_is_made_only_in_a_user_piece_and_only_of_its_own_owner_s_code_or_page_table() {
        let mut made = 0;
        for piece in pieces() {
            for owner in owners() {
                for kind in Kind::ALL {
                    let landing = Landing::new(piece, change(owner, kind));
                    if runs_on(piece) == Some(owner) {
                        let landing = landing.unwrap();
                        assert_eq!(landing.piece(), piece);
                        assert_eq!(landing.change(), change(owner, kind));
                        made += 1;
                    } else {
                        assert_eq!(landing, None, "{piece:?} {owner:?} {kind:?}");
                    }
                }
            }
        }
        // Eight looks, two steps and three members' step 4, each with its code and its
        // page table.
        assert_eq!(made, (8 + 2 + 3) * 2);
        let slot = Name::Bytes {
            row: row(),
            instance: Instance::Member(Third::Zero),
            slot: SlotId::Zero,
        };
        let other = ByteChange::new(slot, 0, NonZeroU8::new(1).unwrap()).unwrap();
        assert_eq!(
            Landing::new(Piece::FirstLook(Seat::Member(Third::Zero)), other),
            None
        );
    }

    /// What `name` holds in `machine`, with `change` made.
    fn changed(machine: &Machine, change: ByteChange) -> Vec<u8> {
        change.applied(machine.read(change.name()).unwrap())
    }

    /// Clear for round 1 to every hart.
    fn clear() -> [Option<Verdict>; HARTS] {
        [Some(Verdict::Clear {
            round: Round::new(1),
        }); HARTS]
    }

    #[test]
    fn a_change_landing_in_a_look_lands_once_the_look_is_let_in_and_the_look_runs_as_told() {
        for seat in Seat::ALL {
            for (phase, piece, told) in [
                (
                    Phase::FirstLook,
                    Piece::FirstLook(seat),
                    Told::FirstLook {
                        seat,
                        answers: clear(),
                    },
                ),
                (
                    Phase::SecondLook,
                    Piece::SecondLook(seat),
                    Told::SecondLook {
                        seat,
                        answers: clear(),
                    },
                ),
            ] {
                for kind in Kind::ALL {
                    let one = change(Owner::Observer(seat), kind);
                    let mut machine = at(BEFORE, phase);
                    let before = machine.read(one.name()).unwrap().to_vec();
                    let after = changed(&machine, one);
                    let landing = Landing::new(piece, one).unwrap();
                    let outcome = machine.run_as_told_landing(&told, Limit::Whole, landing);
                    let why = format!("{piece:?} {kind:?}");
                    assert_eq!(outcome.not_entered, None, "{why}");
                    assert_eq!(
                        outcome.landed,
                        Handed::Landed {
                            name: one.name(),
                            before,
                            after: after.clone(),
                        },
                        "{why}"
                    );
                    assert_eq!(
                        outcome.did,
                        Did::LookAsTold(LookedAsTold { answers: clear() }),
                        "{why}"
                    );
                    assert!(!outcome.writes.is_empty(), "{why}");
                    assert!(
                        outcome
                            .writes
                            .iter()
                            .all(|write| write.by == Writer::Observer(seat)),
                        "{why}"
                    );
                    assert_eq!(machine.read(one.name()).unwrap(), after, "{why}");
                }
            }
        }
    }

    #[test]
    fn a_change_landing_in_a_step_lands_after_the_fill_and_the_step_s_result_is_still_copied() {
        for doing in Doing::all() {
            let one = change(Owner::Doing(doing), Kind::PageTable);
            let wrong = KernelPart::untyped(Counter::new(7)).encode().to_vec();
            for leaves in [Leaves::Stage(wrong.clone()), Leaves::NotDone] {
                let mut machine = at(BEFORE, Phase::Work);
                let after = changed(&machine, one);
                let landing = Landing::new(Piece::Step(doing), one).unwrap();
                let told = Told::Doing {
                    doing,
                    leaves: leaves.clone(),
                };
                let outcome = machine.run_as_told_landing(&told, Limit::Whole, landing);
                assert_eq!(outcome.not_entered, None, "{doing:?}");
                assert!(matches!(outcome.landed, Handed::Landed { .. }), "{doing:?}");
                assert_eq!(machine.read(one.name()).unwrap(), after, "{doing:?}");
                let done = leaves != Leaves::NotDone;
                assert_eq!(
                    outcome.did,
                    Did::Doing(Done {
                        permit_at_step: Some(true),
                        labelled: Some(true),
                        entered: true,
                        said_done: done,
                        permit_at_copy: done.then_some(true),
                    }),
                    "{doing:?} {leaves:?}"
                );
                let slot = Name::Bytes {
                    row: row(),
                    instance: Instance::Side(doing.side()),
                    slot: SlotId::Zero,
                };
                if done {
                    assert_eq!(outcome.writes.len(), 5);
                    assert_eq!(machine.read(slot).unwrap(), wrong.as_slice());
                } else {
                    assert_eq!(outcome.writes.len(), 2);
                    assert_eq!(
                        outcome.writes[0].after,
                        vec![PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
                    );
                }
            }
        }
    }

    #[test]
    fn a_change_landing_in_a_member_s_step_4_lands_after_its_kernel_s_part_of_repair() {
        for member in Third::ALL {
            let seat = Seat::Member(member);
            let one = change(Owner::Observer(seat), Kind::Code);
            let mut machine = at(BEFORE, Phase::Repair);
            let after = changed(&machine, one);
            let landing = Landing::new(Piece::MemberRepair(member), one).unwrap();
            let outcome = machine.run_landing(Entry::Repair(seat.hart()), Limit::Whole, landing);
            assert_eq!(outcome.not_entered, None, "{member:?}");
            assert!(
                matches!(outcome.landed, Handed::Landed { .. }),
                "{member:?}"
            );
            assert_eq!(
                outcome.did,
                Did::Repair(Repaired {
                    entered: Some(true)
                })
            );
            assert_eq!(outcome.ended, Ended::Whole);
            assert_eq!(machine.read(one.name()).unwrap(), after, "{member:?}");
        }
    }

    #[test]
    fn a_change_waiting_on_a_piece_that_is_not_entered_or_not_run_does_not_land() {
        // Its owner's thing already differs from the references: the comparison does not let
        // the piece in, and nothing lands.
        let seat = Seat::Member(Third::One);
        let one = change(Owner::Observer(seat), Kind::Code);
        let mut machine = at(BEFORE, Phase::FirstLook);
        let other = ByteChange::new(one.name(), 0, NonZeroU8::new(1).unwrap()).unwrap();
        let spoilt = changed(&machine, other);
        machine.put_by_hand(other.name(), &spoilt).unwrap();
        let landing = Landing::new(Piece::FirstLook(seat), one).unwrap();
        let outcome = machine.run_landing(Entry::FirstLook(seat), Limit::Whole, landing);
        assert_eq!(outcome.not_entered, Some(Piece::FirstLook(seat)));
        assert_eq!(outcome.landed, Handed::NotLanded);
        assert_eq!(machine.read(one.name()).unwrap(), spoilt);
        // A piece the entry never reaches: nothing lands.
        let mut machine = at(BEFORE, Phase::Vote);
        let before = machine.clone();
        let outcome = machine.run_landing(Entry::Vote(Hart::H1), Limit::Whole, landing);
        assert_eq!(outcome.landed, Handed::NotLanded);
        let mut plain = before.clone();
        let without = plain.run(Entry::Vote(Hart::H1), Limit::Whole);
        assert_eq!(without.landed, Handed::NotAsked);
        assert_eq!(machine, plain);
    }

    #[test]
    fn a_change_that_lands_changes_nothing_of_the_entry_run_by_the_rules_but_its_own_thing() {
        let mut met = 0;
        for piece in pieces() {
            let Some(owner) = runs_on(piece) else {
                continue;
            };
            for kind in Kind::ALL {
                let one = change(owner, kind);
                let entry = piece.entry();
                let before = at(BEFORE, entry.phase());
                let mut plain = before.clone();
                let without = plain.run(entry, Limit::Whole);
                let mut with = before.clone();
                let landing = Landing::new(piece, one).unwrap();
                let landed = with.run_landing(entry, Limit::Whole, landing);
                assert!(matches!(landed.landed, Handed::Landed { .. }), "{piece:?}");
                assert_eq!(
                    (landed.ended, &landed.writes, landed.did),
                    (without.ended, &without.writes, without.did),
                    "{piece:?} {kind:?}"
                );
                let after = changed(&plain, one);
                plain.put_by_hand(one.name(), &after).unwrap();
                assert_eq!(with, plain, "{piece:?} {kind:?}");
                met += 1;
            }
        }
        assert_eq!(met, (8 + 2 + 3) * 2);
    }
}
