//! A row of the screen, handed to the firmware in one call of its bytes where they lie.
//! `edge.md`, "Output": a row is sent as its place and then its cells, the same count of
//! bytes every time, no newline, and one call of the firmware; `records/briefs/100`,
//! decided 5: on the machine a row is one call of the firmware, of its bytes where they lie
//! on H0's stack, through the routine in H0's first code page that writes.
//!
//! [`Call`] is the firmware's call for a row, as `sos_kernel::send::Screen` asks it: the
//! program `P` says where the row's bytes lie in the machine's memory, `Program::line_at`,
//! and makes the call, `Program::write`. A row whose bytes do not lie wholly on the
//! program's stack is not handed over, and a call the firmware refuses, or answers as
//! written in part, is refused: the send then stops H0, as a refused line does. It uses
//! nothing of `console`, whose lines are boot's: a row is no line and is never held. The
//! leaving, the one thing sent that is no row, is handed over the same way, in one call
//! of its bytes where they lie (`records/briefs/115`, decided 3).

use crate::program::Program;
use core::marker::PhantomData;
use sos_kernel::firmware;
use sos_kernel::send::{Firmware, Refused};

/// The firmware's call that writes a row, by the program `P`.
pub struct Call<P: Program>(PhantomData<P>);

impl<P: Program> Call<P> {
    /// The call, by `P`.
    pub const fn new() -> Call<P> {
        Call(PhantomData)
    }
}

impl<P: Program> Default for Call<P> {
    /// The call, by `P`, as [`Call::new`].
    fn default() -> Call<P> {
        Call::new()
    }
}

impl<P: Program> Firmware for Call<P> {
    /// Hands `bytes`, a row's or the leaving's, to the firmware in one call, all of them or
    /// refused. The firmware reads them at their place in the machine's memory, which
    /// `P::line_at` gives, and nothing is read back. Bytes it gives no place, ones that do
    /// not lie wholly on the program's stack, are refused and not handed over.
    fn write<const N: usize>(&mut self, bytes: &[u8; N]) -> Result<(), Refused> {
        let at = P::line_at(bytes).ok_or(Refused)?;
        // SAFETY: `Program::write`'s condition: `at` is where the row's bytes lie in the
        // machine's memory, by `P::line_at`, which `Program`'s own safety holds every
        // program to: for a hart's kernel the place of the same byte of its own stack,
        // which its table maps where every kernel's stack is linked. The bytes are borrowed
        // for the call, so they stay as they are, and only this hart writes its own stack.
        let answer = unsafe { P::write(bytes.len(), at) };
        let written = usize::try_from(answer.value).ok();
        if answer.error == firmware::SUCCESS && written == Some(bytes.len()) {
            Ok(())
        } else {
            Err(Refused)
        }
    }
}
