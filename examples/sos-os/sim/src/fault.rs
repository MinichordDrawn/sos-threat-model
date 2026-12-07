//! What stops an entry, or the machine, short of its end. `standards.md`, "Never past a
//! fault": bytes that cannot be read as their place says, a view that cannot be made, a
//! write by anyone but its place's one writer, or a copy whose length is not its place's.
//! The entry makes no further write. Nothing here is a finding: findings are the rules'
//! and go into answers.
//!
//! The faults `period` finds while it runs an entry have the same names here, and
//! [`from_period`] gives each as the simulator's.

use crate::Piece;
use sos_parts::map::{Name, Writer};
use sos_types::PartId;

/// Why an entry made no further write, or why the clock did not move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A place the map gives is not inside memory. The map of `parts` has none.
    Unmapped(Name),
    /// Bytes whose length is not their place's. On a write, `length` is what was offered;
    /// on a read, what the reader needed. The map of `parts` gives no read of this.
    WrongLength {
        /// The place.
        name: Name,
        /// The length offered, or needed.
        length: usize,
    },
    /// A write by anyone but the place's one writer.
    Refused {
        /// Who tried to write.
        by: Writer,
        /// The place.
        name: Name,
    },
    /// A part's slots that do not make a view: a slot's bytes are not the part's size.
    NoView(PartId),
    /// An observer with no code or no page table in the scope's list of fixed things.
    NoFixed,
    /// A run of things read by name that did not come to its count. The counts in `types`
    /// and the tables in `parts` leave none.
    Count,
    /// The clock at its largest count, which has no next period.
    ClockAtEnd,
    /// The clock in period 0, boot, in which no piece is begun: at boot every answer, vote
    /// and stage's period holds period 0, and would read as this period's.
    Boot,
    /// A fault's change that was to land inside this user piece did not: the comparison
    /// did not let the piece in, so the fault was not put in, and its run judges nothing.
    NotLanded(Piece),
    /// The way in answered more bytes than the drain asked for: refused, and the drain
    /// stops. The simulator's device never does.
    AnsweredMore {
        /// What it answered.
        answered: usize,
    },
    /// A fault's change that was to land inside this user piece of a program's entry did
    /// not: the comparison did not let the piece in, so the fault was not put in, and its
    /// run judges nothing (`records/briefs/132`).
    ProgramNotLanded(sos_period::program::ProgramPiece),
    /// A fault `period` found in a program's piece, about a program's things.
    Program(sos_period::program::ProgramFault),
    /// A program's entry, or a program's thing, asked of a machine whose system has no
    /// program.
    NoProgram,
    /// A program's piece asked the store for what is the kernel's scope's alone: a write of
    /// a kernel's thing, a copy to one, or the way in. No piece of `period`'s does: the
    /// kernel's one write is made only as a kernel's piece.
    OutOfScope,
}

/// A fault `period` found, as the simulator's fault of the same name.
pub(crate) const fn from_period(fault: sos_period::Fault) -> Fault {
    match fault {
        sos_period::Fault::WrongLength { name, length } => Fault::WrongLength { name, length },
        sos_period::Fault::Refused { by, name } => Fault::Refused { by, name },
        sos_period::Fault::NoView(part) => Fault::NoView(part),
        sos_period::Fault::NoFixed => Fault::NoFixed,
        sos_period::Fault::Count => Fault::Count,
        sos_period::Fault::AnsweredMore { answered } => Fault::AnsweredMore { answered },
    }
}
