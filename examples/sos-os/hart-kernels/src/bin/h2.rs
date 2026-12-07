//! The kernel of H2: the kernel of its own that the hart the data says carries H2 will
//! run. `harts.md`, "The harts": each hart has a kernel of its own, built apart, knowing
//! which hart it is, as each user program is built knowing who it is; the four are one
//! package with four programs, built from one source, and differ in one thing the build
//! gives: which hart.
//!
//! On the machine it is `HART` over the machine half, `src/machine/`, which every hart's
//! kernel shares. On the host there is nothing to run.
#![cfg_attr(machine, no_std, no_main)]

#[cfg(machine)]
#[path = "../machine/mod.rs"]
mod machine;

#[cfg(machine)]
use sos_types::Hart;

/// Which hart this kernel is.
#[cfg(machine)]
const HART: Hart = Hart::H2;

/// On the host there is nothing to run.
#[cfg(not(machine))]
fn main() {}
