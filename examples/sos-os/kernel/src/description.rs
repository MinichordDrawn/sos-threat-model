//! Where the machine's description lies, which the firmware hands the booting hart.
//! `harts.md`, "A stray write, on four harts", `records/briefs/73`, decided 6, and
//! `records/briefs/80`, decided 1: the machine is given the blocks that hold pages and one
//! block more, and the firmware puts the description at the top of memory, in that last
//! block, which holds no page.
//! That it lies there is believed, so boot looks, and stops with a line unless it lies two
//! apart from every page, where no one changed byte of an entry can reach it.
//!
//! Two apart from every page is held by two looks, each one comparison of fixed size: that
//! the description lies in a block that holds no page, so its number differs from every
//! page's above bit 13, in the group of bits 14 to 21 or one above it; and that it lies at a
//! place past every place a page has, so its number differs from every page's in bits 0 to
//! 13 too, which the entry's second and third bytes hold. The look takes, by value, the
//! `started::Booting` that only boot's look at its own number gives, which holds where the
//! firmware said the description lies, so the two are boot's first step, in that order, and
//! the look is made once. What the look gives is the first link of boot's chain,
//! `started::Link`, holding a [`Clear`] and the `Booting`, and boot's fill takes the
//! `Clear`: so the look comes before anything boot writes, and boot cannot be built without
//! it.
//!
//! The look holds where the description begins. How long it is the firmware says inside
//! it, which boot does not read: from 1280 MiB it begins 512 pages below the end of the
//! twentieth block, so it ends inside it if it is no longer than 2 MiB.

use crate::started::{Booting, Link};
use crate::stop::Why;
use sos_parts::block::{BLOCKS, BLOCKS_AT, BLOCK_LEN, ORDER_AT};
use sos_parts::page::{PAGES, PAGE_LEN};

/// That the machine's description lies two apart from every page: in a block that holds no
/// page, at a place past every place a page has. What boot's fill takes, so the look is the
/// first link of boot's chain and cannot be left out. Made only by [`clear_of_the_pages`],
/// once, and neither `Copy` nor `Clone`, so the fill, which takes it by value, uses it up:
///
/// ```compile_fail,E0423
/// let _ = sos_kernel::description::Clear(());
/// ```
///
/// ```compile_fail,E0599
/// use sos_kernel::description::Clear;
/// fn twice(clear: Clear) -> [Clear; 2] {
///     [clear.clone(), clear]
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Clear(());

/// `n` as a word of the machine. A `usize` is eight bytes on the machine and on the host,
/// so the two hold the same bytes; where it is not, this does not build.
const fn word(n: usize) -> u64 {
    u64::from_ne_bytes(n.to_ne_bytes())
}

// A block is a power of two in length, or an address does not split into a block and a
// place in it. A layout that breaks this does not build.
const _: () = assert!(
    BLOCK_LEN.is_power_of_two(),
    "a block is not a power of two long"
);

/// How far down an address its block's number lies, among the blocks of the machine's
/// addresses from zero.
const BLOCK_SHIFT: u32 = BLOCK_LEN.trailing_zeros();

/// The number of the first block that holds pages, among the blocks from address zero.
const FIRST_BLOCK: u64 = word(BLOCKS_AT >> BLOCK_SHIFT);

/// The number of the block just past the last that holds pages.
const PAST_BLOCKS: u64 = word((BLOCKS_AT >> BLOCK_SHIFT) + BLOCKS);

/// The bits of an address that are its place in its block, in bytes.
const IN_BLOCK: u64 = word(BLOCK_LEN - 1);

/// How many bytes into a block the places pages have end: a page lies at its number in the
/// order past where the order begins, in its block, so no page has a place from here on, in
/// any block.
const PLACES_END: u64 = word((ORDER_AT + PAGES) * PAGE_LEN);

/// The look at the description, which the firmware said lies where `booting` holds: the
/// first link of boot's chain, with a [`Clear`] and `booting` in it, where the description
/// lies in a block that holds no page, at a place past every place a page has; and if not,
/// why boot stops.
///
/// It is the second half of boot's first step, and takes by value what only the first
/// half, boot's look at its own number, gives, so it cannot come before that look, nor
/// without it, nor be made for an address of boot's own choosing:
///
/// ```compile_fail,E0308
/// let _ = sos_kernel::description::clear_of_the_pages(0xCFE0_0000);
/// ```
///
/// and it is made once, so Brief 62's trial of a second `Clear` from the same `Booting`,
/// for a fill and every table again after the other harts are started, does not build:
///
/// ```compile_fail,E0308
/// fn again(booting: &sos_kernel::started::Booting) {
///     let _ = sos_kernel::description::clear_of_the_pages(booting);
/// }
/// ```
///
/// ```compile_fail,E0382
/// use sos_kernel::description::clear_of_the_pages;
/// fn twice(booting: sos_kernel::started::Booting) {
///     let _first = clear_of_the_pages(booting);
///     let _second = clear_of_the_pages(booting);
/// }
/// ```
pub fn clear_of_the_pages(booting: Booting) -> Result<Link<Clear>, Why<'static>> {
    let at = booting.description();
    let block = at.wrapping_shr(BLOCK_SHIFT);
    if (FIRST_BLOCK..PAST_BLOCKS).contains(&block) {
        return Err(Why::DescriptionInPages { at });
    }
    if at & IN_BLOCK < PLACES_END {
        return Err(Why::DescriptionAmongPlaces { at });
    }
    Ok(Link::first(booting, Clear(())))
}

/// The look at the description where the emulator puts it with 1280 MiB, at the top of the
/// twentieth block, on the emulator's hart 0: what the tests of boot's later steps hand
/// the fill. Built for the tests alone, and made through both looks, like every other
/// `Clear`, and then taken out of the chain.
#[cfg(test)]
pub(crate) fn where_1280_mib_puts_it() -> Option<Clear> {
    let from = crate::started::laid_below(0, 0xCFE0_0000);
    let booting = crate::started::booting(&crate::harts::CARRIERS, from).ok()?;
    clear_of_the_pages(booting).ok().map(Link::gave)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::{clear_of_the_pages, Clear, Link, Why, BLOCK_SHIFT, FIRST_BLOCK, PAST_BLOCKS};
    use crate::harts::CARRIERS;
    use crate::started::{booting, laid_below, Booting};
    use sos_parts::page::Page;
    use sos_parts::page_table::{distance, Distance};

    /// Where the blocks that hold pages lie, written out: the nineteen blocks of 64 MiB from
    /// where the machine's memory begins, the twelve and the program's seven.
    const FIRST: u64 = 0x8000_0000;
    const BLOCK: u64 = 64 * 1024 * 1024;
    const PAST: u64 = FIRST + 19 * BLOCK;

    /// How many bytes into a block the places pages have end, written out: the order begins
    /// 512 pages into every block and has 4389 pages, so the last place a page has is 4900,
    /// in block 18, and every place from 4901 on holds no page in any block.
    const PLACES_END: u64 = 4901 * 4096;

    /// What boot's look at its own number gives, on the emulator's hart 0, where the
    /// firmware said the description lies at `at`.
    fn booted(at: u64) -> Booting {
        booting(&CARRIERS, laid_below(0, at)).ok().unwrap()
    }

    fn stops(at: u64) -> bool {
        matches!(
            clear_of_the_pages(booted(at)),
            Err(Why::DescriptionInPages { at: told }) if told == at
        )
    }

    /// Whether the look stops boot for a description at `at` that lies at a place a page
    /// has, or below one, though outside the nineteen blocks.
    fn stops_among_the_places(at: u64) -> bool {
        matches!(
            clear_of_the_pages(booted(at)),
            Err(Why::DescriptionAmongPlaces { at: told }) if told == at
        )
    }

    fn clear(at: u64) -> bool {
        clear_of_the_pages(booted(at)).is_ok()
    }

    /// The look's link holds the `Booting` it took, whole, and a `Clear`.
    #[test]
    fn the_look_gives_the_first_link_with_the_hart_that_boots_in_it() {
        for hart in sos_types::Hart::ALL {
            let crate::harts::Number(number) = CARRIERS.number(hart);
            let booting = booting(&CARRIERS, laid_below(number, 0xCFE0_0000))
                .ok()
                .unwrap();
            let link: Link<Clear> = clear_of_the_pages(booting).ok().unwrap();
            assert_eq!(link.booting().hart(), hart);
            assert_eq!(link.booting().number(), CARRIERS.number(hart));
            assert_eq!(link.gave(), Clear(()));
        }
    }

    #[test]
    fn a_description_inside_a_block_that_holds_pages_stops_boot_wherever_in_the_block() {
        // Where it was seen with 64 MiB, in block 0; with 512 MiB, in block 7; with 576 MiB,
        // in block 8, H0's; and with 832 MiB, which was the machine's before the program's
        // blocks, in block 12, the program's stored things'; and past every place a page
        // has, in the first block and the last.
        for at in [
            FIRST,
            0x83E0_0000,
            0x9FE0_0000,
            0xA3E0_0000,
            0xB3E0_0000,
            FIRST + PLACES_END,
            PAST - BLOCK + PLACES_END,
            PAST - 1,
        ] {
            assert!(stops(at), "{at:#x}");
        }
    }

    #[test]
    fn a_description_outside_the_blocks_at_a_place_a_page_has_or_below_stops_boot() {
        // Where the firmware would put it with 1222 MiB and with 1224 MiB: in the twentieth
        // block, at places 1024 and 1536, where reference pages lie in block 1.
        for at in [0xCC40_0000, 0xCC60_0000] {
            assert!(stops_among_the_places(at), "{at:#x}");
        }
        // The first byte of the twentieth block, the last place a page has there, and the
        // same in a block far past the nineteen and in the block just below the machine's
        // memory.
        for block in [PAST, PAST + 100 * BLOCK, FIRST - BLOCK] {
            for within in [0, 511 * 4096, PLACES_END - 4096, PLACES_END - 1] {
                let at = block + within;
                assert!(stops_among_the_places(at), "{at:#x}");
            }
        }
    }

    #[test]
    fn a_description_outside_the_blocks_past_every_place_a_page_has_lets_boot_go_on() {
        // Where 1280 MiB puts it, at place 15872 of the twentieth block; where 1344 MiB would,
        // at the same place of the twenty-first; the first byte past the last place a page
        // has, there and in a block far past; the last byte below the machine's memory; and
        // the last address.
        for at in [
            0xCFE0_0000,
            0xD3E0_0000,
            PAST + PLACES_END,
            PAST + 100 * BLOCK + PLACES_END,
            FIRST - 1,
            u64::MAX,
        ] {
            assert!(clear(at), "{at:#x}");
        }
    }

    /// The machine's page number of the description at `at`.
    fn number(at: u64) -> usize {
        usize::try_from(at >> 12).unwrap()
    }

    #[test]
    fn a_description_the_look_lets_through_is_two_apart_from_every_page() {
        let mut through = 0;
        let mut stopped = 0;
        for block in [
            PAST,
            PAST + BLOCK,
            PAST + 55 * BLOCK,
            FIRST - BLOCK,
            FIRST - 2 * BLOCK,
        ] {
            for page in [0, 511, 512, 1024, 1536, 4900, 4901, 4902, 15_872, 16_383] {
                let at = block + page * 4096;
                if !clear(at) {
                    stopped += 1;
                    continue;
                }
                for each in Page::all() {
                    let page = each.machine_address() >> 12;
                    let apart = distance(number(at), page);
                    assert_eq!(apart, Some(Distance::TwoApart), "{at:#x} {each:?}");
                }
                through += 1;
            }
        }
        assert_eq!((through, stopped), (5 * 4, 5 * 6));
        // Where 1222 MiB would put it, the look's stop is no stop of caution alone: a
        // reference page a member writes is one byte apart.
        let one_byte = Page::all().filter(|each| {
            distance(number(0xCC40_0000), each.machine_address() >> 12)
                == Some(Distance::OneByteApart)
        });
        assert!(one_byte.count() > 0);
    }

    #[test]
    fn the_blocks_looked_at_are_the_nineteen_from_where_memory_begins_and_the_places_end_at_4901() {
        assert_eq!(FIRST_BLOCK << BLOCK_SHIFT, FIRST);
        assert_eq!(PAST_BLOCKS << BLOCK_SHIFT, PAST);
        assert_eq!(1 << BLOCK_SHIFT, BLOCK);
        assert_eq!(u64::try_from(sos_parts::block::BLOCKS_END).unwrap(), PAST);
        assert_eq!(super::PLACES_END, PLACES_END);
    }
}
