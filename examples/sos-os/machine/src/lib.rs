//! What boot and the four harts' kernels both need of the machine, written once: the library
//! for the machine. `harts.md`, "The harts": what boot and the kernels share is a library
//! whose build builds nothing. `design.md`, "What nothing watches": both stand on the
//! firmware, OpenSBI, the counter and the timer.
//!
//! The two programs, boot, `sos-boot`, and the four kernels, `sos-hart-kernels`, use it as
//! they use the library of plain logic, `sos-kernel`. It holds what both run and no more:
//! what only boot runs is boot's, and what only a kernel runs is the kernels'. What the two
//! do differently, where a line on a program's stack lies in the machine's memory, how it
//! turns interrupts off, and how it calls the firmware, each says through
//! [`program::Program`]. The library itself calls the firmware nowhere: a kernel makes every
//! call of the firmware it makes by a routine of its first code page, and boot by its own
//! instructions (`records/briefs/63`, decided 3).
//!
//! - [`program`]: what each program says of itself that the rest asks, its calls of the
//!   firmware among it, and what the firmware answers.
//! - [`cause`]: why a hart trapped.
//! - [`console`]: boot's lines, each written whole through the firmware.
//! - [`halt`]: what stopping boot, and the machine, needs of boot's console.
//! - [`screen`]: a row of the screen handed to the firmware in one call of its bytes, where
//!   they lie.
//! - [`typed`]: H0's drain's way in, what was typed asked of the firmware in one call, into
//!   the drain's own bytes where they lie.
//! - [`memory`]: the pages in one view, and the only way to them.
//! - [`entry_list`]: the one list of registers every entry writes, as assembly, by the
//!   macro `with_entry_list!`.
//! - [`no_stack`]: a stop on no stack, as assembly, by the macro `no_stack_stop!`.
//! - [`silent`]: the silent stop, the routine every stop a kernel's own code makes on its
//!   stack ends in, as assembly, by the macro `silent_stop!`.
//!
//! Everything here is the machine's alone, built only for it: on the host the library is
//! empty, so that the workspace builds there with it in it. Its build sets the `machine`
//! cfg, and builds nothing.
#![no_std]

#[cfg(machine)]
mod carried;
#[cfg(machine)]
pub mod cause;
#[cfg(machine)]
pub mod console;
#[cfg(machine)]
pub mod entry_list;
#[cfg(machine)]
pub mod halt;
#[cfg(machine)]
pub mod memory;
#[cfg(machine)]
pub mod no_stack;
#[cfg(machine)]
pub mod program;
#[cfg(machine)]
pub mod screen;
pub mod silent;
#[cfg(machine)]
pub mod typed;
