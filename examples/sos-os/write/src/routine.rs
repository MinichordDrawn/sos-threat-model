//! The routines, written once over any [`Machine`]: the one write, and its case of one word,
//! a word read once, a copy out made twice, a comparison where two things lie or with bytes
//! the reader owns, and a copy where both lie. `spaces.md`, "A write that is cut
//! part-way"; `harts.md`, "No reference into the pages" and "Order is asked of the machine,
//! of the writer and of the reader".
//!
//! Each is handed places [`Shared`] has checked: inside the pages, on a word, and of the
//! lengths they must be. A place is cut the same way by every routine: its whole words
//! first, each as a word, then the bytes past its last whole word, each as a byte. So
//! every byte of a thing is loaded and stored at one width by every routine. Each is
//! inlined, and walks a place by offsets, so that the unoptimised build compares a large
//! thing in its slice too.
//!
//! [`Shared`]: crate::Shared

use crate::machine::Machine;
use crate::WORD;

/// What is written: a small thing, any named thing that is not a real thing or a reference
/// of one, or a large thing, a real thing, a reference of one, or a page of a page table.
/// It says where the write asks the machine for the order of its stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    /// A small thing: its stores are seen in the order made, so the routine asks for order
    /// after every one of them.
    Small,
    /// A large thing: nothing that reads one rests on the order of its words, so the routine
    /// asks for order once, when the thing is whole.
    Large,
}

/// What a copy out made twice came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Seen {
    /// The two copies agree, word for word: the reader's bytes hold what memory held at
    /// the instant the first copy ended.
    There,
    /// The two copies differ: the thing is not there, and the reader's bytes are no thing.
    NotThere,
}

/// Where a place's whole words end: its length, less the bytes past its last whole word.
#[inline(always)]
const fn words_end(length: usize) -> usize {
    length.saturating_sub(length % WORD)
}

/// Stores `bytes` at the place that begins at `at`, which is their length: a word at a time
/// while a whole word is left, then a byte at a time, in rising order of address. A small
/// thing asks for order after every store, a large one once, when it is whole.
#[inline(always)]
pub(crate) fn write(machine: &impl Machine, at: usize, bytes: &[u8], thing: Thing) {
    let (words, tail) = bytes.as_chunks::<WORD>();
    let mut to = at;
    for word in words {
        machine.store(to, u64::from_ne_bytes(*word));
        if thing == Thing::Small {
            machine.order();
        }
        to = to.wrapping_add(WORD);
    }
    for byte in tail {
        machine.store_byte(to, *byte);
        if thing == Thing::Small {
            machine.order();
        }
        to = to.wrapping_add(1);
    }
    if thing == Thing::Large {
        machine.order();
    }
}

/// Stores the word `word` at `at`, whole, and asks for order after it: the one write of a
/// thing of one word, which is the same for a small thing and a large one.
#[inline(always)]
pub(crate) fn write_word(machine: &impl Machine, at: usize, word: [u8; WORD]) {
    machine.store(at, u64::from_ne_bytes(word));
    machine.order();
}

/// Copies the place at `from` of `source` to the place at `to` of `target`, `length` bytes
/// each, both large and apart: a word loaded and then stored at a time, then the bytes past
/// the last whole word the same way, in rising order of address, and order asked once, when
/// the copy is whole. Nothing holds the thing between: one word at a time is in a register.
/// The two may be one memory or two, as the place's block and the reference's are.
#[inline(always)]
pub(crate) fn copy<M: Machine>(source: &M, from: usize, target: &M, to: usize, length: usize) {
    let end = words_end(length);
    let mut at = 0;
    while at < end {
        let word = source.load(from.wrapping_add(at));
        target.store(to.wrapping_add(at), word);
        at = at.wrapping_add(WORD);
    }
    while at < length {
        let byte = source.load_byte(from.wrapping_add(at));
        target.store_byte(to.wrapping_add(at), byte);
        at = at.wrapping_add(1);
    }
    target.order();
}

/// The word at `at`, loaded once, as bytes in memory's order.
#[inline(always)]
pub(crate) fn word(machine: &impl Machine, at: usize) -> [u8; WORD] {
    machine.load(at).to_ne_bytes()
}

/// Copies the small thing at `at` out into `into`, its length, once: its whole words, then
/// the bytes past its last.
#[inline(always)]
fn copy_out(machine: &impl Machine, at: usize, into: &mut [u8]) {
    let (words, tail) = into.as_chunks_mut::<WORD>();
    let mut from = at;
    for word in words {
        *word = machine.load(from).to_ne_bytes();
        from = from.wrapping_add(WORD);
    }
    for byte in tail {
        *byte = machine.load_byte(from);
        from = from.wrapping_add(1);
    }
}

/// Whether the small thing at `at` is, word for word, `held`: a second copy, each of its
/// loads made and compared with the first copy's. Every load is made, whatever the first
/// ones gave, so a copy is always the same loads.
#[inline(always)]
fn agrees(machine: &impl Machine, at: usize, held: &[u8]) -> bool {
    let (words, tail) = held.as_chunks::<WORD>();
    let mut from = at;
    let mut agree = true;
    for word in words {
        agree &= machine.load(from) == u64::from_ne_bytes(*word);
        from = from.wrapping_add(WORD);
    }
    for byte in tail {
        agree &= machine.load_byte(from) == *byte;
        from = from.wrapping_add(1);
    }
    agree
}

/// Copies the small thing at `at`, of more than one word or less, out into `into` twice:
/// the first copy into `into`, then, with the machine asked for order between them, the
/// second, begun after the first has ended, compared word for word with the first. Two that
/// agree are what memory held when the first ended; two that differ are a thing not there.
#[inline(always)]
pub(crate) fn twice(machine: &impl Machine, at: usize, into: &mut [u8]) -> Seen {
    copy_out(machine, at, into);
    machine.order();
    if agrees(machine, at, into) {
        Seen::There
    } else {
        Seen::NotThere
    }
}

/// Whether the place at `a` of `one` and the place at `b` of `other`, `length` bytes each,
/// are equal, compared where they lie: a word of each at a time, then a byte of each, in
/// rising order of address, to the first that differs. The two may be one memory or two.
#[inline(always)]
pub(crate) fn equal<M: Machine>(one: &M, a: usize, other: &M, b: usize, length: usize) -> bool {
    let end = words_end(length);
    let mut at = 0;
    while at < end {
        if one.load(a.wrapping_add(at)) != other.load(b.wrapping_add(at)) {
            return false;
        }
        at = at.wrapping_add(WORD);
    }
    while at < length {
        if one.load_byte(a.wrapping_add(at)) != other.load_byte(b.wrapping_add(at)) {
            return false;
        }
        at = at.wrapping_add(1);
    }
    true
}

/// Whether the place at `at`, the length of `bytes`, equals `bytes`, which the reader owns:
/// a word at a time, then a byte, in rising order of address, to the first that differs.
#[inline(always)]
pub(crate) fn equal_to(machine: &impl Machine, at: usize, bytes: &[u8]) -> bool {
    let (words, tail) = bytes.as_chunks::<WORD>();
    let mut from = at;
    for word in words {
        if machine.load(from) != u64::from_ne_bytes(*word) {
            return false;
        }
        from = from.wrapping_add(WORD);
    }
    for byte in tail {
        if machine.load_byte(from) != *byte {
            return false;
        }
        from = from.wrapping_add(1);
    }
    true
}

/// Whether the large thing at `at` begins with `start`, no longer than a word, which the
/// reader owns: its first word loaded once, as every routine loads it, and its first bytes
/// compared.
#[inline(always)]
pub(crate) fn starts_with(machine: &impl Machine, at: usize, start: &[u8]) -> bool {
    let first = machine.load(at).to_ne_bytes();
    first.get(..start.len()) == Some(start)
}
