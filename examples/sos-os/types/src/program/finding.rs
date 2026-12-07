//! Everything a program's scope can find, and the ids of a program's code and page tables.
//! `programs.md`, "The bare ring": its observers look at the rounds and the labels, and the
//! OS's members at its code and page tables.

use super::bytes::{join, split};
use crate::id::ID_LEN;
use crate::{CODE_AND_PAGE_TABLE, FINDING_LEN, OBSERVERS};

/// How many pieces of code a program has: its step and its ring's four observers, three
/// members and a coordinator (`programs.md`, "A program").
pub const PIECES: usize = 1 + OBSERVERS;

/// How many fixed things a program has: a piece of code and a page table of each piece.
pub const FIXED: usize = CODE_AND_PAGE_TABLE * PIECES;

// Every id fits its two bytes.
const _: () = assert!(FIXED <= 1 << 16);

/// A piece of code or a page table of a program: an index below [`FIXED`]. Which piece's,
/// and which of the two, `parts` says, as it says the kernel's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedId(usize);

impl FixedId {
    /// The id at this index, or `None` at or past [`FIXED`].
    pub const fn new(index: usize) -> Option<FixedId> {
        if index < FIXED {
            Some(FixedId(index))
        } else {
            None
        }
    }

    /// This id's index, below [`FIXED`].
    pub const fn index(self) -> usize {
        self.0
    }

    /// This id's byte form: its index, little-endian.
    pub const fn encode(&self) -> [u8; ID_LEN] {
        let [low, high, ..] = self.0.to_le_bytes();
        [low, high]
    }

    /// The id these bytes are, or `None` at or past [`FIXED`]. All zero is id 0.
    pub fn decode(bytes: &[u8; ID_LEN]) -> Option<FixedId> {
        FixedId::new(usize::from(u16::from_le_bytes(*bytes)))
    }
}

/// The tags of a program's findings: not zero and different from each other, as the
/// kernel's are held to, since no rule acts on which finding it was.
pub(crate) const ROUNDS_DIFFER: u8 = 0x11;
/// The tag of [`Finding::WrongLabel`].
pub(crate) const WRONG_LABEL: u8 = 0x12;
/// The tag of [`Finding::ResultMissing`].
pub(crate) const RESULT_MISSING: u8 = 0x13;
/// The tag of [`Finding::FixedDiffers`].
pub(crate) const FIXED_DIFFERS: u8 = 0x14;
/// The tag of [`Finding::ReferenceDiffers`].
pub(crate) const REFERENCE_DIFFERS: u8 = 0x15;

/// Everything that can be found in a program's scope: by its bare ring, of the rounds and
/// the labels; by the OS's members, of its code and page tables and their references. A
/// bare ring has no finding about the value's bytes: it does not look at them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    /// The four round numbers for the program are not all equal.
    RoundsDiffer,
    /// The slot for the round is not labelled for it.
    WrongLabel,
    /// The other slot is not labelled for the next round and this period: no step was
    /// done and copied.
    ResultMissing,
    /// A piece of the program's code or a page table is not my reference.
    FixedDiffers(FixedId),
    /// The reference of the member I check is not mine.
    ReferenceDiffers(FixedId),
}

impl Finding {
    /// This finding's byte form: a tag, an id or zeros, and a byte that is zero, the
    /// kernel's finding's length.
    pub fn encode(&self) -> [u8; FINDING_LEN] {
        let none = [0; ID_LEN];
        let (tag, id) = match *self {
            Finding::RoundsDiffer => (ROUNDS_DIFFER, none),
            Finding::WrongLabel => (WRONG_LABEL, none),
            Finding::ResultMissing => (RESULT_MISSING, none),
            Finding::FixedDiffers(fixed) => (FIXED_DIFFERS, fixed.encode()),
            Finding::ReferenceDiffers(fixed) => (REFERENCE_DIFFERS, fixed.encode()),
        };
        let head: [u8; 1 + ID_LEN] = join([tag], id);
        join(head, [0])
    }

    /// The finding these bytes are, or `None` if they are not exactly one finding's form.
    pub fn decode(bytes: &[u8; FINDING_LEN]) -> Option<Finding> {
        let (head, [last]): ([u8; 1 + ID_LEN], [u8; 1]) = split(*bytes);
        let ([tag], id): ([u8; 1], [u8; ID_LEN]) = split(head);
        if last != 0 {
            return None;
        }
        let none = id == [0; ID_LEN];
        match tag {
            ROUNDS_DIFFER if none => Some(Finding::RoundsDiffer),
            WRONG_LABEL if none => Some(Finding::WrongLabel),
            RESULT_MISSING if none => Some(Finding::ResultMissing),
            FIXED_DIFFERS => FixedId::decode(&id).map(Finding::FixedDiffers),
            REFERENCE_DIFFERS => FixedId::decode(&id).map(Finding::ReferenceDiffers),
            _ => None,
        }
    }
}
