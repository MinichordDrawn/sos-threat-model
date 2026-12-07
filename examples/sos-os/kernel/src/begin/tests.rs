//! Tests of what the kernel begins: at every reading of a period, on every hart, the entry
//! of its own in that slice, or in its half, or the wait, the harts of a phase at one edge;
//! the piece after each piece, of either scope; whole periods followed from the clock
//! against the same periods run entry by entry; and a slice begun again inside itself.

extern crate alloc;

use super::*;
use crate::drain::drain;
use crate::listed::scoped_pieces_of;
use crate::run::Run;
use crate::send::{send_asking as send, Screen};
use crate::text::Text;
use alloc::format;
use alloc::vec::Vec;
use sos_clock::{start_of, SLICES, THIS_BUILD};
use sos_pages::fake::Fake;
use sos_pages::store::Memory;
use sos_parts::counter::Counter;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::kernel_part::KernelPart;
use sos_parts::map::Name;
use sos_parts::program::{Name as ProgramName, MACHINE_PROGRAM};
use sos_parts::tables::Row;
use sos_period::program::{run_program_piece, run_program_step};
use sos_period::{run_entry, run_piece, run_step, End, Entry, Piece, OUT};
use sos_types::{Instance, Label, Part, Round, Side, SlotId, Third};

/// The period `period`, which runs.
fn now(period: u64) -> Period {
    Period::new(Tick::new(period)).unwrap()
}

/// How many counts a period lasts, by this build's clock.
const PERIOD_LEN: u64 = THIS_BUILD.period_len();

/// The period past the last that the tests walk one by one, from the first: no period stops
/// the kernel (`records/briefs/115`, decided 2), so this is the tests' bound and no more.
const WALKED: u64 = 9;

/// How many entries a period with the program has, of both scopes.
fn entries() -> usize {
    with_a_program().count()
}

/// The first reading of slice `k` of `period`, and the reading at which it ends, by this
/// build's clock.
fn bounds(period: u64, k: u64) -> (u64, u64) {
    let slice = Slice::every().nth(usize::try_from(k).unwrap()).unwrap();
    let start = start_of(Tick::new(period));
    (
        start + THIS_BUILD.start(slice),
        start + THIS_BUILD.end(slice),
    )
}

/// The first reading of the second half of slice `k` of `period`.
fn middle(period: u64, k: u64) -> u64 {
    let (start, end) = bounds(period, k);
    start + (end - start).div_ceil(2)
}

/// The first reading of the slice before slice `k` of `period`: the last's of the period
/// before, for the first.
fn before(period: u64, k: u64) -> u64 {
    match k {
        0 => bounds(period - 1, SLICES - 1).0,
        _ => bounds(period, k - 1).0,
    }
}

/// The edge the clock reckons at the reading `at`, which a slice ends at or its second half
/// begins at.
fn edge(at: u64) -> EdgeAt {
    let when = sos_clock::at(counted(at - 1));
    assert!(when.ends.count() == at || when.middle.count() == at, "{at}");
    if when.ends.count() == at {
        when.ends
    } else {
        when.middle
    }
}

/// The counter's reading `count`, as the machine's read of the counter makes it: the tests
/// hold the library's reckoning at numbers.
fn counted(count: u64) -> Reading {
    Reading::from_counter(count)
}

/// What the edge at the counter's reading `count` begins on `hart`: [`super::at_edge`].
fn at_edge(hart: Hart, count: u64) -> Edge {
    super::at_edge(hart, counted(count))
}

/// The piece after `ended` at the counter's reading `count`: [`super::after`].
fn after(ended: Kernel, count: u64) -> Option<Begin> {
    super::after(ended, counted(count))
}

/// The piece after `ended`, whose entry ended, at the counter's reading `count`:
/// [`super::past`].
fn past(ended: Begin, count: u64) -> Option<Begin> {
    super::past(ended, counted(count))
}

/// The piece a call begins on `hart` at the counter's reading `count`: [`super::at_call`].
fn at_call(hart: Hart, count: u64) -> Option<Begin> {
    super::at_call(hart, counted(count))
}

/// What `hart`'s kernel does with `words` at the counter's reading `count`:
/// [`super::afresh`].
fn afresh(hart: Hart, words: Words, count: u64) -> Afresh {
    super::afresh(hart, words, counted(count))
}

/// The one row of today's step table.
fn row() -> Row {
    Row::all().next().unwrap()
}

/// A kernel's entry, alone in its slice.
fn kernel_s(entry: Entry) -> Runs {
    Runs::One(Scoped::Kernel(entry))
}

/// A program's entry, alone in its slice.
fn program_s(entry: ProgramEntry) -> Runs {
    Runs::One(Scoped::Program(entry))
}

/// What each hart runs in slice `k`, in the order of the harts, written out here from the
/// table of `programs.md`, "A period, with a program", from `protocol.md`'s "Who is where"
/// and from the step table, and not taken from the code: the drain on H0 alone in the in
/// slice, first; every hart's observer's first look; on H0 the program's coordinator's
/// first look, and on H1, H2 and H3 the OS member's entry for the program and the program's
/// member's first look in the two halves; side A's doing on H0 and side B's on H2; the
/// program's doing on H2; the send on H0 alone; every observer's second look; the
/// program's four observers' second looks; and in the vote, the record and each hart's own
/// repair the kernel's scope's entry and then the program's.
fn who(k: u64) -> [Runs; 4] {
    let harts = [Hart::H0, Hart::H1, Hart::H2, Hart::H3];
    let seats = [
        Seat::Coordinator,
        Seat::Member(Third::Zero),
        Seat::Member(Third::One),
        Seat::Member(Third::Two),
    ];
    let doing = |side| kernel_s(Entry::Doing(Doing::new(row(), side)));
    let halves = |member| {
        Runs::Halves(
            ProgramEntry::About(member),
            ProgramEntry::FirstLook(Seat::Member(member)),
        )
    };
    let repair = |own: Hart| {
        harts.map(|hart| {
            if hart == own {
                Runs::Then(Entry::Repair(own), ProgramEntry::Repair(own))
            } else {
                Runs::Nothing
            }
        })
    };
    match k {
        IN_K => [
            kernel_s(Entry::Drain),
            Runs::Nothing,
            Runs::Nothing,
            Runs::Nothing,
        ],
        1 => seats.map(|seat| kernel_s(Entry::FirstLook(seat))),
        HALVES_K => [
            program_s(ProgramEntry::FirstLook(Seat::Coordinator)),
            halves(Third::Zero),
            halves(Third::One),
            halves(Third::Two),
        ],
        3 => [doing(Side::A), Runs::Nothing, doing(Side::B), Runs::Nothing],
        PROGRAM_WORK_K => [
            Runs::Nothing,
            Runs::Nothing,
            program_s(ProgramEntry::Doing),
            Runs::Nothing,
        ],
        OUT_K => [
            kernel_s(Entry::Send),
            Runs::Nothing,
            Runs::Nothing,
            Runs::Nothing,
        ],
        6 => seats.map(|seat| kernel_s(Entry::SecondLook(seat))),
        7 => seats.map(|seat| program_s(ProgramEntry::SecondLook(seat))),
        8 => harts.map(|hart| Runs::Then(Entry::Vote(hart), ProgramEntry::Vote(hart))),
        9 => harts.map(|hart| Runs::Then(Entry::Record(hart), ProgramEntry::Record(hart))),
        // The repairs, the last four; the clock's tests hold that there are fourteen.
        _ => repair(harts[usize::try_from(k - 10).unwrap()]),
    }
}

/// The in slice's number in a period: the first.
const IN_K: u64 = 0;

/// The program's first look's number in a period, whose halves H1, H2 and H3 run apart.
const HALVES_K: u64 = 2;

/// The program's work's number in a period.
const PROGRAM_WORK_K: u64 = 4;

/// The out slice's number in a period.
const OUT_K: u64 = 5;

/// Whether `reading`, in slice `k` of its period, lies in the first half of the slice, by
/// the tests' own sum: twice its count past the slice's start is less than the slice's
/// length.
fn first_half(period: u64, k: u64, reading: u64) -> bool {
    let (start, end) = bounds(period, k);
    2 * (reading - start) < end - start
}

/// What each hart runs in slice `k` of `period` from an edge at `reading`: [`who`], but on
/// H0 in the in slice the drain and in the out slice the send, each only from an edge in
/// the first half of it, and the wait after.
fn who_at(period: u64, k: u64, reading: u64) -> [Runs; 4] {
    let mut runs = who(k);
    if k == OUT_K && !first_half(period, k, reading) {
        runs[OUT.index()] = Runs::Nothing;
    }
    if k == IN_K && !first_half(period, k, reading) {
        runs[sos_period::IN.index()] = Runs::Nothing;
    }
    runs
}

/// The entry an edge at `reading` of slice `k` of `period` begins on `hart`, by
/// [`who_at`]: the one, the kernel's of the kernel's scope's and the program's, or of two
/// in the slice's halves the half's.
fn begun_entry(hart: Hart, period: u64, k: u64, reading: u64) -> Option<Scoped> {
    match who_at(period, k, reading)[hart.index()] {
        Runs::Nothing => None,
        Runs::One(entry) => Some(entry),
        Runs::Then(entry, _) => Some(Scoped::Kernel(entry)),
        Runs::Halves(one, _) if first_half(period, k, reading) => Some(Scoped::Program(one)),
        Runs::Halves(_, two) => Some(Scoped::Program(two)),
    }
}

/// The drain's leave as the edge makes it in `period`.
fn in_in(period: u64) -> In {
    In {
        entry: place_of(Scoped::Kernel(Entry::Drain)),
        now: now(period),
    }
}

/// The send as the edge begins it in `period`.
fn out_in(period: u64) -> Out {
    Out {
        entry: place_of(Scoped::Kernel(Entry::Send)),
        now: now(period),
    }
}

/// The end of the slice after slice `k` of `period`: the next period's first, after the last.
fn next_end(period: u64, k: u64) -> u64 {
    if k + 1 == SLICES {
        bounds(period + 1, 0).1
    } else {
        bounds(period, k + 1).1
    }
}

/// The slice `entry` is run in, from [`who`].
fn slice_k(entry: Scoped) -> u64 {
    let found: Vec<u64> = (0..SLICES)
        .filter(|k| {
            who(*k)[entry.hart().index()]
                .entries()
                .any(|one| one == entry)
        })
        .collect();
    assert_eq!(found.len(), 1, "{entry:?}");
    found[0]
}

/// The place of `entry` in the schedule with a program.
fn place_of(entry: Scoped) -> u64 {
    u64::try_from(with_a_program().position(|each| each == entry).unwrap()).unwrap()
}

/// Side A's doing.
fn side_a() -> Scoped {
    Scoped::Kernel(Entry::Doing(Doing::new(row(), Side::A)))
}

/// The piece after `begin`, which ended as `end`, given a fresh `reading`, as the machine
/// finds it: after a piece of the kernel's own that goes on, by [`after`], and that ends its
/// entry, by [`past`]; after a user piece, which ends by its call, at `call`, the piece the
/// call begins, by [`at_call`]. A piece stopped, none.
fn next_of(
    begin: Begin,
    end: End<sos_pages::store::Stop>,
    reading: u64,
    call: u64,
) -> Option<Begin> {
    match (end, begin.which()) {
        (End::GoesOn, Which::Kernel(kernel)) => after(kernel, reading),
        (End::Ends, Which::Kernel(_)) => past(begin, reading),
        (End::GoesOn | End::Ends, _) => at_call(begin.piece().hart(), call),
        (End::Stopped(_), _) => None,
    }
}

/// Runs one piece over `memory` as the machine runs it, and gives back how it ended: a step
/// as its program runs it in user mode, with no period, and every other piece in its
/// period, a piece of the program's by `period::program`.
fn run_one(
    piece: ScopedPiece,
    now: Option<Period>,
    memory: &mut Fake,
) -> End<sos_pages::store::Stop> {
    let mut store = Memory::without_device(memory);
    match (piece, now) {
        (ScopedPiece::Kernel(Piece::Step(doing)), _) => run_step(&mut store, doing).end,
        (ScopedPiece::Program(ProgramPiece::Step), _) => {
            run_program_step(&mut store, MACHINE_PROGRAM).end
        }
        (ScopedPiece::Kernel(piece), Some(now)) => run_piece(&mut store, now, piece).end,
        (ScopedPiece::Program(piece), Some(now)) => {
            run_program_piece(&mut store, now, MACHINE_PROGRAM, piece).end
        }
        (_, None) => unreachable!("{piece:?} takes a period"),
    }
}

/// Runs `begin` over `memory` as the machine runs it, at `reading`, and gives back how it
/// ended: a piece of the kernel's own by itself; a user piece as its program runs it, and
/// with it each piece after it in its hart's course through the slice that is of the same
/// domain, as a member's program runs its step 4 and then its references in one entry.
fn run(begin: Begin, memory: &mut Fake, reading: u64) -> End<sos_pages::store::Stop> {
    let now = begin
        .period()
        .or_else(|| Period::new(sos_clock::at(counted(reading)).period));
    let end = run_one(begin.piece(), now, memory);
    if !begin.piece().domain().is_user() {
        return end;
    }
    let hart = begin.piece().hart();
    let when = sos_clock::at(counted(reading));
    let course = Course::of(when.slice.runs(hart), Half::of(counted(reading)));
    let domain = begin.piece().domain();
    let mut last = end;
    for (_, _, piece) in course
        .pieces()
        .skip_while(|(_, _, piece)| *piece != begin.piece())
        .skip(1)
        .take_while(|(_, _, piece)| piece.domain() == domain)
    {
        if matches!(last, End::Stopped(_)) {
            break;
        }
        last = run_one(piece, now, memory);
    }
    last
}

/// The piece the edge at `reading` begins on `hart`, if it begins one.
fn begun_at(hart: Hart, reading: u64) -> Option<Begin> {
    match at_edge(hart, reading) {
        Edge::Begin { begin, .. } => Some(begin),
        Edge::Nothing { .. }
        | Edge::Wait { .. }
        | Edge::Drain { .. }
        | Edge::Send { .. }
        | Edge::Unscheduled => None,
    }
}

/// What the edge at `reading` of slice `k` of `period`, a period that runs, begins on
/// `hart`, by [`who_at`]: the drain with its leave, an `In`, and the send as an `Out`; the
/// first piece of the entry the edge begins, with the timer set for the slice's end, or
/// for the first of two halves its middle.
fn want(hart: Hart, period: u64, k: u64, reading: u64) -> Edge {
    let runs = who_at(period, k, reading)[hart.index()];
    let ends = match runs {
        Runs::Halves(..) if first_half(period, k, reading) => edge(middle(period, k)),
        _ => edge(bounds(period, k).1),
    };
    match begun_entry(hart, period, k, reading) {
        Some(Scoped::Kernel(Entry::Drain)) => Edge::Drain {
            leave: in_in(period),
            ends,
        },
        Some(Scoped::Kernel(Entry::Send)) => Edge::Send {
            out: out_in(period),
            ends,
        },
        Some(entry) => Edge::Begin {
            begin: begun(entry, FIRST_PLACE, entry.first_piece(), period),
            ends,
        },
        None => Edge::Wait { ends },
    }
}

#[test]
fn every_reading_of_a_period_begins_on_each_hart_its_own_entry_of_the_slice_the_send_or_the_wait() {
    // Every reading of the first period that runs, each on one hart in turn, the harts
    // taken round by the reading. Of the others, the first and last reading of every slice
    // on every hart, and the last of the first half and the first of the second.
    let harts = Hart::ALL;
    for k in 0..SLICES {
        let (start, end) = bounds(1, k);
        let early = harts.map(|hart| want(hart, 1, k, start));
        let late = harts.map(|hart| want(hart, 1, k, end - 1));
        for reading in start..end {
            let h = usize::try_from(reading % 4).unwrap();
            let wants = if first_half(1, k, reading) {
                &early
            } else {
                &late
            };
            assert_eq!(at_edge(harts[h], reading), wants[h], "reading {reading}");
        }
    }
    for period in 2..WALKED {
        for k in 0..SLICES {
            let (start, end) = bounds(period, k);
            let half = middle(period, k);
            for hart in harts {
                for reading in [start, half - 1, half, end - 1] {
                    let want = want(hart, period, k, reading);
                    assert_eq!(
                        at_edge(hart, reading),
                        want,
                        "{hart:?} {period} {k} {reading}"
                    );
                }
            }
        }
    }
}

/// `records/briefs/135`: in the program's first look, H1, H2 and H3 each begin the OS
/// member's entry for the program at the slice's edge, with the timer set for the slice's
/// middle, and the program's member's first look at the middle, with the timer set for the
/// slice's end; H0 begins its coordinator's at the edge, for the slice's end.
#[test]
fn in_the_program_s_first_look_a_member_s_hart_begins_its_two_entries_one_in_each_half() {
    for period in 1..WALKED {
        let (start, end) = bounds(period, HALVES_K);
        let half = middle(period, HALVES_K);
        for member in Third::ALL {
            let hart = Seat::Member(member).hart();
            let about = ProgramEntry::About(member);
            let look = ProgramEntry::FirstLook(Seat::Member(member));
            for reading in [start, half - 1] {
                let Edge::Begin { begin, ends } = at_edge(hart, reading) else {
                    unreachable!("{hart:?} {reading}")
                };
                assert_eq!(
                    begin.piece(),
                    ScopedPiece::Program(ProgramPiece::About(member))
                );
                assert_eq!(begin.piece().entry(), Scoped::Program(about));
                assert_eq!(ends.count(), half, "{hart:?} {reading}");
            }
            for reading in [half, end - 1] {
                let Edge::Begin { begin, ends } = at_edge(hart, reading) else {
                    unreachable!("{hart:?} {reading}")
                };
                assert_eq!(begin.piece().entry(), Scoped::Program(look));
                assert_eq!(ends.count(), end, "{hart:?} {reading}");
            }
            // Nothing follows either in its half: a call waits for the next edge.
            assert_eq!(at_call(hart, start), None);
            assert_eq!(at_call(hart, half), None);
        }
        let Edge::Begin { begin, ends } = at_edge(Hart::H0, half) else {
            unreachable!()
        };
        assert_eq!(
            begin.piece(),
            ScopedPiece::Program(ProgramPiece::FirstLook(Seat::Coordinator))
        );
        assert_eq!(ends.count(), end);
    }
}

#[test]
fn the_send_is_begun_on_h0_in_the_first_half_of_the_out_slice_and_waited_through_after() {
    for period in 1..WALKED {
        let (start, end) = bounds(period, OUT_K);
        let half = middle(period, OUT_K);
        let ends = edge(end);
        for reading in [start, start + 1, half - 1] {
            assert_eq!(
                at_edge(OUT, reading),
                Edge::Send {
                    out: out_in(period),
                    ends
                },
                "{period} {reading}"
            );
        }
        for reading in [half, half + 1, end - 1] {
            assert_eq!(
                at_edge(OUT, reading),
                Edge::Wait { ends },
                "{period} {reading}"
            );
        }
        for hart in [Hart::H1, Hart::H2, Hart::H3] {
            for reading in [start, end - 1] {
                assert_eq!(at_edge(hart, reading), Edge::Wait { ends }, "{hart:?}");
            }
        }
        assert_eq!(out_in(period).now(), now(period));
        assert_eq!(
            out_in(period).words(),
            Words::of(place_of(Scoped::Kernel(Entry::Send)), 0, period)
        );
    }
}

#[test]
fn the_drain_is_begun_on_h0_in_the_first_half_of_the_in_slice_and_waited_through_after() {
    for period in 1..WALKED {
        let (start, end) = bounds(period, IN_K);
        let half = middle(period, IN_K);
        let ends = edge(end);
        for reading in [start, start + 1, half - 1] {
            assert_eq!(
                at_edge(sos_period::IN, reading),
                Edge::Drain {
                    leave: in_in(period),
                    ends
                },
                "{period} {reading}"
            );
        }
        for reading in [half, half + 1, end - 1] {
            assert_eq!(
                at_edge(sos_period::IN, reading),
                Edge::Wait { ends },
                "{period} {reading}"
            );
        }
        for hart in [Hart::H1, Hart::H2, Hart::H3] {
            for reading in [start, end - 1] {
                assert_eq!(at_edge(hart, reading), Edge::Wait { ends }, "{hart:?}");
            }
        }
        assert_eq!(in_in(period).now(), now(period));
        assert_eq!(
            in_in(period).words(),
            Words::of(place_of(Scoped::Kernel(Entry::Drain)), 0, period)
        );
    }
}

/// The drain is never begun as a piece: no edge, no piece after another, no call and no
/// words between two pieces begin it, so it runs only through its leave, closed
/// (`records/briefs/104`, decided 6).
#[test]
fn the_drain_is_never_begun_as_a_piece_but_by_its_leave() {
    let drain = place_of(Scoped::Kernel(Entry::Drain));
    let the_drain = ScopedPiece::Kernel(Piece::Drain);
    for period in 1..WALKED {
        for k in 0..SLICES {
            let (start, end) = bounds(period, k);
            for reading in [start, start + 1, (start + end) / 2, end - 1] {
                for hart in Hart::ALL {
                    if let Edge::Begin { begin, .. } = at_edge(hart, reading) {
                        assert_ne!(begin.piece(), the_drain, "{period} {k}");
                    }
                    if let Some(begin) = at_call(hart, reading) {
                        assert_ne!(begin.piece(), the_drain, "{period} {k}");
                    }
                    for place in 0..3 {
                        let words = Words::of(drain, place, period);
                        assert!(
                            !matches!(afresh(hart, words, reading), Afresh::Begin(_)),
                            "{hart:?} {period} {k} {place}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_harts_of_a_phase_begin_their_entries_at_one_edge_and_a_repair_is_one_hart_s() {
    // How many harts begin something at the edge of each slice: the drain, four looks, the
    // program's coordinator's look and the three members' entries for the program, two
    // doings, the program's doing, the send, four looks, the program's four, four votes,
    // four records, and one repair at a time.
    let mut begun = [0; 14];
    for (k, count) in (0..SLICES).zip(begun.iter_mut()) {
        let (start, _) = bounds(3, k);
        for hart in Hart::ALL {
            match at_edge(hart, start) {
                Edge::Begin { .. } | Edge::Drain { .. } | Edge::Send { .. } => *count += 1,
                other => assert!(matches!(other, Edge::Wait { .. }), "{hart:?} {k}"),
            }
        }
    }
    assert_eq!(begun, [1, 4, 4, 2, 1, 1, 4, 4, 4, 4, 1, 1, 1, 1]);
}

#[test]
fn every_first_piece_an_edge_begins_runs_with_its_period_and_is_never_a_step() {
    let mut count = 0;
    for k in 0..SLICES {
        let (start, _) = bounds(3, k);
        for reading in [start, middle(3, k)] {
            for hart in Hart::ALL {
                let Some(begin) = begun_at(hart, reading) else {
                    continue;
                };
                let entry = begin.piece().entry();
                assert_eq!(
                    begun_entry(hart, 3, k, reading),
                    Some(entry),
                    "{hart:?} {k}"
                );
                assert_eq!(begin.piece(), entry.first_piece());
                assert_eq!(begin.period(), Some(now(3)));
                assert!(!matches!(
                    begin.piece(),
                    ScopedPiece::Kernel(Piece::Step(_)) | ScopedPiece::Program(ProgramPiece::Step)
                ));
                // An entry begun again at a middle is not counted twice.
                let halves = matches!(who(k)[hart.index()], Runs::Halves(..));
                count += usize::from(reading == start || halves);
            }
        }
    }
    // Every entry but the drain and the send, which an edge begins as an `In` and an
    // `Out`, and never as a piece, and but the program's in the vote, the record and the
    // repairs, which the kernel's ends begin: each slice's edge begins its first, and the
    // middle of the program's first look the program's members' first looks.
    assert_eq!(count, entries() - 2 - BEGUN_WHERE_ONE_ENDS);
}

#[test]
fn every_reading_of_period_0_begins_nothing_and_waits_for_the_slice_s_end() {
    for k in 0..SLICES {
        let (start, end) = bounds(0, k);
        for reading in (start..end).step_by(997).chain([end - 1]) {
            for hart in Hart::ALL {
                assert_eq!(
                    at_edge(hart, reading),
                    Edge::Nothing { ends: edge(end) },
                    "{hart:?} {reading}"
                );
            }
        }
    }
}

/// `records/briefs/115`, decided 2: no count of periods stops a hart. Every slice of the
/// seventh period, which once stopped every hart, and of periods long after it, begins on
/// each hart what the same slice of the first period does, its own entry, the drain, the
/// send or the wait.
#[test]
fn no_period_stops_a_hart_every_later_period_begins_what_the_first_does() {
    for period in [6, 7, 8, 100, 1_000_000] {
        for k in 0..SLICES {
            let (start, end) = bounds(period, k);
            for hart in Hart::ALL {
                for reading in [start, middle(period, k), end - 1] {
                    assert_eq!(
                        at_edge(hart, reading),
                        want(hart, period, k, reading),
                        "{period} {k} {hart:?}"
                    );
                }
            }
        }
    }
}

/// The begin of `piece`, at `place` in `entry`, in `period`, which a step drops. Its entry
/// word is the entry's place in the schedule with a program. Sorted here, from the table of
/// pieces in `spaces.md` and `programs.md`, and not by the code under test; only the run of a
/// piece of the kernel's own is `Run::of`'s, which its own tests hold.
fn begun(entry: Scoped, place: u64, piece: ScopedPiece, period: u64) -> Begin {
    let now = now(period);
    let at = place_of(entry);
    let run = || {
        Which::Kernel(Kernel {
            entry: at,
            place,
            run: Run::of(piece).unwrap(),
            now,
        })
    };
    let which = match piece {
        ScopedPiece::Kernel(Piece::Step(doing)) => Which::Step(doing),
        ScopedPiece::Kernel(Piece::FirstLook(seat) | Piece::SecondLook(seat)) => {
            Which::Observer(seat, now)
        }
        ScopedPiece::Kernel(Piece::MemberRepair(me))
        | ScopedPiece::Program(ProgramPiece::About(me) | ProgramPiece::References(me)) => {
            Which::Observer(Seat::Member(me), now)
        }
        ScopedPiece::Kernel(Piece::Drain | Piece::Send) => unreachable!("no begin holds {piece:?}"),
        ScopedPiece::Program(ProgramPiece::Step) => Which::ProgramStep,
        ScopedPiece::Program(ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat)) => {
            Which::ProgramObserver(seat, now)
        }
        ScopedPiece::Kernel(
            Piece::CheckAndFill(_)
            | Piece::Copy(_)
            | Piece::Vote(_)
            | Piece::Record(_)
            | Piece::Repair(_),
        )
        | ScopedPiece::Program(
            ProgramPiece::CheckAndFill
            | ProgramPiece::Copy(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_)
            | ProgramPiece::Repair(_),
        ) => run(),
    };
    Begin {
        entry: at,
        place,
        piece,
        which,
    }
}

/// The kernel's own piece `begin` is, if it is one.
fn kernel(begin: Begin) -> Option<Kernel> {
    match begin.which() {
        Which::Kernel(kernel) => Some(kernel),
        Which::Observer(..) | Which::Step(_) | Which::ProgramObserver(..) | Which::ProgramStep => {
            None
        }
    }
}

#[test]
fn every_place_of_every_entry_names_the_piece_the_table_of_pieces_gives_and_no_place_past_them_one()
{
    let mut count = 0;
    for (k, entry) in (0..).zip(with_a_program()) {
        let listed = scoped_pieces_of(entry).count();
        for (place, piece) in (0..).zip(scoped_pieces_of(entry)) {
            assert_eq!(piece_at(k, place), Some(piece), "{entry:?} {place}");
            count += 1;
        }
        let past = u64::try_from(listed).unwrap();
        assert_eq!(piece_at(k, past), None, "{entry:?}");
    }
    assert_eq!(count, entries() + LATER_PIECES);
    let entries = u64::try_from(entries()).unwrap();
    assert_eq!(piece_at(entries, FIRST_PLACE), None);
}

/// The begin `ended`, of a kernel's own piece that goes on, is followed by, written out here:
/// the next piece of its entry, or where its entry has none, the first piece of the entry
/// its hart runs after it in the slice, the program's after the kernel's scope's.
fn followed_by(entry: Scoped, place: u64, period: u64) -> Option<Begin> {
    let listed: Vec<ScopedPiece> = scoped_pieces_of(entry).collect();
    if let Some(next) = listed.get(usize::try_from(place + 1).unwrap()) {
        return Some(begun(entry, place + 1, *next, period));
    }
    match (entry, who(slice_k(entry))[entry.hart().index()]) {
        (Scoped::Kernel(kernel), Runs::Then(first, program)) if kernel == first => {
            let program = Scoped::Program(program);
            Some(begun(program, FIRST_PLACE, program.first_piece(), period))
        }
        _ => None,
    }
}

/// Every piece of every entry, in its place, but the drain and the send.
fn placed() -> impl Iterator<Item = (Scoped, u64, ScopedPiece)> {
    with_a_program().flat_map(|entry| {
        (0..)
            .zip(scoped_pieces_of(entry))
            .filter(no_edge)
            .map(move |(place, piece)| (entry, place, piece))
    })
}

#[test]
fn after_each_piece_of_the_kernel_s_own_that_goes_on_comes_its_next_while_the_reading_names_its_slice(
) {
    let mut count = 0;
    for period in [1, 2, 6] {
        for (entry, place, piece) in placed() {
            let (start, end) = bounds(period, slice_k(entry));
            let Some(ended) = kernel(begun(entry, place, piece, period)) else {
                continue;
            };
            let want = followed_by(entry, place, period);
            for reading in [start, start + 1, end - 1] {
                assert_eq!(after(ended, reading), want, "{piece:?} {reading}");
            }
            count += 1;
        }
    }
    // Each doing's check and fill and copy, and every vote, record and repair's kernel's
    // piece, of either scope, in three periods. The drain and the send make no begin.
    assert_eq!(count, 3 * (2 * 2 + 2 + 2 * (4 + 4 + 4)));
}

/// `records/briefs/135`, decided 3: where the kernel's scope's vote, record or repair ends
/// its entry, the program's is begun after it in the same slice, while the reading names
/// it; where a program's piece or a user piece ends its entry, nothing follows it.
#[test]
fn past_a_kernel_s_entry_in_the_vote_the_record_and_a_repair_comes_the_program_s_first_piece() {
    let mut count = 0;
    for period in [1, 2, 6] {
        for (entry, place, piece) in placed() {
            let k = slice_k(entry);
            let (start, end) = bounds(period, k);
            let ended = begun(entry, place, piece, period);
            let want = match (entry, who(k)[entry.hart().index()]) {
                (Scoped::Kernel(kernel), Runs::Then(first, program)) if kernel == first => {
                    let program = Scoped::Program(program);
                    count += 1;
                    Some(begun(program, FIRST_PLACE, program.first_piece(), period))
                }
                _ => None,
            };
            for reading in [start, end - 1] {
                assert_eq!(past(ended, reading), want, "{piece:?} {reading}");
            }
            for reading in [end, start - 1, start + PERIOD_LEN] {
                assert_eq!(past(ended, reading), None, "{piece:?} {reading}");
            }
        }
    }
    // Every piece of the kernel's scope's vote, record and repair entries, the three
    // members' step 4 among them, in three periods.
    assert_eq!(count, 3 * (4 + 4 + 4 + 3));
}

#[test]
fn after_a_doing_s_check_and_fill_comes_its_step_with_no_period_and_its_call_begins_its_copy_with_one(
) {
    let (start, _) = bounds(2, slice_k(side_a()));
    let fill = begun_at(side_a().hart(), start).unwrap();
    let ScopedPiece::Kernel(Piece::CheckAndFill(doing)) = fill.piece() else {
        unreachable!()
    };
    let step = after(kernel(fill).unwrap(), start).unwrap();
    assert_eq!(step.piece(), ScopedPiece::Kernel(Piece::Step(doing)));
    assert_eq!(step.period(), None);
    assert_eq!(step.which(), Which::Step(doing));
    let copy = at_call(doing.hart(), start).unwrap();
    assert_eq!(copy.piece(), ScopedPiece::Kernel(Piece::Copy(doing)));
    assert_eq!(copy.period(), Some(now(2)));
    assert_eq!(after(kernel(copy).unwrap(), start), None);
}

/// `records/briefs/135`, decided 5: the program's check and fill is followed by its step,
/// with no period, and a call in the first half of its slice begins its copy, a later one
/// nothing.
#[test]
fn the_program_s_step_follows_its_fill_and_a_call_in_the_first_half_alone_begins_its_copy() {
    let doing = Scoped::Program(ProgramEntry::Doing);
    assert_eq!(slice_k(doing), PROGRAM_WORK_K);
    for period in [1, 2, 6] {
        let (start, end) = bounds(period, PROGRAM_WORK_K);
        let half = middle(period, PROGRAM_WORK_K);
        let fill = begun_at(STEP, start).unwrap();
        assert_eq!(
            fill.piece(),
            ScopedPiece::Program(ProgramPiece::CheckAndFill)
        );
        let step = after(kernel(fill).unwrap(), start).unwrap();
        assert_eq!(step.piece(), ScopedPiece::Program(ProgramPiece::Step));
        assert_eq!((step.period(), step.which()), (None, Which::ProgramStep));
        let copy = ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf));
        for reading in [start, start + 1, half - 1] {
            let begun = at_call(STEP, reading).unwrap();
            assert_eq!((begun.piece(), begun.period()), (copy, Some(now(period))));
            assert_eq!(after(kernel(begun).unwrap(), reading), None);
        }
        for reading in [half, half + 1, end - 1] {
            assert_eq!(at_call(STEP, reading), None, "{period} {reading}");
        }
        for hart in Hart::ALL.into_iter().filter(|hart| *hart != STEP) {
            assert_eq!(at_edge(hart, start), Edge::Wait { ends: edge(end) });
            assert_eq!(at_call(hart, start), None);
        }
    }
}

/// The program's step's hart.
const STEP: Hart = sos_parts::program::STEP_HART;

/// `records/briefs/135`: in a member's repair slice, the member's call ends its one entry
/// into its domain, its step 4 and its references, and begins its hart's kernel's repair
/// for the program; on H0 no call comes.
#[test]
fn a_member_s_call_in_its_repair_slice_begins_its_hart_s_kernel_s_repair_for_the_program() {
    for period in [1, 2, 6] {
        for hart in Hart::ALL {
            let k = 10 + u64::try_from(hart.index()).unwrap();
            let (start, end) = bounds(period, k);
            let program = Scoped::Program(ProgramEntry::Repair(hart));
            for reading in [start, end - 1] {
                let got = at_call(hart, reading);
                match hart.seat() {
                    Seat::Member(_) => {
                        let want = begun(
                            program,
                            1,
                            ScopedPiece::Program(ProgramPiece::Repair(hart)),
                            period,
                        );
                        assert_eq!(got, Some(want), "{hart:?} {reading}");
                    }
                    Seat::Coordinator => assert_eq!(got, None),
                }
            }
        }
    }
}

#[test]
fn no_piece_comes_after_a_reading_that_has_left_the_slice_or_the_period() {
    let mut count = 0;
    for (entry, place, piece) in placed() {
        let (start, end) = bounds(2, slice_k(entry));
        let Some(ended) = kernel(begun(entry, place, piece, 2)) else {
            continue;
        };
        // The slice left, for the next slice, a later one, the one before, an earlier
        // one, and period 0; the period left, for the same slice of the period before
        // and the period after.
        let left = [
            end,
            next_end(2, slice_k(entry)),
            start - 1,
            before(2, slice_k(entry)),
            0,
            u64::MAX,
            start - PERIOD_LEN,
            end - 1 + PERIOD_LEN,
            start + 3 * PERIOD_LEN,
        ];
        for reading in left {
            assert_eq!(after(ended, reading), None, "{piece:?} {reading}");
        }
        count += 1;
    }
    // Each doing's check and fill and copy, and every vote, record and repair's kernel's
    // piece, of either scope. The drain and the send make no begin.
    assert_eq!(count, 2 * 2 + 2 + 2 * (4 + 4 + 4));
}

#[test]
fn a_call_in_a_doing_s_slice_begins_that_doing_s_copy_with_the_reading_s_period() {
    let mut copies = 0;
    for period in 1..WALKED {
        for entry in with_a_program() {
            let Scoped::Kernel(Entry::Doing(doing)) = entry else {
                continue;
            };
            let (start, end) = bounds(period, slice_k(entry));
            copies += 1;
            let want = Some(begun(
                entry,
                2,
                ScopedPiece::Kernel(Piece::Copy(doing)),
                period,
            ));
            for reading in [start, start + 1, end - 1] {
                assert_eq!(at_call(entry.hart(), reading), want, "{entry:?} {reading}");
            }
        }
        let (start, end) = bounds(period, OUT_K);
        for hart in Hart::ALL {
            assert_eq!(at_call(hart, start), None, "the out slice");
            assert_eq!(at_call(hart, end - 1), None, "the out slice");
        }
    }
    assert_eq!(copies, 2 * (WALKED - 1));
}

/// A call in period 0 begins nothing; in a later period, the seventh and long after, it
/// begins exactly what it does in the first, where it begins anything.
#[test]
fn a_call_in_period_0_begins_nothing_and_in_any_later_period_what_it_does_in_the_first() {
    for k in 0..SLICES {
        let (start, end) = bounds(0, k);
        for hart in Hart::ALL {
            assert_eq!(at_call(hart, start), None, "{k}");
            assert_eq!(at_call(hart, end - 1), None, "{k}");
        }
    }
    for period in [7, 8, 1_000] {
        for k in 0..SLICES {
            let ((first, _), (start, end)) = (bounds(1, k), bounds(period, k));
            for hart in Hart::ALL {
                let in_first = at_call(hart, first).map(|begin| begin.piece());
                assert_eq!(at_call(hart, start).map(|b| b.piece()), in_first);
                let last = at_call(hart, bounds(1, k).1 - 1).map(|begin| begin.piece());
                assert_eq!(at_call(hart, end - 1).map(|b| b.piece()), last);
                assert!(at_call(hart, start).is_none_or(|b| b.period() == Some(now(period))));
            }
        }
    }
}

/// Whether the piece at its place is one a begin can hold: any but the drain and the send,
/// which only their edge's leave begins.
fn no_edge((_, piece): &(u64, ScopedPiece)) -> bool {
    !matches!(piece, ScopedPiece::Kernel(Piece::Drain | Piece::Send))
}

/// Every begin the clock can give in `period`: each piece of each entry, in its place, but
/// the drain and the send, which no begin holds.
fn every_begin(period: u64) -> impl Iterator<Item = Begin> {
    placed().map(move |(entry, place, piece)| begun(entry, place, piece, period))
}

/// The words of the drain's and the send's one piece in `period`, which no begin holds but
/// which the routine between two pieces could be handed: they name no piece it may begin.
#[test]
fn the_words_of_the_drain_and_the_send_begin_nothing_and_make_no_begin() {
    for period in [1, 6] {
        for entry in [Entry::Drain, Entry::Send] {
            let entry = Scoped::Kernel(entry);
            let words = Words::of(place_of(entry), FIRST_PLACE, period);
            assert_eq!(Begin::of_words(OUT, words), None, "{entry:?} {period}");
            let (start, _) = bounds(period, slice_k(entry));
            assert_eq!(
                afresh(OUT, words, start),
                Afresh::Stop(Unbegun::NoPiece),
                "{entry:?} {period}"
            );
        }
    }
}

/// Whether `begin` is begun afresh by the routine between two pieces: past its entry's
/// first piece, or the first piece of the program's entry that the kernel's scope's ends
/// begin in the vote, the record and a repair.
fn afresh_begun(begin: &Begin) -> bool {
    begin.place != FIRST_PLACE
        || matches!(
            (begin.piece().entry(), who(slice_k(begin.piece().entry()))[begin.piece().hart().index()]),
            (Scoped::Program(entry), Runs::Then(_, program)) if entry == program
        )
}

/// Every begin of `period` the routine between two pieces can be handed the words of.
fn every_later_begin(period: u64) -> impl Iterator<Item = Begin> {
    every_begin(period).filter(afresh_begun)
}

/// The slice the entry of `begin` is run in.
fn slice_of_begin(begin: Begin) -> u64 {
    slice_k(begin.piece().entry())
}

/// How many pieces of a period come after their entry's first: each of the two doings has
/// two, and each of the three members' repair slices one; and of the program's, its doing
/// two and each member's hart's repair one.
const LATER_PIECES: usize = 2 * 2 + 3 + 2 + 3;

/// How many of the program's entries a kernel's scope's entry's end begins: the program's
/// vote, record and repair on each hart.
const BEGUN_WHERE_ONE_ENDS: usize = 3 * 4;

#[test]
fn words_with_a_reading_of_their_own_slice_and_period_begin_their_piece() {
    for period in [1, 2, 6] {
        let mut begun = 0;
        for begin in every_later_begin(period) {
            let (start, end) = bounds(period, slice_of_begin(begin));
            for reading in [start, start + 1, end - 1] {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Begin(begin),
                    "{begin:?} {reading}"
                );
            }
            begun += 1;
        }
        assert_eq!(begun, LATER_PIECES + BEGUN_WHERE_ONE_ENDS);
    }
}

#[test]
fn words_of_a_later_slice_than_the_reading_s_are_ahead_of_the_clock_and_stop() {
    for period in [1, 2, 6] {
        let mut count = 0;
        for begin in every_later_begin(period) {
            let (start, _) = bounds(period, slice_of_begin(begin));
            let (first, _) = bounds(period, 0);
            for reading in [start - 1, before(period, slice_of_begin(begin)), first] {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Stop(Unbegun::Ahead { reading }),
                    "{begin:?} {reading}"
                );
            }
            count += 1;
        }
        assert_eq!(count, LATER_PIECES + BEGUN_WHERE_ONE_ENDS);
    }
}

#[test]
fn words_of_an_earlier_slice_than_the_reading_s_are_behind_the_clock_and_wait() {
    for period in [1, 2, 6] {
        let mut count = 0;
        for begin in every_later_begin(period) {
            let k = slice_of_begin(begin);
            let (_, end) = bounds(period, k);
            let later = next_end(period, k);
            // The period's last reading, past every slice but the last; past the last, the
            // first of the next period.
            let last = if k + 1 < SLICES {
                bounds(period, SLICES - 1).1 - 1
            } else {
                bounds(period + 1, 0).0
            };
            for reading in [end, later, last] {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Wait,
                    "{begin:?} {reading}"
                );
            }
            count += 1;
        }
        assert_eq!(count, LATER_PIECES + BEGUN_WHERE_ONE_ENDS);
    }
}

#[test]
fn words_of_a_later_period_than_the_reading_s_stop_and_of_an_earlier_one_wait() {
    let mut count = 0;
    for begin in every_later_begin(2) {
        let (start, end) = bounds(2, slice_of_begin(begin));
        let earlier = [start - PERIOD_LEN, end - 1 - PERIOD_LEN];
        let later = [start + PERIOD_LEN, end - 1 + 3 * PERIOD_LEN];
        if begin.period().is_none() {
            // A step has no period: in its own slice of any period that runs, the clock
            // agrees with it.
            for reading in earlier.into_iter().chain(later) {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Begin(begin),
                    "{begin:?} {reading}"
                );
            }
        } else {
            for reading in earlier {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Stop(Unbegun::Ahead { reading }),
                    "{begin:?} {reading}"
                );
            }
            for reading in later {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Wait,
                    "{begin:?} {reading}"
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, LATER_PIECES + BEGUN_WHERE_ONE_ENDS);
}

#[test]
fn words_with_a_reading_in_period_0_are_ahead_of_the_clock_and_in_a_later_period_begin_as_in_the_first(
) {
    for begin in every_later_begin(1) {
        let (start, end) = bounds(0, slice_of_begin(begin));
        for reading in [0, start, end - 1, PERIOD_LEN - 1] {
            assert_eq!(
                afresh(begin.piece().hart(), begin.words(), reading),
                Afresh::Stop(Unbegun::Ahead { reading }),
                "{begin:?} {reading}"
            );
        }
    }
    // The seventh period, which once stopped every hart, is a period like any other: words
    // of its pieces level with the clock begin them (`records/briefs/115`, decided 2).
    for begin in every_later_begin(7) {
        let (start, end) = bounds(7, slice_of_begin(begin));
        for reading in [start, end - 1] {
            assert_eq!(
                afresh(begin.piece().hart(), begin.words(), reading),
                Afresh::Begin(begin),
                "{begin:?} {reading}"
            );
        }
    }
}

#[test]
fn words_of_an_entry_s_first_piece_that_an_edge_begins_stop_whatever_the_reading() {
    let mut count = 0;
    for period in [1, 2, 6] {
        for begin in every_begin(period).filter(|begin| !afresh_begun(begin)) {
            let (start, end) = bounds(period, slice_of_begin(begin));
            for reading in [
                start,
                end - 1,
                end,
                start - 1,
                start + PERIOD_LEN,
                start - PERIOD_LEN,
            ] {
                assert_eq!(
                    afresh(begin.piece().hart(), begin.words(), reading),
                    Afresh::Stop(Unbegun::FirstPiece),
                    "{begin:?} {reading}"
                );
            }
            count += 1;
        }
    }
    // Every entry's first piece but the drain's and the send's, which make no begin, and
    // the program's entries a kernel's scope's entry's end begins.
    assert_eq!(count, 3 * (entries() - 2 - BEGUN_WHERE_ONE_ENDS));
}

#[test]
fn words_that_name_no_piece_stop_whatever_the_reading() {
    let entries = u64::try_from(entries()).unwrap();
    let a = place_of(side_a());
    for words in [
        Words::of(entries, 1, 1),
        Words::of(a, 3, 1),
        Words::of(a, 1, 1),
        Words::of(a, 2, 0),
        // A step with a period word above 1.
        Words::of(a, 1, 2),
        Words::of(a, 1, u64::MAX),
    ] {
        for reading in [0, start_of(Tick::new(1)), start_of(Tick::new(4)) - 1] {
            for hart in Hart::ALL {
                assert_eq!(
                    afresh(hart, words, reading),
                    Afresh::Stop(Unbegun::NoPiece),
                    "{words:?} {reading}"
                );
            }
        }
    }
}

/// Words of an entry past the schedule name no piece, whatever place and period they say,
/// on every hart. Nor does a number past the period's slices name a slice: the reading that
/// many slices into period 0 is in a later period, at a slice whose number is less.
#[test]
fn words_of_an_entry_past_the_schedule_name_no_piece_and_no_number_past_the_slices_is_one() {
    let entries = u64::try_from(entries()).unwrap();
    let mut count = 0;
    for entry in entries..2 * entries {
        for place in 0..4 {
            for period in [0, 1, 6] {
                let words = Words::of(entry, place, period);
                for hart in Hart::ALL {
                    assert_eq!(Begin::of_words(hart, words), None, "{words:?}");
                    for reading in [start_of(Tick::new(2)), start_of(Tick::new(3)) - 1] {
                        assert_eq!(
                            afresh(hart, words, reading),
                            Afresh::Stop(Unbegun::NoPiece),
                            "{words:?} {reading}"
                        );
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, entries * 4 * 3 * 4);
}

/// What `at_edge` rests on where it begins an entry's first piece: every entry of the
/// schedule with a program has one, by its type, and it is of the entry's own hart and is
/// the piece the entry's first place names.
#[test]
fn every_entry_s_first_piece_is_of_its_own_hart_and_is_the_piece_its_first_place_names() {
    for (k, entry) in (0..).zip(with_a_program()) {
        let first = entry.first_piece();
        assert_eq!(first.hart(), entry.hart(), "{entry:?}");
        assert_eq!(piece_at(k, FIRST_PLACE), Some(first), "{entry:?}");
    }
}

#[test]
fn every_begin_is_named_by_its_words_and_by_nothing_else_near_them() {
    let mut count = 0;
    for period in [1, 6, u64::MAX] {
        for begin in every_begin(period) {
            count += 1;
            let words = begin.words();
            let hart = begin.piece().hart();
            assert_eq!(Begin::of_words(hart, words), Some(begin), "{begin:?}");
            assert_eq!(words.entry.get(), begin.entry);
            assert_eq!(words.place.get(), begin.place);
            let period_word = match begin.piece() {
                ScopedPiece::Kernel(Piece::Step(_)) | ScopedPiece::Program(ProgramPiece::Step) => 0,
                _ => period,
            };
            assert_eq!(words.period.get(), period_word, "{begin:?}");
            // A step with a period, or any other piece with period 0.
            let other = if period_word == 0 { 1 } else { 0 };
            let wrong = Words::of(words.entry.get(), words.place.get(), other);
            assert_eq!(Begin::of_words(hart, wrong), None, "{wrong:?}");
        }
    }
    // Every entry has its first piece, of which the drain's and the send's make no begin;
    // and the pieces after an entry's first.
    assert_eq!(count, 3 * (entries() - 2 + LATER_PIECES));
}

#[test]
fn words_that_name_no_piece_are_no_begin() {
    let entries = u64::try_from(entries()).unwrap();
    let a = place_of(side_a());
    for words in [
        Words::of(entries, 0, 1),
        Words::of(u64::MAX, 0, 1),
        Words::of(0, 1, 1),
        Words::of(a, 3, 1),
        Words::of(a, u64::MAX, 1),
    ] {
        for hart in Hart::ALL {
            assert_eq!(Begin::of_words(hart, words), None, "{words:?}");
        }
    }
}

/// `records/briefs/135`: in every slice, each hart's course enters at most one user domain,
/// once: its user pieces are one run of pieces of one domain, so the kernel, which learns
/// nothing at a call but the clock, can tell what the call ends.
#[test]
fn in_every_course_a_hart_enters_at_most_one_domain_once() {
    let mut runs = 0;
    for k in 0..SLICES {
        let (start, _) = bounds(3, k);
        for reading in [start, middle(3, k)] {
            for hart in Hart::ALL {
                let course = Course::of(who(k)[hart.index()], Half::of(counted(reading)));
                let domains: Vec<Domain> = course
                    .pieces()
                    .map(|(_, _, piece)| piece.domain())
                    .collect();
                let user: Vec<usize> = (0..domains.len())
                    .filter(|at| domains[*at].is_user())
                    .collect();
                if let (Some(first), Some(last)) = (user.first(), user.last()) {
                    assert!(
                        domains[*first..=*last]
                            .iter()
                            .all(|one| *one == domains[*first]),
                        "{hart:?} {k}: {domains:?}"
                    );
                    runs += 1;
                }
            }
        }
    }
    // At each slice's edge and middle: four first looks, the program's four, two steps,
    // the program's step, four second looks, the program's four, and three members' step 4
    // with their references.
    assert_eq!(runs, 2 * (4 + 4 + 2 + 1 + 4 + 4 + 3));
}

use sos_parts::domain::Domain;

/// A double of the firmware's read: in the first period a space, which chooses the
/// counter from the menu shown at boot, so that it is shown from round 1 and steps from
/// period 2 (`records/briefs/138`); in any later period nothing typed.
struct Typing {
    /// Whether the drain asking is the first period's.
    first: bool,
}

impl Typing {
    /// What the double answers in `period`.
    fn in_period(period: u64) -> Typing {
        Typing { first: period == 1 }
    }

    /// What the double answers to a drain begun at the counter's reading `reading`.
    fn at(reading: u64) -> Typing {
        Typing {
            first: reading < start_of(Tick::new(2)),
        }
    }
}

impl sos_pages::store::WayIn for Typing {
    fn read(
        &mut self,
        into: &mut [u8; sos_parts::input::TYPED],
    ) -> Result<usize, sos_pages::store::Unanswered> {
        if self.first {
            into[0] = b' ';
            Ok(1)
        } else {
            Ok(0)
        }
    }
}

/// Memory as boot fills it.
fn booted() -> Fake {
    crate::boot::booted(Fake::filled(0))
}

/// How a slice the tests do went: it ran what the clock named, or it stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Went {
    Ran,
    Stopped,
}

/// Does the slice, or its half, that `reading` is in over `memory` as the four harts do it:
/// on each, in the order of the harts, the edge, then each piece after the one before while
/// one follows, each handed a fresh reading `later` counts past `reading`, a call the
/// reading just after `reading`, in the first half where a step's call is taken, and in the out
/// slice the send, its rows written to `out`. At most `pieces` pieces are run on each, as if
/// the edge ended the slice there. A hart with nothing of its own in the slice waits
/// through it. The harts of a phase run at once on the machine; here they run one after
/// another, which within a phase gives the same, since no entry of a phase reads what
/// another of that phase writes.
fn slice(memory: &mut Fake, out: &mut Text, reading: u64, later: u64, pieces: usize) -> Went {
    let mut went = [None; 4];
    for (hart, went) in Hart::ALL.into_iter().zip(went.iter_mut()) {
        *went = Some(match at_edge(hart, reading) {
            Edge::Begin { begin, .. } => {
                let mut next = Some(begin);
                for _ in 0..pieces {
                    let Some(begin) = next else { break };
                    let end = run(begin, memory, reading);
                    next = next_of(begin, end, reading + later, reading + 1);
                }
                Went::Ran
            }
            Edge::Drain { leave, .. } => {
                assert!(drain(&mut Memory::reading(memory, Typing::at(reading)), leave).is_ok());
                Went::Ran
            }
            Edge::Send { out: sending, .. } => {
                assert!(send(
                    &Memory::without_device(memory),
                    sending,
                    &mut Screen(&mut *out)
                )
                .is_ok());
                Went::Ran
            }
            Edge::Nothing { .. } | Edge::Wait { .. } => Went::Ran,
            Edge::Unscheduled => Went::Stopped,
        });
    }
    let [first, ..] = went;
    assert!(went.iter().all(|each| *each == first), "{went:?}");
    first.unwrap()
}

/// Runs slice `k` of `period` over `memory` by following the clock, from its edge and from
/// its middle, the rows sent written to `out`, with fresh readings `later` counts past each.
fn whole_slice(memory: &mut Fake, out: &mut Text, period: u64, k: u64, pieces: usize) -> Went {
    let (start, end) = bounds(period, k);
    let half = middle(period, k);
    let halves = who(k).iter().any(|runs| matches!(runs, Runs::Halves(..)));
    let first = slice(
        memory,
        out,
        start,
        (if halves { half } else { end }) - 1 - start,
        pieces,
    );
    if !halves || first != Went::Ran {
        return first;
    }
    // Only the harts that run two entries begin anything at the middle; the others wait.
    slice(memory, out, half, end - 1 - half, pieces)
}

/// Runs slices `0..k` of `period` over `memory` by following the clock, the rows sent
/// nowhere kept.
fn run_through(memory: &mut Fake, period: u64, k: u64) {
    let mut out = Text::new();
    for slice_k in 0..k {
        assert_eq!(whole_slice(memory, &mut out, period, slice_k, 4), Went::Ran);
    }
}

/// Runs every slice of periods `1..=n` over `memory` by following the clock.
fn followed(memory: &mut Fake, out: &mut Text, n: u64) {
    for period in 1..=n {
        for k in 0..SLICES {
            assert_eq!(
                whole_slice(memory, out, period, k, 4),
                Went::Ran,
                "{period} {k}"
            );
        }
    }
}

/// Runs the program's entry `entry` in `period` over `memory` by `period::program`, as the
/// simulator runs it: its pieces one after another while each goes on, its step's copy
/// after its step, every piece entered.
fn program_entry(memory: &mut Fake, period: u64, entry: ProgramEntry) {
    let mut next = Some(entry.first_piece());
    while let Some(piece) = next {
        let ran = run_program_piece(
            &mut Memory::without_device(memory),
            now(period),
            MACHINE_PROGRAM,
            piece,
        );
        next = match (piece, ran.end) {
            (ProgramPiece::Step, End::GoesOn) => Some(ProgramPiece::Copy(Call::InFirstHalf)),
            (_, End::GoesOn) => piece.next(),
            _ => None,
        };
    }
}

/// Runs every entry of periods `1..=n` over `memory` in the order of the schedule with a
/// program: the kernel's by `run_entry`, and the send as the kernel makes it, its rows
/// written to `out`, and the drain over the firmware's double; the program's by
/// `period::program`.
fn by_entry(memory: &mut Fake, out: &mut Text, n: u64) {
    for period in 1..=n {
        for entry in with_a_program() {
            match entry {
                Scoped::Kernel(Entry::Send) => {
                    let sent = send(
                        &Memory::without_device(memory),
                        out_in(period),
                        &mut Screen(&mut *out),
                    );
                    assert!(sent.is_ok());
                }
                Scoped::Kernel(Entry::Drain) => {
                    let typing = Typing::in_period(period);
                    let mut store = Memory::reading(memory, typing);
                    let _ = run_entry(&mut store, now(period), Entry::Drain);
                }
                Scoped::Kernel(entry) => {
                    let _ = run_entry(&mut Memory::without_device(memory), now(period), entry);
                }
                Scoped::Program(entry) => program_entry(memory, period, entry),
            }
        }
    }
}

/// How many boots [`boot`] gives.
const BOOTS: usize = 7;

/// Memory at boot, for `which` 0, and the same with one name or another spoiled for 1 to
/// 6, of the kernel's scope or of the program's. One at a time: a few of the tests' pages
/// fill a test's stack.
fn boot(which: usize) -> Fake {
    let spoiled = |name: Name, bytes: &[u8]| {
        let mut memory = booted();
        memory.edit(name, |held| held.copy_from_slice(bytes));
        memory
    };
    let side_b = Name::Bytes {
        row: row(),
        instance: Instance::Side(Side::B),
        slot: SlotId::Zero,
    };
    let member = Name::Bytes {
        row: row(),
        instance: Instance::Member(Third::Zero),
        slot: SlotId::Zero,
    };
    let reference = Name::Reference {
        member: Third::Two,
        of: Fixed::of(Owner::Kernel(Hart::H1), Kind::Code).unwrap(),
    };
    let program_spoiled = |name: ProgramName| {
        let mut memory = booted();
        memory.program_edit(name, |held| held[0] ^= 0x01);
        memory
    };
    match which {
        0 => booted(),
        1 => spoiled(side_b, &[0x22; sos_parts::kernel_part::KERNEL_PART_LEN]),
        2 => spoiled(Name::Round(Hart::H3), &Round::new(1).encode()),
        3 => spoiled(member, &[0x44; sos_parts::kernel_part::KERNEL_PART_LEN]),
        // A hart's round number for the program, and an OS member's reference of the
        // program's step's code.
        4 => program_spoiled(ProgramName::Round(Hart::H1)),
        5 => program_spoiled(ProgramName::Reference {
            member: Third::Zero,
            of: sos_parts::program::Fixed::all().next().unwrap(),
        }),
        // H1's kernel's code is a real thing, its reference a run of 128 pages: its first
        // word spoiled.
        _ => {
            let mut memory = booted();
            memory.edit(reference, |held| held[..8].copy_from_slice(&[0x55; 8]));
            memory
        }
    }
}

#[test]
fn whole_periods_followed_from_the_clock_leave_the_pages_as_run_entry_by_entry() {
    for i in 0..BOOTS {
        let boot = boot(i);
        let (mut followed_memory, mut followed_out) = (boot.clone(), Text::new());
        let (mut entry_memory, mut entry_out) = (boot.clone(), Text::new());
        followed(&mut followed_memory, &mut followed_out, 4);
        by_entry(&mut entry_memory, &mut entry_out, 4);
        assert_eq!(followed_memory, entry_memory, "boot {i}");
        assert_eq!(followed_out.as_str(), entry_out.as_str(), "boot {i}");
        assert_ne!(followed_memory, boot, "boot {i}");
    }
}

#[test]
fn n_periods_followed_leave_round_n_and_send_each_period_s_rows_of_the_round_before_it() {
    let mut memory = booted();
    let mut out = Text::new();
    followed(&mut memory, &mut out, 3);
    // Each period's rows begin where the period before's end: the menu's twelve in period
    // 1, with its four rows and the two of its group of three not among them; then Bonk's,
    // chosen by the space typed in
    // period 1, its group of three in period 2 and, in period 3, the row where its ball
    // moved and the group (`records/briefs/141`, decided 5).
    let lower = [
        alloc::string::String::from("lower: menu"),
        format!("lower: bonk round {:020}", 0),
        format!("lower: bonk round {:020}", 1),
    ];
    for ((period, at), lower) in (1..=3_u64).zip([0, 12, 21]).zip(lower) {
        let status = format!("status of period {period:020} {lower}");
        assert_eq!(out.row(at), Some(status.as_str()), "{}", out.as_str());
        let gate = format!("permit for {:020}, sides agree", period - 1);
        assert_eq!(out.row(at + 1), Some(gate.as_str()));
        // The scan begins at the value's first row in an even period, its second in an odd.
        let counter = if period % 2 == 0 { at + 4 } else { at + 5 };
        let value = format!("value: counter {:020}", period - 1);
        assert_eq!(out.row(counter), Some(value.as_str()));
    }
    assert_eq!(out.row(6), Some("SOS OS"));
    assert_eq!(out.row(31), None);
    // The value of round 3: a space typed in period 1, nothing after.
    let space = sos_parts::input::Input::of(b" ").unwrap();
    let none = sos_parts::input::Input::NONE;
    let typed = [&space, &none, &none]
        .into_iter()
        .try_fold(KernelPart::START, |value, input| value.next(input))
        .unwrap();
    assert_eq!(typed.counter(), Counter::new(3));
    let round = Round::new(3);
    for instance in Instance::ALL {
        let slot = round.slot();
        let made = Label::For {
            round,
            made: Tick::new(3),
        };
        let label = Name::Label {
            row: row(),
            instance,
            slot,
        };
        let bytes = Name::Bytes {
            row: row(),
            instance,
            slot,
        };
        assert_eq!(memory.name(label), made.encode(), "{instance:?}");
        assert_eq!(memory.name(bytes), typed.encode(), "{instance:?}");
    }
    // And the program, chosen in period 1 and shown from round 1, records from period 2:
    // its round 2 on every hart. The counter counts.
    for hart in Hart::ALL {
        assert_eq!(
            memory.program_name(ProgramName::Round(hart)),
            sos_types::program::Round::new(2).encode(),
            "{hart:?}"
        );
    }
}

#[test]
fn the_out_slice_begun_again_in_its_first_half_sends_the_same_rows_again_and_writes_nothing() {
    // The kernel keeps nothing, so it cannot tell a second edge in the out slice from the
    // first, and the design asks of a slice begun again only that it be safe by what is
    // stored. The send stores nothing: begun again in the first half of its slice, it reads
    // what it read and sends it again; in the second half it may not begin.
    let mut memory = booted();
    let mut out = Text::new();
    followed(&mut memory, &mut out, 1);
    run_through(&mut memory, 2, OUT_K);
    let before = memory.clone();
    let (start, end) = bounds(2, OUT_K);
    let mut twice = Text::new();
    assert_eq!(slice(&mut memory, &mut twice, start, 1, 3), Went::Ran);
    assert_eq!(slice(&mut memory, &mut twice, start + 1, 1, 3), Went::Ran);
    let once = twice.as_str().len() / 2;
    assert_eq!(&twice.as_str()[..once], &twice.as_str()[once..]);
    assert_eq!(twice.row(4), Some("value: counter 00000000000000000001"));
    assert_eq!(slice(&mut memory, &mut twice, end - 1, 1, 3), Went::Ran);
    assert_eq!(twice.as_str().len(), 2 * once);
    assert_eq!(memory, before);
}

#[test]
fn a_byte_changed_before_a_period_stops_its_record_and_the_next_period_records() {
    let mut memory = boot(1);
    let mut out = Text::new();
    followed(&mut memory, &mut out, 2);
    // Period 1: the coordinator finds side B's slot for round 0 differs, and there is no
    // permit and no value's row. Repair puts it right; period 2 sends round 0, as nothing
    // was recorded in period 1.
    assert_eq!(out.row(0), Some("status of period 00000000000000000001"));
    assert_eq!(
        out.row(1),
        Some("coordinator found part differs, part 000, side B"),
        "{}",
        out.as_str()
    );
    assert_eq!(
        out.row(4),
        Some("status of period 00000000000000000002 lower: menu")
    );
    assert_eq!(
        out.row(5),
        Some("permit for 00000000000000000000, sides agree")
    );
    assert_eq!(out.row(8), Some("value: counter 00000000000000000000"));
    assert_eq!(
        out.row(9),
        Some("value: typed 00000000000000000000 last ................................ end no")
    );
    // Then the menu's four rows and period 2's group of the scan, three more: with no
    // permit in period 1, no lower row was sent there (`records/briefs/141`, decided 5;
    // `records/briefs/150`, decided 6).
    assert_eq!(out.row(10), Some("SOS OS"));
    assert_eq!(out.row(11), Some(""));
    assert_eq!(out.row(12), Some("> bonk <"));
    assert_eq!(out.row(16), Some(""));
    assert_eq!(out.row(17), None);
}

/// Memory at the start of slice `k` of period 2, followed from boot, with what that
/// slice's entries read spoiled so that they write, where it is a repair slice: its hart's
/// round number, an instance its repair puts right, and for a member a reference; and of
/// the program's, its hart's round number for it and, for a member, its reference of the
/// program's step's code.
fn before_slice(k: u64) -> Fake {
    let mut memory = booted();
    let mut out = Text::new();
    followed(&mut memory, &mut out, 1);
    run_through(&mut memory, 2, k);
    let repaired = Hart::ALL
        .into_iter()
        .find_map(|hart| match who(k)[hart.index()] {
            Runs::Then(Entry::Repair(hart), _) => Some(hart),
            _ => None,
        });
    if let Some(hart) = repaired {
        memory.edit(Name::Round(hart), |held| {
            held.copy_from_slice(&Round::new(9).encode());
        });
        memory.program_edit(ProgramName::Round(hart), |held| held[0] ^= 0x08);
        let instance = match hart.seat() {
            Seat::Coordinator => Instance::Side(Side::A),
            Seat::Member(Third::One) => Instance::Side(Side::B),
            Seat::Member(third) => Instance::Member(third),
        };
        let bytes = Name::Bytes {
            row: row(),
            instance,
            slot: SlotId::One,
        };
        memory.edit(bytes, |held| {
            held.copy_from_slice(&[0x66; sos_parts::kernel_part::KERNEL_PART_LEN])
        });
        if let Seat::Member(member) = hart.seat() {
            let of = Fixed::of(Owner::Kernel(Hart::H0), Kind::Code).unwrap();
            memory.edit(Name::Reference { member, of }, |held| {
                if let Some(byte) = held.first_mut() {
                    *byte ^= 0x77;
                }
            });
            let of = sos_parts::program::Fixed::all().next().unwrap();
            memory.program_edit(ProgramName::Reference { member, of }, |held| {
                held[0] ^= 0x77
            });
        }
    }
    memory
}

#[test]
fn a_slice_begun_again_from_its_entries_first_pieces_after_each_of_their_pieces_leaves_what_once_in_a_period_says(
) {
    let mut out = Text::new();
    // Every slice but the out slice, whose send writes nothing stored and is begun again
    // by its own test, and its half where two entries run in its halves.
    for k in (0..SLICES).filter(|k| *k != OUT_K) {
        let (start, end) = bounds(2, k);
        let halves = who(k).iter().any(|runs| matches!(runs, Runs::Halves(..)));
        let starts: Vec<u64> = if halves {
            alloc::vec![start, middle(2, k)]
        } else {
            alloc::vec![start]
        };
        for reading in starts {
            let entries: Vec<Scoped> = Hart::ALL
                .into_iter()
                .filter_map(|hart| begun_entry(hart, 2, k, reading))
                .collect();
            let mut at_start = before_slice(k);
            if reading != start {
                let (_, half_end) = (start, middle(2, k));
                assert_eq!(
                    slice(&mut at_start, &mut out, start, half_end - 1 - start, 4),
                    Went::Ran
                );
            }
            let last = if halves && reading == start {
                middle(2, k)
            } else {
                end
            };
            let mut whole = at_start.clone();
            slice(&mut whole, &mut out, reading, 1, 4);
            assert_ne!(whole, at_start, "{entries:?} write nothing to begin with");
            let count = Hart::ALL
                .into_iter()
                .map(|hart| {
                    Course::of(who(k)[hart.index()], Half::of(counted(reading)))
                        .pieces()
                        .count()
                })
                .max()
                .unwrap();
            for cut in 1..=count {
                // The first try, ended by an edge after each hart's piece `cut`.
                let mut tried = at_start.clone();
                slice(&mut tried, &mut out, reading, 1, cut);
                assert_ne!(tried, at_start, "{entries:?} {cut}");
                // A trap taken as the edge while the counter still names the slice, or its
                // half.
                let mut again = tried.clone();
                assert!(reading + 2 < last);
                slice(&mut again, &mut out, reading + 2, 1, 4);
                match entries[0] {
                    // A look is made once in a period, and a stage filled once: begun again,
                    // it does nothing, and what the first try left stands, or is missing.
                    Scoped::Kernel(
                        Entry::Drain | Entry::FirstLook(_) | Entry::SecondLook(_) | Entry::Doing(_),
                    )
                    | Scoped::Program(
                        ProgramEntry::About(_)
                        | ProgramEntry::FirstLook(_)
                        | ProgramEntry::SecondLook(_)
                        | ProgramEntry::Doing,
                    ) => {
                        assert_eq!(again, tried, "{entries:?} {cut}");
                    }
                    // A vote, a record and a repair slice read what they read and write what
                    // they wrote. The send is not among these slices.
                    Scoped::Kernel(
                        Entry::Vote(_) | Entry::Record(_) | Entry::Repair(_) | Entry::Send,
                    )
                    | Scoped::Program(
                        ProgramEntry::Vote(_) | ProgramEntry::Record(_) | ProgramEntry::Repair(_),
                    ) => {
                        assert_eq!(again, whole, "{entries:?} {cut}");
                    }
                }
            }
        }
    }
}

/// How many entries of a period each hart's edges begin, in the order of the harts, at a
/// slice's start, written out from `protocol.md`'s "Who is where", the step table,
/// `edge.md` and `programs.md`: H0 the drain, the coordinator's two looks, side A's doing,
/// the send, its vote, record and repair slice, and the program's coordinator's two looks;
/// H1 member 0's two looks, its three, its entry for the program and the program's member's
/// second look; H2 the same of member 1, side B's doing and the program's doing; H3 as H1.
/// Each member's hart's program's member's first look is begun at the slice's middle.
const EACH_HART_S: [usize; 4] = [10, 7, 9, 7];

#[test]
fn over_every_slice_of_a_period_each_entry_is_begun_by_its_own_hart_the_send_by_h0_alone_and_every_other_hart_waits(
) {
    for period in 1..WALKED {
        let mut begun = [0; 4];
        let mut entries = Vec::new();
        for k in 0..SLICES {
            let (start, end) = bounds(period, k);
            for reading in [start, (start + end) / 2, end - 1] {
                let mut began = [None; 4];
                for (hart, h) in Hart::ALL.into_iter().zip(0..) {
                    let ends_at = match who(k)[h] {
                        Runs::Halves(..) if first_half(period, k, reading) => middle(period, k),
                        _ => end,
                    };
                    match at_edge(hart, reading) {
                        Edge::Begin { begin, ends } => {
                            assert_eq!(begin.piece().hart(), hart, "{period} {k}");
                            assert_eq!(begin.period(), Some(now(period)));
                            assert_eq!(ends, edge(ends_at));
                            began[h] = Some(Some(begin.piece().entry()));
                        }
                        Edge::Drain { leave, ends } => {
                            assert_eq!(hart, sos_period::IN, "{period} {k}");
                            assert_eq!((leave, ends), (in_in(period), edge(end)));
                            began[h] = Some(Some(Scoped::Kernel(Entry::Drain)));
                        }
                        Edge::Send { out, ends } => {
                            assert_eq!(hart, OUT, "{period} {k}");
                            assert_eq!((out, ends), (out_in(period), edge(end)));
                            began[h] = Some(Some(Scoped::Kernel(Entry::Send)));
                        }
                        Edge::Wait { ends } => {
                            assert_eq!(ends, edge(end), "{hart:?} {period} {k}");
                            began[h] = Some(None);
                        }
                        // Neither begun nor a wait: left as none, which the next line
                        // refuses.
                        Edge::Nothing { .. } | Edge::Unscheduled => {}
                    }
                }
                assert!(began.iter().all(Option::is_some), "{period} {k}: {began:?}");
                let began = began.map(Option::unwrap);
                let want = Hart::ALL.map(|hart| begun_entry(hart, period, k, reading));
                assert_eq!(began, want, "{period} {k} {reading}");
                // What the edge at a slice's start begins is what is counted.
                if reading == start {
                    for (h, entry) in began.into_iter().enumerate() {
                        if let Some(entry) = entry {
                            begun[h] += 1;
                            entries.push(entry);
                        }
                    }
                }
            }
        }
        assert_eq!(begun, EACH_HART_S, "{period}");
        // Slice by slice and hart by hart, the kernel's scope's entries begun are its
        // schedule, in its order.
        let kernel_s: Vec<Entry> = entries
            .iter()
            .filter_map(|entry| match entry {
                Scoped::Kernel(entry) => Some(*entry),
                Scoped::Program(_) => None,
            })
            .collect();
        assert_eq!(
            kernel_s,
            sos_period::schedule().collect::<Vec<_>>(),
            "{period}"
        );
    }
}

#[test]
fn a_call_begins_a_piece_only_on_the_hart_whose_piece_it_is() {
    let mut begun = 0;
    for period in [1, 3, 6] {
        for k in 0..SLICES {
            let (start, end) = bounds(period, k);
            for reading in [start, end - 1] {
                for hart in Hart::ALL {
                    let got = at_call(hart, reading);
                    if let Some(begin) = got {
                        assert_eq!(begin.piece().hart(), hart, "{k}");
                        begun += 1;
                    }
                    match (who(k)[hart.index()], got.map(Begin::piece)) {
                        (Runs::One(Scoped::Kernel(Entry::Doing(doing))), got) => {
                            assert_eq!(got, Some(ScopedPiece::Kernel(Piece::Copy(doing))));
                        }
                        (Runs::One(Scoped::Program(ProgramEntry::Doing)), got) => {
                            let copy = ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf));
                            assert_eq!(got, (reading == start).then_some(copy));
                        }
                        (Runs::Then(Entry::Repair(_), _), got) if hart != Hart::H0 => {
                            assert_eq!(got, Some(ScopedPiece::Program(ProgramPiece::Repair(hart))));
                        }
                        (_, got) => assert_eq!(got, None, "{hart:?} {k}"),
                    }
                }
            }
        }
    }
    // Two doings' copies at both readings, the program's at the first, and three members'
    // repairs for the program at both, in three periods.
    assert_eq!(begun, 3 * (2 * 2 + 1 + 3 * 2));
}

#[test]
fn no_kernel_can_make_a_begin_of_another_hart_s_piece_from_its_words() {
    let mut refused = 0;
    for period in [1, 6] {
        for begin in every_begin(period) {
            let own = begin.piece().hart();
            let (start, _) = bounds(period, slice_of_begin(begin));
            for hart in Hart::ALL.into_iter().filter(|hart| *hart != own) {
                assert_eq!(
                    Begin::of_words(hart, begin.words()),
                    None,
                    "{hart:?} {begin:?}"
                );
                if afresh_begun(&begin) {
                    assert_eq!(
                        afresh(hart, begin.words(), start),
                        Afresh::Stop(Unbegun::NoPiece),
                        "{hart:?} {begin:?}"
                    );
                }
                refused += 1;
            }
        }
    }
    // Every piece of a period but the drain and the send, which make no begin, each refused
    // by the three harts it is not of.
    assert_eq!(refused, 2 * 3 * (entries() - 2 + LATER_PIECES));
}

#[test]
fn the_piece_after_a_kernel_s_own_is_of_the_same_hart() {
    for (entry, place, piece) in placed() {
        let (start, _) = bounds(2, slice_k(entry));
        let Some(ended) = kernel(begun(entry, place, piece, 2)) else {
            continue;
        };
        if let Some(next) = after(ended, start) {
            assert_eq!(next.piece().hart(), piece.hart(), "{piece:?}");
        }
        if let Some(next) = past(begun(entry, place, piece, 2), start) {
            assert_eq!(next.piece().hart(), piece.hart(), "{piece:?}");
        }
    }
}
