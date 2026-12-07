//! The program of member 0: its two looks and its step 4 of repair, in its own domain, and
//! its entry for the machine's program, in the first half of the program's first look, and
//! its references of the program's things after its step 4 (`records/briefs/133`, `135`).
//! `spaces.md`, "Code and page tables become real": each owner is its own program, built
//! knowing who it is, and nothing is handed to it when it is entered.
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
const PROGRAM: Program = Program::Observer(Seat::Member(Third::Zero));

/// On the host there is nothing to run.
#[cfg(not(machine))]
fn main() {}
