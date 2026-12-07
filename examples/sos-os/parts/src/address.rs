//! Addresses: the three regions of `spaces.md`, "Addresses", and where each page lies in
//! them and in the machine's memory.
//!
//! The machine's page tables have three levels, and one entry of a first table covers a
//! region of [`REGION_LEN`] bytes. Three such entries are used, and no other. The kernel's
//! region is the one the machine's memory begins in: a kernel's code and its stack, at the
//! addresses boot's code and stack have in the machine's memory, where every kernel is
//! linked to run from ([`Page::kernel_address`]). Boot lies there, and no table maps its
//! pages; each hart's kernel lies in pages of its own, and its table maps them there. The
//! table's region is the entry below it: every page of the table but the stacks, each at one
//! address that is the same in every domain. A user domain's own region is the entry below
//! that: its code at [`CODE_AT`] and its stack at [`STACK_AT`], the same in every user
//! domain, with the region's first page and the page below the stack left empty.
//!
//! Every address here is worked out from a page's block, its number in the order and the
//! region's start. The order begins at boot's start, [`KERNEL_AT`], in block 0, and at the
//! same place in every block, and a page lies at its number past that beginning in its run's
//! block (`block`): [`Page::from_kernel_code`] says how far from boot's start each lies, and
//! [`Page::machine_address`] where. A page's address in the table's region is the region's
//! start and that same number, so the table's region is no longer one span: each block's
//! pages lie a block above the one before's there too, and the build holds every block
//! inside the region.

use crate::block::{Block, BLOCK_LEN};
use crate::domain::Domain;
use crate::page::{Boot, Holds, Page, PAGES, PAGE_LEN, USER_CODE_PAGES, USER_STACK_PAGES};
use crate::paged::WORD_LEN;

/// How many bytes an entry of a page table has: one word.
pub const ENTRY_LEN: usize = WORD_LEN;

/// How many entries a table of the machine's page tables has: a page of entries.
pub const ENTRIES: usize = PAGE_LEN / ENTRY_LEN;

/// How many bytes of addresses one entry of a first table covers: a page for each entry of
/// a last-level table, for each entry of a middle one. A gigabyte.
pub const REGION_LEN: usize = PAGE_LEN * ENTRIES * ENTRIES;

/// Where the machine's memory begins, on the emulator's machine.
pub const MEMORY_AT: usize = 0x8000_0000;

/// The kernel's start: where boot's code begins in the machine's memory, which is where
/// boot's build puts its image, and the address every kernel is linked to run from. Boot's
/// build gives it to the linker's script, and the link fails if boot's first entry is
/// anywhere else. The emulator starts boot at the lowest address its file loads at, which is
/// this one, whatever the file names as its entry; the firmware, OpenSBI as QEMU ships it,
/// passes it on in supervisor mode. Every page lies from here in the order, so this is the
/// one number a page's place in memory is worked out from ([`Page::machine_address`]).
pub const KERNEL_AT: usize = 0x8020_0000;

/// How many regions are used: the kernel's, the table's, and a user domain's own.
pub const REGIONS: usize = 3;

/// The entry of a first table whose region the machine's memory begins in: the kernel's.
const KERNEL_ENTRY: usize = MEMORY_AT / REGION_LEN;

/// The entry below the kernel's: the table's. A machine whose memory begins in the first
/// entry has no entry below it, and does not build.
const TABLE_ENTRY: usize = KERNEL_ENTRY - 1;

/// The entry below the table's: a user domain's own.
const OWN_ENTRY: usize = TABLE_ENTRY - 1;

/// How many pages are left empty at the start of a user domain's own region, and below its
/// stack: one each, so that nothing lies at the region's first address and a stack that
/// outgrows its pages meets a page that is not mapped.
const EMPTY_PAGES: usize = 1;

/// An address, in some domain's view of memory or in the machine's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address(usize);

impl Address {
    /// The address as a number.
    pub const fn get(self) -> usize {
        self.0
    }

    /// The address `pages` pages above this one. It never saturates: every address worked
    /// out here lies inside a region, which the build holds below.
    const fn pages_on(self, pages: usize) -> Address {
        Address(self.0.saturating_add(pages.saturating_mul(PAGE_LEN)))
    }
}

/// Where every user domain's code runs from: the page after the first of its own region,
/// which is left empty.
pub const CODE_AT: Address = Address(OWN_ENTRY * REGION_LEN + EMPTY_PAGES * PAGE_LEN);

/// Where every user domain's stack begins, its lowest page: past its code and a page left
/// empty below it.
pub const STACK_AT: Address =
    Address(CODE_AT.0 + USER_CODE_PAGES * PAGE_LEN + EMPTY_PAGES * PAGE_LEN);

/// Just past every user domain's stack's highest page: where a user piece's stack begins.
pub const STACK_TOP: Address = Address(STACK_AT.0 + USER_STACK_PAGES * PAGE_LEN);

/// How many bytes from where the order begins in a block to just past the last place any
/// page has, in any block: past it, in every block, lies no page.
pub const ORDER_LEN: usize = PAGES * PAGE_LEN;

pub use crate::page::PAGES_END;

/// Whether every block's pages lie inside a block, and every block that holds a page of the
/// table, every block but those of stacks alone, lies inside `room` bytes from where block
/// 0 begins, each block a block above the one before. A block of stacks alone holds no page
/// of the table: a stack is in no domain's table's region, and only its owner's table maps
/// it, in that domain's own region, wherever it lies in the machine's memory.
const fn every_block_of_the_table_fits(room: usize) -> bool {
    let mut blocks: &[Block] = &Block::ALL;
    while let [block, rest @ ..] = blocks {
        let end = block.offset().saturating_add(block.length());
        if block.length() > BLOCK_LEN || (!block.is_a_stack_s() && end > room) {
            return false;
        }
        blocks = rest;
    }
    true
}

// A user domain's code and stack lie in its own region, and every page of the table but
// the stacks, in whichever block, fits the table's region. Bounds that do not fit do not
// build.
const _: () = assert!(
    STACK_TOP.0 <= (OWN_ENTRY + 1) * REGION_LEN,
    "a user domain's code and stack do not fit its own region"
);
const _: () = assert!(
    every_block_of_the_table_fits(REGION_LEN),
    "the pages do not fit the table's region"
);

// The kernel's start is in the machine's memory, on a page, and every page of the table
// from it lies in the kernel's region: so the kernel's code and stack lie under that one
// entry of a first table. Only a block of stacks alone, a program's piece's, may lie past
// it, in the machine's memory (`records/briefs/133`: the program's blocks of stacks are the
// seventeenth to the nineteenth, past the sixteen one entry of a first table covers). A
// start that breaks this does not build.
const _: () = assert!(
    KERNEL_AT >= MEMORY_AT && KERNEL_AT.is_multiple_of(PAGE_LEN),
    "the kernel's start is not a page of the machine's memory"
);
const _: () = assert!(
    KERNEL_AT / REGION_LEN == KERNEL_ENTRY
        && every_block_of_the_table_fits((KERNEL_ENTRY + 1) * REGION_LEN - KERNEL_AT),
    "the pages from the kernel's start leave the kernel's region"
);

/// One of the three regions of addresses: one entry of every first table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// A kernel's code and its stack, at the addresses where boot's lie in the machine's
    /// memory, for supervisor mode only.
    Kernel,
    /// Every page of the table but the stacks, each at one address the same in every
    /// domain.
    Table,
    /// A user domain's own code and stack. The region, and not `leave`'s `Own`, which is
    /// a page a domain has as its own: the two share a word and are two things.
    Own,
}

impl Region {
    /// Every region, from the kernel's down.
    pub const ALL: [Region; REGIONS] = [Region::Kernel, Region::Table, Region::Own];

    /// The entry of a first table that covers it.
    pub const fn entry(self) -> usize {
        match self {
            Region::Kernel => KERNEL_ENTRY,
            Region::Table => TABLE_ENTRY,
            Region::Own => OWN_ENTRY,
        }
    }

    /// Its first address.
    pub const fn start(self) -> Address {
        Address(self.entry().saturating_mul(REGION_LEN))
    }

    /// Whether `address` lies in it.
    pub const fn holds(self, address: Address) -> bool {
        match address.0.checked_sub(self.start().0) {
            Some(within) => within < REGION_LEN,
            None => false,
        }
    }
}

impl Page {
    /// Its one address in the table's region, the same in every domain: the region's start
    /// and how far it lies from boot's start in memory, its block and its number in the
    /// order. `None` for a page of a stack, a domain's or boot's, which is in no domain's
    /// table's region. It never saturates: the build holds every block inside the region,
    /// above.
    pub fn table_address(self) -> Option<Address> {
        match self.holds() {
            Holds::Stack { .. } | Holds::Boot(Boot::Stack(_)) => None,
            Holds::Stored(_)
            | Holds::Code { .. }
            | Holds::PageTable { .. }
            | Holds::Boot(Boot::Code(_) | Boot::Guard)
            | Holds::HartGuard(_)
            | Holds::Reference { .. }
            | Holds::Program(_)
            | Holds::ProgramReference { .. } => Some(Address(
                Region::Table
                    .start()
                    .get()
                    .saturating_add(self.from_kernel_code()),
            )),
        }
    }

    /// Its address in a user domain's own region, for a page of a user domain's code or
    /// stack: the same in every user domain. `None` for every other page. A kernel's code
    /// and stack are in the kernel's region, [`Page::kernel_address`].
    pub fn own_address(self) -> Option<Address> {
        match self.holds() {
            Holds::Code { domain, nth } if domain.is_user() => Some(CODE_AT.pages_on(nth)),
            Holds::Stack { domain, nth } if domain.is_user() => Some(STACK_AT.pages_on(nth)),
            Holds::Code { .. }
            | Holds::Stack { .. }
            | Holds::PageTable { .. }
            | Holds::Boot(_)
            | Holds::HartGuard(_)
            | Holds::Reference { .. }
            | Holds::Stored(_)
            | Holds::Program(_)
            | Holds::ProgramReference { .. } => None,
        }
    }

    /// Its address in the kernel's region, for a page of a hart's kernel's own code or
    /// stack: the place in the machine's memory of boot's page of the same kind and number,
    /// which is where every kernel is linked to run from (`harts.md`, "The harts"). `None`
    /// for every other page, boot's own among them, which no table maps. It is a `const fn`,
    /// so a hart's kernel works out where its code and stack are linked as it is compiled.
    pub const fn kernel_address(self) -> Option<Address> {
        match self.kernel_address_from(KERNEL_AT) {
            Some(at) => Some(Address(at)),
            None => None,
        }
    }

    /// The same, with the kernel's code from `kernel_at`.
    pub(crate) const fn kernel_address_from(self, kernel_at: usize) -> Option<usize> {
        match self.runs_as() {
            Some(page) => Some(page.machine_address_from(kernel_at)),
            None => None,
        }
    }

    /// Boot's page whose place in memory is this page's address in the kernel's region: the
    /// one place that address is worked out. A hart's kernel runs where boot lies, its page
    /// `nth` of code or stack where boot's page `nth` of the same is, said through boot's
    /// pages ([`Boot`]). A hart's kernel's code is as long as boot's, and its stack no
    /// longer than boot's, which `page`'s build holds, so every page of them has one.
    const fn runs_as(self) -> Option<Page> {
        match self.holds() {
            Holds::Code {
                domain: Domain::HartKernel(_),
                nth,
            } => Page::of_boot(Boot::Code(nth)),
            Holds::Stack {
                domain: Domain::HartKernel(_),
                nth,
            } => Page::of_boot(Boot::Stack(nth)),
            Holds::Code { .. }
            | Holds::Stack { .. }
            | Holds::PageTable { .. }
            | Holds::Boot(_)
            | Holds::HartGuard(_)
            | Holds::Reference { .. }
            | Holds::Stored(_)
            | Holds::Program(_)
            | Holds::ProgramReference { .. } => None,
        }
    }

    /// How many bytes it lies from the start of boot's code in the machine's memory: its
    /// block's distance from block 0, and its number in the order in pages. The one place a
    /// page's place is worked out. It never saturates: the build holds every page inside the
    /// kernel's region, above.
    pub const fn from_kernel_code(self) -> usize {
        self.block()
            .offset()
            .saturating_add(self.number().saturating_mul(PAGE_LEN))
    }

    /// Where it lies in the machine's memory: [`KERNEL_AT`] and its place from there, its
    /// number past where the order begins in its block. It never saturates: the build
    /// holds every page from the start inside the kernel's region, above.
    pub const fn machine_address(self) -> usize {
        self.machine_address_from(KERNEL_AT)
    }

    /// Where it lies in the machine's memory when boot's code begins at `kernel_at`: the one
    /// place a page's place in memory is worked out. It never saturates for a start the page
    /// table takes, which is held to leave every page inside the numbers.
    pub(crate) const fn machine_address_from(self, kernel_at: usize) -> usize {
        kernel_at.saturating_add(self.from_kernel_code())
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
    use crate::block::{BLOCK_LEN, ORDER_AT};

    use crate::map::Name;
    use crate::page::{
        BOOT_STACK_PAGES, GUARD_PAGES, KERNEL_CODE_PAGES, KERNEL_STACK_PAGES, PAGE_TABLE_PAGES,
        USER_STACK_PAGES,
    };

    /// Every page lies in memory in the block written out for it: each hart's kernel's code
    /// and stack in a block of its own, with the code and page tables of the user domains that
    /// hart enters, and boot's with each hart's kernel's page table in block 0.
    #[test]
    fn each_page_lies_in_memory_in_the_block_written_out_for_it() {
        for page in Page::all() {
            let block = page.from_kernel_code() / BLOCK_LEN;
            assert_eq!(block, block_of(page.holds()), "{page:?}");
        }
    }
    use crate::real::Real;
    use sos_types::MEMBERS;

    #[test]
    fn the_kernel_s_region_is_the_one_memory_begins_in_and_the_other_two_are_below_it() {
        assert_eq!(ENTRIES, 512);
        assert_eq!(REGION_LEN, 1 << 30, "a gigabyte");
        let entries = Region::ALL.map(Region::entry);
        assert_eq!(entries, [2, 1, 0]);
        let starts = Region::ALL.map(|region| region.start().get());
        assert_eq!(starts, [0x8000_0000, 0x4000_0000, 0]);
        assert!(Region::Kernel.holds(Address(MEMORY_AT)));
        for region in Region::ALL {
            let start = region.start().get();
            assert!(region.holds(Address(start)), "{region:?}");
            assert!(region.holds(Address(start + REGION_LEN - 1)), "{region:?}");
            assert!(!region.holds(Address(start + REGION_LEN)), "{region:?}");
        }
    }

    /// The block a page lies in, written out: 0 for boot's pages and each hart's kernel's
    /// page table; 1 for every stored thing and reference; 2 on for each user domain's stack,
    /// in their order; and 8 on for each hart, in the order of the harts: its kernel's code,
    /// the page below its stack and its stack, and the code and page table of each user
    /// domain that hart enters.
    fn block_of(holds: Holds) -> usize {
        match holds {
            Holds::Boot(_)
            | Holds::PageTable {
                domain: Domain::HartKernel(_),
                ..
            } => 0,
            Holds::Stored(_) | Holds::Reference { .. } => 1,
            Holds::Code {
                domain: Domain::HartKernel(hart),
                ..
            }
            | Holds::Stack {
                domain: Domain::HartKernel(hart),
                ..
            }
            | Holds::HartGuard(hart) => 8 + hart.index(),
            Holds::Stack {
                domain: Domain::Program(piece),
                ..
            } => 14 + piece.index(),
            Holds::Stack { domain, .. } => 2 + domain.user_number().unwrap(),
            Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => {
                8 + domain.entered_by().unwrap().index()
            }
            Holds::Program(crate::page::ProgramStored::Value) => 13,
            Holds::Program(_) | Holds::ProgramReference { .. } => 12,
        }
    }

    /// How many blocks the table's region has room for: sixteen.
    const IN_THE_TABLE_S_REGION: usize = REGION_LEN / BLOCK_LEN;

    #[test]
    fn every_page_but_a_stack_has_one_address_in_the_table_s_region_and_no_two_share_one() {
        let mut seen = [[false; PAGES]; IN_THE_TABLE_S_REGION];
        for page in Page::all() {
            let address = page.table_address();
            if matches!(
                page.holds(),
                Holds::Stack { .. } | Holds::Boot(Boot::Stack(_))
            ) {
                assert_eq!(address, None, "{page:?}");
                continue;
            }
            let address = address.unwrap();
            assert!(Region::Table.holds(address), "{page:?}");
            assert_eq!(address.get() % PAGE_LEN, 0, "{page:?}");
            // The same number its place in memory is, from the kernel's start.
            let from = address.get() - Region::Table.start().get();
            assert_eq!(from, page.machine_address() - KERNEL_AT, "{page:?}");
            let block = block_of(page.holds());
            assert_eq!(from / BLOCK_LEN, block, "{page:?}");
            let nth = from % BLOCK_LEN / PAGE_LEN;
            assert_eq!(nth, page.number(), "{page:?}");
            assert!(!seen[block][nth], "{page:?} shares an address");
            seen[block][nth] = true;
        }
        // Every block but the six of the user domains' stacks and the five of the program's
        // pieces', which hold stacks alone, has pages there: the twelve less six, and the
        // program's stored things' and its value's, blocks 12 and 13. No page of the
        // program's stacks, blocks 14 to 18, has an address there, and the three of them
        // past the sixteenth lie past the region's room for blocks.
        for (block, seen) in seen.iter().enumerate() {
            let has = block < 14 && !(2..8).contains(&block);
            assert_eq!(seen.iter().any(|seen| *seen), has, "block {block}");
        }
    }

    #[test]
    fn every_user_domain_s_code_and_stack_lie_at_the_same_addresses_in_its_own_region() {
        assert!(
            CODE_AT.get() > Region::Own.start().get(),
            "the first page is left empty"
        );
        for domain in Domain::entered() {
            let mut addresses = [None; USER_CODE_PAGES + USER_STACK_PAGES];
            let mut at = 0;
            for page in Page::all() {
                let want = match page.holds() {
                    Holds::Code { domain: owner, nth } if owner == domain => {
                        Some(CODE_AT.get() + nth * PAGE_LEN)
                    }
                    Holds::Stack { domain: owner, nth } if owner == domain => {
                        Some(STACK_AT.get() + nth * PAGE_LEN)
                    }
                    _ => continue,
                };
                let address = page.own_address().map(Address::get);
                assert_eq!(address, want, "{page:?}");
                let address = Address(address.unwrap());
                assert!(Region::Own.holds(address), "{page:?}");
                assert!(!addresses.contains(&Some(address)), "{page:?} shares one");
                assert_ne!(address, Region::Own.start(), "{page:?}");
                assert_ne!(address.get(), STACK_AT.get() - PAGE_LEN, "below the stack");
                addresses[at] = Some(address);
                at += 1;
            }
            assert_eq!(at, USER_CODE_PAGES + USER_STACK_PAGES, "{domain:?}");
        }
        assert_eq!(
            STACK_TOP.get(),
            STACK_AT.get() + USER_STACK_PAGES * PAGE_LEN
        );
        assert!(Region::Own.holds(Address(STACK_TOP.get() - 1)));
    }

    /// Where a user domain's code and stack lie, written out, as the regions' starts are
    /// above: the user programs will be linked at these addresses.
    #[test]
    fn a_user_domain_s_code_lies_from_0x1000_and_its_stack_from_0x12000_to_0x1a000() {
        assert_eq!(CODE_AT.get(), 0x1000);
        assert_eq!(STACK_AT.get(), 0x1_2000);
        assert_eq!(STACK_TOP.get(), 0x1_a000);
    }

    #[test]
    fn no_page_but_a_user_domain_s_code_or_stack_has_an_address_in_a_user_domain_s_region() {
        for page in Page::all() {
            let user = match page.holds() {
                Holds::Code { domain, .. } | Holds::Stack { domain, .. } => domain.is_user(),
                Holds::PageTable { .. }
                | Holds::Boot(_)
                | Holds::HartGuard(_)
                | Holds::Reference { .. }
                | Holds::Stored(_)
                | Holds::Program(_)
                | Holds::ProgramReference { .. } => false,
            };
            assert_eq!(page.own_address().is_some(), user, "{page:?}");
        }
    }

    #[test]
    fn each_page_lies_in_memory_from_the_kernel_s_code_by_its_block_and_its_number() {
        let mut seen = [false; PAGES];
        for page in Page::all() {
            let offset = page.from_kernel_code();
            let block = block_of(page.holds());
            assert_eq!(
                offset,
                block * BLOCK_LEN + page.number() * PAGE_LEN,
                "{page:?}"
            );
            assert!(!seen[page.number()]);
            seen[page.number()] = true;
        }
        assert!(seen.iter().all(|seen| *seen));
        let first = Page::of(Holds::Boot(Boot::Code(0)));
        assert_eq!(first.map(Page::from_kernel_code), Some(0));
    }

    /// Every page lies at its number past 512 places in its block; every page but a
    /// program's piece's stack inside the kernel's region; and those, in blocks 14 to 18, in
    /// the machine's memory, the three of blocks 16 to 18 past the kernel's region, which no
    /// table maps there: a stack is mapped only in its own domain's region.
    #[test]
    fn every_page_lies_at_its_number_past_512_places_in_its_block_inside_the_kernel_s_region() {
        const { assert!(KERNEL_AT >= MEMORY_AT) };
        assert_eq!(KERNEL_AT, MEMORY_AT + ORDER_AT * PAGE_LEN);
        let mut past = 0;
        for page in Page::all() {
            let at = page.machine_address();
            let block = MEMORY_AT + block_of(page.holds()) * BLOCK_LEN;
            assert_eq!(at, block + (512 + page.number()) * PAGE_LEN, "{page:?}");
            let in_region = Region::Kernel.holds(Address(at + PAGE_LEN - 1));
            if let Holds::Stack {
                domain: Domain::Program(_),
                ..
            } = page.holds()
            {
                past += usize::from(!in_region);
                assert!(at + PAGE_LEN <= MEMORY_AT + 20 * BLOCK_LEN, "{page:?}");
                continue;
            }
            assert!(Region::Kernel.holds(Address(at)), "{page:?}");
            assert!(in_region, "{page:?}");
        }
        assert_eq!(past, 3 * USER_STACK_PAGES);
    }

    #[test]
    fn boot_s_stack_and_every_kernel_s_have_below_them_a_page_of_the_order_with_no_leave_for_anyone(
    ) {
        let boot = (Holds::Boot(Boot::Stack(0)), Holds::Boot(Boot::Guard));
        let below_each = [boot].into_iter().chain(sos_types::Hart::ALL.map(|hart| {
            let domain = Domain::HartKernel(hart);
            (Holds::Stack { domain, nth: 0 }, Holds::HartGuard(hart))
        }));
        for (lowest, guard) in below_each {
            let stack = Page::of(lowest).unwrap();
            let below = Page::all()
                .find(|page| page.machine_address() + PAGE_LEN == stack.machine_address())
                .unwrap();
            assert_eq!(below.holds(), guard, "{lowest:?}");
            for domain in Domain::all() {
                assert!(!domain.leave(below).reads(), "{domain:?}");
                assert_eq!(domain.own(below), None, "{domain:?}");
            }
        }
    }

    #[test]
    fn the_whole_is_the_sum_of_its_pages_counted_a_second_way() {
        let mut of_names = [false; PAGES];
        for name in Name::all().filter(|name| name.real().is_none()) {
            of_names[name.in_page().page().number()] = true;
        }
        // The program's names in one page each, its value's four in one.
        let mut of_program = [false; PAGES];
        for name in crate::program::Name::all().filter(|name| !name.is_large()) {
            of_program[name.in_page().page().number()] = true;
        }
        let stored = of_names.iter().filter(|page| **page).count()
            + of_program.iter().filter(|page| **page).count();
        // The members' references of the real things, each a run as long as its thing, and
        // of the program's fixed things.
        let references = MEMBERS * Real::all().map(Real::pages).sum::<usize>()
            + MEMBERS
                * crate::program::Fixed::all()
                    .map(crate::program::Fixed::pages)
                    .sum::<usize>();
        let users = Domain::entered().count();
        let kernels = Domain::hart_kernels().count();
        // Boot's pages: as many as a kernel's code, the page below its stack, and its stack,
        // its own length.
        let boot = KERNEL_CODE_PAGES + BOOT_STACK_PAGES + GUARD_PAGES;
        let real = boot
            + kernels * (KERNEL_CODE_PAGES + KERNEL_STACK_PAGES + GUARD_PAGES)
            + users * (USER_CODE_PAGES + USER_STACK_PAGES)
            + Domain::all().count() * PAGE_TABLE_PAGES;
        assert_eq!(ORDER_LEN, (stored + references + real) * PAGE_LEN);
        let last = Page::all().last().unwrap();
        assert_eq!(ORDER_LEN, (last.number() + 1) * PAGE_LEN);
        // The farthest page from the kernel's start is the last of the order, the last of
        // the stack of the program's member 2, in block 18.
        let end = Page::all()
            .map(|page| page.from_kernel_code() + PAGE_LEN)
            .max();
        assert_eq!(end, Some(PAGES_END));
        assert_eq!(block_of(last.holds()), 18);
        assert_eq!(PAGES_END, last.from_kernel_code() + PAGE_LEN);
        assert_eq!(PAGES_END, 18 * BLOCK_LEN + PAGES * PAGE_LEN);
    }

    /// Where a kernel's own page lies in the kernel's region, written out from `harts.md`,
    /// "The harts": a hart's kernel's code page `nth` where boot's code page `nth` lies, and
    /// its stack page `nth` where boot's stack page `nth` lies.
    fn kernel_address_written_out(holds: Holds) -> Option<usize> {
        let boot = |holds| Page::of(holds).unwrap().machine_address();
        match holds {
            Holds::Code {
                domain: Domain::HartKernel(_),
                nth,
            } => Some(boot(Holds::Boot(Boot::Code(nth)))),
            Holds::Stack {
                domain: Domain::HartKernel(_),
                nth,
            } => Some(boot(Holds::Boot(Boot::Stack(nth)))),
            _ => None,
        }
    }

    #[test]
    fn a_kernel_s_code_and_stack_are_in_the_kernel_s_region_where_boot_s_lie() {
        let mut seen = 0;
        for page in Page::all() {
            let want = kernel_address_written_out(page.holds());
            assert_eq!(page.kernel_address().map(Address::get), want, "{page:?}");
            let Some(at) = want else { continue };
            assert!(Region::Kernel.holds(Address(at)), "{page:?}");
            // No kernel lies where it runs.
            assert_ne!(at, page.machine_address(), "{page:?}");
            seen += 1;
        }
        assert_eq!(seen, 4 * (128 + 32));
        // Boot's own pages are mapped by no table, so none has an address there.
        for boot in Page::all().filter(|page| matches!(page.holds(), Holds::Boot(_))) {
            assert_eq!(boot.kernel_address(), None, "{boot:?}");
        }
        // The code at the address every kernel is linked to run from, the kernel's start.
        let first = Page::of(Holds::Code {
            domain: Domain::HartKernel(sos_types::Hart::H2),
            nth: 0,
        });
        assert_eq!(
            first.and_then(Page::kernel_address),
            Some(Address(KERNEL_AT))
        );
    }

    /// Where a hart's kernel's stack's highest page is linked, worked out as the kernel is
    /// compiled: where boot's stack's page 31 lies, 128 pages of code and the page below the
    /// stack and 31 of stack past where every kernel is linked.
    #[test]
    fn a_kernel_s_address_is_worked_out_when_compiled() {
        const TOP: Option<Address> = match Page::of_kernel(Holds::Stack {
            domain: Domain::HartKernel(sos_types::Hart::H1),
            nth: 31,
        }) {
            Some(page) => page.kernel_address(),
            None => None,
        };
        assert_eq!(TOP, Some(Address(KERNEL_AT + (128 + 1 + 31) * PAGE_LEN)));
    }
}
