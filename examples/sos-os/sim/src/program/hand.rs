//! A hand's write inside a program's entry: bytes put at a program's name from outside the
//! machine, right after a given count of the entry's writes, before the entry reads or
//! writes anything more. `records/briefs/132`, decided 6: a program's stage changed after
//! its fill and before its step writes it, and after its step and before the copy. As the
//! kernel's `hand`: not a write of the entry, not counted against its limit, no writer
//! checked.

use crate::Fault;
use sos_parts::program::Name;

/// A hand's write, asked for with a program's entry: after `after` of the entry's writes,
/// the bytes at `name` become `bytes`. After none, it lands before the entry reads anything.
/// Made only by [`ProgramHand::new`], which refuses bytes not of the place's length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramHand {
    after: usize,
    name: Name,
    bytes: Vec<u8>,
}

impl ProgramHand {
    /// The hand that puts `bytes` at `name` after `after` of the entry's writes, or
    /// `WrongLength` if the bytes are not the place's length.
    pub fn new(after: usize, name: Name, bytes: Vec<u8>) -> Result<ProgramHand, Fault> {
        if bytes.len() != name.place().length() {
            return Err(Fault::Program(
                sos_period::program::ProgramFault::WrongLength {
                    name,
                    length: bytes.len(),
                },
            ));
        }
        Ok(ProgramHand { after, name, bytes })
    }

    /// After how many of the entry's writes it lands.
    pub const fn after(&self) -> usize {
        self.after
    }

    /// The place it writes.
    pub const fn name(&self) -> Name {
        self.name
    }

    /// The bytes it puts there.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// What became of a hand or a landing asked for with a program's entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramHanded {
    /// None was asked for.
    NotAsked,
    /// It landed, changing the bytes at its place from `before` to `after`.
    Landed {
        /// The bytes there before.
        before: Vec<u8>,
        /// The bytes there after.
        after: Vec<u8>,
    },
    /// It did not land: the entry ended before the hand's count, or before the landing's
    /// piece was let in.
    NotLanded,
}

impl ProgramHanded {
    /// What became of a hand or a landing before the entry runs: not landed yet, or not
    /// asked for.
    pub(crate) const fn asked(asked: bool) -> ProgramHanded {
        if asked {
            ProgramHanded::NotLanded
        } else {
            ProgramHanded::NotAsked
        }
    }

    /// Whether it landed.
    pub const fn is_landed(&self) -> bool {
        matches!(self, ProgramHanded::Landed { .. })
    }
}
