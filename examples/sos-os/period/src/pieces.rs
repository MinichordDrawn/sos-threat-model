//! Tests of each kind of piece over the plain store: what it reads, what it writes and in
//! what order, what it gives back, and that a store that refuses or misreads stops it.
//! `protocol.md`, "One period"; `spaces.md`, "A piece runs in one domain".

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::plain::{at, ended, now, refused_at_every_count, Plain, Stop};
    use crate::{
        run_piece, Copied, Did, End, Filled, Looked, Piece, Recorded, Repaired, Stepped, Voted,
    };
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::input::CopyId;
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::{Name, Writer};
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Label, Part, Phase, Round, Say, Seat, Second, Side, SlotId,
        Third, Tick, Verdict, Vote, PATTERN,
    };

    /// Clean periods before the piece's: one, so the piece is in period 2, round 1 is held
    /// in slot 1, and round 2 is made in slot 0.
    const BEFORE: u64 = 1;

    /// This period.
    const NOW: Tick = Tick::new(2);

    /// The slot of the round held.
    const R: SlotId = SlotId::One;

    /// The slot the next round is made in.
    const N: SlotId = SlotId::Zero;

    /// The slot of the round held in the repair phase, once round 2 is recorded.
    const REPAIRED: SlotId = SlotId::Zero;

    fn row() -> Row {
        Row::all().next().unwrap()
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

    /// The first byte of `name` turned over.
    fn spoil(store: &mut Plain, name: Name) {
        let mut bytes = [0; 128];
        let held = store.read(name).unwrap();
        let bytes = &mut bytes[..held.len()];
        bytes.copy_from_slice(held);
        bytes[0] ^= 0xFF;
        store.put(name, bytes);
    }

    /// Runs `piece` over `store` in this period.
    fn run(store: &mut Plain, piece: Piece) -> crate::Ran<Stop> {
        run_piece(store, now(2), piece)
    }

    /// Runs `piece` to move memory on, and holds it to not being stopped.
    fn go(store: &mut Plain, piece: Piece) {
        let ran = run(store, piece);
        assert!(!matches!(ran.end, End::Stopped(_)), "{piece:?}: {ran:?}");
    }

    /// The answers of the observer in `seat` at a look, `second` or not, as written.
    fn answers(seat: Seat, second: bool) -> [(Writer, Name); 4] {
        Hart::ALL.map(|copy| {
            let name = if second {
                Name::Second { by: seat, copy }
            } else {
                Name::First { by: seat, copy }
            };
            (Writer::Observer(seat), name)
        })
    }

    fn clear() -> Verdict {
        Verdict::Clear {
            round: Round::new(1),
        }
    }

    #[test]
    fn a_first_look_answers_each_hart_in_order_and_nothing_is_next() {
        for seat in Seat::ALL {
            let mut store = at(BEFORE, Phase::FirstLook);
            let ran = run(&mut store, Piece::FirstLook(seat));
            assert_eq!(ran.end, End::Ends, "{seat:?}");
            assert_eq!(
                ran.did,
                Did::Look(Looked {
                    verdict: Some(clear())
                })
            );
            assert!(store.writes().eq(answers(seat, false)), "{seat:?}");
            assert_eq!(
                store
                    .read(Name::First {
                        by: seat,
                        copy: Hart::H2
                    })
                    .unwrap(),
                First::new(NOW, clear()).encode()
            );
        }
    }

    #[test]
    fn a_second_look_copies_side_a_s_slots_first_for_a_member_then_answers() {
        for seat in Seat::ALL {
            let mut store = at(BEFORE, Phase::SecondLook);
            let ran = run(&mut store, Piece::SecondLook(seat));
            assert_eq!(ran.end, End::Ends, "{seat:?}");
            assert_eq!(
                ran.did,
                Did::Look(Looked {
                    verdict: Some(clear())
                })
            );
            let held = match seat {
                Seat::Member(me) => {
                    slot(Instance::Member(me), N).map(|name| Some((Writer::Observer(seat), name)))
                }
                Seat::Coordinator => [None, None],
            };
            let want = held.into_iter().flatten().chain(answers(seat, true));
            assert!(store.writes().eq(want), "{seat:?}");
            assert_eq!(
                store
                    .read(Name::Second {
                        by: seat,
                        copy: Hart::H0
                    })
                    .unwrap(),
                Second::new(NOW, clear()).encode()
            );
        }
    }

    #[test]
    fn a_doing_s_three_pieces_fill_then_step_then_copy_each_naming_the_next() {
        for side in Side::ALL {
            let doing = Doing::new(row(), side);
            let hart = doing.hart();
            let mut store = at(BEFORE, Phase::Work);
            let stage = Name::Stage(doing);

            let ran = run(&mut store, Piece::CheckAndFill(doing));
            assert_eq!(ran.end, End::GoesOn);
            assert_eq!(
                ran.did,
                Did::CheckAndFill(Filled {
                    permit: Some(true),
                    enters: Some(true)
                })
            );
            let period = Name::StagePeriod(doing);
            assert!(store.writes().eq([
                (Writer::Kernel(hart), stage),
                (Writer::Kernel(hart), period)
            ]));
            assert_eq!(
                store.read(stage).unwrap(),
                [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
            );
            assert_eq!(store.read(period).unwrap(), NOW.encode());

            let mut store = store.refusing_after(None);
            let ran = run(&mut store, Piece::Step(doing));
            assert_eq!(ran.end, End::GoesOn);
            assert_eq!(
                ran.did,
                Did::Step(Stepped {
                    labelled: Some(true),
                    wrote: true
                })
            );
            assert!(store.writes().eq([(Writer::Step(doing), stage)]));
            assert_eq!(
                store.read(stage).unwrap(),
                KernelPart::untyped(Counter::new(2)).encode()
            );

            let mut store = store.refusing_after(None);
            let ran = run(&mut store, Piece::Copy(doing));
            assert_eq!(ran.end, End::Ends);
            assert_eq!(
                ran.did,
                Did::Copy(Copied {
                    permit: Some(true),
                    copies: Some(true)
                })
            );
            let [bytes, label] = slot(Instance::Side(side), N);
            let by = Writer::Kernel(hart);
            assert!(store.writes().eq([(by, bytes), (by, label)]));
            assert_eq!(
                store.read(bytes).unwrap(),
                KernelPart::untyped(Counter::new(2)).encode()
            );
            assert_eq!(
                store.read(label).unwrap(),
                Label::For {
                    round: Round::new(2),
                    made: NOW
                }
                .encode()
            );
        }
    }

    #[test]
    fn a_check_and_fill_with_no_permit_writes_nothing_and_nothing_is_next() {
        let doing = Doing::new(row(), Side::A);
        let mut store = at(BEFORE, Phase::FirstLook);
        let ran = run(&mut store, Piece::CheckAndFill(doing));
        assert_eq!(ran.end, End::Ends);
        assert_eq!(
            ran.did,
            Did::CheckAndFill(Filled {
                permit: Some(false),
                enters: None
            })
        );
        assert_eq!(store.writes().count(), 0);
    }

    #[test]
    fn a_vote_writes_the_rule_s_vote_to_each_hart_in_order() {
        let yes = Vote::new(
            NOW,
            Say::Yes {
                round: Round::new(1),
            },
        );
        for hart in Hart::ALL {
            let mut store = at(BEFORE, Phase::Vote);
            let ran = run(&mut store, Piece::Vote(hart));
            assert_eq!(ran.end, End::Ends);
            assert_eq!(ran.did, Did::Vote(Voted { vote: Some(yes) }));
            let want = Hart::ALL.map(|copy| (Writer::Kernel(hart), Name::Vote { by: hart, copy }));
            assert!(store.writes().eq(want), "{hart:?}");
        }
    }

    #[test]
    fn a_record_sets_the_next_round_on_four_yes_votes() {
        for hart in Hart::ALL {
            let mut store = at(BEFORE, Phase::Record);
            let ran = run(&mut store, Piece::Record(hart));
            assert_eq!(ran.end, End::Ends);
            assert_eq!(
                ran.did,
                Did::Record(Recorded {
                    set: Some(Round::new(2))
                })
            );
            assert!(store
                .writes()
                .eq([(Writer::Kernel(hart), Name::Round(hart))]));
        }
    }

    #[test]
    fn a_clean_repair_slice_writes_nothing_and_a_member_s_step_4_is_next() {
        for hart in Hart::ALL {
            let mut store = at(BEFORE, Phase::Repair);
            let ran = run(&mut store, Piece::Repair(hart));
            let next = match hart.seat() {
                Seat::Member(me) => Some(Piece::MemberRepair(me)),
                Seat::Coordinator => None,
            };
            let end = if next.is_some() {
                End::GoesOn
            } else {
                End::Ends
            };
            assert_eq!(ran.end, end, "{hart:?}");
            assert_eq!(
                ran.did,
                Did::Repair(Repaired {
                    may_enter: Some(true)
                })
            );
            if let Some(next) = next {
                let ran = run(&mut store, next);
                assert_eq!(ran.end, End::Ends);
                assert_eq!(ran.did, Did::MemberRepair);
            }
            assert_eq!(store.writes().count(), 0, "{hart:?}");
        }
    }

    #[test]
    fn a_repair_slice_puts_right_its_number_its_slot_its_fixed_things_then_its_member_s() {
        let clean = at(BEFORE, Phase::Repair);
        let mut store = clean.clone();
        store.put(Name::Round(Hart::H2), &Round::new(5).encode());
        // One instance of a part is spoiled, since a slot is put right only when the other
        // four agree: member 1's copy, which its observer puts right in step 4.
        let own = slot(Instance::Member(Third::One), REPAIRED);
        let own_code =
            Name::Fixed(Fixed::of(Owner::Observer(Seat::Member(Third::One)), Kind::Code).unwrap());
        let step = Name::Fixed(
            Fixed::of(Owner::Doing(Doing::new(row(), Side::B)), Kind::PageTable).unwrap(),
        );
        let reference = Name::Reference {
            member: Third::One,
            of: Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap(),
        };
        for name in [own[0], own_code, step, reference] {
            spoil(&mut store, name);
        }
        let ran = run(&mut store, Piece::Repair(Hart::H2));
        let kernel = Writer::Kernel(Hart::H2);
        assert!(store.writes().eq([
            (kernel, Name::Round(Hart::H2)),
            (kernel, own_code),
            (kernel, step)
        ]));
        let next = ended(Piece::Repair(Hart::H2), ran).unwrap().unwrap();
        assert_eq!(next, Piece::MemberRepair(Third::One));
        let mut store = store.refusing_after(None);
        go(&mut store, next);
        let member = Writer::Observer(Seat::Member(Third::One));
        assert!(store
            .writes()
            .eq([(member, own[0]), (member, own[1]), (member, reference)]));
        assert_eq!(store.memory(), clean.memory());
    }

    #[test]
    fn a_member_puts_its_slot_right_from_the_copy_its_rule_was_handed_and_not_from_a_second() {
        let clean = at(BEFORE, Phase::Repair);
        let mut before = clean.clone();
        let own = slot(Instance::Member(Third::One), REPAIRED);
        spoil(&mut before, own[0]);
        let others = Instance::ALL
            .into_iter()
            .filter(|instance| *instance != Instance::Member(Third::One));
        for from in others {
            // Another writer's store lands on this instance's bytes once the piece has
            // copied them out for the rule.
            let [bytes, _] = slot(from, REPAIRED);
            let mut changed = [0; 128];
            let held = before.read(bytes).unwrap();
            let changed = &mut changed[..held.len()];
            changed.copy_from_slice(held);
            changed[0] ^= 0x0F;
            let mut store = before.changing_after_first_copy(bytes, changed);
            go(&mut store, Piece::MemberRepair(Third::One));
            assert_eq!(
                store.read(own[0]).unwrap(),
                clean.read(own[0]).unwrap(),
                "{from:?}"
            );
            assert!(store.writes().any(|(_, name)| name == own[0]), "{from:?}");
        }
    }

    #[test]
    fn a_repair_slice_writes_nothing_of_another_hart_s_fixed_thing_that_is_wrong() {
        for owner in [
            Owner::Observer(Seat::Member(Third::Two)),
            Owner::Doing(Doing::new(row(), Side::B)),
            Owner::Kernel(Hart::H1),
        ] {
            for kind in Kind::ALL {
                let thing = Name::Fixed(Fixed::of(owner, kind).unwrap());
                let mut before = at(BEFORE, Phase::Repair);
                spoil(&mut before, thing);
                for hart in Hart::ALL {
                    if thing.written_by(Phase::Repair, Writer::Kernel(hart)) {
                        continue;
                    }
                    let mut store = before.refusing_after(None);
                    let mut next = Some(Piece::Repair(hart));
                    while let Some(piece) = next {
                        next = ended(piece, run(&mut store, piece)).unwrap();
                    }
                    assert!(
                        store.writes().all(|(_, name)| name != thing),
                        "{owner:?} {kind:?} {hart:?}"
                    );
                    assert_eq!(store.read(thing), before.read(thing));
                }
            }
        }
    }

    /// Every kind of piece, each from a state where it writes something.
    fn every_kind() -> [(Plain, Piece); 9] {
        let a = Doing::new(row(), Side::A);
        let filled = {
            let mut store = at(BEFORE, Phase::Work);
            go(&mut store, Piece::CheckAndFill(a));
            store.refusing_after(None)
        };
        let stepped = {
            let mut store = filled.clone();
            go(&mut store, Piece::Step(a));
            store.refusing_after(None)
        };
        let repair = {
            let mut store = at(BEFORE, Phase::Repair);
            store.put(Name::Round(Hart::H1), &Round::new(5).encode());
            spoil(&mut store, slot(Instance::Member(Third::Zero), REPAIRED)[0]);
            spoil(
                &mut store,
                Name::Fixed(
                    Fixed::of(Owner::Observer(Seat::Member(Third::Zero)), Kind::Code).unwrap(),
                ),
            );
            spoil(
                &mut store,
                Name::Reference {
                    member: Third::Zero,
                    of: Fixed::of(Owner::Kernel(Hart::H3), Kind::Code).unwrap(),
                },
            );
            store
        };
        let member = {
            let mut store = repair.clone();
            go(&mut store, Piece::Repair(Hart::H1));
            store.refusing_after(None)
        };
        [
            (
                at(BEFORE, Phase::FirstLook),
                Piece::FirstLook(Seat::Member(Third::One)),
            ),
            (at(BEFORE, Phase::Work), Piece::CheckAndFill(a)),
            (filled, Piece::Step(a)),
            (stepped, Piece::Copy(a)),
            (
                at(BEFORE, Phase::SecondLook),
                Piece::SecondLook(Seat::Member(Third::Two)),
            ),
            (at(BEFORE, Phase::Vote), Piece::Vote(Hart::H2)),
            (at(BEFORE, Phase::Record), Piece::Record(Hart::H3)),
            (repair, Piece::Repair(Hart::H1)),
            (member, Piece::MemberRepair(Third::Zero)),
        ]
    }

    #[test]
    fn each_kind_of_piece_refused_by_its_store_makes_no_further_write() {
        for (before, piece) in every_kind() {
            let all = refused_at_every_count(&before, |store| {
                ended(piece, run(store, piece)).map(|_| ())
            });
            assert!(all > 0, "{piece:?}");
        }
    }

    #[test]
    fn what_a_piece_noted_before_a_refused_write_is_given_back_and_nothing_after() {
        for (before, piece) in every_kind() {
            let mut whole = before.refusing_after(None);
            let full = run(&mut whole, piece);
            let all = whole.writes().count();
            for count in 0..all {
                let mut cut = before.refusing_after(Some(count));
                let ran = run(&mut cut, piece);
                assert_eq!(ran.end, End::Stopped(Stop::Refused), "{piece:?} {count}");
                // What each piece notes, and when: a look's verdict once the rule is asked,
                // which for a member's second look is after its copy of side A's slots; a
                // vote before its first copy; the fill's and the copy's permit and label
                // before their writes; a step's write and a record's round only once made;
                // the kernel's repair whether its observer may be entered only after its
                // own writes.
                let before_its_answers =
                    matches!(piece, Piece::SecondLook(Seat::Member(_))) && count < 2;
                let want = match full.did {
                    Did::Look(_) if before_its_answers => Did::Look(Looked { verdict: None }),
                    Did::Step(stepped) => Did::Step(Stepped {
                        wrote: false,
                        ..stepped
                    }),
                    Did::Record(_) => Did::Record(Recorded { set: None }),
                    Did::Repair(_) => Did::Repair(Repaired { may_enter: None }),
                    Did::Look(_)
                    | Did::Drain(_)
                    | Did::CheckAndFill(_)
                    | Did::Copy(_)
                    | Did::Vote(_)
                    | Did::MemberRepair
                    | Did::Send(_) => full.did,
                };
                assert_eq!(ran.did, want, "{piece:?} {count}");
            }
        }
    }

    #[test]
    fn a_first_answer_by_another_observer_changed_at_one_hart_s_copy_takes_its_permit_and_vote() {
        let found = First::new(NOW, Verdict::Found(Finding::RoundsDiffer)).encode();
        for hart in Hart::ALL {
            for by in Seat::ALL.into_iter().filter(|by| *by != hart.seat()) {
                let changed = Name::First { by, copy: hart };
                for doing in Doing::all() {
                    let mut store = at(BEFORE, Phase::Work);
                    store.put(changed, &found);
                    let ran = run(&mut store, Piece::CheckAndFill(doing));
                    let mine = doing.hart() == hart;
                    assert_eq!(
                        ran.did,
                        Did::CheckAndFill(Filled {
                            permit: Some(!mine),
                            enters: (!mine).then_some(true)
                        }),
                        "{hart:?} {by:?} {doing:?}"
                    );
                }
                for voter in Hart::ALL {
                    let mut store = at(BEFORE, Phase::Vote);
                    store.put(changed, &found);
                    let ran = run(&mut store, Piece::Vote(voter));
                    let Did::Vote(Voted { vote: Some(vote) }) = ran.did else {
                        unreachable!("a vote gives back its vote");
                    };
                    let yes = vote.say() != Say::No;
                    assert_eq!(yes, voter != hart, "{hart:?} {by:?} {voter:?}");
                }
            }
        }
    }

    /// A piece that reads `name`, from a state where it would otherwise run to its end.
    fn reader_of(name: Name) -> (Plain, Piece) {
        let a = Doing::new(row(), Side::A);
        match name {
            // The coordinator's first look reads every instance's slot for the round held;
            // a member's step 4 of repair, once the next is recorded, every instance's other
            // slot, before it writes anything.
            Name::Round(_) | Name::Label { slot: R, .. } | Name::Bytes { slot: R, .. } => (
                at(BEFORE, Phase::FirstLook),
                Piece::FirstLook(Seat::Coordinator),
            ),
            Name::Label { .. } | Name::Bytes { .. } => {
                (at(BEFORE, Phase::Repair), Piece::MemberRepair(Third::Zero))
            }
            // A member compares its own reference of every thing, and every thing but its
            // own with that reference: it reads nothing else of the fixed things.
            Name::Reference { member, .. } => (
                at(BEFORE, Phase::FirstLook),
                Piece::FirstLook(Seat::Member(member)),
            ),
            Name::Fixed(thing) => {
                let not_its_own = Third::ALL
                    .into_iter()
                    .find(|me| thing.own_of() != Some(Seat::Member(*me)))
                    .unwrap();
                (
                    at(BEFORE, Phase::FirstLook),
                    Piece::FirstLook(Seat::Member(not_its_own)),
                )
            }
            Name::First { copy, .. } => (at(BEFORE, Phase::Vote), Piece::Vote(copy)),
            Name::Second { copy, .. } => (at(BEFORE, Phase::Vote), Piece::Vote(copy)),
            Name::Vote { copy, .. } => (at(BEFORE, Phase::Record), Piece::Record(copy)),
            Name::Stage(_) => {
                let mut store = at(BEFORE, Phase::Work);
                go(&mut store, Piece::CheckAndFill(a));
                (store.refusing_after(None), Piece::Step(a))
            }
            Name::StagePeriod(_) => {
                let mut store = at(BEFORE, Phase::Work);
                go(&mut store, Piece::CheckAndFill(a));
                go(&mut store, Piece::Step(a));
                (store.refusing_after(None), Piece::Copy(a))
            }
            // The drain reads the third copy before it asks the way in.
            Name::Input(_) => (at(BEFORE, Phase::FirstLook), Piece::Drain),
        }
    }

    #[test]
    fn a_store_that_misreads_any_one_name_stops_the_piece_that_reads_it() {
        let a = Doing::new(row(), Side::A);
        for name in Name::all() {
            let (before, piece) = reader_of(name);
            if matches!(name, Name::Stage(doing) | Name::StagePeriod(doing) if doing != a) {
                continue;
            }
            // Of the input copies the drain reads the third alone: no piece reads the other
            // two at this step.
            if matches!(name, Name::Input(copy) if copy != CopyId::LAST) {
                continue;
            }

            let mut store = before.misreading(name);
            let ran = run(&mut store, piece);
            assert_eq!(
                ran.end,
                End::Stopped(Stop::Place(name)),
                "{name:?} by {piece:?}"
            );
            assert_eq!(store.writes().count(), 0, "{name:?}");
        }
    }

    #[test]
    fn a_misread_stage_stops_the_copy_and_a_misread_slot_stops_the_step() {
        let a = Doing::new(row(), Side::A);
        let mut filled = at(BEFORE, Phase::Work);
        go(&mut filled, Piece::CheckAndFill(a));
        let mut stepped = filled.refusing_after(None);
        go(&mut stepped, Piece::Step(a));
        let cases = [
            (&stepped, Piece::Copy(a), Name::Stage(a)),
            (&stepped, Piece::Copy(a), Name::Round(Hart::H0)),
            (&filled, Piece::Step(a), slot(Instance::Side(Side::A), R)[0]),
            (&filled, Piece::Step(a), slot(Instance::Side(Side::A), R)[1]),
            (&filled, Piece::Step(a), Name::Round(Hart::H0)),
        ];
        for (before, piece, name) in cases {
            let mut store = before.misreading(name);
            let ran = run(&mut store, piece);
            assert_eq!(
                ran.end,
                End::Stopped(Stop::Place(name)),
                "{name:?} by {piece:?}"
            );
            assert_eq!(store.writes().count(), 0, "{name:?}");
        }
    }

    #[test]
    fn a_stage_changed_after_the_fill_is_what_a_step_that_writes_nothing_leaves() {
        let a = Doing::new(row(), Side::A);
        let mut store = at(BEFORE, Phase::Work);
        go(&mut store, Piece::CheckAndFill(a));
        let changed = KernelPart::untyped(Counter::new(9)).encode();
        store.put(Name::Stage(a), &changed);
        // Side A's slot for the round, labelled for it but not a value: the step's function
        // writes nothing.
        store.put(
            slot(Instance::Side(Side::A), R)[0],
            &[0; sos_parts::kernel_part::KERNEL_PART_LEN],
        );
        let ran = run(&mut store, Piece::Step(a));
        assert_eq!(
            ran.did,
            Did::Step(Stepped {
                labelled: Some(true),
                wrote: true
            })
        );
        assert_eq!(store.read(Name::Stage(a)).unwrap(), changed);
        go(&mut store, Piece::Copy(a));
        assert_eq!(
            store.read(slot(Instance::Side(Side::A), N)[0]).unwrap(),
            changed
        );
    }

    #[test]
    fn a_step_run_with_no_period_is_the_step_run_piece_by_piece() {
        for side in Side::ALL {
            let doing = Doing::new(row(), side);
            let mut filled = at(BEFORE, Phase::Work);
            go(&mut filled, Piece::CheckAndFill(doing));
            let mut alone = filled.refusing_after(None);
            let mut by_piece = filled.refusing_after(None);
            let ran = crate::run_step(&mut alone, doing);
            assert_eq!(ran, run(&mut by_piece, Piece::Step(doing)), "{side:?}");
            assert_eq!(
                ran.did,
                Did::Step(Stepped {
                    labelled: Some(true),
                    wrote: true
                })
            );
            assert!(alone
                .writes()
                .eq([(Writer::Step(doing), Name::Stage(doing))]));
            assert_eq!(alone, by_piece);
        }
    }

    #[test]
    fn a_fill_whose_labels_are_not_for_the_round_writes_nothing_and_its_entry_ends() {
        for side in Side::ALL {
            let doing = Doing::new(row(), side);
            let mut store = at(BEFORE, Phase::Work);
            store.put(slot(Instance::Side(side), R)[1], &Label::Empty.encode());
            let ran = run(&mut store, Piece::CheckAndFill(doing));
            assert_eq!(ran.end, End::Ends, "{side:?}");
            assert_eq!(
                ran.did,
                Did::CheckAndFill(Filled {
                    permit: Some(true),
                    enters: Some(false)
                })
            );
            assert_eq!(store.writes().count(), 0, "{side:?}");
        }
    }

    /// A store at the repair phase in which the references of member `me`'s own code, or
    /// its page table, do not agree: its observer may not be entered.
    fn not_to_be_entered(me: Third, kind: Kind) -> Plain {
        let mut store = at(BEFORE, Phase::Repair);
        let thing = Fixed::of(Owner::Observer(Seat::Member(me)), kind).unwrap();
        store.put(
            Name::Reference {
                member: Third::Zero,
                of: thing,
            },
            &[1; 8],
        );
        store.put(
            Name::Reference {
                member: Third::One,
                of: thing,
            },
            &[2; 8],
        );
        store
    }

    #[test]
    fn a_repair_slice_whose_member_may_not_be_entered_ends_before_step_4() {
        for kind in Kind::ALL {
            let mut store = not_to_be_entered(Third::Two, kind);
            let ran = run(&mut store, Piece::Repair(Hart::H3));
            assert_eq!(ran.end, End::Ends, "{kind:?}");
            assert_eq!(
                ran.did,
                Did::Repair(Repaired {
                    may_enter: Some(false)
                }),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn a_repair_slice_puts_its_round_number_right_before_its_slot() {
        let clean = at(BEFORE, Phase::Repair);
        let mut store = clean.clone();
        store.put(Name::Round(Hart::H0), &Round::new(5).encode());
        spoil(&mut store, slot(Instance::Side(Side::A), REPAIRED)[1]);
        let ran = run(&mut store, Piece::Repair(Hart::H0));
        assert_eq!(ran.end, End::Ends);
        let kernel = Writer::Kernel(Hart::H0);
        let [bytes, label] = slot(Instance::Side(Side::A), REPAIRED);
        assert!(store.writes().eq([
            (kernel, Name::Round(Hart::H0)),
            (kernel, bytes),
            (kernel, label)
        ]));
        assert_eq!(store.memory(), clean.memory());
    }

    #[test]
    fn a_member_holds_side_a_s_result_and_not_side_b_s() {
        let mut store = at(BEFORE, Phase::SecondLook);
        let [b_bytes, _] = slot(Instance::Side(Side::B), N);
        store.put(b_bytes, &KernelPart::untyped(Counter::new(7)).encode());
        let a = store
            .read(slot(Instance::Side(Side::A), N)[0])
            .unwrap()
            .to_vec();
        for third in Third::ALL {
            go(&mut store, Piece::SecondLook(Seat::Member(third)));
            let own = slot(Instance::Member(third), N)[0];
            assert_eq!(store.read(own).unwrap(), a.as_slice(), "{third:?}");
        }
    }

    #[test]
    fn an_observer_s_piece_run_as_one_does_what_run_piece_does_with_it() {
        let mut met = 0;
        for phase in [Phase::FirstLook, Phase::SecondLook, Phase::Repair] {
            let before = at(BEFORE, phase);
            for seat in Seat::ALL {
                let pieces = [
                    Piece::FirstLook(seat),
                    Piece::SecondLook(seat),
                    match seat {
                        Seat::Member(me) => Piece::MemberRepair(me),
                        Seat::Coordinator => Piece::FirstLook(seat),
                    },
                ];
                for piece in pieces {
                    let observer = crate::ObserverPiece::of(piece).unwrap();
                    let mut by_piece = before.refusing_after(None);
                    let mut by_observer = before.refusing_after(None);
                    let ran = run(&mut by_piece, piece);
                    let alone = crate::run_observer(&mut by_observer, now(2), observer);
                    assert_eq!(alone, ran, "{phase:?} {piece:?}");
                    assert_eq!(by_observer, by_piece, "{phase:?} {piece:?}");
                    met += usize::from(by_piece.writes().count() > 0);
                }
            }
        }
        assert!(met > 8, "{met}");
    }
}
