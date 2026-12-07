//! Which page of a domain's page table holds which table. `spaces.md`, "Pages" and
//! "Addresses"; `harts.md`, "A stray write, on four harts": a domain's table gets the
//! last-level tables its mapped pages need and no other.
//!
//! A domain's page table is [`PAGE_TABLE_PAGES`](crate::page::PAGE_TABLE_PAGES) pages: its
//! first table at [`ROOT`], then, region by region from the kernel's down, a middle table
//! and its last-level tables for each region whose lower tables are the domain's own. An
//! entry of a middle table covers [`ENTRIES`] pages, 2 MiB, and a last-level table maps the
//! pages of one such entry. A region's last-level tables are one for each entry of its
//! middle table that some page it maps lies under, in rising order of entry, and no other:
//! the pages of a region need not be one span, and in the table's region they are not,
//! since each block lies a block above the one before there. Which entries depends on where
//! its pages lie, and so for the kernel's region on where the kernel's code begins. A plan
//! that does not fit its bound is refused, and so is one with a page outside its region.
//!
//! The entries a region uses are found by asking the pages it can map: in the kernel's
//! region and a user domain's own, [`candidates`] are the owner's own pages alone, which is
//! what they map, each asked once; in the table's region, the entries that hold pages of
//! every block but a user domain's stack's, [`table_entries`], each asked of the pages under
//! it until one is mapped there. They are kept as one bit for each entry of the middle
//! table, so which last-level table an entry has is a count of the bits below it, and a
//! table of fixed size, worked out once for each plan.

use super::entry::Start;
use super::mapping::{mapping_in, own_pages, Mapping};
use super::{Unfit, ROOT};
use crate::address::{Region, ENTRIES, REGIONS, REGION_LEN};
use crate::block::{Block, BLOCK_LEN};
use crate::domain::Domain;
use crate::page::{Page, PAGE_LEN};
use sos_types::Hart;

/// How many bytes of addresses an entry of a middle table covers: the pages of one
/// last-level table, 2 MiB.
const ENTRY_COVERS: usize = PAGE_LEN * ENTRIES;

/// Which page of a hart's kernel's page table is its middle table for the kernel's region:
/// the page after its first, since a plan lays a table's lower tables out region by region
/// from the kernel's down, and the kernel's region's lower tables are a kernel's alone. The
/// first table of every domain that kernel's hart enters points at it, so it is said here
/// once, and no table is built from a kernel's whole plan to find it.
pub const KERNEL_MIDDLE: usize = ROOT + 1;

/// Whether every hart's kernel holds its own lower tables for the kernel's region.
const fn every_kernel_holds_its_region() -> bool {
    let mut harts: &[Hart] = &Hart::ALL;
    while let [hart, rest @ ..] = harts {
        if !holds_lower(Domain::HartKernel(*hart), Region::Kernel) {
            return false;
        }
        harts = rest;
    }
    true
}

// The kernel's region comes first, and every hart's kernel holds its lower tables: so in
// each kernel's plan its middle table is the page after the first table. A plan that breaks
// this does not build.
const _: () = assert!(
    matches!(Region::ALL, [Region::Kernel, ..]) && every_kernel_holds_its_region(),
    "a kernel's middle table is not the page after its first"
);

/// How many bits a word of [`Entries`] holds.
const BITS: usize = core::mem::size_of::<u64>() * 8;

// A table of entries is a power of two in length, or a page number does not split into
// indices; a block is a whole number of a middle table's entries, so the entries under one
// cover pages of one block alone; and the bits of a middle table's entries fill whole words.
const _: () = assert!(ENTRIES.is_power_of_two());
const _: () = assert!(BLOCK_LEN.is_multiple_of(ENTRY_COVERS));
const _: () = assert!(ENTRIES.is_multiple_of(BITS));

/// Which entries of a middle table a region uses: one bit for each of its [`ENTRIES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Entries([u64; ENTRIES / BITS]);

impl Entries {
    /// No entry.
    const NONE: Entries = Entries([0; ENTRIES / BITS]);

    /// The word and the bit of entry `entry`, or `None` past the middle table.
    fn bit(entry: usize) -> Option<(usize, u64)> {
        let word = entry.checked_div(BITS)?;
        let bit = u32::try_from(entry.checked_rem(BITS)?).ok()?;
        (word < ENTRIES / BITS).then(|| (word, 1_u64.wrapping_shl(bit)))
    }

    /// Marks entry `entry` used, or `None` past the middle table.
    fn add(&mut self, entry: usize) -> Option<()> {
        let (word, bit) = Entries::bit(entry)?;
        *self.0.get_mut(word)? |= bit;
        Some(())
    }

    /// How many entries are used: how many last-level tables the region needs.
    fn count(&self) -> usize {
        self.0
            .iter()
            .map(|word| word.count_ones())
            .fold(0_usize, |sum, ones| {
                sum.saturating_add(usize::try_from(ones).unwrap_or(usize::MAX))
            })
    }

    /// The `k`th entry used, from the lowest, or `None` past the last.
    fn nth(&self, k: usize) -> Option<usize> {
        (0..ENTRIES).filter(|entry| self.has(*entry)).nth(k)
    }

    /// Whether entry `entry` is used.
    fn has(&self, entry: usize) -> bool {
        Entries::bit(entry)
            .and_then(|(word, bit)| Some(self.0.get(word)? & bit != 0))
            .unwrap_or(false)
    }
}

/// The lower tables of one region that a domain's page table holds: a middle table, at its
/// page `middle`, and one last-level table after it for each entry of `entries`, in rising
/// order of entry.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lower {
    middle: usize,
    entries: Entries,
}

impl Lower {
    /// How many last-level tables it has.
    pub(super) fn lasts(self) -> usize {
        self.entries.count()
    }

    /// The page of the `k`th last-level table.
    pub(super) fn last(self, k: usize) -> Option<usize> {
        self.middle.checked_add(1)?.checked_add(k)
    }

    /// The entry of the middle table whose pages the `k`th last-level table maps, or
    /// `None` past the last.
    pub(super) fn entry(self, k: usize) -> Option<usize> {
        self.entries.nth(k)
    }
}

/// What a page of a domain's page table is.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    /// Its first table.
    Root,
    /// A region's middle table.
    Middle(Lower),
    /// A region's `k`th last-level table.
    Last(Region, Lower, usize),
    /// A page the table does not use: every entry zero.
    Unused,
}

/// Which pages of a domain's page table hold which tables, and how many it uses.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plan {
    lower: [Option<Lower>; REGIONS],
    bound: usize,
}

impl Plan {
    /// The plan of `domain`'s table, with the kernel's code from `start`, in `bound` pages;
    /// refused if it needs more, or if a page it maps lies outside its region.
    pub(super) fn of(domain: Domain, start: Start, bound: usize) -> Result<Plan, Unfit> {
        let mut lower = [None; REGIONS];
        let mut next = ROOT.checked_add(1).ok_or(Unfit::Overflow)?;
        for (region, slot) in Region::ALL.into_iter().zip(lower.iter_mut()) {
            if !holds_lower(domain, region) {
                continue;
            }
            let entries = Plan::entries(region, domain, start)?;
            let lower = Lower {
                middle: next,
                entries,
            };
            next = next
                .checked_add(1)
                .and_then(|next| next.checked_add(lower.lasts()))
                .ok_or(Unfit::Overflow)?;
            *slot = Some(lower);
        }
        if next > bound {
            return Err(Unfit::TooManyTables { needs: next });
        }
        Ok(Plan { lower, bound })
    }

    /// The entries of `region`'s middle table that some page `domain`'s table maps there
    /// lies under, every one held inside the region: in the table's region an entry at a time,
    /// asking its pages until one is mapped; elsewhere each of the owner's own pages once.
    fn entries(region: Region, domain: Domain, start: Start) -> Result<Entries, Unfit> {
        let mut entries = Entries::NONE;
        let outside = Unfit::OutsideItsRegion(region);
        if region == Region::Table {
            for entry in table_entries() {
                let mapped = in_entry(region, domain, entry)
                    .find_map(|page| mapping_in(region, domain, start, page));
                if let Some(mapping) = mapped {
                    let (its_entry, _) = within(region, mapping.address()).ok_or(outside)?;
                    entries.add(its_entry).ok_or(Unfit::Overflow)?;
                }
            }
            return Ok(entries);
        }
        for page in candidates(region, domain) {
            let Some(at) = mapping_in(region, domain, start, page).map(Mapping::address) else {
                continue;
            };
            let end = at.checked_add(PAGE_LEN - 1).ok_or(Unfit::Overflow)?;
            for byte in [at, end] {
                let (entry, _) = within(region, byte).ok_or(outside)?;
                entries.add(entry).ok_or(Unfit::Overflow)?;
            }
        }
        Ok(entries)
    }

    /// What page `nth` of the table is, or `None` past the bound.
    pub(super) fn kind(&self, nth: usize) -> Option<Kind> {
        if nth >= self.bound {
            return None;
        }
        if nth == ROOT {
            return Some(Kind::Root);
        }
        for (region, lower) in Region::ALL.into_iter().zip(self.lower) {
            let Some(lower) = lower else {
                continue;
            };
            if nth == lower.middle {
                return Some(Kind::Middle(lower));
            }
            if let Some(k) = nth.checked_sub(lower.last(0)?) {
                if k < lower.lasts() {
                    return Some(Kind::Last(region, lower, k));
                }
            }
        }
        Some(Kind::Unused)
    }

    /// The page of the middle table of `region`, if this table holds that region's lower
    /// tables.
    pub(super) fn middle(&self, region: Region) -> Option<usize> {
        let (_, lower) = Region::ALL
            .into_iter()
            .zip(self.lower)
            .find(|(each, _)| *each == region)?;
        lower.map(|lower| lower.middle)
    }
}

/// Every page that can be mapped under entry `entry` of `region`'s middle table in
/// `domain`'s table, a superset of those that are: in the table's region the pages of the
/// order whose one address lies there, which are the pages of one block with a run of
/// numbers, since a page's address there is the region's start, its block and its number
/// in pages; in the kernel's region the kernel's own pages, and in a user domain's own
/// region its own, as [`own_pages`] gives them, few enough to ask for every entry.
pub(super) fn in_entry(region: Region, domain: Domain, entry: usize) -> impl Iterator<Item = Page> {
    let from = entry.saturating_mul(ENTRY_COVERS);
    let first = from % BLOCK_LEN / PAGE_LEN;
    let block = Block::at(from / BLOCK_LEN).filter(|_| region == Region::Table);
    let numbers = block.map(|block| Page::in_block(block, first..first.saturating_add(ENTRIES)));
    let own = (region != Region::Table).then(|| candidates(region, domain));
    numbers
        .into_iter()
        .flatten()
        .chain(own.into_iter().flatten())
}

/// Every page that can be mapped in `region` of `domain`'s table, a superset of those that
/// are, for the kernel's region and a user domain's own: in the kernel's region the
/// kernel's own pages, and in a user domain's own region its own, as [`own_pages`] gives
/// them. None for the table's region, whose pages are found an entry at a time.
pub(super) fn candidates(region: Region, domain: Domain) -> impl Iterator<Item = Page> {
    let owner = match region {
        Region::Kernel => kernel_of(domain),
        Region::Table | Region::Own => domain,
    };
    (region != Region::Table)
        .then(|| own_pages(owner))
        .into_iter()
        .flatten()
}

/// Every entry of the table's region's middle table that holds a page of the order: those
/// over each block but one of stacks alone, a user domain's or a program's piece's, from its
/// first page to the end of its last. No other page has an address in the table's region.
pub(super) fn table_entries() -> impl Iterator<Item = usize> {
    Block::ALL
        .into_iter()
        .filter(|block| !block.is_a_stack_s())
        .flat_map(|block| {
            let first = block.offset().saturating_add(block.start()) / ENTRY_COVERS;
            let end = block
                .offset()
                .saturating_add(block.length())
                .div_ceil(ENTRY_COVERS);
            first..end
        })
}

/// The kernel whose own pages `domain`'s table maps in the kernel's region: a hart's
/// kernel's own, in lower tables of its own; and for a user domain, the kernel of the one
/// hart that enters it, `Domain::entered_by`, whose lower tables its first table points at
/// (`harts.md`, "What each kernel can touch"). So a trap from a user piece comes to its own
/// hart's kernel, and to no other.
pub(super) const fn kernel_of(domain: Domain) -> Domain {
    match (domain, domain.entered_by()) {
        (Domain::Observer(_) | Domain::Step(_) | Domain::Program(_), Some(hart)) => {
            Domain::HartKernel(hart)
        }
        _ => domain,
    }
}

/// Whether `domain`'s page table has lower tables of its own for `region`. The kernel's
/// region's are a kernel's alone, each hart's its own; a user domain's own region is in no
/// table but its own.
const fn holds_lower(domain: Domain, region: Region) -> bool {
    match region {
        Region::Kernel => !domain.is_user(),
        Region::Table => true,
        Region::Own => domain.is_user(),
    }
}

/// Where `at` lies in `region`: the entry of its middle table, and its page's entry in that
/// entry's last-level table. `None` outside the region.
pub(super) fn within(region: Region, at: usize) -> Option<(usize, usize)> {
    let offset = at.checked_sub(region.start().get())?;
    if offset >= REGION_LEN {
        return None;
    }
    let entry = offset.checked_div(ENTRY_COVERS)?;
    let page = offset.checked_rem(ENTRY_COVERS)?.checked_div(PAGE_LEN)?;
    Some((entry, page))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_entries_used_are_counted_and_found_in_rising_order_and_no_other() {
        let mut entries = Entries::NONE;
        for entry in [34, 0, 511, 2, 33, 64, 2] {
            entries.add(entry).unwrap();
        }
        assert_eq!(entries.count(), 6);
        let found: [Option<usize>; 7] = core::array::from_fn(|k| entries.nth(k));
        assert_eq!(
            found,
            [
                Some(0),
                Some(2),
                Some(33),
                Some(34),
                Some(64),
                Some(511),
                None
            ]
        );
        assert!(entries.has(33) && !entries.has(32) && !entries.has(ENTRIES));
        assert_eq!(entries.add(ENTRIES), None);
        assert_eq!(Entries::NONE.count(), 0);
        assert_eq!(Entries::NONE.nth(0), None);
    }

    /// Where each block's pages lie in the table's region, by their numbers, each 2 MiB 512
    /// numbers and each block 32 entries up: block 0's, boot's and the harts' kernels' page
    /// tables, numbers 0 to 252, under entry 0, where the members' tables map the kernels'
    /// tables and no table maps boot's; block 1's, 253 to 2694, under 32 to 37; each hart's
    /// block, its kernel's code and stack and the code and page tables of the user domains
    /// and the program's pieces it enters, in blocks 8 to 11: H0's, 2743 to 3008, under 261;
    /// H1's, 3009 to 3239, under 293 and 294; H2's, 3240 to 3540, under 326; H3's, 3541 to
    /// 3771, under 358 and 359; the program's stored things, 3772 to 4347, in block 12, under
    /// 391 and 392; and its value, 4348, in block 13, under 424. The user domains' and the
    /// program's pieces' stacks are in no table's region.
    #[test]
    fn the_table_s_region_holds_pages_under_the_entries_of_each_block_s_pages_and_no_other() {
        let mut found = [0; 20];
        let mut count = 0;
        for (slot, entry) in found.iter_mut().zip(table_entries()) {
            *slot = entry;
            count += 1;
        }
        assert_eq!(count, 16);
        assert_eq!(
            found[..16],
            [0, 32, 33, 34, 35, 36, 37, 261, 293, 294, 326, 358, 359, 391, 392, 424]
        );
    }
}
