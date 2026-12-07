//! Boot, as a program of its own. `harts.md`, "The harts": boot is a program of its own,
//! and no kernel; "Boot": it fills, builds, copies, looks, asks for order, says its lines,
//! asks for the other harts and goes to its own hart's kernel.
//!
//! The `machine` cfg, set by `build.rs` alone, says whether this is the build for the
//! machine. On the machine the program is `no_std` and has no `main`: the firmware jumps
//! to its entry, in the module `machine`, which exists only there. On the host it is an
//! empty program, so that the workspace builds there with boot in it; boot's plain logic
//! is in the library every kernel shares, `sos-kernel`, and is tested on the host.
#![cfg_attr(machine, no_std, no_main)]

#[cfg(machine)]
mod machine;

/// On the host there is nothing to run.
#[cfg(not(machine))]
fn main() {}
