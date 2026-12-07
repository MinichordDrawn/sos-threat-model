//! The tests of building every domain's page table, over the tests' pages filled with noise
//! first: bytes no entry of any table holds. Each fills the names' places first, as boot
//! does, since building is handed what only the fill gives. Every domain is the four harts'
//! kernels, the six user domains and the machine's program's five pieces, written out here
//! from `harts.md`, "Boot", and `records/briefs/133`: boot builds fifteen page tables, the
//! four kernels', the six user domains' and the five pieces'.

extern crate alloc;

use super::*;
use crate::boot::fill;
use crate::description::where_1280_mib_puts_it;
use alloc::vec::Vec;
use sos_pages::apart::Apart;
use sos_pages::fake::{Short, Tables};
use sos_pages::pages::{Key, Lying};
use sos_parts::address::{ENTRIES, KERNEL_AT};
use sos_parts::leave::Leave;
use sos_parts::map::Name;
use sos_parts::page::{Holds, Page};
use sos_parts::program::Piece;
use sos_types::{Hart, Seat, Third};

/// How many bytes a block has, written down from `harts.md`: 64 MiB.
const BLOCK: usize = 64 * 1024 * 1024;

/// Bytes no page of a table holds once built, to fill memory with before the build.
const NOISE: u8 = 0xEE;

/// Memory of every byte `noise`, with every name's place filled as boot fills it, and the
/// fill's word for it.
fn filled(noise: u8) -> (Tables, Filled) {
    let mut pages = Tables::filled(noise);
    let filled = fill(&mut pages, where_1280_mib_puts_it().unwrap()).unwrap();
    (pages, filled)
}

/// The words of page `nth` of `domain`'s table, as the pages hold them, low byte first.
fn held(pages: &Tables, domain: Domain, nth: usize) -> [u64; ENTRIES] {
    let bytes = pages.kept_of(Place::of_table(domain, nth).unwrap().page());
    core::array::from_fn(|i| {
        u64::from_le_bytes(
            bytes[i * ENTRY_LEN..(i + 1) * ENTRY_LEN]
                .try_into()
                .unwrap(),
        )
    })
}

/// Every domain whose table boot builds, in boot's order, written out: the kernels of H0,
/// H1, H2 and H3, then the six user domains, and then the program's five pieces, its step
/// first and its observers in seat order.
fn built_by_boot() -> impl Iterator<Item = Domain> {
    let pieces = [
        Piece::Step,
        Piece::Observer(Seat::Coordinator),
        Piece::Observer(Seat::Member(Third::Zero)),
        Piece::Observer(Seat::Member(Third::One)),
        Piece::Observer(Seat::Member(Third::Two)),
    ];
    [Hart::H0, Hart::H1, Hart::H2, Hart::H3]
        .into_iter()
        .map(Domain::HartKernel)
        .chain(Domain::users())
        .chain(pieces.map(Domain::Program))
}

/// Holds every page of every domain's table in `pages` to the words `parts` gives it, each
/// with its own row alone.
fn every_table_is_what_parts_gives(pages: &Tables) {
    for domain in built_by_boot() {
        let table = PageTable::of(domain).unwrap();
        for nth in 0..PAGE_TABLE_PAGES {
            assert_eq!(
                held(pages, domain, nth),
                table.page(nth).unwrap(),
                "{domain:?} page {nth}"
            );
        }
    }
}

#[test]
fn every_entry_of_every_page_of_every_domain_s_table_is_what_parts_gives_low_byte_first() {
    for noise in [NOISE, !NOISE] {
        let (mut pages, filled) = filled(noise);
        assert_eq!(build(&mut pages, filled), Ok(Built(())));
        every_table_is_what_parts_gives(&pages);
    }
}

#[test]
fn every_page_of_every_table_is_written_and_no_page_that_is_not_a_table_s() {
    let (mut pages, filled) = filled(NOISE);
    let before = pages.clone();
    build(&mut pages, filled).unwrap();
    let (mut tables, mut not_built) = (0, 0);
    for page in Page::all() {
        // Boot builds the tables of the four harts' kernels, of the six user domains and of
        // the program's five pieces, and writes no other page: not boot's.
        let built = match page.holds() {
            Holds::PageTable { domain, .. } => built_by_boot().any(|built| built == domain),
            _ => false,
        };
        if built {
            assert_ne!(pages.kept_of(page), before.kept_of(page), "{page:?}");
            tables += 1;
        } else {
            assert_eq!(pages.kept_of(page), before.kept_of(page), "{page:?}");
            not_built += usize::from(matches!(page.holds(), Holds::PageTable { .. }));
        }
    }
    assert_eq!(tables, 15 * PAGE_TABLE_PAGES);
    assert_eq!(not_built, 0);
}

/// Memory that keeps, in order, every page it is asked for to write.
struct Recording {
    pages: Tables,
    asked: Vec<Page>,
}

impl Pages for Recording {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.pages.read(place)
    }

    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
        self.asked.push(place.page());
        self.pages.place(place, key)
    }

    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.pages.pair(apart, key)
    }
}

#[test]
fn boot_builds_the_four_kernels_tables_then_the_users_then_the_pieces_each_page_once_in_order() {
    let (pages, filled) = filled(NOISE);
    let mut recording = Recording {
        pages,
        asked: Vec::new(),
    };
    build(&mut recording, filled).unwrap();
    let want: Vec<Page> = built_by_boot()
        .flat_map(|domain| (0..PAGE_TABLE_PAGES).map(move |nth| (domain, nth)))
        .map(|(domain, nth)| Page::of(Holds::PageTable { domain, nth }).unwrap())
        .collect();
    assert_eq!(recording.asked, want);
    assert_eq!(want.len(), 15 * 19);
}

#[test]
fn the_number_of_tables_boot_says_it_built_is_the_number_it_builds() {
    assert_eq!(TABLES, built_by_boot().count());
    assert_eq!(TABLES, 15);
    let (pages, filled) = filled(NOISE);
    let mut recording = Recording {
        pages,
        asked: Vec::new(),
    };
    build(&mut recording, filled).unwrap();
    assert_eq!(recording.asked.len(), TABLES * PAGE_TABLE_PAGES);
}

#[test]
fn each_hart_s_kernel_s_table_as_built_runs_its_own_code_where_every_kernel_is_linked() {
    let (mut built, filled) = filled(NOISE);
    build(&mut built, filled).unwrap();
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let code = |nth| {
            Page::of(Holds::Code {
                domain: kernel,
                nth,
            })
            .unwrap()
        };
        assert_eq!(
            walk(&built, kernel, KERNEL_AT),
            Some((code(0), READ | RUN)),
            "{hart:?}"
        );
        // The last page of its instructions, the 96th, to run; the first and the last of
        // its read-only data, the 97th and the 128th, to read alone (`records/briefs/63`).
        assert_eq!(
            walk(&built, kernel, KERNEL_AT + 95 * PAGE_LEN),
            Some((code(95), READ | RUN)),
            "{hart:?}"
        );
        for nth in [112, 127] {
            assert_eq!(
                walk(&built, kernel, KERNEL_AT + nth * PAGE_LEN),
                Some((code(nth), READ)),
                "{hart:?} {nth}"
            );
        }
    }
}

/// Every hart's kernel's table is a real thing, named, which boot builds and then copies to
/// the references (`harts.md`, step 8): on each lies its own name, from its first page, and
/// no other.
#[test]
fn on_each_hart_s_kernel_s_table_lies_its_own_name_and_no_other() {
    let mut names = 0;
    let mut kernels = [0; 4];
    for name in Name::all() {
        let page = Place::of(name).page();
        if let Holds::PageTable {
            domain: Domain::HartKernel(hart),
            nth,
        } = page.holds()
        {
            assert_eq!(nth, 0, "{name:?}");
            assert!(matches!(name, Name::Fixed(_)), "{name:?}");
            let real = name.real().map(|real| real.domain());
            assert_eq!(real, Some(Domain::HartKernel(hart)), "{name:?}");
            kernels[hart.index()] += 1;
        }
        names += 1;
    }
    assert!(names > 0);
    assert_eq!(kernels, [1; 4]);
}

// What the machine fixes of an Sv39 entry, from the privileged specification, written here
// and not taken from the code under test: valid; read, write and run, any of which makes it
// a leaf; for user mode; and the page number above the ten bits of flags. An address splits
// into a page's twelve bits and nine bits of index for each of the three levels.
const VALID: u64 = 1 << 0;
const READ: u64 = 1 << 1;
const WRITE: u64 = 1 << 2;
const RUN: u64 = 1 << 3;
const USER: u64 = 1 << 4;
const FLAGS_LEN: u32 = 10;
const PAGE_BITS: u32 = 12;
const INDEX_BITS: u32 = 9;

/// Walks `address` through `domain`'s page table as the pages hold it once built, as the
/// machine walks it: three levels down from its first table, each pointer followed to the
/// page of a table it names. Gives the page the leaf names and the leaf's bits to read,
/// write, run and for user mode, or `None` where the machine would fault. A leaf above the
/// last level, or a pointer to a page that holds no table, fails the test.
fn walk(pages: &Tables, domain: Domain, address: usize) -> Option<(Page, u64)> {
    let mut table = (domain, sos_parts::page_table::ROOT);
    for level in [2, 1, 0] {
        let index = (address >> (PAGE_BITS + INDEX_BITS * level)) & ((1 << INDEX_BITS) - 1);
        let entry = held(pages, table.0, table.1)[index];
        if entry & VALID == 0 {
            return None;
        }
        let named = usize::try_from(entry >> FLAGS_LEN).unwrap() << PAGE_BITS;
        // The page of the order there: its block of 64 MiB from the kernel's start, and its
        // number in that block.
        let from = named - KERNEL_AT;
        let page = Page::at(from % BLOCK / PAGE_LEN).unwrap();
        assert_eq!(page.block().offset(), from / BLOCK * BLOCK, "{named:#x}");
        if entry & (READ | WRITE | RUN) != 0 {
            assert_eq!(level, 0, "a large page at {address:#x}");
            return Some((page, entry & (READ | WRITE | RUN | USER)));
        }
        let lower = match page.holds() {
            Holds::PageTable { domain, nth } => Some((domain, nth)),
            _ => None,
        };
        assert!(lower.is_some(), "{address:#x}: a pointer to {page:?}");
        table = lower.unwrap();
    }
    None
}

#[test]
fn each_hart_s_kernel_s_table_holds_its_own_row_alone() {
    // Read back from the table as `build` built it, walked as the machine walks it, at every
    // page's one address in the table's region: exactly that kernel's own leave on that
    // page, from `harts.md`'s row of what each kernel can touch, for supervisor mode and
    // never to run, and no owner's.
    let (mut built, filled) = filled(NOISE);
    build(&mut built, filled).unwrap();
    for kernel in Domain::hart_kernels() {
        let mut given = 0;
        for page in Page::all() {
            let Some(address) = page.table_address() else {
                continue;
            };
            let want = match kernel.leave(page) {
                Leave::None => None,
                Leave::Read => Some((page, READ)),
                Leave::ReadWrite => Some((page, READ | WRITE)),
            };
            let walked = walk(&built, kernel, address.get());
            assert_eq!(walked, want, "{kernel:?} {page:?}");
            given += usize::from(walked.is_some());
        }
        assert!(given > 0, "{kernel:?}");
        // So no owner's write is the kernel's: each owner's own answers, a member's copy and
        // a member's references are read-only to it, as built.
        let mut owners_only = 0;
        for page in Page::all() {
            let owners_write = Domain::users().any(|owner| owner.leave(page) == Leave::ReadWrite);
            let kernel_writes = kernel.leave(page) == Leave::ReadWrite;
            if owners_write && !kernel_writes {
                let address = page.table_address().unwrap().get();
                let bits = walk(&built, kernel, address).map(|(_, bits)| bits);
                assert!(
                    bits.is_none_or(|bits| bits & WRITE == 0),
                    "{kernel:?} {page:?}"
                );
                owners_only += 1;
            }
        }
        assert!(owners_only > 0, "{kernel:?}");
    }
}

/// How a memory refuses the write of one page.
#[derive(Clone, Copy, Debug)]
enum Refusal {
    /// It has no bytes there.
    NoPlace,
    /// It gives the place in memory too short for it, which the routines refuse.
    Short,
}

/// Memory with every domain's table whole that refuses the write of one page of one, by
/// `how`.
struct Refusing {
    pages: Tables,
    short: Short,
    at: Page,
    how: Refusal,
}

impl Pages for Refusing {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.pages.read(place)
    }

    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
        match (place.page() == self.at, self.how) {
            (false, _) => self.pages.place(place, key),
            (true, Refusal::NoPlace) => None,
            (true, Refusal::Short) => self.short.place(place, key),
        }
    }

    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.pages.pair(apart, key)
    }
}

#[test]
fn a_write_refused_at_any_one_page_of_any_table_gives_no_built() {
    let mut refused = 0;
    for domain in built_by_boot() {
        for nth in 0..PAGE_TABLE_PAGES {
            let place = Place::of_table(domain, nth).unwrap();
            for how in [Refusal::NoPlace, Refusal::Short] {
                let (pages, filled) = filled(NOISE);
                let mut pages = Refusing {
                    pages,
                    short: Short::of(9, NOISE),
                    at: place.page(),
                    how,
                };
                let built = build(&mut pages, filled);
                match how {
                    Refusal::NoPlace => assert_eq!(
                        built,
                        Err(Unbuilt::Unput(Unput::NoPlace(place))),
                        "{domain:?} page {nth}"
                    ),
                    Refusal::Short => assert!(
                        matches!(built, Err(Unbuilt::Unput(Unput::Refused(at, _))) if at == place),
                        "{domain:?} page {nth}: {built:?}"
                    ),
                }
                refused += 1;
            }
        }
    }
    assert_eq!(refused, 15 * PAGE_TABLE_PAGES * 2);
}
