//! One stored thing changed by anything but the system's own work. `protocol.md`, "What
//! one fault is"; `simulator.md`, "The faults", a stored thing changed: one byte set to
//! another value, or one label set to another label.
//!
//! A byte's change is held as the bits it turns over, which are never none, so a change
//! that changes nothing cannot be made outside the tests, and the 255 changes of one byte
//! are its 255 other values whatever it holds when the change lands.

use core::num::NonZeroU8;
use sos_parts::fixed::{Fixed, Owner};
use sos_parts::map::Name;
use sos_parts::tables::Row;
use sos_types::{Instance, Label, SlotId};

/// One byte of a place, with some of its bits turned over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteChange {
    name: Name,
    at: usize,
    turn: u8,
}

impl ByteChange {
    /// Byte `at` of `name`'s place with the bits of `turn` turned over, or `None` past the
    /// place's end.
    pub fn new(name: Name, at: usize, turn: NonZeroU8) -> Option<ByteChange> {
        (at < name.place().length()).then_some(ByteChange {
            name,
            at,
            turn: turn.get(),
        })
    }

    /// Byte `at` of `name` set to the value it has: the change that changes nothing.
    #[cfg(test)]
    pub(crate) fn none(name: Name, at: usize) -> ByteChange {
        ByteChange { name, at, turn: 0 }
    }

    /// The place.
    pub const fn name(self) -> Name {
        self.name
    }

    /// Which byte of it.
    pub const fn at(self) -> usize {
        self.at
    }

    /// The bits turned over.
    pub const fn turn(self) -> u8 {
        self.turn
    }

    /// `current` with the change made.
    pub fn applied(self, current: &[u8]) -> Vec<u8> {
        let mut bytes = current.to_vec();
        if let Some(byte) = bytes.get_mut(self.at) {
            *byte ^= self.turn;
        }
        bytes
    }

    /// The fixed thing it is a byte of, if any.
    pub const fn fixed(self) -> Option<Fixed> {
        match self.name {
            Name::Fixed(fixed) => Some(fixed),
            _ => None,
        }
    }

    /// Whose fixed thing it is a byte of, if any.
    pub fn owner(self) -> Option<Owner> {
        self.fixed().map(Fixed::owner)
    }
}

/// One slot's label set to a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabelChange {
    row: Row,
    instance: Instance,
    slot: SlotId,
    label: Label,
}

impl LabelChange {
    /// The label of slot `slot` of `instance` of `row`'s part, set to `label`.
    pub const fn new(row: Row, instance: Instance, slot: SlotId, label: Label) -> LabelChange {
        LabelChange {
            row,
            instance,
            slot,
            label,
        }
    }

    /// The label's place.
    pub const fn name(self) -> Name {
        Name::Label {
            row: self.row,
            instance: self.instance,
            slot: self.slot,
        }
    }

    /// The label it is set to.
    pub const fn label(self) -> Label {
        self.label
    }
}

/// A stored thing changed: a byte or a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// One byte set to another value.
    Byte(ByteChange),
    /// One label set to another label.
    Label(LabelChange),
}

impl Change {
    /// The place changed.
    pub const fn name(self) -> Name {
        match self {
            Change::Byte(byte) => byte.name(),
            Change::Label(label) => label.name(),
        }
    }

    /// The bytes the place holds after the change, from those it holds before.
    pub fn applied(self, current: &[u8]) -> Vec<u8> {
        match self {
            Change::Byte(byte) => byte.applied(current),
            Change::Label(label) => label.label().encode().to_vec(),
        }
    }
}
