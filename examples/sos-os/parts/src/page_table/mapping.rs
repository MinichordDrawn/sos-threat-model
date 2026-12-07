//! What a domain's page table maps: for a domain and a page, every place its table maps the
//! page. `spaces.md`, "What each domain can touch" and "Addresses".
//!
//! [`mappings`] is the one place where the data of the pages (the three regions, each
//! page's addresses in them, and each domain's leave and own pages) is joined, and a
//! table's words are built from it and from nothing else. In the kernel's region, a
//! kernel's code to run and read and its stack to read and write, for supervisor mode, at
//! the addresses every kernel is linked to run from, which are where boot's lie
//! (`Page::kernel_address`); the page below the stack is not mapped. In a hart's kernel's
//! table those lower tables are its own; every user domain's first table points at those
//! of the kernel of the one hart that enters it, `Domain::entered_by` (`harts.md`, "What
//! each kernel can touch"), so a trap from its piece comes to that kernel's own code. No
//! table maps a page of boot's. In the table's region, every page at its one address, with
//! the domain's leave: never to run. Each domain's leave is its own row alone, the kernels' among them: every
//! owner's piece runs in user mode, so no table holds an owner's row but the owner's own. In
//! a user domain's own region, its code and its stack. Nothing else.
//!
//! A table is built a region at a time, so one region's mapping of a page is worked out
//! alone, by [`mapping_in`], and [`own_pages`] gives the only pages the kernel's region or a
//! user domain's own can map: its owner's code and stack. Only the table's region has to
//! ask of every page.

use super::entry::Start;
use super::plan::kernel_of;
use crate::address::{Region, REGIONS};
use crate::domain::Domain;
use crate::leave::{Leave, Own};
use crate::page::{Holds, Page};

/// What a mapping lets the domain do with the page. There is no access both to write and
/// to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// To read.
    Read,
    /// To read and to write.
    ReadWrite,
    /// To run and to read.
    Run,
}

impl Access {
    /// The access for a leave on a page of the table's region, or `None` for none: never to
    /// run.
    const fn of_leave(leave: Leave) -> Option<Access> {
        match leave {
            Leave::None => None,
            Leave::Read => Some(Access::Read),
            Leave::ReadWrite => Some(Access::ReadWrite),
        }
    }

    /// The access for a domain's own page: its code to run and read, a kernel's read-only
    /// data to read alone, its stack to write.
    const fn of_own(own: Own) -> Access {
        match own {
            Own::Code => Access::Run,
            Own::ReadOnly => Access::Read,
            Own::Stack => Access::ReadWrite,
        }
    }

    /// Whether it lets the domain write the page.
    pub const fn writes(self) -> bool {
        matches!(self, Access::ReadWrite)
    }

    /// Whether it lets the domain run what the page holds.
    pub const fn runs(self) -> bool {
        matches!(self, Access::Run)
    }
}

/// Which mode of the hart a mapping is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Supervisor mode: the kernel.
    Supervisor,
    /// User mode.
    User,
}

impl Mode {
    /// The mode a domain runs in.
    const fn of(domain: Domain) -> Mode {
        if domain.is_user() {
            Mode::User
        } else {
            Mode::Supervisor
        }
    }
}

/// One place a domain's table maps a page: the region, the address there, the access, and
/// the mode. Made only by [`mappings`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapping {
    region: Region,
    address: usize,
    access: Access,
    mode: Mode,
}

impl Mapping {
    /// The region it is in.
    pub const fn region(self) -> Region {
        self.region
    }

    /// The address it maps the page at, in the domain's view of memory.
    pub const fn address(self) -> usize {
        self.address
    }

    /// What it lets the domain do with the page.
    pub const fn access(self) -> Access {
        self.access
    }

    /// Which mode of the hart it is for.
    pub const fn mode(self) -> Mode {
        self.mode
    }
}

/// Every place `domain`'s page table maps `page`: at most one in each region, from the
/// kernel's down.
///
/// - In the kernel's region, in every domain's table, through a kernel's lower tables, its
///   own for a hart's kernel and its entering hart's kernel's for a user domain: that
///   kernel's code to run and its stack to write, at boot's addresses in the machine's
///   memory, for supervisor mode. Nothing else, the page below the stack among it.
/// - In the table's region: the page at its one address, if the domain's row gives it
///   leave on it, with that leave and never to run, for the domain's own mode.
/// - In a user domain's own region: its own code to run and its own stack to write, at the
///   one address every user domain's code or stack has, for user mode. A hart's kernel's
///   table has nothing there.
pub fn mappings(domain: Domain, page: Page) -> impl Iterator<Item = Mapping> {
    mappings_at(domain, Start::KERNEL, page)
        .into_iter()
        .flatten()
}

/// The same, with the kernel's code from `start`: one for each region.
pub(super) fn mappings_at(domain: Domain, start: Start, page: Page) -> [Option<Mapping>; REGIONS] {
    Region::ALL.map(|region| mapping_in(region, domain, start, page))
}

/// Where `domain`'s table maps `page` in `region` alone, with the kernel's code from
/// `start`: that region's one of [`mappings_at`].
pub(super) fn mapping_in(
    region: Region,
    domain: Domain,
    start: Start,
    page: Page,
) -> Option<Mapping> {
    let (address, access, mode) = match region {
        Region::Kernel => (
            start.kernel_address(page)?,
            Access::of_own(kernel_of(domain).own(page)?),
            Mode::Supervisor,
        ),
        Region::Table => (
            page.table_address()?.get(),
            Access::of_leave(domain.leave(page))?,
            Mode::of(domain),
        ),
        Region::Own if domain.is_user() => (
            page.own_address()?.get(),
            Access::of_own(domain.own(page)?),
            Mode::User,
        ),
        Region::Own => return None,
    };
    Some(Mapping {
        region,
        address,
        access,
        mode,
    })
}

/// `domain`'s own pages: its code, then its stack, each from its first page, in rising
/// order of address in the region that maps them, the kernel's for the kernel and its own
/// for a user domain. In those two regions nothing but its owner's own pages is mapped, by
/// `Domain::own`, so these are every page either can map.
pub(super) fn own_pages(domain: Domain) -> impl Iterator<Item = Page> {
    let code = (0..).map_while(move |nth| Page::of(Holds::Code { domain, nth }));
    let stack = (0..).map_while(move |nth| Page::of(Holds::Stack { domain, nth }));
    code.chain(stack)
}
