use super::*;
use sos_clock::{Lengths, THIS_BUILD};
use sos_types::Tick;

/// The first slice of a period that is for `is`.
fn slice(is: fn(SliceFor) -> bool) -> Slice {
    Slice::every().find(|slice| is(slice.is())).unwrap()
}

/// The reading `past` counts into `slice` of `period`, by this build's clock.
fn at(period: u64, slice: Slice, past: u64) -> u64 {
    THIS_BUILD.start_of(Tick::new(period)) + THIS_BUILD.start(slice) + past
}

/// A stop of `hart` at `place`, at `reading`.
fn stop(hart: Hart, place: Place, reading: u64) -> Stop {
    Stop {
        hart,
        place,
        reading,
    }
}

/// A reader with every hart past its first wait.
fn waiting() -> Reader {
    let mut reader = Reader::new(THIS_BUILD);
    for hart in Hart::ALL {
        reader.take(stop(hart, Place::Wait, 100)).unwrap();
    }
    reader
}

fn vote() -> Slice {
    slice(|is| is == SliceFor::Vote)
}

fn halves() -> Slice {
    slice(|is| is == SliceFor::ProgramFirstLook)
}

fn out() -> Slice {
    slice(|is| is == SliceFor::Out)
}

fn drain() -> Slice {
    slice(|is| is == SliceFor::In)
}

/// A hart's trap at a slice's edge where it runs something, and its wait after, are one
/// entry: its lateness the trap's reading past the slice's start, its length from the trap
/// to the wait. A trap where it runs nothing and the wait after give none.
#[test]
fn a_trap_and_the_wait_after_it_are_one_entry_and_a_slice_run_idle_is_none() {
    let mut reader = waiting();
    let vote = vote();
    reader
        .take(stop(Hart::H2, Place::Trap, at(3, vote, 8_000)))
        .unwrap();
    reader
        .take(stop(Hart::H2, Place::Wait, at(3, vote, 20_500)))
        .unwrap();
    let idle = slice(|is| is == SliceFor::Out);
    assert_eq!(parts_run(idle, Hart::H2), []);
    reader
        .take(stop(Hart::H2, Place::Trap, at(3, idle, 7_000)))
        .unwrap();
    reader
        .take(stop(Hart::H2, Place::Wait, at(3, idle, 7_400)))
        .unwrap();
    assert_eq!(
        reader.entries(),
        [Entry {
            hart: Hart::H2,
            period: 3,
            slice: vote,
            part: Part::Whole,
            late: 8_000,
            took: 12_500,
            ended: Ended::Waited,
            rows: 0,
            to_last_row: None,
            first: true,
        }]
    );
    assert_eq!(reader.first_period(Hart::H2), Some(3));
    assert_eq!(reader.first_period(Hart::H1), None);
}

/// Traps in the same slice as the entry's are calls of a user piece, and leave the entry
/// open; a trap in a later slice is the next edge, which cut it, and begins the next.
#[test]
fn a_trap_in_the_entry_s_slice_is_a_call_and_one_in_a_later_slice_cuts_it() {
    let mut reader = waiting();
    let vote = vote();
    let record = slice(|is| is == SliceFor::Record);
    reader
        .take(stop(Hart::H1, Place::Trap, at(4, vote, 9_000)))
        .unwrap();
    for past in [12_000, 15_000, 30_000] {
        reader
            .take(stop(Hart::H1, Place::Trap, at(4, vote, past)))
            .unwrap();
    }
    assert!(reader.entries().is_empty());
    reader
        .take(stop(Hart::H1, Place::Trap, at(4, record, 6_000)))
        .unwrap();
    reader
        .take(stop(Hart::H1, Place::Wait, at(4, record, 10_000)))
        .unwrap();
    let cut = reader.entries()[0];
    assert_eq!((cut.slice, cut.ended, cut.late), (vote, Ended::Cut, 9_000));
    assert_eq!(cut.took, at(4, record, 6_000) - at(4, vote, 9_000));
    let next = reader.entries()[1];
    assert_eq!(
        (next.slice, next.ended, next.late, next.took),
        (record, Ended::Waited, 6_000, 4_000)
    );
}

/// In a slice of two halves a member's hart runs two entries, each with its lateness from
/// its own start, the second's from the slice's middle; H0 runs one there.
#[test]
fn a_slice_of_two_halves_is_two_entries_each_late_from_its_own_start() {
    let halves = halves();
    assert_eq!(
        parts_run(halves, Hart::H1),
        [Part::FirstHalf, Part::SecondHalf]
    );
    assert_eq!(parts_run(halves, Hart::H0), [Part::Whole]);
    let first = length(&THIS_BUILD, halves, Part::FirstHalf);
    assert_eq!(
        first + length(&THIS_BUILD, halves, Part::SecondHalf),
        length(&THIS_BUILD, halves, Part::Whole)
    );
    let mut reader = waiting();
    reader
        .take(stop(Hart::H3, Place::Trap, at(2, halves, 5_000)))
        .unwrap();
    reader
        .take(stop(Hart::H3, Place::Wait, at(2, halves, 9_000)))
        .unwrap();
    reader
        .take(stop(Hart::H3, Place::Trap, at(2, halves, first + 7_000)))
        .unwrap();
    reader
        .take(stop(Hart::H3, Place::Wait, at(2, halves, first + 9_500)))
        .unwrap();
    reader
        .take(stop(Hart::H0, Place::Trap, at(2, halves, 6_000)))
        .unwrap();
    reader
        .take(stop(Hart::H0, Place::Wait, at(2, halves, 60_000)))
        .unwrap();
    let got: Vec<(Hart, Part, u64, u64)> = reader
        .entries()
        .iter()
        .map(|entry| (entry.hart, entry.part, entry.late, entry.took))
        .collect();
    assert_eq!(
        got,
        [
            (Hart::H3, Part::FirstHalf, 5_000, 4_000),
            (Hart::H3, Part::SecondHalf, 7_000, 2_500),
            (Hart::H0, Part::Whole, 6_000, 54_000),
        ]
    );
}

/// H0's send counts the rows it writes, with the reading at the last, and the send that asks
/// the end ends at H0's call that ends the run. A drain trapped past the first half of its
/// slice is not begun, and the wait follows.
#[test]
fn the_send_counts_its_rows_and_the_last_ends_at_the_end_and_a_late_drain_is_not_begun() {
    let mut reader = waiting();
    let out = out();
    reader
        .take(stop(Hart::H0, Place::Trap, at(5, out, 9_000)))
        .unwrap();
    for past in [20_000, 25_000, 31_000] {
        reader
            .take(stop(Hart::H0, Place::Row, at(5, out, past)))
            .unwrap();
    }
    reader
        .take(stop(Hart::H0, Place::Wait, at(5, out, 33_000)))
        .unwrap();
    reader
        .take(stop(Hart::H0, Place::Trap, at(6, out, 8_000)))
        .unwrap();
    reader
        .take(stop(Hart::H0, Place::Row, at(6, out, 18_000)))
        .unwrap();
    reader
        .take(stop(Hart::H0, Place::End, at(6, out, 19_000)))
        .unwrap();
    let sends: Vec<(u64, Ended, u64, Option<u64>, u64)> = reader
        .entries()
        .iter()
        .map(|entry| {
            (
                entry.period,
                entry.ended,
                entry.rows,
                entry.to_last_row,
                entry.took,
            )
        })
        .collect();
    assert_eq!(
        sends,
        [
            (5, Ended::Waited, 3, Some(22_000), 24_000),
            (6, Ended::TheEnd, 1, Some(10_000), 11_000),
        ]
    );
    assert_eq!(reader.ended(), Some(6));
    let mut late = waiting();
    let drain = drain();
    let half = length(&THIS_BUILD, drain, Part::FirstHalf);
    late.take(stop(Hart::H0, Place::Trap, at(2, drain, half + 10)))
        .unwrap();
    late.take(stop(Hart::H0, Place::Wait, at(2, drain, half + 400)))
        .unwrap();
    assert_eq!(late.entries()[0].ended, Ended::NotBegun);
    assert_eq!(late.entries()[0].took, 390);
}

/// A stop the reading cannot place fails, said with the stop and where the hart was: a trap
/// before boot's first wait, a wait while waiting, a row or the end on a member's hart or
/// outside the send, a call inside the drain, and anything after the end.
#[test]
fn a_stop_that_cannot_be_placed_fails_and_says_which() {
    let vote = vote();
    let unplaced = |reader: &mut Reader, one: Stop| {
        let failed = reader.take(one).unwrap_err();
        assert_eq!(failed.stop, one);
        assert!(!failed.was.is_empty());
    };
    unplaced(&mut Reader::new(THIS_BUILD), stop(Hart::H1, Place::Trap, 5));
    unplaced(&mut waiting(), stop(Hart::H1, Place::Wait, 500));
    let mut reader = waiting();
    reader
        .take(stop(Hart::H1, Place::Trap, at(2, vote, 10)))
        .unwrap();
    unplaced(&mut reader, stop(Hart::H1, Place::Row, at(2, vote, 20)));
    let mut reader = waiting();
    reader
        .take(stop(Hart::H0, Place::Trap, at(2, vote, 10)))
        .unwrap();
    unplaced(&mut reader, stop(Hart::H0, Place::End, at(2, vote, 20)));
    let mut reader = waiting();
    reader
        .take(stop(Hart::H0, Place::Trap, at(2, drain(), 10)))
        .unwrap();
    unplaced(&mut reader, stop(Hart::H0, Place::Trap, at(2, drain(), 20)));
    let mut reader = waiting();
    reader
        .take(stop(Hart::H1, Place::Trap, at(2, vote, 10)))
        .unwrap();
    unplaced(&mut reader, stop(Hart::H1, Place::Trap, at(1, vote, 10)));
    let mut ended = waiting();
    ended
        .take(stop(Hart::H0, Place::Trap, at(3, out(), 10)))
        .unwrap();
    ended
        .take(stop(Hart::H0, Place::End, at(3, out(), 900)))
        .unwrap();
    unplaced(&mut ended, stop(Hart::H0, Place::Trap, at(4, vote, 10)));
}

/// An entry is of its hart's first period where that is the first period in which the hart
/// ran an entry, each hart by its own.
#[test]
fn an_entry_is_of_the_first_period_by_its_own_hart_s_first_entry() {
    let mut reader = waiting();
    let vote = vote();
    for (hart, period) in [(Hart::H1, 3), (Hart::H2, 4), (Hart::H1, 4), (Hart::H1, 5)] {
        reader
            .take(stop(hart, Place::Trap, at(period, vote, 10)))
            .unwrap();
        reader
            .take(stop(hart, Place::Wait, at(period, vote, 20)))
            .unwrap();
    }
    let first: Vec<(Hart, u64, bool)> = reader
        .entries()
        .iter()
        .map(|entry| (entry.hart, entry.period, entry.first))
        .collect();
    assert_eq!(
        first,
        [
            (Hart::H1, 3, true),
            (Hart::H2, 4, true),
            (Hart::H1, 4, false),
            (Hart::H1, 5, false),
        ]
    );
}

/// The script, said once: a choosing key after the first period, a key of each paddle up
/// and down in turn after each from the second to the sixth before the last, the end key
/// after the fifth before the last and after the second before it, and nothing else.
#[test]
fn the_script_chooses_bonk_moves_both_paddles_and_ends_by_exit() {
    assert_eq!(Script::of(FEWEST - 1), None);
    let script = Script::of(20).unwrap();
    let typed: Vec<Vec<u8>> = (1..=20).map(|held| script.after(held)).collect();
    assert_eq!(typed[0], b" ");
    for held in 2..=14 {
        let want: &[u8] = if held % 2 == 0 { b"wo" } else { b"sl" };
        assert_eq!(typed[held - 1], want, "{held}");
    }
    assert_eq!(typed[14], [END_KEY]);
    assert!(typed[15].is_empty() && typed[16].is_empty());
    assert_eq!(typed[17], [END_KEY]);
    assert!(typed[18].is_empty() && typed[19].is_empty());
    let fewest = Script::of(FEWEST).unwrap();
    let typed: Vec<Vec<u8>> = (1..=FEWEST).map(|held| fewest.after(held)).collect();
    assert_eq!(
        typed,
        [
            b" ".to_vec(),
            b"wo".to_vec(),
            vec![END_KEY],
            Vec::new(),
            Vec::new(),
            vec![END_KEY],
            Vec::new(),
            Vec::new(),
        ]
    );
}

/// Lengths made here, every one odd, so a slice's halves are not equal: no length a build
/// makes is odd, so only a clock of these tells half rounded up from half rounded down.
const ODD: Lengths = Lengths {
    input: 10_001,
    first_look: 10_003,
    program_first_look: 10_005,
    work: 10_007,
    program_work: 10_009,
    out: 10_011,
    second_look: 10_013,
    program_second_look: 10_015,
    vote: 10_017,
    record: 10_019,
    repair: 10_021,
};

/// A part's length is the clock's: in a slice of odd length the first half is the longer,
/// half rounded up, and ends where the clock's middle is; the two halves make the whole.
#[test]
fn in_a_slice_of_odd_length_the_first_half_ends_at_the_clock_s_middle() {
    let clock = Clock::of(ODD).unwrap();
    for slice in Slice::every() {
        let start = clock.start(slice);
        let whole = length(&clock, slice, Part::Whole);
        let first = length(&clock, slice, Part::FirstHalf);
        assert_eq!(whole % 2, 1, "{slice:?}");
        assert_eq!(
            start + first,
            clock.at(Reading::from_counter(start)).middle.count(),
            "{slice:?}"
        );
        assert_eq!(first, whole / 2 + 1, "{slice:?}");
        assert_eq!(
            first + length(&clock, slice, Part::SecondHalf),
            whole,
            "{slice:?}"
        );
    }
}
