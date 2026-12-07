//! The drain: H0's entry in the in slice, which takes what was typed and writes the three
//! input copies, once in a period. `edge.md`, "Input": "In the in slice H0's kernel first
//! reads the last copy it writes, the third. If that decodes and is of this period the
//! drain was made, and it does nothing: once in a period, held by what is stored, as a look
//! is. Otherwise it fills a place of sixteen bytes on its own stack with zeros, asks the
//! firmware once for up to sixteen bytes into it, writes zeros past the count it is
//! answered, and writes the three copies in order." And `edge.md`, "The device, and its
//! hart": a read answered with more than was asked stops H0.
//!
//! The drain asks its store's way in, [`Store::way_in`], as the send hands its rows to a
//! way out: the simulator's device, or on the machine the firmware's read, one call of
//! the debug console's read (`records/briefs/113`). The answer is a bare number until the
//! drain holds it to a [`Count`], which has no value above sixteen: an answer of more is
//! [`Fault::AnsweredMore`], and the piece stops with no write. The copy is made by
//! [`InputCopy::new`], which keeps the bytes up to the count and writes zeros past it, and
//! its bytes are written three times, each one write with its period last, in the order of
//! [`CopyId::ALL`]. The drain does so in every period, typed or not.
//!
//! The drain is an entry of the first look's phase, the earliest `types` has, in a slice of
//! its own before the first look's: no look reads a copy, and the drain reads nothing a
//! look writes, so the phase's rule holds.

use crate::read::Out;
use crate::run::Running;
use crate::store::write;
use crate::{read, Fault, Period, Store};
use sos_parts::input::{CopyId, Count, InputCopy, DEVICE, INPUT_LEN, TYPED};
use sos_parts::map::Name;
use sos_types::{Hart, Tick};

/// The hart whose kernel drains: H0, the device's hart. On every other hart the in slice is
/// a wait.
pub const IN: Hart = DEVICE;

/// What a drain did, beyond its writes. A field left `None` was not reached.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drained {
    /// Whether the third copy said the drain was made in this period already, in which case
    /// it did nothing more; `None` if the drain stopped before it had read it.
    pub made: Option<bool>,
    /// What the way in answered, as it answered it, a count above sixteen among them;
    /// `None` if it was not asked.
    pub answered: Option<usize>,
}

/// Whether the third copy, as the drain read it, says the drain was made in period `now`:
/// it is there, it is a copy, and it is of this period. A third copy not there, or no copy,
/// or a copy of another period, says it was not.
pub(crate) fn made(now: Tick, third: &Out<[u8; INPUT_LEN]>) -> bool {
    match third {
        Out::There(bytes) => InputCopy::decode(bytes).is_some_and(|copy| copy.period() == now),
        Out::NotThere => false,
    }
}

/// The drain in period `now`, the piece `running`, over `store`: unless the third copy says
/// it was made in this period, it asks the way in once for up to sixteen bytes into its own
/// zeros and writes the three copies in order, each with this period. What it read and was
/// answered is noted in `drained` before any copy is written.
pub(crate) fn drain<S: Store>(
    store: &mut S,
    running: &Running,
    now: Period,
    drained: &mut Drained,
) -> Result<(), S::Stop> {
    let now = now.tick();
    let third = read::small::<S, INPUT_LEN>(store, Name::Input(CopyId::LAST))?;
    let was_made = made(now, &third);
    drained.made = Some(was_made);
    if was_made {
        return Ok(());
    }
    let mut typed = [0; TYPED];
    let answered = store.way_in(&mut typed)?;
    drained.answered = Some(answered);
    let count = Count::new(answered).ok_or(Fault::AnsweredMore { answered })?;
    let copy = InputCopy::new(count, &typed, now).encode();
    for one in CopyId::ALL {
        write(store, running, Name::Input(one), &copy)?;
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
