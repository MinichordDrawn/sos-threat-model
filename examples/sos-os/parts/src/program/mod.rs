//! A program's things in `parts`: where they lie, who writes them, its pieces, its keys, the
//! counter, and the two systems. `programs.md`, "A program", "Keys" and "Everything stored
//! for a program"; `records/briefs/130`, decided 2, 4 and 7.
//!
//! - [`map`]: a name, a place in the program's own run and the writers in each phase of
//!   every stored thing of a program and of its stage.
//! - [`fixed`]: its five pieces, the hart that enters each, [`STEP_HART`] for its step, and
//!   their code and page tables with their ids.
//! - [`keys`]: the head of its stage, the period's keys, read by the one function an input
//!   copy is read by.
//! - [`counter`]: the program of stage 6's first step, a counter, which the simulator keeps.
//! - [`bonk`]: Bonk, the machine's program.
//! - [`value`]: a program's value as bytes, its state and then its rows, and what a step
//!   gives, [`Next`].
//! - [`system`]: a system with a program and one without, each said once as data, and the
//!   machine's, the one with Bonk.
//! - [`paged`]: where each name of a program lies in the machine's pages, and how long its
//!   code, its page tables and their references are there (`records/briefs/133`).
//!
//! Built for the host and the machine alike: the machine's system has Bonk.

pub mod bonk;
pub mod counter;
pub mod fixed;
pub mod keys;
pub mod map;
pub mod paged;
pub mod system;
pub mod value;

pub use counter::Counter;
pub use fixed::{Fixed, Piece, STEP_HART};
pub use keys::{head_of, keys_of};
pub use map::{
    Name, Place, Writer, HEAD_LEN, NAMES, PROGRAM_MAP_LEN, ROWS_LEN, STATE_LEN, VALUE_LEN,
};
pub use system::{
    is_shown, ProgramRow, Step, System, ALONE, BONK, COUNTER, MACHINE, MACHINE_PROGRAM,
    MACHINE_PROGRAM_AT, NAME_LEN, PROGRAMS, WITH_A_COUNTER, WITH_BONK,
};
pub use value::Next;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
