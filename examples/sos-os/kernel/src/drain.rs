//! H0's drain, as the kernel makes it in the in slice with interrupts closed: the drain's
//! piece run over memory in its period, its one ask of the store's way in among it.
//! `edge.md`, "Input" and "A period, with the edge"; `records/briefs/104`, decided 4 to 6.
//!
//! The drain is begun only by the edge of the in slice whose reading lies in the first half
//! of the slice, which alone makes its leave, a `begin::In`; it takes that leave by value
//! and spends it, so no drain is made twice of one leave, nor of none. It is run with
//! interrupts closed and is not ended at its slice's edge. A store that stops the piece,
//! among it a way in that answered more than was asked, stops H0, with the piece's words
//! and the store's reason, as a store's stop of any piece of the kernel's own does. It takes
//! only a store whose way in reads a device, `Memory` over a `WayIn`: a store with no
//! device behind it, `Memory::without_device`, does not build here (`records/briefs/115`,
//! decided 4). On the machine the way in is the firmware's read, one call
//! (`records/briefs/113`).

use crate::begin::In;
use crate::run;
use crate::stop::Why;
use sos_pages::store::{Memory, WayIn};
use sos_period::End;

/// Runs the drain `leave` names over `store`, in its period, spending the leave. A store
/// that stops the piece is a stop with its words.
///
/// It takes only a store whose way in reads a device: one made with no device behind it
/// does not build (`records/briefs/115`, decided 4).
///
/// ```compile_fail,E0277
/// use sos_kernel::begin::In;
/// use sos_kernel::drain::drain;
/// use sos_pages::pages::Pages;
/// use sos_pages::store::Memory;
///
/// fn with_no_device(pages: &mut dyn Pages, leave: In) {
///     let _ = drain(&mut Memory::without_device(pages), leave);
/// }
/// ```
pub fn drain<W: WayIn>(store: &mut Memory<'_, W>, leave: In) -> Result<(), Why<'static>> {
    let words = leave.words();
    match run::drained(store, leave) {
        End::Stopped(stop) => Err(Why::Stopped(words, stop)),
        End::GoesOn | End::Ends => Ok(()),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
