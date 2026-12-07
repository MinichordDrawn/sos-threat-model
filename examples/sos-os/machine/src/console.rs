//! Boot's console, for writing only, a whole line at a time. `design.md`, "What nothing
//! watches": the edge of the machine. `edge.md`, "The device, and its hart": boot writes
//! whole lines by the firmware's debug console, and once boot is over a kernel sends rows
//! and nothing else. So a console of whole lines is a program's that says [`Halts`], which
//! boot says and no hart's kernel does: no kernel can make one (`records/briefs/106`, item
//! 4). The reading of the device, H0's drain, is no part of it.
//!
//! A [`Console`] is made where a line is written, on the stack of the hart that writes it,
//! and takes its text by `sos_kernel::whole`: each line is held until its newline and then
//! given to the firmware whole, in one call, by the program's own call of the firmware,
//! `Program::write`, at the place in the machine's memory its program says the line lies,
//! `Program::line_at`. So no line is ever handed to the firmware in pieces. On the emulator
//! no two such calls were seen to interleave, where the firmware's one-byte call does
//! (boot's README says how it was tried), so no program writes a byte alone.

use crate::program::Halts;
use core::fmt;
use core::marker::PhantomData;
use sos_kernel::firmware;
use sos_kernel::whole::{self, Ends, Out, Whole};

/// Text written to the firmware's debug console a whole line at a time, by the program `P`.
pub struct Console<P: Halts> {
    whole: Whole<Firmware<P>>,
}

impl<P: Halts> Console<P> {
    /// A console with nothing held yet. It lies where it is made, on the hart's stack,
    /// which is where the firmware is handed the line.
    pub fn new() -> Console<P> {
        Console {
            whole: Whole::new(Firmware(PhantomData)),
        }
    }
}

impl<P: Halts> Default for Console<P> {
    /// A console with nothing held yet, as [`Console::new`].
    fn default() -> Console<P> {
        Console::new()
    }
}

impl<P: Halts> fmt::Write for Console<P> {
    /// Takes `text`, and writes each line it ends whole, in one call. The first line the
    /// firmware refuses, or that is too long, ends the writing, with an error, and no line
    /// is tried again.
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.whole.write_str(text)
    }
}

impl<P: Halts> Ends for Console<P> {
    /// Writes the line held, ended by `code` in place of its newline, whole, in one call:
    /// boot's last line, ended by the code that clears the screen.
    fn end_with(&mut self, code: &[u8]) -> fmt::Result {
        self.whole.end_with(code)
    }
}

/// The firmware's debug console, as the way out for a whole line of the program `P`.
struct Firmware<P: Halts>(PhantomData<P>);

impl<P: Halts> Out for Firmware<P> {
    /// Hands `line` to the firmware in one call, all of it or refused: a line the firmware
    /// wrote only part of is refused, and the rest is not tried again. The firmware reads
    /// the bytes at their place in the machine's memory, which the program's own
    /// `Program::line_at` gives, and nothing is read back. A line that it gives no place,
    /// one that does not lie wholly on the program's stack, is refused and not handed over.
    fn line(&mut self, line: &[u8]) -> Result<(), whole::Refused> {
        let at = P::line_at(line).ok_or(whole::Refused)?;
        // SAFETY: `Program::write`'s condition: `at` is where the line's bytes lie in the
        // machine's memory, by `P::line_at`, which `Program`'s own safety holds every
        // program to: for boot, which runs with translation off, the address itself. The
        // line is borrowed for the call, so its bytes stay as they are, and only this hart
        // writes its own stack.
        let answer = unsafe { P::write(line.len(), at) };
        let written = usize::try_from(answer.value).ok();
        if answer.error == firmware::SUCCESS && written == Some(line.len()) {
            Ok(())
        } else {
            Err(whole::Refused)
        }
    }
}
