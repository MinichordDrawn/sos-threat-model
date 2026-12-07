//! What stops a piece short of its end, from `period`'s own side. `protocol.md`, "One
//! period": an entry that ends early has made the first so many of its writes. Bytes that
//! cannot be read as their place says, a view that cannot be made, a write by anyone but
//! its place's one writer, bytes not of its place's length, or a way in that answered more
//! than it was asked. The piece makes no further write. Nothing here is a finding: findings
//! are the rules' and go into answers.

//!
//! A store may stop a piece for reasons of its own as well. Its [`Store::Stop`] holds
//! those, and every fault here becomes one of its stops.
//!
//! [`Store::Stop`]: crate::Store::Stop

use sos_parts::map::{Name, Writer};
use sos_types::PartId;

/// Why a piece made no further write, as `period` finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Bytes whose length is not their place's: what a store gave for a read, or what a
    /// write was handed. The map of `parts` gives neither.
    WrongLength {
        /// The place.
        name: Name,
        /// The length met.
        length: usize,
    },
    /// A write by a piece whose writer may not write the place in its phase.
    Refused {
        /// Who tried to write.
        by: Writer,
        /// The place.
        name: Name,
    },
    /// A part's slots that do not make a view: a slot's bytes are not the part's size.
    NoView(PartId),
    /// An observer with no code or no page table in the scope's list of fixed things.
    NoFixed,
    /// A run of things read by name that did not come to its count. The counts in `types`
    /// and the tables in `parts` leave none.
    Count,
    /// The way in answered more bytes than the drain asked for, sixteen: refused, and H0
    /// stops (`edge.md`, "The device, and its hart").
    AnsweredMore {
        /// What it answered.
        answered: usize,
    },
}
