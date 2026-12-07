//! The number of an image: one function of its bytes, in order, and their count, which boot's
//! build works out from the file it lays and boot works out again from the machine's memory
//! (`records/briefs/69`, decided 3 and 4).
//!
//! [`of`] reads the bytes once, in one pass, eight at a time as a word, low byte first, and
//! takes each word into the number by one step: the word put in by exclusive or, then the
//! number multiplied by an odd constant and turned by a fixed rotation. The bytes left past
//! the last whole word, if any, are one word more, with zeros after them; and last the count
//! of the bytes is taken in by the same step.
//!
//! **Why one changed byte always changes it.** For a fixed word, a step is a one-to-one
//! map of the number: exclusive or with a fixed word, a product with an odd number modulo
//! 2^64, which has an inverse, and a rotation are each one-to-one. And for a fixed number a
//! step is one-to-one in the word: the word is put in by exclusive or before the two maps
//! that are one-to-one. A byte changed changes exactly one word, the one it lies in, and not
//! the count. So the number after that word differs, by the second; and every step after
//! takes the same word as before and is one-to-one, by the first, so the difference is kept
//! to the end. The same holds of any change that lies inside one word of eight bytes.
//!
//! **What it does not do.** It is no defence against a change chosen to keep the number:
//! anyone who knows the function can change two words so that the second puts back what the
//! first changed, and the number is the same. It holds that the bytes boot finds are those
//! the build laid unless someone chose otherwise, and nothing more.
//!
//! It is total: every sum and product wraps, it reads no byte twice and no byte outside what
//! it is handed, and it has no loop but the one over the words.

/// Where the number begins, before any word: a fixed odd constant, so that a run of zeros
/// is not a fixed point.
const SEED: u64 = 0xCBF2_9CE4_8422_2325;

/// What each step multiplies the number by: odd, so the product is one-to-one modulo 2^64.
const TIMES: u64 = 0x9E37_79B9_7F4A_7C15;

/// How far each step turns the number, so that the high bits a product makes reach the low
/// ones at the next step.
const TURN: u32 = 31;

/// How many bytes a word is.
const WORD: usize = 8;

/// One step: `word` taken into `number`.
const fn step(number: u64, word: u64) -> u64 {
    (number ^ word).wrapping_mul(TIMES).rotate_left(TURN)
}

/// The number of `bytes`: every byte, in order, and how many there are, in one pass.
pub fn of(bytes: &[u8]) -> u64 {
    let (words, tail) = bytes.as_chunks::<WORD>();
    let mut number = SEED;
    for word in words {
        number = step(number, u64::from_le_bytes(*word));
    }
    if !tail.is_empty() {
        let mut last = [0; WORD];
        for (into, byte) in last.iter_mut().zip(tail) {
            *into = *byte;
        }
        number = step(number, u64::from_le_bytes(last));
    }
    // The count, which fits a word on every machine this is built for; a count past it, which
    // no image has, is taken as the greatest.
    step(number, u64::try_from(bytes.len()).unwrap_or(u64::MAX))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
