//! A program's entries and pieces, and a period with a program. `programs.md`, "A period,
//! with a program"; `records/briefs/130`, decided 5.
//!
//! Every entry of a program runs after the kernel's of its phase, and the kernel's scope's
//! entries are as built. The program's first look is, on H1, H2 and H3, the OS member's entry
//! for the program's code and page tables and then the program's member, and on H0 the
//! program's coordinator; its work is its step on [`STEP_HART`]; its second look its four
//! observers; and in the vote, the record and each repair, each hart's entry for the kernel's
//! scope comes first and the program's is an entry of its own after it, so an entry cut
//! short costs the program alone. [`with_a_program`] gives them all in that order, a
//! function and nothing stored. A program's repair on a member's hart is the member's
//! references and then the hart's kernel's piece: the member's own domain is entered once
//! in the slice, for its step 4 and its references, and the kernel's piece follows that
//! one call (`records/briefs/135`).
//!
//! A piece of a program's entry is named by what it is, [`ProgramPiece`], and its writer and
//! its domain are worked out from it: a kernel's piece writes as its hart's kernel, in that
//! kernel, the OS member's as that member, in its own domain, an observer of the program's
//! ring as that observer and the step as the step, each in the program's domain of that
//! piece. [`ScopedPiece`] is a piece of either scope, what a hart's kernel walks through a
//! slice.

use crate::{schedule, Entry, Piece as KernelPiece};
use sos_parts::domain::Domain;
use sos_parts::program::{Piece, Writer, STEP_HART};
use sos_types::{Hart, Phase, Seat, Third};

/// One entry of a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramEntry {
    /// The OS member's entry for the program, in the program's first look: its code and page
    /// tables against the member's references.
    About(Third),
    /// The first look of the observer of the program's ring in this seat.
    FirstLook(Seat),
    /// The program's doing: the kernel's check and fill, the step, and the kernel's copy.
    Doing,
    /// The second look of the observer of the program's ring in this seat.
    SecondLook(Seat),
    /// A hart's vote for the program.
    Vote(Hart),
    /// A hart's record for the program.
    Record(Hart),
    /// A hart's repair for the program, after the kernel's in the same slice.
    Repair(Hart),
}

impl ProgramEntry {
    /// The phase this entry runs in: its slice is the program's, after the kernel's of the
    /// same phase.
    pub const fn phase(self) -> Phase {
        match self {
            ProgramEntry::About(_) | ProgramEntry::FirstLook(_) => Phase::FirstLook,
            ProgramEntry::Doing => Phase::Work,
            ProgramEntry::SecondLook(_) => Phase::SecondLook,
            ProgramEntry::Vote(_) => Phase::Vote,
            ProgramEntry::Record(_) => Phase::Record,
            ProgramEntry::Repair(_) => Phase::Repair,
        }
    }

    /// The hart this entry runs on.
    pub const fn hart(self) -> Hart {
        match self {
            ProgramEntry::About(member) => Seat::Member(member).hart(),
            ProgramEntry::FirstLook(seat) | ProgramEntry::SecondLook(seat) => seat.hart(),
            ProgramEntry::Doing => STEP_HART,
            ProgramEntry::Vote(hart) | ProgramEntry::Record(hart) | ProgramEntry::Repair(hart) => {
                hart
            }
        }
    }

    /// The first piece of this entry, which every run of it begins with.
    pub const fn first_piece(self) -> ProgramPiece {
        match self {
            ProgramEntry::About(member) => ProgramPiece::About(member),
            ProgramEntry::FirstLook(seat) => ProgramPiece::FirstLook(seat),
            ProgramEntry::Doing => ProgramPiece::CheckAndFill,
            ProgramEntry::SecondLook(seat) => ProgramPiece::SecondLook(seat),
            ProgramEntry::Vote(hart) => ProgramPiece::Vote(hart),
            ProgramEntry::Record(hart) => ProgramPiece::Record(hart),
            // On a member's hart the member's references come first, in its own domain,
            // right after its step 4 of the kernel's scope, so that the machine enters that
            // domain once in the slice and its kernel's piece follows the one call
            // (`records/briefs/135`); on H0, which carries no member, the kernel's piece.
            ProgramEntry::Repair(hart) => match hart.seat() {
                Seat::Member(member) => ProgramPiece::References(member),
                Seat::Coordinator => ProgramPiece::Repair(hart),
            },
        }
    }
}

/// How a program's step said it was done: by its one call, taken in the first half of its
/// slice or after it. `programs.md`, "A period, with a program": the call is taken only in
/// the first half, since the kernel's copy and its comparison of the rows are of fixed size
/// and the second half is theirs. A later call is refused, and the result is missing. On
/// the machine the kernel reads it from the clock at the call; the simulator says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// The call came in the first half of the step's slice: the copy is made.
    InFirstHalf,
    /// The call came after the first half: refused, and nothing is copied.
    Late,
}

/// One piece of a program's entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgramPiece {
    /// The OS member's entry for the program, its one piece, in the member's domain.
    About(Third),
    /// The first look of the observer of the program's ring in this seat.
    FirstLook(Seat),
    /// The doing's first piece: the step's hart's kernel's permits, what is shown, its check
    /// before the step, and the fill: the body, the head, and the stage's period last.
    CheckAndFill,
    /// The doing's second piece: the program's step.
    Step,
    /// The doing's third piece: the kernel's copy of the body into the slot, on the step's
    /// call, as it came.
    Copy(Call),
    /// The second look of the observer of the program's ring in this seat.
    SecondLook(Seat),
    /// A hart's vote for the program.
    Vote(Hart),
    /// A hart's record for the program.
    Record(Hart),
    /// A repair's piece for the program, the hart's kernel's, its last: its round number,
    /// then the code and page tables of the pieces it enters. On H0 the repair's one piece.
    Repair(Hart),
    /// A repair's first piece for the program on a member's hart: this OS member's
    /// references of the program's things, in the member's domain.
    References(Third),
}

impl ProgramPiece {
    /// The entry this piece is of.
    pub const fn entry(self) -> ProgramEntry {
        match self {
            ProgramPiece::About(member) => ProgramEntry::About(member),
            ProgramPiece::FirstLook(seat) => ProgramEntry::FirstLook(seat),
            ProgramPiece::CheckAndFill | ProgramPiece::Step | ProgramPiece::Copy(_) => {
                ProgramEntry::Doing
            }
            ProgramPiece::SecondLook(seat) => ProgramEntry::SecondLook(seat),
            ProgramPiece::Vote(hart) => ProgramEntry::Vote(hart),
            ProgramPiece::Record(hart) => ProgramEntry::Record(hart),
            ProgramPiece::Repair(hart) => ProgramEntry::Repair(hart),
            ProgramPiece::References(member) => ProgramEntry::Repair(Seat::Member(member).hart()),
        }
    }

    /// The phase this piece runs in: its entry's.
    pub const fn phase(self) -> Phase {
        self.entry().phase()
    }

    /// The hart this piece runs on: its entry's.
    pub const fn hart(self) -> Hart {
        self.entry().hart()
    }

    /// The domain this piece runs in, the one its writer writes from: the OS member's entry
    /// for the program and its references in that member's own domain; an observer of the
    /// program's ring and its step each in the program's domain of that piece; and every
    /// kernel's piece in its hart's kernel (`records/briefs/135`).
    pub const fn domain(self) -> Domain {
        match self {
            ProgramPiece::About(member) | ProgramPiece::References(member) => {
                Domain::Observer(Seat::Member(member))
            }
            ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                Domain::Program(Piece::Observer(seat))
            }
            ProgramPiece::Step => Domain::Program(Piece::Step),
            ProgramPiece::CheckAndFill
            | ProgramPiece::Copy(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_)
            | ProgramPiece::Repair(_) => Domain::HartKernel(self.hart()),
        }
    }

    /// Who this piece writes as, worked out from the piece alone.
    pub const fn writer(self) -> Writer {
        match self {
            ProgramPiece::About(member) | ProgramPiece::References(member) => {
                Writer::Member(member)
            }
            ProgramPiece::FirstLook(seat) | ProgramPiece::SecondLook(seat) => {
                Writer::Observer(seat)
            }
            ProgramPiece::Step => Writer::Step,
            ProgramPiece::CheckAndFill
            | ProgramPiece::Copy(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_)
            | ProgramPiece::Repair(_) => Writer::Kernel(self.entry().hart()),
        }
    }

    /// The piece that follows this one in its entry, when it says its entry goes on: the
    /// step after the check and fill, and its hart's kernel's repair after an OS member's
    /// references. The copy follows the step only on the step's call, which whoever runs the
    /// entry takes and says how it came.
    pub const fn next(self) -> Option<ProgramPiece> {
        match self {
            ProgramPiece::CheckAndFill => Some(ProgramPiece::Step),
            ProgramPiece::References(member) => {
                Some(ProgramPiece::Repair(Seat::Member(member).hart()))
            }
            ProgramPiece::Repair(_)
            | ProgramPiece::About(_)
            | ProgramPiece::FirstLook(_)
            | ProgramPiece::Step
            | ProgramPiece::Copy(_)
            | ProgramPiece::SecondLook(_)
            | ProgramPiece::Vote(_)
            | ProgramPiece::Record(_) => None,
        }
    }
}

/// An entry of a period with a program: the kernel's scope's, as built, or the program's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scoped {
    /// An entry of the kernel's scope.
    Kernel(Entry),
    /// An entry of the program's.
    Program(ProgramEntry),
}

impl Scoped {
    /// The phase it runs in: its scope's entry's.
    pub const fn phase(self) -> Phase {
        match self {
            Scoped::Kernel(entry) => entry.phase(),
            Scoped::Program(entry) => entry.phase(),
        }
    }

    /// The hart it runs on: its scope's entry's.
    pub const fn hart(self) -> Hart {
        match self {
            Scoped::Kernel(entry) => entry.hart(),
            Scoped::Program(entry) => entry.hart(),
        }
    }

    /// Its first piece, which every run of it begins with.
    pub const fn first_piece(self) -> ScopedPiece {
        match self {
            Scoped::Kernel(entry) => ScopedPiece::Kernel(entry.first_piece()),
            Scoped::Program(entry) => ScopedPiece::Program(entry.first_piece()),
        }
    }
}

/// A piece of an entry of either scope: what a hart's kernel walks through a slice
/// (`records/briefs/135`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedPiece {
    /// A piece of the kernel's scope.
    Kernel(KernelPiece),
    /// A piece of the program's.
    Program(ProgramPiece),
}

impl ScopedPiece {
    /// The entry it is of.
    pub const fn entry(self) -> Scoped {
        match self {
            ScopedPiece::Kernel(piece) => Scoped::Kernel(piece.entry()),
            ScopedPiece::Program(piece) => Scoped::Program(piece.entry()),
        }
    }

    /// The hart it runs on.
    pub const fn hart(self) -> Hart {
        match self {
            ScopedPiece::Kernel(piece) => piece.hart(),
            ScopedPiece::Program(piece) => piece.hart(),
        }
    }

    /// The domain it runs in.
    pub const fn domain(self) -> Domain {
        match self {
            ScopedPiece::Kernel(piece) => piece.domain(),
            ScopedPiece::Program(piece) => piece.domain(),
        }
    }

    /// The piece that follows it in its entry, when it says its entry goes on: its own
    /// scope's piece's next. A program's copy follows its step only on the step's call.
    pub const fn next(self) -> Option<ScopedPiece> {
        match self {
            ScopedPiece::Kernel(piece) => match piece.next() {
                Some(next) => Some(ScopedPiece::Kernel(next)),
                None => None,
            },
            ScopedPiece::Program(piece) => match piece.next() {
                Some(next) => Some(ScopedPiece::Program(next)),
                None => None,
            },
        }
    }
}

/// Every entry of a period with a program, in order: the kernel's schedule, as built, with
/// the program's entries in it where `programs.md`, "A period, with a program", puts them.
/// After the kernel's first looks, the OS members' entries for the program and the
/// program's four first looks; after the kernel's doings, the program's; after the kernel's
/// second looks, the program's four; and in the vote, the record and the repair, each
/// hart's entry for the program right after its entry for the kernel's scope.
pub fn with_a_program() -> impl Iterator<Item = Scoped> {
    schedule().flat_map(|entry| {
        let after: [Option<ProgramEntry>; AFTER] = match entry {
            Entry::FirstLook(seat) if seat == LAST_SEAT => {
                let mut after = [None; AFTER];
                let program = Third::ALL
                    .map(ProgramEntry::About)
                    .into_iter()
                    .chain(Seat::ALL.map(ProgramEntry::FirstLook));
                for (to, from) in after.iter_mut().zip(program) {
                    *to = Some(from);
                }
                after
            }
            Entry::Doing(doing) if Some(doing) == last_doing() => one(ProgramEntry::Doing),
            Entry::SecondLook(seat) if seat == LAST_SEAT => {
                let mut after = [None; AFTER];
                for (to, from) in after.iter_mut().zip(Seat::ALL) {
                    *to = Some(ProgramEntry::SecondLook(from));
                }
                after
            }
            Entry::Vote(hart) => one(ProgramEntry::Vote(hart)),
            Entry::Record(hart) => one(ProgramEntry::Record(hart)),
            Entry::Repair(hart) => one(ProgramEntry::Repair(hart)),
            Entry::Drain
            | Entry::FirstLook(_)
            | Entry::Doing(_)
            | Entry::Send
            | Entry::SecondLook(_) => [None; AFTER],
        };
        core::iter::once(Scoped::Kernel(entry))
            .chain(after.into_iter().flatten().map(Scoped::Program))
    })
}

/// The last observer of the kernel's ring in seat order, after whose look the program's
/// entries of that phase come.
const LAST_SEAT: Seat = {
    let [.., last] = Seat::ALL;
    last
};

/// How many program entries come after one kernel's at most: the OS members' three and the
/// program's four first looks, after the kernel's last first look.
const AFTER: usize = sos_types::MEMBERS + sos_types::OBSERVERS;

/// The last doing of the kernel's work, after which the program's doing comes.
fn last_doing() -> Option<sos_parts::tables::Doing> {
    sos_parts::tables::Doing::all().last()
}

/// One program entry after a kernel's.
const fn one(entry: ProgramEntry) -> [Option<ProgramEntry>; AFTER] {
    let mut after = [None; AFTER];
    after[0] = Some(entry);
    after
}
