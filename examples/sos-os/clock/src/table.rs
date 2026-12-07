//! A build's clock: where each slice of a period starts, worked out from the lengths of the
//! kinds of slice when the crate is built, and where a reading of the counter is in time,
//! looked up in it. `protocol.md`, "One period": phases cut by edges at fixed offsets from
//! the start of the period; `records/briefs/87`, decided 2: where a reading lies is looked
//! up, not divided out.
//!
//! [`Clock::of`] works the table out, a `const fn`, so each build's clock is a constant of
//! the crate; [`Clock::at`] finds a reading's period by one division by the period's
//! length, which is never zero by its type, and its slice by one walk of the table.

use crate::lengths::Lengths;
use crate::{wide, EdgeAt, Reading, Slice, When};
use core::num::NonZeroU64;
use sos_types::Tick;

/// How many slices a period has, as a count of places in a table.
const PLACES: usize = sos_period::SLICES;

/// A build's clock: the lengths of its kinds of slice, where each slice of a period starts,
/// and how long a period lasts, which is the slices' lengths together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// The lengths it is worked out from.
    lengths: Lengths,
    /// Where each slice starts, in counts into its period, in the order of `period`'s
    /// slices: the first at 0, each after it where the one before ends.
    starts: [u64; PLACES],
    /// How many counts a period lasts.
    len: NonZeroU64,
}

impl Clock {
    /// The clock of `lengths`, or `None` where a length is of no counts or a period would be
    /// longer than the counter counts.
    pub const fn of(lengths: Lengths) -> Option<Clock> {
        let mut starts = [0; PLACES];
        let mut rest: &mut [u64] = &mut starts;
        let mut place = 0;
        let mut at: u64 = 0;
        while let [start, tail @ ..] = rest {
            let length = lengths.at_place(place);
            if length == 0 {
                return None;
            }
            *start = at;
            at = match at.checked_add(length) {
                Some(end) => end,
                None => return None,
            };
            place = place.saturating_add(1);
            rest = tail;
        }
        match NonZeroU64::new(at) {
            Some(len) => Some(Clock {
                lengths,
                starts,
                len,
            }),
            None => None,
        }
    }

    /// The lengths this clock is worked out from.
    pub const fn lengths(&self) -> Lengths {
        self.lengths
    }

    /// How many counts a period lasts: every slice's length, together.
    pub const fn period_len(&self) -> u64 {
        self.len.get()
    }

    /// Where `slice` starts, in counts into its period.
    pub fn start(&self, slice: Slice) -> u64 {
        self.start_numbered(slice.get())
    }

    /// Where `slice` ends, in counts into its period: where the next starts, or for the
    /// last, where the period ends.
    pub fn end(&self, slice: Slice) -> u64 {
        self.start_numbered(slice.get().saturating_add(1))
    }

    /// Where the slice numbered `number` starts, in counts into its period; one numbered
    /// past the last, which only the end of the last asks for, starts where the period ends.
    fn start_numbered(&self, number: u64) -> u64 {
        usize::try_from(number)
            .ok()
            .and_then(|place| self.starts.get(place))
            .copied()
            .unwrap_or(self.len.get())
    }

    /// Where `reading` is in time. Every reading has an answer, and none overflows.
    ///
    /// The period is the reading divided by the period's length, and the slice is looked up
    /// in the table, not divided out: it is the last whose start is at or before the
    /// reading's count into its period, found by one walk of the table's few starts, which
    /// counts those at or before it. The first starts at 0, so at least one is, and the
    /// count less one is that slice's number.
    pub fn at(&self, reading: Reading) -> When {
        let count = reading.count();
        let period = count / self.len;
        let into = count % self.len;
        let started = self.starts.iter().filter(|start| **start <= into).count();
        let slice = Slice::numbered(wide(started.saturating_sub(1)));
        let begins = period.saturating_mul(self.len.get());
        When {
            period: Tick::new(period),
            slice,
            ends: EdgeAt(begins.saturating_add(self.end(slice))),
            middle: EdgeAt(begins.saturating_add(self.middle(slice))),
        }
    }

    /// Where the second half of `slice` starts, in counts into its period: past its start
    /// by half its length, rounded up, the first count that [`Clock::in_first_half`] says
    /// is not in the first half.
    fn middle(&self, slice: Slice) -> u64 {
        let start = self.start(slice);
        let long = self.end(slice).saturating_sub(start);
        start.saturating_add(long.div_ceil(2))
    }

    /// Whether `reading` lies in the first half of the slice it is in, by this clock: where
    /// a piece that is not ended at its edge has room to begin (`edge.md`, "A period, with
    /// the edge"). It is past the slice's start by less than half the slice's length, the
    /// two held as whole counts, twice the one below the other.
    pub fn in_first_half(&self, reading: Reading) -> bool {
        let slice = self.at(reading).slice;
        let long = self.end(slice).saturating_sub(self.start(slice));
        self.past_start(reading).saturating_mul(2) < long
    }

    /// How many counts `reading` is past the start of the slice it is in: how late a reading
    /// made at an edge was, by this clock. It is less than that slice's length.
    pub fn past_start(&self, reading: Reading) -> u64 {
        let into = reading.count() % self.len;
        into.saturating_sub(self.start(self.at(reading).slice))
    }

    /// The reading at which `period` starts. A period that would start past the counter's
    /// last reading starts at it.
    pub fn start_of(&self, period: Tick) -> u64 {
        period.get().saturating_mul(self.len.get())
    }

    /// The edge at which the period after the one `reading` is in starts. In the last period
    /// the counter has, whose next would start past its last reading, it is that last
    /// reading.
    pub fn start_after(&self, reading: Reading) -> EdgeAt {
        EdgeAt(self.start_of(Tick::new(self.at(reading).period.get().saturating_add(1))))
    }
}
