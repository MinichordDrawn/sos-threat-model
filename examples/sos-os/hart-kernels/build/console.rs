//! The rule that no stop of a kernel's reaches the console (`edge.md`, "The device, and its
//! hart": a hart that stops sends nothing; `records/briefs/101`, decided 3). The types hold
//! most of it: the library's stop, `stop::stop_hart`, is handed a machine that is no console,
//! `stop::Stops`, writes nothing and gives back the four registers of its reason, and the
//! silent stop the kernel hands them to never comes back. What is left is a file of the
//! kernel's own that writes to the console before or instead of its stop: the way out for
//! a row is this package's own type, `program::RowCall`, a library's type over this
//! package's `program::Kernel`, and any file of the package can name either. So that only
//! the files that make the way out and the one that sends by it name a way to the console
//! is a rule of spellings. The read of the console is a way to it too (`records/briefs/113`):
//! the drain's way in, `program::TypedCall`, is named by the same files alone, so no other
//! file of a kernel takes what was typed.
//!
//! In every file of the kernels' sources but [`MAY_WRITE`], [`check`] refuses the names
//! [`NAMES`] wherever they stand: the send's way out for rows, `Screen`, the firmware's call
//! it hands them to, `RowCall`, and the library's type that call is, `Call`; the library's
//! console of whole lines, `Console`, which is boot's alone, and the way out as lines that
//! the rows took the place of, `Lines`; the library for the machine's trait of a program,
//! whose `write` hands the firmware a row, `Program`, and this kernel's program, `Kernel`;
//! the routine of the first code page that calls the firmware to write, `line`; and the
//! drain's way in: the library's trait of a program that reads, `Reads`, its way in over it,
//! `Typed`, this kernel's name for that way in, `TypedCall`, and the routine of the first
//! code page that calls the firmware to read, `typed`. The source is read as text, so a name
//! a macro makes is not seen.

use crate::tokens::Token;

/// The files that may name a way to the console: the send's and the drain's, which write
/// H0's rows to it and read what was typed from it, and the two that make each way, the
/// row's call and the read's as a program of the library for the machine, and the routines
/// of the first code page that call the firmware to write and to read.
pub const MAY_WRITE: [&str; 3] = [
    "machine/acts.rs",
    "machine/program.rs",
    "machine/firmware.rs",
];

/// The names of the ways to the console, refused in every other file.
pub const NAMES: [&str; 12] = [
    "Screen",
    "RowCall",
    "Call",
    "Console",
    "Lines",
    "Program",
    "Kernel",
    "line",
    "Reads",
    "Typed",
    "TypedCall",
    "typed",
];

/// Refuses `file`, read as `tokens`, where it names a way to the console and is not one of
/// [`MAY_WRITE`].
pub fn check(file: &str, tokens: &[Token<'_>]) -> Result<(), String> {
    if MAY_WRITE.contains(&file) {
        return Ok(());
    }
    match tokens.iter().find_map(|token| match token {
        Token::Name(name) if NAMES.contains(name) => Some(*name),
        _ => None,
    }) {
        Some(name) => Err(format!(
            "{file} names `{name}`, a way to the console: a hart that stops sends nothing,              and only {} name the console",
            MAY_WRITE.join(", ")
        )),
        None => Ok(()),
    }
}
