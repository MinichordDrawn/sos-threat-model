//! H0's send, as the kernel makes it in the out slice with interrupts closed: the send's
//! piece run over memory in its period, and the rows it gives handed to a way out in
//! `period`'s one order. `edge.md`, "The send" and "Output"; `records/briefs/100`, decided 4
//! and 5: the way out takes rows, and on the machine a row is one call of the firmware, of
//! its bytes where they lie on H0's stack.
//!
//! It takes the send's leave, a `begin::Out`, by value and spends it, as the drain spends
//! its own, so one leave makes one send (`records/briefs/107`). The send reads nothing but
//! what `period`'s piece reads, in the machine's system with its program, whose rows it
//! sends where the program is shown (`records/briefs/141`, decided 5), and writes nothing
//! stored. A
//! store that stops the piece stops H0, with the piece's words and the store's reason, as
//! a store's stop of any piece of the kernel's own does; a row the way out refuses stops
//! H0, as a refused line did. [`Screen`] is the way out: it makes each row's bytes, the
//! place's code and then the cells, [`ROW_LEN`] of them, by the row's own function, and
//! hands them to a [`Firmware`] in one call. It uses nothing of `whole`, whose buffer of
//! whole lines is boot's alone: a row is no line and has no newline.
//!
//! Handing out the rows gives back `period`'s [`TheEnd`], whether the end of the run is
//! asked (`records/briefs/114`, decided 1). [`send_asking`], the machine's send, gives it
//! back to its caller, the machine's `Acts::send`, which may not leave it as a statement:
//! the order
//! carries it to the one place it is acted on, `order::after_send`, which ends the run
//! where it is asked (`records/briefs/115`, decided 1). Where it is asked the send has
//! handed the leaving to the way out after the rows, in one call of its own.

use crate::begin::Out;
use crate::run;
use crate::stop::Why;
use sos_pages::store::Stop;
use sos_parts::screen::row::Row;
use sos_period::program::ProgramStore;
use sos_period::{Leaving, TheEnd, WayOut};

/// How many bytes every row is, which the firmware is handed in one call: `parts`' screen's,
/// named here for the firmware's side, which takes nothing of `parts`.
pub use sos_parts::screen::ROW_LEN;

/// Runs the send `out` over `store`, in its period, spending the leave, hands what it gives
/// to `way` in `period`'s one order, and gives back whether the end of the run is asked:
/// `period`'s [`TheEnd`], which only the send makes, which is used once and which must be
/// used, so its caller cannot leave it as a statement (`records/briefs/122`). A
/// store that stops the piece is a stop with its words; a row `way` refuses is a refused
/// console, and asks nothing.
pub fn send_asking<S: ProgramStore<Stop = Stop>, W: WayOut>(
    store: &S,
    out: Out,
    way: &mut W,
) -> Result<TheEnd, Why<'static>> {
    let words = out.words();
    let sent = run::sent(store, out).map_err(|stop| Why::Stopped(words, stop))?;
    sent.send(way).map_err(|_| Why::RefusedConsole)
}

/// The firmware's call that writes a run of bytes of fixed length, a row's or the
/// leaving's, where they lie, in one call: on the machine, through the routine in H0's first
/// code page that writes.
pub trait Firmware {
    /// Hands the firmware `bytes` in one call, and gives back whether it wrote them all. A
    /// call it refuses, or answers as written in part, is refused.
    fn write<const N: usize>(&mut self, bytes: &[u8; N]) -> Result<(), Refused>;
}

/// The firmware refused a row or the leaving, or wrote only part of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// The way out for rows on the screen: each row's bytes made by its own function, where
/// this lies, and handed to the firmware `F` in one call; and the leaving's bytes, copied
/// where this lies, handed to it in one call of their own (`records/briefs/115`, decided 3).
pub struct Screen<F>(pub F);

impl<F: Firmware> WayOut for Screen<F> {
    type Refused = Refused;

    fn row(&mut self, row: &Row) -> Result<(), Refused> {
        let bytes = row.bytes();
        self.0.write(&bytes)
    }

    // The leaving's bytes are taken by value into a place of the send's own, as a row's are,
    // so on the machine the firmware is handed them where they lie on H0's stack: the one
    // place the call's library hands bytes from.
    fn leave(&mut self, leaving: Leaving) -> Result<(), Refused> {
        let bytes = leaving.bytes();
        self.0.write(&bytes)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests;
