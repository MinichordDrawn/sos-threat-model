//! How the rules see stored things: a slot as its label's bytes and its value's bytes, a
//! row of the part table, a part with all its slots, and a piece of code or a page table
//! with each member's reference of it. `design.md`, "The types" and "The checks";
//! `protocol.md`, "Everything that is stored", "Slots and labels" and "One period".
//!
//! The simulator and the kernel each keep memory their own way and cut it by the same
//! table. Parts have different sizes and there is no heap, so a rule that goes through each
//! part in table order is handed byte slices and a row that knows what to do with them.
//! Stored bytes are compared as bytes, and become a typed value only inside a row, through
//! the part's own `decode`. What holds:
//!
//! - A label's bytes that do not decode name no round and are the same as nothing, the
//!   slot itself included.
//! - In a row's two functions, bytes of the wrong length, or that do not decode, are never
//!   a value, may follow nothing and may be followed by nothing.
//! - A slot's value bytes are compared without decoding, as the looks and the repair
//!   compare them. Two slots under one good label whose value bytes are equal are the same
//!   even when those bytes are no value, the pattern among them. Whether they are a value
//!   is the row's question, asked apart.
//! - Bytes of different lengths are never equal, in any comparison here.
//! - A piece of code or a page table is never handed over as bytes: the rules ask whether
//!   two copies of it are equal, through [`Compare`], and are answered.
//!
//! None of these types is `PartialEq`, so the comparisons below are the only ones there
//! are: that removes a second, looser way to call two slots the same.

use sos_types::{
    FixedId, Instance, Label, Part, PartId, Round, SlotId, StepId, Third, Tick, INSTANCES,
    LABEL_LEN, MEMBERS, SLOTS,
};

/// A slot as the rules see it: its label's bytes and its value's bytes, as stored.
#[derive(Clone, Copy, Debug)]
pub struct SlotView<'a> {
    label: &'a [u8; LABEL_LEN],
    bytes: &'a [u8],
}

impl<'a> SlotView<'a> {
    /// The slot whose label's bytes are `label` and whose value's bytes are `bytes`.
    pub const fn new(label: &'a [u8; LABEL_LEN], bytes: &'a [u8]) -> SlotView<'a> {
        SlotView { label, bytes }
    }

    /// The label's bytes, as stored.
    pub const fn label_bytes(&self) -> &'a [u8; LABEL_LEN] {
        self.label
    }

    /// The value's bytes, as stored.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Whether `other` is the same slot as this one, label and bytes. Compared as bytes,
    /// and a label that does not decode is the same as nothing, itself included. Bytes of
    /// another length are never the same. The value bytes are not decoded: equal bytes
    /// that are no value are still the same.
    pub fn same(&self, other: &SlotView<'_>) -> bool {
        self.label().is_some() && self.label == other.label && self.bytes == other.bytes
    }

    /// The label, decoded, or `None` if its bytes are not exactly one label's form.
    pub fn label(&self) -> Option<Label> {
        Label::decode(self.label)
    }

    /// Whether the label names `round`, whatever period it names: "labelled for the round".
    /// `Empty`, and bytes that are no label, name no round.
    pub fn names_round(&self, round: Round) -> bool {
        self.label().is_some_and(|label| label.names(round))
    }

    /// Whether the label names `round` and the period `made`: "labelled for round `r + 1`
    /// and this period". `Empty`, and bytes that are no label, name neither.
    pub fn names_round_and_period(&self, round: Round, made: Tick) -> bool {
        self.label() == Some(Label::For { round, made })
    }
}

/// A row of the part table: what the rules know of one part without knowing its type.
///
/// Plain data, so a table of rows can be a `static`: its two functions are plain function
/// pointers, made for the part by [`PartRow::of`], with no closure and no trait object. Its
/// fields are private and `of` is the only way to make one, which removes any row whose
/// size, boot bytes or functions are not its part's.
#[derive(Clone, Copy, Debug)]
pub struct PartRow {
    part: PartId,
    step: StepId,
    size: usize,
    start: &'static [u8],
    is_value: fn(&[u8]) -> bool,
    allowed: fn(&[u8], &[u8]) -> bool,
}

impl PartRow {
    /// The row of part `P`, whose size is `N` bytes.
    pub const fn of<P: Part<N>, const N: usize>() -> PartRow {
        PartRow {
            part: P::ID,
            step: P::ID.step(),
            size: N,
            start: const { &P::START },
            is_value: is_value::<P, N>,
            allowed: allowed::<P, N>,
        }
    }

    /// The part this row is.
    pub const fn part(&self) -> PartId {
        self.part
    }

    /// The step that makes this part: the one with the part's index.
    pub const fn step(&self) -> StepId {
        self.step
    }

    /// The part's size in bytes.
    pub const fn size(&self) -> usize {
        self.size
    }

    /// The part's bytes at boot.
    pub const fn start(&self) -> &'static [u8] {
        self.start
    }

    /// Whether `bytes` are a value of the part: they are its size, and `decode` gives one.
    pub fn is_value(&self, bytes: &[u8]) -> bool {
        (self.is_value)(bytes)
    }

    /// Whether the value `after` may follow the value `before`: both are values, and the
    /// part's rule allows it. Bytes that are not a value may follow nothing and be
    /// followed by nothing.
    pub fn allowed(&self, before: &[u8], after: &[u8]) -> bool {
        (self.allowed)(before, after)
    }
}

/// Whether two of a fixed thing's copies are equal: the thing and a member's reference of
/// it, or two members' references. Asked of whoever holds them, which compares them where
/// they lie: a piece of code or a page table on the machine is its whole run of pages, and
/// the rules are never handed its bytes. Every answer is of one comparison of two whole
/// copies, which hold one length.
pub trait Compare {
    /// Whether the thing equals `member`'s reference of it, byte for byte.
    fn thing_equals(&self, member: Third) -> bool;

    /// Whether member `a`'s reference equals member `b`'s, byte for byte.
    fn references_equal(&self, a: Third, b: Third) -> bool;
}

/// A fixed thing as the rules see it: a piece of code or a page table, and each member's
/// reference of it, which the rules ask whether two are equal and are answered.
#[derive(Clone, Copy)]
pub struct FixedView<'a> {
    id: FixedId,
    held: &'a dyn Compare,
}

impl core::fmt::Debug for FixedView<'_> {
    /// Says which thing it is, and not what it holds, which only a comparison asks.
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("FixedView").field("id", &self.id).finish()
    }
}

impl<'a> FixedView<'a> {
    /// The thing `id`, which `held` compares with its references and they with each other.
    /// That the thing and every reference have one length is `held`'s to hold, where they
    /// lie: copies of two lengths are never equal.
    pub const fn new(id: FixedId, held: &'a dyn Compare) -> FixedView<'a> {
        FixedView { id, held }
    }

    /// Which piece of code or page table this is.
    pub const fn id(&self) -> FixedId {
        self.id
    }

    /// Whether the thing equals `member`'s reference, byte for byte: one comparison.
    pub fn equals_reference(&self, member: Third) -> bool {
        self.held.thing_equals(member)
    }

    /// Whether member `a`'s reference equals member `b`'s, byte for byte: one comparison.
    pub fn references_equal(&self, a: Third, b: Third) -> bool {
        self.held.references_equal(a, b)
    }

    /// The first member, in the order of [`Third::ALL`], whose reference holds the bytes
    /// that more than half of the references agree on, which repair copies from: "when two
    /// or more of the three agree". `None` when no such bytes exist. A decision to copy
    /// names this member, so its caller copies from where the reference lies.
    ///
    /// "More than half" is taken from [`MEMBERS`]: the references that agree outnumber the
    /// rest. No two sets of bytes can both do that, so the answer is one or none. While the
    /// count of members is odd, as it is at three, "more than half" and "at least half" are
    /// the same, and no test at that count can tell them apart. The code means the first,
    /// strictly more: with an even count, half agreeing would not be enough.
    pub fn agreeing(&self) -> Option<Third> {
        first_agreeing(|a, b| self.references_equal(a, b))
    }
}

/// A fixed thing and its references as bytes the tests hold, compared as bytes: bytes of
/// two lengths are never equal. Built for the tests alone.
#[cfg(test)]
pub(crate) struct Bytes<'a> {
    thing: &'a [u8],
    references: [&'a [u8]; MEMBERS],
}

#[cfg(test)]
impl<'a> Bytes<'a> {
    /// The thing's bytes and each member's reference's, in member order.
    pub(crate) const fn new(thing: &'a [u8], references: [&'a [u8]; MEMBERS]) -> Bytes<'a> {
        Bytes { thing, references }
    }
}

#[cfg(test)]
impl Compare for Bytes<'_> {
    fn thing_equals(&self, member: Third) -> bool {
        *member.pick(&self.references) == self.thing
    }

    fn references_equal(&self, a: Third, b: Third) -> bool {
        a.pick(&self.references) == b.pick(&self.references)
    }
}

/// The first member, in the order of [`Third::ALL`], whose reference more than half of the
/// references hold, by `equal`, which says whether two members' references are equal: each
/// call is one comparison of two whole references.
///
/// A candidate counts its own reference without comparing it, and is compared only with the
/// members after it: a member before it that held its bytes would have been found first,
/// with this same count. The count stops as soon as more than half agree. So no reference
/// is compared with itself, no two are compared twice, and the answer is the one a count of
/// every reference against every other gives. At three members that is one comparison where
/// the first two agree, two where the first agrees with the third alone, and three
/// otherwise, where counting every reference against all three took up to nine.
fn first_agreeing(mut equal: impl FnMut(Third, Third) -> bool) -> Option<Third> {
    Third::ALL
        .into_iter()
        .enumerate()
        .find_map(|(at, candidate)| {
            let mut agree: usize = 1;
            for other in Third::ALL.into_iter().skip(at.saturating_add(1)) {
                if more_than_half(agree) {
                    break;
                }
                if equal(candidate, other) {
                    // Never saturates: at most every member agrees.
                    agree = agree.saturating_add(1);
                }
            }
            more_than_half(agree).then_some(candidate)
        })
}

/// Whether `agree` references of [`MEMBERS`] are more than half of them: they outnumber the
/// rest.
fn more_than_half(agree: usize) -> bool {
    MEMBERS.checked_sub(agree).is_some_and(|rest| agree > rest)
}

/// A part as the rules see it: its row of the part table, and both slots of each of its
/// instances.
#[derive(Clone, Copy, Debug)]
pub struct PartView<'a> {
    row: PartRow,
    slots: [[SlotView<'a>; SLOTS]; INSTANCES],
}

impl<'a> PartView<'a> {
    /// The part of `row`, whose slots are `slots`: one pair for each instance, in the
    /// order of [`Instance::ALL`], each pair in the order of [`SlotId::ALL`]. `None` if any
    /// slot's bytes are not the row's size: memory cut wrongly is refused here, once, so no
    /// rule ever holds a slot of the wrong size for its part.
    pub fn new(row: PartRow, slots: [[SlotView<'a>; SLOTS]; INSTANCES]) -> Option<PartView<'a>> {
        slots
            .iter()
            .flatten()
            .all(|slot| slot.bytes().len() == row.size())
            .then_some(PartView { row, slots })
    }

    /// The part's row of the part table.
    pub const fn row(&self) -> PartRow {
        self.row
    }

    /// Slot `slot` of `instance`, picked by instance and then by slot, so there is no
    /// index that could miss.
    pub const fn slot(&self, instance: Instance, slot: SlotId) -> SlotView<'a> {
        *slot.pick(instance.pick(&self.slots))
    }
}

/// The value of part `P` these bytes are, or `None` if they are not `N` bytes or do not
/// decode. The one place a row's bytes become a typed value.
fn decode<P: Part<N>, const N: usize>(bytes: &[u8]) -> Option<P> {
    let bytes: &[u8; N] = bytes.try_into().ok()?;
    P::decode(bytes)
}

/// Whether these bytes are a value of part `P`. A row holds this for its part.
fn is_value<P: Part<N>, const N: usize>(bytes: &[u8]) -> bool {
    decode::<P, N>(bytes).is_some()
}

/// Whether `after` may follow `before` as values of part `P`. A row holds this for its
/// part.
fn allowed<P: Part<N>, const N: usize>(before: &[u8], after: &[u8]) -> bool {
    match (decode::<P, N>(before), decode::<P, N>(after)) {
        (Some(before), Some(after)) => P::allowed(&before, &after),
        _ => false,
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
    use sos_types::{
        is_pattern, FixedId, Instance, Label, Part, PartId, Round, SlotId, StepId, Third, Tick,
        INSTANCES, LABEL_LEN, MEMBERS, PATTERN, SLOTS,
    };

    /// The label for `round`, made in period `made`, as stored.
    fn label(round: u64, made: u64) -> [u8; LABEL_LEN] {
        Label::For {
            round: Round::new(round),
            made: Tick::new(made),
        }
        .encode()
    }

    #[test]
    fn a_slot_view_gives_back_the_bytes_it_was_given() {
        let label = label(4, 9);
        let bytes = [1, 2, 3];
        let view = SlotView::new(&label, &bytes);
        assert_eq!(view.label_bytes(), &label);
        assert_eq!(view.bytes(), &[1, 2, 3]);
    }

    #[test]
    fn a_slot_is_the_same_as_one_with_equal_label_and_bytes() {
        let (label_a, label_b) = (label(4, 9), label(4, 9));
        let (bytes_a, bytes_b) = ([1, 2, 3], [1, 2, 3]);
        let a = SlotView::new(&label_a, &bytes_a);
        let b = SlotView::new(&label_b, &bytes_b);
        assert!(a.same(&b));
        assert!(b.same(&a));
        assert!(a.same(&a));
        let empty = Label::Empty.encode();
        let zero = [0; 3];
        let never_written = SlotView::new(&empty, &zero);
        assert!(never_written.same(&SlotView::new(&empty, &[0; 3])));
    }

    #[test]
    fn slots_whose_labels_alone_differ_are_not_the_same() {
        let bytes = [1, 2, 3];
        let labels = [label(4, 9), label(5, 9), label(4, 8), Label::Empty.encode()];
        for (i, a) in labels.iter().enumerate() {
            for (j, b) in labels.iter().enumerate() {
                let same = SlotView::new(a, &bytes).same(&SlotView::new(b, &bytes));
                assert_eq!(same, i == j, "labels {i} and {j}");
            }
        }
    }

    #[test]
    fn slots_whose_bytes_alone_differ_are_not_the_same() {
        let label = label(4, 9);
        let a = [1, 2, 3];
        for b in [[0, 2, 3], [1, 0, 3], [1, 2, 0], [0xA5; 3], [0; 3]] {
            assert!(!SlotView::new(&label, &a).same(&SlotView::new(&label, &b)));
            assert!(!SlotView::new(&label, &b).same(&SlotView::new(&label, &a)));
        }
    }

    #[test]
    fn slots_whose_bytes_alone_differ_in_length_are_never_the_same() {
        let label = label(4, 9);
        let three: &[u8] = &[1, 2, 3];
        let others: [&[u8]; 3] = [&[1, 2], &[1, 2, 3, 0], &[]];
        for other in others {
            assert!(!SlotView::new(&label, three).same(&SlotView::new(&label, other)));
            assert!(!SlotView::new(&label, other).same(&SlotView::new(&label, three)));
        }
    }

    /// Label bytes that are no label's form: the pattern, all `0xFF`, an `Empty` tag with
    /// a body, and a tag that is neither kind.
    fn not_labels() -> [[u8; LABEL_LEN]; 4] {
        let mut empty_with_a_body = [0; LABEL_LEN];
        empty_with_a_body[LABEL_LEN - 1] = 1;
        let mut other_tag = label(4, 9);
        other_tag[0] = 0x3D;
        [
            [0xA5; LABEL_LEN],
            [0xFF; LABEL_LEN],
            empty_with_a_body,
            other_tag,
        ]
    }

    #[test]
    fn a_slot_whose_label_does_not_decode_is_never_the_same_even_as_itself() {
        let bytes = [1, 2, 3];
        for bad in not_labels() {
            let copy = bad;
            let slot = SlotView::new(&bad, &bytes);
            assert!(!slot.same(&slot));
            assert!(!slot.same(&SlotView::new(&copy, &bytes)));
        }
    }

    /// The looks and repair compare a slot's value bytes without decoding them, as the page
    /// asks, so bytes that are no value are still the same as bytes equal to them.
    #[test]
    fn two_slots_under_one_good_label_whose_bytes_are_the_pattern_are_the_same() {
        let label = label(4, 9);
        let (a, b) = ([PATTERN; 3], [PATTERN; 3]);
        assert!(SlotView::new(&label, &a).same(&SlotView::new(&label, &b)));
    }

    #[test]
    fn a_slot_gives_its_label_decoded_or_nothing() {
        let bytes = [1, 2, 3];
        let for_round = label(4, 9);
        assert_eq!(
            SlotView::new(&for_round, &bytes).label(),
            Some(Label::For {
                round: Round::new(4),
                made: Tick::new(9),
            })
        );
        let empty = Label::Empty.encode();
        assert_eq!(SlotView::new(&empty, &bytes).label(), Some(Label::Empty));
        for bad in not_labels() {
            assert_eq!(SlotView::new(&bad, &bytes).label(), None);
        }
    }

    #[test]
    fn a_label_for_the_round_names_it_whatever_period_it_names() {
        let bytes = [1, 2, 3];
        for made in [0, 1, 9, u64::MAX] {
            let label = label(4, made);
            assert!(SlotView::new(&label, &bytes).names_round(Round::new(4)));
        }
        let boot = label(0, 0);
        assert!(SlotView::new(&boot, &bytes).names_round(Round::ZERO));
    }

    #[test]
    fn a_label_for_another_round_does_not_name_the_round() {
        let bytes = [1, 2, 3];
        for other in [0, 3, 5, 6, u64::MAX] {
            let label = label(other, 9);
            assert!(!SlotView::new(&label, &bytes).names_round(Round::new(4)));
        }
    }

    #[test]
    fn an_empty_label_names_no_round() {
        let empty = Label::Empty.encode();
        for round in [0, 1, 4, u64::MAX] {
            assert!(!SlotView::new(&empty, &[0; 3]).names_round(Round::new(round)));
        }
    }

    #[test]
    fn a_label_that_does_not_decode_names_no_round() {
        let bytes = [1, 2, 3];
        for bad in not_labels() {
            for round in [0, 4, 0xA5A5_A5A5_A5A5_A5A5, u64::MAX] {
                assert!(!SlotView::new(&bad, &bytes).names_round(Round::new(round)));
            }
        }
    }

    #[test]
    fn a_label_for_the_round_and_period_names_both() {
        let bytes = [1, 2, 3];
        for (round, made) in [(0, 0), (4, 9), (u64::MAX, u64::MAX)] {
            let label = label(round, made);
            let slot = SlotView::new(&label, &bytes);
            assert!(slot.names_round_and_period(Round::new(round), Tick::new(made)));
        }
    }

    #[test]
    fn a_label_for_the_round_in_another_period_does_not_name_both() {
        let bytes = [1, 2, 3];
        for made in [0, 8, 10, u64::MAX] {
            let label = label(4, made);
            let slot = SlotView::new(&label, &bytes);
            assert!(!slot.names_round_and_period(Round::new(4), Tick::new(9)));
        }
    }

    #[test]
    fn a_label_for_another_round_in_the_period_does_not_name_both() {
        let bytes = [1, 2, 3];
        for round in [0, 3, 5, u64::MAX] {
            let label = label(round, 9);
            let slot = SlotView::new(&label, &bytes);
            assert!(!slot.names_round_and_period(Round::new(4), Tick::new(9)));
        }
    }

    #[test]
    fn an_empty_label_or_one_that_does_not_decode_names_no_round_and_period() {
        let empty = Label::Empty.encode();
        let slot = SlotView::new(&empty, &[0; 3]);
        assert!(!slot.names_round_and_period(Round::ZERO, Tick::BOOT));
        assert!(!slot.names_round_and_period(Round::new(4), Tick::new(9)));
        for bad in not_labels() {
            let slot = SlotView::new(&bad, &[1, 2, 3]);
            assert!(!slot.names_round_and_period(Round::ZERO, Tick::BOOT));
            assert!(!slot.names_round_and_period(Round::new(4), Tick::new(9)));
        }
    }

    /// A part for these tests: a number and its check byte, which is the number's
    /// complement. Bytes whose check byte is wrong are not a value, the pattern among them.
    /// The rule: each value is one more than the value before, and 255 has no next.
    #[derive(Debug, PartialEq)]
    struct Counter(u8);

    impl Part<2> for Counter {
        const ID: PartId = PartId::of::<3>();
        const START: [u8; 2] = [0, 0xFF];

        fn decode(bytes: &[u8; 2]) -> Option<Counter> {
            let [number, check] = *bytes;
            (check == !number).then_some(Counter(number))
        }

        fn encode(&self) -> [u8; 2] {
            [self.0, !self.0]
        }

        fn allowed(before: &Counter, after: &Counter) -> bool {
            before.0.checked_add(1) == Some(after.0)
        }
    }

    /// A second part, of another size, so that one table holds parts of two sizes. Every
    /// four bytes but the pattern are a value, and any value may follow any.
    #[derive(Debug, PartialEq)]
    struct Word(u32);

    impl Part<4> for Word {
        const ID: PartId = PartId::of::<7>();
        const START: [u8; 4] = [1, 0, 0, 0];

        fn decode(bytes: &[u8; 4]) -> Option<Word> {
            (!is_pattern(bytes)).then_some(Word(u32::from_le_bytes(*bytes)))
        }

        fn encode(&self) -> [u8; 4] {
            self.0.to_le_bytes()
        }

        fn allowed(_: &Word, _: &Word) -> bool {
            true
        }
    }

    /// The part table of these tests, as the parts crate will hold its own.
    static TABLE: [PartRow; 2] = [PartRow::of::<Counter, 2>(), PartRow::of::<Word, 4>()];

    #[test]
    fn rows_of_parts_of_two_sizes_sit_in_one_static_table_and_give_back_what_they_are() {
        let [counter, word] = &TABLE;
        assert_eq!(counter.part(), PartId::of::<3>());
        assert_eq!(counter.step(), StepId::of::<3>());
        assert_eq!(counter.size(), 2);
        assert_eq!(counter.start(), &[0, 0xFF]);
        assert_eq!(word.part(), PartId::of::<7>());
        assert_eq!(word.step(), StepId::of::<7>());
        assert_eq!(word.size(), 4);
        assert_eq!(word.start(), &[1, 0, 0, 0]);
    }

    #[test]
    fn a_row_s_boot_bytes_and_the_form_of_each_value_are_values() {
        for row in &TABLE {
            assert!(row.is_value(row.start()), "{:?}", row.part());
        }
        let [counter, word] = &TABLE;
        for number in 0..=255_u8 {
            assert!(counter.is_value(&Counter(number).encode()), "{number}");
        }
        for number in [0, 1, 0xA5A5_A5A4, u32::MAX] {
            assert!(word.is_value(&Word(number).encode()), "{number}");
        }
    }

    /// Byte strings of every length but `size` up to a few past it, each made of bytes
    /// that would be a value at the right length.
    fn wrong_lengths(size: usize) -> impl Iterator<Item = ([u8; 8], usize)> {
        (0..8)
            .filter(move |len| *len != size)
            .map(|len| ([0, 0xFF, 1, 0, 0, 0, 0, 0], len))
    }

    #[test]
    fn bytes_of_the_wrong_length_are_not_a_value() {
        for row in &TABLE {
            for (bytes, len) in wrong_lengths(row.size()) {
                assert!(!row.is_value(&bytes[..len]), "{:?} {len}", row.part());
            }
            let mut longer = [0; 8];
            longer[..row.size()].copy_from_slice(row.start());
            assert!(!row.is_value(&longer[..row.size() + 1]));
        }
    }

    #[test]
    fn the_pattern_is_not_a_value() {
        for row in &TABLE {
            let pattern = [0xA5; 8];
            assert!(!row.is_value(&pattern[..row.size()]), "{:?}", row.part());
        }
    }

    #[test]
    fn bytes_of_the_right_length_that_do_not_decode_are_not_a_value() {
        let [counter, _] = &TABLE;
        let mut refused = 0;
        for number in 0..=255_u8 {
            for check in 0..=255_u8 {
                let value = check == !number;
                assert_eq!(
                    counter.is_value(&[number, check]),
                    value,
                    "{number} {check}"
                );
                refused += usize::from(!value);
            }
        }
        assert_eq!(refused, 256 * 255);
    }

    #[test]
    fn a_value_may_follow_one_the_rule_allows() {
        let [counter, word] = &TABLE;
        for number in 0..255_u8 {
            let before = Counter(number).encode();
            let after = Counter(number + 1).encode();
            assert!(counter.allowed(&before, &after), "{number}");
        }
        assert!(word.allowed(&Word(9).encode(), &Word(2).encode()));
        assert!(word.allowed(word.start(), word.start()));
    }

    #[test]
    fn bytes_of_the_wrong_length_may_not_follow_or_be_followed() {
        for row in &TABLE {
            let value = row.start();
            for (bytes, len) in wrong_lengths(row.size()) {
                let wrong = &bytes[..len];
                assert!(!row.allowed(wrong, value), "{:?} {len}", row.part());
                assert!(!row.allowed(value, wrong), "{:?} {len}", row.part());
                assert!(!row.allowed(wrong, wrong), "{:?} {len}", row.part());
            }
        }
    }

    #[test]
    fn the_pattern_may_not_follow_or_be_followed() {
        for row in &TABLE {
            let pattern = &[0xA5; 8][..row.size()];
            let value = row.start();
            assert!(!row.allowed(pattern, value), "{:?}", row.part());
            assert!(!row.allowed(value, pattern), "{:?}", row.part());
            assert!(!row.allowed(pattern, pattern), "{:?}", row.part());
        }
    }

    #[test]
    fn a_pair_where_only_one_side_decodes_is_not_allowed() {
        let [counter, _] = &TABLE;
        let three = Counter(3).encode();
        let four = Counter(4).encode();
        assert!(counter.allowed(&three, &four));
        let not_three = [3, 0];
        let not_four = [4, 0];
        assert!(!counter.allowed(&not_three, &four));
        assert!(!counter.allowed(&three, &not_four));
        assert!(!counter.allowed(&not_three, &not_four));
    }

    #[test]
    fn two_values_the_rule_refuses_are_not_allowed() {
        let [counter, _] = &TABLE;
        for before in 0..=255_u8 {
            for after in 0..=255_u8 {
                let rule = before.checked_add(1) == Some(after);
                let row = counter.allowed(&Counter(before).encode(), &Counter(after).encode());
                assert_eq!(row, rule, "{before} then {after}");
            }
        }
        assert!(!counter.allowed(&Counter(4).encode(), &Counter(4).encode()));
        assert!(!counter.allowed(&Counter(4).encode(), &Counter(3).encode()));
        assert!(!counter.allowed(&Counter(255).encode(), &Counter(0).encode()));
    }

    const FIXED: FixedId = FixedId::of::<5>();

    /// A `Compare` that answers as it is told and counts what it was asked: the rules hold
    /// no bytes of a fixed thing, so what a view says is what it is answered.
    struct Told {
        thing: [bool; MEMBERS],
        references: bool,
        asked: core::cell::Cell<usize>,
    }

    impl Compare for Told {
        fn thing_equals(&self, member: Third) -> bool {
            self.asked.set(self.asked.get() + 1);
            *member.pick(&self.thing)
        }

        fn references_equal(&self, _: Third, _: Third) -> bool {
            self.asked.set(self.asked.get() + 1);
            self.references
        }
    }

    #[test]
    fn a_fixed_view_says_what_it_is_answered_one_comparison_for_each_question() {
        for thing in [[true, false, true], [false; MEMBERS], [true; MEMBERS]] {
            for references in [false, true] {
                let told = Told {
                    thing,
                    references,
                    asked: core::cell::Cell::new(0),
                };
                let view = FixedView::new(FIXED, &told);
                assert_eq!(view.id(), FIXED);
                for (k, member) in Third::ALL.into_iter().enumerate() {
                    assert_eq!(view.equals_reference(member), thing[k]);
                    assert_eq!(view.references_equal(member, Third::Zero), references);
                }
                assert_eq!(told.asked.get(), 2 * MEMBERS);
            }
        }
    }

    #[test]
    fn a_thing_equals_each_reference_with_its_bytes() {
        let thing = [7, 7, 7, 7];
        let held = Bytes::new(&thing, [&[7, 7, 7, 7]; MEMBERS]);
        let view = FixedView::new(FIXED, &held);
        for member in Third::ALL {
            assert!(view.equals_reference(member), "{member:?}");
        }
    }

    #[test]
    fn a_thing_does_not_equal_a_reference_that_differs_by_bytes() {
        let thing: &[u8] = &[7, 7, 7, 7];
        let others: [&[u8]; 3] = [&[7, 7, 7, 0], &[0, 7, 7, 7], &[0, 0, 0, 0]];
        for other in others {
            for member in Third::ALL {
                let mut references = [thing; MEMBERS];
                references[member.index()] = other;
                let held = Bytes::new(thing, references);
                let view = FixedView::new(FIXED, &held);
                for each in Third::ALL {
                    assert_eq!(view.equals_reference(each), each != member, "{member:?}");
                }
            }
        }
    }

    #[test]
    fn references_with_the_same_bytes_are_equal() {
        let held = Bytes::new(&[0, 0], [&[1, 2], &[1, 2], &[1, 2]]);
        let view = FixedView::new(FIXED, &held);
        for a in Third::ALL {
            for b in Third::ALL {
                assert!(view.references_equal(a, b), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn references_that_differ_by_bytes_are_not_equal() {
        let same: &[u8] = &[1, 2];
        let others: [&[u8]; 3] = [&[1, 0], &[0, 2], &[0, 0]];
        for other in others {
            for odd in Third::ALL {
                let mut references = [same; MEMBERS];
                references[odd.index()] = other;
                let held = Bytes::new(same, references);
                let view = FixedView::new(FIXED, &held);
                for a in Third::ALL {
                    for b in Third::ALL {
                        let equal = (a == odd) == (b == odd);
                        assert_eq!(view.references_equal(a, b), equal, "{odd:?} {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn when_all_three_references_are_alike_repair_is_given_the_first() {
        let reference: &[u8] = &[1, 2, 3];
        for thing in [&[1, 2, 3][..], &[9, 9, 9], &[1, 2, 0]] {
            let held = Bytes::new(thing, [reference; MEMBERS]);
            let view = FixedView::new(FIXED, &held);
            assert_eq!(view.agreeing(), Some(Third::Zero));
            for a in Third::ALL {
                assert_eq!(view.equals_reference(a), thing == reference);
                for b in Third::ALL {
                    assert!(view.references_equal(a, b));
                }
            }
        }
    }

    #[test]
    fn when_one_reference_differs_alone_repair_is_given_the_first_of_the_other_two() {
        let agreed: &[u8] = &[1, 2, 3];
        let others: [&[u8]; 3] = [&[1, 2, 0], &[0, 2, 3], &[0, 0, 0]];
        for other in others {
            for odd in Third::ALL {
                let mut references = [agreed; MEMBERS];
                references[odd.index()] = other;
                let first = Third::ALL.into_iter().find(|member| *member != odd);
                for thing in [agreed, other] {
                    let held = Bytes::new(thing, references);
                    let view = FixedView::new(FIXED, &held);
                    assert_eq!(view.agreeing(), first, "{odd:?} {other:?}");
                    for a in Third::ALL {
                        let holds_agreed = a != odd;
                        assert_eq!(view.equals_reference(a), (thing == agreed) == holds_agreed);
                        for b in Third::ALL {
                            let equal = (a == odd) == (b == odd);
                            assert_eq!(view.references_equal(a, b), equal);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn when_all_three_references_differ_repair_is_given_nothing() {
        let all_differ: [[&[u8]; MEMBERS]; 3] = [
            [&[1], &[2], &[3]],
            [&[1, 2], &[1, 0], &[0, 2]],
            [&[0, 0], &[0, 1], &[1, 0]],
        ];
        for references in all_differ {
            for thing in references {
                let held = Bytes::new(thing, references);
                let view = FixedView::new(FIXED, &held);
                assert_eq!(view.agreeing(), None, "{references:?}");
                for a in Third::ALL {
                    for b in Third::ALL {
                        assert_eq!(view.references_equal(a, b), a == b);
                    }
                }
            }
        }
    }

    /// Three byte strings of one length, each unlike the other two.
    const THREE: [&[u8]; MEMBERS] = [&[1, 2, 3], &[1, 2, 0], &[0, 2, 3]];

    /// Every way three references can be drawn from `THREE`: each member's in turn, so every
    /// pattern of three references agreeing and differing is there, each in every order and
    /// with every bytes: all alike, two alike with the odd one in each place, and all
    /// differing.
    fn every_three() -> impl Iterator<Item = [usize; MEMBERS]> {
        let n = THREE.len();
        (0..n * n * n).map(move |k| [k % n, k / n % n, k / (n * n)])
    }

    /// The member `agreeing` must name for references drawn as `drawn`, written out for
    /// three: the first member whose reference another member's equals, or none.
    fn first_agreeing_written_out(drawn: [usize; MEMBERS]) -> Option<Third> {
        let [zero, one, two] = drawn;
        if zero == one || zero == two {
            Some(Third::Zero)
        } else if one == two {
            Some(Third::One)
        } else {
            None
        }
    }

    #[test]
    fn the_agreeing_member_is_as_written_out_for_every_pattern_of_three_references() {
        let mut patterns = [0; 5];
        for drawn in every_three() {
            let references = drawn.map(|k| THREE[k]);
            let want = first_agreeing_written_out(drawn);
            for thing in THREE {
                let held = Bytes::new(thing, references);
                let view = FixedView::new(FIXED, &held);
                assert_eq!(view.agreeing(), want, "{drawn:?}");
            }
            let [zero, one, two] = drawn;
            let pattern = match (zero == one, zero == two, one == two) {
                (true, true, _) => 0,
                (true, false, _) => 1,
                (false, true, _) => 2,
                (false, false, true) => 3,
                (false, false, false) => 4,
            };
            patterns[pattern] += 1;
        }
        // All alike, three ways; two alike and one odd, in each of three places, six ways
        // each; all differing, six ways.
        assert_eq!(patterns, [3, 6, 6, 6, 6]);
    }

    /// The comparisons `first_agreeing` asks for references drawn as `drawn`, as pairs of
    /// members in the order asked, at most `MEMBERS * MEMBERS` of them, and its answer.
    fn asked(
        drawn: [usize; MEMBERS],
    ) -> (Option<Third>, [Option<(Third, Third)>; MEMBERS * MEMBERS]) {
        let mut pairs = [None; MEMBERS * MEMBERS];
        let mut count = 0;
        let found = first_agreeing(|a, b| {
            pairs[count] = Some((a, b));
            count += 1;
            drawn[a.index()] == drawn[b.index()]
        });
        (found, pairs)
    }

    #[test]
    fn no_reference_is_compared_with_itself_or_twice_and_the_count_stops_once_more_than_half_agree()
    {
        for drawn in every_three() {
            let (found, pairs) = asked(drawn);
            assert_eq!(found, first_agreeing_written_out(drawn), "{drawn:?}");
            let made = pairs.iter().flatten().count();
            for (k, (a, b)) in pairs.iter().flatten().enumerate() {
                assert_ne!(a, b, "{drawn:?}: compared with itself");
                for (c, d) in pairs.iter().flatten().take(k) {
                    assert!((a, b) != (c, d) && (a, b) != (d, c), "{drawn:?}: twice");
                }
            }
            // The fewest that say it in a fixed order: one where the first two agree, two
            // where the first agrees with the third alone, and three where the first agrees
            // with neither, whether or not the other two agree.
            let [zero, one, two] = drawn;
            let want = if zero == one {
                1
            } else if zero == two {
                2
            } else {
                3
            };
            assert_eq!(made, want, "{drawn:?}");
        }
    }

    /// The label's bytes of each slot of each instance.
    type Labels = [[[u8; LABEL_LEN]; SLOTS]; INSTANCES];

    /// The counter part's bytes in each slot of each instance.
    type Values = [[[u8; 2]; SLOTS]; INSTANCES];

    /// Labels and bytes for every slot of every instance of the counter part, each unlike
    /// every other: instance `i`'s slot `s` is labelled for round `i`, made in period `s`,
    /// and holds the counter `10 i + s`.
    fn every_slot() -> (Labels, Values) {
        let mut labels = [[[0; LABEL_LEN]; SLOTS]; INSTANCES];
        let mut bytes = [[[0; 2]; SLOTS]; INSTANCES];
        for instance in Instance::ALL {
            for slot in SlotId::ALL {
                let (i, s) = (instance.index(), slot.index());
                labels[i][s] = label(u64::try_from(i).unwrap(), u64::try_from(s).unwrap());
                bytes[i][s] = Counter(u8::try_from(10 * i + s).unwrap()).encode();
            }
        }
        (labels, bytes)
    }

    /// The views of the slots `every_slot` gives.
    fn views<'a>(labels: &'a Labels, bytes: &'a Values) -> [[SlotView<'a>; SLOTS]; INSTANCES] {
        core::array::from_fn(|i| {
            core::array::from_fn(|s| SlotView::new(&labels[i][s], &bytes[i][s]))
        })
    }

    #[test]
    fn every_instance_and_slot_id_gives_back_the_slot_put_there_and_no_two_the_same() {
        let (labels, bytes) = every_slot();
        let [counter, _] = TABLE;
        let part = PartView::new(counter, views(&labels, &bytes)).unwrap();
        assert_eq!(part.row().part(), counter.part());
        for instance in Instance::ALL {
            for slot in SlotId::ALL {
                let (i, s) = (instance.index(), slot.index());
                let view = part.slot(instance, slot);
                assert!(core::ptr::eq(view.label_bytes(), &labels[i][s]));
                assert!(core::ptr::eq(view.bytes(), &bytes[i][s][..]));
                for other in Instance::ALL {
                    for other_slot in SlotId::ALL {
                        let same = view.same(&part.slot(other, other_slot));
                        assert_eq!(same, (instance, slot) == (other, other_slot));
                    }
                }
            }
        }
    }

    #[test]
    fn no_part_view_is_made_when_any_slot_s_bytes_are_not_the_row_s_size() {
        let (labels, bytes) = every_slot();
        let [counter, word] = TABLE;
        assert!(PartView::new(word, views(&labels, &bytes)).is_none());
        let wrong: [&[u8]; 3] = [&[], &[1], &[1, 0xFE, 0]];
        for instance in Instance::ALL {
            for slot in SlotId::ALL {
                for bad in wrong {
                    let mut slots = views(&labels, &bytes);
                    let (i, s) = (instance.index(), slot.index());
                    slots[i][s] = SlotView::new(&labels[i][s], bad);
                    let made = PartView::new(counter, slots);
                    assert!(made.is_none(), "{instance:?} {slot:?} {bad:?}");
                }
            }
        }
    }
}
