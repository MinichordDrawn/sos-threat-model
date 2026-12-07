//! Tests of how a piece is begun: every piece the clock begins in a period, of either
//! scope, each held to the table of domains in `spaces.md` and to `programs.md`, "A period,
//! with a program", written out here.

use super::*;
use crate::begin::{self, Edge};
use sos_clock::{start_of, Reading, Slice, THIS_BUILD};
use sos_period::program::{ProgramPiece, ScopedPiece};
use sos_period::{Period, Piece as KernelPiece, Runs};
use sos_types::{Hart, Third, Tick};

/// The piece after `begin` in its slice, from a reading at `reading`, as the kernel finds
/// it where each piece goes on: after a piece of the kernel's own, by `begin::after`; after
/// a piece entered in user mode, which ends by its call, the piece that call begins, by
/// `begin::at_call`.
fn next(begin: Begin, reading: u64) -> Option<Begin> {
    let reading = Reading::from_counter(reading);
    match way(begin) {
        Way::Kernel(kernel) => begin::after(kernel, reading),
        Way::User(_) => begin::at_call(begin.piece().hart(), reading),
    }
}

/// Every edge of `period` at which a hart may begin a piece: each slice's start, and the
/// middle of a slice in which some hart runs two entries in its halves.
fn edges(period: u64) -> impl Iterator<Item = u64> {
    Slice::every().flat_map(move |slice| {
        let start = start_of(Tick::new(period)) + THIS_BUILD.start(slice);
        let halves = Hart::ALL
            .into_iter()
            .any(|hart| matches!(slice.runs(hart), Runs::Halves(..)));
        let middle = sos_clock::at(Reading::from_counter(start)).middle.count();
        core::iter::once(start).chain(halves.then_some(middle))
    })
}

/// Every piece the clock begins in `period`: on each hart, at each edge, its entry's first
/// piece, and each piece after it as the kernel finds it.
fn every_begin(period: u64) -> impl Iterator<Item = Begin> {
    edges(period).flat_map(move |at| {
        Hart::ALL.into_iter().flat_map(move |hart| {
            let first = match begin::at_edge(hart, Reading::from_counter(at)) {
                Edge::Begin { begin, .. } => Some(begin),
                _ => None,
            };
            core::iter::successors(first, move |begin| next(*begin, at))
        })
    })
}

/// How a piece is begun, in a form written out here: a piece of the kernel's own by the
/// piece it runs and its period, and an owner's by the user domain it is entered in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Begun {
    Kernel(ScopedPiece, Period),
    User(User),
}

/// `way`, as a [`Begun`].
fn begun(way: Way) -> Begun {
    match way {
        Way::Kernel(kernel) => Begun::Kernel(kernel.run().piece(), kernel.now()),
        Way::User(user) => Begun::User(user),
    }
}

/// How `begin` is begun, written out here and not taken from the code under test: the
/// kernel's own pieces of either scope in its mode, in their period; every owner's in user
/// mode, in the owner's domain; the OS member's entry for the program and its references
/// in that member's domain; and every piece of the program's own in the program's domain of
/// that piece.
fn wanted(begin: Begin) -> Begun {
    let now = || begin.period().unwrap();
    let scoped = begin.piece();
    let member = |me| Begun::User(User::Observer(Seat::Member(me)));
    match scoped {
        ScopedPiece::Kernel(piece) => match piece {
            KernelPiece::Drain
            | KernelPiece::CheckAndFill(_)
            | KernelPiece::Copy(_)
            | KernelPiece::Send
            | KernelPiece::Vote(_)
            | KernelPiece::Record(_)
            | KernelPiece::Repair(_) => Begun::Kernel(scoped, now()),
            KernelPiece::Step(doing) => Begun::User(User::Step(doing)),
            KernelPiece::FirstLook(seat) | KernelPiece::SecondLook(seat) => {
                Begun::User(User::Observer(seat))
            }
            KernelPiece::MemberRepair(me) => member(me),
        },
        ScopedPiece::Program(piece) => match piece {
            ProgramPiece::CheckAndFill
            | ProgramPiece::Copy(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_)
            | ProgramPiece::Repair(_) => Begun::Kernel(scoped, now()),
            ProgramPiece::About(me) | ProgramPiece::References(me) => member(me),
            ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                Begun::User(User::Program(Piece::Observer(seat)))
            }
            ProgramPiece::Step => Begun::User(User::Program(Piece::Step)),
        },
    }
}

#[test]
fn every_piece_is_begun_in_the_domain_the_table_of_domains_gives_it() {
    for period in [1, 2, 6] {
        let mut count = 0;
        for begin in every_begin(period) {
            assert_eq!(begun(way(begin)), wanted(begin), "{begin:?}");
            count += 1;
        }
        // The kernel's scope's 29 pieces but the drain and the send: four first looks, two
        // doings of three pieces, four second looks, four votes, four records, and the four
        // repairs' kernel's pieces with the three members' step 4. The program's 26 but the
        // members' references, which their step 4's entry runs: its coordinator's first
        // look, the members' entries for it and its members' first looks, its doing's
        // three, its four second looks, and four votes, four records and four repairs; and
        // its coordinator's first look begun again at the middle of its slice, which is an
        // edge for the members' harts, where its once in a period holds it.
        assert_eq!(count, 27 + 28 + 1, "{period}");
    }
}

#[test]
fn every_owner_s_piece_is_entered_in_user_mode_and_only_the_kernel_s_own_run_in_its_mode() {
    let mut entered = 0;
    let mut run = 0;
    for begin in every_begin(2) {
        match (way(begin), begin.piece().domain()) {
            (Way::User(user), domain) => {
                assert_eq!(user.domain(), domain, "{begin:?}");
                assert!(domain.is_user(), "{begin:?}");
                entered += 1;
            }
            // The kernel's own pieces of either scope are each of its own hart's kernel,
            // which that kernel runs in its mode.
            (Way::Kernel(kernel), domain) => {
                assert_eq!(
                    domain,
                    Domain::HartKernel(begin.piece().hart()),
                    "{begin:?}"
                );
                assert_eq!(kernel.run().piece(), begin.piece(), "{begin:?}");
                assert_eq!(Some(kernel.now()), begin.period(), "{begin:?}");
                run += 1;
            }
        }
    }
    // Every look of either scope, the members' entries for the program, each doing's step
    // and the program's, and each member's step 4; each doing's check and fill and copy,
    // the program's, and every vote, record and repair's kernel's piece of either scope.
    // And the program's coordinator's first look begun again at its slice's middle.
    assert_eq!(entered, 8 + 8 + 3 + 2 + 1 + 3 + 1);
    assert_eq!(run, 2 * 2 + 2 + 2 * (4 + 4 + 4));
}

#[test]
fn every_member_s_step_4_is_entered_in_user_mode_in_its_domain() {
    let mut entered = 0;
    for begin in every_begin(2) {
        if let ScopedPiece::Kernel(KernelPiece::MemberRepair(me)) = begin.piece() {
            let member = User::Observer(Seat::Member(me));
            assert_eq!(way(begin), Way::User(member), "{begin:?}");
            entered += 1;
        }
    }
    assert_eq!(entered, 3);
}

#[test]
fn every_user_domain_is_a_user_and_the_kernel_is_not() {
    // No hart's kernel, in whose kernel each of the kernel's own pieces runs.
    for kernel in Domain::hart_kernels() {
        assert_eq!(User::of(kernel), None, "{kernel:?}");
    }
    let mut count = 0;
    for domain in Domain::entered() {
        assert_eq!(
            User::of(domain).map(User::domain),
            Some(domain),
            "{domain:?}"
        );
        count += 1;
    }
    assert_eq!(count, 11);
    for seat in Seat::ALL {
        assert_eq!(User::of(Domain::Observer(seat)), Some(User::Observer(seat)));
    }
    for member in Third::ALL {
        let seat = Seat::Member(member);
        assert_eq!(User::Observer(seat).domain(), Domain::Observer(seat));
    }
    for doing in Doing::all() {
        assert_eq!(User::of(Domain::Step(doing)), Some(User::Step(doing)));
    }
    for piece in Piece::ALL {
        assert_eq!(User::of(Domain::Program(piece)), Some(User::Program(piece)));
        assert_eq!(User::Program(piece).owner(), None);
    }
}

#[test]
fn every_user_domain_is_one_user_in_the_order_of_the_domains_entered_and_none_is_dropped() {
    assert!(User::all().map(User::domain).eq(Domain::entered()));
    assert_eq!(User::all().count(), 11);
    let mut all = User::all();
    for seat in Seat::ALL {
        assert_eq!(all.next(), Some(User::Observer(seat)));
    }
    for doing in Doing::all() {
        assert_eq!(all.next(), Some(User::Step(doing)));
    }
    for piece in Piece::ALL {
        assert_eq!(all.next(), Some(User::Program(piece)));
    }
    assert_eq!(all.next(), None);
    for (number, user) in User::all().enumerate() {
        assert_eq!(user.number(), Some(number), "{user:?}");
    }
}
