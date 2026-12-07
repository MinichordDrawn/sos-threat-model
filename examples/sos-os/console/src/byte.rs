//! One byte of the map: a name and a place inside it. What a person's hand changes with
//! `poke`, which is a fault as `protocol.md`, "What one fault is", has it: one stored thing
//! changed by anything but the system's own work. A byte is named either way, by its name
//! and index or by its offset in the whole map, and both ways make the same value, so the
//! two forms of `poke` cannot disagree.
//!
//! A `Byte` is made only inside its name's place, so an index past the end has no value to
//! carry it.

use sos_parts::map::Name;

/// One byte of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Byte {
    name: Name,
    index: usize,
}

impl Byte {
    /// Byte `index` of `name`, or `None` past its end.
    pub fn of(name: Name, index: usize) -> Option<Byte> {
        (index < name.place().length()).then_some(Byte { name, index })
    }

    /// The byte at `offset` in the whole map, or `None` past the map's end. The name is
    /// the one the map in `parts` gives for that byte.
    pub fn at(offset: usize) -> Option<Byte> {
        let name = Name::at(offset)?;
        let index = offset.checked_sub(name.place().offset())?;
        Byte::of(name, index)
    }

    /// The name the byte is in.
    pub const fn name(self) -> Name {
        self.name
    }

    /// Its index inside the name's place, from zero.
    pub const fn index(self) -> usize {
        self.index
    }

    /// Its offset in the whole map.
    pub fn offset(self) -> usize {
        // `index` is inside the place, and the place inside the map, so this never
        // saturates.
        self.name.place().offset().saturating_add(self.index)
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
    use sos_parts::map::MAP_LEN;

    #[test]
    fn every_byte_of_the_map_is_one_byte_of_one_name_and_back() {
        for offset in 0..MAP_LEN {
            let byte = Byte::at(offset).unwrap();
            assert_eq!(byte.offset(), offset);
            assert_eq!(Byte::of(byte.name(), byte.index()), Some(byte));
        }
        for name in Name::all() {
            let length = name.place().length();
            for index in 0..length {
                let byte = Byte::of(name, index).unwrap();
                assert_eq!(byte.offset(), name.place().offset() + index);
                assert_eq!(Byte::at(byte.offset()), Some(byte));
            }
        }
    }

    #[test]
    fn there_is_no_byte_past_a_name_s_end_or_the_map_s() {
        for name in Name::all() {
            assert_eq!(Byte::of(name, name.place().length()), None, "{name:?}");
            assert_eq!(Byte::of(name, usize::MAX), None, "{name:?}");
        }
        assert_eq!(Byte::at(MAP_LEN), None);
        assert_eq!(Byte::at(usize::MAX), None);
    }
}
