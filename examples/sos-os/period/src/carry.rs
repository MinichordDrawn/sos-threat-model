//! Bytes carried by a piece from a place it reads to a place it writes, and the pattern a
//! stage is filled with. `protocol.md`, "Slots and labels": the kernel fills the stage with
//! the pattern, the step writes it, and the kernel copies it into the slot.
//!
//! A piece copies a place out through its store and then writes another through the same
//! store, so what it copied is carried here between the two, in storage for the largest
//! part of the part table, sized when compiled. That spends a few bytes of the piece's
//! stack and removes any heap from a copy.

use crate::Fault;
use sos_parts::map::Name;
use sos_parts::paged::WORD_LEN;
use sos_parts::tables::PART_TABLE;
use sos_rules::view::PartRow;
use sos_types::PATTERN;

/// The size of the largest part of the part table: the most a slot's bytes or a stage
/// holds.
pub(crate) const LARGEST: usize = {
    let mut most = 0;
    let mut rows: &[PartRow] = &PART_TABLE;
    while let [row, tail @ ..] = rows {
        if row.size() > most {
            most = row.size();
        }
        rows = tail;
    }
    most
};

// A part of no bytes would have slots and a stage that cover nothing.
const _: () = assert!(LARGEST > 0, "the largest part has no bytes");

// A slot's bytes and a stage are copied out twice whatever their length (`read::carried`),
// and a thing of one word is read once, never twice: the store refuses a copy out of one
// word. So a part of one word would stop every piece that reads its slots or its stage.
// Such a part does not build; refusing it here leaves one way to read a slot.
const _: () = {
    let mut rows: &[PartRow] = &PART_TABLE;
    while let [row, tail @ ..] = rows {
        assert!(
            row.size() != WORD_LEN,
            "a part of one word: its slots would be copied out twice, which one word never is"
        );
        rows = tail;
    }
};

/// The pattern, as long as the largest part: a stage is filled from the front of it.
static PATTERN_RUN: [u8; LARGEST] = [PATTERN; LARGEST];

/// The pattern, as long as `name`'s place: `WrongLength` if longer than the largest part,
/// which the map never gives.
pub(crate) fn pattern(name: Name) -> Result<&'static [u8], Fault> {
    let length = name.place().length();
    PATTERN_RUN
        .get(..length)
        .ok_or(Fault::WrongLength { name, length })
}

/// The pattern, `length` bytes long, or `None` if longer than the largest part.
pub(crate) fn pattern_of(length: usize) -> Option<&'static [u8]> {
    PATTERN_RUN.get(..length)
}

/// Bytes copied out of a place, carried to be written to another: storage for the largest
/// part and how many of its bytes are the place's. It keeps no name, so that a part's copies
/// on a piece's stack are as small as their bytes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carried {
    bytes: [u8; LARGEST],
    length: usize,
}

impl Carried {
    /// Room for the `length` bytes of `name`, all zero, to copy them out into:
    /// `WrongLength` if longer than the largest part, which the map never gives.
    pub(crate) fn empty(name: Name, length: usize) -> Result<Carried, Fault> {
        let carried = Carried {
            bytes: [0; LARGEST],
            length,
        };
        carried.of(name)?;
        Ok(carried)
    }

    /// The bytes carried, as long as the place, or `None` past the storage, which `empty`
    /// never makes.
    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        self.bytes.get(..self.length)
    }

    /// The bytes carried of `name`'s place: `WrongLength` past the storage.
    pub(crate) fn of(&self, name: Name) -> Result<&[u8], Fault> {
        self.bytes().ok_or(Fault::WrongLength {
            name,
            length: self.length,
        })
    }

    /// The bytes carried of `name`'s place, to change in place: what a step is handed as
    /// its stage, and what a copy out is made into. `WrongLength` past the storage.
    pub(crate) fn of_mut(&mut self, name: Name) -> Result<&mut [u8], Fault> {
        let length = self.length;
        self.bytes
            .get_mut(..length)
            .ok_or(Fault::WrongLength { name, length })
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
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Instance, SlotId, Third};

    fn name() -> Name {
        Name::Bytes {
            row: Row::all().next().unwrap(),
            instance: Instance::Member(Third::One),
            slot: SlotId::Zero,
        }
    }

    #[test]
    fn the_largest_part_is_the_largest_size_in_the_part_table() {
        let sizes = PART_TABLE.iter().map(PartRow::size);
        assert_eq!(Some(LARGEST), sizes.max());
    }

    #[test]
    fn room_of_every_length_up_to_the_largest_holds_the_bytes_copied_into_it() {
        let source: [u8; LARGEST] = core::array::from_fn(|i| u8::try_from(i % 251 + 1).unwrap());
        for length in 0..=LARGEST {
            let mut carried = Carried::empty(name(), length).unwrap();
            assert!(carried.bytes().unwrap().iter().all(|byte| *byte == 0));
            carried
                .of_mut(name())
                .unwrap()
                .copy_from_slice(&source[..length]);
            assert_eq!(carried.bytes().unwrap(), &source[..length]);
            assert_eq!(carried.of(name()).unwrap(), &source[..length]);
        }
    }

    #[test]
    fn room_longer_than_the_largest_part_is_refused() {
        assert_eq!(
            Carried::empty(name(), LARGEST + 1).map(|carried| carried.length),
            Err(Fault::WrongLength {
                name: name(),
                length: LARGEST + 1
            })
        );
    }

    #[test]
    fn a_stage_s_pattern_is_the_pattern_as_long_as_the_stage() {
        for doing in Doing::all() {
            let stage = Name::Stage(doing);
            let run = pattern(stage).unwrap();
            assert_eq!(run.len(), stage.place().length());
            assert!(run.iter().all(|byte| *byte == PATTERN));
        }
    }
}
