//! One period's entries, cut into pieces and run over any store: written once for the
//! simulator and the kernel. `protocol.md`, "One period"; `spaces.md`, "A piece runs in one
//! domain, to its end, and nothing is kept"; `design.md`, "How it is built and tested".
//!
//! - [`Entry`], [`schedule`] and [`ENTRIES`]: what a period runs, and in what order.
//! - [`SliceFor`], [`slices`] and [`SLICES`]: the slices of a period, and with
//!   [`SliceFor::runs`], the one function that says what each hart runs in each, the harts
//!   of a phase at once; [`Runs`], what that is.
//! - [`Piece`] and [`Domain`]: the pieces of an entry, where each runs, and with
//!   [`Piece::next`] the order an entry's pieces follow each other in.
//! - [`Period`]: a period that runs, never period 0, which every piece that takes a period
//!   takes.
//! - [`Store`], [`Seen`], [`Writing`] and [`Copying`]: what a piece needs of memory, which
//!   lends none: a word read once, a small thing copied out twice, there or not there, two
//!   pieces of code or page tables compared where they lie. Every write a piece makes is
//!   held to its one writer and its place's length in the store's layout before a store is
//!   reached, and is handed to the store with its bytes, as one thing; a copy from one
//!   place to another is handed with the two names, and the store copies where the bytes
//!   lie.
//! - [`run_piece`] and [`run_step`], giving back [`Ran`]: what the piece [`Did`] and its
//!   [`End`]; and [`run_entry`], an entry's pieces one after another, for a caller with no
//!   user mode.
//! - [`run_drain`], [`Drained`] and [`IN`]: H0's drain, which asks the store's way in,
//!   `Store::way_in`, once a period and writes the three input copies, and what it did.
//! - [`run_send`], [`Sent`], [`Rows`], [`Twice`], [`WayOut`] and [`OUT`]: H0's send, what it gives
//!   back to be sent, and the one order in which it is handed to a way out; [`TheEnd`],
//!   whether handing it out asks the end of the run, which only the send makes; [`Leaving`],
//!   the one thing more a send that asks the end hands out, last. The value's rows at their
//!   places on the screen, of which the send sends those `parts`' scan gives, are worked out
//!   inside the crate alone, `value`'s, of each side's copying-out in a [`Twice`], which
//!   gives them to nothing outside it.
//! - [`Looked`], [`Filled`], [`Stepped`], [`Copied`], [`Voted`], [`Recorded`] and
//!   [`Repaired`]: what each kind of piece did, as plain values.
//! - [`at_boot`] and [`BootName`]: what every name holds at boot, in the layout it is
//!   filled in.
//! - [`Fault`]: what stops a piece, from `period`'s side.
//! - [`may_enter`] and [`MayEnter`]: whether a user domain may be entered, its code and page
//!   table each equal to two or more of the references: the one rule a member's step 4 is
//!   entered by, asked in one place, for repair and for the kernel before every entry.
//! - [`begins`] and [`Begins`]: how a piece is begun, asked just before it by whatever runs
//!   an entry with no user mode: a piece of the kernel's own is run, and a user piece is
//!   entered only where [`may_enter`] says so of its owner, and otherwise ends its entry.
#![no_std]

mod boot;
mod carry;
#[cfg(test)]
mod clean;
#[cfg(test)]
mod cut;
mod did;
mod doing;
mod drain;
mod enter;
mod entry;
mod every;
mod fault;
mod held;
mod look;
#[cfg(test)]
mod missing;
mod now;
#[cfg(test)]
mod only;
mod piece;
#[cfg(test)]
mod pieces;
#[cfg(test)]
mod plain;
mod read;
mod record;
#[cfg(test)]
mod refused;
mod repair;
mod run;
mod send;
mod slices;
mod store;
#[cfg(test)]
mod taking;
mod there;
mod value;
mod vote;
mod wanted;
#[cfg(test)]
mod wide;
#[cfg(test)]
mod within;
mod writes;

pub use boot::{at_boot, BootName};
pub use did::{Copied, Did, Filled, Looked, Recorded, Repaired, Stepped, Voted};
pub use drain::{Drained, IN};

pub use enter::{begins, may_enter, Begins};
pub use entry::{schedule, Entry, ENTRIES};
pub use fault::Fault;
pub use now::Period;
pub use piece::{ObserverPiece, Piece};
pub use run::{run_drain, run_entry, run_observer, run_piece, run_send, run_step, End, Ran};
pub use send::{Leaving, ProgramRows, Rows, Sent, TheEnd, Twice, WayOut, OUT};
pub use slices::{slices, Runs, SliceFor, SLICES};
pub use sos_parts::domain::Domain;
pub use sos_rules::repair::MayEnter;
pub use store::{Copying, Seen, Store, Writing};

// A program's period, built for the host and the machine alike: the machine's system has a
// program (`records/briefs/133`, decided 1).
pub mod program;
