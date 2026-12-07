//! Tests of the step of the kernel's part taking its period's input over the plain store:
//! what it reads beside its slots, its stage's period once and each input copy copied out
//! twice, that it writes the next value from two copies of its stage's period that agree
//! and nothing otherwise, and that no other piece reads either. `edge.md`, "Taking it";
//! `records/briefs/105`, decided 4 to 6.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use crate::plain::{at, now, Plain};
    use crate::{run_piece, schedule, Did, End, Piece, Stepped};
    use alloc::vec::Vec;
    use sos_parts::counter::Counter;
    use sos_parts::input::{CopyId, Count, Input, InputCopy, TYPED};
    use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
    use sos_parts::map::Name;
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Instance, Part, Phase, Side, SlotId, Tick, PATTERN};

    /// Clean periods before this one: one, so this is period 2 and round 1 is held, in
    /// slot 1, with nothing typed.
    const BEFORE: u64 = 1;

    /// This period.
    const NOW: u64 = 2;

    fn doing(side: Side) -> Doing {
        Doing::new(Row::all().next().unwrap(), side)
    }

    /// The store in this period's work phase, `side`'s stage filled: its bytes the pattern
    /// and its period this one.
    fn filled(side: Side) -> Plain {
        let mut store = at(BEFORE, Phase::Work);
        let ran = run_piece(&mut store, now(NOW), Piece::CheckAndFill(doing(side)));
        assert_eq!(ran.end, End::GoesOn);
        store.refusing_after(None)
    }

    /// The bytes of a copy of `input` written in `period`.
    fn copy(input: &Input, period: u64) -> [u8; 32] {
        InputCopy::new(input.count(), input.bytes(), Tick::new(period)).encode()
    }

    /// Puts `copies` at the three copies' places, in order.
    fn put_copies(store: &mut Plain, copies: [[u8; 32]; 3]) {
        for (id, bytes) in CopyId::ALL.into_iter().zip(copies) {
            store.put(Name::Input(id), &bytes);
        }
    }

    /// Runs `side`'s step over `store` and gives back what it did and its stage after.
    fn step(store: &mut Plain, side: Side) -> (Stepped, [u8; KERNEL_PART_LEN]) {
        let ran = run_piece(store, now(NOW), Piece::Step(doing(side)));
        assert_eq!(ran.end, End::GoesOn);
        let Did::Step(stepped) = ran.did else {
            unreachable!("a step's piece did a step")
        };
        let stage = store.read(Name::Stage(doing(side))).unwrap();
        (stepped, stage.try_into().unwrap())
    }

    /// The value of round 1, which every side's slot for the round holds: one round made
    /// with nothing typed.
    fn round_1() -> KernelPart {
        KernelPart::untyped(Counter::new(1))
    }

    /// Some typed bytes, the end key among them.
    fn typed() -> [u8; TYPED] {
        *b"hello\x04world!abcd"
    }

    #[test]
    fn the_step_takes_the_input_of_its_stage_s_period_for_every_count_and_writes_the_next_value() {
        for side in Side::ALL {
            for count in Count::all() {
                let input = Input::new(count, &typed());
                let mut store = filled(side);
                put_copies(&mut store, [copy(&input, NOW); 3]);
                let (stepped, stage) = step(&mut store, side);
                assert!(stepped.wrote, "{side:?} {count:?}");
                let want = round_1().next(&input).unwrap();
                assert_eq!(stage, want.encode(), "{side:?} {count:?}");
                assert_eq!(want.end(), count.get() > 5);
            }
        }
    }

    #[test]
    fn with_nothing_typed_the_drain_s_copies_are_taken_and_the_counter_alone_moves() {
        for side in Side::ALL {
            let mut store = filled(side);
            // This period's drain was made, at the start of the first look's phase, and
            // the plain store's way in answers none.
            for id in CopyId::ALL {
                let held =
                    InputCopy::decode(&store.read(Name::Input(id)).unwrap().try_into().unwrap());
                assert_eq!(held.map(|copy| copy.period()), Some(Tick::new(NOW)));
            }
            let (_, stage) = step(&mut store, side);
            assert_eq!(stage, KernelPart::untyped(Counter::new(2)).encode());
        }
    }

    #[test]
    fn one_copy_changed_at_any_byte_still_gives_the_other_two_s_input() {
        let input = Input::new(Count::new(9).unwrap(), &typed());
        let want = round_1().next(&input).unwrap().encode();
        for side in Side::ALL {
            for which in 0..3 {
                for place in 0..32 {
                    let mut copies = [copy(&input, NOW); 3];
                    copies[which][place] ^= 0x20;
                    let mut store = filled(side);
                    put_copies(&mut store, copies);
                    assert_eq!(step(&mut store, side).1, want, "{side:?} {which} {place}");
                }
            }
        }
    }

    #[test]
    fn with_no_two_copies_of_its_stage_s_period_that_agree_the_stage_stays_the_pattern() {
        let one = Input::of(b"ab").unwrap();
        let other = Input::of(b"ac").unwrap();
        let none = [
            // The drain not made: every copy the period before's.
            [copy(&one, NOW - 1); 3],
            // Made in the next period, by a copy's period turned.
            [copy(&one, NOW + 1); 3],
            // Three of this period, no two alike.
            [copy(&one, NOW), copy(&other, NOW), [0xFF; 32]],
            // One of this period, the rest the period before's.
            [copy(&one, NOW), copy(&one, NOW - 1), copy(&one, NOW - 1)],
        ];
        for side in Side::ALL {
            for copies in none {
                let mut store = filled(side);
                put_copies(&mut store, copies);
                assert_eq!(
                    step(&mut store, side).1,
                    [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN],
                    "{side:?}"
                );
            }
        }
    }

    #[test]
    fn a_stage_s_period_changed_after_its_fill_finds_no_copy_and_the_stage_stays_the_pattern() {
        let input = Input::of(b"xyz").unwrap();
        for side in Side::ALL {
            for period in [0, NOW - 1, NOW + 1, u64::MAX] {
                let mut store = filled(side);
                put_copies(&mut store, [copy(&input, NOW); 3]);
                store.put(Name::StagePeriod(doing(side)), &Tick::new(period).encode());
                assert_eq!(
                    step(&mut store, side).1,
                    [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN],
                    "{period}"
                );
            }
            // And the step reads the period from the stage, and no clock: the same copies,
            // made in the period the stage says, are taken.
            let mut store = filled(side);
            put_copies(&mut store, [copy(&input, 7); 3]);
            store.put(Name::StagePeriod(doing(side)), &Tick::new(7).encode());
            assert_eq!(
                step(&mut store, side).1,
                round_1().next(&input).unwrap().encode()
            );
        }
    }

    #[test]
    fn a_copy_whose_two_copyings_out_differ_is_a_reading_not_there_and_the_step_writes_nothing() {
        let input = Input::of(b"q").unwrap();
        for side in Side::ALL {
            for id in CopyId::ALL {
                let mut store = filled(side);
                put_copies(&mut store, [copy(&input, NOW); 3]);
                let mut store = store.not_there(Name::Input(id));
                let (stepped, stage) = step(&mut store, side);
                assert!(!stepped.wrote, "{side:?} {id:?}");
                assert_eq!(
                    stage,
                    [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN],
                    "{side:?} {id:?}"
                );
                assert_eq!(store.writes().count(), 0);
            }
        }
    }

    #[test]
    fn from_a_value_before_that_is_none_the_stage_stays_the_pattern() {
        let input = Input::of(b"q").unwrap();
        for side in Side::ALL {
            let mut store = filled(side);
            put_copies(&mut store, [copy(&input, NOW); 3]);
            let bytes = Name::Bytes {
                row: Row::all().next().unwrap(),
                instance: Instance::Side(side),
                slot: SlotId::One,
            };
            let mut spoiled = round_1().encode();
            spoiled[3] ^= 0x01;
            store.put(bytes, &spoiled);
            assert_eq!(KernelPart::decode(&spoiled), None);
            assert_eq!(
                step(&mut store, side).1,
                [PATTERN; sos_parts::kernel_part::KERNEL_PART_LEN]
            );
        }
    }

    /// How many reads of a name `watch` is true of each piece of this period asks, piece by
    /// piece in schedule order, each over the store as the pieces before it left it.
    fn reads(watch: fn(Name) -> bool) -> Vec<(Piece, usize)> {
        let mut store = at(BEFORE, Phase::FirstLook);
        let mut seen = Vec::new();
        for entry in schedule() {
            let mut next = Some(entry.first_piece());
            while let Some(piece) = next {
                store = store.refusing_after(None).watching(watch);
                let ran = run_piece(&mut store, now(NOW), piece);
                seen.push((piece, store.watched()));
                next = match ran.end {
                    End::GoesOn => piece.next(),
                    End::Ends | End::Stopped(_) => None,
                };
            }
        }
        seen
    }

    #[test]
    fn the_copies_are_read_by_the_drain_and_by_the_step_of_the_kernel_s_part_and_by_no_other_piece()
    {
        let seen = reads(|name| matches!(name, Name::Input(_)));
        let mut steps = 0;
        for (piece, count) in &seen {
            let want = match piece {
                // The drain reads the third copy, once.
                Piece::Drain => 1,
                // The step reads each of the three, each copied out twice by one ask.
                Piece::Step(doing) if doing.row().step_row().takes() => {
                    steps += 1;
                    3
                }
                _ => 0,
            };
            assert_eq!(*count, want, "{piece:?}");
        }
        assert_eq!(steps, 2, "both sides' steps ran");
    }

    #[test]
    fn a_stage_s_period_is_read_by_its_own_fill_step_and_copy_and_by_no_other_piece() {
        for side in Side::ALL {
            let watch: fn(Name) -> bool = match side {
                Side::A => |name| matches!(name, Name::StagePeriod(d) if d.side() == Side::A),
                Side::B => |name| matches!(name, Name::StagePeriod(d) if d.side() == Side::B),
            };
            for (piece, count) in reads(watch) {
                let want = match piece {
                    Piece::CheckAndFill(one) | Piece::Step(one) | Piece::Copy(one)
                        if one == doing(side) =>
                    {
                        1
                    }
                    _ => 0,
                };
                assert_eq!(count, want, "{side:?} {piece:?}");
            }
        }
    }

    /// A store whose way in answers `typed` in every drain, with no writes listed.
    fn typing(store: &Plain, typed: &[u8]) -> Plain {
        let mut bytes = [0; TYPED];
        bytes[..typed.len()].copy_from_slice(typed);
        store.refusing_after(None).answering(typed.len(), bytes)
    }

    /// `edge.md`, "One fault at a time, at the edge": the third copy made no copy of this
    /// period after the drain, with the in slice begun again. The way in is asked again and
    /// all three copies are written over, so the steps after the second drain take what the
    /// second drain was answered, and what the first took is gone, though the period
    /// records (`records/briefs/105-handback.md`, part 5, row 4).
    #[test]
    fn a_step_after_a_second_drain_of_its_period_takes_the_second_drain_s_copies() {
        let (before, first, second): (&[u8], &[u8], &[u8]) = (b"one", b"first", b"second!");
        // Period 1, clean, typing `before`.
        // The store lists the writes of one entry at a time.
        let mut store = Plain::boot();
        for entry in schedule() {
            store = typing(&store, before);
            crate::run_entry(&mut store, now(1), entry).unwrap();
        }
        // Period 2: the drain answered `first`; its third copy made no copy, its count past
        // sixteen; the drain begun again, answered `second`; then the rest of the period.
        for entry in schedule() {
            if entry == crate::Entry::Drain {
                let mut drained = typing(&store, first);
                crate::run_entry(&mut drained, now(2), entry).unwrap();
                let mut third = drained.read(Name::Input(CopyId::Third)).unwrap().to_vec();
                third[0] = 17;
                drained.put(Name::Input(CopyId::Third), &third);
                assert_eq!(drained.ins(), 1, "the first drain asked once");
                store = typing(&drained, second);
                crate::run_entry(&mut store, now(2), entry).unwrap();
                assert_eq!(store.ins(), 1, "the drain begun again asked again");
                let written = copy(&Input::of(second).unwrap(), 2);
                for id in CopyId::ALL {
                    assert_eq!(store.read(Name::Input(id)).unwrap(), written, "{id:?}");
                }
            } else {
                store = store.refusing_after(None);
                crate::run_entry(&mut store, now(2), entry).unwrap();
            }
        }
        let round_1 = KernelPart::START.next(&Input::of(before).unwrap()).unwrap();
        let want = round_1.next(&Input::of(second).unwrap()).unwrap();
        let gone = round_1.next(&Input::of(first).unwrap()).unwrap();
        assert_ne!(want, gone);
        for side in Side::ALL {
            let stage = store.read(Name::Stage(doing(side))).unwrap();
            assert_eq!(stage, want.encode(), "{side:?}");
        }
        for hart in sos_types::Hart::ALL {
            assert_eq!(held(&store, hart), sos_types::Round::new(2), "{hart:?}");
        }
        for instance in Instance::ALL {
            let bytes = Name::Bytes {
                row: Row::all().next().unwrap(),
                instance,
                slot: SlotId::Zero,
            };
            assert_eq!(store.read(bytes).unwrap(), want.encode(), "{instance:?}");
        }
    }

    /// The round `hart` holds.
    fn held(store: &Plain, hart: sos_types::Hart) -> sos_types::Round {
        sos_types::Round::decode(&store.read(Name::Round(hart)).unwrap().try_into().unwrap())
    }

    /// `edge.md`, "One case is left, and the two sides hold it": a stage's period changed to
    /// the next period after its step is done. In that next period a call taken for that
    /// doing's slice begins its copy, which copies the result the period before worked out
    /// from its own input on the round the harts still hold; its fill finds the stage of the
    /// period and enters nothing. The round records only where the other side, working from
    /// the next period's copies, gives the same bytes: where the input of the two periods is
    /// the same. And the value recorded is then that period's.
    #[test]
    fn one_case_is_left_and_the_two_sides_hold_it() {
        let earlier: &[u8] = b"ab\x04";
        for later in [b"ab\x04".as_slice(), b"ab\x05".as_slice(), b"".as_slice()] {
            for side in Side::ALL {
                let changed = doing(side);
                // Period 1, clean, typing `earlier`; period 2, the same, with the stage's
                // period turned to period 3 just after its step.
                let mut store = typing(&Plain::boot(), earlier);
                for entry in schedule() {
                    store = typing(&store, earlier);
                    crate::run_entry(&mut store, now(1), entry).unwrap();
                }
                for entry in schedule() {
                    store = typing(&store, earlier);
                    if entry == crate::Entry::Doing(changed) {
                        for piece in [Piece::CheckAndFill(changed), Piece::Step(changed)] {
                            let _ = run_piece(&mut store, now(2), piece);
                        }
                        store.put(Name::StagePeriod(changed), &Tick::new(3).encode());
                        let _ = run_piece(&mut store, now(2), Piece::Copy(changed));
                    } else {
                        crate::run_entry(&mut store, now(2), entry).unwrap();
                    }
                }
                // Period 2 recorded nothing: its changed side's copy copied nothing.
                assert!(sos_types::Hart::ALL
                    .iter()
                    .all(|hart| held(&store, *hart) == sos_types::Round::new(1)));
                // Period 3, typing `later`: the changed doing's copy begun by a call, and
                // nothing else of it.
                for entry in schedule() {
                    store = typing(&store, later);
                    if entry == crate::Entry::Doing(changed) {
                        let filled = run_piece(&mut store, now(3), Piece::CheckAndFill(changed));
                        assert_eq!(
                            filled.end,
                            End::Ends,
                            "the fill finds its stage of period 3"
                        );
                        let _ = run_piece(&mut store, now(3), Piece::Copy(changed));
                    } else {
                        crate::run_entry(&mut store, now(3), entry).unwrap();
                    }
                }
                let round_1 = KernelPart::START
                    .next(&Input::of(earlier).unwrap())
                    .unwrap();
                let recorded = sos_types::Hart::ALL
                    .iter()
                    .all(|hart| held(&store, *hart) == sos_types::Round::new(2));
                let not_moved = sos_types::Hart::ALL
                    .iter()
                    .all(|hart| held(&store, *hart) == sos_types::Round::new(1));
                assert!(recorded || not_moved, "{side:?} {later:?}");
                assert_eq!(recorded, later == earlier, "{side:?} {later:?}");
                if recorded {
                    // Round 2, from round 1 and period 3's input, which is period 2's.
                    let want = round_1.next(&Input::of(later).unwrap()).unwrap();
                    for instance in Instance::ALL {
                        let bytes = Name::Bytes {
                            row: Row::all().next().unwrap(),
                            instance,
                            slot: SlotId::Zero,
                        };
                        assert_eq!(store.read(bytes).unwrap(), want.encode(), "{instance:?}");
                    }
                }
            }
        }
    }
}
