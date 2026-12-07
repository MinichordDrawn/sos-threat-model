//! The program of the machine's program's member 0: the two looks of the observer of the
//! program's ring in member 0's seat, in its own domain (`records/briefs/133`, decided 5).
//! `spaces.md`, "Code and page tables become real": each owner is its own program, built
//! knowing who it is, and nothing is handed to it when it is entered. Its hart's kernel
//! enters it in the program's two looks (`records/briefs/135`).
//!
//! On the machine it is `PROGRAM` over the machine half, `src/machine/`, which every program
//! shares. On the host there is nothing to run.
#![cfg_attr(machine, no_std, no_main)]

#[cfg(machine)]
#[path = "../machine/mod.rs"]
mod machine;

#[cfg(machine)]
use sos_types::{Seat, Third};
#[cfg(machine)]
use sos_user::program::Program;

/// Who this program is.
#[cfg(machine)]
const PROGRAM: Program = Program::ProgramObserver(Seat::Member(Third::Zero));

/// On the host there is nothing to run.
#[cfg(not(machine))]
fn main() {}
