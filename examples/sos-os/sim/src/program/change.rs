//! One stored thing of a program's changed by anything but the system's own work: one byte
//! set to another value, or one label of the program's value set to another label.
//! `protocol.md`, "What one fault is"; `programs.md`, "One fault at a time, with a
//! program"; `records/briefs/132`, decided 6.
//!
//! As the kernel's `change`: a byte's change is held as the bits it turns over, which are
//! never none, so a change that changes nothing cannot be made outside the tests.

use core::num::NonZeroU8;
use sos_parts::program::{Fixed, Name};
use sos_types::program::Label;
use sos_types::SlotId;

/// One byte of a program's place, with some of its bits turned over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramByte {
    name: Name,
    at: usize,
    turn: u8,
}

impl ProgramByte {
    /// Byte `at` of `name`'s place with the bits of `turn` turned over, or `None` past the
    /// place's end.
    pub fn new(name: Name, at: usize, turn: NonZeroU8) -> Option<ProgramByte> {
        (at < name.place().length()).then_some(ProgramByte {
            name,
            at,
            turn: turn.get(),
        })
    }

    /// Byte `at` of `name` set to the value it has: the change that changes nothing.
    #[cfg(test)]
    pub(crate) fn none(name: Name, at: usize) -> ProgramByte {
        ProgramByte { name, at, turn: 0 }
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

    /// The piece of code or page table it is a byte of, if any.
    pub const fn fixed(self) -> Option<Fixed> {
        match self.name {
            Name::Fixed(fixed) => Some(fixed),
            _ => None,
        }
    }
}

/// One label of the program's value set to a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramLabel {
    slot: SlotId,
    label: Label,
}

impl ProgramLabel {
    /// The label of the value's slot `slot`, set to `label`.
    pub const fn new(slot: SlotId, label: Label) -> ProgramLabel {
        ProgramLabel { slot, label }
    }

    /// The label's place.
    pub const fn name(self) -> Name {
        Name::Label(self.slot)
    }

    /// The label it is set to.
    pub const fn label(self) -> Label {
        self.label
    }
}

/// A stored thing of a program's changed: a byte or a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramChange {
    /// One byte set to another value.
    Byte(ProgramByte),
    /// One label set to another label.
    Label(ProgramLabel),
}

impl ProgramChange {
    /// The place changed.
    pub const fn name(self) -> Name {
        match self {
            ProgramChange::Byte(byte) => byte.name(),
            ProgramChange::Label(label) => label.name(),
        }
    }

    /// The bytes the place holds after the change, from those it holds before.
    pub fn applied(self, current: &[u8]) -> Vec<u8> {
        match self {
            ProgramChange::Byte(byte) => byte.applied(current),
            ProgramChange::Label(label) => label.label().encode().to_vec(),
        }
    }
}
