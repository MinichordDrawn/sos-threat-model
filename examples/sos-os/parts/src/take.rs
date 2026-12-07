//! The taking: which input the step of the kernel's part takes, from its stage's period and
//! the three input copies. `edge.md`, "Taking it": "Its step takes the first two copies, in
//! the order (0, 1), (0, 2), (1, 2), that decode, are of its stage's period, and equal each
//! other. ... With no such two it writes nothing"; `records/briefs/105`, decided 5.
//!
//! [`take`] is one total function of the period and the copies' bytes, written once here
//! and called by the step and by the simulator's own working out of a period's input, so
//! the two cannot take two ways. Two copies are compared as bytes, whole, period and all: a
//! copy has one byte form, so two copies of one period that hold one input are equal bytes,
//! and bytes that differ anywhere are two inputs or no input.
//!
//! [`ToTake`] is what the step is handed of them: its stage's period, one word, and the
//! three copies' bytes, each copied out twice and the two copyings found equal before the
//! step is run. Only the step of the kernel's part is handed one (`tables`, `Run::Takes`).

use crate::input::{CopyId, Input, InputCopy, COPIES, INPUT_LEN};
use sos_types::Tick;

/// The pairs of copies the taking asks, in its order: (0, 1), (0, 2), (1, 2). The first
/// whose two are copies of the period and equal is taken.
pub const PAIRS: [(CopyId, CopyId); 3] = [
    (CopyId::First, CopyId::Second),
    (CopyId::First, CopyId::Third),
    (CopyId::Second, CopyId::Third),
];

/// What the step of the kernel's part reads beside its side's slots: its stage's period, the
/// one word the kernel wrote at the fill, and the bytes of the three input copies, in the
/// order of `CopyId::ALL`, each the agreed bytes of two copyings out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToTake {
    /// Its stage's period.
    pub period: Tick,
    /// The three copies' bytes, in the order the drain writes them.
    pub copies: [[u8; INPUT_LEN]; COPIES],
}

/// The input taken in `period` from the bytes of the three copies: that of the first pair, in
/// the order of [`PAIRS`], of which both are copies, both are of `period`, and each equals
/// the other; or `None`. Total: every period and every three runs of bytes give an input or
/// nothing.
pub fn take(period: Tick, copies: &[[u8; INPUT_LEN]; COPIES]) -> Option<Input> {
    PAIRS.into_iter().find_map(|(one, other)| {
        let one = copies.get(one.index())?;
        let other = copies.get(other.index())?;
        let copy = InputCopy::decode(one)?;
        (copy.period() == period && one == other).then_some(copy.input())
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
