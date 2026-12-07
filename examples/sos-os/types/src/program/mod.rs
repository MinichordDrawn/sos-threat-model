//! A program's things, of its own scope. `programs.md`, "A program", "The bare ring" and
//! "Everything stored for a program".
//!
//! A program's round, a label of its slot, its verdicts and findings, its ring's answers,
//! the OS members' answer about it and a vote for it are types of their own, so none can be
//! handed where the kernel's is taken. Each has the byte length of the kernel's of its kind,
//! and a tag of its own, four bits from every tag of either scope that can stand in the
//! same place. A program has five pieces, its step and its four observers, each a piece of
//! code and a page table: ten fixed things, named by [`FixedId`].
//!
//! The rules for a program, its looks, its gate and its vote, are in `rules`; where a
//! program's things lie, in `parts`.

mod answer;
mod bytes;
mod finding;
mod label;
mod round;
mod vote;

pub use answer::{About, First, Second, Verdict};
pub use finding::{Finding, FixedId, FIXED, PIECES};
pub use label::Label;
pub use round::Round;
pub use vote::{Say, Vote};

#[cfg(test)]
pub(crate) use {
    answer::{ABOUT, FIRST, SECOND},
    label::LABEL,
    vote::VOTE,
};

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
