//! Memory the host owns, for the tests on the host: built only for tests, through the
//! feature `host`, which only a `[dev-dependencies]` entry turns on. No build for the
//! machine has it.
//!
//! A test's double of the pages keeps them as atomic words, so that `Shared` reaches them as
//! it reaches the machine's. Where the test holds the only reference to those words, it may
//! read them all as plain words at once, which is what the language's own `get_mut` of one
//! atomic gives for one word: so a test compares two whole memories in one comparison.

use core::sync::atomic::AtomicU64;

/// `words` as plain words, which the caller holds the only reference to.
pub fn words_mut(words: &mut [AtomicU64]) -> &mut [u64] {
    let length = words.len();
    let first = words.as_mut_ptr().cast::<u64>();
    // SAFETY: an `AtomicU64` has the same size, alignment and bytes as a `u64`, as the
    // language says of it, so `length` of them are `length` words at `first`. The borrow of
    // `words` is exclusive and lasts as long as the slice made, so no other reference, atomic
    // or not, reaches those words while it lives, on any thread.
    unsafe { core::slice::from_raw_parts_mut(first, length) }
}
