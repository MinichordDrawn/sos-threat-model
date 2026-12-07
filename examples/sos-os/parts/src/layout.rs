//! How long a name is, said once for each of the two layouts of the names: the simulator's
//! packed run and the machine's pages. `spaces.md`, "Code and page tables become real": "How
//! long a named thing is, is the layout's to say", and "The simulator keeps its stand-ins".
//!
//! Whoever reads or writes names by their length, `period`'s pieces among them, is handed a
//! [`Layout`] with the memory it runs over, and takes every name's length from it and from
//! nowhere else. In the simulator, [`Packed`], every name is its few bytes in `map`, a
//! piece of code or a page table among them. On the machine, [`Paged`], a real thing and a
//! member's reference of one is its whole run of pages, and every other name is as long as
//! in the simulator.

use crate::map::Name;

/// A layout of the names: how many bytes each one has.
pub trait Layout {
    /// How many bytes `name` has in this layout.
    fn length(name: Name) -> usize;
}

/// The simulator's packed run, `map`'s: every name its few bytes, a stand-in for every
/// piece of code and every page table. It has no value: it is a layout, not a thing.
#[derive(Clone, Copy, Debug)]
pub enum Packed {}

impl Layout for Packed {
    fn length(name: Name) -> usize {
        name.place().length()
    }
}

/// The machine's pages, `paged`'s: a real thing and each member's reference of it its whole
/// run, every other name as in [`Packed`]. It has no value.
#[derive(Clone, Copy, Debug)]
pub enum Paged {}

impl Layout for Paged {
    fn length(name: Name) -> usize {
        name.in_page().length()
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
    use crate::map::{MAP_LEN, NAMES};
    use crate::real::Real;

    #[test]
    fn the_simulator_s_layout_is_the_map_of_2682_bytes_and_159_names_each_fixed_thing_8() {
        let mut total = 0;
        for name in Name::all() {
            let length = Packed::length(name);
            assert_eq!(length, name.place().length(), "{name:?}");
            if matches!(name, Name::Fixed(_) | Name::Reference { .. }) {
                assert_eq!(length, 8, "{name:?}");
            }
            total += length;
        }
        assert_eq!((total, MAP_LEN, NAMES), (2682, 2682, 159));
    }

    #[test]
    fn on_the_machine_a_real_thing_and_its_references_are_its_run_and_every_other_name_as_packed() {
        for name in Name::all() {
            let want = match name.real() {
                Some(real) => real.length(),
                None => Packed::length(name),
            };
            assert_eq!(Paged::length(name), want, "{name:?}");
        }
        for real in Real::all() {
            let thing = Paged::length(Name::Fixed(real.fixed()));
            assert_eq!(thing, real.pages() * 4096, "{real:?}");
        }
    }
}
