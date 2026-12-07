//! A slot: one of the two an instance of a part is, and which of the two it is.
//! `design.md`, "The types"; `protocol.md`, "Slots and labels".

use crate::{Label, LABEL_LEN, SLOTS};

/// A slot as stored: its label and its bytes. An instance of a part is two.
///
/// Its bytes are the part's byte form, and only the part can say whether they are a value,
/// so the slot holds them as bytes. Its label and its bytes are two writes, bytes first,
/// so its form is two arrays and not one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot<const N: usize> {
    label: Label,
    bytes: [u8; N],
}

impl<const N: usize> Slot<N> {
    /// The slot holding `bytes` under `label`.
    pub const fn new(label: Label, bytes: [u8; N]) -> Slot<N> {
        Slot { label, bytes }
    }

    /// What the slot's value is for.
    pub const fn label(&self) -> Label {
        self.label
    }

    /// The slot's bytes, as stored.
    pub const fn bytes(&self) -> &[u8; N] {
        &self.bytes
    }

    /// This slot's form: its label's bytes, and its own.
    pub fn encode(&self) -> ([u8; LABEL_LEN], [u8; N]) {
        (self.label.encode(), self.bytes)
    }

    /// The slot these are, or `None` if the label's bytes are not exactly one label's form.
    /// All zero is a slot never written: `Empty`, and all zero bytes.
    pub fn decode(label: &[u8; LABEL_LEN], bytes: &[u8; N]) -> Option<Slot<N>> {
        Some(Slot::new(Label::decode(label)?, *bytes))
    }
}

/// Which of an instance's two slots. The slot for round `r` is slot `r mod 2`, and the
/// other is where round `r + 1` is made. Found from the round, never searched for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotId {
    /// Slot 0: the slot of the even rounds.
    Zero,
    /// Slot 1: the slot of the odd rounds.
    One,
}

impl SlotId {
    /// Both slots, in index order.
    pub const ALL: [SlotId; SLOTS] = [SlotId::Zero, SlotId::One];

    /// This slot's place in [`SlotId::ALL`], which is its number.
    pub const fn index(self) -> usize {
        match self {
            SlotId::Zero => 0,
            SlotId::One => 1,
        }
    }

    /// The slot at this place in [`SlotId::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<SlotId> {
        SlotId::ALL.get(index).copied()
    }

    /// This slot's element of an array with one element for each slot. Total: the
    /// array's length is the count, so no index can be out of range.
    pub const fn pick<T>(self, array: &[T; SLOTS]) -> &T {
        let [zero, one] = array;
        match self {
            SlotId::Zero => zero,
            SlotId::One => one,
        }
    }

    /// This slot's element of an array with one element for each slot, to write.
    pub const fn pick_mut<T>(self, array: &mut [T; SLOTS]) -> &mut T {
        let [zero, one] = array;
        match self {
            SlotId::Zero => zero,
            SlotId::One => one,
        }
    }

    /// The slot this one is not.
    pub const fn other(self) -> SlotId {
        match self {
            SlotId::Zero => SlotId::One,
            SlotId::One => SlotId::Zero,
        }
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
    use crate::bytes::{join, split};
    use crate::{check, Label, Round, Tick, LABEL_LEN, SLOTS};

    #[test]
    fn all_slot_ids_are_in_order_with_no_repeats() {
        check::small_enum(&SlotId::ALL, SLOTS, SlotId::index, SlotId::from_index);
        assert_eq!(SlotId::ALL, [SlotId::Zero, SlotId::One]);
    }

    #[test]
    fn a_slot_id_picks_its_own_element_of_an_array() {
        check::picks(&SlotId::ALL, SlotId::index, SlotId::pick, SlotId::pick_mut);
    }

    #[test]
    fn the_other_slot_of_each_is_the_one_it_is_not() {
        assert_eq!(SlotId::Zero.other(), SlotId::One);
        assert_eq!(SlotId::One.other(), SlotId::Zero);
    }

    /// A slot of four bytes, as one array, so the shared checks can run on its form.
    const FLAT: usize = LABEL_LEN + 4;

    fn flat_encode(slot: &Slot<4>) -> [u8; FLAT] {
        let (label, bytes) = slot.encode();
        join(label, bytes)
    }

    fn flat_decode(flat: &[u8; FLAT]) -> Option<Slot<4>> {
        let (label, bytes) = split(*flat);
        Slot::decode(&label, &bytes)
    }

    fn some_slots() -> [Slot<4>; 5] {
        let boot = Label::For {
            round: Round::ZERO,
            made: Tick::BOOT,
        };
        let later = Label::For {
            round: Round::new(7),
            made: Tick::new(9),
        };
        [
            Slot::new(Label::Empty, [0; 4]),
            Slot::new(Label::Empty, [1, 2, 3, 4]),
            Slot::new(boot, [0; 4]),
            Slot::new(boot, [0xA5; 4]),
            Slot::new(later, [0xFF, 0, 0x10, 0x01]),
        ]
    }

    #[test]
    fn a_slot_gives_back_its_label_and_bytes() {
        let label = Label::For {
            round: Round::new(2),
            made: Tick::new(3),
        };
        let slot = Slot::new(label, [9, 8, 7]);
        assert_eq!(slot.label(), label);
        assert_eq!(slot.bytes(), &[9, 8, 7]);
    }

    #[test]
    fn a_slot_is_stored_as_its_label_s_form_and_its_bytes() {
        for slot in some_slots() {
            assert_eq!(slot.encode(), (slot.label().encode(), *slot.bytes()));
        }
    }

    #[test]
    fn a_slot_has_one_byte_form() {
        check::byte_form(&some_slots(), flat_encode, flat_decode);
    }

    #[test]
    fn a_slot_never_written_is_empty_and_ff_and_the_pattern_are_not_slots() {
        check::fills(
            flat_decode,
            Some(Slot::new(Label::Empty, [0; 4])),
            None,
            None,
        );
    }
}
