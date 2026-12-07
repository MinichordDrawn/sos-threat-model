//! Which fixed things are real on the machine: all twenty. `spaces.md`, "Code and page
//! tables become real": "A real thing is its whole run of pages"; `protocol.md`,
//! "Everything that is stored", the last three rows; `harts.md`, step 8 of "How it is
//! built, in order": "All twenty named things are real. The six stand-ins go."
//!
//! Every observer's and every step's code and page table is real: its domain's. So is
//! every hart's kernel's: its own code pages, where the link lays its image, and its own
//! page table, as boot builds it. Each member keeps a reference of each, compares each at
//! its first look, and reads nothing else of any kernel.
//!
//! Whether an owner's code and page table are real is decided in one place, [`is_real`],
//! and it says yes of every owner: `leave` asks it for a member's leave on a page of code
//! or of a page table, and `pages`' views ask it. A [`Real`] is made only here, from any
//! fixed thing, and a test holds that [`is_real`] says yes of the owner of each: there is
//! no other kind of fixed thing on the machine. How long a name is on the machine is
//! `paged`'s, from these; who may read a real thing's pages is `leave`'s.
//!
//! No type names a stand-in:
//!
//! ```compile_fail,E0432
//! use sos_parts::real::StandIn;
//! ```
//!
//! ```compile_fail,E0599
//! let _ = sos_parts::page::Stored::Fixed;
//! ```

use crate::domain::Domain;
use crate::fixed::{Fixed, Kind, Owner, FIXED};
use crate::map::Name;
use crate::page::{Holds, KERNEL_CODE_PAGES, PAGE_LEN, PAGE_TABLE_PAGES, USER_CODE_PAGES};
use crate::tables::STEPS;
use sos_types::{FixedId, CODE_AND_PAGE_TABLE, OBSERVERS, SIDES};

/// How many fixed things are real: every one of them.
pub const REAL: usize = FIXED;

/// Whether `owner`'s code and page table are real on the machine: an observer's, a
/// doing's and a hart's kernel's, every owner's. The one place it is decided: every
/// domain's leave on a page of code or of a page table and `pages`' views ask it, and
/// nothing names an owner for it a second time.
pub const fn is_real(owner: Owner) -> bool {
    match owner {
        Owner::Observer(_) | Owner::Doing(_) | Owner::Kernel(_) => true,
    }
}

/// How many pages each fixed thing's run has, by its id: worked out when compiled from the
/// order of the ids, each owner's code and then its page table, the observers, the doings
/// and the harts' kernels in turn, as `fixed` gives them. A test holds it to
/// [`Real::pages`] for every fixed thing.
const RUN_PAGES: [usize; FIXED] = {
    let mut pages = [0; FIXED];
    let users = OBSERVERS + SIDES * STEPS;
    let mut out: &mut [usize] = &mut pages;
    let mut index = 0;
    while let [page, tail @ ..] = out {
        let owner = index / CODE_AND_PAGE_TABLE;
        let table = index % CODE_AND_PAGE_TABLE == 1;
        *page = match (owner < users, table) {
            (true, false) => USER_CODE_PAGES,
            (false, false) => KERNEL_CODE_PAGES,
            (_, true) => PAGE_TABLE_PAGES,
        };
        out = tail;
        index += 1;
    }
    pages
};

/// Where each fixed thing's run begins in a member's run of references, by its id: how many
/// pages the runs of the things before it have. Worked out when compiled, so finding a
/// reference's page is one read of a constant, and not a pass over the real things.
const RUN_STARTS: [usize; FIXED] = {
    let mut starts = [0; FIXED];
    let mut out: &mut [usize] = &mut starts;
    let mut runs: &[usize] = &RUN_PAGES;
    let mut start = 0;
    while let ([at, out_tail @ ..], [pages, runs_tail @ ..]) = (out, runs) {
        *at = start;
        start += *pages;
        out = out_tail;
        runs = runs_tail;
    }
    starts
};

/// A fixed thing as it is on the machine: a domain's code or its page table, the whole run
/// of pages the layout gives it. Made only by [`Real::of`]. Its domain is worked out from
/// its owner, and not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Real(Fixed);

impl Real {
    /// `fixed` as it is on the machine: every fixed thing is real, since [`is_real`] says
    /// yes of every owner, which a test holds.
    pub const fn of(fixed: Fixed) -> Real {
        Real(fixed)
    }

    /// Every real thing, in the order of their ids: every fixed thing.
    pub fn all() -> impl Iterator<Item = Real> {
        Fixed::all().map(Real::of)
    }

    /// How many pages of the real things' runs come before this one's, in the order of
    /// their ids: where its run begins in each member's run of references.
    pub fn before(self) -> usize {
        RUN_STARTS.get(self.0.id().index()).copied().unwrap_or(0)
    }

    /// The real thing whose run holds page `within` of a member's run of references, and
    /// which of its pages that is, or `None` past the runs: the inverse of
    /// [`Real::before`], from the constants alone.
    pub fn at(within: usize) -> Option<(Real, usize)> {
        let (index, nth) =
            RUN_STARTS
                .iter()
                .zip(RUN_PAGES)
                .enumerate()
                .find_map(|(index, (start, pages))| {
                    let nth = within.checked_sub(*start)?;
                    (nth < pages).then_some((index, nth))
                })?;
        let real = Real::of(Fixed::from_id(FixedId::new(index)?)?);
        Some((real, nth))
    }

    /// The fixed thing it is.
    pub const fn fixed(self) -> Fixed {
        self.0
    }

    /// Whose code or page table it is: its owner's own domain, an observer's, a step's or
    /// a hart's kernel's.
    pub const fn domain(self) -> Domain {
        self.0.owner().domain()
    }

    /// How many pages its run has: its domain's bound for code, a hart's kernel's or a user
    /// domain's, or a page table's. A kernel's code is its bound and not where its image
    /// ends, so nothing in the layout moves with the build: every byte of it past the image
    /// is the link's, which fills its section to the bound with zeros in the file.
    pub const fn pages(self) -> usize {
        match (self.0.kind(), self.domain().is_user()) {
            (Kind::Code, true) => USER_CODE_PAGES,
            (Kind::Code, false) => KERNEL_CODE_PAGES,
            (Kind::PageTable, _) => PAGE_TABLE_PAGES,
        }
    }

    /// How many bytes it has: its whole run. It never saturates: every run is a bound
    /// written in `page`, and the pages of the order fit the numbers, which `address`
    /// holds when compiled.
    pub const fn length(self) -> usize {
        self.pages().saturating_mul(PAGE_LEN)
    }

    /// What page `nth` of its run holds: page `nth` of its domain's code or page table.
    pub const fn holds(self, nth: usize) -> Holds {
        let domain = self.domain();
        match self.0.kind() {
            Kind::Code => Holds::Code { domain, nth },
            Kind::PageTable => Holds::PageTable { domain, nth },
        }
    }
}

impl Name {
    /// The real thing this name is, or is a member's reference of, or `None`: every name
    /// but those lies in one page, on the machine as in the simulator.
    pub fn real(self) -> Option<Real> {
        match self {
            Name::Fixed(of) | Name::Reference { of, .. } => Some(Real::of(of)),
            Name::Label { .. }
            | Name::Bytes { .. }
            | Name::Round(_)
            | Name::First { .. }
            | Name::Second { .. }
            | Name::Vote { .. }
            | Name::StagePeriod(_)
            | Name::Stage(_)
            | Name::Input(_) => None,
        }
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
    use crate::tables::Doing;
    use sos_types::{Hart, Seat, MEMBERS};

    /// `harts.md`, step 8: all twenty named things are real, the code and the page table of
    /// every hart's kernel among them, each its own domain's.
    #[test]
    fn every_one_of_the_twenty_is_real_each_its_owner_s_own_domain_s() {
        assert_eq!(REAL, 20);
        assert_eq!(Real::all().count(), 20);
        for owner in Owner::all() {
            assert!(is_real(owner), "{owner:?}");
        }
        let mut want = Seat::ALL
            .map(Domain::Observer)
            .into_iter()
            .chain(Doing::all().map(Domain::Step))
            .chain(Hart::ALL.map(Domain::HartKernel))
            .flat_map(|domain| [(domain, Kind::Code), (domain, Kind::PageTable)]);
        for real in Real::all() {
            assert_eq!(Some((real.domain(), real.fixed().kind())), want.next());
            assert_eq!(real.domain(), real.fixed().owner().domain(), "{real:?}");
        }
        assert_eq!(want.next(), None);
    }

    /// Each real thing's run, and where it begins in a member's references: a kernel's code
    /// 128 pages, a user domain's 16, every page table 19, 798 pages in all.
    #[test]
    fn the_twenty_runs_are_798_pages_a_kernel_s_code_128_a_user_domain_s_16_a_table_19() {
        let mut start = 0;
        for real in Real::all() {
            let pages = match (real.fixed().kind(), real.domain()) {
                (Kind::Code, Domain::HartKernel(_)) => 128,
                (Kind::Code, _) => 16,
                (Kind::PageTable, _) => 19,
            };
            assert_eq!(real.pages(), pages, "{real:?}");
            assert_eq!(real.before(), start, "{real:?}");
            start += pages;
        }
        assert_eq!(start, 798);
    }

    #[test]
    fn a_real_thing_is_its_domain_s_bound_of_pages_the_kernel_s_code_its_bound() {
        for real in Real::all() {
            let pages = real.pages();
            assert_eq!(real.length(), pages * 4096, "{real:?}");
            for nth in [0, pages - 1] {
                let want = match real.fixed().kind() {
                    Kind::Code => Holds::Code {
                        domain: real.domain(),
                        nth,
                    },
                    Kind::PageTable => Holds::PageTable {
                        domain: real.domain(),
                        nth,
                    },
                };
                assert_eq!(real.holds(nth), want, "{real:?}");
            }
        }
    }

    #[test]
    fn the_runs_worked_out_when_compiled_are_each_real_thing_s_in_the_order_of_their_ids() {
        let mut start = 0;
        for fixed in Fixed::all() {
            let index = fixed.id().index();
            let real = Real::of(fixed);
            let pages = real.pages();
            assert_eq!(real.fixed(), fixed);
            assert_eq!(RUN_PAGES[index], pages, "{fixed:?}");
            assert_eq!(RUN_STARTS[index], start, "{fixed:?}");
            assert_eq!(real.before(), start, "{real:?}");
            for nth in [0, pages - 1] {
                assert_eq!(Real::at(start + nth), Some((real, nth)), "{real:?}");
            }
            start += pages;
        }
        assert_eq!(start, crate::page::REAL_PAGES);
        assert_eq!(Real::at(start), None);
        assert_eq!(Real::at(usize::MAX), None);
    }

    #[test]
    fn a_name_is_of_a_real_thing_where_it_is_one_or_a_reference_of_one() {
        let mut met = 0;
        for name in Name::all() {
            let want = match name {
                Name::Fixed(of) | Name::Reference { of, .. } => Some(Real::of(of)),
                _ => None,
            };
            assert_eq!(name.real(), want, "{name:?}");
            met += usize::from(want.is_some());
        }
        assert_eq!(met, REAL * (1 + MEMBERS));
    }
}
