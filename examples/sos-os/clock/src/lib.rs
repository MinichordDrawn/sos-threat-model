//! Where a reading of the counter is in time, worked out from the reading and stored
//! nowhere. `protocol.md`, "One period": phases cut by edges at fixed offsets from the
//! start of the period, taken from the one clock; `harts.md`, "One period, on four harts":
//! the slices, fourteen with the in slice of `edge.md` and the program's three of
//! `records/briefs/135`, and the harts of a phase at once;
//! `design.md`, "What the system controls",
//! when things run; `spaces.md`, "Entering user mode": an observer takes the period from
//! the machine's counter by the same function the kernel uses.
//!
//! A period is cut into slices, one for each of `period`'s slices in their order: in, the
//! first look, the program's first look, the work of each row of the step table, the
//! program's work, out, the second look, the program's second look, the vote, the record,
//! and each hart's repair. Each kind of slice has a length of its

//! own, [`Lengths`], and a period is as long as its slices together (`records/briefs/87`).
//! Measured lengths are named by a preset, [`PRESETS`], one table, the first [`CAUTIOUS`]
//! and the second [`FAST`]; a period asked for as a number is the cautious shape, [`scaled`]
//! (`records/briefs/103`). Which a build takes is the variable `SOS_PERIOD`, read here, where
//! the crate is compiled, and nowhere else: [`SAID`], made into each build's lengths,
//! [`ASKED`], by [`read`], or refused with a sentence that fails the compiling. Every program
//! built for the machine carries its clock's lengths as symbols, [`CARRIED`], made by
//! [`carry!`], so boot's build and the tool beside the machine hold every program of a run to
//! one clock. A [`Clock`] is a build's: where each slice starts, worked out from
//! the lengths when the crate is built, and in which a reading's slice is looked up. The
//! optimised build and the unoptimised build each have their own, [`OPTIMISED`] and
//! [`UNOPTIMISED`], and [`THIS_BUILD`] is the one this build runs by, which the build alone
//! chooses. A reading of the counter gives the period, the slice within it, and the reading
//! at which that slice ends; a slice says what it is for, and what each hart runs in it, by
//! `period`'s one function. Nothing here keeps a count: the same reading always gives the
//! same answer. The kernel and the observers' programs both take their time, and what a
//! hart runs in a slice, from here, so each is written once.
#![no_std]

mod asked;
mod carried;
mod lengths;
mod presets;
mod scale;
mod table;

pub use asked::{read, said, Refusal, Refused, LARGEST, SENTENCE_LEN, SHOWN, SMALLEST, VARIABLE};
pub use carried::NAMES as CARRIED;
use core::fmt;
pub use lengths::{Lengths, RATE};
pub use presets::{Builds, Preset, CAUTIOUS, FAST, PRESETS};
pub use scale::{scaled, PER_MILLISECOND, ROUNDED_TO};
use sos_period::{slices, Runs, SliceFor};
use sos_types::{Hart, Tick};
pub use table::Clock;

/// How many slices a period has: one for each of `period`'s slices, which it works out
/// from its lists.
pub const SLICES: u64 = wide(sos_period::SLICES);

/// What `SOS_PERIOD` was set to where the crate was compiled, or `None` where it was unset.
/// The one place any crate reads the variable (`records/briefs/103`, decided 1); the
/// compiler tells Cargo it read it, so a change of it compiles the crate again, and every
/// program that holds the clock. Boot's build says it in its refusal of an image of another
/// clock, so unset is said as unset.
pub const SET: Option<&str> = option_env!(variable!());

/// What `SOS_PERIOD` asked this build for: the variable's text where the crate was compiled,
/// [`SET`], or where it was unset the cautious preset's name.
pub const SAID: &str = said(SET);

/// The lengths of each build that [`SAID`] asks for, by the one reading
/// (`records/briefs/103`, decided 1): a preset's, or the cautious shape scaled to a number.
/// A text that asks for no period does not compile, and the compiler prints the sentence
/// that says what was asked, why it is no period and what is allowed. So every program of
/// one build that holds a clock takes it from the one reading.
pub const ASKED: Builds = match read(SAID) {
    Ok(builds) => builds,
    Err(why) => {
        let mut sentence = [0; SENTENCE_LEN];
        panic!("{}", Refusal { said: SAID, why }.sentence(&mut sentence))
    }
};

/// The optimised build's clock, from its lengths. Lengths that make no clock do not build.
pub const OPTIMISED: Clock = match Clock::of(ASKED.optimised) {
    Some(clock) => clock,
    None => panic!("the optimised build's lengths make no clock"),
};

/// The unoptimised build's clock, from its lengths. Lengths that make no clock do not
/// build.
pub const UNOPTIMISED: Clock = match Clock::of(ASKED.unoptimised) {
    Some(clock) => clock,
    None => panic!("the unoptimised build's lengths make no clock"),
};

/// The clock this build runs by: [`OPTIMISED`] where the build is optimised, with no debug
/// assertions, and [`UNOPTIMISED`] where it has them. The build chooses it and nothing
/// else does: Cargo's profile `release`, which `cargo kernel` builds the kernels by, and
/// `user`, the user programs', have none; `dev`, which `cargo kernel-dev` builds the kernels
/// by, and `user-dev`, the user programs' for it, have them. So a hart's kernel and the
/// observers' programs it enters, built for one build, take their time from one clock.
#[cfg(not(debug_assertions))]
pub const THIS_BUILD: Clock = OPTIMISED;

/// The clock this build runs by: [`OPTIMISED`] where the build is optimised, with no debug
/// assertions, and [`UNOPTIMISED`] where it has them. The build chooses it and nothing
/// else does: Cargo's profile `release`, which `cargo kernel` builds the kernels by, and
/// `user`, the user programs', have none; `dev`, which `cargo kernel-dev` builds the kernels
/// by, and `user-dev`, the user programs' for it, have them. So a hart's kernel and the
/// observers' programs it enters, built for one build, take their time from one clock.
#[cfg(debug_assertions)]
pub const THIS_BUILD: Clock = UNOPTIMISED;

/// The last slice of a period, H3's repair: what a slice numbered past the last is.
const LAST: SliceFor = SliceFor::Repair(Hart::H3);

/// A count as a number of the counter's width. Total without a check, because a count is
/// as wide as the counter on the host and on the machine; where it were not, the two
/// arrays would differ in length and this would not build.
const fn wide(count: usize) -> u64 {
    u64::from_le_bytes(count.to_le_bytes())
}

/// A slice of a period: its number, from 0, and what it is for. Made only from a reading
/// of the counter, by [`at`] or a clock's `at`, or by walking a period's slices, so it is
/// always one of the period's slices, and its number and what it is for always agree.
///
/// ```compile_fail,E0451
/// let out = sos_clock::Slice { number: 2, is: sos_period::SliceFor::Out };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    /// Its number in its period.
    number: u64,
    /// What it is for, at that place among `period`'s slices.
    is: SliceFor,
}

impl Slice {
    /// The slice numbered `number`, which a clock's `at` holds to the last. It is what
    /// `period`'s slices give at that place; past the last, which no reading gives, the
    /// last's, H3's repair.
    fn numbered(number: u64) -> Slice {
        let is = (0..)
            .zip(slices())
            .find_map(|(k, is)| (k == number).then_some(is))
            .unwrap_or(LAST);
        Slice { number, is }
    }

    /// This slice's number in its period, from 0.
    pub const fn get(self) -> u64 {
        self.number
    }

    /// What this slice is for.
    pub const fn is(self) -> SliceFor {
        self.is
    }

    /// What `hart` runs in this slice, by `period`'s one function of the slice and the
    /// hart: an entry of its own, or nothing. The kernel and the observers' programs both
    /// take it from here.
    pub fn runs(self, hart: Hart) -> Runs {
        self.is.runs(hart)
    }

    /// Every slice of a period, in order from the first: for each place, the slice a
    /// reading at that place of any period gives. So the slices are walked without a
    /// reading made up to name each.
    pub fn every() -> impl Iterator<Item = Slice> {
        (0..SLICES).map(Slice::numbered)
    }
}

/// A reading of the counter: what a program's one read of the counter makes, and the one
/// thing the clock reckons a time from (`records/briefs/71`, decided 3). [`at`] and
/// [`start_after`] take it, and no bare number, so no time for the timer is reckoned from a
/// number made up. Its one maker is [`Reading::from_counter`], which the read of the counter
/// calls with what the counter gave:
///
/// ```compile_fail,E0423
/// let now = sos_clock::Reading(17);
/// ```
///
/// The maker is public, since the clock is a package of its own and two programs read the
/// counter, a hart's kernel and an observer, and the language lets a package hand a maker to
/// one file of another package by no structure. That a kernel's files call it in their one
/// read of the counter alone is held by the kernels' build, a rule of spellings.
///
/// It is laid as the counter's word alone, as the read gives it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading(u64);

impl Reading {
    /// The reading the counter gave, `count`: what a program's read of the counter makes,
    /// and the tests.
    pub const fn from_counter(count: u64) -> Reading {
        Reading(count)
    }

    /// The count the counter gave.
    pub const fn count(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Reading {
    /// The count, as a line or a test says it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.0)
    }
}

/// A reading of the counter at which an edge comes, as the clock reckons it: where a slice
/// ends, [`When::ends`]; where the period after a reading starts, [`start_after`]; or
/// never, [`EdgeAt::NEVER`]. It is what a hart's kernel sets its timer to, and nothing else
/// is (`records/briefs/65`, decided 5). Made only here, and only from a [`Reading`] or as
/// never, so a number made up, or a reading the kernel kept, is not one, and no bare number
/// reaches the timer:
///
/// ```compile_fail,E0423
/// let now = sos_clock::EdgeAt(17);
/// ```
///
/// It is laid as the counter's word alone, so the firmware's call is handed it in one
/// register, as it was handed the number.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeAt(u64);

impl EdgeAt {
    /// The edge that never comes, which every stop sets its hart's timer to (`harts.md`, "A
    /// hart that stops"): the counter's last reading, tens of thousands of years from
    /// reset at its rate. Made here, once.
    pub const NEVER: EdgeAt = EdgeAt(u64::MAX);

    /// The count of the counter the edge comes at.
    pub const fn count(self) -> u64 {
        self.0
    }
}

/// Where a reading of the counter is in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    /// The period: the reading divided by the period's length.
    pub period: Tick,
    /// The slice of the period the reading is in.
    pub slice: Slice,
    /// The reading at which that slice ends, which is where the next one starts. A slice
    /// that would end past the counter's last reading ends at it.
    pub ends: EdgeAt,
    /// The reading at which that slice's second half begins: the edge a hart that runs two
    /// entries in the slice's two halves sets its timer to in the first, where the second
    /// begins (`period`'s `Runs::Halves`; `records/briefs/135`). A reading before it is in
    /// the first half, by [`in_first_half`], and none from it is.
    pub middle: EdgeAt,
}

impl When {
    /// How many whole slices the counter passed from its reset to the start of this
    /// slice: its slices of every earlier period, and the slices of its own period before
    /// it. Two readings' difference in it is how many slices the clock went through from
    /// one slice's start to the other's. None overflows.
    pub fn slices_before(self) -> u64 {
        self.period
            .get()
            .saturating_mul(SLICES)
            .saturating_add(self.slice.number)
    }
}

/// How many counts `reading` is past the start of the slice it is in, by this build's
/// clock: how late a reading made at an edge was. It is less than that slice's length.
pub fn past_start(reading: Reading) -> u64 {
    THIS_BUILD.past_start(reading)
}

/// Whether `reading` lies in the first half of the slice it is in, by this build's clock:
/// where the send, which is not ended at its edge, may begin (`edge.md`, "A period, with
/// the edge").
pub fn in_first_half(reading: Reading) -> bool {
    THIS_BUILD.in_first_half(reading)
}

/// Where `reading` is in time, by this build's clock. Every reading has an answer, and none
/// overflows.
///
/// It takes a reading of the counter, which only a read of the counter makes, and no bare
/// number, so no time is reckoned from one (`records/briefs/71`, decided 3):
///
/// ```compile_fail,E0308
/// let long_past = sos_clock::at(17);
/// ```
pub fn at(reading: Reading) -> When {
    THIS_BUILD.at(reading)
}

/// The reading at which `period` starts, by this build's clock. A period that would start
/// past the counter's last reading starts at it.
pub fn start_of(period: Tick) -> u64 {
    THIS_BUILD.start_of(period)
}

/// The edge at which the period after the one `reading` is in starts, by this build's
/// clock: a hart's kernel, once begun, sets its timer to it, so the first period that runs
/// is the first whole one after boot ended, whatever that is. Boot has no deadline.
///
/// In the last period the counter has, whose next would start past its last reading, it
/// is that last reading, as [`start_of`] gives, and does not wrap to an earlier one. That
/// is safe: it is never before the reading, so no edge is brought forward into the period
/// boot ended in, and the one edge it can bring, at the counter's last reading, names that
/// last period. No period stops the kernel (`records/briefs/115`); at this counter's rate
/// that reading is tens of thousands of years from reset.
///
/// It takes a reading of the counter, and no bare number:
///
/// ```compile_fail,E0308
/// let first = sos_clock::start_after(0);
/// ```
pub fn start_after(reading: Reading) -> EdgeAt {
    THIS_BUILD.start_after(reading)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
