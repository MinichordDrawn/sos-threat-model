//! A person's console on the simulator, in the terminal. `standards.md`, "Where things go":
//! the crate `console`, on the host, with `std`.
//!
//! It steps the kernel's scope's period entry by entry on the simulator's [`Machine`], with
//! a program's entries each run right after the kernel's it follows where the system has
//! one, lets a person
//! change any byte by hand, and shows what the machine gave back and what memory holds. It
//! decides nothing: every word it shows is read from an [`Outcome`] or decoded from memory
//! with the decoders of `types`.
//!
//! - [`console`]: the state, and [`Console::apply`], which carries out a command.
//! - [`command`]: a command, read from one line, and the table of commands.
//! - [`byte`]: one byte of the map, named by its name and index or by its offset.
//! - [`forms`]: the one table of text forms of names, harts, observers and entries.
//! - [`said`]: what stored bytes say, decoded.
//! - [`program`]: a program beside the kernel's scope, in words, for a system that has one.
//! - [`report`]: what a run of entries did: one entry, a phase, a period, a run.
//! - [`show`]: what memory holds: the state, a name's bytes, the names.
//! - [`text`]: the text the console gives back, held to lines of at most 100 characters.
//!
//! The program, `main`, only reads lines, hands each to [`Console::enter`] and prints what
//! comes back, so everything here is tested without a terminal.
//!
//! [`Machine`]: sos_sim::Machine
//! [`Outcome`]: sos_sim::Outcome
//! [`Console::apply`]: console::Console::apply
//! [`Console::enter`]: console::Console::enter

pub mod byte;
pub mod command;
pub mod console;
pub mod forms;
pub mod program;
pub mod report;
pub mod said;
pub mod show;
pub mod text;
mod walk;
