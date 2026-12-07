//! A domain's page table as words: every entry of every page of it, worked out from the
//! data of the pages. `spaces.md`, "Addresses", "What each domain can touch", "Pages" and
//! "Code and page tables become real".
//!
//! The machine's page tables here are Sv39: three levels, a first table whose entries each
//! cover a region, a middle table whose entries each cover a block of pages, and last-level
//! tables whose entries each map one page. Only last-level entries map a page: there are no
//! large pages.
//!
//! [`PageTable`] joins three things, each a module of its own: what a table maps, which is
//! [`mappings`] alone; how an entry's bits are made, from where the kernel's code begins;
//! and which page of a domain's table holds which table. Every leaf is one mapping, every
//! pointer names a page the plan gives a table, and every other entry is zero. A table that
//! does not fit its bound is refused.
//!
//! A last-level table's words are worked out a region at a time, over the pages that can
//! be mapped there alone: its owner's own pages in the kernel's region and a user domain's
//! own, which is what they map, and in the table's region the pages under its own entry of
//! the middle table, a run of numbers in one block, made a run at a time with no page of
//! another block asked. So building a table asks of each page it can map about once, and
//! not once for each of its last-level tables.

mod entry;
mod mapping;
mod plan;

pub use entry::{distance, Distance};
pub use mapping::{mappings, Access, Mapping, Mode};
pub use plan::KERNEL_MIDDLE;

use crate::address::{Region, ENTRIES};
use crate::domain::Domain;
use crate::page::{Holds, Page, PAGE_TABLE_PAGES};
use entry::{leaf, pointer, Start};
use mapping::mapping_in;
// The tests read every region's mapping of a page at once.
#[cfg(test)]
use mapping::mappings_at;
use plan::{in_entry, kernel_of, within, Kind, Plan};

/// Which page of a domain's page table is its first table: its first page.
pub const ROOT: usize = 0;

/// Why a page table is not built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// Where the kernel's code begins is not on a page.
    NotOnAPage,
    /// Some page the table maps in this region lies outside it.
    OutsideItsRegion(Region),
    /// The table needs more pages than its bound gives it.
    TooManyTables {
        /// How many it needs.
        needs: usize,
    },
    /// An address past what the machine's numbers or an entry can hold.
    Overflow,
    /// A page past the table's bound.
    NoSuchPage(usize),
}

/// A domain's page table: which domain, the kernel's code from where, and which of its
/// pages hold which tables. Each holds its own domain's row alone. Made only by
/// [`PageTable::of`], so every one fits its bound.
#[derive(Clone, Copy, Debug)]
pub struct PageTable {
    domain: Domain,
    start: Start,
    plan: Plan,
    /// The one word every first table holds for the kernel's region: the pointer to the
    /// kernel's middle table for it.
    kernel_pointer: u64,
}

impl PageTable {
    /// `domain`'s page table, with its own row alone and the kernel's code from
    /// [`KERNEL_AT`](crate::address::KERNEL_AT). Refused if it does not fit its
    /// [`PAGE_TABLE_PAGES`] pages.
    pub fn of(domain: Domain) -> Result<PageTable, Unfit> {
        PageTable::bounded(domain, crate::address::KERNEL_AT, PAGE_TABLE_PAGES)
    }

    /// The same, with the kernel's code from `kernel_at`, in `bound` pages; refused too if
    /// `kernel_at` is not on a page, gives a page a number no entry holds, or puts a page
    /// outside the kernel's region.
    fn bounded(domain: Domain, kernel_at: usize, bound: usize) -> Result<PageTable, Unfit> {
        let start = Start::new(kernel_at)?;
        let plan = Plan::of(domain, start, bound)?;
        // The kernel's region's lower tables are a kernel's, in every domain's table, from
        // its middle table, where that kernel's own plan places it: a kernel's own, and a
        // user domain's entering hart's kernel's.
        let kernel_pointer = Page::of(Holds::PageTable {
            domain: kernel_of(domain),
            nth: KERNEL_MIDDLE,
        })
        .map(|page| pointer(start, page))
        .ok_or(Unfit::NoSuchPage(KERNEL_MIDDLE))?;
        Ok(PageTable {
            domain,
            start,
            plan,
            kernel_pointer,
        })
    }

    /// Every entry of page `nth` of the table, in order: the words the machine walks.
    pub fn page(&self, nth: usize) -> Result<[u64; ENTRIES], Unfit> {
        let mut words = [0; ENTRIES];
        self.page_into(nth, &mut words)?;
        Ok(words)
    }

    /// The same page made in place, into `words`, every entry of which it writes, the
    /// zeros among them, whatever they held before. Boot builds each table this way: a
    /// page of words handed back by value is moved through the stack more than once in
    /// the unoptimised build (`records/briefs/95`), and one made in place is not moved.
    pub fn page_into(&self, nth: usize, words: &mut [u64; ENTRIES]) -> Result<(), Unfit> {
        let kind = self.plan.kind(nth).ok_or(Unfit::NoSuchPage(nth))?;
        *words = [0; ENTRIES];
        match kind {
            Kind::Unused => {}
            Kind::Root => {
                for region in Region::ALL {
                    let word = match self.plan.middle(region) {
                        Some(middle) => pointer(self.start, self.table_page(middle)?),
                        None if region == Region::Kernel => self.kernel_pointer,
                        None => continue,
                    };
                    put(words, region.entry(), word)?;
                }
            }
            Kind::Middle(lower) => {
                for k in 0..lower.lasts() {
                    let to = self.table_page(lower.last(k).ok_or(Unfit::Overflow)?)?;
                    let entry = lower.entry(k).ok_or(Unfit::Overflow)?;
                    put(words, entry, pointer(self.start, to))?;
                }
            }
            Kind::Last(region, lower, k) => {
                let entry = lower.entry(k).ok_or(Unfit::Overflow)?;
                for page in in_entry(region, self.domain, entry) {
                    let mapped = mapping_in(region, self.domain, self.start, page);
                    let Some(mapping) = mapped else {
                        continue;
                    };
                    let (its_entry, index) =
                        within(region, mapping.address()).ok_or(Unfit::Overflow)?;
                    if its_entry == entry {
                        put(words, index, leaf(self.start, page, mapping))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Page `nth` of this domain's page table.
    fn table_page(&self, nth: usize) -> Result<Page, Unfit> {
        Page::of(Holds::PageTable {
            domain: self.domain,
            nth,
        })
        .ok_or(Unfit::NoSuchPage(nth))
    }
}

/// Puts `word` at entry `index` of `words`.
fn put(words: &mut [u64; ENTRIES], index: usize, word: u64) -> Result<(), Unfit> {
    *words.get_mut(index).ok_or(Unfit::Overflow)? = word;
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
