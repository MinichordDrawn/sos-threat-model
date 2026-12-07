//! The store a program's piece runs over, and the one write of a program's things.
//! `programs.md`, "Everything stored for a program", the column "Its one writer".
//!
//! A program's piece reads the kernel's scope's things it needs, the kernel's round, answers
//! and slots, through the store's face for the kernel's names, `Store`, and only reads them:
//! the kernel's one write takes a `Running` that only the kernel's pieces are run with, so no
//! program's piece can write a thing of the kernel's. Its own things it reads and writes
//! through [`ProgramStore`], by `parts`' names of a program, which lend no memory either: a
//! word read once, a small thing copied out twice, two fixed things compared where they lie,
//! a write and a copy. Every write and copy is held first, by [`write`] and [`copy`] here, to
//! the running piece's writer in its phase, as `parts`' map of a program says, and to the
//! place's length.
//!
//! The lengths are those of the simulator's packed run of a program's map, which every name
//! that lies inside one page of the machine's has there too (`parts`' `program::paged`); the
//! machine runs the program's pieces over its pages by the same rules
//! (`records/briefs/135`).

use super::entry::ProgramPiece;
use crate::Seen;
use sos_parts::paged::WORD_LEN;
use sos_parts::program::{Name, Writer};

/// What stops a program's piece from `period`'s side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramFault {
    /// Bytes whose length is not their place's.
    WrongLength {
        /// The place.
        name: Name,
        /// The length met.
        length: usize,
    },
    /// A write by a piece whose writer may not write the place in its phase.
    Refused {
        /// Who tried to write.
        by: Writer,
        /// The place.
        name: Name,
    },
}

/// What a program's piece needs of memory beyond the kernel's names: a program's own things,
/// as copies and answers, never a reference into memory.
pub trait ProgramStore: crate::Store {
    /// A fault of `period`'s about a program's things, as this store's stop.
    fn stop(fault: ProgramFault) -> Self::Stop;

    /// The thing of one word at `name`, a round number or the stage's period, read once.
    fn program_word(&self, name: Name) -> Result<[u8; WORD_LEN], Self::Stop>;

    /// Copies the small thing at `name` out into `into`, twice, and compares the two:
    /// [`Seen::There`] if they agree.
    fn program_twice(&self, name: Name, into: &mut [u8]) -> Result<Seen, Self::Stop>;

    /// Whether the two fixed things or references at `a` and `b` are equal, compared where
    /// they lie.
    fn program_equal(&self, a: Name, b: Name) -> Result<bool, Self::Stop>;

    /// Makes `writing`: its bytes at its place.
    fn program_write(&mut self, writing: Writing<'_>) -> Result<(), Self::Stop>;

    /// Makes `copying`: the bytes at its source written whole at its place.
    fn program_copy(&mut self, copying: Copying) -> Result<(), Self::Stop>;
}

/// A write of a program's thing the one write has let through. Only [`write`] makes one,
/// and it borrows its bytes.
#[derive(Debug)]
pub struct Writing<'b> {
    by: Writer,
    name: Name,
    bytes: &'b [u8],
}

impl<'b> Writing<'b> {
    /// Who writes.
    pub const fn by(&self) -> Writer {
        self.by
    }

    /// The place written.
    pub const fn name(&self) -> Name {
        self.name
    }

    /// The bytes written: the place's length.
    pub const fn bytes(&self) -> &'b [u8] {
        self.bytes
    }
}

/// A copy of a program's thing the one copy has let through. Only [`copy`] makes one.
#[derive(Debug)]
pub struct Copying {
    by: Writer,
    from: Name,
    to: Name,
}

impl Copying {
    /// Who writes.
    pub const fn by(&self) -> Writer {
        self.by
    }

    /// The place copied from.
    pub const fn from(&self) -> Name {
        self.from
    }

    /// The place written.
    pub const fn to(&self) -> Name {
        self.to
    }
}

/// The piece of a program being run, which every write of it is made as. Only `run` makes
/// one, and it is neither `Clone` nor `Copy`.
#[derive(Debug)]
pub(crate) struct Running {
    piece: ProgramPiece,
}

impl Running {
    /// The `Running` of `piece`: for `run` alone.
    pub(super) const fn of(piece: ProgramPiece) -> Running {
        Running { piece }
    }
}

/// The one-writer check for a program's thing: `piece` may write `name` only if its writer
/// may in its phase. Gives the writer, or `Refused`.
pub(super) fn one_writer(piece: ProgramPiece, name: Name) -> Result<Writer, ProgramFault> {
    let by = piece.writer();
    if name.written_by(piece.phase(), by) {
        Ok(by)
    } else {
        Err(ProgramFault::Refused { by, name })
    }
}

/// Writes `bytes` at `name` as the piece `running` is: the one-writer check, then the
/// length, then the store.
pub(super) fn write<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    name: Name,
    bytes: &[u8],
) -> Result<(), S::Stop> {
    let by = one_writer(running.piece, name).map_err(S::stop)?;
    if bytes.len() != name.place().length() {
        return Err(S::stop(ProgramFault::WrongLength {
            name,
            length: bytes.len(),
        }));
    }
    store.program_write(Writing { by, name, bytes })
}

/// Copies `from` to `to` as the piece `running` is: the one-writer check on `to`, then the
/// two held to one length, then the store.
pub(super) fn copy<S: ProgramStore>(
    store: &mut S,
    running: &Running,
    from: Name,
    to: Name,
) -> Result<(), S::Stop> {
    let by = one_writer(running.piece, to).map_err(S::stop)?;
    let length = from.place().length();
    if length != to.place().length() {
        return Err(S::stop(ProgramFault::WrongLength { name: to, length }));
    }
    store.program_copy(Copying { by, from, to })
}
