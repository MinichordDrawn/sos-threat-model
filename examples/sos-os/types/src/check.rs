//! Checks shared by the tests of the other modules. Built only for tests.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use crate::{Round, Tick};
use core::fmt::Debug;

/// An enum's `ALL` holds `count` values, in the order of their indexes, with no repeats,
/// and `from_index` is the inverse of `index` and refuses every index past the end.
pub fn small_enum<T: Copy + PartialEq + Debug>(
    all: &[T],
    count: usize,
    index: fn(T) -> usize,
    from_index: fn(usize) -> Option<T>,
) {
    assert_eq!(all.len(), count);
    for (i, value) in all.iter().enumerate() {
        assert_eq!(index(*value), i, "{value:?} is out of order");
        assert_eq!(from_index(i), Some(*value));
        for other in &all[i + 1..] {
            assert_ne!(value, other, "{value:?} is repeated");
        }
    }
    for past in count..count + 300 {
        assert_eq!(from_index(past), None);
    }
    assert_eq!(from_index(usize::MAX), None);
}

/// An enum's `pick` gives the element at each value's index, and its `pick_mut` the same
/// element to write, touching no other.
pub fn picks<T: Copy + Debug, const N: usize>(
    all: &[T; N],
    index: fn(T) -> usize,
    pick: for<'a> fn(T, &'a [usize; N]) -> &'a usize,
    pick_mut: for<'a> fn(T, &'a mut [usize; N]) -> &'a mut usize,
) {
    let indexes: [usize; N] = core::array::from_fn(|i| i);
    for value in all {
        assert_eq!(*pick(*value, &indexes), index(*value), "{value:?}");
    }
    let mut written = [0; N];
    for (count, value) in all.iter().enumerate() {
        *pick_mut(*value, &mut written) = index(*value) + 1;
        assert_eq!(written[index(*value)], index(*value) + 1, "{value:?}");
        assert_eq!(written.iter().filter(|w| **w != 0).count(), count + 1);
    }
}

/// A byte form has one form for each value. For every value given: it decodes back to
/// itself, and every change of one byte of its form, to each of the 255 other values that
/// byte can take, decodes to `None` or to a different value whose form is exactly the
/// changed bytes. Then the same last check for many bytes made up at random.
pub fn byte_form<T: PartialEq + Debug, const N: usize>(
    values: &[T],
    encode: fn(&T) -> [u8; N],
    decode: fn(&[u8; N]) -> Option<T>,
) {
    assert!(!values.is_empty());
    for value in values {
        let bytes = encode(value);
        assert_eq!(decode(&bytes).as_ref(), Some(value), "{bytes:02x?}");
        for at in 0..N {
            for change in 1..=255_u8 {
                let mut changed = bytes;
                changed[at] ^= change;
                if let Some(other) = decode(&changed) {
                    assert_ne!(&other, value, "{changed:02x?}");
                    assert_eq!(encode(&other), changed, "{other:?}");
                }
            }
        }
    }
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..10_000 {
        let mut bytes = [0; N];
        for byte in &mut bytes {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = state.to_le_bytes()[0];
        }
        if let Some(value) = decode(&bytes) {
            assert_eq!(encode(&value), bytes, "{value:?}");
        }
    }
}

/// Periods for the tests of a write cut part-way: period 0, which every answer and vote
/// holds at boot, and on each side of every carry from one byte into the next.
pub const PERIODS_ACROSS_CARRIES: [Tick; 18] = [
    Tick::BOOT,
    Tick::new(1),
    Tick::new(2),
    Tick::new(0xFF),
    Tick::new(0x100),
    Tick::new(0xFFFF),
    Tick::new(0x1_0000),
    Tick::new(0xFF_FFFF),
    Tick::new(0x100_0000),
    Tick::new(0xFFFF_FFFF),
    Tick::new(0x1_0000_0000),
    Tick::new(0xFF_FFFF_FFFF),
    Tick::new(0x100_0000_0000),
    Tick::new(0xFFFF_FFFF_FFFF),
    Tick::new(0x1_0000_0000_0000),
    Tick::new(0xFF_FFFF_FFFF_FFFF),
    Tick::new(0x100_0000_0000_0000),
    Tick::new(u64::MAX),
];

/// A write cut part-way makes a value of the new period only when it is whole.
/// `spaces.md`, "A write that is cut part-way".
///
/// For every old form and every value made in a later period, and for every length of
/// prefix from none to all, the bytes that are the new value's form up to that length and
/// the old form after it either do not decode, or decode to a value of a period other than
/// the new value's, or are the new value whole. Nor do they ever decode to a period above
/// the new value's, which a later period would then equal: that is what the period's
/// low byte first is for. The old forms are each value's, and all zero bytes, which is
/// what an answer or a vote holds at boot, in period 0.
pub fn cut_writes<T: PartialEq + Debug, const N: usize>(
    values: &[T],
    encode: fn(&T) -> [u8; N],
    decode: fn(&[u8; N]) -> Option<T>,
    period: fn(&T) -> Tick,
) {
    let olds = values
        .iter()
        .map(|old| (period(old), encode(old)))
        .chain([(Tick::BOOT, [0; N])]);
    let mut tried = 0_usize;
    for (old_period, old) in olds {
        for new in values
            .iter()
            .filter(|new| old_period.get() < period(new).get())
        {
            let whole = encode(new);
            for cut in 0..=N {
                let bytes = cut_at(old, whole, cut);
                if let Some(read) = decode(&bytes) {
                    assert!(
                        period(&read).get() <= period(new).get(),
                        "{old:02x?} cut at {cut} by {whole:02x?} is of a later period"
                    );
                    if period(&read) == period(new) {
                        assert_eq!(&read, new, "{old:02x?} cut at {cut} by {whole:02x?}");
                    }
                }
                tried += 1;
            }
        }
    }
    assert!(tried > 0, "no old form was below a new one");
}

/// What a write of `new` over `old`, cut after its first `cut` bytes, leaves: the new form
/// up to that length and the old form after it. The one routine stores in rising order of
/// address, so this is every cut it can make, a byte at a time.
pub fn cut_at<const N: usize>(old: [u8; N], new: [u8; N], cut: usize) -> [u8; N] {
    let mut bytes = old;
    bytes[..cut].copy_from_slice(&new[..cut]);
    bytes
}

/// What a value written again in its own period, over another of that period, is when the
/// write is cut part-way. `spaces.md`, "A write that is cut part-way": "a mix of two whole
/// values under this period: it is not clear for the round, or it is one of the two".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// The bytes do not decode.
    NotAValue,
    /// The old value or the new, whole.
    OneOfTheTwo,
    /// Clear, or a yes, for a round that neither value names.
    ClearForAnotherRound,
    /// Not clear, and neither value: a finding that neither is.
    NotClear,
}

/// The kind of mix `read` is, the bytes of `new` written over `old` and cut, where
/// `clear_for` gives the round a value is clear for, or a yes for, or `None`. `None` if it
/// is none of the four: clear for a round one of the two names, and not that value.
pub fn mix_of<T: PartialEq>(
    old: &T,
    new: &T,
    read: Option<T>,
    clear_for: fn(&T) -> Option<Round>,
) -> Option<Mix> {
    let Some(read) = read else {
        return Some(Mix::NotAValue);
    };
    if read == *old || read == *new {
        return Some(Mix::OneOfTheTwo);
    }
    match clear_for(&read) {
        None => Some(Mix::NotClear),
        Some(round) => {
            let named = [clear_for(old), clear_for(new)].contains(&Some(round));
            (!named).then_some(Mix::ClearForAnotherRound)
        }
    }
}

/// How many cuts of each kind of [`Mix`] a run of [`rewrites`] met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mixes {
    /// Of [`Mix::NotAValue`].
    pub not_a_value: usize,
    /// Of [`Mix::OneOfTheTwo`].
    pub one_of_the_two: usize,
    /// Of [`Mix::ClearForAnotherRound`].
    pub clear_for_another_round: usize,
    /// Of [`Mix::NotClear`].
    pub not_clear: usize,
}

impl Mixes {
    /// One more cut of the kind `mix`.
    fn count(&mut self, mix: Mix) {
        let count = match mix {
            Mix::NotAValue => &mut self.not_a_value,
            Mix::OneOfTheTwo => &mut self.one_of_the_two,
            Mix::ClearForAnotherRound => &mut self.clear_for_another_round,
            Mix::NotClear => &mut self.not_clear,
        };
        *count += 1;
    }
}

/// A write cut part-way over a value of its own period. For every pair of values of one
/// period, the new one written over the old, and every length of prefix from none to all,
/// the bytes are one of the kinds of [`Mix`]: they do not decode, or are one of the two
/// whole values, or are clear (or a yes) for a round that neither names, or are not clear
/// and neither value. Gives how many of each kind it met.
pub fn rewrites<T: PartialEq + Debug, const N: usize>(
    values: &[T],
    encode: fn(&T) -> [u8; N],
    decode: fn(&[u8; N]) -> Option<T>,
    period: fn(&T) -> Tick,
    clear_for: fn(&T) -> Option<Round>,
) -> Mixes {
    let mut met = Mixes::default();
    for old in values {
        for new in values.iter().filter(|new| period(new) == period(old)) {
            for cut in 0..=N {
                let bytes = cut_at(encode(old), encode(new), cut);
                let mix = mix_of(old, new, decode(&bytes), clear_for);
                assert!(
                    mix.is_some(),
                    "{old:?} cut at {cut} by {new:?}: {bytes:02x?}"
                );
                met.count(mix.unwrap());
            }
        }
    }
    assert_ne!(met, Mixes::default(), "no pair of one period");
    met
}

/// What the three fills decode to: all zero, all `0xFF`, and the pattern.
pub fn fills<T: PartialEq + Debug, const N: usize>(
    decode: fn(&[u8; N]) -> Option<T>,
    zero: Option<T>,
    ones: Option<T>,
    pattern: Option<T>,
) {
    assert_eq!(decode(&[0; N]), zero, "all zero");
    assert_eq!(decode(&[0xFF; N]), ones, "all 0xFF");
    assert_eq!(decode(&[crate::PATTERN; N]), pattern, "the pattern");
}
