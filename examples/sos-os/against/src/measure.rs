//! The measure of a period (`records/briefs/144`): the kernel as built, run at its build's
//! own `SOS_PERIOD`, held at a few places of its first code page through the emulator's
//! debug stub, and let go, and nothing else changed. This file is the plain reading of what
//! the stub gives, with tests; `measure::stub` is the stub's side, which only holds the
//! machine, types and hands each stop here; `measure::table` makes the table.
//!
//! The places are every hart kernel's ordinary trap entry, `hart_layout::TRAP`, which an
//! edge and a user piece's call both come to; its wait for the edge, `hart_layout::WAIT`,
//! which every entry ends in and which a hart passes once a wait; H0's call of the firmware
//! that ends the run, `hart_layout::END`; and the return of H0's call of the firmware that
//! writes a line, a row of the send written. Each stop is a hart, a place and the counter's
//! reading there: the counter stands still while the machine is held.
//!
//! A hart's stops are read in order, by where the hart is. From boot the first is its first
//! wait. Waiting, the next is a trap, the edge: the slice, and in a slice of two halves the
//! half (`records/briefs/135`), is the clock's, of the reading, so nothing here says a
//! length (decided 5). Where the hart runs nothing in that part of the slice the next is its
//! wait. Where it runs something an entry begins: its lateness is the reading past the
//! part's start, the slice's or, for a second half, its middle; and it ends at the hart's
//! next wait, or, for the send that asks the end, at H0's call that ends the run. A trap in
//! the same part of the slice is a call of a user piece. A trap in a later one is the next
//! edge, which cut the entry: it is kept as cut, with how long it had run. H0's drain and
//! send, which run with interrupts closed, make no call; begun past the first half of their
//! slice they are not begun (`edge.md`, "A period, with the edge"), and the hart waits. Each
//! row the send writes is counted, with the reading at the last. Any other stop is one this
//! reading cannot place, and the run fails with it, said whole.

pub mod stub;
pub mod table;

use sos_clock::{Clock, Reading, Slice};
use sos_parts::input::END_KEY;
use sos_parts::menu::CHOOSE;
use sos_period::{Runs, SliceFor};
use sos_types::{Hart, HARTS};

/// A place of a hart's kernel's first code page at which the measure holds the hart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The ordinary trap entry: an edge, or a call of a user piece.
    Trap,
    /// The wait for the edge, where every entry ends.
    Wait,
    /// The return of H0's call of the firmware that writes a line: a row of the send written.
    Row,
    /// H0's call of the firmware that ends the run.
    End,
}

/// A hart held at a place, with the counter's reading there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The hart.
    pub hart: Hart,
    /// Where it was held.
    pub place: Place,
    /// The counter's reading there.
    pub reading: u64,
}

/// Which part of its slice an entry is of: the whole, or one of the two halves of a slice in
/// which the hart runs two entries (`period`'s `Runs::Halves`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The slice.
    Whole,
    /// Its first half.
    FirstHalf,
    /// Its second half, begun at its middle.
    SecondHalf,
}

impl Part {
    /// Every part, in order.
    pub const ALL: [Part; 3] = [Part::Whole, Part::FirstHalf, Part::SecondHalf];
}

/// How an entry ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// At the hart's wait.
    Waited,
    /// At H0's call that ends the run: the send that asked the end.
    TheEnd,
    /// At the next edge's trap, which cut it.
    Cut,
    /// Not begun: H0's drain or send, trapped past the first half of its slice, and the hart
    /// went to its wait.
    NotBegun,
}

/// One entry of one hart, as the stops give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The hart.
    pub hart: Hart,
    /// The period.
    pub period: u64,
    /// The slice.
    pub slice: Slice,
    /// The part of the slice.
    pub part: Part,
    /// How late its trap was past the part's start, in counts.
    pub late: u64,
    /// How long it took, from its trap to where it ended, in counts.
    pub took: u64,
    /// How it ended.
    pub ended: Ended,
    /// How many rows it wrote: the send's alone.
    pub rows: u64,
    /// How long from its trap to its last row's write, where it wrote one.
    pub to_last_row: Option<u64>,
    /// Whether its period is the first in which its hart ran an entry.
    pub first: bool,
}

/// A stop the reading cannot place: the run fails with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unplaced {
    /// The stop.
    pub stop: Stop,
    /// Where the hart was, in words.
    pub was: String,
}

/// The stops of one run read into entries, one stop at a time.
#[derive(Clone, Debug)]
pub struct Reader {
    /// The clock of the build the run is of.
    clock: Clock,
    /// Where each hart is.
    harts: [Where; HARTS],
    /// Each hart's first period with an entry.
    first: [Option<u64>; HARTS],
    /// Every entry ended so far, in the order they ended.
    entries: Vec<Entry>,
    /// The period of the send that asked the end, once H0 has come to its call.
    ended: Option<u64>,
}

/// Where a hart is, as its stops so far say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Where {
    /// In boot, before its first wait.
    Boot,
    /// In its wait for the edge.
    Waiting,
    /// Trapped at an edge of a part of a slice in which it runs nothing: its wait comes next.
    Idle(Segment),
    /// In an entry.
    In(Open),
    /// Ended: H0 at its call that ends the run.
    Done,
}

/// A part of a slice of a period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    /// The period.
    period: u64,
    /// The slice.
    slice: Slice,
    /// The part.
    part: Part,
}

impl Segment {
    /// Its place in time, to set two in order: the period, the slice and the part.
    fn rank(self) -> (u64, u64, Part) {
        (self.period, self.slice.get(), self.part)
    }
}

/// Whether `hart`'s entry `open` is H0's send, begun: the one entry that writes rows and
/// may end the run.
fn sending(hart: Hart, open: Open) -> bool {
    hart == Hart::H0 && open.at.slice.is() == SliceFor::Out && open.begun
}

/// An entry begun and not ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Open {
    /// Its part of its slice.
    at: Segment,
    /// The reading at its trap.
    trap: u64,
    /// How late the trap was.
    late: u64,
    /// Whether it began: H0's drain and send only in the first half of their slice.
    begun: bool,
    /// How many rows it wrote.
    rows: u64,
    /// The reading at its last row's write.
    last_row: Option<u64>,
}

impl Reader {
    /// A reader of a run of a build whose clock is `clock`, every hart in boot.
    pub fn new(clock: Clock) -> Reader {
        Reader {
            clock,
            harts: [Where::Boot; HARTS],
            first: [None; HARTS],
            entries: Vec::new(),
            ended: None,
        }
    }

    /// Takes the next stop, in the order the machine made them; a stop that cannot be
    /// placed, with where its hart was.
    pub fn take(&mut self, stop: Stop) -> Result<(), Unplaced> {
        let was = *stop.hart.pick(&self.harts);
        let unplaced = |why: &str| Unplaced {
            stop,
            was: format!("{why}; the hart was {was:?}"),
        };
        let next = match (was, stop.place) {
            (Where::Boot | Where::Idle(_), Place::Wait) => Where::Waiting,
            (Where::Waiting, Place::Trap) => self.edge(stop.hart, stop.reading),
            (Where::In(open), Place::Trap) => {
                let now = self.segment(stop.hart, stop.reading);
                if now.rank() < open.at.rank() {
                    return Err(unplaced("a trap before its entry's slice"));
                }
                if now.rank() == open.at.rank() {
                    if closed(open.at.slice) {
                        return Err(unplaced("a call in the drain or the send"));
                    }
                    Where::In(open)
                } else {
                    self.end(stop.hart, open, stop.reading, Ended::Cut);
                    self.edge(stop.hart, stop.reading)
                }
            }
            (Where::In(open), Place::Wait) => {
                let ended = if open.begun {
                    Ended::Waited
                } else {
                    Ended::NotBegun
                };
                self.end(stop.hart, open, stop.reading, ended);
                Where::Waiting
            }
            (Where::In(open), Place::Row) if sending(stop.hart, open) => Where::In(Open {
                rows: open.rows.saturating_add(1),
                last_row: Some(stop.reading),
                ..open
            }),
            (Where::In(open), Place::End) if sending(stop.hart, open) => {
                self.end(stop.hart, open, stop.reading, Ended::TheEnd);
                self.ended = Some(open.at.period);
                Where::Done
            }
            (Where::Boot, _) => return Err(unplaced("not its first wait")),
            (Where::Waiting, _) => return Err(unplaced("not a trap, while it waited")),
            (Where::Idle(_), _) => return Err(unplaced("not its wait, where it ran nothing")),
            (Where::In(_), _) => return Err(unplaced("a row or the end outside H0's send")),
            (Where::Done, _) => return Err(unplaced("after the end")),
        };
        *stop.hart.pick_mut(&mut self.harts) = next;
        Ok(())
    }

    /// Where `hart` is after the edge's trap at `reading`: in the part of the slice the
    /// reading is in, idle where it runs nothing there, and otherwise in an entry begun.
    fn edge(&self, hart: Hart, reading: u64) -> Where {
        let at = self.segment(hart, reading);
        if !parts_run(at.slice, hart).contains(&at.part) {
            return Where::Idle(at);
        }
        let read = Reading::from_counter(reading);
        let past = self.clock.past_start(read);
        let late = match at.part {
            Part::Whole | Part::FirstHalf => past,
            Part::SecondHalf => past.saturating_sub(length(&self.clock, at.slice, Part::FirstHalf)),
        };
        Where::In(Open {
            at,
            trap: reading,
            late,
            begun: !closed(at.slice) || self.clock.in_first_half(read),
            rows: 0,
            last_row: None,
        })
    }

    /// The part of a slice of a period `reading` is in, for `hart`: the slice, or where the
    /// hart runs two entries in its two halves, the half.
    fn segment(&self, hart: Hart, reading: u64) -> Segment {
        let read = Reading::from_counter(reading);
        let when = self.clock.at(read);
        let part = match when.slice.runs(hart) {
            Runs::Halves(..) if self.clock.in_first_half(read) => Part::FirstHalf,
            Runs::Halves(..) => Part::SecondHalf,
            Runs::Nothing | Runs::One(_) | Runs::Then(..) => Part::Whole,
        };
        Segment {
            period: when.period.get(),
            slice: when.slice,
            part,
        }
    }

    /// Ends `hart`'s entry `open` at `reading`, as `ended` says, and keeps it.
    fn end(&mut self, hart: Hart, open: Open, reading: u64, ended: Ended) {
        let first = *hart.pick_mut(&mut self.first).get_or_insert(open.at.period);
        self.entries.push(Entry {
            hart,
            period: open.at.period,
            slice: open.at.slice,
            part: open.at.part,
            late: open.late,
            took: reading.saturating_sub(open.trap),
            ended,
            rows: open.rows,
            to_last_row: open.last_row.map(|row| row.saturating_sub(open.trap)),
            first: first == open.at.period,
        });
    }

    /// Every entry ended so far, in the order they ended.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The first period in which `hart` ran an entry, if it has.
    pub fn first_period(&self, hart: Hart) -> Option<u64> {
        *hart.pick(&self.first)
    }

    /// The period of the send that asked the end, once H0 has come to its call that ends
    /// the run.
    pub const fn ended(&self) -> Option<u64> {
        self.ended
    }
}

/// The fewest periods the measure's script can type in: the choosing key after the first,
/// a paddle's keys after the second, and the two end keys after the fifth and the second
/// before the last.
pub const FEWEST: u64 = 8;

/// The keys of Bonk's two paddles, up and down in turn, after each period from the second:
/// `w` and `o` up, `s` and `l` down (`parts`' Bonk).
const PADDLES: [&[u8]; 2] = [b"wo", b"sl"];

/// What the measure types, said once (`records/briefs/144`, decided 1): for a run of
/// `periods` from the machine's first, a choosing key after the first, which shows Bonk;
/// after each from the second to the sixth before the last, a key of each paddle, up and
/// down in turn; the end key after the fifth before the last, which brings the menu back,
/// so the last periods show the menu; and the end key after the second before the last,
/// which chooses `exit` there, so the last period's send asks the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Script {
    /// How many periods the run has.
    periods: u64,
}

impl Script {
    /// The script of a run of `periods`; none for fewer than [`FEWEST`].
    pub const fn of(periods: u64) -> Option<Script> {
        if periods < FEWEST {
            None
        } else {
            Some(Script { periods })
        }
    }

    /// How many periods the run has.
    pub const fn periods(self) -> u64 {
        self.periods
    }

    /// What is typed after the `held`th period, counted from 1.
    pub fn after(self, held: u64) -> Vec<u8> {
        let leave = self.periods.saturating_sub(5);
        let end = self.periods.saturating_sub(2);
        if held == 1 {
            CHOOSE.get(..1).unwrap_or_default().to_vec()
        } else if held == leave || held == end {
            vec![END_KEY]
        } else if (2..=self.periods.saturating_sub(6)).contains(&held) {
            let turn = usize::from(held.checked_rem(2) == Some(1));
            PADDLES
                .get(turn)
                .map_or_else(Vec::new, |keys| keys.to_vec())
        } else {
            Vec::new()
        }
    }
}

/// How many counts a part of `slice` lasts by `clock`: the slice's length, or its halves',
/// the first half's rounded up, as the clock's middle is.
pub fn length(clock: &Clock, slice: Slice, part: Part) -> u64 {
    let long = clock.end(slice).saturating_sub(clock.start(slice));
    let first = long.div_ceil(2);
    match part {
        Part::Whole => long,
        Part::FirstHalf => first,
        Part::SecondHalf => long.saturating_sub(first),
    }
}

/// The parts of `slice` in which `hart` runs an entry.
pub fn parts_run(slice: Slice, hart: Hart) -> &'static [Part] {
    match slice.runs(hart) {
        Runs::Nothing => &[],
        Runs::One(_) | Runs::Then(..) => &[Part::Whole],
        Runs::Halves(..) => &[Part::FirstHalf, Part::SecondHalf],
    }
}

/// Whether `slice` is H0's drain's or send's, which run with interrupts closed and begin
/// only in the first half of their slice.
fn closed(slice: Slice) -> bool {
    matches!(slice.is(), SliceFor::In | SliceFor::Out)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
