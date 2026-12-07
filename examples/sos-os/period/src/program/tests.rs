//! The tests of a program's period in `period`: the entries of `records/briefs/130`,
//! decided 5, in their order, each piece on its hart, in its phase and its domain, and the
//! one write holding each piece to the writers of `parts`' map.

extern crate std;

use super::*;
use crate::schedule as kernel_schedule;
use sos_parts::program::{Fixed, Name, Writer, STEP_HART};
use sos_types::{Hart, Phase, Seat, Third};
use std::vec::Vec;

/// The period with a program, written out from `programs.md`, "A period, with a program",
/// apart from the code: in; the first look; on H1, H2 and H3 the OS member's entry for the
/// program and then the program's member, and on H0 the program's coordinator; the work;
/// the program's step; out; the second look; the program's second look; and in the vote,
/// the record and each repair, for each hart, the kernel's scope and then the program's.
fn written_out() -> Vec<Scoped> {
    use crate::Entry as K;
    let mut all = Vec::new();
    let kernel: Vec<K> = kernel_schedule().collect();
    let (firsts, rest): (Vec<K>, Vec<K>) = kernel
        .iter()
        .partition(|entry| matches!(entry, K::Drain | K::FirstLook(_)));
    all.extend(firsts.into_iter().map(Scoped::Kernel));
    all.extend(Third::ALL.map(|m| Scoped::Program(ProgramEntry::About(m))));
    all.extend(Seat::ALL.map(|seat| Scoped::Program(ProgramEntry::FirstLook(seat))));
    let doings: Vec<K> = rest
        .iter()
        .copied()
        .filter(|entry| matches!(entry, K::Doing(_)))
        .collect();
    all.extend(doings.into_iter().map(Scoped::Kernel));
    all.push(Scoped::Program(ProgramEntry::Doing));
    all.push(Scoped::Kernel(K::Send));
    all.extend(Seat::ALL.map(|seat| Scoped::Kernel(K::SecondLook(seat))));
    all.extend(Seat::ALL.map(|seat| Scoped::Program(ProgramEntry::SecondLook(seat))));
    for hart in Hart::ALL {
        all.push(Scoped::Kernel(K::Vote(hart)));
        all.push(Scoped::Program(ProgramEntry::Vote(hart)));
    }
    for hart in Hart::ALL {
        all.push(Scoped::Kernel(K::Record(hart)));
        all.push(Scoped::Program(ProgramEntry::Record(hart)));
    }
    for hart in Hart::ALL {
        all.push(Scoped::Kernel(K::Repair(hart)));
        all.push(Scoped::Program(ProgramEntry::Repair(hart)));
    }
    all
}

#[test]
fn a_period_with_a_program_runs_the_entries_of_the_page_in_their_order() {
    let given: Vec<Scoped> = with_a_program().collect();
    assert_eq!(given, written_out());
}

#[test]
fn the_kernel_s_entries_with_a_program_are_its_schedule_in_its_order() {
    let kernel: Vec<crate::Entry> = with_a_program()
        .filter_map(|entry| match entry {
            Scoped::Kernel(entry) => Some(entry),
            Scoped::Program(_) => None,
        })
        .collect();
    assert!(kernel.into_iter().eq(kernel_schedule()));
}

#[test]
fn each_program_entry_is_in_the_phase_and_on_the_hart_the_page_gives() {
    for entry in with_a_program() {
        let Scoped::Program(entry) = entry else {
            continue;
        };
        let (phase, hart) = match entry {
            ProgramEntry::About(m) => (Phase::FirstLook, Seat::Member(m).hart()),
            ProgramEntry::FirstLook(seat) => (Phase::FirstLook, seat.hart()),
            ProgramEntry::Doing => (Phase::Work, Hart::H2),
            ProgramEntry::SecondLook(seat) => (Phase::SecondLook, seat.hart()),
            ProgramEntry::Vote(hart) => (Phase::Vote, hart),
            ProgramEntry::Record(hart) => (Phase::Record, hart),
            ProgramEntry::Repair(hart) => (Phase::Repair, hart),
        };
        assert_eq!((entry.phase(), entry.hart()), (phase, hart), "{entry:?}");
    }
}

#[test]
fn a_program_entry_s_pieces_follow_each_other_and_each_writes_as_its_domain() {
    for entry in with_a_program() {
        let Scoped::Program(entry) = entry else {
            continue;
        };
        let mut piece = Some(entry.first_piece());
        let mut pieces = Vec::new();
        while let Some(now) = piece {
            assert_eq!(now.entry(), entry, "{now:?}");
            pieces.push(now);
            piece = now.next();
        }
        let want = match entry {
            ProgramEntry::Doing => std::vec![ProgramPiece::CheckAndFill, ProgramPiece::Step],
            // On a member's hart the member's references first, in its own domain, right
            // after its step 4 of the kernel's scope's repair, so the machine enters that
            // domain once in the slice; then the hart's kernel's (`records/briefs/135`).
            ProgramEntry::Repair(hart) => match hart.seat() {
                Seat::Member(m) => {
                    std::vec![ProgramPiece::References(m), ProgramPiece::Repair(hart)]
                }
                Seat::Coordinator => std::vec![ProgramPiece::Repair(hart)],
            },
            other => std::vec![other.first_piece()],
        };
        assert_eq!(pieces, want, "{entry:?}");
        for piece in pieces {
            let writer = match piece {
                ProgramPiece::About(m) | ProgramPiece::References(m) => Writer::Member(m),
                ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                    Writer::Observer(seat)
                }
                ProgramPiece::Step => Writer::Step,
                _ => Writer::Kernel(piece.entry().hart()),
            };
            assert_eq!(piece.writer(), writer, "{piece:?}");
        }
    }
    // The copy follows the step only on the step's call, which the runner takes.
    assert_eq!(
        ProgramPiece::Copy(Call::InFirstHalf).entry(),
        ProgramEntry::Doing
    );
    assert_eq!(
        ProgramPiece::Copy(Call::Late).writer(),
        Writer::Kernel(STEP_HART)
    );
}

#[test]
fn the_one_write_lets_a_program_s_piece_write_exactly_what_the_map_gives_its_writer() {
    let mut pieces: Vec<ProgramPiece> = Vec::new();
    for entry in with_a_program() {
        if let Scoped::Program(entry) = entry {
            let mut piece = Some(entry.first_piece());
            while let Some(now) = piece {
                pieces.push(now);
                piece = now.next();
            }
        }
    }
    pieces.push(ProgramPiece::Copy(Call::InFirstHalf));
    for piece in pieces {
        for name in Name::all() {
            let allowed = store::one_writer(piece, name).is_ok();
            assert_eq!(
                allowed,
                name.written_by(piece.phase(), piece.writer()),
                "{piece:?} {name:?}"
            );
        }
    }
    let _ = Fixed::all();
}

/// Every piece of a program's entry, in the period's order, the copy after the step.
fn every_piece() -> Vec<ProgramPiece> {
    let mut pieces = Vec::new();
    for entry in with_a_program() {
        if let Scoped::Program(entry) = entry {
            let mut piece = Some(entry.first_piece());
            while let Some(now) = piece {
                pieces.push(now);
                piece = now.next();
            }
        }
    }
    pieces.push(ProgramPiece::Copy(Call::InFirstHalf));
    pieces
}

/// `records/briefs/135`: a program's piece runs in the domain its writer writes from, said
/// here apart from the code: the OS member's entry for the program and its references in
/// that member's own domain; an observer of the program's ring and its step each in the
/// program's domain of that piece; and every kernel's piece in its hart's kernel.
#[test]
fn each_program_s_piece_runs_in_the_domain_of_its_writer_on_its_entry_s_hart() {
    use sos_parts::domain::Domain;
    use sos_parts::program::Piece;
    for piece in every_piece() {
        let want = match piece.writer() {
            Writer::Member(m) => Domain::Observer(Seat::Member(m)),
            Writer::Observer(seat) => Domain::Program(Piece::Observer(seat)),
            Writer::Step => Domain::Program(Piece::Step),
            Writer::Kernel(hart) => Domain::HartKernel(hart),
            other => unreachable!("{piece:?} writes as {other:?}"),
        };
        assert_eq!(piece.domain(), want, "{piece:?}");
        assert_eq!(piece.hart(), piece.entry().hart(), "{piece:?}");
        if let Some(by) = piece.domain().entered_by() {
            assert_eq!(by, piece.hart(), "{piece:?}");
        }
    }
}

/// A piece of either scope says its entry, its hart and its domain as its own scope's piece
/// does, and what follows it in its entry.
#[test]
fn a_scoped_piece_is_its_scope_s_piece_entry_hart_domain_and_next() {
    for piece in every_piece() {
        let scoped = ScopedPiece::Program(piece);
        assert_eq!(scoped.entry(), Scoped::Program(piece.entry()));
        assert_eq!(scoped.hart(), piece.hart());
        assert_eq!(scoped.domain(), piece.domain());
        assert_eq!(scoped.next(), piece.next().map(ScopedPiece::Program));
    }
    for entry in kernel_schedule() {
        let mut piece = Some(entry.first_piece());
        while let Some(now) = piece {
            let scoped = ScopedPiece::Kernel(now);
            assert_eq!(scoped.entry(), Scoped::Kernel(now.entry()));
            assert_eq!(scoped.hart(), now.hart());
            assert_eq!(scoped.domain(), now.domain());
            assert_eq!(scoped.next(), now.next().map(ScopedPiece::Kernel));
            piece = now.next();
        }
    }
    for entry in with_a_program() {
        let first = entry.first_piece();
        assert_eq!(first.entry(), entry, "{entry:?}");
        assert_eq!(entry.hart(), first.hart(), "{entry:?}");
        let phase = match entry {
            Scoped::Kernel(one) => one.phase(),
            Scoped::Program(one) => one.phase(),
        };
        assert_eq!(entry.phase(), phase, "{entry:?}");
    }
}

/// `records/briefs/135`: the pieces an observer's program runs, an OS member's entry for
/// the program and its references and the program's ring's looks, are the program's
/// pieces in a user domain that are not its step; no kernel's piece and not the step is
/// one; and each is the piece it was made of.
#[test]
fn a_piece_an_observer_s_program_runs_is_a_user_piece_of_the_program_s_but_its_step() {
    let mut count = 0;
    for piece in every_piece() {
        let user = piece.domain().is_user() && piece != ProgramPiece::Step;
        match ProgramObserverPiece::of(piece) {
            Some(observer) => {
                assert!(user, "{piece:?}");
                assert_eq!(observer.piece(), piece);
                count += 1;
            }
            None => assert!(!user, "{piece:?}"),
        }
    }
    // Three members' entries for the program, eight looks and three members' references.
    assert_eq!(count, 3 + 8 + 3);
}
