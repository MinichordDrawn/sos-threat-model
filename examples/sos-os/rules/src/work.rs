//! The kernel's check before a step: whether a hart with a permit enters its step, and if
//! it does, the slot the result goes into and the label it is written with; and the step's
//! own check when it begins. `protocol.md`, "One period", part 3, and "Slots and labels";
//! `spaces.md`, "A piece runs in one domain".
//!
//! The kernel enters the step only when its side's slot for the round of every part is
//! labelled for the round. At the largest round a word can hold, which has no next, it
//! enters no step: there is no round for the result's label. When it enters, the result
//! goes into the slot of the next round, labelled for that round and this period. The
//! machine asks this before it fills the stage, and copies into the slot and with the
//! label this gives, so it never works either out for itself.
//!
//! The permit is the gate's, in `gate`, and is asked for first. This rule takes a bare
//! round: that it is asked only with the round of a permit spent just before is its
//! caller's to keep, as `period`'s fill and copy keep it. The kernel's copy, which begins
//! from nothing, asks `before_copy`
//! from its own permit's round: the same check, and that the stage was filled in this
//! period, as one answer with the slot and the label.
//!
//! A step keeps nothing of the kernel's check: it reads the round its hart holds and its
//! side's slot for that round itself, and `at_step` requires each label to name that
//! round. `before_step` asks the same rule of the same slots.
//!
//! A check over a table of no parts would enter the step whatever the slots held, so it
//! refuses, when compiled, to be built for one.

use crate::view::{PartView, SlotView};
use sos_types::{Instance, Label, Round, Side, SlotId, Tick, TICK_LEN};

/// Whether the kernel enters its step, and where the result goes if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum BeforeStep {
    /// Enter no step: nothing is filled, run or copied.
    DoNotEnter,
    /// Enter the step, and copy its stage into slot `into` of the side's instance of its
    /// part, bytes first, then `label`.
    Enter {
        /// The slot the result goes into: the slot of the round after the one held.
        into: SlotId,
        /// The label written on it: the round after the one held, made in this period.
        label: Label,
    },
}

/// Whether the kernel's copy copies the stage, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum BeforeCopy {
    /// Copy nothing.
    DoNotCopy,
    /// Copy the stage's bytes into slot `into` of the side's instance of its part, bytes
    /// first, then `label`.
    Copy {
        /// The slot the result goes into: the slot of the round after the one held.
        into: SlotId,
        /// The label written on it: the round after the one held, made in this period.
        label: Label,
    },
}

/// The kernel's copy's check, asked afresh by the copy from its own permit's round `held`,
/// in period `now`, over every part in table order and `filled`, the period its stage says
/// it was filled in, as stored. It copies if and only if the stage was filled in `now` and
/// the check before a step would enter, into the slot and with the label that check gives.
/// A stage filled in another period, or whose fill was cut before its period was written,
/// is not this slice's, and nothing is copied.
pub fn before_copy<const P: usize>(
    side: Side,
    now: Tick,
    held: Round,
    parts: &[PartView<'_>; P],
    filled: &[u8; TICK_LEN],
) -> BeforeCopy {
    // Stored bytes are compared as bytes: the stage's period against this period's form.
    if *filled != now.encode() {
        return BeforeCopy::DoNotCopy;
    }
    match labelled_with_a_next(side, now, held, parts) {
        BeforeStep::Enter { into, label } => BeforeCopy::Copy { into, label },
        BeforeStep::DoNotEnter => BeforeCopy::DoNotCopy,
    }
}

/// What a step does once it has read its side's slot for the round its hart holds, of
/// every part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum AtStep {
    /// Every slot is labelled for the round: run the step's function and write the stage.
    Run,
    /// A slot is not labelled for the round: write nothing.
    WriteNothing,
}

/// The step's own check, made by the step itself when it begins: whether it runs, from
/// the round `held` that the hart doing it holds and its side's slot for that round of
/// every part, in table order. It runs if and only if every slot's label names `held`,
/// whatever period it names. A label is a check and never a search, so the step reads
/// slot `held mod 2` and requires its label: it reads no answer, no other round number and
/// nothing of the other side.
pub fn at_step<const P: usize>(held: Round, slots: &[SlotView<'_>; P]) -> AtStep {
    const { assert!(P > 0, "a step's check over a table of no parts") };
    if slots.iter().all(|slot| slot.names_round(held)) {
        AtStep::Run
    } else {
        AtStep::WriteNothing
    }
}

/// The kernel's check before a step of `side`, in period `now`, by a hart holding round
/// `held`, over every part of the part table in table order, each with both slots of all
/// five instances, and `filled`, the period its stage says it was filled in, as stored.
///
/// A stage is filled once in a period: if `filled` is this period, a doing begun again in
/// its slice does not enter, and what its first try left stands, or is missing. Otherwise
/// it is to enter if and only if `held` has a next round and, for every part, `side`'s
/// slot for `held` is labelled for `held`, whatever period it names. Then the result goes
/// into the slot of the next round, labelled for the next round and `now`. No other slot
/// and no other instance is read.
pub fn before_step<const P: usize>(
    side: Side,
    now: Tick,
    held: Round,
    parts: &[PartView<'_>; P],
    filled: &[u8; TICK_LEN],
) -> BeforeStep {
    // Stored bytes are compared as bytes: the stage's period against this period's form.
    if *filled == now.encode() {
        return BeforeStep::DoNotEnter;
    }
    labelled_with_a_next(side, now, held, parts)
}

/// Where the result of a step of `side` goes, if `held` has a next round and every part's
/// slot of `side` for `held` is labelled for it: the slot of the next round, labelled for
/// it and `now`. What the check before a step and the copy's check both ask.
fn labelled_with_a_next<const P: usize>(
    side: Side,
    now: Tick,
    held: Round,
    parts: &[PartView<'_>; P],
) -> BeforeStep {
    const { assert!(P > 0, "a check over a table of no parts") };
    let Some(next) = held.next() else {
        return BeforeStep::DoNotEnter;
    };
    // The same rule the step asks of itself, over the same slots: side `side`'s slot for
    // `held` of every part. One rule, so the kernel and the step cannot read a label two
    // ways.
    let side_slots = parts
        .each_ref()
        .map(|part| part.slot(Instance::Side(side), held.slot()));
    let labelled = at_step(held, &side_slots) == AtStep::Run;
    if labelled {
        BeforeStep::Enter {
            into: next.slot(),
            label: Label::For {
                round: next,
                made: now,
            },
        }
    } else {
        BeforeStep::DoNotEnter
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
    use crate::view::PartRow;
    use sos_types::{Part, PartId, INSTANCES, LABEL_LEN, SLOTS};

    /// The size of the first test part.
    const SMALL: usize = 2;

    /// The size of the second, which is larger.
    const LARGE: usize = 4;

    /// How many parts the test table holds.
    const PARTS: usize = 2;

    /// A test part whose every byte form is a value: this check reads labels only.
    struct Small;

    impl Part<SMALL> for Small {
        const ID: PartId = PartId::of::<0>();
        const START: [u8; SMALL] = [0; SMALL];

        fn decode(_: &[u8; SMALL]) -> Option<Small> {
            Some(Small)
        }

        fn encode(&self) -> [u8; SMALL] {
            [0; SMALL]
        }

        fn allowed(_: &Small, _: &Small) -> bool {
            true
        }
    }

    /// A second test part, of another size.
    struct Large;

    impl Part<LARGE> for Large {
        const ID: PartId = PartId::of::<1>();
        const START: [u8; LARGE] = [0; LARGE];

        fn decode(_: &[u8; LARGE]) -> Option<Large> {
            Some(Large)
        }

        fn encode(&self) -> [u8; LARGE] {
            [0; LARGE]
        }

        fn allowed(_: &Large, _: &Large) -> bool {
            true
        }
    }

    /// The test part table.
    static TABLE: [PartRow; PARTS] = [PartRow::of::<Small, SMALL>(), PartRow::of::<Large, LARGE>()];

    /// The labels of every slot of every instance of both parts.
    type Labels = [[[[u8; LABEL_LEN]; SLOTS]; INSTANCES]; PARTS];

    /// Labels where every instance's slot for `held` is labelled for it, made the period
    /// before `now`, and every other slot is `Empty`.
    fn clean(held: Round, now: u64) -> Labels {
        let mut labels = [[[Label::Empty.encode(); SLOTS]; INSTANCES]; PARTS];
        let label = Label::For {
            round: held,
            made: Tick::new(now - 1),
        }
        .encode();
        for part in &mut labels {
            for instance in part.iter_mut() {
                instance[held.slot().index()] = label;
            }
        }
        labels
    }

    /// The check over these labels, with bytes that are values everywhere.
    fn check(side: Side, now: u64, held: Round, labels: &Labels) -> BeforeStep {
        let small = [0; SMALL];
        let large = [0; LARGE];
        let parts: [PartView<'_>; PARTS] = core::array::from_fn(|part| {
            let bytes: &[u8] = if part == 0 { &small } else { &large };
            let slots = core::array::from_fn(|instance| {
                core::array::from_fn(|slot| SlotView::new(&labels[part][instance][slot], bytes))
            });
            PartView::new(TABLE[part], slots).unwrap()
        });
        before_step(
            side,
            Tick::new(now),
            held,
            &parts,
            &Tick::new(now - 1).encode(),
        )
    }

    fn side_index(side: Side) -> usize {
        Instance::Side(side).index()
    }

    #[test]
    fn with_every_part_s_slot_labelled_for_the_round_it_enters_into_the_next_round_s_slot() {
        for side in Side::ALL {
            for held in [0, 1, 2, 7] {
                let held = Round::new(held);
                let next = held.next().unwrap();
                let now = 9;
                assert_eq!(
                    check(side, now, held, &clean(held, now)),
                    BeforeStep::Enter {
                        into: next.slot(),
                        label: Label::For {
                            round: next,
                            made: Tick::new(now),
                        },
                    },
                    "{side:?} {held:?}"
                );
            }
        }
    }

    #[test]
    fn with_any_one_part_s_slot_not_labelled_for_the_round_it_enters_no_step() {
        let held = Round::new(4);
        let now = 6;
        let wrong = [
            Label::Empty.encode(),
            Label::For {
                round: Round::new(3),
                made: Tick::new(5),
            }
            .encode(),
            Label::For {
                round: Round::new(5),
                made: Tick::new(5),
            }
            .encode(),
            [0xFF; LABEL_LEN],
        ];
        for side in Side::ALL {
            for part in 0..PARTS {
                for bytes in wrong {
                    let mut labels = clean(held, now);
                    labels[part][side_index(side)][held.slot().index()] = bytes;
                    assert_eq!(
                        check(side, now, held, &labels),
                        BeforeStep::DoNotEnter,
                        "{side:?} part {part}"
                    );
                }
            }
        }
    }

    #[test]
    fn it_reads_only_its_own_side_s_slot_for_the_round() {
        let held = Round::new(4);
        let now = 6;
        for side in Side::ALL {
            let mut labels = clean(held, now);
            for part in &mut labels {
                for (index, instance) in part.iter_mut().enumerate() {
                    instance[held.slot().other().index()] = [0xFF; LABEL_LEN];
                    if index != side_index(side) {
                        instance[held.slot().index()] = Label::Empty.encode();
                    }
                }
            }
            assert!(
                matches!(check(side, now, held, &labels), BeforeStep::Enter { .. }),
                "{side:?}"
            );
        }
    }

    #[test]
    fn a_label_for_the_round_made_in_any_period_lets_it_enter() {
        let held = Round::new(4);
        let mut labels = clean(held, 6);
        labels[1][side_index(Side::B)][held.slot().index()] = Label::For {
            round: held,
            made: Tick::new(0),
        }
        .encode();
        assert!(matches!(
            check(Side::B, 6, held, &labels),
            BeforeStep::Enter { .. }
        ));
    }

    #[test]
    fn at_the_largest_round_it_enters_no_step() {
        let held = Round::new(u64::MAX);
        for side in Side::ALL {
            assert_eq!(
                check(side, 6, held, &clean(held, 6)),
                BeforeStep::DoNotEnter,
                "{side:?}"
            );
        }
    }

    /// The step's own reading over these labels: side `side`'s slot for `held` of each
    /// part, with bytes that are values.
    fn step_reads(side: Side, held: Round, labels: &Labels) -> AtStep {
        let small = [0; SMALL];
        let large = [0; LARGE];
        let slots: [SlotView<'_>; PARTS] = core::array::from_fn(|part| {
            let bytes: &[u8] = if part == 0 { &small } else { &large };
            SlotView::new(&labels[part][side_index(side)][held.slot().index()], bytes)
        });
        at_step(held, &slots)
    }

    #[test]
    fn a_step_whose_every_slot_is_labelled_for_its_hart_s_round_runs() {
        for side in Side::ALL {
            for held in [0, 1, 2, 7, u64::MAX] {
                let held = Round::new(held);
                assert_eq!(
                    step_reads(side, held, &clean(held, 6)),
                    AtStep::Run,
                    "{side:?} {held:?}"
                );
            }
        }
    }

    #[test]
    fn a_step_with_any_one_slot_not_labelled_for_its_hart_s_round_writes_nothing() {
        let held = Round::new(4);
        let wrong = [
            Label::Empty.encode(),
            Label::For {
                round: Round::new(3),
                made: Tick::new(5),
            }
            .encode(),
            Label::For {
                round: Round::new(5),
                made: Tick::new(5),
            }
            .encode(),
            [0xFF; LABEL_LEN],
        ];
        for side in Side::ALL {
            for part in 0..PARTS {
                for bytes in wrong {
                    let mut labels = clean(held, 6);
                    labels[part][side_index(side)][held.slot().index()] = bytes;
                    assert_eq!(
                        step_reads(side, held, &labels),
                        AtStep::WriteNothing,
                        "{side:?} part {part}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_step_s_label_for_the_round_made_in_any_period_lets_it_run() {
        let held = Round::new(4);
        let mut labels = clean(held, 6);
        labels[0][side_index(Side::A)][held.slot().index()] = Label::For {
            round: held,
            made: Tick::new(0),
        }
        .encode();
        assert_eq!(step_reads(Side::A, held, &labels), AtStep::Run);
    }

    /// The copy's check over these labels, with the stage filled in period `filled`.
    fn copy_check(
        side: Side,
        now: u64,
        held: Round,
        labels: &Labels,
        filled: [u8; TICK_LEN],
    ) -> BeforeCopy {
        let small = [0; SMALL];
        let large = [0; LARGE];
        let parts: [PartView<'_>; PARTS] = core::array::from_fn(|part| {
            let bytes: &[u8] = if part == 0 { &small } else { &large };
            let slots = core::array::from_fn(|instance| {
                core::array::from_fn(|slot| SlotView::new(&labels[part][instance][slot], bytes))
            });
            PartView::new(TABLE[part], slots).unwrap()
        });
        before_copy(side, Tick::new(now), held, &parts, &filled)
    }

    #[test]
    fn a_stage_filled_in_this_period_is_copied_where_the_check_before_a_step_says() {
        for side in Side::ALL {
            for held in [0, 1, 7] {
                let held = Round::new(held);
                let next = held.next().unwrap();
                let now = 9;
                assert_eq!(
                    copy_check(side, now, held, &clean(held, now), Tick::new(now).encode()),
                    BeforeCopy::Copy {
                        into: next.slot(),
                        label: Label::For {
                            round: next,
                            made: Tick::new(now),
                        },
                    },
                    "{side:?} {held:?}"
                );
            }
        }
    }

    #[test]
    fn a_stage_filled_in_any_other_period_is_not_copied() {
        let held = Round::new(4);
        let now = 9;
        let others = [
            Tick::new(8).encode(),
            Tick::BOOT.encode(),
            Tick::new(10).encode(),
            [0xFF; TICK_LEN],
        ];
        for side in Side::ALL {
            for filled in others {
                assert_eq!(
                    copy_check(side, now, held, &clean(held, now), filled),
                    BeforeCopy::DoNotCopy,
                    "{side:?} {filled:?}"
                );
            }
        }
    }

    /// The check before a step over clean labels, with the stage filled in `filled`.
    fn fill_check(side: Side, now: u64, held: Round, filled: [u8; TICK_LEN]) -> BeforeStep {
        let labels = clean(held, now);
        let small = [0; SMALL];
        let large = [0; LARGE];
        let parts: [PartView<'_>; PARTS] = core::array::from_fn(|part| {
            let bytes: &[u8] = if part == 0 { &small } else { &large };
            let slots = core::array::from_fn(|instance| {
                core::array::from_fn(|slot| SlotView::new(&labels[part][instance][slot], bytes))
            });
            PartView::new(TABLE[part], slots).unwrap()
        });
        before_step(side, Tick::new(now), held, &parts, &filled)
    }

    #[test]
    fn a_stage_already_filled_in_this_period_is_not_filled_again() {
        let held = Round::new(4);
        for side in Side::ALL {
            assert_eq!(
                fill_check(side, 9, held, Tick::new(9).encode()),
                BeforeStep::DoNotEnter,
                "{side:?}"
            );
        }
    }

    #[test]
    fn a_stage_filled_in_any_other_period_is_filled() {
        let held = Round::new(4);
        let others = [
            Tick::new(8).encode(),
            Tick::BOOT.encode(),
            Tick::new(10).encode(),
            [0xFF; TICK_LEN],
        ];
        for side in Side::ALL {
            for filled in others {
                assert!(
                    matches!(fill_check(side, 9, held, filled), BeforeStep::Enter { .. }),
                    "{side:?} {filled:?}"
                );
            }
        }
    }

    #[test]
    fn a_stage_s_period_with_any_one_byte_other_than_this_period_s_is_not_copied() {
        let held = Round::new(4);
        let now = 9;
        for side in Side::ALL {
            for at in 0..TICK_LEN {
                for turned in [0x01, 0x80, 0xFF] {
                    let mut filled = Tick::new(now).encode();
                    filled[at] ^= turned;
                    assert_eq!(
                        copy_check(side, now, held, &clean(held, now), filled),
                        BeforeCopy::DoNotCopy,
                        "{side:?} byte {at} turned by {turned:#04x}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_stage_filled_in_this_period_is_not_copied_where_the_check_before_a_step_would_not_enter() {
        let now = 9;
        let held = Round::new(4);
        let mut labels = clean(held, now);
        labels[1][side_index(Side::A)][held.slot().index()] = Label::Empty.encode();
        let filled = Tick::new(now).encode();
        assert_eq!(
            copy_check(Side::A, now, held, &labels, filled),
            BeforeCopy::DoNotCopy
        );
        let largest = Round::new(u64::MAX);
        assert_eq!(
            copy_check(Side::B, now, largest, &clean(largest, now), filled),
            BeforeCopy::DoNotCopy
        );
    }
}
