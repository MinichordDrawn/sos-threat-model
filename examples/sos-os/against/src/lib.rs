//! The kernel against the simulator, round by round: a program on the host that runs the
//! built kernel in the emulator and the simulator beside it, stops the machine in every
//! period's last slice, holds the rows the machine sent in that period to the simulator's,
//! reads every stored thing from outside by the machine's own addresses, and holds it to the
//! simulator's, name by name. `harts.md`, "How it is built, in order", step
//! 10; `records/briefs/79`.
//!
//! - [`lies`]: where each name lies on the machine and in the simulator, from `parts`.
//! - [`failure`]: what stops the program, which is never a difference.
//! - [`gdb`]: the emulator's debug stub's protocol, as plain logic.
//! - [`heard`]: what the machine sent, cut into rows at the code that begins one.
//! - [`runner`]: how the kernel is built and run, from `.cargo/config.toml`.
//! - [`emulator`]: the talking to the emulator, behind one trait.
//! - `double`, for the tests alone: the emulator's double, whose machine is the simulator.
//! - [`memory`]: the machine's memory as read, name by name.
//! - [`hold`]: one reading held to the simulator, name by name.
//! - [`difference`]: a difference, said whole and decoded.
//! - [`quiet`]: the machine stopped at a quiet time in a slice.
//! - [`found`]: where a place of the simulator's run is found on the machine, by a rule.
//! - [`simulated`]: the simulator's side of a run, with nothing wrong or with one fault.
//! - [`run`]: one run of the kernel against the simulator, period by period.
//! - [`stopped`]: where every hart is, and what the tool learns of a stopped hart: its four
//!   registers read back into the reason.
//! - [`draw`]: faults drawn by a seed from the simulator's list, across names and phases.
//! - [`qemu`]: the real emulator, QEMU, spoken to through its debug stub.
//! - [`report`]: what the program prints.
//! - [`typing`]: what the program types into the machine, and after which period: the end
//!   key, and with a seed, drawn bytes before it.
//! - [`keys`]: what the program typed, kept by the one function that types, and what the
//!   machine's input copies held, held to it before the simulator is given it.
//! - [`measure`]: the measure of a period (`records/briefs/144`): the machine held at the
//!   kernel's places and let go, each slice's entries read from the stops, and their table.

pub mod difference;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod double;
pub mod draw;
pub mod emulator;
pub mod failure;
pub mod found;
pub mod gdb;
pub mod heard;
pub mod hold;
pub mod keys;
pub mod lies;
pub mod measure;
pub mod memory;
pub mod qemu;
pub mod quiet;
pub mod report;
pub mod run;
pub mod runner;
pub mod simulated;
pub mod stopped;
pub mod typing;
