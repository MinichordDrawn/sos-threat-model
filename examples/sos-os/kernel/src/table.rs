//! Every domain's page table, built into its pages at boot from `parts`. `spaces.md`, "Code
//! and page tables become real" and "What each domain can touch"; `harts.md`, "Boot": boot
//! builds the fifteen page tables, the four harts' kernels', the six user domains' and the
//! machine's program's five pieces' (`records/briefs/133`), each from
//! `parts`' words into that domain's page table's pages. Each hart begins under its own
//! kernel's, and boot itself never walks a table: it runs with translation off throughout
//! (`harts.md`, "The harts"). Every hart's kernel's table is a real thing, which boot copies
//! to the references after it is built, and the members compare (`harts.md`, step 8).
//!
//! Every owner's pieces run in user mode, so every user domain's page table holds that
//! domain's own row and no other, and so does every hart's kernel's: `parts` builds each
//! domain's table with its own row alone, and there is no other to hand it.
//!
//! Every entry of every page of every table is written, the ones `parts` gives as zero
//! among them, so nothing the memory held before is walked. Each page is put whole, through
//! the one routine, each entry a little-endian word as the machine reads it.
//!
//! [`build`] is the one way to build a table, and it builds all of them: there is no way
//! to build one alone. It is handed the [`Filled`] that only boot's fill gives, so it cannot
//! come before the fill, nor without it. What it gives back when every page of every table
//! is written is a [`Built`], which nothing else makes. Boot's copy to the references is
//! handed one, so it cannot come before every table is whole.

use crate::boot::Filled;
use sos_pages::pages::{put, Pages, Unput};
use sos_pages::place::Place;
use sos_parts::address::{ENTRIES, ENTRY_LEN};
use sos_parts::domain::{Domain, DOMAINS};
use sos_parts::page::{PAGE_LEN, PAGE_TABLE_PAGES};
use sos_parts::page_table::{PageTable, Unfit};

/// Why the page tables were not built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// `parts` refused this domain's table.
    Unfit(Domain, Unfit),
    /// A page of a table could not be written.
    Unput(Unput),
}

/// That every domain's page table is built whole into its pages, the four harts' kernels',
/// the six user domains' and the program's five pieces': what boot's copy to the references is handed. Only [`build`]
/// makes one, and the copy uses it up.
#[derive(Debug, PartialEq, Eq)]
pub struct Built(());

/// How many page tables [`build`] builds, which boot's line says: one for each domain of
/// `parts`. A test holds it to the tables `build` writes.
pub const TABLES: usize = DOMAINS;

/// Builds every domain's page table into its pages, in the order of `Domain::all`, each with
/// its own row and no owner's, once every other name's place is filled, which `_filled`
/// shows. Says so with a [`Built`] once every page of every table is written, and gives back
/// the first refusal otherwise; the pages before it are written.
///
/// It takes the [`Filled`] that only boot's fill gives, so the tables cannot be built
/// before the fill, nor without it:
///
/// ```compile_fail,E0061
/// let mut pages = sos_pages::fake::Tables::filled(0);
/// let _ = sos_kernel::table::build(&mut pages);
/// ```
///
/// and with the fill's before it, it builds:
///
/// ```
/// use sos_kernel::boot::Filled;
/// fn after_the_fill(pages: &mut sos_pages::fake::Tables, filled: Filled) {
///     assert!(sos_kernel::table::build(pages, filled).is_ok());
/// }
/// ```
pub fn build(pages: &mut dyn Pages, _filled: Filled) -> Result<Built, Unbuilt> {
    for domain in Domain::all() {
        build_one(pages, domain)?;
    }
    Ok(Built(()))
}

/// Writes every page of `domain`'s table. Private: only [`build`] calls it, for every
/// domain. Each page's words are made in place, by `PageTable::page_into`, into one page of
/// words held here, and not handed back by value: in the unoptimised build a page handed
/// back is moved through boot's stack more than once (`records/briefs/95`).
fn build_one(pages: &mut dyn Pages, domain: Domain) -> Result<(), Unbuilt> {
    let unfit = |unfit| Unbuilt::Unfit(domain, unfit);
    let table = PageTable::of(domain).map_err(unfit)?;
    let mut words = [0; ENTRIES];
    for nth in 0..PAGE_TABLE_PAGES {
        table.page_into(nth, &mut words).map_err(unfit)?;
        let place = Place::of_table(domain, nth).ok_or(unfit(Unfit::NoSuchPage(nth)))?;
        let mut bytes = [0; PAGE_LEN];
        let (entries, _) = bytes.as_chunks_mut::<ENTRY_LEN>();
        for (word, at) in words.iter().zip(entries) {
            *at = word.to_le_bytes();
        }
        put(pages, place, &bytes).map_err(Unbuilt::Unput)?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
