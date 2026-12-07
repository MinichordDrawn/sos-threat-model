//! Tests that the machine asks, just before every user piece, how it is begun, by
//! `period::begins`, of memory as it is then, and ends the entry where one is not entered,
//! as the kernel ends it on the machine. `protocol.md`, "One period": before any user piece
//! is entered its owner's code and page table must equal two or more of the references,
//! and if not, what the piece would have written is missing; `harts.md`, "Before any user
//! piece is entered"; `kernel/src/order.rs`, where a domain refused enters nothing and its
//! hart waits for the edge.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::outcome::{Did, Done, Ended, Limit, Looked};
    use crate::testing::tests::at;
    use crate::{Entry, Hand, Leaves, Machine, Phase, Piece, Told};
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::Doing;
    use sos_types::{Round, Seat, Third, Verdict, PATTERN};

    /// Period 2 of a clean run: round 1 is held.
    const BEFORE: u64 = 1;

    /// `owner`'s thing of `kind`.
    fn thing(owner: Owner, kind: Kind) -> Name {
        Name::Fixed(Fixed::of(owner, kind).unwrap())
    }

    /// Member `member`'s reference of `owner`'s thing of `kind`.
    fn reference(member: Third, owner: Owner, kind: Kind) -> Name {
        Name::Reference {
            member,
            of: Fixed::of(owner, kind).unwrap(),
        }
    }

    /// The bytes at `name` with their first byte turned over by `0x10`.
    fn turned(machine: &Machine, name: Name) -> Vec<u8> {
        let mut bytes = machine.read(name).unwrap().to_vec();
        bytes[0] ^= 0x10;
        bytes
    }

    /// Turns the first byte of `name` over by hand.
    fn turn(machine: &mut Machine, name: Name) {
        let bytes = turned(machine, name);
        machine.put_by_hand(name, &bytes).unwrap();
    }

    /// Each look of `seat`: its phase, its entry and its piece.
    fn looks(seat: Seat) -> [(Phase, Entry, Piece); 2] {
        [
            (
                Phase::FirstLook,
                Entry::FirstLook(seat),
                Piece::FirstLook(seat),
            ),
            (
                Phase::SecondLook,
                Entry::SecondLook(seat),
                Piece::SecondLook(seat),
            ),
        ]
    }

    #[test]
    fn a_look_whose_observer_s_code_or_page_table_differs_from_two_references_is_not_entered() {
        let mut count = 0;
        for seat in Seat::ALL {
            for (phase, entry, piece) in looks(seat) {
                let owner = Owner::Observer(seat);
                for kind in Kind::ALL {
                    let mut machine = at(BEFORE, phase);
                    turn(&mut machine, thing(owner, kind));
                    let outcome = machine.run(entry, Limit::Whole);
                    assert_eq!(outcome.writes, [], "{seat:?} {kind:?}");
                    assert_eq!(outcome.ended, Ended::Whole, "{seat:?} {kind:?}");
                    assert_eq!(outcome.not_entered, Some(piece), "{seat:?}");
                    assert_eq!(outcome.did, Did::Look(Looked { verdict: None }));
                    // One reference changed: two still agree with the thing, and it is
                    // entered.
                    for member in Third::ALL {
                        let mut machine = at(BEFORE, phase);
                        turn(&mut machine, reference(member, owner, kind));
                        let outcome = machine.run(entry, Limit::Whole);
                        assert_eq!(outcome.not_entered, None, "{seat:?} {kind:?}");
                        assert!(!outcome.writes.is_empty(), "{seat:?} {kind:?}");
                        assert!(outcome
                            .writes
                            .iter()
                            .all(|write| write.by == Writer::Observer(seat)));
                    }
                    count += 1;
                }
            }
        }
        assert_eq!(count, 2 * 4 * 2);
    }

    #[test]
    fn a_look_run_as_told_whose_observer_is_not_entered_gives_no_answer_it_was_told() {
        let clear = Some(Verdict::Clear {
            round: Round::new(1),
        });
        for seat in Seat::ALL {
            for (phase, told) in [
                (
                    Phase::FirstLook,
                    Told::FirstLook {
                        seat,
                        answers: [clear; 4],
                    },
                ),
                (
                    Phase::SecondLook,
                    Told::SecondLook {
                        seat,
                        answers: [clear; 4],
                    },
                ),
            ] {
                let mut machine = at(BEFORE, phase);
                turn(&mut machine, thing(Owner::Observer(seat), Kind::Code));
                let outcome = machine.run_as_told(&told, Limit::Whole);
                assert_eq!(outcome.writes, [], "{seat:?} {phase:?}");
                assert_eq!(outcome.did, Did::Look(Looked { verdict: None }));
                assert!(outcome.not_entered.is_some(), "{seat:?} {phase:?}");
            }
        }
    }

    /// The writes of a doing's check and fill: its stage's bytes, then its period.
    fn fill(doing: Doing) -> [(Writer, Name); 2] {
        let kernel = Writer::Kernel(doing.hart());
        [
            (kernel, Name::Stage(doing)),
            (kernel, Name::StagePeriod(doing)),
        ]
    }

    #[test]
    fn a_step_not_entered_leaves_its_kernel_s_fill_made_and_nothing_copied() {
        for doing in Doing::all() {
            for kind in Kind::ALL {
                let leaves = [
                    None,
                    Some(Leaves::Stage(vec![
                        PATTERN;
                        sos_parts::kernel_part::KERNEL_PART_LEN
                    ])),
                ];
                for told in leaves {
                    let mut machine = at(BEFORE, Phase::Work);
                    turn(&mut machine, thing(Owner::Doing(doing), kind));
                    let outcome = match told {
                        None => machine.run(Entry::Doing(doing), Limit::Whole),
                        Some(leaves) => {
                            machine.run_as_told(&Told::Doing { doing, leaves }, Limit::Whole)
                        }
                    };
                    let wrote: Vec<(Writer, Name)> = outcome
                        .writes
                        .iter()
                        .map(|write| (write.by, write.name))
                        .collect();
                    assert_eq!(wrote, fill(doing), "{doing:?} {kind:?}");
                    assert_eq!(outcome.ended, Ended::Whole);
                    assert_eq!(outcome.not_entered, Some(Piece::Step(doing)));
                    assert_eq!(
                        outcome.did,
                        Did::Doing(Done {
                            permit_at_step: Some(true),
                            labelled: Some(true),
                            entered: false,
                            said_done: false,
                            permit_at_copy: None,
                        }),
                        "{doing:?} {kind:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_comparison_before_a_step_is_of_memory_as_it_is_just_before_the_step() {
        for doing in Doing::all() {
            let code = thing(Owner::Doing(doing), Kind::Code);
            // Changed by a hand after the fill, just before the step: not entered.
            let mut machine = at(BEFORE, Phase::Work);
            let hand = Hand::new(2, code, turned(&machine, code)).unwrap();
            let outcome = machine.run_with_hand(Entry::Doing(doing), Limit::Whole, hand);
            assert_eq!(outcome.not_entered, Some(Piece::Step(doing)), "{doing:?}");
            assert_eq!(outcome.writes.len(), 2, "{doing:?}");
            // Changed before the entry and put back by a hand after the fill: entered, and
            // the doing copies its result.
            let mut machine = at(BEFORE, Phase::Work);
            let right = machine.read(code).unwrap().to_vec();
            turn(&mut machine, code);
            let hand = Hand::new(2, code, right).unwrap();
            let outcome = machine.run_with_hand(Entry::Doing(doing), Limit::Whole, hand);
            assert_eq!(outcome.not_entered, None, "{doing:?}");
            assert_eq!(outcome.writes.len(), 5, "{doing:?}");
        }
    }

    #[test]
    fn a_clean_period_enters_every_user_piece() {
        let mut machine = Machine::boot().unwrap();
        for _ in 0..3 {
            for outcome in machine.clean_period().unwrap() {
                assert_eq!(outcome.not_entered, None, "{:?}", outcome.entry);
            }
        }
    }
}
