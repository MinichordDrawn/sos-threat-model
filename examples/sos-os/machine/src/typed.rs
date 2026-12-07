//! H0's drain's way in: what was typed, asked of the firmware in one call, into the drain's
//! own bytes where they lie. `edge.md`, "Input": the drain fills a place of sixteen bytes on
//! its own stack with zeros and asks the firmware once for up to sixteen bytes into it;
//! "The device, and its hart": a call the firmware refuses stops H0. `records/briefs/113`.
//!
//! [`Typed`] is the way in, `sos_pages::store::WayIn`, by the program `P`: `P` says where the
//! drain's bytes lie in the machine's memory, `Program::line_at`, and makes the call,
//! `Reads::read`, the routine at the read's place of its first code page, which is the call
//! in H0's kernel and a stop in every other. The call is handed the bytes and their place
//! and no count: it asks for as many as the bytes hold, sixteen by their type, as many as a
//! copy holds (`records/briefs/125`, item 5). Bytes that do not lie wholly on the program's
//! stack are not handed over, and give no count; the firmware's answer is the library's
//! `firmware::read_count` of it, tested on the host: the count as the firmware gave it, which
//! `period`'s drain holds to sixteen, or no count where it refused.

use crate::program::Reads;
use core::marker::PhantomData;
use sos_kernel::firmware;
use sos_pages::store::{Unanswered, WayIn};
use sos_parts::input::TYPED;

/// The firmware's read of what was typed, by the program `P`.
pub struct Typed<P: Reads>(PhantomData<P>);

impl<P: Reads> Typed<P> {
    /// The read, by `P`.
    pub const fn new() -> Typed<P> {
        Typed(PhantomData)
    }
}

impl<P: Reads> Default for Typed<P> {
    /// The read, by `P`, as [`Typed::new`].
    fn default() -> Typed<P> {
        Typed::new()
    }
}

impl<P: Reads> WayIn for Typed<P> {
    /// Hands the firmware the drain's sixteen bytes, at their place in the machine's memory,
    /// which `P::line_at` gives, in one call, and gives back the count it answered; or no
    /// count, where they have no place there or the firmware refused.
    fn read(&mut self, into: &mut [u8; TYPED]) -> Result<usize, Unanswered> {
        let at = P::line_at(into).ok_or(Unanswered)?;
        // SAFETY: `Reads::read`'s condition: `at` is where `into`'s bytes lie in the machine's
        // memory, by `P::line_at`, which `Program`'s own safety holds every program to: for a
        // hart's kernel the place of the same bytes of its own stack, which its table maps
        // where every kernel's stack is linked. The count the firmware is handed is `into`'s
        // own length, by its type, and no number said here. `into` is borrowed by the call,
        // so nothing else reads or writes them while the firmware writes there, and only this
        // hart writes its own stack.
        let answer = unsafe { P::read(at, into) };
        firmware::read_count(answer.error, answer.value)
    }
}
