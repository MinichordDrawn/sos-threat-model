//! The types of `design.md`, "The types". Nothing here decides anything.
//!
//! The counts are in one place, the small enums carry the facts the design fixes, and
//! every stored type has one byte form of fixed length with a total `decode`. The rules
//! that read these types are in `rules`. `Permit` is there too, in the gate's module, so
//! that only the gate can make one.
//!
//! The types at the top are the kernel's scope's. A program's scope has things of its own,
//! in [`program`], and its ring's [`Shape`] (`programs.md`).
#![no_std]

mod answer;
mod bytes;
#[cfg(test)]
mod check;
mod count;
mod finding;
mod hart;
mod id;
mod instance;
mod label;
mod part;
mod pattern;
mod phase;
mod round;
mod seat;
mod side;
mod slot;
#[cfg(test)]
mod tags;
mod tick;
mod verdict;
mod vote;

pub use answer::{First, Second, ANSWER_LEN};
pub use count::{
    CODE_AND_PAGE_TABLE, HARTS, HARTS_PER_SIDE, INSTANCES, MEMBERS, OBSERVERS, PHASES, SIDES, SLOTS,
};
pub use finding::{Finding, FINDING_LEN};
pub use hart::Hart;
pub use id::{FixedId, PartId, StepId, FIXED_IDS, ID_LEN, PART_IDS, STEP_IDS};
pub use instance::Instance;
pub use label::{Label, LABEL_LEN};
pub use part::Part;
pub use pattern::{is_pattern, PATTERN};
pub use phase::Phase;
pub use round::{Round, ROUND_LEN};
pub use seat::{Seat, Third};
pub use side::Side;
pub use slot::{Slot, SlotId};
pub use tick::{Tick, TICK_LEN};
pub use verdict::{Verdict, VERDICT_LEN};
pub use vote::{Say, Vote, SAY_LEN, VOTE_LEN};

// A program's scope, built for the host and the machine alike: the machine's system has a
// program (`records/briefs/133`, decided 1).
pub mod program;
mod scope;

pub use scope::Shape;
