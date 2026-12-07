//! The simulator of `protocol.md`, and the run of every single fault through it.
//! It runs on the host and may use `std`. `design.md`, "How it is built and tested".
//!
//! This is the machine: memory cut by the map in `parts`, the clock, and one entry of a
//! period run at a time. How each entry runs is `period`'s, written once for the
//! simulator and the kernel; the machine is the store it runs over, with a limit, a hand
//! and a list of writes that are the simulator's alone. Every decision is a rule's.
//!
//! - [`Machine`]: memory, the clock and the device; boot, running an entry, a clean
//!   period, typing, and the way in by hand.
//! - [`Device`] and [`Typed`]: the bytes typed and not yet drained, and what is typed in
//!   each period of a run, given or drawn (`edge.md`, "Input").
//! - [`Entry`] and [`schedule`]: what a period runs, and in what order; [`Phase`], from
//!   `types`, the phases it runs in.
//! - [`Outcome`] and the types beside it: what running one entry gives back.
//! - [`Told`] and [`Leaves`]: a look or a doing run as told.
//! - [`Hand`] and [`Handed`]: a hand's write landing inside an entry, and what became of it.
//! - [`Landing`]: a change to a user piece's own owner's code or page table, landing just
//!   after the comparison has let the piece in.
//! - [`Fault`]: what stops an entry with no further write.
//! - [`program`]: two scopes, the kernel's and a program's beside it, for a system that has
//!   one: a program's entry run, what it gives back, and a clean period of both.
//!
//! The run of every single fault is built on that face alone:
//!
//! - [`one`], [`change`] and [`place`]: a fault, the stored change it makes, and where it
//!   lands, each a typed value.
//! - [`kinds`]: every fault of each kind, as a list read by index.
//! - [`trial`]: the one function that runs one fault from boot, giving back [`note::Run`].
//! - [`judge`]: the judge, apart from the rules; [`state`], the `S(r)` it holds a run to,
//!   worked out from the inputs of the run under test.
//! - [`sweep`] and [`draw`]: the run of a whole kind over threads, whole or drawn.
//! - [`words`]: what the program prints.
//! - [`scoped`]: the same run of every single fault, of a system with a program beside the
//!   kernel's scope, judged by the judge as built and by `programs.md`'s claims.

#[cfg(test)]
mod alone;
mod boot;
pub mod change;
#[cfg(test)]
mod clean;
#[cfg(test)]
mod course;
#[cfg(test)]
mod decide;
pub mod device;
#[cfg(test)]
mod differ;
#[cfg(test)]
mod doing;
pub mod draw;
#[cfg(test)]
mod each;
#[cfg(test)]
mod edge;
#[cfg(test)]
mod entering;
mod entry;
mod fault;
mod hand;
#[cfg(test)]
mod inside;
pub mod judge;
pub mod kinds;
mod landing;
#[cfg(test)]
mod look;
mod machine;
mod memory;
pub mod note;
pub mod one;
mod outcome;
pub mod place;
pub mod program;
#[cfg(test)]
mod record;
#[cfg(test)]
mod repair;
pub mod scoped;
pub mod state;
pub mod sweep;
#[cfg(test)]
mod testing;
mod told;
#[cfg(test)]
mod touched;
pub mod trial;
#[cfg(test)]
mod vote;
pub mod words;
mod writes;
#[cfg(test)]
mod wrong;

pub use device::{Device, Typed};
pub use entry::{schedule, Entry};
pub use fault::Fault;
pub use hand::{Hand, Handed};
pub use landing::Landing;
pub use machine::Machine;
pub use outcome::{
    Counted, Did, Done, Drained, Ended, Limit, Looked, LookedAsTold, Outcome, Piece, Recorded,
    Repaired, SendRead, Sending, Sent, SlotRead, TheEnd, Voted, Write,
};

pub use sos_types::Phase;
pub use told::{Leaves, Told};
