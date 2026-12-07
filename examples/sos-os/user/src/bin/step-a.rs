//! The program of side A's step: the step of the kernel's part on side A, in its own domain.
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
use sos_types::{Side, StepId};
#[cfg(machine)]
use sos_user::program::Program;

/// Who this program is.
#[cfg(machine)]
const PROGRAM: Program = Program::Step(StepId::of::<0>(), Side::A);

/// On the host there is nothing to run.
#[cfg(not(machine))]
fn main() {}
