//! What the program typed into the machine, kept, and what the machine's input copies held,
//! held to it: `edge.md`, "How it is built, in order", step 7; `records/briefs/123`, decided
//! 1 to 4.
//!
//! [`Keys`] is every byte the program typed, in order, and after which period. Bytes come
//! into it only by [`Keys::type_after`], the one function that types: it hands them to the
//! emulator and keeps them once the emulator has them. So what is held is what the emulator
//! was handed, and nothing says it a second time. The emulator's typing,
//! `Emulator::type_in`, takes a [`ByKeys`] with the bytes, which only this module makes, in
//! `type_after`: so nothing else in the crate can type (`records/briefs/125`, item 4).
//!
//! [`Keys::take`] is the one way a period's input is had. It takes what two of the period's
//! three copies agree on, by `parts`' one taking, as the machine's memory was read, and holds
//! it to what was typed: the inputs taken, joined in the order of the periods, must be the
//! first so many bytes typed, no byte changed, none added, none left out between two taken
//! and none out of order. How many one drain takes is the device's matter
//! (`records/briefs/115`, decided 5): a period may take none, or fewer than were typed, and
//! the rest come in a later period's copies. Bytes taken that are not the next typed are a
//! difference of their period. What it gives back, a [`Taken`], is made nowhere else, and the
//! simulator is given no other input (`simulated`), so no input reaches it unheld.
//!
//! [`Keys::at_the_end`] holds how a run that read every period ended to what was typed
//! (decided 2 and 3): with nothing put in, an end by the program is a difference, and in
//! every run an end by the key with bytes typed and never held is one.

use crate::difference::Difference;
use crate::emulator::Emulator;
use crate::failure::Failure;
use crate::memory::Memory;
use crate::run::Ending;
use sos_parts::input::{CopyId, COPIES, INPUT_LEN, TYPED};
use sos_parts::map::Name;
use sos_parts::take::take;
use sos_types::Tick;

/// Every byte the program typed into the machine, in order, and how many of them the
/// machine's copies have held.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    /// Every byte typed, in order.
    bytes: Vec<u8>,
    /// Each typing: after which period, and how many bytes, in order.
    typings: Vec<(u64, usize)>,
    /// How many of the bytes, from the first, the copies have held.
    held: usize,
}

/// What `Emulator::type_in` is handed with the bytes it types: the sign that the keeper of
/// the typing, [`Keys::type_after`], is the caller, which keeps what it typed. Made only in
/// this module, by `type_after`, one for each typing: its field is private, and it is
/// neither `Copy` nor `Clone`, so no other code of the crate, nor any other crate, can
/// type into the machine.
///
/// ```compile_fail,E0423
/// let by = sos_against::keys::ByKeys(());
/// ```
#[derive(Debug)]
pub struct ByKeys(());

/// A period's input: what two of its three copies agreed on, held to what was typed. Made
/// only by [`Keys::take`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The period whose copies it was taken from.
    period: u64,
    /// The bytes.
    bytes: Vec<u8>,
}

impl Taken {
    /// The period whose copies it was taken from.
    pub const fn period(&self) -> u64 {
        self.period
    }

    /// The bytes, in order.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// `bytes` as `period`'s input, held to nothing: for the tests of the simulator's side.
    #[cfg(test)]
    pub(crate) fn given(period: u64, bytes: &[u8]) -> Taken {
        Taken {
            period,
            bytes: bytes.to_vec(),
        }
    }
}

impl Keys {
    /// Types `bytes` into `emulator`'s machine, held stopped after `period`, and keeps them
    /// once it has them. Nothing is typed or kept where there are none. The one maker of a
    /// [`ByKeys`], so the one caller of `Emulator::type_in`.
    pub fn type_after(
        &mut self,
        emulator: &mut impl Emulator,
        period: u64,
        bytes: &[u8],
    ) -> Result<(), Failure> {
        if bytes.is_empty() {
            return Ok(());
        }
        emulator.type_in(ByKeys(()), bytes)?;
        self.bytes.extend_from_slice(bytes);
        self.typings.push((period, bytes.len()));
        Ok(())
    }

    /// The input of `period`, as `memory`, the machine's, holds it in the three copies: what
    /// two of them of that period agree on, by `parts`' one taking, or nothing where none do.
    /// Held to what was typed: it must be the bytes typed next after those held before, and
    /// then they are held too. Where it is not, the difference, boxed, since a difference
    /// is large.
    pub fn take(&mut self, memory: &Memory, period: u64) -> Result<Taken, Box<Difference>> {
        let bytes = input_of(memory, period);
        let end = self.held.checked_add(bytes.len());
        let next = end.and_then(|end| self.bytes.get(self.held..end));
        match (next, end) {
            (Some(next), Some(end)) if next == bytes.as_slice() => {
                self.held = end;
                Ok(Taken { period, bytes })
            }
            _ => Err(Box::new(Difference::Taken {
                period,
                taken: bytes,
                held: self.held,
                typed: self.bytes.len(),
                next: self.never_held().iter().take(TYPED).copied().collect(),
            })),
        }
    }

    /// How the run ended, `end`, held to what was typed: with nothing put in, `fault`
    /// false, an end by the program is a difference, which says the period whose send asked
    /// no end and how many bytes typed the copies never held; and in every run, an end by the
    /// end key with bytes typed and never held is one. None where it holds.
    pub fn at_the_end(&self, end: Ending, fault: bool) -> Option<Difference> {
        let never = self.never_held().len();
        let typed = self.bytes.len();
        match end {
            Ending::ByTheProgram { period } if !fault => Some(Difference::NotByTheKey {
                period,
                never,
                typed,
            }),
            Ending::ByTheKey { period } if never > 0 => Some(Difference::NeverHeld {
                period,
                never,
                typed,
            }),
            Ending::ByTheProgram { .. } | Ending::ByTheKey { .. } => None,
        }
    }

    /// Every byte typed, in order.
    pub fn typed(&self) -> &[u8] {
        &self.bytes
    }

    /// Each typing, in order: after which period, and its bytes.
    pub fn typings(&self) -> Vec<(u64, &[u8])> {
        let mut from: usize = 0;
        self.typings
            .iter()
            .map(|(period, count)| {
                let to = from.saturating_add(*count);
                let bytes = self.bytes.get(from..to).unwrap_or_default();
                from = to;
                (*period, bytes)
            })
            .collect()
    }

    /// How many bytes typed, from the first, the copies have held.
    pub const fn held(&self) -> usize {
        self.held
    }

    /// The bytes typed that the copies have not held, in order.
    pub fn never_held(&self) -> &[u8] {
        self.bytes.get(self.held..).unwrap_or_default()
    }
}

/// The input of `period` the machine's three copies, as `memory` read them, hold: what two
/// of them of that period agree on, by `parts`' one taking; nothing where none do, as where
/// the drain was not made.
fn input_of(memory: &Memory, period: u64) -> Vec<u8> {
    let mut copies = [[0; INPUT_LEN]; COPIES];
    for (copy, id) in copies.iter_mut().zip(CopyId::ALL) {
        if let Ok(bytes) = <[u8; INPUT_LEN]>::try_from(memory.get(Name::Input(id))) {
            *copy = bytes;
        }
    }
    take(Tick::new(period), &copies).map_or_else(Vec::new, |input| input.typed().copied().collect())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
