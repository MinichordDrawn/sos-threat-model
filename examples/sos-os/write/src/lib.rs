//! Every load and every store of the pages: the one write routine, and the routines that
//! copy out, compare and copy, over memory that another hart or program may change under
//! them. `spaces.md`, "A write that is cut part-way", its first rule; `harts.md`, "No
//! reference into the pages"; `design.md`, "How it is built and tested", the table of
//! crates.
//!
//! - [`shared`]: [`Shared`], one stretch of the pages of one view, made wherever its maker
//!   needs the pages and checking every place it is asked for. It is the only way in, and
//!   it hands out no reference into the pages: a reader is handed a copy or an answer, a
//!   writer hands it bytes and a place.
//! - [`Thing`]: whether what is written is a small thing or a large one, which says where
//!   the routine asks the machine for the order of its stores.
//! - [`Seen`]: what two copies of a small thing came to: there, or not there.
//! - `routine`: the routines themselves, written once over any machine.
//! - `machine`: the machine's own loads, stores and requests for order, the crate's only
//!   `unsafe` built for the machine.
//! - `way`: which machine a `Shared` reaches its pages by: in a build for the machine, the
//!   machine's own and no other.
//! - `double`: for the tests on the host alone, with the feature `host`: the tests' double
//!   of the machine, which keeps every load, store and request for order and lets another
//!   writer's stores land between any two.
//! - `host`: for the tests on the host alone, with the feature `host`: a test's own atomic
//!   words read as plain words where it holds the only reference to them.
//!
//! Every load and store of the pages is of a word that may change under it: the machine's
//! atomic word for whole words, and its atomic byte for the bytes past a thing's last
//! whole word. A racing load of one word gives the old word or the new, whole. A write
//! stores a place a word at a time while a whole word of it is left, and then what is left
//! a byte at a time, in rising order of address, so a write that a trap cuts leaves the
//! first so many words or bytes new and the rest old.
//!
//! Every name begins on a word in its page (`spaces.md`, "Pages"), so a place that does not
//! begin on a word is not a place of the table: it is refused, and nothing is loaded or
//! stored. So are bytes that are not the place's length, and a place that is not inside
//! the pages. A refused write makes no store at all, so it never leaves a place part new.
#![no_std]

#[cfg(any(test, feature = "host"))]
pub mod double;
#[cfg(any(test, feature = "host"))]
pub mod host;
mod machine;
mod routine;
pub mod shared;
mod way;

pub use routine::{Seen, Thing};
pub use shared::Shared;

/// How many bytes a word has: the width of the machine's widest load and store, and what
/// a place begins on.
pub const WORD: usize = core::mem::size_of::<u64>();

/// Why a load, a store, a comparison or a copy was refused. A refused write stores nothing,
/// and a refused read loads nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The place does not begin on a word.
    NotOnAWord,
    /// The bytes are not the place's length, or two places of a comparison or a copy are
    /// not one length.
    NotItsLength,
    /// The place is not inside the pages.
    Outside,
    /// A copy out made twice of a thing of one word, which is read once.
    OneWord,
    /// A comparison or a copy whose two places share a byte, a place with itself among
    /// them.
    Meet,
    /// A place of the other kind than the routine is for: a large thing asked to be copied
    /// out twice, a small thing asked to be compared where it lies, or a copy from one kind
    /// to the other. `Shared` does not know a place's kind; whoever does says it with this.
    NotItsKind,
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
