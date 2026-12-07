//! The tests of running the programs' pieces: a whole period run by asking each observer in
//! each slice and running what it gives, with the steps run by their programs and the
//! kernel's pieces by `period`, leaves the pages byte for byte as `period` alone leaves
//! them, clean and with any one name spoiled; a program asked in a slice not its own writes
//! nothing and calls; a piece stopped by the store ends as a fault.

use super::*;
use crate::mine::{mine, program_mine, Mine};
use crate::program::Program;
use crate::readings::{edges, first};
use sos_clock::Reading;
use sos_pages::apart::Apart;
use sos_pages::fake::Fake;
use sos_pages::pages::{Key, Lying};
use sos_pages::place::Place;
use sos_pages::store::Memory;
use sos_parts::domain::Domain;
use sos_parts::map::Name;
use sos_period::{begins, run_entry, run_piece, schedule, Begins, End, Entry, Period, Piece};
use sos_types::{Hart, Phase, Round, Tick, STEP_IDS};

use crate::booted::booted;

/// Runs `entry` in period `now` over `pages` by `period` alone, its pieces one after another.
/// Gives back whether it ran to its end.
fn alone(pages: &mut Fake, now: u64, entry: Entry) -> bool {
    let period = Period::new(Tick::new(now)).unwrap();
    run_entry(&mut Memory::without_device(pages), period, entry).is_ok()
}

/// The slice `entry` runs in, by the table of `programs.md`, "A period, with a program",
/// written out here: the drain, the first look, the program's, the work of the one row, the
/// program's, the send, the second look, the program's, the vote, the record, and the
/// repair of H0 to H3.
fn slice_of(entry: Entry) -> usize {
    match entry {
        Entry::Drain => 0,
        Entry::FirstLook(_) => 1,
        Entry::Doing(_) => 3,
        Entry::Send => 5,
        Entry::SecondLook(_) => 6,
        Entry::Vote(_) => 8,
        Entry::Record(_) => 9,
        Entry::Repair(hart) => 10 + hart.index(),
    }
}

/// Runs `entry` in period `now` over `pages` as the kernel does once no owner runs in its
/// mode, at the first reading of its slice: the kernel's pieces by `period`; at a piece in
/// an observer's domain, its owner asked what is its own at that reading and what it gives
/// run, which must be that piece, and every other observer asked too, which must give a
/// piece of its own in that phase or nothing, and is not run here, since its own entry
/// runs it; at a step, its doing's program. A piece goes on to the next as the kernel's
/// would: a kernel piece by what `period` says, a user piece only if it made the call.
/// Before every user piece it asks what the kernel asks, `period`'s `begins`: an owner
/// whose code or page table is not what two of the references hold is not entered, and
/// its entry ends there. Gives back whether the entry ran to its end.
fn by_programs(pages: &mut Fake, now: u64, entry: Entry) -> bool {
    let period = Period::new(Tick::new(now)).unwrap();
    let reading = first(now, slice_of(entry));
    let mut next = Some(entry.first_piece());
    while let Some(piece) = next {
        match begins(&Memory::without_device(pages), piece) {
            Ok(Begins::Runs | Begins::Entered) => {}
            Ok(Begins::NotEntered) => return true,
            Err(_) => return false,
        }
        let goes_on = match piece.domain() {
            Domain::HartKernel(_) => {
                match run_piece(&mut Memory::without_device(pages), period, piece).end {
                    End::GoesOn => true,
                    End::Ends => false,
                    End::Stopped(_) => return false,
                }
            }
            Domain::Observer(owner) => {
                for seat in Seat::ALL.into_iter().filter(|seat| *seat != owner) {
                    let given = mine(seat, Reading::from_counter(reading)).map(Mine::piece);
                    assert!(
                        given.is_none_or(|other| other.domain() == Domain::Observer(seat)
                            && other.phase() == piece.phase()),
                        "{seat:?}: {given:?}"
                    );
                }
                let given = mine(owner, Reading::from_counter(reading)).map(Mine::piece);
                assert_eq!(given, Some(piece), "{owner:?}");
                if observe(pages, owner, Reading::from_counter(reading)) == Ending::Fault {
                    return false;
                }
                true
            }
            Domain::Step(doing) => match step(pages, doing.step(), doing.side()) {
                Ending::Done => true,
                Ending::Fault => return false,
            },
            Domain::Program(_) => unreachable!("no piece of the kernel's is a program's"),
        };
        next = if goes_on { piece.next() } else { None };
    }
    true
}

/// Runs the entries of period `now` from `phase` on, both ways, over `programs` and
/// `period_alone`, and holds the two to the same bytes, and to the same end, after every
/// entry.
fn both(programs: &mut Fake, period_alone: &mut Fake, now: u64, phase: Phase) {
    for entry in schedule() {
        if entry.phase() < phase {
            continue;
        }
        let ran = by_programs(programs, now, entry);
        assert_eq!(ran, alone(period_alone, now, entry), "{entry:?} in {now}");
        assert!(programs.same(period_alone), "{entry:?} in {now}");
    }
}

#[test]
fn three_clean_periods_asked_domain_by_domain_leave_the_pages_as_period_alone_does() {
    let mut programs = booted();
    let mut period_alone = booted();
    for now in 1..=3 {
        both(&mut programs, &mut period_alone, now, Phase::FirstLook);
    }
    // The work was done and recorded: every hart's round number is 3 after period 3.
    for hart in Hart::ALL {
        assert_eq!(
            programs.name(Name::Round(hart)),
            Round::new(3).encode(),
            "{hart:?}"
        );
    }
}

/// The first byte of `name` turned over, as a fault's hand would.
fn spoil(pages: &mut Fake, name: Name) {
    pages.edit(name, |held| held[0] ^= 0xFF);
}

/// How many kinds of name [`kind`] tells apart.
const KINDS: usize = 11;

/// A name's kind: its variant. Every fixed thing and every reference is a real thing's on
/// the machine (`harts.md`, step 8), read where it lies. A variant added to `Name` does not
/// build here until it is given a kind.
fn kind(name: Name) -> usize {
    match name {
        Name::Label { .. } => 0,
        Name::Bytes { .. } => 1,
        Name::Round(_) => 2,
        Name::First { .. } => 3,
        Name::Second { .. } => 4,
        Name::Vote { .. } => 5,
        Name::Reference { .. } => 6,
        Name::Fixed(_) => 7,
        Name::StagePeriod(_) => 8,
        Name::Stage(_) => 9,
        Name::Input(_) => 10,
    }
}

/// The first name of each kind, in the order of `Name::all`.
fn one_of_each_kind() -> impl Iterator<Item = Name> {
    let mut seen = [false; KINDS];
    Name::all().filter(move |name| !core::mem::replace(&mut seen[kind(*name)], true))
}

/// One name of each kind, spoiled before each phase. The programs choose a piece from the
/// reading and their seat alone, never from what is stored (`mine`'s tests), so a spoiled
/// name changes what a piece does and not which piece runs: one of each kind tries each way
/// a piece reads. The sweep of every name spoiled before every phase is held of the pieces
/// themselves over `period`'s plain store, in `period`'s `within` (every piece stays inside
/// its leave) and `only` (no entry reads what another of its phase writes, and every rule
/// answers alike), which run each piece the programs run.
#[test]
fn with_one_name_of_each_kind_spoiled_before_any_phase_the_programs_leave_the_pages_as_period_alone_does(
) {
    let mut spoiled = 0;
    for phase in Phase::ALL {
        // Period 1 whole, and period 2 up to `phase`, by `period` alone.
        let mut before = booted();
        for entry in schedule() {
            alone(&mut before, 1, entry);
        }
        for entry in schedule().filter(|entry| entry.phase() < phase) {
            alone(&mut before, 2, entry);
        }
        for name in one_of_each_kind() {
            let mut period_alone = before.clone();
            spoil(&mut period_alone, name);
            let mut programs = period_alone.clone();
            both(&mut programs, &mut period_alone, 2, phase);
            both(&mut programs, &mut period_alone, 3, Phase::FirstLook);
            spoiled += 1;
        }
    }
    assert_eq!(spoiled, Phase::ALL.len() * KINDS);
}

/// Memory that counts every place asked for to write.
struct Counting {
    pages: Fake,
    asked: usize,
}

impl Pages for Counting {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.pages.read(place)
    }

    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
        self.asked += 1;
        self.pages.place(place, key)
    }

    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.asked += 1;
        self.pages.pair(apart, key)
    }
}

#[test]
fn an_observer_asked_in_a_slice_not_its_own_writes_nothing_and_calls() {
    // After period 1, before period 2: every look of period 2 is still to be made, so an
    // observer's own piece would write.
    let mut after_1 = booted();
    for entry in schedule() {
        alone(&mut after_1, 1, entry);
    }
    let (mut not_its_own, mut its_own, mut its_looks, mut programs) = (0, 0, 0, 0);
    for now in [0, 2] {
        for (_, reading) in edges(now) {
            for seat in Seat::ALL {
                let mut counting = Counting {
                    pages: after_1.clone(),
                    asked: 0,
                };
                let ending = observe(&mut counting, seat, Reading::from_counter(reading));
                let program = program_mine(Program::Observer(seat), Reading::from_counter(reading));
                match mine(seat, Reading::from_counter(reading)).map(Mine::piece) {
                    // A member's entry for the program, in the program's first look, writes
                    // its answers; its references alone in its repair slice write nothing
                    // where nothing differs.
                    None if program.is_some() => programs += 1,
                    None => {
                        assert_eq!(ending, Ending::Done, "{seat:?} at {reading}");
                        assert_eq!(counting.asked, 0, "{seat:?} at {reading}");
                        assert!(counting.pages == after_1, "{seat:?} at {reading}");
                        not_its_own += 1;
                    }
                    // The control: in a slice of its own look the same observer writes. A
                    // member's step 4 writes only where something differs, and here nothing
                    // does.
                    Some(Piece::FirstLook(_) | Piece::SecondLook(_)) => {
                        assert!(counting.asked > 0, "{seat:?} at {reading}");
                        its_looks += 1;
                        its_own += 1;
                    }
                    Some(_) => its_own += 1,
                }
            }
        }
    }
    // Two readings of each slice of period 2 for each observer that has a piece there:
    // eleven, eight of them looks, the four first looks in one slice and the four second in
    // another. And of the program's alone, each member's entry for it at the first reading
    // of the program's first look, the first half's.
    assert_eq!((its_own, its_looks), (2 * 11, 2 * 8));
    assert_eq!(programs, 3);
    assert_eq!(not_its_own, 2 * 2 * 14 * 4 - its_own - programs);
}

#[test]
fn every_step_and_side_of_the_step_table_is_one_doing_and_no_other_step_is_any() {
    let mut named = 0;
    for one in Doing::all() {
        assert_eq!(doing(one.step(), one.side()), Some(one), "{one:?}");
        named += 1;
    }
    assert_eq!(named, 2);
    for index in 0..STEP_IDS {
        let step_id = StepId::new(index).unwrap();
        for side in Side::ALL {
            let want = Doing::all().find(|one| one.step() == step_id && one.side() == side);
            assert_eq!(doing(step_id, side), want, "{index} {side:?}");
        }
    }
}

#[test]
fn a_step_program_that_names_no_doing_ends_as_a_fault_and_writes_nothing() {
    let pages = booted();
    let mut counting = Counting {
        pages: pages.clone(),
        asked: 0,
    };
    let none = StepId::new(STEP_IDS - 1).unwrap();
    assert_eq!(doing(none, Side::A), None);
    assert_eq!(step(&mut counting, none, Side::A), Ending::Fault);
    assert_eq!(counting.asked, 0);
    assert!(counting.pages == pages);
}

/// Memory that has no place to write: every write is refused by the memory, and the
/// store stops the piece.
struct Refusing {
    pages: Fake,
}

impl Pages for Refusing {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.pages.read(place)
    }

    fn place(&mut self, _: Place, _: Key) -> Option<Lying<'_>> {
        None
    }

    fn pair(&mut self, _: Apart, _: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        None
    }
}

/// `records/briefs/133`, decided 5: what each observer of the program's ring and each OS
/// member does for the machine's program is `period::program`'s piece for it. Two periods
/// with the program are run by `period` alone, and at every piece of the program's entries
/// in an observer's domain, the program's two looks of each observer of its ring and each OS
/// member's entry for it and its references, that piece run by `program_piece` over a copy
/// of the pages leaves them byte for byte as `period::program` alone does over another.
#[test]
fn each_observer_s_piece_of_the_program_run_by_its_program_is_period_s_piece_for_it() {
    use crate::mine::ProgramMine;
    use sos_parts::program::MACHINE;
    use sos_period::program::{
        run_program_piece, with_a_program, Call, ProgramPiece, ProgramRan, Scoped,
    };
    let row = MACHINE.program().unwrap();
    let mut pages = booted();
    let mut held = 0;
    for period in 1..=2 {
        let now = Period::new(Tick::new(period)).unwrap();
        for entry in with_a_program() {
            let entry = match entry {
                Scoped::Kernel(entry) => {
                    assert!(alone(&mut pages, period, entry), "{entry:?}");
                    continue;
                }
                Scoped::Program(entry) => entry,
            };
            let mut piece = Some(entry.first_piece());
            while let Some(this) = piece {
                if let Some(mine) = ProgramMine::of(this, now) {
                    let mut by_program = pages.clone();
                    assert_eq!(program_piece(&mut by_program, mine), Ending::Done);
                    let mut by_period = pages.clone();
                    let ProgramRan { end, .. } = run_program_piece(
                        &mut Memory::without_device(&mut by_period),
                        now,
                        row,
                        this,
                    );
                    assert_eq!(Ending::of(end), Ending::Done, "{this:?}");
                    assert!(by_program.same(&mut by_period), "{this:?} in {period}");
                    held += 1;
                }
                let ran =
                    run_program_piece(&mut Memory::without_device(&mut pages), now, row, this);
                piece = match (this, ran.end) {
                    (ProgramPiece::Step, End::GoesOn) => {
                        Some(ProgramPiece::Copy(Call::InFirstHalf))
                    }
                    (_, End::GoesOn) => this.next(),
                    _ => None,
                };
            }
        }
    }
    // In each period: three OS members' entries for the program, four first looks and four
    // second looks of its ring, and the three members' references in their harts' repair.
    assert_eq!(held, 2 * (3 + 4 + 4 + 3));
}

#[test]
fn a_look_or_a_step_the_store_stops_ends_as_a_fault_and_one_that_ran_whole_is_done() {
    // Period 2 up to side A's doing's step: its stage filled in this period.
    let mut pages = booted();
    for entry in schedule() {
        alone(&mut pages, 1, entry);
    }
    let side_a = Doing::all().next().unwrap();
    let reading = Reading::from_counter(first(2, slice_of(Entry::FirstLook(Seat::Coordinator))));
    assert_eq!(
        observe(
            &mut Refusing {
                pages: pages.clone()
            },
            Seat::Coordinator,
            reading
        ),
        Ending::Fault
    );
    let mut looked = pages.clone();
    assert_eq!(
        observe(&mut looked, Seat::Coordinator, reading),
        Ending::Done
    );
    assert!(looked != pages);

    for entry in schedule().take_while(|entry| *entry != Entry::Doing(side_a)) {
        alone(&mut pages, 2, entry);
    }
    let fill = run_piece(
        &mut Memory::without_device(&mut pages),
        Period::new(Tick::new(2)).unwrap(),
        Piece::CheckAndFill(side_a),
    );
    assert_eq!(fill.end, End::GoesOn);
    assert_eq!(
        step(
            &mut Refusing {
                pages: pages.clone()
            },
            side_a.step(),
            side_a.side()
        ),
        Ending::Fault
    );
    let mut stepped = pages.clone();
    assert_eq!(
        step(&mut stepped, side_a.step(), side_a.side()),
        Ending::Done
    );
    assert!(stepped != pages);
}
