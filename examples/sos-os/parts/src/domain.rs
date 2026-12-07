//! Domains: where a piece runs, a mode of the hart together with an address space.
//! `spaces.md`, "Domains"; `harts.md`, "The harts" and steps 4 and 6 of "How it is built, in
//! order".
//!
//! Each hart has a kernel of its own, [`Domain::HartKernel`], a variant that holds its hart,
//! so one hart's kernel is never taken for another's. Each observer is a domain, and so is
//! each doing's step. With one part those are ten, the four harts' kernels and the six user
//! domains; and the machine's program's five pieces, [`Domain::Program`], make fifteen,
//! [`Domain::all`] (`records/briefs/133`). Each has a page table boot builds, and each hart begins in its
//! own kernel, the booting one too, and runs its own hart's entries there, under its own
//! table.
//!
//! Every kernel piece is of its own hart's kernel, and every kernel's write is made from it:
//! a hart's kernel is the domain a kernel piece runs in and a hart's kernel writes from,
//! [`Domain::of`]. Every user domain is entered by one hart, [`Domain::entered_by`], from
//! that hart's own kernel, whose lower tables its first table points at.
//!
//! Boot is no domain. It is a program of its own, which runs with translation off and runs
//! no piece; its code, its stack and the page below it are pages of the order in no domain
//! (`page`'s `Boot`), and no domain has leave on them.
//!
//! The order of [`Domain::all`] is the one order of the domains, and a user domain's number
//! among the user domains is its place in [`Domain::users`]: neither is written a second
//! time.
//!
//! How many user domains each hart enters, [`users_entered`], and each user domain's place
//! among those its hart enters, [`Domain::among_its_hart_s`], are worked out once, when
//! compiled, from the seats and the step table in the order of [`Domain::users`]: the layout
//! lays each user domain's code and page table in the block of the hart that enters it
//! (`records/briefs/80`, decided 1), in that order, so where each lies is a read of a
//! constant.

use crate::map::Writer;
use crate::program::{Piece, PROGRAMS};
use crate::tables::{Doing, StepRow, STEPS, STEP_TABLE};
use sos_types::program::PIECES;
use sos_types::{Hart, Seat, Side, HARTS, OBSERVERS, SIDES};

/// How many user domains of the kernel's scope there are: each observer, and each doing's
/// step.
pub const USER_DOMAINS: usize = OBSERVERS + STEPS * SIDES;

/// How many harts' kernels there are: one for each hart, each the domain of its hart's
/// kernel pieces.
pub const HART_KERNELS: usize = HARTS;

/// How many domains the programs of the machine's system have: one for each piece of each
/// (`records/briefs/133`, decided 5).
pub const PROGRAM_DOMAINS: usize = PROGRAMS * PIECES;

/// How many domains there are, each with a page table boot builds: the harts' kernels, the
/// kernel's scope's user domains and the program's.
pub const DOMAINS: usize = HART_KERNELS + USER_DOMAINS + PROGRAM_DOMAINS;

/// Where a piece runs: the mode of the hart and the address space it runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    /// This hart's own kernel, in supervisor mode: the domain of each of its hart's kernel
    /// pieces, and the one its hart's kernel writes from. It lies in pages of its own and
    /// runs from where boot lies, the address every kernel is linked to run from
    /// (`address`, `Page::kernel_address`).
    HartKernel(Hart),
    /// The observer in this seat, in user mode.
    Observer(Seat),
    /// This doing's step, in user mode.
    Step(Doing),
    /// This piece of the program, in user mode: its step, or an observer of its ring
    /// (`programs.md`, "A program": five pieces of code, each a user program in an address
    /// space of its own).
    Program(Piece),
}

impl Domain {
    /// Every domain: the harts' kernels in the order of the harts, then the kernel's scope's
    /// user domains in the order of [`Domain::users`], then the program's in the order of its
    /// pieces. Boot builds a page table for each of these, and for no other.
    pub fn all() -> impl Iterator<Item = Domain> {
        Domain::hart_kernels()
            .chain(Domain::users())
            .chain(Domain::programs())
    }

    /// The program's domains, one for each of its pieces, in the order of its pieces: its
    /// step, then the observers of its ring in seat order.
    pub fn programs() -> impl Iterator<Item = Domain> {
        Piece::ALL.map(Domain::Program).into_iter()
    }

    /// Every user domain a hart enters: the kernel's scope's, in the order of
    /// [`Domain::users`], then the program's, in the order of its pieces.
    pub fn entered() -> impl Iterator<Item = Domain> {
        Domain::users().chain(Domain::programs())
    }

    /// Every hart's own kernel, in the order of the harts.
    pub fn hart_kernels() -> impl Iterator<Item = Domain> {
        Hart::ALL.map(Domain::HartKernel).into_iter()
    }

    /// Every user domain of the kernel's scope: the observers in seat order, then the doings'
    /// steps in table order and side order. The program's are [`Domain::programs`].
    pub fn users() -> impl Iterator<Item = Domain> {
        Seat::ALL
            .map(Domain::Observer)
            .into_iter()
            .chain(Doing::all().map(Domain::Step))
    }

    /// Whether this domain runs in user mode: every domain but a hart's kernel.
    pub const fn is_user(self) -> bool {
        match self {
            Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => true,
            Domain::HartKernel(_) => false,
        }
    }

    /// The one hart that enters this user domain, `harts.md`, "What each kernel can touch":
    /// an observer's by the hart that carries it, a step's by the hart that does it, and a
    /// program's piece by the hart that enters that piece. `None` for a hart's kernel, which
    /// is entered by no one.
    pub const fn entered_by(self) -> Option<Hart> {
        match self {
            Domain::Observer(seat) => Some(seat.hart()),
            Domain::Step(doing) => Some(doing.hart()),
            Domain::Program(piece) => Some(piece.hart()),
            Domain::HartKernel(_) => None,
        }
    }

    /// This domain's place in [`Domain::users`], or `None` for a hart's kernel and a
    /// program's domain.
    pub fn user_number(self) -> Option<usize> {
        Domain::users().position(|user| user == self)
    }

    /// The user domain at place `number` of [`Domain::users`], or `None` past its end.
    pub fn user(number: usize) -> Option<Domain> {
        Domain::users().nth(number)
    }

    /// The domain a writer writes from: a hart's kernel from that hart's own kernel, with the
    /// hart the writer holds; an observer from its own domain; a doing's step from its own.
    /// Nobody writes from no domain.
    pub const fn of(writer: Writer) -> Option<Domain> {
        match writer {
            Writer::Kernel(hart) => Some(Domain::HartKernel(hart)),
            Writer::Observer(seat) => Some(Domain::Observer(seat)),
            Writer::Step(doing) => Some(Domain::Step(doing)),
            Writer::Nobody => None,
        }
    }

    /// Who writes a name of the kernel's scope's map from this domain, the other way of
    /// [`Domain::of`]: a hart's kernel as that hart's kernel, with the hart it holds; an
    /// observer as itself; a doing's step as itself. A program's piece writes no name of the
    /// kernel's scope, as nobody: its own things are named by a program's map, with writers
    /// of their own. No domain of the kernel's scope writes as nobody.
    pub const fn writer(self) -> Writer {
        match self {
            Domain::HartKernel(hart) => Writer::Kernel(hart),
            Domain::Observer(seat) => Writer::Observer(seat),
            Domain::Step(doing) => Writer::Step(doing),
            Domain::Program(_) => Writer::Nobody,
        }
    }

    /// This user domain of the kernel's scope's place among the user domains its hart
    /// enters, in the order of [`Domain::users`]: 0 for the first that hart enters. `None`
    /// for a hart's kernel, which is entered by no one, and for a program's domain, whose
    /// place is its piece's, `Piece::among_its_hart_s`. One read of a constant worked out
    /// when compiled.
    pub fn among_its_hart_s(self) -> Option<usize> {
        among_at(self.user_number()?)
    }
}

/// The place, among the user domains its hart enters, of the user domain at place `place`
/// of [`Domain::users`], or `None` past the user domains. One read of [`AMONG`].
pub(crate) fn among_at(place: usize) -> Option<usize> {
    AMONG.get(place).copied()
}

/// How many user domains `hart` enters: one read of [`ENTERED`], so it is worked out as a
/// kernel and the layout are compiled.
pub const fn users_entered(hart: Hart) -> usize {
    *hart.pick(&ENTERED)
}

/// The hart that enters the user domain at place `place` of [`Domain::users`], or `None`
/// past the user domains: the hart that carries each observer, in seat order, then the
/// hart that does each doing, in table order and side order, read from the seats and the
/// step table as [`Domain::users`] orders them. Asked only when compiled, by [`ENTERING`].
const fn entering(place: usize) -> Option<Hart> {
    let mut left = place;
    let mut seats: &[Seat] = &Seat::ALL;
    while let [seat, more @ ..] = seats {
        if left == 0 {
            return Some(seat.hart());
        }
        left = left.saturating_sub(1);
        seats = more;
    }
    let mut rows: &[StepRow] = &STEP_TABLE;
    while let [row, more_rows @ ..] = rows {
        let mut sides: &[Side] = &Side::ALL;
        while let [side, more @ ..] = sides {
            if left == 0 {
                return Some(row.hart(*side));
            }
            left = left.saturating_sub(1);
            sides = more;
        }
        rows = more_rows;
    }
    None
}

/// The hart that enters each user domain, by its place in [`Domain::users`]. Worked out once,
/// when compiled; a test holds it to [`Domain::entered_by`] for every user domain.
const ENTERING: [Hart; USER_DOMAINS] = {
    let mut harts = [Hart::H0; USER_DOMAINS];
    let mut left: &mut [Hart] = &mut harts;
    let mut place = 0;
    while let [slot, rest @ ..] = left {
        if let Some(hart) = entering(place) {
            *slot = hart;
        }
        place += 1;
        left = rest;
    }
    harts
};

// Every user domain has a hart that enters it, read from the seats and the step table: a
// count of user domains that the two do not fill does not build.
const _: () = assert!(
    entering(USER_DOMAINS - 1).is_some() && entering(USER_DOMAINS).is_none(),
    "the user domains are not the seats and the doings"
);

/// Each user domain's place among the user domains its hart enters, by its place in
/// [`Domain::users`]: how many before it in that order its hart enters. Worked out once,
/// when compiled.
const AMONG: [usize; USER_DOMAINS] = {
    let mut among = [0; USER_DOMAINS];
    let mut seen = [0; HARTS];
    let mut left: &mut [usize] = &mut among;
    let mut harts: &[Hart] = &ENTERING;
    while let ([slot, rest @ ..], [hart, more @ ..]) = (left, harts) {
        let count = hart.pick_mut(&mut seen);
        *slot = *count;
        *count += 1;
        left = rest;
        harts = more;
    }
    among
};

/// How many user domains each hart enters, in the order of the harts. Worked out once, when
/// compiled.
const ENTERED: [usize; HARTS] = {
    let mut entered = [0; HARTS];
    let mut harts: &[Hart] = &ENTERING;
    while let [hart, more @ ..] = harts {
        *hart.pick_mut(&mut entered) += 1;
        harts = more;
    }
    entered
};

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::tables::Row;
    use sos_types::{Hart, Side, Third};

    #[test]
    fn with_one_part_and_a_program_there_are_fifteen_domains() {
        assert_eq!(Domain::all().count(), 15);
        assert_eq!(Domain::entered().count(), 11);
    }

    #[test]
    fn with_one_part_there_are_ten_domains_the_four_harts_kernels_four_observers_and_two_steps() {
        let row = Row::all().next().unwrap();
        let want = [
            Domain::HartKernel(Hart::H0),
            Domain::HartKernel(Hart::H1),
            Domain::HartKernel(Hart::H2),
            Domain::HartKernel(Hart::H3),
            Domain::Observer(Seat::Coordinator),
            Domain::Observer(Seat::Member(Third::Zero)),
            Domain::Observer(Seat::Member(Third::One)),
            Domain::Observer(Seat::Member(Third::Two)),
            Domain::Step(Doing::new(row, Side::A)),
            Domain::Step(Doing::new(row, Side::B)),
        ];
        assert!(Domain::all().take(10).eq(want));
        assert_eq!((DOMAINS, HART_KERNELS, USER_DOMAINS), (15, 4, 6));
        assert_eq!(Domain::all().count(), DOMAINS);
        assert!(Domain::hart_kernels().eq(want.into_iter().take(4)));
        assert!(Domain::users().eq(want.into_iter().skip(4)));
    }

    /// `records/briefs/133`, decided 3 and 5: the program's five pieces are domains of their
    /// own, after the kernel's scope's ten, in the order of its pieces, each a user domain
    /// entered by the hart that enters the piece: the step by H2, the coordinator by H0 and
    /// each member by its hart. None is a user domain of the kernel's scope.
    #[test]
    fn the_program_s_five_pieces_are_five_domains_more_each_entered_by_its_piece_s_hart() {
        let want = [
            (Piece::Step, Hart::H2),
            (Piece::Observer(Seat::Coordinator), Hart::H0),
            (Piece::Observer(Seat::Member(Third::Zero)), Hart::H1),
            (Piece::Observer(Seat::Member(Third::One)), Hart::H2),
            (Piece::Observer(Seat::Member(Third::Two)), Hart::H3),
        ];
        assert!(Domain::programs().eq(want.map(|(piece, _)| Domain::Program(piece))));
        assert_eq!((DOMAINS, PROGRAM_DOMAINS), (15, 5));
        assert_eq!(Domain::all().count(), DOMAINS);
        assert!(Domain::all().skip(10).eq(Domain::programs()));
        assert!(Domain::entered().eq(Domain::users().chain(Domain::programs())));
        for (piece, hart) in want {
            let domain = Domain::Program(piece);
            assert!(domain.is_user(), "{domain:?}");
            assert_eq!(domain.entered_by(), Some(hart), "{domain:?}");
            assert_eq!(domain.user_number(), None, "{domain:?}");
            assert_eq!(domain.writer(), Writer::Nobody, "{domain:?}");
        }
    }

    #[test]
    fn every_domain_but_a_hart_s_kernel_is_a_user_domain_numbered_by_its_place() {
        for kernel in Domain::hart_kernels() {
            assert!(!kernel.is_user(), "{kernel:?}");
            assert_eq!(kernel.user_number(), None, "{kernel:?}");
        }
        let mut count = 0;
        for (number, domain) in Domain::users().enumerate() {
            assert!(domain.is_user(), "{domain:?}");
            assert_eq!(domain.user_number(), Some(number), "{domain:?}");
            assert_eq!(Domain::user(number), Some(domain), "{domain:?}");
            count += 1;
        }
        assert_eq!(count, USER_DOMAINS);
        assert_eq!(Domain::user(USER_DOMAINS), None);
        assert_eq!(Domain::user(usize::MAX), None);
    }

    #[test]
    fn each_hart_has_a_kernel_of_its_own_that_is_not_another_hart_s() {
        let want = [Hart::H0, Hart::H1, Hart::H2, Hart::H3].map(Domain::HartKernel);
        assert!(Domain::hart_kernels().eq(want));
        assert_eq!(HART_KERNELS, 4);
        for (k, kernel) in want.into_iter().enumerate() {
            assert!(!kernel.is_user(), "{kernel:?}");
            assert_eq!(kernel.user_number(), None, "{kernel:?}");
            let once = Domain::all().filter(|domain| *domain == kernel).count();
            assert_eq!(once, 1, "{kernel:?}");
            for other in want.into_iter().skip(k + 1) {
                assert_ne!(kernel, other);
            }
        }
        // Every domain is a hart's kernel or a user domain: there is no other kind.
        for domain in Domain::all() {
            let kind = match domain {
                Domain::HartKernel(_) => false,
                Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => true,
            };
            assert_eq!(domain.is_user(), kind, "{domain:?}");
        }
    }

    #[test]
    fn a_user_domain_is_entered_by_the_hart_that_carries_it_or_does_it_and_a_kernel_by_none() {
        // `protocol.md`, "Who is where", and the step table for the counter, written out.
        let row = Row::all().next().unwrap();
        let want = [
            (Domain::Observer(Seat::Coordinator), Some(Hart::H0)),
            (Domain::Observer(Seat::Member(Third::Zero)), Some(Hart::H1)),
            (Domain::Observer(Seat::Member(Third::One)), Some(Hart::H2)),
            (Domain::Observer(Seat::Member(Third::Two)), Some(Hart::H3)),
            (Domain::Step(Doing::new(row, Side::A)), Some(Hart::H0)),
            (Domain::Step(Doing::new(row, Side::B)), Some(Hart::H2)),
        ];
        for (domain, hart) in want {
            assert_eq!(domain.entered_by(), hart, "{domain:?}");
        }
        for kernel in Domain::hart_kernels() {
            assert_eq!(kernel.entered_by(), None, "{kernel:?}");
        }
    }

    /// How many user domains each hart enters, and each user domain's place among those of
    /// its hart, written out from `protocol.md`'s "Who is where" and the step table for the
    /// counter: H0 the coordinator and side A's step, H1 member 0, H2 member 1 and side B's
    /// step, H3 member 2.
    #[test]
    fn each_hart_enters_the_user_domains_written_out_each_at_its_place_among_them() {
        let row = Row::all().next().unwrap();
        let want = [
            (Domain::Observer(Seat::Coordinator), 0),
            (Domain::Observer(Seat::Member(Third::Zero)), 0),
            (Domain::Observer(Seat::Member(Third::One)), 0),
            (Domain::Observer(Seat::Member(Third::Two)), 0),
            (Domain::Step(Doing::new(row, Side::A)), 1),
            (Domain::Step(Doing::new(row, Side::B)), 1),
        ];
        for (domain, among) in want {
            assert_eq!(domain.among_its_hart_s(), Some(among), "{domain:?}");
        }
        for kernel in Domain::hart_kernels() {
            assert_eq!(kernel.among_its_hart_s(), None, "{kernel:?}");
        }
        assert_eq!(Hart::ALL.map(users_entered), [2, 1, 2, 1]);
        for (place, domain) in Domain::users().enumerate() {
            assert_eq!(Some(ENTERING[place]), domain.entered_by(), "{domain:?}");
            let before = Domain::users()
                .take(place)
                .filter(|other| other.entered_by() == domain.entered_by())
                .count();
            assert_eq!(domain.among_its_hart_s(), Some(before), "{domain:?}");
        }
        assert_eq!(among_at(USER_DOMAINS), None);
        const H2: usize = users_entered(Hart::H2);
        assert_eq!(H2, 2);
    }

    #[test]
    fn a_kernel_of_any_hart_writes_from_its_own_kernel_and_every_other_writer_from_its_own() {
        for hart in Hart::ALL {
            assert_eq!(
                Domain::of(Writer::Kernel(hart)),
                Some(Domain::HartKernel(hart))
            );
        }
        for seat in Seat::ALL {
            assert_eq!(
                Domain::of(Writer::Observer(seat)),
                Some(Domain::Observer(seat))
            );
        }
        for doing in Doing::all() {
            assert_eq!(Domain::of(Writer::Step(doing)), Some(Domain::Step(doing)));
        }
        assert_eq!(Domain::of(Writer::Nobody), None);
    }

    #[test]
    fn each_domain_of_the_kernel_s_scope_s_writer_writes_from_it_and_none_is_nobody() {
        let mut met = 0;
        for domain in Domain::hart_kernels().chain(Domain::users()) {
            let writer = domain.writer();
            assert_ne!(writer, Writer::Nobody, "{domain:?}");
            assert_eq!(Domain::of(writer), Some(domain), "{domain:?}");
            met += 1;
        }
        assert_eq!(met, 4 + 6);
        for hart in Hart::ALL {
            assert_eq!(Domain::HartKernel(hart).writer(), Writer::Kernel(hart));
        }
    }
}
