//! What the user programs do, as plain functions built for the host and the machine alike,
//! and tested on the host. `spaces.md`, "A piece runs in one domain, to its end, and
//! nothing is kept", with "How a user piece knows what to do" and "How a piece ends"; and
//! "Code and page tables become real": each owner is its own program, built knowing who it
//! is.
//!
//! - [`mine`]: which piece an observer has to run, from one reading of the counter.
//! - [`run`]: running it, or a doing's step, over the store of `sos_pages`.
//! - [`program`]: who a program is, and its whole work, the read of the counter handed in.
//! - [`ending`]: how a piece ends: by the one call, or as a fault of the machine.
//! - [`layout`]: where a user domain's code and stack lie, and the numbers the programs'
//!   linker script is given.
//!
//! What is the machine's alone (the first instructions, the call, the read of the counter,
//! the reach to the pages through the table's region and the panic handler) is in the
//! programs' half, `src/machine/`, built only for the machine, and each of the eleven programs
//! in `src/bin/` is a few lines over it.
#![no_std]

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod booted;
pub mod ending;
pub mod layout;
pub mod mine;
pub mod program;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod readings;
pub mod run;
