//! Tests of what the kernel's mode can run: a run is made from every piece of the kernel's
//! own domain, of either scope, but the drain and the send and from no other, each owner's
//! piece is refused with the user domain it is entered in, the drain and the send as begun
//! at their edge alone, all written out here from the table of pieces in `spaces.md` and
//! `programs.md`, and running a run is running its piece by `period` or `period::program`.

use super::*;
use crate::listed::every_scoped_piece;
use sos_pages::fake::Fake;
use sos_pages::store::Memory;
use sos_parts::program::{Piece as ProgramDomain, MACHINE_PROGRAM};
use sos_period::program::{run_program_piece, run_program_step, ProgramPiece};
use sos_period::{run_piece, run_step};
use sos_types::{Seat, Tick};

/// Where `piece` runs, written out here and not taken from the code under test: `Ok` for a
/// piece of the kernel's own the kernel's mode runs; for an owner's piece the user domain it
/// is entered in; and for the drain and the send, that only their edge begins them.
fn written(piece: ScopedPiece) -> Result<(), NoRun> {
    match piece {
        ScopedPiece::Kernel(piece) => match piece {
            Piece::CheckAndFill(_)
            | Piece::Copy(_)
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_) => Ok(()),
            Piece::Drain => Err(NoRun::Edge(AtEdge::Drain)),
            Piece::Send => Err(NoRun::Edge(AtEdge::Send)),
            Piece::Step(doing) => Err(NoRun::User(User::Step(doing))),
            Piece::FirstLook(seat) | Piece::SecondLook(seat) => {
                Err(NoRun::User(User::Observer(seat)))
            }
            Piece::MemberRepair(me) => Err(NoRun::User(User::Observer(Seat::Member(me)))),
        },
        ScopedPiece::Program(piece) => match piece {
            ProgramPiece::CheckAndFill
            | ProgramPiece::Copy(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_)
            | ProgramPiece::Repair(_) => Ok(()),
            ProgramPiece::About(me) | ProgramPiece::References(me) => {
                Err(NoRun::User(User::Observer(Seat::Member(me))))
            }
            ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                Err(NoRun::User(User::Program(ProgramDomain::Observer(seat))))
            }
            ProgramPiece::Step => Err(NoRun::User(User::Program(ProgramDomain::Step))),
        },
    }
}

#[test]
fn a_run_is_made_from_every_piece_of_the_kernel_s_domain_of_either_scope_but_the_drain_and_the_send(
) {
    let mut count = 0;
    for piece in every_scoped_piece().filter(|piece| written(*piece).is_ok()) {
        let run = Run::of(piece);
        assert_eq!(run.map(Run::piece), Ok(piece), "{piece:?}");
        count += 1;
    }
    // Each doing's check and fill and copy, and every vote, record and repair slice's
    // kernel's piece; and the program's doing's two and its vote, record and repair on each
    // hart (`records/briefs/135`, decided 4).
    assert_eq!(count, 2 * 2 + 4 + 4 + 4 + 2 + 4 + 4 + 4);
}

#[test]
fn an_owner_s_piece_makes_no_run_and_gives_the_user_domain_it_is_entered_in() {
    let mut count = 0;
    for piece in every_scoped_piece() {
        let Err(NoRun::User(user)) = written(piece) else {
            continue;
        };
        assert_eq!(Run::of(piece), Err(NoRun::User(user)), "{piece:?}");
        assert_eq!(user.domain(), piece.domain(), "{piece:?}");
        count += 1;
    }
    // Every look, each doing's step, and each member's step 4; and of the program's, each
    // OS member's entry for it and its references, its eight looks, and its step.
    assert_eq!(count, 4 + 4 + 2 + 3 + 3 + 3 + 8 + 1);
}

/// `records/briefs/98-handback.md`, part 6, and `104-handback.md`, part 6: the drain and
/// the send make no run, so neither can be begun as an open piece of the kernel's mode;
/// only the leave their edge makes begins them.
#[test]
fn the_drain_and_the_send_make_no_run() {
    for piece in [Piece::Drain, Piece::Send] {
        assert!(Run::of(ScopedPiece::Kernel(piece)).is_err(), "{piece:?}");
    }
    assert_eq!(
        Run::of(ScopedPiece::Kernel(Piece::Drain)),
        Err(NoRun::Edge(AtEdge::Drain))
    );
    assert_eq!(
        Run::of(ScopedPiece::Kernel(Piece::Send)),
        Err(NoRun::Edge(AtEdge::Send))
    );
}

#[test]
fn running_a_run_is_running_its_piece_by_period_or_by_the_program_s_period() {
    let now = Period::new(Tick::new(1)).unwrap();
    let mut memory = crate::boot::booted(Fake::filled(0));
    let mut twin = memory.clone();
    for piece in every_scoped_piece() {
        // An owner's piece, which has no run, is run as its program runs it, on both.
        let (end, want) = match (Run::of(piece), piece) {
            (Ok(run), ScopedPiece::Kernel(one)) => (
                run.run(&mut Memory::without_device(&mut memory), now),
                run_piece(&mut Memory::without_device(&mut twin), now, one).end,
            ),
            (Ok(run), ScopedPiece::Program(one)) => (
                run.run(&mut Memory::without_device(&mut memory), now),
                run_program_piece(
                    &mut Memory::without_device(&mut twin),
                    now,
                    MACHINE_PROGRAM,
                    one,
                )
                .end,
            ),
            (Err(_), ScopedPiece::Kernel(Piece::Step(doing))) => (
                run_step(&mut Memory::without_device(&mut memory), doing).end,
                run_step(&mut Memory::without_device(&mut twin), doing).end,
            ),
            (Err(_), ScopedPiece::Program(ProgramPiece::Step)) => (
                run_program_step(&mut Memory::without_device(&mut memory), MACHINE_PROGRAM).end,
                run_program_step(&mut Memory::without_device(&mut twin), MACHINE_PROGRAM).end,
            ),
            (Err(_), ScopedPiece::Kernel(other)) => (
                run_piece(&mut Memory::without_device(&mut memory), now, other).end,
                run_piece(&mut Memory::without_device(&mut twin), now, other).end,
            ),
            (Err(_), ScopedPiece::Program(other)) => (
                run_program_piece(
                    &mut Memory::without_device(&mut memory),
                    now,
                    MACHINE_PROGRAM,
                    other,
                )
                .end,
                run_program_piece(
                    &mut Memory::without_device(&mut twin),
                    now,
                    MACHINE_PROGRAM,
                    other,
                )
                .end,
            ),
        };
        assert_eq!(end, want, "{piece:?}");
        assert!(memory == twin, "{piece:?}");
    }
    // The period recorded, so the runs wrote.
    let booted = crate::boot::booted(Fake::filled(0));
    assert!(memory != booted);
}
