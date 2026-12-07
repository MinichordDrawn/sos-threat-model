//! Where each name lies: on the machine, its address in memory and its length there; in
//! the simulator, its offset in the packed run and its length there. `protocol.md`,
//! "Everything that is stored"; `spaces.md`, "Pages"; `parts`' `map`, `paged`, `layout`
//! and `address`.
//!
//! [`lies`] is the one function the program takes a place from. It asks `parts` and
//! nothing else: the page a name lies in and its place in the page from `paged`, the
//! page's place in memory from `address`, and each length from the layout of `layout`. So
//! no address is written in this program.

use sos_parts::layout::{Layout, Packed, Paged};
use sos_parts::map::Name;
use sos_parts::program::Name as ProgramName;

/// A run of bytes: where it begins and how many bytes it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Where it begins: an address of the machine's memory, or an offset in the simulator's
    /// run.
    pub at: usize,
    /// How many bytes it has.
    pub length: usize,
}

/// Where one name lies in each of the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lies {
    /// In the machine's memory, by the machine's own address.
    pub machine: Span,
    /// In the simulator's packed run.
    pub simulator: Span,
}

/// Where `name` lies on the machine and in the simulator.
pub fn lies(name: Name) -> Lies {
    let in_page = name.in_page();
    Lies {
        // The page's place in memory and the name's place in the page. It never saturates:
        // `parts` holds every page inside the kernel's region when it is compiled.
        machine: Span {
            at: in_page
                .page()
                .machine_address()
                .saturating_add(in_page.offset()),
            length: Paged::length(name),
        },
        simulator: Span {
            at: name.place().offset(),
            length: Packed::length(name),
        },
    }
}

/// Where the program's `name` lies on the machine and in the simulator: on the machine its
/// page from `parts`' map of a program and its place in the page, its whole run for a
/// piece's code or page table and a reference of one; in the simulator its place in the
/// program's packed run (`records/briefs/135`, decided 9).
pub fn lies_program(name: ProgramName) -> Lies {
    let in_page = name.in_page();
    Lies {
        machine: Span {
            at: in_page
                .page()
                .machine_address()
                .saturating_add(in_page.offset()),
            length: in_page.length(),
        },
        simulator: Span {
            at: name.place().offset(),
            length: name.place().length(),
        },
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
    use sos_parts::block::Block;
    use sos_parts::map::MAP_LEN;
    use sos_parts::page::{Page, PAGE_LEN};

    /// The machine's memory begins here, on QEMU's `virt` machine, and boot's image 2 MiB
    /// past it: written out here apart from `parts`.
    const KERNEL_AT: usize = 0x8020_0000;

    #[test]
    fn in_the_simulator_a_name_lies_at_its_place_in_the_map_and_is_as_long() {
        let mut at = 0;
        for name in Name::all() {
            let lies = lies(name).simulator;
            assert_eq!(lies.at, name.place().offset(), "{name:?}");
            assert_eq!(lies.length, name.place().length(), "{name:?}");
            assert_eq!(lies.length, Packed::length(name), "{name:?}");
            assert_eq!(lies.at, at, "{name:?}");
            at += lies.length;
        }
        assert_eq!(at, MAP_LEN);
    }

    #[test]
    fn on_the_machine_a_name_lies_in_its_page_at_its_offset_and_is_as_long_as_the_pages_say() {
        for name in Name::all() {
            let in_page = name.in_page();
            let lies = lies(name).machine;
            assert_eq!(
                lies.at,
                in_page.page().machine_address() + in_page.offset(),
                "{name:?}"
            );
            assert_eq!(lies.length, Paged::length(name), "{name:?}");
            assert_eq!(lies.length, in_page.length(), "{name:?}");
            assert!(lies.at >= KERNEL_AT, "{name:?}");
        }
    }

    #[test]
    fn every_name_but_a_real_one_is_as_long_on_the_machine_as_in_the_simulator() {
        for name in Name::all() {
            let lies = lies(name);
            match name.real() {
                Some(real) => assert_eq!(lies.machine.length, real.length(), "{name:?}"),
                None => assert_eq!(lies.machine.length, lies.simulator.length, "{name:?}"),
            }
        }
    }

    #[test]
    fn a_real_thing_and_each_reference_of_it_lie_on_pages_one_after_another_in_memory() {
        for name in Name::all() {
            let Some(real) = name.real() else { continue };
            let lies = lies(name).machine;
            let first = name.in_page().page();
            for nth in 0..real.pages() {
                let page = Page::at(first.number() + nth).unwrap();
                assert_eq!(page.block(), first.block(), "{name:?} page {nth}");
                assert_eq!(
                    page.machine_address(),
                    lies.at + nth * PAGE_LEN,
                    "{name:?} page {nth}"
                );
            }
        }
    }

    #[test]
    fn no_two_names_overlap_on_the_machine() {
        let mut spans: Vec<(usize, usize, Name)> = Name::all()
            .map(|name| {
                let lies = lies(name).machine;
                (lies.at, lies.at + lies.length, name)
            })
            .collect();
        spans.sort_by_key(|span| span.0);
        for pair in spans.windows(2) {
            assert!(
                pair[0].1 <= pair[1].0,
                "{:?} and {:?}",
                pair[0].2,
                pair[1].2
            );
        }
    }

    #[test]
    fn every_stored_thing_and_reference_lies_in_block_1_and_a_real_thing_in_its_domain_s_block() {
        for name in Name::all() {
            let block = name.in_page().page().block();
            match name {
                Name::Fixed(_) => assert_ne!(block, Block::ALL[1], "{name:?}"),
                _ => assert_eq!(block, Block::ALL[1], "{name:?}"),
            }
        }
    }
}
