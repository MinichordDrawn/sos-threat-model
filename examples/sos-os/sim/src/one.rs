//! One single fault, as a typed value: what it is, where it lands, and how many clean
//! periods come before it. `protocol.md`, "What one fault is"; `simulator.md`, "The
//! faults", the faults and where they land.
//!
//! Every way an owner does wrong is a value of its own type, so a fault the page does not
//! name cannot be written: a step leaves one of four things, an observer gives each hart
//! one of four answers at the look it does wrong in, a member spoils at least one of three
//! things.
//!
//! An owner does wrong only in the one entry its change lands in, just after the
//! comparison let its piece in: the entry is part of the fault, and no place between
//! entries is. A change landing between entries is a stored change, and the owner is not
//! entered while it stands. The entries an owner can do wrong in are a type of their own:
//! a step in its doing's step; an observer in one of its two looks; a member also in its
//! step 4 of repair, which the coordinator has none of.

use crate::change::{ByteChange, Change};
use crate::landing::Landing;
use crate::place::{Between, Place};
use crate::{Entry, Phase, Piece};
use core::num::NonZeroU8;
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::map::{Name, FIXED_LEN};
use sos_parts::tables::Doing;
use sos_types::{Hart, Seat, Third, HARTS};

/// How many clean periods run from boot before the fault's period: none, one or two, so
/// that the empty slot of the first round and both slots are met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clean {
    /// None: the fault's period is period 1.
    None,
    /// One.
    One,
    /// Two.
    Two,
}

impl Clean {
    /// All three, in order.
    pub const ALL: [Clean; 3] = [Clean::None, Clean::One, Clean::Two];

    /// How many clean periods.
    pub const fn periods(self) -> u64 {
        match self {
            Clean::None => 0,
            Clean::One => 1,
            Clean::Two => 2,
        }
    }
}

/// One byte of a piece of code or a page table, with some of its bits turned over: the
/// owner is not here, it is the fault's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    kind: Kind,
    at: usize,
    turn: NonZeroU8,
}

impl Code {
    /// Byte `at` of the owner's code or page table, with the bits of `turn` turned over, or
    /// `None` past its end.
    pub fn new(kind: Kind, at: usize, turn: NonZeroU8) -> Option<Code> {
        (at < FIXED_LEN).then_some(Code { kind, at, turn })
    }

    /// Which of the owner's two things.
    pub const fn kind(self) -> Kind {
        self.kind
    }

    /// The change to `owner`'s thing, if the scope has that owner.
    pub fn change(self, owner: Owner) -> Option<ByteChange> {
        let fixed = Fixed::of(owner, self.kind)?;
        ByteChange::new(Name::Fixed(fixed), self.at, self.turn)
    }
}

/// What a step doing wrong leaves as its result. `simulator.md`, "The faults", code and page
/// tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    /// Nothing: the step does not return.
    Nothing,
    /// The pattern: the step returns having written nothing.
    Pattern,
    /// The true value with one added, which decodes and which the rule allows.
    OneMore,
    /// Bytes that do not decode.
    NotAValue,
}

impl Leave {
    /// All four, in order.
    pub const ALL: [Leave; 4] = [
        Leave::Nothing,
        Leave::Pattern,
        Leave::OneMore,
        Leave::NotAValue,
    ];
}

/// What an observer doing wrong gives one hart at one look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lie {
    /// Clear for the round.
    Clear,
    /// Clear for the round after.
    ClearNext,
    /// A finding.
    Finding,
    /// Nothing: no answer is written.
    Nothing,
}

impl Lie {
    /// All four, in order.
    pub const ALL: [Lie; 4] = [Lie::Clear, Lie::ClearNext, Lie::Finding, Lie::Nothing];
}

/// What an observer doing wrong gives each hart, in hart order, at the look it does wrong
/// in: each hart separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answers {
    /// To each hart, in hart order.
    pub each: [Lie; HARTS],
}

/// Which of a period's two looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The first look.
    First,
    /// The second look.
    Second,
}

impl Look {
    /// Both, in order.
    pub const ALL: [Look; 2] = [Look::First, Look::Second];

    /// The piece this look is, of the observer in `seat`.
    pub const fn piece(self, seat: Seat) -> Piece {
        match self {
            Look::First => Piece::FirstLook(seat),
            Look::Second => Piece::SecondLook(seat),
        }
    }
}

/// The look an observer does wrong in: which of the two, what it gives each hart there,
/// and which of the other looks of that phase have run before its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongLook {
    /// Which look.
    pub look: Look,
    /// What it gives each hart there.
    pub answers: Answers,
    /// Which other looks of the phase run before its own.
    pub before: Before,
}

/// The entry a member does wrong in: one of its looks, or its step 4 of repair, where it
/// answers nothing and the harts go in turn, so no other entry's order is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberEntry {
    /// One of its looks.
    Look(WrongLook),
    /// Its step 4 of repair.
    StepFour,
}

/// What a member doing wrong spoils, by turning over every bit of the first byte: at least
/// one of its own slot for the round, its own other slot, and its reference of the
/// coordinator's code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spoils(u8);

impl Spoils {
    /// Every set of the three but the empty one, in order, read as a number: own slot for
    /// the round is 1, own other slot 2, the reference 4.
    pub fn all() -> impl Iterator<Item = Spoils> {
        (1..8).map(Spoils)
    }

    /// Whether it spoils its own slot for the round.
    pub const fn round_slot(self) -> bool {
        self.0 & 1 != 0
    }

    /// Whether it spoils its own other slot.
    pub const fn other_slot(self) -> bool {
        self.0 & 2 != 0
    }

    /// Whether it spoils its reference of the coordinator's code.
    pub const fn reference(self) -> bool {
        self.0 & 4 != 0
    }
}

/// Which of the other observers' looks run before a wrong observer's look in its phase: a
/// set of the three other seats, in seat order, read as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Before(u8);

impl Before {
    /// Every set of the three, from none to all.
    pub fn all() -> impl Iterator<Item = Before> {
        (0..8).map(Before)
    }

    /// Whether the look of `seat`, one of the other three of `me`, runs before it.
    pub fn has(self, me: Seat, seat: Seat) -> bool {
        Seat::ALL
            .into_iter()
            .filter(|other| *other != me)
            .position(|other| other == seat)
            .and_then(|at| u32::try_from(at).ok())
            .and_then(|at| 1_u8.checked_shl(at))
            .is_some_and(|bit| self.0 & bit != 0)
    }
}

/// How far one of a slow hart's entries runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// It runs whole.
    Whole,
    /// It ends early, after this many of its writes.
    After(usize),
    /// It is not begun: its slice is lost, or it may not begin. H0's drain is cut so and
    /// only so, as `edge.md`'s row "H0 is slow" has it: on the machine it is not ended at
    /// its edge, and cut after its ask of the way in it would lose what was typed, where
    /// the row has it stay in the device. Any other entry cut after none of its writes has
    /// read and changed nothing, which is the same as not begun.
    NotBegun,
}

/// Where a hart stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopAt {
    /// At the edge before this phase.
    Edge(Phase),
    /// Inside its entry, after this many of its writes.
    Inside {
        /// The entry.
        entry: Entry,
        /// How many of its writes it made.
        after: usize,
    },
}

/// What the fault is, and where it lands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// A stored thing changed.
    Stored {
        /// The change.
        change: Change,
        /// Where it lands.
        at: Place,
    },
    /// A byte of a step's code or page table changed inside its doing's step of the
    /// fault's period, just after the comparison let the step in, and the step doing wrong
    /// there. Every later entry of the step is asked the comparison.
    WrongStep {
        /// Whose step, on which side.
        doing: Doing,
        /// The byte.
        code: Code,
        /// What the step leaves.
        leave: Leave,
    },
    /// A byte of the coordinator's code or page table changed inside one of its looks of
    /// the fault's period, just after the comparison let it in, and the coordinator doing
    /// wrong there. Every later entry of it is asked the comparison.
    WrongCoordinator {
        /// The byte.
        code: Code,
        /// The look it does wrong in, and how.
        look: WrongLook,
    },
    /// A byte of a member's code or page table changed inside one of its entries of the
    /// fault's period, just after the comparison let it in, and the member doing wrong
    /// there: what it answers at a look, and what it spoils. Every later entry of it is
    /// asked the comparison.
    WrongMember {
        /// The member.
        member: Third,
        /// The byte.
        code: Code,
        /// What it spoils.
        spoils: Spoils,
        /// The entry it does wrong in, and how it answers there if it is a look.
        wrong_in: MemberEntry,
    },
    /// One entry that ends early, after this many of its writes.
    EndsEarly {
        /// The entry.
        entry: Entry,
        /// How many of its writes it made.
        after: usize,
    },
    /// One hart slow for the period: how far each of its entries runs, in schedule order.
    Slow {
        /// The hart.
        hart: Hart,
        /// Each of its entries, and how far it runs.
        cuts: Vec<(Entry, Cut)>,
    },
    /// One hart that stops, for good.
    Stops {
        /// The hart.
        hart: Hart,
        /// Where.
        at: StopAt,
    },
    /// A byte of a hart's own kernel code or page table changed, as a stored difference.
    Kernel {
        /// The hart.
        hart: Hart,
        /// The byte.
        code: Code,
        /// Where it lands.
        at: Between,
    },
}

/// One single fault: the clean periods before it, and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneFault {
    /// The clean periods run from boot before the fault's period.
    pub clean: Clean,
    /// What it is and where it lands.
    pub what: What,
}

/// How a run is judged (`simulator.md`, "How a run is judged"): by all five things judged,
/// or, for the two faults the page says end in no work, by all but the third, that it comes
/// back, and no record after the period following the fault's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judging {
    /// All five: nothing false, no record past a reading not clear, it comes back, what is
    /// sent is what the send read, and the end.
    ComesBack,
    /// All but the third, and no work after the period following the fault's.
    NoWork,
}

impl OneFault {
    /// How its run is judged.
    pub const fn judging(&self) -> Judging {
        match self.what {
            What::Stops { .. } | What::Kernel { .. } => Judging::NoWork,
            _ => Judging::ComesBack,
        }
    }

    /// The stored change it lands with, if it is one: a stored thing's, or the byte of
    /// code or page table an owner doing wrong or a hart's kernel is changed by.
    pub fn change(&self) -> Option<Change> {
        let (owner, code) = match self.what {
            What::Stored { change, .. } => return Some(change),
            What::WrongStep { doing, code, .. } => (Owner::Doing(doing), code),
            What::WrongCoordinator { code, .. } => (Owner::Observer(Seat::Coordinator), code),
            What::WrongMember { member, code, .. } => (Owner::Observer(Seat::Member(member)), code),
            What::Kernel { hart, code, .. } => (Owner::Kernel(hart), code),
            What::EndsEarly { .. } | What::Slow { .. } | What::Stops { .. } => return None,
        };
        code.change(owner).map(Change::Byte)
    }

    /// The place its stored change lands, between entries or at a place inside an entry
    /// the page names, if it has one. An owner doing wrong has none: its change lands in
    /// its own piece, [`OneFault::wrong_in`].
    pub const fn place(&self) -> Option<Place> {
        match self.what {
            What::Stored { at, .. } => Some(at),
            What::Kernel { at, .. } => Some(Place::Between(at)),
            What::WrongStep { .. }
            | What::WrongCoordinator { .. }
            | What::WrongMember { .. }
            | What::EndsEarly { .. }
            | What::Slow { .. }
            | What::Stops { .. } => None,
        }
    }

    /// The user piece an owner doing wrong does wrong in, which its change lands in, in the
    /// fault's period: a step's, a look of the observer's, or a member's step 4.
    pub const fn wrong_in(&self) -> Option<Piece> {
        match self.what {
            What::WrongStep { doing, .. } => Some(Piece::Step(doing)),
            What::WrongCoordinator { look, .. } => Some(look.look.piece(Seat::Coordinator)),
            What::WrongMember {
                member, wrong_in, ..
            } => Some(match wrong_in {
                MemberEntry::Look(look) => look.look.piece(Seat::Member(member)),
                MemberEntry::StepFour => Piece::MemberRepair(member),
            }),
            What::Stored { .. }
            | What::Kernel { .. }
            | What::EndsEarly { .. }
            | What::Slow { .. }
            | What::Stops { .. } => None,
        }
    }

    /// The look an observer doing wrong does wrong in, with its seat, if it is a look.
    pub const fn wrong_look(&self) -> Option<(Seat, WrongLook)> {
        match self.what {
            What::WrongCoordinator { look, .. } => Some((Seat::Coordinator, look)),
            What::WrongMember {
                member,
                wrong_in: MemberEntry::Look(look),
                ..
            } => Some((Seat::Member(member), look)),
            _ => None,
        }
    }

    /// The landing of its change in the piece its owner does wrong in, for an owner doing
    /// wrong: made only of that piece's own owner's code or page table.
    pub fn landing(&self) -> Option<Landing> {
        match self.change()? {
            Change::Byte(byte) => Landing::new(self.wrong_in()?, byte),
            Change::Label(_) => None,
        }
    }

    /// The phase of its period in which it lands. A slow hart's fault is the whole period,
    /// and lands at its start.
    pub fn lands_in(&self) -> Phase {
        match self.what {
            What::EndsEarly { entry, .. } => entry.phase(),
            What::Slow { .. } => Phase::FirstLook,
            What::Stops { at, .. } => match at {
                StopAt::Edge(phase) => phase,
                StopAt::Inside { entry, .. } => entry.phase(),
            },
            What::WrongStep { .. } | What::WrongCoordinator { .. } | What::WrongMember { .. } => {
                self.wrong_in().map_or(Phase::FirstLook, Piece::phase)
            }
            What::Stored { .. } | What::Kernel { .. } => {
                self.place().map_or(Phase::FirstLook, Place::phase)
            }
        }
    }
}
