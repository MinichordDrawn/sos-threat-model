//! Tests of the cut between pieces: memory changed between two pieces of one entry, and
//! what the later piece then does, from memory alone. And a period run piece by piece
//! against the same period run entry by entry. `spaces.md`, "A piece runs in one domain,
//! to its end, and nothing is kept" and "The third piece of a doing begins from nothing".

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::plain::{at, ended, now, Plain};
    use crate::{run_entry, run_piece, schedule, Copied, Did, End, Looked, Piece, Ran, Stepped};
    use sos_parts::counter::Counter;
    use sos_parts::fixed::{Fixed, Kind, Owner};
    use sos_parts::kernel_part::KernelPart;
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, Row};
    use sos_types::{
        Finding, First, Hart, Instance, Label, Part, Phase, Round, Seat, Side, SlotId, Third, Tick,
        Verdict, PATTERN,
    };

    /// The period the pieces run in: the second, round 1 held in slot 1.
    const NOW: Tick = Tick::new(2);

    fn row() -> Row {
        Row::all().next().unwrap()
    }

    fn a() -> Doing {
        Doing::new(row(), Side::A)
    }

    fn bytes(instance: Instance, slot: SlotId) -> Name {
        Name::Bytes {
            row: row(),
            instance,
            slot,
        }
    }

    fn label(instance: Instance, slot: SlotId) -> Name {
        Name::Label {
            row: row(),
            instance,
            slot,
        }
    }

    fn run(store: &mut Plain, piece: Piece) -> Ran<crate::plain::Stop> {
        run_piece(store, now(2), piece)
    }

    /// Side A's doing run piece by piece, with `between` put into memory after the piece
    /// named by `after`, which is the check and fill or the step. Gives back what the step
    /// and the copy did, and the store after.
    fn doing_with(after: Piece, between: impl Fn(&mut Plain)) -> (Option<Did>, Option<Did>, Plain) {
        let mut store = at(1, Phase::Work);
        let mut next = Some(Piece::CheckAndFill(a()));
        let (mut step, mut copy) = (None, None);
        while let Some(piece) = next {
            let ran = run(&mut store, piece);
            match piece {
                Piece::Step(_) => step = Some(ran.did),
                Piece::Copy(_) => copy = Some(ran.did),
                _ => {}
            }
            if piece == after {
                between(&mut store);
            }
            next = ended(piece, ran).unwrap();
        }
        (step, copy, store)
    }

    fn no_permit() -> Option<Did> {
        Some(Did::Copy(Copied {
            permit: Some(false),
            copies: None,
        }))
    }

    #[test]
    fn a_first_answer_changed_before_the_copy_leaves_no_permit_and_no_copy() {
        let found = First::new(NOW, Verdict::Found(Finding::RoundsDiffer)).encode();
        let change = |store: &mut Plain| {
            store.put(
                Name::First {
                    by: Seat::Member(Third::Two),
                    copy: Hart::H0,
                },
                &found,
            );
        };
        for after in [Piece::CheckAndFill(a()), Piece::Step(a())] {
            let (step, copy, store) = doing_with(after, change);
            assert_eq!(
                step,
                Some(Did::Step(Stepped {
                    labelled: Some(true),
                    wrote: true
                })),
                "the step reads no answer"
            );
            assert_eq!(copy, no_permit(), "{after:?}");
            assert_eq!(
                store
                    .read(bytes(Instance::Side(Side::A), SlotId::Zero))
                    .unwrap(),
                KernelPart::untyped(Counter::new(0)).encode(),
                "{after:?}: nothing copied, slot 0 still round 0's"
            );
        }
    }

    #[test]
    fn the_hart_s_round_number_changed_before_the_copy_leaves_no_permit() {
        let change = |store: &mut Plain| {
            store.put(Name::Round(Hart::H0), &Round::new(2).encode());
        };
        for after in [Piece::CheckAndFill(a()), Piece::Step(a())] {
            let (_, copy, _) = doing_with(after, change);
            assert_eq!(copy, no_permit(), "{after:?}");
        }
        // Changed before the step, the step reads round 2, whose slot is not labelled for
        // it, and writes nothing.
        let (step, _, store) = doing_with(Piece::CheckAndFill(a()), change);
        assert_eq!(
            step,
            Some(Did::Step(Stepped {
                labelled: Some(false),
                wrote: false
            }))
        );
        assert_eq!(
            store.read(Name::Stage(a())).unwrap(),
            [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
        );
    }

    #[test]
    fn a_label_changed_before_the_step_leaves_the_step_writing_nothing_and_no_copy() {
        let change = |store: &mut Plain| {
            store.put(
                label(Instance::Side(Side::A), SlotId::One),
                &Label::Empty.encode(),
            );
        };
        let (step, copy, store) = doing_with(Piece::CheckAndFill(a()), change);
        assert_eq!(
            step,
            Some(Did::Step(Stepped {
                labelled: Some(false),
                wrote: false
            }))
        );
        assert_eq!(
            store.read(Name::Stage(a())).unwrap(),
            [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
        );
        assert_eq!(
            copy,
            Some(Did::Copy(Copied {
                permit: Some(true),
                copies: Some(false)
            }))
        );
        assert_eq!(
            store
                .read(bytes(Instance::Side(Side::A), SlotId::Zero))
                .unwrap(),
            KernelPart::untyped(Counter::new(0)).encode()
        );
    }

    #[test]
    fn the_stage_changed_before_the_copy_is_what_is_copied() {
        let changed = KernelPart::untyped(Counter::new(7)).encode();
        let change = |store: &mut Plain| store.put(Name::Stage(a()), &changed);
        let (_, copy, store) = doing_with(Piece::Step(a()), change);
        assert_eq!(
            copy,
            Some(Did::Copy(Copied {
                permit: Some(true),
                copies: Some(true)
            }))
        );
        assert_eq!(
            store
                .read(bytes(Instance::Side(Side::A), SlotId::Zero))
                .unwrap(),
            changed
        );
    }

    #[test]
    fn an_observer_s_code_changed_between_the_kernel_s_repair_and_step_4_is_left_for_the_next_look()
    {
        let code =
            Name::Fixed(Fixed::of(Owner::Observer(Seat::Member(Third::One)), Kind::Code).unwrap());
        // Member 1's copy of the round's slot is spoiled, for its step 4 to put right.
        let own = bytes(Instance::Member(Third::One), SlotId::Zero);
        let mut store = at(1, Phase::Repair);
        let clean = store.clone();
        store.put(own, &[0x11; sos_parts::kernel_part::KERNEL_PART_LEN]);
        let ran = run(&mut store, Piece::Repair(Hart::H2));
        let next = ended(Piece::Repair(Hart::H2), ran).unwrap();
        assert_eq!(next, Some(Piece::MemberRepair(Third::One)));
        let mut changed = [0; 8];
        changed.copy_from_slice(store.read(code).unwrap());
        changed[0] ^= 0xFF;
        store.put(code, &changed);
        let mut store = store.refusing_after(None);
        let ran = run(&mut store, next.unwrap());
        assert_eq!(ran.end, End::Ends);
        assert!(store.writes().all(|(_, name)| name != code));
        assert_eq!(store.read(own).unwrap(), clean.read(own).unwrap());
        assert_eq!(store.read(code).unwrap(), changed);
        // The next period's first look by the member that checks member 1 finds it.
        for entry in schedule().filter(|entry| entry.phase() == Phase::Repair) {
            if entry.hart() != Hart::H2 {
                store = store.refusing_after(None);
                run_entry(&mut store, now(2), entry).unwrap();
            }
        }
        let ran = run_piece(
            &mut store,
            now(3),
            Piece::FirstLook(Seat::Member(Third::Two)),
        );
        assert!(matches!(
            ran.did,
            Did::Look(Looked {
                verdict: Some(Verdict::Found(_))
            })
        ));
    }

    /// Runs periods 1 to 4 over `store`, entry by entry with `run_entry` or piece by piece
    /// with `run_piece`, and gives back the store after.
    fn periods(mut store: Plain, by_piece: bool) -> Plain {
        for period in 1..=4 {
            let now = now(period);
            for entry in schedule() {
                // The store lists the writes of one entry at a time.
                store = store.refusing_after(None);
                if by_piece {
                    let mut next = Some(entry.first_piece());
                    while let Some(piece) = next {
                        next = ended(piece, run_piece(&mut store, now, piece)).unwrap();
                    }
                } else {
                    run_entry(&mut store, now, entry).unwrap();
                }
            }
        }
        store
    }

    #[test]
    fn a_period_run_piece_by_piece_leaves_the_store_as_run_entry_by_entry() {
        let mut spoilt = Plain::boot();
        spoilt.put(
            bytes(Instance::Side(Side::B), SlotId::Zero),
            &[0x22; sos_parts::kernel_part::KERNEL_PART_LEN],
        );
        let mut parted = Plain::boot();
        parted.put(Name::Round(Hart::H3), &Round::new(1).encode());
        // A member's copy and a member's reference, which only step 4 puts right.
        let mut members = Plain::boot();
        members.put(
            bytes(Instance::Member(Third::Zero), SlotId::Zero),
            &[0x44; sos_parts::kernel_part::KERNEL_PART_LEN],
        );
        let thing = Fixed::of(Owner::Kernel(Hart::H1), Kind::Code).unwrap();
        members.put(
            Name::Reference {
                member: Third::Two,
                of: thing,
            },
            &[0x55; 8],
        );
        for boot in [Plain::boot(), spoilt, parted, members] {
            let one = periods(boot.clone(), true);
            let other = periods(boot, false);
            assert_eq!(one.memory(), other.memory());
        }
    }

    #[test]
    fn a_copy_begun_with_no_check_and_fill_in_this_period_copies_nothing() {
        // The stage is as a clean period 1 left it, filled in period 1; the copy is begun
        // in period 2 with a fresh permit and no check and fill before it.
        let mut store = at(1, Phase::Work);
        let before = store.clone();
        let ran = run(&mut store, Piece::Copy(a()));
        assert_eq!(ran.end, End::Ends);
        assert_eq!(
            ran.did,
            Did::Copy(Copied {
                permit: Some(true),
                copies: Some(false)
            })
        );
        assert_eq!(store.writes().count(), 0);
        assert_eq!(store.memory(), before.memory());
    }

    #[test]
    fn a_fill_ended_after_the_pattern_and_before_the_period_leaves_a_copy_that_copies_nothing() {
        let mut store = at(1, Phase::Work).refusing_after(Some(1));
        let ran = run(&mut store, Piece::CheckAndFill(a()));
        assert!(matches!(ran.end, End::Stopped(_)));
        assert_eq!(
            store.read(Name::Stage(a())).unwrap(),
            [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
        );
        let mut store = store.refusing_after(None);
        let ran = run(&mut store, Piece::Step(a()));
        assert_eq!(ran.end, End::GoesOn);
        let ran = run(&mut store, Piece::Copy(a()));
        assert_eq!(
            ran.did,
            Did::Copy(Copied {
                permit: Some(true),
                copies: Some(false)
            })
        );
        assert_eq!(
            store
                .read(bytes(Instance::Side(Side::A), SlotId::Zero))
                .unwrap(),
            KernelPart::untyped(Counter::new(0)).encode()
        );
    }

    /// Every entry of the period that writes something from the state the test gives it:
    /// each from the start of its phase in period 2, a repair slice with its round number
    /// and its own instance of the part spoiled so that it writes, and a member's with its
    /// reference spoiled so that its step 4 writes as well. The send writes nothing stored,
    /// and is not among them.
    fn writing_entries() -> impl Iterator<Item = (Plain, crate::Entry)> {
        schedule()
            .filter(|entry| *entry != crate::Entry::Send)
            .map(|entry| {
                let mut store = at(1, entry.phase());
                if let crate::Entry::Repair(hart) = entry {
                    store.put(Name::Round(hart), &Round::new(9).encode());
                    let instance = match hart.seat() {
                        Seat::Coordinator => Instance::Side(Side::A),
                        Seat::Member(Third::One) => Instance::Side(Side::B),
                        Seat::Member(third) => Instance::Member(third),
                    };
                    store.put(
                        bytes(instance, SlotId::Zero),
                        &[0x66; sos_parts::kernel_part::KERNEL_PART_LEN],
                    );
                    if let Seat::Member(member) = hart.seat() {
                        let of = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap();
                        store.put(Name::Reference { member, of }, &[0x77; 8]);
                    }
                }
                (store.refusing_after(None), entry)
            })
    }

    #[test]
    fn an_entry_stopped_at_any_write_of_any_of_its_pieces_runs_no_later_piece_and_is_stopped() {
        for (before, entry) in writing_entries() {
            let mut whole = before.refusing_after(None);
            assert_eq!(run_entry(&mut whole, now(2), entry), Ok(()), "{entry:?}");
            let all = whole.writes().count();
            assert!(all > 0, "{entry:?}");
            for count in 0..all {
                let mut cut = before.refusing_after(Some(count));
                assert_eq!(
                    run_entry(&mut cut, now(2), entry),
                    Err(crate::plain::Stop::Refused),
                    "{entry:?} {count}"
                );
                assert_eq!(cut.tried(), count + 1, "{entry:?} {count}");
                assert!(
                    cut.writes().eq(whole.writes().take(count)),
                    "{entry:?} {count}"
                );
            }
        }
    }

    #[test]
    fn every_piece_of_a_doing_and_of_a_member_s_repair_is_reached_by_run_entry() {
        // So that the test above stops an entry inside each of its pieces, not only its
        // first: a whole doing writes in all three, a member's slice in both.
        let mut doing = at(1, Phase::Work);
        run_entry(&mut doing, now(2), crate::Entry::Doing(a())).unwrap();
        let writers: [_; 5] = core::array::from_fn(|i| doing.writes().nth(i).map(|(by, _)| by));
        assert_eq!(
            writers,
            [
                Some(sos_parts::map::Writer::Kernel(Hart::H0)),
                Some(sos_parts::map::Writer::Kernel(Hart::H0)),
                Some(sos_parts::map::Writer::Step(a())),
                Some(sos_parts::map::Writer::Kernel(Hart::H0)),
                Some(sos_parts::map::Writer::Kernel(Hart::H0)),
            ]
        );
        let (mut member, entry) = writing_entries()
            .find(|(_, entry)| *entry == crate::Entry::Repair(Hart::H3))
            .unwrap();
        run_entry(&mut member, now(2), entry).unwrap();
        let by_member = member
            .writes()
            .filter(|(by, _)| *by == sos_parts::map::Writer::Observer(Seat::Member(Third::Two)))
            .count();
        assert!(by_member > 0);
    }

    // An entry begun again inside its slice: a look is made once in a period, and a stage
    // is filled once in a period.

    #[test]
    fn a_second_look_begun_again_after_it_was_made_whole_writes_nothing() {
        // The reader's case: a member's second look made whole and clear, then one byte of
        // side A's other slot changed, then the look begun again.
        for third in Third::ALL {
            let seat = Seat::Member(third);
            let mut store = at(1, Phase::SecondLook);
            let ran = run(&mut store, Piece::SecondLook(seat));
            assert_eq!(ran.end, End::Ends);
            let a = bytes(Instance::Side(Side::A), SlotId::Zero);
            let mut changed = [0; sos_parts::kernel_part::KERNEL_PART_LEN];
            changed.copy_from_slice(store.read(a).unwrap());
            changed[0] ^= 0x01;
            store.put(a, &changed);
            let mut again = store.refusing_after(None);
            let ran = run(&mut again, Piece::SecondLook(seat));
            assert_eq!(ran.end, End::Ends, "{third:?}");
            assert_eq!(ran.did, Did::Look(Looked { verdict: None }), "{third:?}");
            assert_eq!(again.writes().count(), 0, "{third:?}");
            assert_eq!(again.memory(), store.memory(), "{third:?}");
        }
    }

    #[test]
    fn a_first_look_begun_again_after_it_was_made_whole_writes_nothing() {
        for seat in Seat::ALL {
            let mut store = at(1, Phase::FirstLook);
            let ran = run(&mut store, Piece::FirstLook(seat));
            assert_eq!(ran.end, End::Ends);
            let mut again = store.refusing_after(None);
            let ran = run(&mut again, Piece::FirstLook(seat));
            assert_eq!(ran.did, Did::Look(Looked { verdict: None }), "{seat:?}");
            assert_eq!(again.writes().count(), 0, "{seat:?}");
        }
    }

    #[test]
    fn a_look_cut_after_any_count_of_its_answers_and_begun_again_is_made_whole() {
        for seat in Seat::ALL {
            for piece in [Piece::FirstLook(seat), Piece::SecondLook(seat)] {
                let before = at(1, piece.phase());
                let mut whole = before.refusing_after(None);
                assert_eq!(run(&mut whole, piece).end, End::Ends);
                let all = whole.writes().count();
                let answers = Hart::ALL.len();
                for count in all - answers..all {
                    let mut cut = before.refusing_after(Some(count));
                    let ran = run(&mut cut, piece);
                    assert!(matches!(ran.end, End::Stopped(_)), "{piece:?} {count}");
                    let mut again = cut.refusing_after(None);
                    let ran = run(&mut again, piece);
                    assert_eq!(ran.end, End::Ends, "{piece:?} {count}");
                    assert!(again.writes().eq(whole.writes()), "{piece:?} {count}");
                    assert_eq!(again.memory(), whole.memory(), "{piece:?} {count}");
                }
            }
        }
    }

    #[test]
    fn a_doing_begun_again_in_its_period_writes_nothing_the_second_time() {
        // The first try ended whole, after its fill, or after its step.
        for first_try in [None, Some(2), Some(3)] {
            for doing in Doing::all() {
                let entry = crate::Entry::Doing(doing);
                let mut store = at(1, Phase::Work).refusing_after(first_try);
                let _ = run_entry(&mut store, now(2), entry);
                let mut again = store.refusing_after(None);
                assert_eq!(run_entry(&mut again, now(2), entry), Ok(()));
                assert_eq!(again.writes().count(), 0, "{first_try:?} {doing:?}");
                let ran = run(&mut again, Piece::CheckAndFill(doing));
                assert_eq!(ran.end, End::Ends, "{first_try:?} {doing:?}");
            }
        }
    }

    #[test]
    fn a_stage_whose_period_is_already_this_one_is_not_filled_and_its_doing_does_not_happen() {
        for doing in Doing::all() {
            let mut store = at(1, Phase::Work);
            store.put(Name::StagePeriod(doing), &NOW.encode());
            let before = store.clone();
            assert_eq!(
                run_entry(&mut store, now(2), crate::Entry::Doing(doing)),
                Ok(())
            );
            assert_eq!(store.writes().count(), 0, "{doing:?}");
            assert_eq!(store.memory(), before.memory(), "{doing:?}");
        }
    }
}
