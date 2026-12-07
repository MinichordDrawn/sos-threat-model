//! Tests of H0's drain as the kernel makes it: over memory as boot fills it, begun by the
//! edge of the in slice in its first half, over a store whose way in is a double of the
//! firmware's read, which answers as it is told and counts how often it was asked; the
//! pages under it count every write.

use super::*;
use crate::begin::{at_edge, Edge};
use sos_clock::{start_of, Reading, Slice, THIS_BUILD};
use sos_pages::apart::Apart;
use sos_pages::fake::Fake;
use sos_pages::pages::{Key, Lying, Pages};
use sos_pages::place::Place;
use sos_pages::store::{Stop, Unanswered};
use sos_parts::input::{CopyId, Count, InputCopy, INPUT_LEN, TYPED};
use sos_parts::map::Name;
use sos_period::{Fault, Seen, SliceFor, Store};
use sos_types::{Hart, Tick};

/// The reading at the start of `period`'s in slice, and `past` counts into it.
fn in_slice(period: u64, past: u64) -> Reading {
    let slice = Slice::every()
        .find(|slice| slice.is() == SliceFor::In)
        .unwrap();
    Reading::from_counter(start_of(Tick::new(period)) + THIS_BUILD.start(slice) + past)
}

/// The leave the edge at `reading` gives H0, if it gives one.
fn leave(reading: Reading) -> Option<In> {
    match at_edge(Hart::H0, reading) {
        Edge::Drain { leave, .. } => Some(leave),
        _ => None,
    }
}

/// The three copies, as memory holds them.
fn copies(memory: &mut Fake) -> [Option<InputCopy>; 3] {
    let store = Memory::without_device(memory);
    CopyId::ALL.map(|copy| {
        let mut held = [0; INPUT_LEN];
        match store.twice(Name::Input(copy), &mut held) {
            Ok(Seen::There) => InputCopy::decode(&held),
            _ => None,
        }
    })
}

/// A double of the firmware's read: it answers `answer` and writes nothing, and counts how
/// often it was asked.
struct Answering {
    answer: usize,
    asked: usize,
}

impl Answering {
    fn new(answer: usize) -> Answering {
        Answering { answer, asked: 0 }
    }
}

impl WayIn for &mut Answering {
    fn read(&mut self, _: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
        self.asked += 1;
        Ok(self.answer)
    }
}

/// The tests' pages, counting every place asked of them to write.
struct Counting<'p> {
    pages: &'p mut Fake,
    writes: usize,
}

impl<'p> Counting<'p> {
    fn new(pages: &'p mut Fake) -> Counting<'p> {
        Counting { pages, writes: 0 }
    }
}

impl Pages for Counting<'_> {
    fn read(&self, place: Place) -> Option<Lying<'_>> {
        self.pages.read(place)
    }

    fn place(&mut self, place: Place, key: Key) -> Option<Lying<'_>> {
        self.writes += 1;
        self.pages.place(place, key)
    }

    fn pair(&mut self, apart: Apart, key: Key) -> Option<(Lying<'_>, Lying<'_>)> {
        self.writes += 1;
        self.pages.pair(apart, key)
    }
}

/// Drains `leave` over `memory`, the way in answering `answer`: what the drain gave back,
/// how often the way in was asked, and how many writes were made.
fn drained(
    memory: &mut Fake,
    answer: usize,
    leave: In,
) -> (Result<(), Why<'static>>, usize, usize) {
    let mut way_in = Answering::new(answer);
    let mut pages = Counting::new(memory);
    let got = drain(&mut Memory::reading(&mut pages, &mut way_in), leave);
    (got, way_in.asked, pages.writes)
}

#[test]
fn the_drain_writes_three_copies_of_count_zero_of_its_period_where_nothing_was_typed() {
    let mut memory = crate::boot::booted(Fake::filled(0));
    assert_eq!(copies(&mut memory), [Some(InputCopy::BOOT); 3]);
    for period in 1..=4 {
        let leave = leave(in_slice(period, 0)).unwrap();
        let (got, asked, _) = drained(&mut memory, 0, leave);
        assert!(got.is_ok());
        assert_eq!(asked, 1, "{period}");
        let want = InputCopy::new(Count::ZERO, &[0; TYPED], Tick::new(period));
        assert_eq!(copies(&mut memory), [Some(want); 3], "{period}");
    }
}

/// `records/briefs/108-handback.md`, break B15 and what must be changed, 5: a drain begun
/// again in its period is held by the way in not asked again and no copy written; a drain
/// that writes the same bytes again would pass a comparison of the copies.
#[test]
fn a_drain_begun_again_in_its_period_finds_the_third_copy_of_it_and_asks_and_writes_nothing() {
    let mut memory = crate::boot::booted(Fake::filled(0));
    let first = leave(in_slice(2, 0)).unwrap();
    let (got, asked, writes) = drained(&mut memory, 0, first);
    assert!(got.is_ok());
    assert_eq!((asked, writes), (1, 3));
    // Begun again in its period, by a second edge in the first half of the slice: the
    // third copy is of this period, and the drain asks nothing and writes nothing.
    let after = copies(&mut memory);
    let again = leave(in_slice(2, 1)).unwrap();
    let (got, asked, writes) = drained(&mut memory, 0, again);
    assert!(got.is_ok());
    assert_eq!((asked, writes), (0, 0));
    assert_eq!(copies(&mut memory), after);
}

/// `edge.md`, "A call the firmware refuses stops H0 ... So does a read answered with more
/// than was asked"; `records/briefs/108-handback.md`, break B15: the kernel's own drain
/// stops H0 where the way in answers seventeen, with the drain's words and `period`'s
/// fault, and writes no copy.
#[test]
fn a_way_in_that_answers_seventeen_stops_h0_with_the_drain_s_words_and_no_copy_written() {
    let mut memory = crate::boot::booted(Fake::filled(0));
    let before = copies(&mut memory);
    let leave = leave(in_slice(2, 0)).unwrap();
    let words = leave.words();
    let (got, asked, writes) = drained(&mut memory, TYPED + 1, leave);
    assert!(matches!(
        got,
        Err(Why::Stopped(stopped, Stop::Period(Fault::AnsweredMore { answered: 17 })))
            if stopped == words
    ));
    assert_eq!((asked, writes), (1, 0));
    assert_eq!(copies(&mut memory), before);
}

#[test]
fn the_leave_is_made_only_in_the_first_half_of_the_in_slice_and_only_on_h0() {
    let slice = Slice::every()
        .find(|slice| slice.is() == SliceFor::In)
        .unwrap();
    let long = THIS_BUILD.end(slice) - THIS_BUILD.start(slice);
    for past in [0, 1, long / 2 - 1] {
        assert!(leave(in_slice(3, past)).is_some(), "{past}");
    }
    for past in [long / 2, long / 2 + 1, long - 1] {
        assert!(leave(in_slice(3, past)).is_none(), "{past}");
        assert!(matches!(
            at_edge(Hart::H0, in_slice(3, past)),
            Edge::Wait { .. }
        ));
    }
    for hart in [Hart::H1, Hart::H2, Hart::H3] {
        assert!(matches!(at_edge(hart, in_slice(3, 0)), Edge::Wait { .. }));
    }
}
