//! A hart that stops sends nothing: the reason it stops for, as four registers, and those
//! four read back into the reason, as far as they hold it. `edge.md`, "The device, and its
//! hart": every stop a kernel's own code makes on its stack ends in one routine, which loads
//! four registers and waits for ever, a number for the kind of stop and three words; they
//! are read from outside the machine, by the tool beside it.
//!
//! [`registers`] is a total function of every reason, `stop::Why`: the number says which
//! reason and which kind of it, from the one table, [`Kind`]; the words are what that
//! reason carries, by the shape its row gives. For a trap, its cause, place and value; for
//! a stop the kernel's code decides, the three words it carries; for a panic, the place in
//! the code. What does not fit is lost: a panic's message, a reading, the store's own
//! reason, and everything of a reason only boot stops for but which reason it is. A boot's
//! reason never reaches the routine: boot stops with its line. The function is total all
//! the same, so no reason the stop is handed is left without a number.
//!
//! [`read`] is the second function: four registers back into the reason, as a [`Kept`], or
//! `None` where they hold no reason, a number that is no row or a word its row does not
//! carry that is not zero. The tool beside the machine reads a stopped hart with it.

use crate::begin::{Unbegun, Words};
use crate::first_table::ENTERED;
use crate::instruction::Register;
use crate::loaded::Absent;
use crate::mode::User;
use crate::stop::Why;
use core::fmt;
use sos_pages::store;
use sos_period::program::ProgramFault;
use sos_period::Fault;

/// The four registers the silent stop loads, named once: `t3` the number, and `t4`, `t5` and
/// `t6` the three words. The routine is handed the four in the C convention's first four
/// registers, [`HANDED_IN`], and copies each into its own here, so where the reason lies is
/// the routine's own act, which the first code page's design holds, and not what a caller
/// left. The routine's assembly takes their numbers from here, the design of the page names
/// them from here, and the tool beside the machine reads them from here.
pub const REGISTERS: [Register; 4] = [Register::T3, Register::T4, Register::T5, Register::T6];

/// The registers the silent stop is handed the four in, in order: the C convention's first
/// four, `a0` to `a3`, as [`Routine`] lays its four words.
pub const HANDED_IN: [Register; 4] = [Register::A0, Register::A1, Register::A2, Register::A3];

/// One of the four words the silent stop is handed, laid as a register's word alone. Made
/// only by [`Registers::loaded`], from a reason's four registers, so the routine is handed
/// nothing a reason did not give.
///
/// ```compile_fail,E0423
/// let word = sos_kernel::silent::Loaded(0x0601);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loaded(u64);

/// The silent stop, as a kernel has it: handed the four words in `a0` to `a3`, the number
/// first, and never coming back. A kernel holds its routine to this type, so it is handed
/// four words a reason gave and nothing else.
pub type Routine = extern "C" fn(Loaded, Loaded, Loaded, Loaded) -> !;

/// The four registers a stopped hart leaves its reason in: a number, which says which reason
/// and which kind of it, and three words. Made only by [`registers`], from a reason, so the
/// routine is handed none of any other making.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registers {
    /// Which reason, and which kind of it: a row's number of [`Kind`].
    number: u64,
    /// The three words the reason carries, by its row's shape.
    words: [u64; 3],
}

impl Registers {
    /// The number: which reason, and which kind of it.
    pub const fn number(&self) -> u64 {
        self.number
    }

    /// The three words.
    pub const fn words(&self) -> [u64; 3] {
        self.words
    }

    /// The four, in the order the routine loads them: the number, then the three words.
    pub const fn four(&self) -> [u64; 4] {
        let [first, second, third] = self.words;
        [self.number, first, second, third]
    }

    /// The four as the words the silent stop is handed, in its order.
    pub const fn loaded(&self) -> [Loaded; 4] {
        let [number, first, second, third] = self.four();
        [Loaded(number), Loaded(first), Loaded(second), Loaded(third)]
    }
}

/// How a row's three words are read: what the reason of that row carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// None: all three are zero.
    Bare,
    /// A trap's cause, the place it was at, and the value the machine gives with it.
    Trap,
    /// The three words of a piece: its entry, its place in its entry, and its period.
    Piece,
    /// A user domain's place among the user domains, or every bit set where it has none;
    /// the other two zero.
    User,
    /// A panic's place in the code: where its file's name lies as linked, that name's
    /// length, and its line in the top half of the third word over its column.
    Panic,
}

/// The table of rows, said once: each kind of stop's name, its number and its shape, given
/// to the enum [`Kind`], its list [`Kind::ALL`], and its two functions, [`Kind::number`] and
/// [`Kind::shape`]. A number's high byte says which reason, and its low byte which kind of
/// it. No row is numbered zero.
macro_rules! table {
    ($($(#[doc = $doc:literal])+ $kind:ident = $number:literal, $shape:ident;)+) => {
        /// Which reason a hart stopped for, and which kind of it: one row of the table.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Kind {
            $($(#[doc = $doc])+ $kind,)+
        }

        impl Kind {
            /// Every row of the table, in its order.
            pub const ALL: [Kind; [$($number),+].len()] = [$(Kind::$kind),+];

            /// This row's number.
            pub const fn number(self) -> u64 {
                match self {
                    $(Kind::$kind => $number,)+
                }
            }

            /// How this row's words are read.
            pub const fn shape(self) -> Shape {
                match self {
                    $(Kind::$kind => Shape::$shape,)+
                }
            }
        }
    };
}

table! {
    /// The firmware refused to shut the machine down, asked at the end of the run H0's send
    /// asked.
    RefusedShutDown = 0x0201, Bare;
    /// The firmware refused to set the timer.
    RefusedTimer = 0x0301, Bare;
    /// The console refused a row of the send.
    RefusedConsole = 0x0401, Bare;
    /// The kernel's pages could not be made.
    NoPages = 0x0501, Bare;
    /// A trap the kernel does not expect.
    Trap = 0x0601, Trap;
    /// Words between two pieces that name no piece.
    UnbegunNoPiece = 0x0701, Piece;
    /// Words between two pieces that name an entry's first piece, which only an edge begins.
    UnbegunFirstPiece = 0x0702, Piece;
    /// Words between two pieces ahead of the clock: the reading is lost.
    UnbegunAhead = 0x0703, Piece;
    /// No way into a user domain.
    NoWayIn = 0x0801, User;
    /// The store stopped a piece: a place outside the memory. The name is lost.
    StoppedOutside = 0x0901, Piece;
    /// The store stopped a piece: a place `write` refused. The name is lost.
    StoppedRefused = 0x0902, Piece;
    /// The store stopped a piece: a copy from a place that meets its own. The name is lost.
    StoppedMeet = 0x0903, Piece;
    /// The store stopped a piece: bytes not of their place's length. The name and the
    /// length are lost.
    StoppedWrongLength = 0x0904, Piece;
    /// The store stopped a piece: a write by a writer that may not. The writer and the name
    /// are lost.
    StoppedWriter = 0x0905, Piece;
    /// The store stopped a piece: a part's slots that make no view. The part is lost.
    StoppedNoView = 0x0906, Piece;
    /// The store stopped a piece: an observer with no code or table among the fixed things.
    StoppedNoFixed = 0x0907, Piece;
    /// The store stopped a piece: a run of things that did not come to its count.
    StoppedCount = 0x0908, Piece;
    /// The drain's way in answered more than was asked (`edge.md`, "The device, and its
    /// hart"). The count answered is lost.
    StoppedAnsweredMore = 0x0909, Piece;
    /// The drain's way in gave no count: the firmware refused the read, or the drain's bytes
    /// had no place to be handed at (`edge.md`, "The device, and its hart";
    /// `records/briefs/113`).
    StoppedUnanswered = 0x090A, Piece;
    /// A user program's pages could not be read where the kernel looked.
    ProgramUnread = 0x0A01, User;
    /// A user program is not in its pages: no image there.
    ProgramNoImage = 0x0A02, User;
    /// A panic, at a place in the code. Its message is lost.
    Panic = 0x0B01, Panic;
    /// A panic with no place the language says. Its message is lost.
    PanicNowhere = 0x0B02, Bare;
    /// The clock named an entry the schedule does not hold.
    Unscheduled = 0x0C01, Bare;
    /// Boot's alone: it could not fill a name's place. The name is lost.
    RefusedFill = 0x1001, Bare;
    /// Boot's alone: it could not copy to a reference. The reference is lost.
    RefusedReference = 0x1101, Bare;
    /// Boot's alone: it could not build the page tables. Why is lost.
    RefusedTable = 0x1201, Bare;
    /// Boot's alone: the firmware handed it a hart's number the data does not hold, lost.
    Unheld = 0x1301, Bare;
    /// Boot's alone: the machine's description lies in a block of pages, at a place lost.
    DescriptionInPages = 0x1401, Bare;
    /// Boot's alone: the machine's description lies among the places of a page, at a place
    /// lost.
    DescriptionAmongPlaces = 0x1501, Bare;
    /// Boot's alone: a hart's kernel's routine has no place. The hart is lost.
    NoRoutine = 0x1601, Bare;
    /// Boot's alone: the firmware did not start a hart. The hart and the answer are lost.
    RefusedStart = 0x1701, Bare;
    /// Boot's alone: a hart's kernel is not as designed where it lies. Where is lost.
    KernelNotAsDesigned = 0x1801, Bare;
    /// Boot's alone: an image is not as built. The image and its numbers are lost.
    ImageNotAsBuilt = 0x1901, Bare;
    /// Boot's alone: boot's stack ran past its pages. Where is lost.
    StackPastItsPages = 0x1A01, Bare;
}

/// The four registers for `why`: its row's number, and the words its row carries. Total: a
/// reason that cannot be made does not compile, and every one has a row.
pub fn registers(why: &Why) -> Registers {
    let kind = kind_of(why);
    let words = match why {
        Why::Trap { cause, at, value } => [*cause, *at, *value],
        Why::Unbegun(words, _) | Why::Stopped(words, _) => piece(words),
        Why::NoWayIn(user) | Why::ProgramNotLaid { user, .. } => [user_word(*user), 0, 0],
        Why::Panic { at: Some(at), .. } => [
            wide(at.file().as_ptr().addr()),
            wide(at.file().len()),
            u64::from(at.line()) << HALF | u64::from(at.column()),
        ],
        _ => [0; 3],
    };
    Registers {
        number: kind.number(),
        words,
    }
}

/// A reason as four registers hold it: its row, and what of it its row's shape keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// A row whose shape carries nothing: the kind alone.
    Bare(Kind),
    /// A trap: its cause, the place it was at, and the value the machine gave.
    Trap {
        /// Why it trapped, as `scause` held it.
        cause: u64,
        /// Where it was, as `sepc` held it.
        at: u64,
        /// The value, as `stval` held it.
        value: u64,
    },
    /// A row of a piece: its kind, and the piece's three words.
    Piece {
        /// Which row.
        kind: Kind,
        /// The entry's place in the schedule.
        entry: u64,
        /// The piece's place in its entry.
        place: u64,
        /// The period it runs in.
        period: u64,
    },
    /// A row of a user domain: its kind, and the domain's place among the user domains, or
    /// none where it had none.
    User {
        /// Which row.
        kind: Kind,
        /// The domain's place among `Domain::entered`.
        user: Option<usize>,
    },
    /// A panic at a place in the code.
    Panic {
        /// Where its file's name lies, as linked.
        file: u64,
        /// How many bytes that name is.
        length: u64,
        /// Its line.
        line: u32,
        /// Its column.
        column: u32,
    },
}

/// Four registers, `four`, as the routine loads them, the number first, read back into the
/// reason as far as they hold it; `None` where they hold no reason.
pub fn read(four: [u64; 4]) -> Option<Kept> {
    let [number, first, second, third] = four;
    let kind = Kind::ALL.into_iter().find(|kind| kind.number() == number)?;
    match kind.shape() {
        Shape::Bare => (four == [number, 0, 0, 0]).then_some(Kept::Bare(kind)),
        Shape::Trap => Some(Kept::Trap {
            cause: first,
            at: second,
            value: third,
        }),
        Shape::Piece => Some(Kept::Piece {
            kind,
            entry: first,
            place: second,
            period: third,
        }),
        Shape::User => {
            let user = match first {
                NO_PLACE => None,
                place => Some(usize::try_from(place).ok().filter(|at| *at < ENTERED)?),
            };
            (second == 0 && third == 0).then_some(Kept::User { kind, user })
        }
        Shape::Panic => Some(Kept::Panic {
            file: first,
            length: second,
            line: u32::try_from(third >> HALF).ok()?,
            column: u32::try_from(third & LOW_HALF).ok()?,
        }),
    }
}

impl Kind {
    /// What this row says, as a person reads a stopped hart.
    const fn said(self) -> &'static str {
        match self {
            Kind::RefusedShutDown => "the firmware refused to shut the machine down",
            Kind::RefusedTimer => "the firmware refused to set the timer",
            Kind::RefusedConsole => "the console refused a row",
            Kind::NoPages => "the kernel's pages could not be made",
            Kind::Trap => "a trap",
            Kind::UnbegunNoPiece => "words that name no piece",
            Kind::UnbegunFirstPiece => {
                "words that name an entry's first piece, which only an edge begins"
            }
            Kind::UnbegunAhead => "words ahead of the clock, the reading lost",
            Kind::NoWayIn => "no way into a user domain",
            Kind::StoppedOutside => "the store stopped a piece: a place outside the memory",
            Kind::StoppedRefused => "the store stopped a piece: a place write refused",
            Kind::StoppedMeet => "the store stopped a piece: a copy from a place that meets it",
            Kind::StoppedWrongLength => {
                "the store stopped a piece: bytes not of their place's length"
            }
            Kind::StoppedWriter => "the store stopped a piece: a writer that may not write",
            Kind::StoppedNoView => "the store stopped a piece: a part's slots that make no view",
            Kind::StoppedNoFixed => "the store stopped a piece: an observer with no fixed thing",
            Kind::StoppedCount => "the store stopped a piece: a run that missed its count",
            Kind::StoppedAnsweredMore => "the way in answered more than the drain asked",
            Kind::StoppedUnanswered => "the firmware gave the drain no count",
            Kind::ProgramUnread => "a program's pages could not be read",
            Kind::ProgramNoImage => "a program is not in its pages: no image there",
            Kind::Panic => "panicked",
            Kind::PanicNowhere => "panicked, at no place the language says, its message lost",
            Kind::Unscheduled => "the clock named an entry the schedule does not hold",
            Kind::RefusedFill => "boot's alone: boot could not fill a name",
            Kind::RefusedReference => "boot's alone: boot could not copy to a reference",
            Kind::RefusedTable => "boot's alone: boot could not build the page tables",
            Kind::Unheld => "boot's alone: a hart's number the data does not hold",
            Kind::DescriptionInPages => {
                "boot's alone: the machine's description in a block of pages"
            }
            Kind::DescriptionAmongPlaces => {
                "boot's alone: the machine's description among a block's places"
            }
            Kind::NoRoutine => "boot's alone: a hart's kernel's routine has no place",
            Kind::RefusedStart => "boot's alone: the firmware did not start a hart",
            Kind::KernelNotAsDesigned => "boot's alone: a hart's kernel is not as designed",
            Kind::ImageNotAsBuilt => "boot's alone: an image is not as built",
            Kind::StackPastItsPages => "boot's alone: boot's stack ran past its pages",
        }
    }
}

impl fmt::Display for Kept {
    /// The reason as the four registers keep it, in one line: the row, and what of the
    /// reason its words hold, a trap's cause by name.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Kept::Bare(kind) => write!(out, "{}", kind.said()),
            Kept::Trap { cause, at, value } => match crate::cause::named(cause) {
                Some(crate::cause::Cause {
                    name,
                    on_address: true,
                }) => write!(
                    out,
                    "trap: {name} on address {value:#x}, running at {at:#x}"
                ),
                Some(crate::cause::Cause { name, .. }) => {
                    write!(out, "trap: {name}, value {value:#x}, running at {at:#x}")
                }
                None => write!(
                    out,
                    "trap: cause {cause:#x}, value {value:#x}, running at {at:#x}"
                ),
            },
            Kept::Piece {
                kind,
                entry,
                place,
                period,
            } => write!(
                out,
                "{}: entry {entry}, place {place}, period {period}",
                kind.said()
            ),
            Kept::User {
                kind,
                user: Some(user),
            } => write!(out, "{}: user domain {user}", kind.said()),
            Kept::User { kind, user: None } => write!(out, "{}: a user domain", kind.said()),
            Kept::Panic {
                file,
                length,
                line,
                column,
            } => write!(
                out,
                "panicked at line {line}, column {column}, of the file whose name lies at \
                 {file:#x}, {length} bytes; its message lost"
            ),
        }
    }
}

/// Every reason's row, by what it is: the one match from reasons to rows. Each kind of a
/// reason is its own row.
const fn kind_of(why: &Why) -> Kind {
    match why {
        Why::Unscheduled => Kind::Unscheduled,
        Why::RefusedShutDown => Kind::RefusedShutDown,
        Why::RefusedTimer => Kind::RefusedTimer,
        Why::RefusedConsole => Kind::RefusedConsole,
        Why::NoPages => Kind::NoPages,
        Why::Trap { .. } => Kind::Trap,
        Why::Unbegun(_, Unbegun::NoPiece) => Kind::UnbegunNoPiece,
        Why::Unbegun(_, Unbegun::FirstPiece) => Kind::UnbegunFirstPiece,
        Why::Unbegun(_, Unbegun::Ahead { .. }) => Kind::UnbegunAhead,
        Why::NoWayIn(_) => Kind::NoWayIn,
        // A place of a program's thing, as of the kernel's scope's: the name is lost either
        // way, and the row is the same.
        Why::Stopped(_, store::Stop::Outside(_) | store::Stop::ProgramOutside(_)) => {
            Kind::StoppedOutside
        }
        Why::Stopped(_, store::Stop::Refused(_) | store::Stop::ProgramRefused(_)) => {
            Kind::StoppedRefused
        }
        Why::Stopped(_, store::Stop::Meet(_) | store::Stop::ProgramMeet(_)) => Kind::StoppedMeet,
        Why::Stopped(
            _,
            store::Stop::Period(Fault::WrongLength { .. })
            | store::Stop::Program(ProgramFault::WrongLength { .. }),
        ) => Kind::StoppedWrongLength,
        Why::Stopped(
            _,
            store::Stop::Period(Fault::Refused { .. })
            | store::Stop::Program(ProgramFault::Refused { .. }),
        ) => Kind::StoppedWriter,
        Why::Stopped(_, store::Stop::Period(Fault::NoView(_))) => Kind::StoppedNoView,
        Why::Stopped(_, store::Stop::Period(Fault::NoFixed)) => Kind::StoppedNoFixed,
        Why::Stopped(_, store::Stop::Period(Fault::Count)) => Kind::StoppedCount,
        Why::Stopped(_, store::Stop::Period(Fault::AnsweredMore { .. })) => {
            Kind::StoppedAnsweredMore
        }
        Why::Stopped(_, store::Stop::Unanswered) => Kind::StoppedUnanswered,
        Why::ProgramNotLaid {
            absent: Absent::Unread,
            ..
        } => Kind::ProgramUnread,
        Why::ProgramNotLaid {
            absent: Absent::NoImage,
            ..
        } => Kind::ProgramNoImage,
        Why::Panic { at: Some(_), .. } => Kind::Panic,
        Why::Panic { at: None, .. } => Kind::PanicNowhere,
        Why::RefusedFill(_) => Kind::RefusedFill,
        Why::RefusedReference(_) => Kind::RefusedReference,
        Why::RefusedTable(_) => Kind::RefusedTable,
        Why::Unheld(_) => Kind::Unheld,
        Why::DescriptionInPages { .. } => Kind::DescriptionInPages,
        Why::DescriptionAmongPlaces { .. } => Kind::DescriptionAmongPlaces,
        Why::NoRoutine(_) => Kind::NoRoutine,
        Why::RefusedStart { .. } => Kind::RefusedStart,
        Why::KernelNotAsDesigned { .. } => Kind::KernelNotAsDesigned,
        Why::ImageNotAsBuilt { .. } => Kind::ImageNotAsBuilt,
        Why::StackPastItsPages { .. } => Kind::StackPastItsPages,
    }
}

/// The words of a piece, as three.
const fn piece(words: &Words) -> [u64; 3] {
    [words.entry.get(), words.place.get(), words.period.get()]
}

/// The word for `user`: its place among the user domains, or every bit set where it has
/// none, which `parts` never gives a user domain, as the stop's line says it.
fn user_word(user: User) -> u64 {
    user.number().map_or(NO_PLACE, wide)
}

/// The word of a user domain that has no place among the user domains: every bit set.
const NO_PLACE: u64 = u64::MAX;

/// How many bits a panic's column takes of the third word, below its line.
const HALF: u32 = 32;

/// The bits of the third word that hold a panic's column.
const LOW_HALF: u64 = 0xFFFF_FFFF;

/// A number of the machine's, which is 64 bits wide, as a register holds it. It compiles only
/// where an address is 64 bits wide, as on the machine and the host, so nothing is cut.
const fn wide(number: usize) -> u64 {
    u64::from_le_bytes(number.to_le_bytes())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
