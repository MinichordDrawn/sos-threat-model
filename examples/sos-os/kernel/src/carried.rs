//! The lines of each program's link script that hold it to carry its clock's lengths, and
//! those of boot's that hold boot's own to the lengths its build held every image to.
//! `records/briefs/103`, decided 4.
//!
//! The clock makes, in every program built for the machine, a symbol for each length of
//! the clock the program runs by, `sos_clock::CARRIED`. [`named`] writes the script's lines
//! that ask the link for each, so the part of the clock that makes them is linked in, and
//! refuse a program in which one is not made: the kernels' and the user programs' builds
//! write them, and boot's. [`held_to`] writes, for boot's script, a check of each against
//! the length its build held every image to, so boot's own clock is that one, or boot does
//! not link. Boot's build reads the images' symbols from their files, by `elf`; the tool
//! beside the machine reads boot's.

use core::fmt::{self, Write};
use sos_clock::{Lengths, CARRIED};

/// Writes the lines that ask the link for every carried length's symbol, and refuse a
/// program in which one is not made.
pub fn named(out: &mut impl Write) -> fmt::Result {
    writeln!(
        out,
        "/* The lengths of the clock the program runs by, which the clock carries as \
         symbols: the library's carried.rs. */"
    )?;
    write!(out, "EXTERN(")?;
    for (k, name) in CARRIED.iter().enumerate() {
        let gap = if k == 0 { "" } else { " " };
        write!(out, "{gap}{name}")?;
    }
    writeln!(out, ")")?;
    for name in CARRIED {
        writeln!(
            out,
            "ASSERT(DEFINED({name}), \"the program carries no {name}: it holds no clock\")"
        )?;
    }
    Ok(())
}

/// Writes the lines of boot's script that hold each length its own clock carries to that
/// length of `lengths`, the clock its build held every image to: so boot's own clock is
/// that clock, or boot does not link.
pub fn held_to(out: &mut impl Write, lengths: &Lengths) -> fmt::Result {
    for (name, length) in lengths.by_name() {
        writeln!(
            out,
            "ASSERT({name} == {length:#x}, \"boot's clock is not the clock its build held \
             every image to: {name}\")"
        )?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
