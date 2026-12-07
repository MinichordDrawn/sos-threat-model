//! The test of a period with the machine's program run as the machine runs it: slice by
//! slice and hart by hart, each hart's entries of the slice one after another, or in the
//! slice's two halves, its kernel's pieces by `period` and every piece in a user domain by
//! the user program of that domain, asked at a reading of the slice, or of its half; a
//! user piece not entered ends its entry, and after a user program's call the kernel's
//! piece that follows the run of pieces of that one domain. Held, period by period, to the
//! same periods run entry by entry in the order the simulator runs them, by `period` and
//! `period::program` alone (`records/briefs/135`, decided 1, 3 and 4).

use super::*;
use crate::booted::{booted, Typing};
use crate::readings::first;
use sos_clock::{Reading, Slice};
use sos_pages::fake::Fake;
use sos_pages::store::Memory;
use sos_parts::domain::Domain;
use sos_parts::program::{Fixed as ProgramFixed, Name as ProgramName, Piece as ProgramDomain};
use sos_period::program::{
    program_begins, run_program_piece, with_a_program, Call, ProgramEntry, ProgramPiece, Scoped,
    ScopedPiece,
};
use sos_period::{begins, run_piece, Begins, End, Period, Runs};
use sos_types::{Hart, Tick};
use std::vec::Vec;

extern crate std;

/// The pieces of `entry` in order, the program's copy after its step, as the step's call
/// in the first half of its slice begins it.
fn pieces(entry: Scoped) -> Vec<ScopedPiece> {
    let mut all: Vec<ScopedPiece> =
        core::iter::successors(Some(entry.first_piece()), |piece| piece.next()).collect();
    if entry == Scoped::Program(ProgramEntry::Doing) {
        all.push(ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf)));
    }
    all
}

/// How `piece` is begun over `pages`, by `period`'s rule or the program's.
fn begun(pages: &mut Fake, piece: ScopedPiece) -> Begins {
    let store = Memory::without_device(pages);
    match piece {
        ScopedPiece::Kernel(piece) => begins(&store, piece).unwrap(),
        ScopedPiece::Program(piece) => program_begins(&store, piece).unwrap(),
    }
}

/// Runs `piece`, a kernel's piece, over `pages` in `now` by `period` alone, the drain's
/// way in answering as the tests type: how it ended.
fn run_kernel_s(pages: &mut Fake, now: Period, piece: ScopedPiece) -> End<sos_pages::store::Stop> {
    let mut store = Memory::reading(pages, Typing::in_period(now));
    match piece {
        ScopedPiece::Kernel(piece) => run_piece(&mut store, now, piece).end,
        ScopedPiece::Program(piece) => {
            run_program_piece(&mut store, now, MACHINE_PROGRAM, piece).end
        }
    }
}

/// Runs `entry` in `now` over `pages` by `period` alone, its pieces one after another as the
/// simulator runs them: a user piece not entered ends the entry, a piece that goes on is
/// followed by the next, and the program's step by its copy.
fn alone(pages: &mut Fake, now: Period, entry: Scoped) {
    let all = pieces(entry);
    let mut at = 0;
    while let Some(piece) = all.get(at).copied() {
        if begun(pages, piece) == Begins::NotEntered {
            return;
        }
        if run_kernel_s(pages, now, piece) != End::GoesOn {
            return;
        }
        at += 1;
    }
}

/// The user program of the user domain `domain`.
fn program_of(domain: Domain) -> Program {
    match domain {
        Domain::Observer(seat) => Program::Observer(seat),
        Domain::Step(doing) => Program::Step(doing.step(), doing.side()),
        Domain::Program(ProgramDomain::Observer(seat)) => Program::ProgramObserver(seat),
        Domain::Program(ProgramDomain::Step) => Program::ProgramStep,
        Domain::HartKernel(hart) => unreachable!("{hart:?}'s kernel is no user program"),
    }
}

/// Runs `entries`, one hart's in a slice, one after another, over `pages` in `now`, as the
/// machine does: a kernel's piece by `period`, the next on its going on and the next
/// entry's first on its ending its entry; a user piece, entered if `period` says so and
/// otherwise its entry ended, by the user program of its domain asked at `reading`, and
/// after that program's call the piece that follows the run of pieces of that domain.
fn walk(pages: &mut Fake, now: Period, entries: &[Scoped], reading: u64) {
    let all: Vec<(usize, ScopedPiece)> = entries
        .iter()
        .enumerate()
        .flat_map(|(k, entry)| pieces(*entry).into_iter().map(move |piece| (k, piece)))
        .collect();
    let next_entry = |k: usize| {
        all.iter()
            .position(|(one, _)| *one > k)
            .unwrap_or(all.len())
    };
    let mut at = 0;
    while let Some((k, piece)) = all.get(at).copied() {
        if begun(pages, piece) == Begins::NotEntered {
            at = next_entry(k);
            continue;
        }
        let domain = piece.domain();
        if !domain.is_user() {
            at = match run_kernel_s(pages, now, piece) {
                End::GoesOn => at + 1,
                End::Ends => next_entry(k),
                End::Stopped(stop) => unreachable!("{piece:?}: {stop:?}"),
            };
            continue;
        }
        let ending = program_of(domain).run(pages, || Reading::from_counter(reading));
        assert_eq!(ending, Ending::Done, "{piece:?} at {reading}");
        at = all
            .iter()
            .skip(at)
            .position(|(_, one)| one.domain() != domain)
            .map_or(all.len(), |after| at + after);
    }
}

/// Runs period `now` over `pages` as the machine does, slice by slice and hart by hart.
fn by_the_machine(pages: &mut Fake, now: u64) {
    let period = Period::new(Tick::new(now)).unwrap();
    for (place, slice) in Slice::every().enumerate() {
        let start = first(now, place);
        let middle = sos_clock::at(Reading::from_counter(start)).middle.count();
        for hart in Hart::ALL {
            match slice.runs(hart) {
                Runs::Halves(one, two) => {
                    walk(pages, period, &[Scoped::Program(one)], start);
                    walk(pages, period, &[Scoped::Program(two)], middle);
                }
                runs => {
                    let entries: Vec<Scoped> = runs.entries().collect();
                    walk(pages, period, &entries, start);
                }
            }
        }
    }
}

/// Runs period `now` over `pages` entry by entry in the simulator's order, by `period`
/// alone.
fn by_period(pages: &mut Fake, now: u64) {
    let period = Period::new(Tick::new(now)).unwrap();
    for entry in with_a_program() {
        alone(pages, period, entry);
    }
}

/// `records/briefs/135`: three periods with the program run as the machine runs them leave
/// the pages as the simulator's order does, period by period; and so do they with an OS
/// member's reference of a program's piece's code spoiled before the second, which only
/// that member's references, run in the one entry into its domain with its step 4, put
/// right; and with a hart's round number for the program spoiled, which its hart's
/// kernel's repair for the program puts right after that call.
#[test]
fn periods_with_the_program_run_as_the_machine_runs_them_leave_the_pages_as_the_simulator_s_order()
{
    let code = ProgramFixed::all().next().unwrap();
    // Each spoil with the round the program holds after period 3. Bonk is chosen in
    // period 1 and shown from round 1, so period 1 records nothing for it: with nothing
    // spoiled periods 2 and 3 record; with either spoiled, period 2 records nothing for
    // the program, its looks finding it, and period 3 records again.
    let spoils: [(Option<ProgramName>, u64); 3] = [
        (None, 2),
        (
            Some(ProgramName::Reference {
                member: sos_types::Third::One,
                of: code,
            }),
            1,
        ),
        (Some(ProgramName::Round(Hart::H2)), 1),
    ];
    for (spoil, rounds) in spoils {
        let mut machine = booted();
        let mut simulator = booted();
        for now in 1..=3 {
            if now == 2 {
                if let Some(name) = spoil {
                    for pages in [&mut machine, &mut simulator] {
                        pages.program_edit(name, |held| held[0] ^= 0x01);
                    }
                }
            }
            by_the_machine(&mut machine, now);
            by_period(&mut simulator, now);
            assert!(machine.same(&mut simulator), "{spoil:?} in period {now}");
        }
        // What the program recorded: every hart holds the same round for it.
        for hart in Hart::ALL {
            let round = machine.program_name(ProgramName::Round(hart));
            let want = sos_types::program::Round::new(rounds).encode();
            assert_eq!(round, want, "{spoil:?} {hart:?}");
        }
    }
}
