//! An input copy: a stored thing, and which of the three it is. `edge.md`, "Input": "a
//! count, sixteen bytes, and last the period it was written in. A count above sixteen, or a
//! byte past the count that is not zero, is no input copy. There are three, each in a page
//! of its own in block 1, and their one writer is H0's kernel, in the in slice."
//!
//! [`InputCopy`] holds only a copy that is one: its count is a [`Count`], which has no
//! value above [`TYPED`], and [`InputCopy::new`] writes zeros past the count itself, so no
//! value of the type has a byte there that is not zero. Its bytes, [`InputCopy::encode`],
//! are a fixed length, [`INPUT_LEN`]: the count as a word, the sixteen bytes, and last the
//! period as a word, so a copy's one write stores its period last, in a store of its own.
//! [`InputCopy::decode`] is total and gives a copy or nothing. The count is a whole word,
//! and not one byte, so that every field begins on a word and the period is the last word
//! alone: a write cut part-way leaves the period of the copy before, whole.
//!
//! [`CopyId`] names the three, in the order the drain writes them. [`DEVICE`] is the
//! device's hart, the one writer of the three, said once: H0, which drains them in the in
//! slice and sends rows in the out slice (`edge.md`, "The device, and its hart").

use core::iter::Take;
use core::slice::Iter;
use sos_types::{Hart, Tick, TICK_LEN};

/// The hart that holds the device: its kernel alone drains input and sends rows. H0.
pub const DEVICE: Hart = Hart::H0;

/// How many bytes a copy holds at most, and how many a drain asks for: sixteen.
pub const TYPED: usize = 16;

/// How many bytes a copy's count takes: one word.
pub const COUNT_LEN: usize = 8;

/// How many bytes a copy's byte form has: its count, its sixteen bytes, and its period.
pub const INPUT_LEN: usize = COUNT_LEN + TYPED + TICK_LEN;

/// How many input copies there are.
pub const COPIES: usize = 3;

/// How many bytes a copy holds: from none to [`TYPED`], and no more. There is no value above
/// it, so a copy with a count past its bytes cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Count(u8);

impl Count {
    /// A count of none.
    pub const ZERO: Count = Count(0);

    /// A count of `count` bytes, or `None` above [`TYPED`].
    pub fn new(count: usize) -> Option<Count> {
        if count > TYPED {
            return None;
        }
        u8::try_from(count).ok().map(Count)
    }

    /// How many bytes it counts.
    pub fn get(self) -> usize {
        usize::from(self.0)
    }

    /// Every count, from none to [`TYPED`], in order.
    pub fn all() -> impl Iterator<Item = Count> {
        (0..=TYPED).filter_map(Count::new)
    }

    /// The count a copy's first word says, or `None` above [`TYPED`].
    fn of_word(word: u64) -> Option<Count> {
        Count::new(usize::try_from(word).ok()?)
    }

    /// The count as a copy's first word.
    fn word(self) -> u64 {
        u64::from(self.0)
    }
}

/// The key that ends the run: one byte, 04, said once here (`edge.md`, "What is not settled",
/// "Which key ends the run"; `records/briefs/105`, decided 2). The kernel's part records only
/// that it was typed.
pub const END_KEY: u8 = 0x04;

/// A period's input: how many bytes a drain was answered, from none to sixteen, and those
/// bytes, with zeros past the count. Every value of it is one: [`Input::new`] writes the
/// zeros itself. It is what a copy holds but its period, and what the step of the kernel's
/// part takes (`edge.md`, "Taking it").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    count: Count,
    bytes: [u8; TYPED],
}

impl Input {
    /// Nothing typed: count zero, and zeros.
    pub const NONE: Input = Input {
        count: Count::ZERO,
        bytes: [0; TYPED],
    };

    /// The input of the first `count` bytes of `typed`, with zeros past the count whatever
    /// `typed` holds there: the drain's zeros past what it was answered, written once, here.
    pub fn new(count: Count, typed: &[u8; TYPED]) -> Input {
        let mut bytes = [0; TYPED];
        for (to, from) in bytes.iter_mut().zip(typed).take(count.get()) {
            *to = *from;
        }
        Input { count, bytes }
    }

    /// The input of `typed`, or `None` where it is more than sixteen bytes.
    pub fn of(typed: &[u8]) -> Option<Input> {
        let count = Count::new(typed.len())?;
        let mut bytes = [0; TYPED];
        for (to, from) in bytes.iter_mut().zip(typed) {
            *to = *from;
        }
        Some(Input::new(count, &bytes))
    }

    /// How many bytes it holds.
    pub const fn count(&self) -> Count {
        self.count
    }

    /// Its sixteen bytes: those it holds, and zeros past them.
    pub const fn bytes(&self) -> &[u8; TYPED] {
        &self.bytes
    }

    /// The bytes it holds, in order: the first [`Input::count`] of its sixteen, taken one by
    /// one from the front, so as many as the count says and never more than sixteen. No run
    /// of them is cut, so none can be short and nothing stands in for one
    /// (`records/briefs/108-handback.md`, part 6; `records/briefs/120`, item 5). Its length
    /// is the count's.
    pub fn typed(&self) -> Take<Iter<'_, u8>> {
        self.bytes.iter().take(self.count.get())
    }
}

/// An input copy: a period's input, how many bytes were typed and those bytes with zeros past
/// them, and the period it was written in. Every value of it is a copy that is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputCopy {
    input: Input,
    period: Tick,
}

impl InputCopy {
    /// What boot fills each copy with: count zero, zeros, and period 0.
    pub const BOOT: InputCopy = InputCopy {
        input: Input::NONE,
        period: Tick::BOOT,
    };

    /// The copy of the first `count` bytes of `typed`, written in `period`, with zeros past
    /// the count whatever `typed` holds there, as [`Input::new`] writes them.
    pub fn new(count: Count, typed: &[u8; TYPED], period: Tick) -> InputCopy {
        InputCopy {
            input: Input::new(count, typed),
            period,
        }
    }

    /// The input it holds: its count and its bytes.
    pub const fn input(&self) -> Input {
        self.input
    }

    /// How many bytes it holds.
    pub const fn count(&self) -> Count {
        self.input.count
    }

    /// Its sixteen bytes: those it holds, and zeros past them.
    pub const fn bytes(&self) -> &[u8; TYPED] {
        &self.input.bytes
    }

    /// The bytes it holds, the first [`InputCopy::count`] of its sixteen, as
    /// [`Input::typed`] takes them.
    pub fn typed(&self) -> Take<Iter<'_, u8>> {
        self.input.typed()
    }

    /// The period it was written in.
    pub const fn period(&self) -> Tick {
        self.period
    }

    /// Its byte form: the count as a word, little-endian, then the sixteen bytes, then the
    /// period, as `Tick` writes it, last.
    pub fn encode(&self) -> [u8; INPUT_LEN] {
        let [c0, c1, c2, c3, c4, c5, c6, c7] = self.input.count.word().to_le_bytes();
        let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] =
            self.input.bytes;
        let [p0, p1, p2, p3, p4, p5, p6, p7] = self.period.encode();
        [
            c0, c1, c2, c3, c4, c5, c6, c7, b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12,
            b13, b14, b15, p0, p1, p2, p3, p4, p5, p6, p7,
        ]
    }

    /// The copy these bytes are, or `None`: a count above sixteen, or a byte past the count
    /// that is not zero, is no copy. Total: every run of [`INPUT_LEN`] bytes gives a copy
    /// or nothing.
    pub fn decode(bytes: &[u8; INPUT_LEN]) -> Option<InputCopy> {
        let [c0, c1, c2, c3, c4, c5, c6, c7, b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, p0, p1, p2, p3, p4, p5, p6, p7] =
            *bytes;
        let count = Count::of_word(u64::from_le_bytes([c0, c1, c2, c3, c4, c5, c6, c7]))?;
        let held = [
            b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15,
        ];
        let period = Tick::decode(&[p0, p1, p2, p3, p4, p5, p6, p7]);
        let copy = InputCopy::new(count, &held, period);
        // The copy keeps the bytes up to the count and zeros past it: bytes that differ
        // from it held a byte past the count that was not zero, and are no copy.
        (copy.input.bytes == held).then_some(copy)
    }
}

/// Which of the three input copies: the first, the second, and the third, which the drain
/// writes last and reads first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyId {
    /// The first copy the drain writes.
    First,
    /// The second.
    Second,
    /// The third: the last the drain writes, and the one it reads to know whether it was
    /// made in this period.
    Third,
}

impl CopyId {
    /// The three, in the order the drain writes them, which is index order.
    pub const ALL: [CopyId; COPIES] = [CopyId::First, CopyId::Second, CopyId::Third];

    /// The last copy the drain writes, which it reads first.
    pub const LAST: CopyId = CopyId::Third;

    /// Its place in [`CopyId::ALL`].
    pub const fn index(self) -> usize {
        match self {
            CopyId::First => 0,
            CopyId::Second => 1,
            CopyId::Third => 2,
        }
    }

    /// The copy at this place in [`CopyId::ALL`], or `None` past its end.
    pub fn from_index(index: usize) -> Option<CopyId> {
        CopyId::ALL.get(index).copied()
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
