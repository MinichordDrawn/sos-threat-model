//! How long each kind of slice lasts, in counts of the counter, and the counter's rate.
//! `harts.md`, "One period, on four harts", and "How it is built, in order", step 11: the
//! length of a period is set from measurement; `records/briefs/87` and `103`.
//!
//! Each kind of slice has a length of its own, and a period is as long as its slices
//! together. A kind is what a slice is for, with no row and no hart: the in slice, the
//! first look, the program's first look, the work, the program's work, the out slice, the
//! second look, the program's second look, the vote, the record and the repair. Every
//! row's work slice is as long as every other's, and every hart's repair slice as every
//! other's.
//! Which lengths a build takes is the presets' and the reading's, `presets` and `asked`;
//! where each slice starts is the clock's table, worked out from them when the crate is
//! built.
//!
//! [`Lengths::at_place`] is the one saying of which kind lies at which place of a period,
//! and so the one function from a slice to its length: the tests hold it to `period`'s own
//! order of slices. [`Lengths::period`] sums it, a `const fn`, which the scaling of an asked
//! number takes.

use sos_types::HARTS;

/// How many counts the counter makes in a second, on QEMU's `virt` machine.
pub const RATE: u64 = 10_000_000;

/// How many counts each kind of slice lasts. A length of no counts makes no clock: a slice
/// that ends where it starts runs nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lengths {
    /// The in slice: H0's drain (`edge.md`, "A period, with the edge").
    pub input: u64,
    /// The first look: every hart's observer.
    pub first_look: u64,
    /// The program's first look: its coordinator's, and on H1, H2 and H3 the OS member's
    /// entry for the program and the program's member (`programs.md`, "A period, with a
    /// program").
    pub program_first_look: u64,
    /// The work of one row of the step table.
    pub work: u64,
    /// The program's work: its doing, on its step's hart.
    pub program_work: u64,
    /// The out slice: H0's send.
    pub out: u64,
    /// The second look: every hart's observer.
    pub second_look: u64,
    /// The program's second look: its four observers.
    pub program_second_look: u64,
    /// The vote: every hart.
    pub vote: u64,
    /// The record: every hart.
    pub record: u64,
    /// One hart's repair.
    pub repair: u64,
}

impl Lengths {
    /// How many counts the slice at `place` of a period lasts, from 0, in `period`'s order:
    /// the in slice, the first look, the program's first look, the work of each row of the
    /// step table, the program's work, the out slice, the second look, the program's second
    /// look, the vote, the record, and last each hart's repair; none past the last. A
    /// slice's kind is worked out from where its place lies from either end of the period,
    /// so this is a `const fn` and the clock's table is worked out when the crate is built.
    /// It is the one saying of the order in this crate, since `period`'s own list is no
    /// `const fn`; a test holds it to that list, every place to the length of the kind
    /// `period` gives there, so two kinds swapped here do not pass.
    pub(crate) const fn at_place(&self, place: usize) -> u64 {
        let last = sos_period::SLICES.saturating_sub(1);
        let from_end = last.saturating_sub(place);
        if place > last {
            0
        } else if place == 0 {
            self.input
        } else if place == 1 {
            self.first_look
        } else if place == 2 {
            self.program_first_look
        } else if from_end < HARTS {
            self.repair
        } else if from_end == HARTS {
            self.record
        } else if from_end == HARTS.saturating_add(1) {
            self.vote
        } else if from_end == HARTS.saturating_add(2) {
            self.program_second_look
        } else if from_end == HARTS.saturating_add(3) {
            self.second_look
        } else if from_end == HARTS.saturating_add(4) {
            self.out
        } else if from_end == HARTS.saturating_add(5) {
            self.program_work
        } else {
            self.work
        }
    }

    /// How many counts a period of these lengths lasts: every slice's length, in
    /// `period`'s order, together. `None` where the counter could not count to it.
    pub const fn period(&self) -> Option<u64> {
        let mut place = 0;
        let mut sum: u64 = 0;
        while place < sos_period::SLICES {
            sum = match sum.checked_add(self.at_place(place)) {
                Some(sum) => sum,
                None => return None,
            };
            place = place.saturating_add(1);
        }
        Some(sum)
    }
}
