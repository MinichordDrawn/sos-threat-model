//! The page table's tests, on the host.
//!
//! Everything the machine fixes is written down here, from the RISC-V privileged
//! specification's Sv39 and the emulator's machine, and not taken from the code under
//! test: how long a page and an entry are, how many entries a table has, how an address
//! splits into indices, the place of every bit of an entry, and which entry of a first
//! table covers the machine's memory. With those alone the words are walked as the
//! machine walks them, from each domain's first table, and every entry that is not zero is
//! held to what the data gives: the pages, their addresses, and each domain's leave and own
//! pages, said again here apart from the code.

extern crate alloc;

use super::entry::Start;
use super::plan::Kind;
use super::{mappings, mappings_at, Access, Mode, PageTable, Unfit, KERNEL_MIDDLE, ROOT};
use crate::address::{Region, CODE_AT, KERNEL_AT, PAGES_END, STACK_AT};
use crate::domain::{Domain, DOMAINS, HART_KERNELS, USER_DOMAINS};
use crate::input::CopyId;
use crate::leave::{Leave, Own};
use crate::page::{Boot, Holds, Page, Stored, PAGES, PAGE_TABLE_PAGES};
use crate::real::Real;
use crate::tables::{Doing, KERNEL_PART};
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use sos_types::{Hart, Seat, Side, Third};

// What the machine fixes, written down here.

/// How many low bits of an address are its place in a page: a page is 4 KiB.
const PAGE_BITS: u32 = 12;

/// How many bytes a page has.
const PAGE: usize = 1 << PAGE_BITS;

/// How many bytes an entry has: eight.
const ENTRY: usize = 8;

/// How many bits of an address index a table at each level: nine.
const INDEX_BITS: u32 = 9;

/// How many entries a table has: a page of entries, one for each index.
const TABLE: usize = 1 << INDEX_BITS;

/// How many levels Sv39 walks: a first table, a middle one and a last-level one.
const LEVELS: u32 = 3;

/// How many bytes of addresses one entry of a first table covers: a gigabyte.
const REGION: usize = 1 << (PAGE_BITS + 2 * INDEX_BITS);

const _: () = assert!(TABLE * ENTRY == PAGE, "a table is a page of entries");

// An entry's bits, from the specification's Sv39 page-table entry: valid, read, write,
// execute (run, here), user, global, accessed, dirty; two bits for software; the page
// number in the next forty-four; ten reserved bits above it.
const VALID: u64 = 1 << 0;
const READ: u64 = 1 << 1;
const WRITE: u64 = 1 << 2;
const RUN: u64 = 1 << 3;
const USER: u64 = 1 << 4;
const GLOBAL: u64 = 1 << 5;
const ACCESSED: u64 = 1 << 6;
const DIRTY: u64 = 1 << 7;

/// The two bits the specification leaves to software. This system uses neither.
const SOFTWARE: u64 = 0b11 << 8;

/// Where an entry's page number begins.
const NUMBER_AT: u32 = 10;

/// How many bits an entry's page number has.
const NUMBER_BITS: u32 = 44;

/// The ten bits below the page number: the flags.
const FLAGS: u64 = (1 << NUMBER_AT) - 1;

/// The bits above the page number, which must be zero.
const RESERVED: u64 = !((1 << (NUMBER_AT + NUMBER_BITS)) - 1);

/// The bits that say what a leaf gives.
const GIVES: u64 = READ | WRITE | RUN | USER;

/// Where the emulator's machine's memory begins.
const MEMORY: usize = 0x8000_0000;

/// Which entry of a first table covers each region. The kernel's is the one the machine's
/// memory begins in, which the machine fixes; the table's is the entry below it, and a user
/// domain's own the first of all, as `spaces.md`, "Addresses", has them.
const KERNEL_REGION: usize = MEMORY / REGION;
const TABLE_REGION: usize = KERNEL_REGION - 1;
const OWN_REGION: usize = TABLE_REGION - 1;

const _: () = assert!(KERNEL_REGION == 2 && TABLE_REGION == 1 && OWN_REGION == 0);

/// How many bytes a block has, as `harts.md`, "A stray write, on four harts", has it: the
/// pages whose numbers agree above bit 13.
const BLOCK: usize = PAGE << 14;

/// The block a page lies in, as `harts.md` and `records/briefs/73`, `80` and `83` have them,
/// from what it holds: 0 for boot's pages and each hart's kernel's page table; 1 for every
/// stored thing and every reference; 2 on for each user domain's stack, in their order; and
/// 8 on for each hart, in the order of the harts: its kernel's code, stack and the page below
/// it, and the code and page table of each user domain it enters, whose kernel [`kernel_of`]
/// writes out.
fn block_of(page: Page) -> usize {
    match page.holds() {
        Holds::Boot(_)
        | Holds::PageTable {
            domain: Domain::HartKernel(_),
            ..
        } => 0,
        Holds::Stored(_) | Holds::Reference { .. } => 1,
        Holds::Stack {
            domain: Domain::HartKernel(hart),
            ..
        }
        | Holds::HartGuard(hart) => 8 + hart.index(),
        Holds::Stack {
            domain: Domain::Program(piece),
            ..
        } => {
            14 + crate::program::Piece::ALL
                .iter()
                .position(|p| *p == piece)
                .unwrap()
        }
        Holds::Stack { domain, .. } => 2 + Domain::users().position(|d| d == domain).unwrap(),
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => match kernel_of(domain) {
            Domain::HartKernel(hart) => 8 + hart.index(),
            Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => {
                unreachable!("{domain:?}")
            }
        },
        Holds::Program(crate::page::ProgramStored::Value) => 13,
        Holds::Program(_) | Holds::ProgramReference { .. } => 12,
    }
}

/// How many blocks hold pages, written out: boot's, the stored things', six user stacks',
/// four harts', and the program's stored things', its value's and its five pieces' stacks'.
const BLOCKS: usize = 19;

/// The flags of every kind of entry the code builds, written out: a pointer; then a leaf
/// to read, to read and write and to run, for supervisor mode; then the same for user mode.
/// Every leaf has accessed and dirty set.
const KINDS: [u64; 7] = [0x01, 0xC3, 0xC7, 0xCB, 0xD3, 0xD7, 0xDB];

/// A start of the kernel's code from which its code and stack cross from one block of
/// 2 MiB into the next, so that its region needs two last-level tables.
const ACROSS: usize = 0x8038_0000;

/// Every page of every domain's page table, as built, each with its own row alone, the harts'
/// kernels' among them. The memory the walk reads. The tables are on the heap: fifteen tables
/// of nineteen pages each are more than a test's stack holds.
struct Machine {
    kernel_at: usize,
    // The type holds the number of entries the code builds in a page to the machine's.
    tables: Vec<[[u64; TABLE]; PAGE_TABLE_PAGES]>,
}

/// How many page tables the machine holds: one for each domain, the four harts' kernels, the
/// six user domains and the program's five.
const OWNERS: usize = DOMAINS;

const _: () = assert!(OWNERS == HART_KERNELS + USER_DOMAINS + 5);

/// Every domain with a page table: every domain.
fn owners() -> impl Iterator<Item = Domain> {
    Domain::all()
}

/// A domain's number in [`owners`], its number in [`Domain::all`].
fn number(domain: Domain) -> usize {
    owners().position(|other| other == domain).unwrap()
}

/// The kernel whose lower tables a domain's table holds for the kernel's region, as
/// `harts.md`, "What each kernel can touch", has it: each kernel's table its own, and every
/// user domain's first table points at the lower tables of the kernel of the one hart that
/// enters it, written out here from `protocol.md`'s "Who is where" and the step table.
fn kernel_of(domain: Domain) -> Domain {
    let row = crate::tables::Row::all().next().unwrap();
    let entering = match domain {
        Domain::HartKernel(_) => return domain,
        Domain::Observer(Seat::Coordinator) => Hart::H0,
        Domain::Observer(Seat::Member(Third::Zero)) => Hart::H1,
        Domain::Observer(Seat::Member(Third::One)) => Hart::H2,
        Domain::Observer(Seat::Member(Third::Two)) => Hart::H3,
        Domain::Step(doing) if doing == Doing::new(row, Side::A) => Hart::H0,
        Domain::Step(_) => Hart::H2,
        // The program's: its coordinator on H0, each member on its hart, its step on H2.
        Domain::Program(crate::program::Piece::Observer(seat)) => {
            return kernel_of(Domain::Observer(seat))
        }
        Domain::Program(crate::program::Piece::Step) => Hart::H2,
    };
    Domain::HartKernel(entering)
}

/// Where a kernel's own page, its code or its stack, is mapped in the kernel's region, with
/// the kernel's code from `kernel_at`: where boot's page of the same kind and number lies,
/// which is where every kernel is linked (`harts.md`, "The harts").
fn linked_at(kernel_at: usize, page: Page) -> usize {
    let boot = |holds| physical(kernel_at, Page::of(holds).unwrap());
    match page.holds() {
        Holds::Code {
            domain: Domain::HartKernel(_),
            nth,
        } => boot(Holds::Boot(Boot::Code(nth))),
        Holds::Stack {
            domain: Domain::HartKernel(_),
            nth,
        } => boot(Holds::Boot(Boot::Stack(nth))),
        _ => physical(kernel_at, page),
    }
}

/// `domain`'s table, with the kernel's code from `kernel_at`, in its bound.
fn built(domain: Domain, kernel_at: usize) -> Result<PageTable, Unfit> {
    PageTable::bounded(domain, kernel_at, PAGE_TABLE_PAGES)
}

/// Where page `page` lies in the machine's memory: its number in the order, in pages of the
/// machine's length, from the start of the kernel's code, in its block.
fn physical(kernel_at: usize, page: Page) -> usize {
    kernel_at + block_of(page) * BLOCK + page.number() * PAGE
}

/// The first address of a region, by its entry of a first table.
fn start_of(region: usize) -> usize {
    region * REGION
}

/// Which entry of a first table covers `address`.
fn region_of(address: usize) -> usize {
    address >> (PAGE_BITS + 2 * INDEX_BITS)
}

/// The address an entry names: its page number, as a place in memory.
fn named(entry: u64) -> usize {
    usize::try_from(entry >> NUMBER_AT).unwrap() << PAGE_BITS
}

/// Whether `entry` is a pointer to a lower table: valid, and neither read nor run.
fn is_pointer(entry: u64) -> bool {
    entry & VALID != 0 && entry & (READ | RUN) == 0
}

impl Machine {
    fn new(kernel_at: usize) -> Machine {
        let mut tables = vec![[[0; TABLE]; PAGE_TABLE_PAGES]; OWNERS];
        for domain in owners() {
            let table = built(domain, kernel_at).unwrap();
            for (nth, page) in tables[number(domain)].iter_mut().enumerate() {
                *page = table.page(nth).unwrap();
            }
        }
        Machine { kernel_at, tables }
    }

    /// The page table, its owner and which of its pages, that the word at `at` lies in.
    /// The walk reads nothing but page tables.
    fn table_of(&self, at: usize) -> (Domain, usize) {
        let from = at - self.kernel_at;
        let page = Page::at(from % BLOCK / PAGE).unwrap();
        assert_eq!(
            block_of(page),
            from / BLOCK,
            "{at:#x} is no page of the order"
        );
        let table = match page.holds() {
            Holds::PageTable { domain, nth } => Some((domain, nth)),
            _ => None,
        };
        assert!(table.is_some(), "{at:#x}, in {page:?}, is no page table");
        assert_eq!(at % ENTRY, 0, "{at:#x} is not on an entry");
        table.unwrap()
    }

    /// The word at `at` in the machine's memory.
    fn word(&self, at: usize) -> u64 {
        let (domain, nth) = self.table_of(at);
        self.tables[number(domain)][nth][(at % PAGE) / ENTRY]
    }

    /// Where `domain`'s first table lies.
    fn root(&self, domain: Domain) -> usize {
        let page = Page::of(Holds::PageTable { domain, nth: ROOT }).unwrap();
        physical(self.kernel_at, page)
    }

    /// Walks `address` through `domain`'s page table as the machine does, three levels
    /// down from its first table, and gives the address the leaf names and the leaf's
    /// bits, or `None` where the machine would fault. Anything the machine would take
    /// as a large page, or that is reserved, fails the test.
    fn walk(&self, domain: Domain, address: usize) -> Option<(usize, u64)> {
        let mut table = self.root(domain);
        for level in (0..LEVELS).rev() {
            let index = (address >> (PAGE_BITS + INDEX_BITS * level)) & (TABLE - 1);
            let entry = self.word(table + index * ENTRY);
            if entry & VALID == 0 {
                assert_eq!(entry, 0, "an entry not valid is not zero: {entry:#x}");
                return None;
            }
            assert_eq!(entry & RESERVED, 0, "{entry:#x}");
            assert_eq!(entry & GLOBAL, 0, "a global entry: {entry:#x}");
            assert_eq!(entry & SOFTWARE, 0, "{entry:#x}");
            assert!(entry & WRITE == 0 || entry & READ != 0, "{entry:#x}");
            if !is_pointer(entry) {
                assert_eq!(level, 0, "a large page: {entry:#x} for {address:#x}");
                assert_eq!(entry & (ACCESSED | DIRTY), ACCESSED | DIRTY, "{entry:#x}");
                assert!(entry & WRITE == 0 || entry & RUN == 0, "{entry:#x}");
                return Some((named(entry) + (address & (PAGE - 1)), entry & GIVES));
            }
            assert_eq!(
                entry & FLAGS,
                VALID,
                "a pointer with other bits: {entry:#x}"
            );
            assert_ne!(level, 0, "a pointer at the last level: {entry:#x}");
            table = named(entry);
        }
        unreachable!()
    }

    /// Every entry that is not zero reached from `domain`'s first table, by every pointer,
    /// with the lowest address its place covers and its level. Every table a pointer names
    /// is `domain`'s own, but for the kernel's region, where it is the kernel's, and has an
    /// entry that is not zero.
    fn reached(&self, domain: Domain) -> Found {
        let mut found = Found::new();
        let mut tables = Tables::new();
        tables.push((self.root(domain), LEVELS - 1, 0));
        while let Some((table, level, base)) = tables.pop() {
            if level < LEVELS - 1 {
                let whose = if region_of(base) == KERNEL_REGION {
                    kernel_of(domain)
                } else {
                    domain
                };
                let (owner, _) = self.table_of(table);
                assert_eq!(owner, whose, "{domain:?}: a table at {table:#x}");
            }
            let mut entries = 0;
            for index in 0..TABLE {
                let entry = self.word(table + index * ENTRY);
                if entry == 0 {
                    continue;
                }
                entries += 1;
                let address = base + (index << (PAGE_BITS + INDEX_BITS * level));
                found.add((address, level, entry));
                if is_pointer(entry) && level > 0 {
                    tables.push((named(entry), level - 1, address));
                }
            }
            assert!(entries > 0, "{domain:?}: an empty table at {table:#x}");
        }
        found
    }

    /// Every leaf reached from `domain`'s first table, each walked from the first table as
    /// the machine would: the address it maps, the address in memory it names, and what it
    /// gives, in order of address. An entry that is not zero and is neither a pointer above
    /// the last level nor a leaf at it fails the walk.
    fn leaves(&self, domain: Domain) -> Expected {
        let mut leaves = Expected::empty();
        for (address, level, entry) in self.reached(domain).list() {
            if is_pointer(*entry) && *level > 0 {
                continue;
            }
            let (at, gives) = self.walk(domain, *address).unwrap();
            leaves.add(*address, at, gives);
        }
        leaves.sorted()
    }
}

/// How many entries that are not zero a domain's table can have: a leaf for each
/// mapping, and pointers.
const FOUND: usize = MAPPINGS + TABLE;

/// Entries reached from a first table: the lowest address each covers, its level, and
/// the word. On the heap: with the program's pages, two of these and two of [`Expected`]
/// are more than a test's thread's stack holds.
struct Found {
    entries: Vec<(usize, u32, u64)>,
    count: usize,
}

impl Found {
    fn new() -> Found {
        Found {
            entries: vec![(0, 0, 0); FOUND],
            count: 0,
        }
    }

    fn add(&mut self, entry: (usize, u32, u64)) {
        self.entries[self.count] = entry;
        self.count += 1;
    }

    fn list(&self) -> &[(usize, u32, u64)] {
        &self.entries[..self.count]
    }
}

/// Tables still to go through, with the level of each and the lowest address it covers: a
/// stack of fixed size.
struct Tables {
    held: [(usize, u32, usize); 64],
    count: usize,
}

impl Tables {
    fn new() -> Tables {
        Tables {
            held: [(0, 0, 0); 64],
            count: 0,
        }
    }

    fn push(&mut self, table: (usize, u32, usize)) {
        self.held[self.count] = table;
        self.count += 1;
    }

    fn pop(&mut self) -> Option<(usize, u32, usize)> {
        self.count = self.count.checked_sub(1)?;
        Some(self.held[self.count])
    }
}

/// How many mappings a domain's table can have: each page at most once in each region.
const MAPPINGS: usize = 3 * PAGES;

/// What a domain's table should give, found by going through every page of the order:
/// each address it maps, the address in memory it names, and the leaf's bits, in order of
/// address.
struct Expected {
    mapped: Vec<(usize, usize, u64)>,
    count: usize,
}

impl Expected {
    fn empty() -> Expected {
        Expected {
            mapped: vec![(usize::MAX, 0, 0); MAPPINGS],
            count: 0,
        }
    }

    /// What the one function gives: every mapping of every page, by its address.
    fn of_mappings(domain: Domain, kernel_at: usize) -> Expected {
        let mut expected = Expected::empty();
        let start = Start::new(kernel_at).unwrap();
        for page in Page::all() {
            for mapping in mappings_at(domain, start, page).into_iter().flatten() {
                let access = match mapping.access() {
                    Access::Read => READ,
                    Access::ReadWrite => READ | WRITE,
                    Access::Run => READ | RUN,
                };
                let mode = match mapping.mode() {
                    Mode::Supervisor => 0,
                    Mode::User => USER,
                };
                expected.add(mapping.address(), physical(kernel_at, page), access | mode);
            }
        }
        expected.sorted()
    }

    /// What the tables of `spaces.md` give, said again from the data apart from the code.
    fn of_data(domain: Domain, kernel_at: usize) -> Expected {
        let user = if domain.is_user() { USER } else { 0 };
        let mut expected = Expected::empty();
        for page in Page::all() {
            let at = physical(kernel_at, page);
            // The kernel's region: its kernel's code and stack, its own for a hart's kernel
            // and a user domain's entering hart's kernel's, at the addresses every kernel
            // is linked to, for supervisor mode.
            match kernel_of(domain).own(page) {
                Some(Own::Code) => expected.add(linked_at(kernel_at, page), at, READ | RUN),
                Some(Own::ReadOnly) => expected.add(linked_at(kernel_at, page), at, READ),
                Some(Own::Stack) => expected.add(linked_at(kernel_at, page), at, READ | WRITE),
                None => {}
            }
            // The table's region: the domain's leave, its own row alone.
            if let Some(address) = page.table_address() {
                match domain.leave(page) {
                    Leave::None => {}
                    Leave::Read => expected.add(address.get(), at, READ | user),
                    Leave::ReadWrite => expected.add(address.get(), at, READ | WRITE | user),
                }
            }
            // A user domain's own region: its code and its stack.
            if let (true, Some(address)) = (domain.is_user(), page.own_address()) {
                match domain.own(page) {
                    Some(Own::Code) => expected.add(address.get(), at, READ | RUN | USER),
                    Some(Own::ReadOnly) => expected.add(address.get(), at, READ | USER),
                    Some(Own::Stack) => expected.add(address.get(), at, READ | WRITE | USER),
                    None => {}
                }
            }
        }
        expected.sorted()
    }

    fn sorted(mut self) -> Expected {
        self.mapped[..self.count].sort_unstable();
        for pair in self.mapped[..self.count].windows(2) {
            assert_ne!(pair[0].0, pair[1].0, "two pages at one address");
        }
        self
    }

    fn list(&self) -> &[(usize, usize, u64)] {
        &self.mapped[..self.count]
    }

    fn add(&mut self, address: usize, at: usize, bits: u64) {
        self.mapped[self.count] = (address, at, bits);
        self.count += 1;
    }

    /// What the table should give at `address`: the address in memory and the bits, or
    /// `None`.
    fn at(&self, address: usize) -> Option<(usize, u64)> {
        let mapped = &self.mapped[..self.count];
        let found = mapped.binary_search_by_key(&address, |(address, _, _)| *address);
        found.ok().map(|index| (mapped[index].1, mapped[index].2))
    }
}

/// Addresses to walk: the first and last page of every entry of a first table; every page
/// of the first four 2 MiB of the kernel's region and of a user domain's own, and of the
/// four from a block up; and in the table's region every page of the first four 2 MiB of
/// each block that holds pages, which hold every page of every block at both starts of the
/// kernel's code here.
fn addresses() -> impl Iterator<Item = usize> {
    let ends = (0..TABLE).flat_map(|entry| {
        let start = start_of(entry);
        [start, start + REGION - PAGE]
    });
    let near = |region: usize, blocks: usize| {
        (0..blocks).flat_map(move |block| {
            (0..4 * TABLE).map(move |nth| start_of(region) + block * BLOCK + nth * PAGE)
        })
    };
    ends.chain(near(KERNEL_REGION, 2))
        .chain(near(OWN_REGION, 2))
        .chain(near(TABLE_REGION, BLOCKS))
}

/// Both starts of the kernel's code the tests build from.
fn builds() -> [usize; 2] {
    [KERNEL_AT, ACROSS]
}

/// Walks every address of [`addresses`] through every domain's table and holds it to what
/// [`mappings`] gives, and gives how many were mapped.
fn walk_all(kernel_at: usize) -> usize {
    let machine = Machine::new(kernel_at);
    let mut mapped = 0;
    for domain in Domain::all() {
        let expected = Expected::of_mappings(domain, kernel_at);
        for address in addresses() {
            let walked = machine.walk(domain, address);
            let want = expected.at(address);
            assert_eq!(walked, want, "{domain:?} at {address:#x}");
            mapped += usize::from(walked.is_some());
        }
    }
    mapped
}

#[test]
fn the_kinds_written_out_are_the_specification_s_bits() {
    let leaf = VALID | ACCESSED | DIRTY;
    let want = [
        VALID,
        leaf | READ,
        leaf | READ | WRITE,
        leaf | READ | RUN,
        leaf | USER | READ,
        leaf | USER | READ | WRITE,
        leaf | USER | READ | RUN,
    ];
    assert_eq!(KINDS, want);
    assert_eq!(FLAGS, 0x3FF);
    assert_eq!(RESERVED, 0xFFC0_0000_0000_0000);
}

#[test]
fn every_kind_of_entry_the_code_builds_has_the_bits_the_specification_gives_it() {
    let mut seen = [0; KINDS.len()];
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for domain in Domain::all() {
            let data = Expected::of_data(domain, kernel_at);
            for (address, level, entry) in machine.reached(domain).list() {
                let (address, level, entry) = (*address, *level, *entry);
                let flags = entry & FLAGS;
                let kind = KINDS.iter().position(|kind| *kind == flags);
                assert!(kind.is_some(), "{domain:?} {address:#x}: {entry:#x}");
                let kind = kind.unwrap();
                assert_eq!(kind == 0, level > 0, "{domain:?} {address:#x}: {entry:#x}");
                assert_eq!(entry & RESERVED, 0, "{domain:?} {address:#x}: {entry:#x}");
                if level == 0 {
                    let (at, gives) = data.at(address).unwrap();
                    assert_eq!(flags, VALID | ACCESSED | DIRTY | gives, "{domain:?}");
                    assert_eq!(named(entry), at, "{domain:?} {address:#x}");
                }
                seen[kind] += 1;
            }
        }
    }
    for (kind, seen) in KINDS.iter().zip(seen) {
        assert!(seen > 0, "no entry has the flags {kind:#x}");
    }
}

#[test]
fn every_table_maps_what_the_tables_of_spaces_md_give_and_nothing_else_entry_by_entry() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for domain in Domain::all() {
            let want = Expected::of_data(domain, kernel_at);
            let leaves = machine.leaves(domain);
            assert!(want.count > 0, "{domain:?}");
            assert_eq!(leaves.list(), want.list(), "{domain:?} {kernel_at:#x}");
        }
    }
}

#[test]
fn a_user_domain_s_table_is_for_supervisor_mode_in_the_kernel_s_region_and_user_mode_outside() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for domain in Domain::all() {
            let leaves = machine.leaves(domain);
            let (mut supervisor, mut user) = (0, 0);
            for (address, _, gives) in leaves.list() {
                let kernel_s = region_of(*address) == KERNEL_REGION;
                let for_user = gives & USER != 0;
                if domain.is_user() {
                    assert_eq!(for_user, !kernel_s, "{domain:?} {address:#x}");
                } else {
                    assert!(!for_user, "the kernel's table, {address:#x}");
                }
                supervisor += usize::from(!for_user);
                user += usize::from(for_user);
            }
            assert!(supervisor > 0, "{domain:?}");
            assert_eq!(user > 0, domain.is_user(), "{domain:?}");
        }
    }
}

#[test]
fn no_page_is_writable_in_two_user_domains_tables_and_no_leaf_is_writable_and_runnable() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        let mut writers = [0; PAGES];
        let mut writable = 0;
        for domain in Domain::all() {
            for (address, at, gives) in machine.leaves(domain).list() {
                assert!(
                    gives & WRITE == 0 || gives & RUN == 0,
                    "{domain:?} {address:#x}"
                );
                if domain.is_user() && gives & (WRITE | USER) == WRITE | USER {
                    writers[(at - kernel_at) % BLOCK / PAGE] += 1;
                    writable += 1;
                }
            }
        }
        for (nth, writers) in writers.iter().enumerate() {
            assert!(
                *writers <= 1,
                "page {nth} is writable to {writers} user domains"
            );
        }
        assert!(writable >= USER_DOMAINS, "{kernel_at:#x}");
    }
}

#[test]
fn each_user_domain_s_first_table_points_at_its_entering_hart_s_kernel_s_lower_tables_and_no_other_s(
) {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        let mut pointed = [0; 4];
        for domain in Domain::users() {
            let word = machine.tables[number(domain)][ROOT][KERNEL_REGION];
            let kernel = kernel_of(domain);
            let own = machine.tables[number(kernel)][ROOT][KERNEL_REGION];
            assert_eq!(word, own, "{domain:?}");
            for other in Domain::hart_kernels().filter(|other| *other != kernel) {
                let other_s = machine.tables[number(other)][ROOT][KERNEL_REGION];
                assert_ne!(word, other_s, "{domain:?} {other:?}");
            }
            assert_eq!(machine.table_of(named(word)), (kernel, KERNEL_MIDDLE));
            if let Domain::HartKernel(hart) = kernel {
                pointed[hart.index()] += 1;
            }
        }
        // Two domains each entered by H0 and H2, one each by H1 and H3.
        assert_eq!(pointed, [2, 1, 2, 1]);
        for domain in Domain::all() {
            let root = machine.tables[number(domain)][ROOT];
            for (index, word) in root.iter().enumerate() {
                let used = index == KERNEL_REGION
                    || index == TABLE_REGION
                    || (index == OWN_REGION && domain.is_user());
                assert_eq!(*word != 0, used, "{domain:?} entry {index}");
            }
        }
    }
}

#[test]
fn every_mapping_of_every_page_is_what_the_tables_of_spaces_md_give_for_every_domain() {
    for kernel_at in builds() {
        for domain in Domain::all() {
            let of_data = Expected::of_data(domain, kernel_at);
            let of_mappings = Expected::of_mappings(domain, kernel_at);
            assert!(of_data.count > 0);
            assert_eq!(of_mappings.list(), of_data.list(), "{domain:?}");
        }
    }
    for domain in Domain::all() {
        for page in Page::all() {
            let at = mappings_at(domain, Start::new(KERNEL_AT).unwrap(), page);
            assert!(mappings(domain, page).eq(at.into_iter().flatten()));
        }
    }
}

#[test]
fn a_page_a_domain_has_no_leave_on_has_no_address_in_its_table_s_region() {
    for domain in Domain::all() {
        for page in Page::all() {
            let in_table = mappings(domain, page)
                .filter(|mapping| mapping.region() == Region::Table)
                .count();
            assert_eq!(
                in_table,
                usize::from(domain.leave(page).reads()),
                "{domain:?} {page:?}"
            );
            for mapping in mappings(domain, page) {
                if mapping.region() == Region::Table {
                    assert!(!mapping.access().runs(), "{domain:?} {page:?}");
                    assert_eq!(mapping.address(), page.table_address().unwrap().get());
                }
                assert!(!(mapping.access().runs() && mapping.access().writes()));
            }
        }
    }
}

#[test]
fn a_user_domain_s_own_region_maps_its_own_code_and_stack_alone_and_each_once() {
    for domain in Domain::users() {
        let mut own = 0;
        for page in Page::all() {
            let mut in_own =
                mappings(domain, page).filter(|mapping| mapping.region() == Region::Own);
            let (Some(mapping), None) = (in_own.next(), in_own.next()) else {
                assert_eq!(domain.own(page), None, "{domain:?} {page:?}");
                continue;
            };
            assert!(
                domain.own(page).is_some(),
                "{domain:?} maps {page:?}, not its own"
            );
            assert_eq!(Some(mapping.address()), page.own_address().map(|a| a.get()));
            assert_eq!(mapping.mode(), Mode::User);
            own += 1;
        }
        assert_eq!(
            own,
            crate::page::USER_CODE_PAGES + crate::page::USER_STACK_PAGES
        );
    }
    for kernel in Domain::hart_kernels() {
        for page in Page::all() {
            let own = mappings(kernel, page).filter(|mapping| mapping.region() == Region::Own);
            assert_eq!(own.count(), 0, "{kernel:?} {page:?}");
        }
    }
}

#[test]
fn walking_every_address_gives_exactly_what_the_one_function_gives_for_every_domain() {
    for kernel_at in builds() {
        assert!(walk_all(kernel_at) > 0, "{kernel_at:#x}");
    }
}

#[test]
fn every_page_of_the_order_is_where_the_data_says_in_every_domain_and_with_its_leave() {
    let machine = Machine::new(KERNEL_AT);
    let mut checked = 0;
    for domain in Domain::all() {
        for page in Page::all() {
            let at = physical(KERNEL_AT, page);
            if let Some(address) = page.table_address() {
                let leave = domain.leave(page);
                let walked = machine.walk(domain, address.get());
                assert_eq!(walked.is_some(), leave.reads(), "{domain:?} {page:?}");
                if let Some((to, bits)) = walked {
                    assert_eq!(to, at, "{domain:?} {page:?}");
                    assert_eq!(bits & WRITE != 0, leave.writes(), "{domain:?} {page:?}");
                    assert_eq!(bits & RUN, 0, "{domain:?} {page:?} may be run");
                }
                checked += 1;
            }
            if let (Some(own), Some(address)) = (domain.own(page), page.own_address()) {
                let (to, bits) = machine.walk(domain, address.get()).unwrap();
                assert_eq!(to, at, "{domain:?} {page:?}");
                let want = match own {
                    Own::Code => READ | RUN | USER,
                    Own::ReadOnly => READ | USER,
                    Own::Stack => READ | WRITE | USER,
                };
                assert_eq!(bits, want, "{domain:?} {page:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > DOMAINS * Page::all().count() / 2);
}

/// Each hart's kernel's table holds its row of `harts.md`, "What each kernel can touch".
#[test]
fn each_hart_s_kernel_s_table_is_its_row_alone() {
    let machine = Machine::new(KERNEL_AT);
    for kernel in Domain::hart_kernels() {
        let mut given = 0;
        for page in Page::all() {
            let Some(address) = page.table_address() else {
                continue;
            };
            let leave = kernel.leave(page);
            let walked = machine.walk(kernel, address.get());
            let bits = walked.map(|(_, bits)| bits);
            let want = match leave {
                Leave::None => None,
                Leave::Read => Some(READ),
                Leave::ReadWrite => Some(READ | WRITE),
            };
            assert_eq!(bits, want, "{kernel:?} {page:?}");
            given += usize::from(walked.is_some());
        }
        assert!(given > 0, "{kernel:?}");
    }
    let answer = Page::of_stored(Stored::Answers {
        by: Seat::Coordinator,
        copy: Hart::H0,
    });
    let (_, bits) = machine
        .walk(
            Domain::HartKernel(Hart::H0),
            answer.table_address().unwrap().get(),
        )
        .unwrap();
    assert_eq!(bits, READ, "an answer is its hart's kernel's to read alone");
}

/// Brief 104, decided 2: H0's kernel's table maps each input copy's page to write, and no
/// other kernel's table maps one to write; `records/briefs/133`, decided 4: the kernel of the
/// program's step's hart, H2, maps each to read, for its entry for the program, which takes
/// the period's keys from them; and no program's table maps one. Walked from every domain's
/// first table at the copy's address, and every leaf of every table held apart from it: so a
/// table that maps a copy's page anywhere, or H0's that maps one only to read, does not
/// pass.
#[test]
fn each_input_copy_s_page_is_mapped_to_write_by_h0_s_kernel_and_to_read_by_the_kernel_s_part_s_steps_alone(
) {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for copy in CopyId::ALL {
            let page = Page::of_stored(Stored::Input(copy));
            // `edge.md`, "Taking it": the step of the kernel's part, on each side, reads the
            // copies, and never writes them; H0's kernel writes them; H2's reads them, for the
            // program; nobody else has them.
            let want = |domain: Domain| match domain {
                Domain::HartKernel(Hart::H0) => Some(READ | WRITE),
                Domain::HartKernel(Hart::H2) => Some(READ),
                Domain::Step(doing) if doing.row().part_row().part() == KERNEL_PART => {
                    Some(READ | USER)
                }
                _ => None,
            };
            held_mapped_as(&machine, kernel_at, page, want, &format!("{copy:?}"));
        }
    }
}

/// `edge.md`, "Taking it": a stage's period is mapped to read and write by the kernel of the
/// hart that does its doing, as since stage 3, and to read alone by its own doing's step
/// where that is the step of the kernel's part; by no other table.
#[test]
fn a_stage_s_period_is_mapped_to_write_by_its_kernel_and_to_read_by_its_own_kernel_s_part_s_step_alone(
) {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for doing in Doing::all() {
            let page = Page::of_stored(Stored::StagePeriod(doing));
            let want = |domain: Domain| match domain {
                Domain::HartKernel(hart) if hart == doing.hart() => Some(READ | WRITE),
                Domain::Step(own) if own == doing && own.row().part_row().part() == KERNEL_PART => {
                    Some(READ | USER)
                }
                _ => None,
            };
            held_mapped_as(&machine, kernel_at, page, want, &format!("{doing:?}"));
        }
    }
}

/// Holds every domain's table to mapping `page` as `want` gives, once where it maps it and at
/// the page's address in the table's region, and nowhere where it gives none: walked at that
/// address, and by every leaf of the table, so a table that maps the page at another address
/// is found too.
fn held_mapped_as(
    machine: &Machine,
    kernel_at: usize,
    page: Page,
    want: impl Fn(Domain) -> Option<u64>,
    what: &str,
) {
    let address = page.table_address().unwrap().get();
    for domain in Domain::all() {
        let walked = machine.walk(domain, address);
        let wanted = want(domain).map(|gives| (physical(kernel_at, page), gives));
        assert_eq!(walked, wanted, "{domain:?} {what}");
        let mapping = machine
            .leaves(domain)
            .list()
            .iter()
            .filter(|(_, at, _)| *at == physical(kernel_at, page))
            .count();
        assert_eq!(
            mapping,
            usize::from(want(domain).is_some()),
            "{domain:?} {what}"
        );
    }
}

/// `harts.md`, step 6: boot's pages are in no domain and no page table maps one: no leaf of
/// any table, in any region, names one. And of block 0, where every hart's kernel's page
/// table lies with boot's pages (`records/briefs/83`, decided 1), a leaf names a page of a
/// kernel's table alone, in a member's table, to read alone, and nothing else of block 0: no
/// table maps any page of block 0 to write.
#[test]
fn no_table_maps_a_page_of_boot_s_and_of_its_block_only_a_member_reads_a_kernel_s_table() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        let mut leaves = 0;
        let mut of_block_0 = 0;
        for domain in owners() {
            for (address, at, gives) in machine.leaves(domain).list() {
                let from = at - kernel_at;
                let page = Page::at(from % BLOCK / PAGE).unwrap();
                assert!(
                    !matches!(page.holds(), Holds::Boot(_)),
                    "{domain:?} maps {page:?} at {address:#x}"
                );
                if from / BLOCK == 0 {
                    assert!(
                        matches!(
                            page.holds(),
                            Holds::PageTable {
                                domain: Domain::HartKernel(_),
                                ..
                            }
                        ),
                        "{domain:?} maps {page:?} at {address:#x}"
                    );
                    assert!(
                        matches!(domain, Domain::Observer(Seat::Member(_))),
                        "{domain:?} maps {page:?} at {address:#x}"
                    );
                    assert_eq!(*gives, READ | USER, "{domain:?} {page:?}");
                    of_block_0 += 1;
                }
                leaves += 1;
            }
        }
        assert!(leaves > 0);
        // Each member reads each of the four kernels' tables, nineteen pages each.
        assert_eq!(of_block_0, 3 * 4 * 19);
    }
}

#[test]
fn every_entry_the_data_does_not_give_is_zero() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        // Every page of a table reached from some domain's first table, by every pointer:
        // a user domain's reach its entering hart's kernel's lower tables.
        let mut reached = [[false; PAGE_TABLE_PAGES]; OWNERS];
        for domain in owners() {
            reached[number(domain)][ROOT] = true;
            for (_, level, entry) in machine.reached(domain).list() {
                if is_pointer(*entry) && *level > 0 {
                    let (owner, nth) = machine.table_of(named(*entry));
                    reached[number(owner)][nth] = true;
                }
            }
        }
        let mut used = 0;
        for domain in owners() {
            let pages = machine.tables[number(domain)]
                .iter()
                .zip(reached[number(domain)]);
            for (nth, (words, reached)) in pages.enumerate() {
                if reached {
                    used += 1;
                } else {
                    assert!(words.iter().all(|word| *word == 0), "{domain:?} page {nth}");
                }
            }
        }
        assert!(used > OWNERS);
    }
}

#[test]
fn a_user_domain_s_own_region_is_empty_in_each_hart_s_kernel_s_table() {
    let machine = Machine::new(KERNEL_AT);
    for kernel in Domain::hart_kernels() {
        assert_eq!(machine.tables[number(kernel)][ROOT][OWN_REGION], 0);
        for address in [CODE_AT.get(), STACK_AT.get(), start_of(OWN_REGION)] {
            assert_eq!(
                machine.walk(kernel, address),
                None,
                "{kernel:?} {address:#x}"
            );
        }
    }
}

/// Each hart's kernel's table maps its own code and stack where boot's lie: walked at the
/// machine's address of every page of the order, it reaches its own code
/// at boot's code's, its own stack at the lowest of boot's stack's, page for page, and
/// nothing at any other: the page below boot's stack, and boot's stack's pages past a
/// kernel's stack's length, among them.
#[test]
fn each_kernel_s_code_runs_and_its_stack_is_written_where_boot_s_lie_and_not_the_page_below() {
    for kernel_at in [KERNEL_AT, ACROSS] {
        let machine = Machine::new(kernel_at);
        for kernel in Domain::hart_kernels() {
            let mine = |holds| physical(kernel_at, Page::of(holds).unwrap());
            let (mut code, mut stack, mut past) = (0, 0, 0);
            for page in Page::all() {
                let at = physical(kernel_at, page);
                let walked = machine.walk(kernel, at);
                match page.holds() {
                    Holds::Boot(Boot::Code(nth)) => {
                        let own = mine(Holds::Code {
                            domain: kernel,
                            nth,
                        });
                        // Its instructions to run, its read-only data, from the 97th page,
                        // to read alone.
                        let bits = if nth < 112 { READ | RUN } else { READ };
                        assert_eq!(walked, Some((own, bits)), "{kernel:?} {page:?}");
                        code += 1;
                    }
                    Holds::Boot(Boot::Stack(nth)) if nth < crate::page::KERNEL_STACK_PAGES => {
                        let own = mine(Holds::Stack {
                            domain: kernel,
                            nth,
                        });
                        assert_eq!(walked, Some((own, READ | WRITE)), "{kernel:?} {page:?}");
                        stack += 1;
                    }
                    Holds::Boot(Boot::Stack(_)) => {
                        assert_eq!(walked, None, "{kernel:?}: {page:?}, past a kernel's stack");
                        past += 1;
                    }
                    Holds::Boot(Boot::Guard) => {
                        assert_eq!(walked, None, "{kernel:?}: the page below the stack");
                    }
                    _ => assert_eq!(walked, None, "{kernel:?}: {page:?} at its machine address"),
                }
            }
            assert_eq!(code, crate::page::KERNEL_CODE_PAGES, "{kernel:?}");
            // A kernel's 32 pages of stack, at the lowest 32 of boot's 48.
            assert_eq!((stack, past), (32, 48 - 32), "{kernel:?}");
        }
    }
}

/// How many pages of its bound a member's table uses: a first table; a middle table for the
/// table's region and fifteen last-level ones, for the one 2 MiB of block 0 the four harts'
/// kernels' page tables lie in, the six 2 MiB of block 1 the stored things and the
/// references of the twenty real things run over, the 2 MiB of each hart's block that its
/// kernel's code and the code and page tables of the user domains and the program's pieces
/// it enters run over, one of H0's and of H2's and two of H1's and of H3's, and the two of
/// the program's block of stored things its round number for the program, its answers about
/// it and the references of its things run over; and a middle table and a last-level one
/// for its own region. No page of boot's is mapped for it: it reads no code of boot's.
const MEMBER_USES: usize = 19;

/// How many pages of its bound a hart's kernel's table uses: a first table; a middle table
/// and a last-level one for the kernel's region, which holds its code and stack at boot's
/// addresses; a middle table for the table's region and nine last-level ones, for the six
/// 2 MiB of block 1, the one of its own block that the code and page tables of the user
/// domains and the program's pieces its hart enters lie in, and the two of the program's
/// block of stored things; and for H2, the step's hart, and H0, whose send reads the value
/// (`records/briefs/141`, decided 4), one more, of the value's block. Its
/// own code and table are mapped in no 2 MiB of the table's region, nor is any page of
/// block 0.
const HART_KERNEL_USES: usize = 13;

/// How many pages of its bound a program's piece's table uses: a first table; a middle table
/// for the table's region and two last-level ones, for the 2 MiB of the program's block of
/// stored things its round numbers, its answers and its stage lie in, and the one of the
/// value's block; and a middle table and a last-level one for its own region.
const PROGRAM_USES: usize = 6;

/// How many pages of its bound `domain`'s table uses, written out: for the coordinator and
/// a step, which reach no code and no reference, a first table, and a middle table and one
/// last-level table for each of the table's region and its own.
fn used(domain: Domain) -> usize {
    match domain {
        Domain::HartKernel(Hart::H0 | Hart::H2) => HART_KERNEL_USES + 1,
        Domain::HartKernel(_) => HART_KERNEL_USES,
        Domain::Observer(Seat::Member(_)) => MEMBER_USES,
        Domain::Observer(Seat::Coordinator) | Domain::Step(_) => 5,
        Domain::Program(_) => PROGRAM_USES,
    }
}

#[test]
fn each_kernel_s_plan_puts_its_middle_table_for_its_region_where_every_first_table_points() {
    for kernel in Domain::hart_kernels() {
        let table = PageTable::of(kernel).unwrap();
        assert_eq!(table.plan.middle(Region::Kernel), Some(KERNEL_MIDDLE));
    }
    assert_eq!(KERNEL_MIDDLE, 1);
    for domain in Domain::users() {
        assert_eq!(
            PageTable::of(domain).unwrap().plan.middle(Region::Kernel),
            None
        );
    }
}

/// The bound is the least at which every table fits the layout the bound itself gives
/// (`records/briefs/80`, decided 6, `records/briefs/83`, decided 7, and
/// `records/briefs/133`): nineteen, the need of the fullest table, a member's. At eighteen
/// the layout moves, and a member's table needs nineteen, which a build of the layout at
/// eighteen showed, so eighteen does not fit; nor do fifteen, sixteen or seventeen.
#[test]
fn the_bound_on_a_table_s_pages_is_the_least_at_which_every_table_fits_the_layout_it_gives() {
    let most = owners().map(used).max();
    assert_eq!(most, Some(MEMBER_USES));
    assert_eq!((MEMBER_USES, PAGE_TABLE_PAGES), (19, 19));
}

#[test]
fn every_table_fits_its_pages_with_the_references_of_the_real_things_mapped() {
    for domain in Domain::all() {
        let table = PageTable::of(domain).unwrap();
        let used = (0..PAGE_TABLE_PAGES)
            .filter(|nth| !matches!(table.plan.kind(*nth), Some(Kind::Unused)))
            .count();
        assert_eq!(used, self::used(domain), "{domain:?}");
        assert!(used <= PAGE_TABLE_PAGES);
    }
    let machine = Machine::new(KERNEL_AT);
    let mut walked = 0;
    for real in Real::all() {
        for member in Third::ALL {
            let first = Page::of_reference(member, real).number();
            for nth in 0..real.pages() {
                let page = Page::at(first + nth).unwrap();
                let of = real;
                assert_eq!(page.holds(), Holds::Reference { member, of, nth });
                let address = page.table_address().unwrap().get();
                for domain in Domain::all() {
                    let bits = match domain {
                        Domain::Observer(Seat::Member(me)) if me == member => {
                            Some(READ | WRITE | USER)
                        }
                        Domain::Observer(Seat::Member(_)) => Some(READ | USER),
                        Domain::HartKernel(_) => Some(READ),
                        Domain::Observer(Seat::Coordinator)
                        | Domain::Step(_)
                        | Domain::Program(_) => None,
                    };
                    let want = bits.map(|bits| (physical(KERNEL_AT, page), bits));
                    assert_eq!(machine.walk(domain, address), want, "{page:?} {domain:?}");
                    walked += 1;
                }
            }
        }
    }
    assert_eq!(walked, 3 * (4 * (128 + 19) + 6 * (16 + 19)) * DOMAINS);
}

#[test]
fn a_table_that_does_not_fit_its_bound_is_refused() {
    // Across 2 MiB, a kernel's region needs a second last-level table.
    let h0 = Domain::HartKernel(Hart::H0);
    assert_eq!(
        PageTable::bounded(h0, ACROSS, used(h0)).map(|_| ()),
        Err(Unfit::TooManyTables {
            needs: used(h0) + 1
        })
    );
    assert!(PageTable::bounded(h0, ACROSS, used(h0) + 1).is_ok());
    // A table is held to its own needs alone: where the kernel's middle table lies is not
    // worked out again from the kernel's plan for every table.
    for domain in Domain::all() {
        let needs = used(domain);
        assert!(PageTable::bounded(domain, KERNEL_AT, needs).is_ok());
        assert_eq!(
            PageTable::bounded(domain, KERNEL_AT, needs - 1).map(|_| ()),
            Err(Unfit::TooManyTables { needs }),
            "{domain:?}"
        );
    }
    for kernel_at in [KERNEL_AT, ACROSS] {
        for domain in Domain::all() {
            assert!(built(domain, kernel_at).is_ok());
        }
    }
}

#[test]
fn a_kernel_not_on_a_page_or_outside_its_region_is_refused() {
    let of = |kernel_at| built(Domain::HartKernel(Hart::H0), kernel_at).map(|_| ());
    assert_eq!(of(KERNEL_AT + 1), Err(Unfit::NotOnAPage));
    assert_eq!(of(KERNEL_AT + 8), Err(Unfit::NotOnAPage));
    let kernel = start_of(KERNEL_REGION);
    assert_eq!(
        of(kernel - PAGE),
        Err(Unfit::OutsideItsRegion(Region::Kernel))
    );
    assert_eq!(
        of(kernel + REGION - PAGE),
        Err(Unfit::OutsideItsRegion(Region::Kernel))
    );
    assert_eq!(of(0), Err(Unfit::OutsideItsRegion(Region::Kernel)));
    assert_eq!(of(usize::MAX - (PAGE - 1)), Err(Unfit::Overflow));
    assert!(of(kernel).is_ok());
    for domain in Domain::users() {
        assert_eq!(
            built(domain, KERNEL_AT + 1).map(|_| ()),
            Err(Unfit::NotOnAPage)
        );
    }
}

#[test]
fn a_kernel_whose_last_page_has_a_number_no_entry_holds_is_refused_before_its_region_is_seen() {
    let of = |kernel_at| built(Domain::HartKernel(Hart::H0), kernel_at).map(|_| ());
    // How many page numbers an entry holds, from the specification.
    let numbers = 1_usize << NUMBER_BITS;
    // How many pages from the kernel's start to just past the farthest page of the order, the
    // last of the stack of the program's member 2, which is the last of the order too, in
    // block 18.
    let end = PAGES_END / PAGE;
    assert_eq!(end, 18 * (1 << 14) + 4389);
    assert_eq!(PAGES, 4389);

    assert_eq!(of((numbers - end + 1) * PAGE), Err(Unfit::Overflow));
    assert_eq!(of((numbers - 1) * PAGE), Err(Unfit::Overflow));
    assert_eq!(of(numbers * PAGE), Err(Unfit::Overflow));
    // One page lower and the last page's number is the highest an entry holds: the start
    // is taken, and refused only for lying outside the kernel's region.
    assert_eq!(
        of((numbers - end) * PAGE),
        Err(Unfit::OutsideItsRegion(Region::Kernel))
    );
}

#[test]
fn there_is_no_page_of_a_table_past_its_bound() {
    for domain in Domain::all() {
        let table = PageTable::of(domain).unwrap();
        assert!(table.page(PAGE_TABLE_PAGES - 1).is_ok());
        for nth in [PAGE_TABLE_PAGES, PAGE_TABLE_PAGES + 1, usize::MAX] {
            assert_eq!(table.page(nth), Err(Unfit::NoSuchPage(nth)), "{domain:?}");
        }
    }
}

/// What building a table a region at a time rests on: which pages each region can map, and
/// in what order of address.
mod a_region_at_a_time {
    use super::super::mapping::{mapping_in, own_pages};
    use super::*;

    #[test]
    fn in_the_kernel_s_region_and_a_user_domain_s_own_only_its_owner_s_own_pages_are_mapped() {
        for kernel_at in builds() {
            let start = Start::new(kernel_at).unwrap();
            for domain in Domain::all() {
                for (region, owner) in [(Region::Kernel, kernel_of(domain)), (Region::Own, domain)]
                {
                    for page in Page::all() {
                        if mapping_in(region, domain, start, page).is_some() {
                            assert!(
                                own_pages(owner).any(|own| own == page),
                                "{domain:?} {region:?} {page:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_domain_s_own_pages_are_its_code_and_stack_each_once_in_rising_order_of_address() {
        for kernel_at in builds() {
            let start = Start::new(kernel_at).unwrap();
            for domain in Domain::all() {
                let region = if domain.is_user() {
                    Region::Own
                } else {
                    Region::Kernel
                };
                let address =
                    |page: Page| mapping_in(region, domain, start, page).unwrap().address();
                let want = Page::all().filter(|page| domain.own(*page).is_some());
                assert_eq!(own_pages(domain).count(), want.count(), "{domain:?}");
                for (low, high) in own_pages(domain).zip(own_pages(domain).skip(1)) {
                    assert!(address(low) < address(high), "{domain:?} {low:?} {high:?}");
                }
                for page in own_pages(domain) {
                    let want = if domain.is_user() {
                        page.own_address().unwrap().get()
                    } else {
                        linked_at(kernel_at, page)
                    };
                    assert_eq!(address(page), want, "{domain:?} {page:?}");
                }
            }
        }
    }

    #[test]
    fn in_the_table_s_region_a_page_lies_a_block_up_for_each_block_by_its_number_in_it() {
        // Every block holds pages with an address there but the six user stacks' and the
        // program's pieces' five, blocks 14 to 18.
        let mut last = [None; BLOCKS];
        for page in Page::all() {
            if let Some(address) = page.table_address() {
                let address = address.get();
                assert_eq!(region_of(address), TABLE_REGION, "{page:?}");
                assert_eq!(region_of(address + PAGE - 1), TABLE_REGION, "{page:?}");
                let block = block_of(page);
                let from = address - start_of(TABLE_REGION);
                assert_eq!(from, block * BLOCK + page.number() * PAGE, "{page:?}");
                if let Some(last) = last[block] {
                    assert!(last < address, "{page:?}");
                }
                last[block] = Some(address);
            }
        }
        let (stacks, pieces) = (2..8, 14..19);
        for (block, last) in last.iter().enumerate() {
            let none = stacks.contains(&block) || pieces.contains(&block);
            assert_eq!(last.is_some(), !none, "block {block}");
        }
    }

    #[test]
    fn each_region_s_one_mapping_is_that_region_s_of_every_mapping_of_the_page() {
        for kernel_at in builds() {
            let start = Start::new(kernel_at).unwrap();
            for domain in Domain::all() {
                for page in Page::all() {
                    let every = mappings_at(domain, start, page);
                    for (region, each) in Region::ALL.into_iter().zip(every) {
                        assert_eq!(mapping_in(region, domain, start, page), each);
                    }
                }
            }
        }
    }
}

/// Two pages one byte apart and two apart, tried against entries made and changed a byte at
/// a time as the machine holds them, from the specification's bits written down above.
mod one_byte_apart {
    use super::super::{distance, Distance};
    use super::*;

    /// A leaf of the last level naming the machine's page `number`, to read and write, as
    /// the specification lays an entry out.
    fn entry(number: usize) -> u64 {
        (u64::try_from(number).unwrap() << NUMBER_AT) | VALID | READ | WRITE | ACCESSED | DIRTY
    }

    /// The page an entry names: its number, from the bits above the flags, below the
    /// reserved ones.
    fn names(entry: u64) -> usize {
        usize::try_from((entry >> NUMBER_AT) & ((1 << NUMBER_BITS) - 1)).unwrap()
    }

    /// `entry` with its byte `nth`, in memory's order, made `value`.
    fn with_byte(entry: u64, nth: usize, value: u8) -> u64 {
        let mut bytes = entry.to_le_bytes();
        bytes[nth] = value;
        u64::from_le_bytes(bytes)
    }

    /// Every page an entry naming `number` names once one of its bytes is changed, the
    /// changes that leave its number as it is among them, in rising order.
    fn by_one_byte(number: usize) -> [usize; ENTRY * 256] {
        let made = entry(number);
        let mut named = [0; ENTRY * 256];
        let changed = (0..ENTRY)
            .flat_map(|nth| (0..=u8::MAX).map(move |value| names(with_byte(made, nth, value))));
        for (at, page) in named.iter_mut().zip(changed) {
            *at = page;
        }
        named.sort_unstable();
        named
    }

    /// Pages to try: where the kernel begins, a page well inside memory, the last page of
    /// a 64 MiB block and the first of the next, and a page with every bit of its number set
    /// that an entry holds.
    const TRIED: [usize; 5] = [
        0x8_0200,
        0x8_5A5A,
        0x8_3FFF,
        0x8_4000,
        (1 << NUMBER_BITS) - 1,
    ];

    #[test]
    fn a_page_one_changed_byte_of_an_entry_can_reach_is_one_byte_apart_and_no_other_is() {
        for number in TRIED {
            let reached = by_one_byte(number);
            for other in &reached {
                let want = if *other == number {
                    Distance::Same
                } else {
                    Distance::OneByteApart
                };
                assert_eq!(
                    distance(number, *other),
                    Some(want),
                    "{number:#x} {other:#x}"
                );
            }
            // Pages near it, and those that differ from it in one bit of its number, or two:
            // one byte apart exactly where a changed byte reaches them.
            let near = (number.saturating_sub(1 << 15)..(number + (1 << 15)).min(1 << NUMBER_BITS))
                .chain((0..NUMBER_BITS).map(|bit| number ^ (1 << bit)))
                .chain((1..NUMBER_BITS).map(|bit| number ^ (1 << bit) ^ (1 << (bit - 1))));
            let mut two = 0;
            for other in near {
                let want = if other == number {
                    Distance::Same
                } else if reached.binary_search(&other).is_ok() {
                    Distance::OneByteApart
                } else {
                    two += 1;
                    Distance::TwoApart
                };
                assert_eq!(
                    distance(number, other),
                    Some(want),
                    "{number:#x} {other:#x}"
                );
                assert_eq!(
                    distance(other, number),
                    Some(want),
                    "{other:#x} {number:#x}"
                );
            }
            assert!(two > 0, "{number:#x}");
        }
    }

    /// The groups of bits of a page's number that one byte of an entry holds, written out as
    /// `harts.md` has them: bits 0 to 5 in the second byte, 6 to 13 in the third, 14 to 21 in
    /// the fourth, and so on up, eight to a byte.
    #[test]
    fn two_pages_are_one_byte_apart_when_their_numbers_differ_in_one_group_of_bits_alone() {
        let at = 0x8_0200;
        let one = [
            0b11_1111,
            0b11_1111 << 6,
            0b1111_1111 << 6,
            0xFF << 14,
            0xFF << 22,
        ];
        for change in one {
            assert_eq!(
                distance(at, at ^ change),
                Some(Distance::OneByteApart),
                "{change:#x}"
            );
        }
        let two = [0b11 << 5, 0b11 << 13, 1 | 1 << 14, 1 << 6 | 1 << 22];
        for change in two {
            assert_eq!(
                distance(at, at ^ change),
                Some(Distance::TwoApart),
                "{change:#x}"
            );
        }
        assert_eq!(distance(at, at), Some(Distance::Same));
    }

    #[test]
    fn a_number_no_entry_holds_has_no_distance() {
        let past = 1 << NUMBER_BITS;
        assert_eq!(distance(past, 0), None);
        assert_eq!(distance(0, past), None);
        assert_eq!(distance(usize::MAX, usize::MAX), None);
        assert_eq!(distance(past - 1, past - 1), Some(Distance::Same));
    }
}

/// The harts' kernels' page tables, walked as the machine walks them.
mod hart_kernels;

#[test]
fn each_user_table_maps_in_the_kernel_s_region_its_own_hart_s_kernel_s_code_and_stack_alone() {
    for kernel_at in builds() {
        let machine = Machine::new(kernel_at);
        for domain in Domain::users() {
            let kernel = kernel_of(domain);
            let lies = |holds| physical(kernel_at, Page::of(holds).unwrap());
            // Its instructions, the first 112 code pages, to run; its read-only data, the 16
            // after them, to read alone (`records/briefs/63`, and `135`).
            for nth in 0..128 {
                let at = lies(Holds::Boot(Boot::Code(nth)));
                let mine = lies(Holds::Code {
                    domain: kernel,
                    nth,
                });
                let bits = if nth < 112 { READ | RUN } else { READ };
                assert_eq!(
                    machine.walk(domain, at),
                    Some((mine, bits)),
                    "{domain:?} code {nth}"
                );
            }
            for nth in 0..32 {
                let at = lies(Holds::Boot(Boot::Stack(nth)));
                let mine = lies(Holds::Stack {
                    domain: kernel,
                    nth,
                });
                assert_eq!(
                    machine.walk(domain, at),
                    Some((mine, READ | WRITE)),
                    "{domain:?} stack {nth}"
                );
            }
            // Nothing else in the kernel's region, and nothing of any kernel anywhere else
            // but what a member reads of the real things: not its code, its table, its stack
            // or the page below its stack, nor any of boot's.
            let mut in_region = 0;
            for (address, at, _) in machine.leaves(domain).list() {
                let page = Page::all()
                    .find(|page| physical(kernel_at, *page) == *at)
                    .unwrap();
                // A hart's kernel's page: its code, its table, its stack or the page below it;
                // and whether it is a real thing's, a hart's kernel's code or table.
                let (a_hart_kernel_s, real) = match page.holds() {
                    Holds::Code { domain: owner, .. } | Holds::PageTable { domain: owner, .. } => {
                        (matches!(owner, Domain::HartKernel(_)), true)
                    }
                    Holds::Stack { domain: owner, .. } => {
                        (matches!(owner, Domain::HartKernel(_)), false)
                    }
                    Holds::HartGuard(_) | Holds::Boot(_) => (true, false),
                    Holds::Stored(_)
                    | Holds::Reference { .. }
                    | Holds::Program(_)
                    | Holds::ProgramReference { .. } => (false, false),
                };
                if region_of(*address) == KERNEL_REGION {
                    assert!(kernel.own(page).is_some(), "{domain:?} {page:?}");
                    in_region += 1;
                } else if a_hart_kernel_s {
                    let member = matches!(domain, Domain::Observer(Seat::Member(_)));
                    assert!(real && member, "{domain:?} maps {page:?} at {address:#x}");
                }
            }
            assert_eq!(in_region, 128 + 32, "{domain:?}");
        }
    }
}

/// A page of a table made in place, into words its caller holds, is the page made whole,
/// whatever the words held before: every entry written, the zeros among them. Boot builds
/// each table this way, so that no page of words is moved through its stack.
#[test]
fn a_page_made_in_place_is_the_page_whatever_the_words_held_before() {
    for domain in Domain::all() {
        let table = PageTable::of(domain).unwrap();
        for nth in 0..PAGE_TABLE_PAGES {
            let whole = table.page(nth).unwrap();
            for before in [0, u64::MAX, 0x5A5A_5A5A_5A5A_5A5A] {
                let mut words = [before; crate::address::ENTRIES];
                table.page_into(nth, &mut words).unwrap();
                assert_eq!(words, whole, "{domain:?} {nth} {before:#x}");
            }
        }
        let mut words = [0; crate::address::ENTRIES];
        assert_eq!(
            table.page_into(PAGE_TABLE_PAGES, &mut words),
            Err(Unfit::NoSuchPage(PAGE_TABLE_PAGES))
        );
    }
}
