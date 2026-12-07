//! The machine's memory: one run of bytes, `MAP_LEN` long, cut by the map in `parts`.
//! `design.md`, "How it is built and tested": a plain array of bytes laid out by the same
//! table. `protocol.md`, "Everything that is stored".
//!
//! Every read and write is by name. Nothing here checks who writes: that is `period`'s
//! one-writer check, which every entry's write goes through before it reaches the store in
//! `writes`. `put` is the bare way in under it, and `place_mut` is how boot fills a place.

use crate::Fault;
use sos_parts::map::{Name, MAP_LEN};

/// Every stored byte of the scope, at the places the map gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Memory {
    bytes: [u8; MAP_LEN],
}

impl Memory {
    /// Memory with every byte zero.
    pub(crate) const fn zero() -> Memory {
        Memory {
            bytes: [0; MAP_LEN],
        }
    }

    /// The bytes at `name`'s place.
    pub(crate) fn read(&self, name: Name) -> Result<&[u8], Fault> {
        let place = name.place();
        self.bytes
            .get(place.offset()..place.end())
            .ok_or(Fault::Unmapped(name))
    }

    /// `name`'s place, to fill at boot, which has no writer.
    pub(crate) fn place_mut(&mut self, name: Name) -> Result<&mut [u8], Fault> {
        let place = name.place();
        self.bytes
            .get_mut(place.offset()..place.end())
            .ok_or(Fault::Unmapped(name))
    }

    /// Puts `bytes` at `name`'s place, with no check of who writes, and gives back the
    /// bytes that were there. Bytes not of the place's length are refused and change
    /// nothing.
    pub(crate) fn put(&mut self, name: Name, bytes: &[u8]) -> Result<Vec<u8>, Fault> {
        let place = name.place();
        let target = self
            .bytes
            .get_mut(place.offset()..place.end())
            .ok_or(Fault::Unmapped(name))?;
        if target.len() != bytes.len() {
            return Err(Fault::WrongLength {
                name,
                length: bytes.len(),
            });
        }
        let before = target.to_vec();
        target.copy_from_slice(bytes);
        Ok(before)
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

    /// Bytes for the `i`th name, of the place's length, different for each of the first
    /// 255 names and never zero.
    fn marked(i: usize, name: Name) -> Vec<u8> {
        vec![u8::try_from(i % 255 + 1).unwrap(); name.place().length()]
    }

    #[test]
    fn each_name_reads_back_what_was_put_at_its_place_and_no_other() {
        let mut memory = Memory::zero();
        for (i, name) in Name::all().enumerate() {
            memory.put(name, &marked(i, name)).unwrap();
        }
        for (i, name) in Name::all().enumerate() {
            assert_eq!(memory.read(name).unwrap(), marked(i, name), "{name:?}");
        }
    }

    #[test]
    fn put_gives_back_what_was_there() {
        let mut memory = Memory::zero();
        for (i, name) in Name::all().enumerate() {
            let before = memory.put(name, &marked(i, name)).unwrap();
            assert_eq!(before, vec![0; name.place().length()], "{name:?}");
        }
    }

    #[test]
    fn bytes_not_of_the_place_s_length_are_refused_and_change_nothing() {
        for name in Name::all() {
            let mut memory = Memory::zero();
            let length = name.place().length();
            for wrong in [0, length - 1, length + 1] {
                assert_eq!(
                    memory.put(name, &vec![7; wrong]),
                    Err(Fault::WrongLength {
                        name,
                        length: wrong
                    }),
                    "{name:?}"
                );
            }
            assert_eq!(memory, Memory::zero());
        }
    }
}
