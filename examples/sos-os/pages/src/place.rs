//! A place in the pages of the table, and where it lies. `spaces.md`, "Pages",
//! "Addresses" and "Code and page tables become real".
//!
//! A [`Place`] is some bytes of the pages: a name's, from `parts`, or the whole of a page of
//! a page table. A name's place is inside one page, but for a real thing and a member's
//! reference of one, which is the thing's whole run of pages, one after another. Nothing
//! else has one, so boot's pages, the page below a kernel's stack and a stack are never
//! places, and every place lies inside the pages of the order. Where a place lies depends
//! on the [`View`]: in boot, which runs with translation off throughout, at the machine's
//! own addresses; in a hart's kernel or a user program, through its page table, at its
//! page's one address in the table's region, which is the same in every domain.
//!
//! The pages lie in blocks (`harts.md`, "A stray write, on four harts";
//! `records/briefs/73`, `80`, `83` and `133`), so a view's pages are not one stretch of
//! memory. Every place lies in one of eight blocks, each a [`Stretch`]: block 0's, of the
//! harts' kernels' page tables; block 1's, of the stored things and references; each hart's
//! block's, of its kernel's code and the code and page tables of the user domains and the
//! program's pieces that hart enters; block 12's, of the machine's program's stored things
//! and references; and block 13's, of its value alone. A stretch is its block's pages that are not boot's, from the first, at
//! [`View::first`], to the end of its last: every block's pages are one run of numbers, and
//! boot's are block 0's first, so a stretch holds no place of another block's, nothing
//! between its pages, and no page of boot's. A place is held to a page of the order by its
//! type: it is made only from a name or a page table's page, both pages of the order from
//! `parts`, it lies in its page's block's stretch, and where it lies there, its
//! [`Place::span`], is its page's number in pages past its stretch's first and its offset. A
//! run of pages is one run of addresses in its stretch, in each view. Neither view gives an
//! address for boot's pages, the page below a kernel's stack or a stack. A hart's block's
//! stretch spans its kernel's stack and the page below it too, which are its block's last
//! pages and no place.
//!
//! A hart's kernel's instructions are a place too, the first run of its code pages
//! (`records/briefs/63`, decided 1 and 4): the link lays each of the four kernels in its code
//! pages, and boot reads the instructions of each, a word at a time, by [`crate::pages`]'
//! `words`, against the kernel as designed. Every hart's kernel's code is a real thing, and
//! a name lies on its whole run, which the instructions begin. A hart's kernel's page
//! table is boot's alone to write: the machine's view gives it to read and to write, and boot
//! builds it there, with translation off; the table's view gives it no address to write,
//! since its hart's machine walks it while that kernel runs.
//!
//! Through the table's region a kernel's code and page table are read only where they are a
//! real thing, which `parts`' `real::is_real` says, and it says so of every hart's kernel:
//! every member reads and compares the four kernels' code and tables (`harts.md`, step 8).
//! Neither view gives a kernel's code an address to write, since nothing writes a kernel's
//! code.

use sos_parts::address::{Address, Region, KERNEL_AT};
use sos_parts::block::Block;
use sos_parts::domain::{Domain, HART_KERNELS};
use sos_parts::fixed::Owner;
use sos_parts::map::Name;
use sos_parts::page::{Holds, Page, KERNEL_INSTRUCTION_PAGES, PAGE_LEN};
use sos_parts::paged::InPage;
use sos_parts::program::Name as ProgramName;
use sos_parts::real::is_real;
use sos_write::Thing;

/// How many stretches hold places: block 0's, block 1's, one for each hart's block, and the
/// program's two, its block of stored things' and its value's (`records/briefs/133`).
pub const STRETCHES: usize = 2 + HART_KERNELS + 2;

/// A stretch of memory the places of one view lie in: the pages of one block that are not
/// boot's, from the first to the end of its last. Only the blocks of the harts' kernels'
/// page tables, of the stored things, of each hart, and the program's two, its stored
/// things' and its value's, hold places: each user domain's stack's and each of the
/// program's pieces' stack's holds none, and no stretch is made of it. Block 0's stretch is
/// the four harts' kernels' page tables, past boot's pages, which it does not span. A hart's
/// block's pages are its kernel's code and the code and page tables of the user domains and
/// the program's pieces it enters, which are places, and the page below its kernel's stack
/// and that stack, which are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch(Block);

impl Stretch {
    /// Block 0's stretch: every hart's kernel's page table, past boot's pages.
    pub const TABLES: Stretch = Stretch(Block::Boot);

    /// Block 1's stretch: every stored thing and every reference.
    pub const STORED: Stretch = Stretch(Block::Stored);

    /// Every stretch, in the order of their blocks' numbers: block 0's, block 1's, then each
    /// hart's block's in the order of the harts, then the program's stored things' and its
    /// value's.
    pub const ALL: [Stretch; STRETCHES] = {
        let mut all = [Stretch::STORED; STRETCHES];
        let mut left: &mut [Stretch] = &mut all;
        let mut blocks: &[Block] = &Block::ALL;
        while let [block, more @ ..] = blocks {
            if let Some(stretch) = Stretch::of(*block) {
                if let [slot, rest @ ..] = left {
                    *slot = stretch;
                    left = rest;
                }
            }
            blocks = more;
        }
        all
    };

    /// The stretch of `block`, or `None` for a block that holds no place: a user domain's
    /// stack's or a program's piece's. The one way a stretch is made.
    pub const fn of(block: Block) -> Option<Stretch> {
        match block {
            Block::Boot
            | Block::Stored
            | Block::Kernel(_)
            | Block::ProgramStored
            | Block::ProgramValue => Some(Stretch(block)),
            Block::Stack(_) | Block::ProgramStack(_) => None,
        }
    }

    /// Its block.
    pub const fn block(self) -> Block {
        self.0
    }

    /// How many bytes from where the order begins in its block to where it begins: its
    /// block's first page that is not boot's, in pages, `parts`' number for the block. In
    /// block 0 that is the first of the harts' kernels' page tables, so no stretch spans
    /// boot's image, the page below its stack or its stack.
    pub const fn start(self) -> usize {
        self.block().start_past_boot()
    }

    /// How many bytes it has, from where it begins to just past its block's last page:
    /// `parts'` numbers for the block. It never saturates: a block's pages end past where
    /// those that are not boot's begin.
    pub const fn length(self) -> usize {
        self.block().length().saturating_sub(self.start())
    }
}

/// One value for each stretch, kept by the stretch: what a memory holds for each, so that a
/// value is never taken for another stretch's.
#[derive(Clone, Copy, Debug)]
pub struct Each<T> {
    /// Block 0's: the harts' kernels' page tables.
    tables: T,
    /// Block 1's.
    stored: T,
    /// Each hart's block's, in the order of the harts.
    kernels: [T; HART_KERNELS],
    /// The program's block of stored things'.
    program: T,
    /// The program's value's block's.
    value: T,
}

impl<T> Each<T> {
    /// A value for each stretch, each made by `make` from the stretch it is for, in the
    /// order of [`Stretch::ALL`], or `None` where `make` makes one not.
    pub fn of(mut make: impl FnMut(Stretch) -> Option<T>) -> Option<Each<T>> {
        let [tables, stored, h0, h1, h2, h3, program, value] = Stretch::ALL;
        Some(Each {
            tables: make(tables)?,
            stored: make(stored)?,
            kernels: [make(h0)?, make(h1)?, make(h2)?, make(h3)?],
            program: make(program)?,
            value: make(value)?,
        })
    }

    /// A value for each stretch, each made by `make` from the stretch it is for, in the
    /// order of [`Stretch::ALL`]: [`Each::of`] for a `make` that always makes one.
    pub fn from_fn(mut make: impl FnMut(Stretch) -> T) -> Each<T> {
        let [tables, stored, h0, h1, h2, h3, program, value] = Stretch::ALL;
        Each {
            tables: make(tables),
            stored: make(stored),
            kernels: [make(h0), make(h1), make(h2), make(h3)],
            program: make(program),
            value: make(value),
        }
    }

    /// The value of `stretch`. A stretch is made only of block 0, block 1, a hart's block or
    /// one of the program's two ([`Stretch::of`]), so the last arm, of a block of stacks
    /// alone, is never taken.
    pub const fn get(&self, stretch: Stretch) -> &T {
        match stretch.block() {
            Block::Boot => &self.tables,
            Block::Kernel(hart) => hart.pick(&self.kernels),
            Block::ProgramStored => &self.program,
            Block::ProgramValue => &self.value,
            Block::Stored | Block::Stack(_) | Block::ProgramStack(_) => &self.stored,
        }
    }

    /// The value of `stretch`, to change; as [`Each::get`].
    pub const fn get_mut(&mut self, stretch: Stretch) -> &mut T {
        match stretch.block() {
            Block::Boot => &mut self.tables,
            Block::Kernel(hart) => hart.pick_mut(&mut self.kernels),
            Block::ProgramStored => &mut self.program,
            Block::ProgramValue => &mut self.value,
            Block::Stored | Block::Stack(_) | Block::ProgramStack(_) => &mut self.stored,
        }
    }
}

/// Some bytes of the pages of the table: a name's, a whole page of a page table, or a
/// hart's kernel's instructions. Made only here, so every place lies inside its page, or for
/// a real thing's name and a hart's kernel's instructions inside its run, and is one of the
/// three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place(Kind);

/// What a place is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A name's bytes, where `parts` puts them in its page, and whether the name is a small
    /// thing or a large one: a real thing or a reference of one.
    Name(InPage, Thing),
    /// The whole of a page of a page table.
    Table(Page),
    /// A hart's kernel's instructions, the first run of its code pages, from its first.
    HartInstructions(Page),
}

impl Place {
    /// A name's place: its page, and where in the page it lies, from `parts`.
    pub fn of(name: Name) -> Place {
        let thing = match name.real() {
            Some(_) => Thing::Large,
            None => Thing::Small,
        };
        Place(Kind::Name(name.in_page(), thing))
    }

    /// A program's name's place: its page, and where in the page it lies, from `parts`' map
    /// of a program on the machine (`records/briefs/133`). A piece's code or page table, or
    /// an OS member's reference of one, is a large thing, its whole run; every other name of
    /// a program is a small one, inside its page.
    pub fn of_program(name: ProgramName) -> Place {
        let thing = if name.is_large() {
            Thing::Large
        } else {
            Thing::Small
        };
        Place(Kind::Name(name.in_page(), thing))
    }

    /// The whole of page `nth` of `domain`'s page table, or `None` past its pages.
    pub fn of_table(domain: Domain, nth: usize) -> Option<Place> {
        let page = Page::of(Holds::PageTable { domain, nth })?;
        Some(Place(Kind::Table(page)))
    }

    /// `kernel`'s instructions, the first run of its code pages, `parts`'
    /// `KERNEL_INSTRUCTION_PAGES` of them, for a hart's kernel; `None` for any other domain,
    /// whose code is a name's place or is none.
    pub fn of_hart_instructions(kernel: Domain) -> Option<Place> {
        Some(Place(Kind::HartInstructions(first_code_page(kernel)?)))
    }

    /// Whether it is a hart's kernel's instructions: the one place `pages`' `words` reads a
    /// word at a time.
    pub(crate) const fn is_instructions(self) -> bool {
        matches!(self.0, Kind::HartInstructions(_))
    }

    /// Whether it is a small thing, any name but a real thing's or a reference of one; or a
    /// large one: a real thing, a reference of one, a page of a page table, which is part
    /// of a real thing, or a hart's kernel's instructions.
    pub const fn thing(self) -> Thing {
        match self.0 {
            Kind::Name(_, thing) => thing,
            Kind::Table(_) | Kind::HartInstructions(_) => Thing::Large,
        }
    }

    /// The page it lies in: its first, for a run of pages.
    pub const fn page(self) -> Page {
        match self.0 {
            Kind::Name(at, _) => at.page(),
            Kind::Table(page) | Kind::HartInstructions(page) => page,
        }
    }

    /// Its first byte's offset from the start of its page.
    pub const fn offset(self) -> usize {
        match self.0 {
            Kind::Name(at, _) => at.offset(),
            Kind::Table(_) | Kind::HartInstructions(_) => 0,
        }
    }

    /// How many bytes it has.
    pub const fn length(self) -> usize {
        match self.0 {
            Kind::Name(at, _) => at.length(),
            Kind::Table(_) => PAGE_LEN,
            Kind::HartInstructions(_) => KERNEL_INSTRUCTION_PAGES.saturating_mul(PAGE_LEN),
        }
    }

    /// The stretch it lies in: its page's block's. `None` for none, which no place has, as a
    /// test holds: every name and every page table lies in block 0, block 1 or a hart's
    /// block.
    pub const fn stretch(self) -> Option<Stretch> {
        Stretch::of(self.page().block())
    }

    /// Where it lies in its stretch, in bytes from its stretch's first page, its block's
    /// first that is not boot's: its first byte and just past its last, its page's number in
    /// pages past that first page's, and its offset. Both views lay each stretch out alike,
    /// so this is where it lies in each, less where the view's stretch begins. It never
    /// saturates: every place's page is a page of its block that is not boot's, at or past
    /// the first, and every place lies inside the pages of the order, which fit the numbers,
    /// as `address` holds when compiled; a test holds every place's end to its stretch's
    /// length.
    pub const fn span(self) -> (usize, usize) {
        let start = self
            .page()
            .number()
            .saturating_mul(PAGE_LEN)
            .saturating_sub(self.page().block().start_past_boot())
            .saturating_add(self.offset());
        (start, start.saturating_add(self.length()))
    }

    /// Whether it and `other` share a byte: in one stretch, where their spans meet.
    pub fn meets(self, other: Place) -> bool {
        let (start, end) = self.span();
        let (other_start, other_end) = other.span();
        self.stretch() == other.stretch() && start < other_end && other_start < end
    }
}

/// The first page of `kernel`'s code, for a hart's kernel; `None` for any other domain.
fn first_code_page(kernel: Domain) -> Option<Page> {
    match kernel {
        Domain::HartKernel(_) => Page::of(Holds::Code {
            domain: kernel,
            nth: 0,
        }),
        Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => None,
    }
}

/// Which addresses the pages are reached at: the machine's own, by the kernel at boot, and
/// the table's region, by the kernel after boot and by every user program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Translation off, as boot runs throughout: the machine's own addresses.
    Machine,
    /// Translation on, through a domain's page table, a hart's kernel's or a user
    /// domain's: each page's one address in the table's region, the same in every domain.
    Table,
}

impl View {
    /// Where `stretch` begins in this view: its block's first page that is not boot's, which
    /// lies a block above the start of the kernel's code in the machine's memory for each
    /// block and its number of pages past where the order begins in its block, or as far
    /// above the start of the table's region. A place of the stretch lies at this and its
    /// span: this is where the stretch a memory is made over begins. It never saturates:
    /// `parts` holds every block inside the kernel's region and the table's.
    pub const fn first(self, stretch: Stretch) -> usize {
        let start = match self {
            View::Machine => KERNEL_AT,
            View::Table => Region::Table.start().get(),
        };
        start
            .saturating_add(stretch.block().offset())
            .saturating_add(stretch.start())
    }

    /// Where `place`'s first byte lies in this view, to read, or `None` for a page that has
    /// no address in it, and, through the table's region, for code or a page table that is
    /// no real thing. Whether a thing is real is `parts`' `real::is_real`, asked here and
    /// nowhere else in this crate, and it says yes of every owner (`harts.md`, "How it is
    /// built, in order", step 8): so every hart's kernel's code and page table are read
    /// through the table's region by the members, and the arm that refuses is never taken.
    /// A place is in one page or one run of one thing's pages, so its first page says for
    /// all of it.
    pub fn address(self, place: Place) -> Option<usize> {
        match (self, place.page().holds()) {
            (View::Table, Holds::Code { domain, .. } | Holds::PageTable { domain, .. })
                if Owner::of(domain).is_some_and(|owner| !is_real(owner)) =>
            {
                None
            }
            _ => self.lies(place),
        }
    }

    /// Where `place`'s first byte lies in this view, to write, or `None` for a page that is
    /// never written in it: a hart's kernel's code, in either view, which nothing writes;
    /// and, through the table's region, a hart's kernel's page table, which only boot
    /// writes, with translation off, and which a hart's machine walks while that kernel
    /// runs. A place is in one page or one run of one thing's pages, so its first page
    /// says for all of it.
    pub fn write_address(self, place: Place) -> Option<usize> {
        match (self, place.page().holds()) {
            (
                _,
                Holds::Code {
                    domain: Domain::HartKernel(_),
                    ..
                },
            )
            | (
                View::Table,
                Holds::PageTable {
                    domain: Domain::HartKernel(_),
                    ..
                },
            ) => None,
            _ => self.lies(place),
        }
    }

    /// Where `place`'s first byte lies in this view, its page's address and its offset, or
    /// `None` for a page nothing reaches as bytes in it. Each of [`View::address`] and
    /// [`View::write_address`] names what it refuses before it asks this, so neither leans
    /// on the other's refusals.
    fn lies(self, place: Place) -> Option<usize> {
        self.page_address(place.page())?.checked_add(place.offset())
    }

    /// Where `page` begins in this view, or `None` for a page nothing reaches as bytes in
    /// it: every page of boot's, which is in no domain; the page below a hart's kernel's
    /// stack, which is mapped for nobody; and a stack, which only its owner reads, through
    /// its own region.
    fn page_address(self, page: Page) -> Option<usize> {
        match (self, page.holds()) {
            (_, Holds::Boot(_) | Holds::HartGuard(_) | Holds::Stack { .. }) => None,
            (View::Machine, _) => Some(page.machine_address()),
            (View::Table, _) => page.table_address().map(Address::get),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
