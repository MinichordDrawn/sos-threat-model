//! One single fault of a system with a program, as a typed value. `records/briefs/132`,
//! decided 5 and 6.
//!
//! A fault is of the kernel's scope's things, a [`OneFault`] of the kinds as built, landing
//! where it lands now, with the program beside it; or of the program's things, a
//! [`ProgramWhat`]: a stored thing changed, a piece doing wrong after the comparison has let
//! it in (the program's step, an observer of its ring, an OS member in its entry for the
//! program), an entry of the program's that ends early, and a hart slow for a period or
//! stopped in a period with a program, the program's entries among the hart's entries.
//!
//! Which of `programs.md`'s claims a fault is held to is said once, by [`ScopedFault::claims`].

use super::place::{ScopedBetween, ScopedPlace};
use crate::change::ByteChange;
use crate::one::{Before, Clean, Cut, Judging, Lie, Look, OneFault};
use crate::program::{
    Body, LandingChange, ProgramByte, ProgramChange, ProgramEntry, ProgramLanding, ProgramPiece,
    Scoped,
};
use crate::Phase;
use core::num::NonZeroU8;
use sos_parts::fixed::{Fixed as KernelFixed, Kind, Owner};
use sos_parts::map::Name as KernelName;
use sos_parts::program::{Fixed, Name, Piece};
use sos_types::{Hart, Seat, Third, HARTS};

/// One byte of a piece's code or page table, with some of its bits turned over; whose, the
/// fault says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopedCode {
    kind: Kind,
    at: usize,
    turn: NonZeroU8,
}

impl ScopedCode {
    /// Byte `at` of the piece's code or page table, `kind`, with `turn` turned over.
    pub const fn new(kind: Kind, at: usize, turn: NonZeroU8) -> ScopedCode {
        ScopedCode { kind, at, turn }
    }

    /// The change to the program's piece `piece`'s thing, if it has one of this kind.
    pub fn of_program(self, piece: Piece) -> Option<ProgramByte> {
        let fixed = piece.fixed().find(|fixed| fixed.kind() == self.kind)?;
        ProgramByte::new(Name::Fixed(fixed), self.at, self.turn)
    }

    /// The change to the OS member `member`'s own thing, of the kernel's scope.
    pub fn of_member(self, member: Third) -> Option<ByteChange> {
        let fixed = KernelFixed::of(Owner::Observer(Seat::Member(member)), self.kind)?;
        ByteChange::new(KernelName::Fixed(fixed), self.at, self.turn)
    }
}

/// What the program's step doing wrong leaves: nothing, the step not returning; the
/// pattern, the step returning having written nothing; a value that is not the step's, its
/// own result with the first byte turned over; or its result, with its call late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepLeave {
    /// The step never says it is done.
    Nothing,
    /// The step says it is done having written nothing: the body is the fill's pattern.
    Pattern,
    /// A value that is not the step's.
    NotTheStep,
    /// Its own result, with its call that it is done late.
    Late,
}

impl StepLeave {
    /// All four, in order.
    pub const ALL: [StepLeave; 4] = [
        StepLeave::Nothing,
        StepLeave::Pattern,
        StepLeave::NotTheStep,
        StepLeave::Late,
    ];

    /// What the step's body is told, if anything: a step that never says it is done has
    /// written nothing either.
    pub const fn body(self) -> Option<Body> {
        match self {
            StepLeave::Nothing | StepLeave::Pattern => Some(Body::Pattern),
            StepLeave::NotTheStep => Some(Body::Turned),
            StepLeave::Late => None,
        }
    }
}

/// Which of the other two OS members' entries for the program run before a wrong member's
/// own: a set of the two, in member order, read as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AboutBefore(u8);

impl AboutBefore {
    /// Every set of the two, from none to both.
    pub fn all() -> impl Iterator<Item = AboutBefore> {
        (0..4).map(AboutBefore)
    }

    /// Whether `other`'s entry, one of the other two of `me`, runs before it.
    pub fn has(self, me: Third, other: Third) -> bool {
        Third::ALL
            .into_iter()
            .filter(|one| *one != me)
            .position(|one| one == other)
            .and_then(|at| u32::try_from(at).ok())
            .and_then(|at| 1_u8.checked_shl(at))
            .is_some_and(|bit| self.0 & bit != 0)
    }
}

/// Where a hart stops, in a period with a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopedStopAt {
    /// At the edge before this phase.
    Edge(Phase),
    /// Inside its entry of either scope, after this many of its writes.
    Inside {
        /// The entry.
        entry: Scoped,
        /// How many of its writes it made.
        after: usize,
    },
}

/// A fault of a program's things, and where it lands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramWhat {
    /// A stored thing of the program's changed.
    Stored {
        /// The change.
        change: ProgramChange,
        /// Where it lands.
        at: ScopedPlace,
    },
    /// A byte of the step's code or page table changed inside its step of the fault's
    /// period, just after the comparison let it in, and the step doing wrong there.
    WrongStep {
        /// The byte.
        code: ScopedCode,
        /// What it leaves.
        leave: StepLeave,
    },
    /// A byte of an observer of the program's ring's code or page table changed inside one
    /// of its looks of the fault's period, and the observer giving each hart what it says.
    WrongObserver {
        /// The observer.
        seat: Seat,
        /// The byte.
        code: ScopedCode,
        /// Which look.
        look: Look,
        /// What it gives each hart.
        answers: [Lie; HARTS],
        /// Which of the ring's other looks of that phase run before its own.
        before: Before,
    },
    /// A byte of an OS member's own code or page table changed inside its entry for the
    /// program of the fault's period, and the member answering each hart as it says.
    WrongAbout {
        /// The member.
        member: Third,
        /// The byte.
        code: ScopedCode,
        /// What it gives each hart.
        answers: [Lie; HARTS],
        /// Which of the other two members' entries run before its own.
        before: AboutBefore,
    },
    /// One of the program's entries that ends early, after this many of its writes.
    EndsEarly {
        /// The entry.
        entry: ProgramEntry,
        /// How many of its writes it made.
        after: usize,
    },
    /// One hart slow for the period: how far each of its entries of both scopes runs.
    Slow {
        /// The hart.
        hart: Hart,
        /// Each of its entries, in the period's order, and how far it runs.
        cuts: Vec<(Scoped, Cut)>,
    },
    /// One hart that stops, for good.
    Stops {
        /// The hart.
        hart: Hart,
        /// Where.
        at: ScopedStopAt,
    },
}

/// One single fault of a system with a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopedFault {
    /// A fault of the kernel's scope's things, of the kinds as built.
    Kernel(OneFault),
    /// A fault of the program's things.
    Program {
        /// The clean periods before the fault's.
        clean: Clean,
        /// What it is and where it lands.
        what: ProgramWhat,
    },
}

/// The run claim 2 holds the kernel's scope of a fault's run to, typed alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twin {
    /// The same run with no fault, in the system with the counter: for a fault of the
    /// program's things.
    Clean,
    /// The same run in the system alone, with what the fault does to the kernel's scope's
    /// entries and things and nothing of the program's: for a fault of the kernel's scope,
    /// the fault itself; for a hart slow or stopped, its kernel's entries cut or not run as
    /// the fault has them, and its program's entries, which the system alone does not have,
    /// left out (`records/briefs/136`, item 3).
    Alone,
}

/// Which of `programs.md`'s claims a run is held to, besides the kernel's scope's five rules,
/// as built, and claims 1 and 3, which every run is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claims {
    /// Claim 2: the kernel's scope as in its twin, where held to it.
    pub alike: Option<Twin>,
    /// Claim 5: the program's code or page table changed and stored before its piece is
    /// next entered, of this thing.
    pub found: Option<Fixed>,
    /// Claim 6: the program comes back.
    pub comes_back: bool,
}

impl ScopedFault {
    /// The clean periods before the fault's.
    pub const fn clean(&self) -> Clean {
        match self {
            ScopedFault::Kernel(fault) => fault.clean,
            ScopedFault::Program { clean, .. } => *clean,
        }
    }

    /// Whether it lands in the step, or in the program's doing past its fill: only where
    /// the program is shown, as its kind is made only after the counter is chosen
    /// (`kinds::SHOWN_CLEANS`). Its run is never of the share typed with the menu's mark on
    /// `exit`, which never chooses the counter (`records/briefs/144`, "What to build", 3).
    pub const fn lands_in_a_step(&self) -> bool {
        matches!(
            self,
            ScopedFault::Program {
                what: ProgramWhat::WrongStep { .. }
                    | ProgramWhat::Stored {
                        at: ScopedPlace::Within(_),
                        ..
                    },
                ..
            }
        )
    }

    /// How the kernel's scope's run is judged, by the judge as built: by all five things, or,
    /// for a hart that stops and a hart's own kernel, by no work.
    pub const fn judging(&self) -> Judging {
        match self {
            ScopedFault::Kernel(fault) => fault.judging(),
            ScopedFault::Program {
                what: ProgramWhat::Stops { .. },
                ..
            } => Judging::NoWork,
            ScopedFault::Program { .. } => Judging::ComesBack,
        }
    }

    /// Which claims of `programs.md` the run is held to (`records/briefs/132`, decided 3 to
    /// 6; `records/briefs/136`, item 3). Every run is held to claims 1 and 3. A fault of the
    /// kernel's scope's things is held to claim 2 by its run in the system alone, and to claim
    /// 6 where the kernel's judge holds it to coming back. A hart slow is held to claim 2 by
    /// its kernel's entries so cut in the system alone, and to claim 6; a hart that stops, to
    /// claim 2 alone so. An OS member doing wrong in its entry for the program, whose code is
    /// the kernel's scope's, is held to claim 6. A changed byte or label of the program's
    /// value is held to claim 2 by the run without the fault, and so is an entry of the
    /// program's ending early, a fault of no thing claim 6 names. Every other fault of the
    /// program's things, in a round number, an answer, a vote, a reference, its stage, its
    /// stage's period, its code or a page table, is held to claims 2 and 6; and a byte of its
    /// code or a page table stored before its piece is entered, between entries or between
    /// the fill and the step's entry, to claim 5 besides.
    pub fn claims(&self) -> Claims {
        let none = Claims {
            alike: None,
            found: None,
            comes_back: false,
        };
        let alone = Claims {
            alike: Some(Twin::Alone),
            ..none
        };
        let what = match self {
            ScopedFault::Kernel(fault) => {
                return Claims {
                    comes_back: fault.judging() == Judging::ComesBack,
                    ..alone
                }
            }
            ScopedFault::Program { what, .. } => what,
        };
        let alike = Claims {
            alike: Some(Twin::Clean),
            ..none
        };
        let back = Claims {
            comes_back: true,
            ..alike
        };
        match what {
            ProgramWhat::Slow { .. } => Claims {
                comes_back: true,
                ..alone
            },
            ProgramWhat::Stops { .. } => alone,
            ProgramWhat::WrongAbout { .. } => Claims {
                comes_back: true,
                ..none
            },
            ProgramWhat::EndsEarly { .. } => alike,
            ProgramWhat::WrongStep { .. } | ProgramWhat::WrongObserver { .. } => back,
            ProgramWhat::Stored { change, .. } => match change.name() {
                Name::Label(_) | Name::Bytes(_) => alike,
                Name::Fixed(fixed) => Claims {
                    found: Some(fixed),
                    ..back
                },
                _ => back,
            },
        }
    }

    /// The phase of the fault's period it lands in. A slow hart's fault is the whole period,
    /// and lands at its start.
    pub fn lands_in(&self) -> Phase {
        match self {
            ScopedFault::Kernel(fault) => fault.lands_in(),
            ScopedFault::Program { what, .. } => match what {
                ProgramWhat::Stored { at, .. } => at.phase(),
                ProgramWhat::WrongStep { .. } => Phase::Work,
                ProgramWhat::WrongObserver { look, .. } => match look {
                    Look::First => Phase::FirstLook,
                    Look::Second => Phase::SecondLook,
                },
                ProgramWhat::WrongAbout { .. } | ProgramWhat::Slow { .. } => Phase::FirstLook,
                ProgramWhat::EndsEarly { entry, .. } => entry.phase(),
                ProgramWhat::Stops { at, .. } => match at {
                    ScopedStopAt::Edge(phase) => *phase,
                    ScopedStopAt::Inside { entry, .. } => super::place::phase_of(*entry),
                },
            },
        }
    }

    /// The place between entries a stored change of the program's lands at, if it is one.
    pub const fn between(&self) -> Option<ScopedBetween> {
        match self {
            ScopedFault::Program {
                what:
                    ProgramWhat::Stored {
                        at: ScopedPlace::Between(at),
                        ..
                    },
                ..
            } => Some(*at),
            _ => None,
        }
    }

    /// The landing of a piece doing wrong, in its piece, if it is one, made only of the
    /// code or page table that piece runs on.
    pub fn landing(&self) -> Option<ProgramLanding> {
        let ScopedFault::Program { what, .. } = self else {
            return None;
        };
        match what {
            ProgramWhat::WrongStep { code, .. } => ProgramLanding::new(
                ProgramPiece::Step,
                LandingChange::Program(code.of_program(Piece::Step)?),
            ),
            ProgramWhat::WrongObserver {
                seat, code, look, ..
            } => {
                let piece = match look {
                    Look::First => ProgramPiece::FirstLook(*seat),
                    Look::Second => ProgramPiece::SecondLook(*seat),
                };
                let change = code.of_program(Piece::Observer(*seat))?;
                ProgramLanding::new(piece, LandingChange::Program(change))
            }
            ProgramWhat::WrongAbout { member, code, .. } => ProgramLanding::new(
                ProgramPiece::About(*member),
                LandingChange::Kernel(code.of_member(*member)?),
            ),
            ProgramWhat::Stored { .. }
            | ProgramWhat::EndsEarly { .. }
            | ProgramWhat::Slow { .. }
            | ProgramWhat::Stops { .. } => None,
        }
    }
}
