//! The stored things as pages, as the kernel and the user programs both reach them.
//! `spaces.md`, "Pages", "Addresses" and "A write that is cut part-way"; "Code and page
//! tables become real": a user piece reaches its stored things by the kernel's own code for
//! it, in a crate both use.
//!
//! - [`place`]: a place in a page, a name's or a page table's, and its address with
//!   translation off and on.
//! - [`apart`]: two places that share no byte, the only pair a memory is asked for.
//! - [`pages`]: the memory as the pages, which lends none: where a place lies, a word
//!   read once, a small thing copied out twice, comparisons where things lie, and the one
//!   way to write a place in it.
//! - [`store`]: `period`'s store over the pages.
//! - `fake`: memory laid out as the pages, for tests on the host: this crate's own, and,
//!   with the feature `fake`, which only a `[dev-dependencies]` entry turns on, other
//!   crates' tests. It is in no build for the machine.
//! - `logged`: memory laid out as the pages over `write`'s double of the machine, for this
//!   crate's tests alone: what `put`, the store and `period`'s pieces ask of the machine,
//!   where order is asked, and what a store between two copies of a thing makes of it.
//!
//! The crate holds no `unsafe` and lends no memory: every load and store of the pages is
//! `write`'s, through a [`Shared`] that whoever has the machine's memory makes for its view,
//! in its own crate, and that is re-exported here so that a user program names it without
//! depending on `write`.
#![no_std]

pub mod apart;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
#[cfg(test)]
mod logged;
pub mod pages;
pub mod place;
pub mod store;

pub use sos_write::Shared;
