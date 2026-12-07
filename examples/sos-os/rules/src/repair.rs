//! Repair: what a writer copies back, and when, and whether an observer is entered.
//! `protocol.md`, "One period", part 7, steps 2 to 4, and the column "Put right, in the
//! repair phase" of the table under "Everything that is stored": the rows for a part's
//! value, a reference, an observer's code and page table, and a step's.
//!
//! Repair is the one phase that writes without a look before it. So each decision here is
//! a fixed comparison that says yes only when the thing to copy from is beyond doubt, and
//! where the others do not agree, or are not labelled for the round, it says to leave the
//! thing as it is. Nothing here writes: each function says whether a writer is to copy, and
//! from where, naming the instance or the member, and the caller does the writing. Step 1,
//! and the number that three or more harts hold, are in `numbers`.

use crate::view::{FixedView, PartView};
use sos_types::{Instance, Round, SlotId, Third};

/// What a writer does with its slot for the round, in repair's step 2. A copy names the
/// slot and the instance to copy it from, and borrows nothing, so a caller that holds memory
/// as one run reads the source where it is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum SlotRepair {
    /// Write nothing.
    Leave,
    /// Copy slot `slot` of instance `from` into the writer's own slot `slot`, which is the
    /// slot for the round: its bytes first, then its label, both of them even where only
    /// one differs.
    Copy {
        /// The slot for the round: the one read in `from`, and the one written in the
        /// writer's own instance. Never the other slot.
        slot: SlotId,
        /// The instance to copy from: the first of the other four in the order of
        /// [`Instance::ALL`]. They all hold the same, so the first is as good as any.
        from: Instance,
    },
}

/// Step 2: whether `writer` is to copy its slot for `round` of `part` from the other
/// instances, and from which.
///
/// `round` is the number that three or more harts hold; with none, the caller copies no
/// slot and does not call this. The others are every instance in [`Instance::ALL`] but the
/// writer, so their count is the count of instances less one. The answer is to copy when
/// each of the others is labelled for `round`, they all equal each other, label and bytes,
/// and the writer's own differs from them; then it copies from the first of them. Only the
/// slot for `round` of each instance is read. The other slot is never looked at.
pub fn slot_repair(part: &PartView<'_>, round: Round, writer: Instance) -> SlotRepair {
    let slot = round.slot();
    let own = part.slot(writer, slot);
    let mut others = Instance::ALL
        .into_iter()
        .filter(|instance| *instance != writer);
    let Some(from) = others.next() else {
        return SlotRepair::Leave;
    };
    let first = part.slot(from, slot);
    let alike = others.all(|other| part.slot(other, slot).same(&first));
    if first.names_round(round) && alike && !own.same(&first) {
        SlotRepair::Copy { slot, from }
    } else {
        SlotRepair::Leave
    }
}

/// What a writer does with a fixed thing, a piece of code or a page table, in repair's
/// step 3. A copy names the member whose reference to copy, and borrows nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum FixedRepair {
    /// Write nothing.
    Leave,
    /// Write the reference member `from` holds in place of the thing.
    Copy {
        /// The member whose reference to copy: the first in the order of [`Third::ALL`]
        /// among those whose references agree.
        from: Third,
    },
}

/// Step 3: whether the fixed thing of `fixed`, an observer's or a step's code or page
/// table, is to be copied from the members' references, and from whose.
///
/// The answer is to copy when two or more of the references agree and the thing differs
/// from them; then it copies the reference of the first member that holds those bytes.
pub fn fixed_repair(fixed: &FixedView<'_>) -> FixedRepair {
    match fixed.agreeing() {
        Some(from) if !fixed.equals_reference(from) => FixedRepair::Copy { from },
        Some(_) | None => FixedRepair::Leave,
    }
}

/// What a member does with one of its references, in repair's step 4. A copy names the
/// member whose reference to copy, and borrows nothing. It is a type of its own, apart from
/// [`FixedRepair`], since it writes another place: a reference, and not the thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum ReferenceRepair {
    /// Write nothing.
    Leave,
    /// Set the member's reference to the one member `from` holds.
    Copy {
        /// The member whose reference to copy: the first of the other two in the order of
        /// [`Third::ALL`]. They agree, so the first is as good as the second.
        from: Third,
    },
}

/// Step 4, a reference: whether `member`'s reference of the fixed thing of `fixed` is to be
/// set from the other two members' references, and from whose.
///
/// The answer is to set it when the other two agree with each other and its own differs;
/// then it is set from the first of them. The thing itself is not read.
pub fn reference_repair(member: Third, fixed: &FixedView<'_>) -> ReferenceRepair {
    let (a, b) = others_of(member);
    if fixed.references_equal(a, b) && !fixed.references_equal(member, a) {
        ReferenceRepair::Copy { from: a }
    } else {
        ReferenceRepair::Leave
    }
}

/// The two members but `member`, in the order of [`Third::ALL`]. A match and not a
/// search, so a ring of another size does not build here until this names its members.
const fn others_of(member: Third) -> (Third, Third) {
    match member {
        Third::Zero => (Third::One, Third::Two),
        Third::One => (Third::Zero, Third::Two),
        Third::Two => (Third::Zero, Third::One),
    }
}

/// Whether repair may enter one of a hart's observers for step 4. Entering an observer
/// is not an entry of the period: it is a part of the hart's repair slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum MayEnter {
    /// The observer may be entered.
    Yes,
    /// It may not.
    No,
}

/// Step 4, entering: whether an observer whose code is `code` and whose page table is
/// `table`, each with the members' references of it, may be entered in repair.
///
/// The caller hands the code and page table as they are after step 3. The answer is yes
/// when each of the two equals two or more of its references, and no otherwise.
pub fn may_enter(code: &FixedView<'_>, table: &FixedView<'_>) -> MayEnter {
    if equals_agreed(code) && equals_agreed(table) {
        MayEnter::Yes
    } else {
        MayEnter::No
    }
}

/// Whether the thing equals two or more of its references. It does exactly when two or
/// more references agree and the thing is what they agree on: so this finds the agreeing
/// references once, by [`FixedView::agreeing`], which compares no reference with itself
/// and stops as soon as more than half agree, and then compares the thing with the first
/// member's reference that holds those bytes, once. It never counts the thing among the references. Step 3 found the agreeing
/// references of the same thing earlier in the same piece; nothing is kept between the two,
/// so after step 3 they are found a second time here.
fn equals_agreed(fixed: &FixedView<'_>) -> bool {
    fixed
        .agreeing()
        .is_some_and(|member| fixed.equals_reference(member))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::view::{Bytes, FixedView, PartRow, PartView, SlotView};
    use sos_types::{
        is_pattern, FixedId, Instance, Label, Part, PartId, Round, Side, SlotId, Third, Tick,
        INSTANCES, LABEL_LEN, MEMBERS, SLOTS,
    };

    /// A part for these tests: any four bytes but the pattern are a value.
    struct Word;

    impl Part<4> for Word {
        const ID: PartId = PartId::of::<0>();
        const START: [u8; 4] = [1, 2, 3, 4];

        fn decode(bytes: &[u8; 4]) -> Option<Word> {
            (!is_pattern(bytes)).then_some(Word)
        }

        fn encode(&self) -> [u8; 4] {
            Word::START
        }

        fn allowed(_: &Word, _: &Word) -> bool {
            true
        }
    }

    const ROW: PartRow = PartRow::of::<Word, 4>();

    /// The round three or more harts hold in these tests, and the period its value was
    /// made in.
    const ROUND: u64 = 6;
    const MADE: u64 = 11;

    /// The rounds the every-case test runs at: one even and one odd, so each slot is in
    /// turn the slot for the round.
    const ROUNDS: [u64; 2] = [ROUND, ROUND + 1];

    /// The right value of the slot for the round.
    const VALUE: [u8; 4] = [1, 2, 3, 4];

    /// The label for `round`, made in period `made`, as stored.
    fn label(round: u64, made: u64) -> [u8; LABEL_LEN] {
        Label::For {
            round: Round::new(round),
            made: Tick::new(made),
        }
        .encode()
    }

    /// What one instance's slot for the round may be.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum State {
        /// The right label and the right bytes.
        Right,
        /// The right label, and one byte of the value changed.
        ByteChanged,
        /// The label for another round, and the right bytes.
        OtherRound,
        /// The label for the round with another period, and the right bytes.
        OtherPeriod,
        /// A slot never written: `Empty`, and all zero bytes.
        Empty,
        /// A label that does not decode, and the right bytes.
        NoLabel,
        /// The label for the round before, and the right bytes.
        RoundBefore,
        /// The label for the round after, and the right bytes.
        RoundAfter,
    }

    /// Every way a slot for the round can be wrong.
    const WRONG: [State; 7] = [
        State::ByteChanged,
        State::OtherRound,
        State::OtherPeriod,
        State::Empty,
        State::NoLabel,
        State::RoundBefore,
        State::RoundAfter,
    ];

    /// The states whose label names the round, whatever period it names.
    const LABELLED: [State; 3] = [State::Right, State::ByteChanged, State::OtherPeriod];

    /// The label's bytes and the value's bytes of a slot in `state`, at `ROUND`.
    fn stored(state: State) -> ([u8; LABEL_LEN], [u8; 4]) {
        stored_at(state, ROUND)
    }

    /// The label's bytes and the value's bytes of a slot in `state`, when the round three
    /// or more harts hold is `round`.
    fn stored_at(state: State, round: u64) -> ([u8; LABEL_LEN], [u8; 4]) {
        match state {
            State::Right => (label(round, MADE), VALUE),
            State::ByteChanged => (label(round, MADE), [1, 2, 3, 5]),
            State::OtherRound => (label(round - 2, MADE), VALUE),
            State::OtherPeriod => (label(round, MADE + 1), VALUE),
            State::Empty => (Label::Empty.encode(), [0; 4]),
            State::NoLabel => {
                // The right label with its tag changed, so it decodes to no label.
                let mut bytes = label(round, MADE);
                bytes[0] ^= 0x01;
                assert_eq!(Label::decode(&bytes), None);
                (bytes, VALUE)
            }
            State::RoundBefore => (label(round - 1, MADE), VALUE),
            State::RoundAfter => (label(round + 1, MADE), VALUE),
        }
    }

    /// All five right but `wrong`, which is in `state`.
    fn one_wrong(wrong: Instance, state: State) -> [State; INSTANCES] {
        let mut states = [State::Right; INSTANCES];
        states[wrong.index()] = state;
        states
    }

    /// The label's bytes of each slot of each instance.
    type Labels = [[[u8; LABEL_LEN]; SLOTS]; INSTANCES];

    /// The bytes of each slot of each instance.
    type Values = [[[u8; 4]; SLOTS]; INSTANCES];

    /// The other slot's label and bytes in most tests: where the next round is made.
    fn scratch() -> ([u8; LABEL_LEN], [u8; 4]) {
        scratch_at(ROUND)
    }

    /// The other slot's label and bytes when the round is `round`.
    fn scratch_at(round: u64) -> ([u8; LABEL_LEN], [u8; 4]) {
        (label(round + 1, MADE + 1), [9, 9, 9, 9])
    }

    /// Every slot of the part at `ROUND`: each instance's slot for the round in its state,
    /// and each other slot holding `other`.
    fn store(states: [State; INSTANCES], other: ([u8; LABEL_LEN], [u8; 4])) -> (Labels, Values) {
        store_at(states, other, ROUND)
    }

    /// Every slot of the part when the round is `round`.
    fn store_at(
        states: [State; INSTANCES],
        other: ([u8; LABEL_LEN], [u8; 4]),
        round: u64,
    ) -> (Labels, Values) {
        let mut labels = [[[0; LABEL_LEN]; SLOTS]; INSTANCES];
        let mut values = [[[0; 4]; SLOTS]; INSTANCES];
        let for_round = Round::new(round).slot().index();
        let next = Round::new(round).slot().other().index();
        for i in 0..INSTANCES {
            (labels[i][for_round], values[i][for_round]) = stored_at(states[i], round);
            (labels[i][next], values[i][next]) = other;
        }
        (labels, values)
    }

    /// The part these labels and bytes are.
    fn part<'a>(labels: &'a Labels, values: &'a Values) -> PartView<'a> {
        let slots = core::array::from_fn(|i| {
            core::array::from_fn(|s| SlotView::new(&labels[i][s], &values[i][s]))
        });
        PartView::new(ROW, slots).unwrap()
    }

    /// What `writer` is told to copy at `ROUND`, as label and bytes, or `None` for leave.
    fn decide(states: [State; INSTANCES], writer: Instance) -> Option<([u8; LABEL_LEN], [u8; 4])> {
        decide_at(states, writer, ROUND)
    }

    /// What `writer` is told to copy when the round is `round`.
    fn decide_at(
        states: [State; INSTANCES],
        writer: Instance,
        round: u64,
    ) -> Option<([u8; LABEL_LEN], [u8; 4])> {
        let (labels, values) = store_at(states, scratch_at(round), round);
        let decision = slot_repair(&part(&labels, &values), Round::new(round), writer);
        copied_at(decision, round, &labels, &values)
    }

    /// The label and bytes a decision at `ROUND` copies from `labels` and `values`, or
    /// `None` for leave.
    fn copied(
        decision: SlotRepair,
        labels: &Labels,
        values: &Values,
    ) -> Option<([u8; LABEL_LEN], [u8; 4])> {
        copied_at(decision, ROUND, labels, values)
    }

    /// The label and bytes a decision at `round` copies, read from the slot it names in
    /// `labels` and `values`, or `None` for leave. A copy must be of the slot for the round.
    fn copied_at(
        decision: SlotRepair,
        round: u64,
        labels: &Labels,
        values: &Values,
    ) -> Option<([u8; LABEL_LEN], [u8; 4])> {
        match decision {
            SlotRepair::Leave => None,
            SlotRepair::Copy { slot, from } => {
                assert_eq!(slot, Round::new(round).slot());
                let (i, s) = (from.index(), slot.index());
                Some((labels[i][s], values[i][s]))
            }
        }
    }

    /// The first instance in `Instance::ALL` order that is not `writer`.
    fn first_other(writer: Instance) -> Instance {
        Instance::ALL.into_iter().find(|i| *i != writer).unwrap()
    }

    #[test]
    fn a_slot_copy_names_the_slot_for_the_round_and_the_first_of_the_other_four() {
        for round in ROUNDS {
            for writer in Instance::ALL {
                for state in WRONG {
                    let states = one_wrong(writer, state);
                    let (labels, values) = store_at(states, scratch_at(round), round);
                    let decision = slot_repair(&part(&labels, &values), Round::new(round), writer);
                    let expected = SlotRepair::Copy {
                        slot: Round::new(round).slot(),
                        from: first_other(writer),
                    };
                    assert_eq!(decision, expected, "{round} {writer:?} {state:?}");
                }
            }
        }
        assert_eq!(
            first_other(Instance::Side(Side::A)),
            Instance::Side(Side::B)
        );
        for writer in Instance::ALL.into_iter().skip(1) {
            assert_eq!(first_other(writer), Instance::Side(Side::A), "{writer:?}");
        }
    }

    #[test]
    fn every_decision_can_be_compared_and_copied() {
        let slot = SlotRepair::Copy {
            slot: SlotId::One,
            from: Instance::Member(Third::Two),
        };
        let fixed = FixedRepair::Copy { from: Third::One };
        let reference = ReferenceRepair::Copy { from: Third::Zero };
        let (slot_again, fixed_again, reference_again) = (slot, fixed, reference);
        assert_eq!(
            (slot, fixed, reference),
            (slot_again, fixed_again, reference_again)
        );
        assert_ne!(slot, SlotRepair::Leave);
        assert_ne!(fixed, FixedRepair::Leave);
        assert_ne!(reference, ReferenceRepair::Leave);
        assert_ne!(fixed, FixedRepair::Copy { from: Third::Two });
        assert_ne!(reference, ReferenceRepair::Copy { from: Third::One });
    }

    #[test]
    fn with_all_five_right_nobody_copies() {
        for writer in Instance::ALL {
            assert_eq!(
                decide([State::Right; INSTANCES], writer),
                None,
                "{writer:?}"
            );
        }
    }

    #[test]
    fn with_one_instance_wrong_its_writer_copies_the_others_and_no_other_writer_does() {
        for wrong in Instance::ALL {
            for state in WRONG {
                let states = one_wrong(wrong, state);
                for writer in Instance::ALL {
                    let expected = (writer == wrong).then(|| stored(State::Right));
                    assert_eq!(
                        decide(states, writer),
                        expected,
                        "{wrong:?} {state:?} {writer:?}"
                    );
                }
            }
        }
    }

    /// Every state a slot for the round can be in, in the tries.
    const STATES: [State; 8] = [
        State::Right,
        State::ByteChanged,
        State::OtherRound,
        State::OtherPeriod,
        State::Empty,
        State::NoLabel,
        State::RoundBefore,
        State::RoundAfter,
    ];

    /// Fewer states, for the test of the other slot, which tries many contents there for
    /// each way: right, a changed byte, a label that does not decode, and the round after.
    const SOME_STATES: [State; 4] = [
        State::Right,
        State::ByteChanged,
        State::NoLabel,
        State::RoundAfter,
    ];

    /// How many ways the five slots for the round can be, each in one of `list`.
    fn ways(list: &[State]) -> usize {
        list.len().pow(u32::try_from(INSTANCES).unwrap())
    }

    /// The states of the five slots for the round that the number `n` names, one digit in
    /// base `list.len()` for each instance.
    fn states_of(list: &[State], n: usize) -> [State; INSTANCES] {
        core::array::from_fn(|i| list[n / list.len().pow(u32::try_from(i).unwrap()) % list.len()])
    }

    /// Step 2's rule written a second time, on the states rather than on the bytes. The
    /// writer copies when the other four are each labelled for the round, are all in one
    /// state, and its own is in another. It copies that state's label and bytes.
    fn rule(
        states: [State; INSTANCES],
        writer: Instance,
        round: u64,
    ) -> Option<([u8; LABEL_LEN], [u8; 4])> {
        let mut others = [State::Right; INSTANCES - 1];
        let mut n = 0;
        for (i, state) in states.iter().enumerate() {
            if i != writer.index() {
                others[n] = *state;
                n += 1;
            }
        }
        assert_eq!(n, INSTANCES - 1);
        let all_labelled_and_alike = others
            .iter()
            .all(|s| LABELLED.contains(s) && *s == others[0]);
        let own_differs = states[writer.index()] != others[0];
        (all_labelled_and_alike && own_differs).then(|| stored_at(others[0], round))
    }

    #[test]
    fn step_2_agrees_with_the_rule_for_every_writer_and_every_way_the_five_slots_can_be() {
        for round in ROUNDS {
            let mut copies = 0;
            for n in 0..ways(&STATES) {
                let states = states_of(&STATES, n);
                for writer in Instance::ALL {
                    let expected = rule(states, writer, round);
                    let got = decide_at(states, writer, round);
                    assert_eq!(got, expected, "{round} {states:?} {writer:?}");
                    copies += usize::from(expected.is_some());
                }
            }
            // For each writer: each labelled state held by all the others, with every other
            // state in the writer's own.
            assert_eq!(
                copies,
                INSTANCES * LABELLED.len() * (STATES.len() - 1),
                "{round}"
            );
        }
    }

    #[test]
    fn when_the_four_others_agree_but_are_labelled_for_another_round_nobody_copies() {
        let unlabelled = STATES.into_iter().filter(|state| !LABELLED.contains(state));
        for state in unlabelled {
            for writer in Instance::ALL {
                let mut states = [state; INSTANCES];
                for own in STATES {
                    states[writer.index()] = own;
                    for each in Instance::ALL {
                        assert_eq!(
                            decide(states, each),
                            None,
                            "{state:?} {writer:?} {own:?} {each:?}"
                        );
                    }
                }
            }
        }
    }

    /// What the other slot may hold in the tries: the next round being made, the right
    /// value of the slot for the round, the right value labelled for the next round,
    /// never written, and bytes that are no label and no value.
    fn others_slots() -> [([u8; LABEL_LEN], [u8; 4]); 5] {
        [
            scratch(),
            stored(State::Right),
            (label(ROUND + 1, MADE), VALUE),
            (Label::Empty.encode(), [0; 4]),
            ([0xA5; LABEL_LEN], [0xA5; 4]),
        ]
    }

    #[test]
    fn step_2_never_reads_the_other_slot_so_its_bytes_change_no_decision() {
        let next = Round::new(ROUND).slot().other().index();
        for n in 0..ways(&SOME_STATES) {
            let states = states_of(&SOME_STATES, n);
            for writer in Instance::ALL {
                let expected = decide(states, writer);
                for other in others_slots() {
                    // The same in every instance's other slot.
                    let (labels, values) = store(states, other);
                    let view = part(&labels, &values);
                    let decision = slot_repair(&view, Round::new(ROUND), writer);
                    let got = copied(decision, &labels, &values);
                    assert_eq!(got, expected, "{states:?} {writer:?} {other:?}");
                    // And in one instance's alone.
                    for odd in Instance::ALL {
                        let (mut labels, mut values) = store(states, scratch());
                        (labels[odd.index()][next], values[odd.index()][next]) = other;
                        let view = part(&labels, &values);
                        let decision = slot_repair(&view, Round::new(ROUND), writer);
                        let got = copied(decision, &labels, &values);
                        assert_eq!(got, expected, "{states:?} {writer:?} {other:?} {odd:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn with_two_instances_wrong_nobody_copies() {
        for first in Instance::ALL {
            for second in Instance::ALL.into_iter().filter(|second| *second != first) {
                for first_state in WRONG {
                    for second_state in WRONG {
                        let mut states = one_wrong(first, first_state);
                        states[second.index()] = second_state;
                        for writer in Instance::ALL {
                            assert_eq!(
                                decide(states, writer),
                                None,
                                "{first:?} {first_state:?} {second:?} {second_state:?} {writer:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// A fixed thing's id in these tests.
    const FIXED: FixedId = FixedId::of::<5>();

    /// The right bytes of a fixed thing, and two wrong ones of its length: the last byte
    /// changed, and the first. A thing and its references are one length where they lie,
    /// which whoever holds them keeps, so every wrong one here has that length.
    const RIGHT: &[u8] = &[7, 7, 7, 7];
    const CHANGED: &[u8] = &[7, 7, 7, 0];
    const FIRST_CHANGED: &[u8] = &[0, 7, 7, 7];

    /// The bytes step 3 is told to copy, the reference of the member the decision names,
    /// or `None` for leave.
    fn fixed_copied(decision: FixedRepair, references: [&[u8]; MEMBERS]) -> Option<&[u8]> {
        match decision {
            FixedRepair::Leave => None,
            FixedRepair::Copy { from } => Some(references[from.index()]),
        }
    }

    /// The decision of step 3 for this thing and these references.
    fn step_3<'a>(thing: &'a [u8], references: [&'a [u8]; MEMBERS]) -> Option<&'a [u8]> {
        fixed_copied(
            fixed_repair(&FixedView::new(FIXED, &Bytes::new(thing, references))),
            references,
        )
    }

    #[test]
    fn step_3_names_the_first_member_whose_reference_two_or_more_hold() {
        let held = Bytes::new(CHANGED, [RIGHT; MEMBERS]);
        let alike = FixedView::new(FIXED, &held);
        assert_eq!(
            fixed_repair(&alike),
            FixedRepair::Copy { from: Third::Zero }
        );
        for odd in Third::ALL {
            let mut references = [RIGHT; MEMBERS];
            references[odd.index()] = CHANGED;
            let first = Third::ALL.into_iter().find(|m| *m != odd).unwrap();
            for thing in [CHANGED, FIRST_CHANGED] {
                let held = Bytes::new(thing, references);
                let view = FixedView::new(FIXED, &held);
                let expected = FixedRepair::Copy { from: first };
                assert_eq!(fixed_repair(&view), expected, "{odd:?} {thing:?}");
            }
        }
    }

    #[test]
    fn the_thing_wrong_it_is_copied_back_from_the_references() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            assert_eq!(step_3(wrong, [RIGHT; MEMBERS]), Some(RIGHT), "{wrong:?}");
        }
    }

    #[test]
    fn the_thing_and_one_reference_wrong_alike_the_thing_is_still_copied_back() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            for odd in Third::ALL {
                let mut references = [RIGHT; MEMBERS];
                references[odd.index()] = wrong;
                assert_eq!(step_3(wrong, references), Some(RIGHT), "{odd:?}");
            }
        }
    }

    /// All zero, at the right length.
    const ZERO: &[u8] = &[0, 0, 0, 0];

    /// The byte strings a thing and each of its references can be, in the tries: four of
    /// one length.
    const STRINGS: [&[u8]; 4] = [RIGHT, CHANGED, FIRST_CHANGED, ZERO];

    /// "Two or more" of the members' references: more than half of them.
    const TWO_OR_MORE: usize = MEMBERS / 2 + 1;

    /// The thing and its references that the number `n` names, one digit in base
    /// `STRINGS.len()` for each: the thing, then each member's reference in member order.
    fn fixed_of(n: usize) -> (&'static [u8], [&'static [u8]; MEMBERS]) {
        let digit = |place: usize| {
            STRINGS[n / STRINGS.len().pow(u32::try_from(place).unwrap()) % STRINGS.len()]
        };
        (digit(0), core::array::from_fn(|member| digit(1 + member)))
    }

    /// How many ways the thing and its references can each be one of `STRINGS`.
    fn fixed_ways() -> usize {
        STRINGS.len().pow(u32::try_from(1 + MEMBERS).unwrap())
    }

    /// Step 3's rule written a second time: the bytes held by two or more references,
    /// when there are such bytes and the thing is not them.
    fn rule_3(thing: &[u8], references: [&'static [u8]; MEMBERS]) -> Option<&'static [u8]> {
        for candidate in STRINGS {
            let holders = references.iter().filter(|r| **r == candidate).count();
            if holders >= TWO_OR_MORE && thing != candidate {
                return Some(candidate);
            }
        }
        None
    }

    #[test]
    fn step_3_agrees_with_the_rule_for_every_way_the_thing_and_its_references_can_be() {
        let strings = STRINGS.len();
        let mut copies = 0;
        for n in 0..fixed_ways() {
            let (thing, references) = fixed_of(n);
            let expected = rule_3(thing, references);
            assert_eq!(step_3(thing, references), expected, "{n}");
            copies += usize::from(expected.is_some());
        }
        // All the references alike: each string, with a thing that differs from it. Two
        // alike and one odd: each string for the two, each place for the odd one, each
        // other string for it, and a thing that differs from the two.
        let all_alike = strings * (strings - 1);
        let one_odd = strings * MEMBERS * (strings - 1) * (strings - 1);
        assert_eq!(copies, all_alike + one_odd);
    }

    #[test]
    fn one_reference_wrong_the_thing_is_left_alone() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            for odd in Third::ALL {
                let mut references = [RIGHT; MEMBERS];
                references[odd.index()] = wrong;
                assert_eq!(step_3(RIGHT, references), None, "{odd:?}");
            }
        }
    }

    /// An observer's page table's id in these tests; its code is `FIXED`.
    const TABLE: FixedId = FixedId::of::<6>();

    /// Whether the observer is entered with this code and page table, each with the
    /// references given.
    fn entered(code: (&[u8], [&[u8]; MEMBERS]), table: (&[u8], [&[u8]; MEMBERS])) -> bool {
        let code_bytes = Bytes::new(code.0, code.1);
        let code = FixedView::new(FIXED, &code_bytes);
        let table_bytes = Bytes::new(table.0, table.1);
        let table = FixedView::new(TABLE, &table_bytes);
        match may_enter(&code, &table) {
            MayEnter::Yes => true,
            MayEnter::No => false,
        }
    }

    #[test]
    fn an_observer_is_entered_when_its_code_and_page_table_are_right() {
        let right = (RIGHT, [RIGHT; MEMBERS]);
        assert!(entered(right, right));
        // Still right with one reference of either wrong: two or more agree with it.
        for odd in Third::ALL {
            let mut references = [RIGHT; MEMBERS];
            references[odd.index()] = CHANGED;
            assert!(entered((RIGHT, references), right), "{odd:?}");
            assert!(entered(right, (RIGHT, references)), "{odd:?}");
        }
    }

    #[test]
    fn an_observer_is_not_entered_when_its_code_or_page_table_differs_from_two_references() {
        let right = (RIGHT, [RIGHT; MEMBERS]);
        for wrong in [CHANGED, FIRST_CHANGED] {
            // The thing itself differs from all three.
            assert!(!entered((wrong, [RIGHT; MEMBERS]), right), "{wrong:?}");
            assert!(!entered(right, (wrong, [RIGHT; MEMBERS])), "{wrong:?}");
            // The thing agrees with one reference, and differs from the other two.
            for odd in Third::ALL {
                let mut references = [RIGHT; MEMBERS];
                references[odd.index()] = wrong;
                assert!(!entered((wrong, references), right), "{wrong:?} {odd:?}");
                assert!(!entered(right, (wrong, references)), "{wrong:?} {odd:?}");
            }
        }
    }

    #[test]
    fn an_observer_is_not_entered_when_no_two_references_agree() {
        let right = (RIGHT, [RIGHT; MEMBERS]);
        let none_agree = [RIGHT, CHANGED, FIRST_CHANGED];
        for thing in STRINGS {
            assert!(!entered((thing, none_agree), right), "{thing:?}");
            assert!(!entered(right, (thing, none_agree)), "{thing:?}");
        }
    }

    /// Entering's rule written a second time: a thing is good when two or more of its
    /// references hold its bytes, and the observer is entered when both are good.
    fn rule_enter(code: (&[u8], [&[u8]; MEMBERS]), table: (&[u8], [&[u8]; MEMBERS])) -> bool {
        let good = |(thing, references): (&[u8], [&[u8]; MEMBERS])| {
            references.iter().filter(|r| **r == thing).count() >= TWO_OR_MORE
        };
        good(code) && good(table)
    }

    #[test]
    fn entering_agrees_with_the_rule_for_every_way_the_code_and_page_table_can_be() {
        let strings = STRINGS.len();
        let mut enters = 0;
        for c in 0..fixed_ways() {
            for t in 0..fixed_ways() {
                let (code, table) = (fixed_of(c), fixed_of(t));
                let expected = rule_enter(code, table);
                assert_eq!(entered(code, table), expected, "{c} {t}");
                enters += usize::from(expected);
            }
        }
        // A thing is good with all its references alike and its own bytes theirs, one way
        // for each string; or with two alike and one odd, each string for the two and the
        // thing, each place for the odd one, and each other string for it.
        let good = strings + strings * MEMBERS * (strings - 1);
        assert_eq!(enters, good * good);
    }

    /// The bytes `member` is told to set its reference to, or `None` for leave.
    fn reset(
        member: Third,
        thing: &'static [u8],
        references: [&'static [u8]; MEMBERS],
    ) -> Option<&'static [u8]> {
        let held = Bytes::new(thing, references);
        let view = FixedView::new(FIXED, &held);
        match reference_repair(member, &view) {
            ReferenceRepair::Leave => None,
            ReferenceRepair::Copy { from } => Some(references[from.index()]),
        }
    }

    #[test]
    fn a_reference_is_set_from_the_first_of_the_other_two_members() {
        for odd in Third::ALL {
            let mut references = [RIGHT; MEMBERS];
            references[odd.index()] = CHANGED;
            let held = Bytes::new(RIGHT, references);
            let view = FixedView::new(FIXED, &held);
            let first = Third::ALL.into_iter().find(|m| *m != odd).unwrap();
            let expected = ReferenceRepair::Copy { from: first };
            assert_eq!(reference_repair(odd, &view), expected, "{odd:?}");
        }
        let firsts = Third::ALL.map(|member| Third::ALL.into_iter().find(|m| *m != member));
        assert_eq!(
            firsts,
            [Some(Third::One), Some(Third::Zero), Some(Third::Zero)]
        );
    }

    #[test]
    fn one_reference_wrong_its_member_resets_it_and_no_other_member_does() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            for odd in Third::ALL {
                let mut references = [RIGHT; MEMBERS];
                references[odd.index()] = wrong;
                for member in Third::ALL {
                    let expected = (member == odd).then_some(RIGHT);
                    assert_eq!(
                        reset(member, RIGHT, references),
                        expected,
                        "{odd:?} {member:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_thing_and_one_reference_wrong_alike_that_reference_is_reset() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            for odd in Third::ALL {
                let mut references = [RIGHT; MEMBERS];
                references[odd.index()] = wrong;
                for member in Third::ALL {
                    let expected = (member == odd).then_some(RIGHT);
                    assert_eq!(
                        reset(member, wrong, references),
                        expected,
                        "{odd:?} {member:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn all_three_references_alike_no_member_resets_its_own() {
        for reference in STRINGS {
            for thing in STRINGS {
                for member in Third::ALL {
                    assert_eq!(
                        reset(member, thing, [reference; MEMBERS]),
                        None,
                        "{member:?}"
                    );
                }
            }
        }
    }

    /// The reference rule written a second time: the member's reference is set when the
    /// other two hold the same bytes and its own holds others. It is set to theirs.
    fn rule_reference(
        member: Third,
        references: [&'static [u8]; MEMBERS],
    ) -> Option<&'static [u8]> {
        let own = references[member.index()];
        let mut others = Third::ALL
            .into_iter()
            .filter(|other| *other != member)
            .map(|other| references[other.index()]);
        let (a, b) = (others.next().unwrap(), others.next().unwrap());
        assert_eq!(others.next(), None);
        (a == b && own != a).then_some(a)
    }

    #[test]
    fn the_reference_rule_holds_for_every_member_and_every_way_the_thing_and_references_can_be() {
        let strings = STRINGS.len();
        let mut resets = 0;
        for n in 0..fixed_ways() {
            let (thing, references) = fixed_of(n);
            for member in Third::ALL {
                let expected = rule_reference(member, references);
                assert_eq!(reset(member, thing, references), expected, "{n} {member:?}");
                resets += usize::from(expected.is_some());
            }
        }
        // Two alike and one odd: each place for the odd one, each string for the two, each
        // other string for the odd one, and any thing; only the odd member resets.
        assert_eq!(resets, MEMBERS * strings * (strings - 1) * strings);
    }

    /// Two faults, outside "One fault at a time": two references wrong alike, and the third
    /// and the thing right. The rules as written follow the two that agree. Step 3 copies
    /// their wrong bytes over the right thing, the one right reference is set to the wrong
    /// bytes too, and the observer, refused before step 3, is entered after it.
    #[test]
    fn two_references_wrong_alike_the_rules_as_written_follow_the_two() {
        for wrong in [CHANGED, FIRST_CHANGED] {
            for right_one in Third::ALL {
                let mut references = [wrong; MEMBERS];
                references[right_one.index()] = RIGHT;
                assert_eq!(step_3(RIGHT, references), Some(wrong));
                for member in Third::ALL {
                    let expected = (member == right_one).then_some(wrong);
                    assert_eq!(reset(member, RIGHT, references), expected, "{member:?}");
                }
                let table = (RIGHT, [RIGHT; MEMBERS]);
                assert!(!entered((RIGHT, references), table));
                assert!(entered((wrong, references), table));
            }
        }
    }
}
