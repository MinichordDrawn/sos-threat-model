//! What a hart's kernel begins, worked out from the clock and which hart it is alone.
//! `spaces.md`, "A piece runs in one domain, to its end, and nothing is kept", and "At a
//! trap", steps 5 and 6: at the edge the kernel reads the counter once, and that one
//! reading names the slice and the period of the piece it begins. `harts.md`, "One period,
//! on four harts": each hart sets its own timer and takes every edge, and in a phase each
//! hart runs its own entry, the four at once; a hart with no entry in a phase waits for the
//! next edge. Nothing makes one hart wait for another: the edges are the only order between
//! harts (`protocol.md`, "One period"). `programs.md`, "A period, with a program": the
//! program's entries run in its own three slices, and in the vote, the record and each
//! repair after the kernel's scope's, in the same slice (`records/briefs/135`).
//!
//! Plain functions decide everything, each for one hart, the hart whose kernel asks. What a
//! hart runs in a slice is the clock's slice's to say, by `period`'s one function of the
//! slice and the hart, `SliceFor::runs`, and nothing here decides it again: one entry; the
//! kernel's scope's and then the program's; or, in the program's first look on H1, H2 and
//! H3, two of the program's entries in two domains, one in each half of the slice.
//! [`at_edge`] takes one reading of the counter and gives what the edge begins on that
//! hart: nothing in period 0; the first piece of the entry the slice, or its half, begins
//! there, with that reading's period and the reading at which the slice ends, or for the
//! first of two halves the slice's middle; H0's drain in the in slice, as an [`In`], and
//! H0's send in the out slice, as an [`Out`], each only where the reading lies in the first
//! half of the slice (`edge.md`, "A period, with the edge": it begins only where the clock
//! says it has room), and otherwise the wait; the wait, through a slice in which it runs
//! nothing. No period stops a hart: the run ends only where H0's send asks the end
//! (`records/briefs/115`, decided 2). Neither leave can be copied, and the drain and the
//! send each spend theirs (`records/briefs/104`, decided 6, and `records/briefs/107`).
//!
//! What follows a piece is worked out from the hart's course through the slice, the pieces
//! of its entries there one after another, and a fresh reading. [`after`] takes a piece of
//! the kernel's own whose entry goes on and gives the next piece of its entry, or where its
//! entry has none the first of the entry the hart runs after it in the slice. [`past`] takes
//! a piece whose entry ends with it, a kernel's piece that ends it or a user piece not
//! entered, and gives the first piece of the entry after it in the slice. [`at_call`] gives
//! the piece a call from user mode begins: the kernel's piece that follows the hart's user
//! piece in the slice, the copy after a doing's step, the kernel's repair for the program
//! after a member's step 4 and its references; for a program's step, only where the call
//! comes in the first half of its slice (`records/briefs/135`, decided 5). In every course
//! a hart enters at most one domain, once, with no other user piece after it that a call
//! would have to be told from: a kernel learns nothing at a call but the clock, and a test
//! holds it. Each gives nothing where the reading has left the slice, or its half, or the
//! period, and the hart waits for the edge. [`afresh`] takes the three words the routine
//! between two pieces was handed and a reading the kernel made on being handed them, and
//! gives the piece they name only if it is the hart's own and the clock agrees. Nothing else
//! passes from a piece to the next: not what it did, and not its reading. Each takes the
//! clock's `Reading`, which only a read of the counter makes, and no bare number, so nothing
//! here reckons a time from a number made up (`records/briefs/71`, decided 3).
//!
//! A [`Begin`] is which piece to begin: the entry's place in the schedule with a program,
//! `period::program::with_a_program`, the piece's place in its entry, and the period it
//! runs in. The slice it runs in is not held: it is the slice in which its hart runs that
//! entry, which the clock and the one function give. The piece itself is worked out from
//! the two places by one function, `piece_at`, wherever a `Begin` is made, but at the edge,
//! where it is the first piece of the entry the clock's slice names for the hart, which a
//! test holds to be the piece `piece_at` names there: so the places and the piece cannot
//! disagree. It is made only for the hart that asks, through one test, `mine`, so a kernel
//! cannot make one for another hart's piece. Its [`Which`] sorts it, once, by `Run::of`,
//! which asks the piece's domain: a piece of the kernel's own, of either scope, a
//! [`Kernel`], with its period; an observer's, or an OS member's for the program, with its
//! period; a doing's step, which takes none; an observer of the program's ring, with its
//! period; or the program's step, which takes none. No value holds a step with a period, and
//! none the drain or the send, which `Run::of` makes no run of: only their edge begins
//! them. How each is begun, in the kernel's mode or in user mode, is `mode`'s. Only these
//! functions make a `Begin`, so the kernel begins no piece that the clock did not name. Its
//! [`Words`] are all that the routine between two pieces is handed.

use crate::mode::User;
use crate::run::{AtEdge, NoRun, Run};
use core::cmp::Ordering;
use core::fmt;
use sos_clock::{EdgeAt, Reading, Slice, When};
use sos_parts::program::Piece as ProgramDomain;
use sos_parts::tables::Doing;
use sos_period::program::{with_a_program, Call, ProgramEntry, ProgramPiece, Scoped, ScopedPiece};
use sos_period::{Period, Runs};
use sos_types::{Hart, Seat, Tick};

/// The place of an entry's first piece in the entry, which only an edge begins, or the end
/// of the hart's entry before it in the same slice.
const FIRST_PLACE: u64 = 0;

/// How far a piece's place in its entry is past the place of the piece before it.
const NEXT_PLACE: u64 = 1;

/// Which piece to begin, and the period it runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begin {
    /// The entry's place in the schedule with a program.
    entry: u64,
    /// The piece's place in its entry, from [`FIRST_PLACE`].
    place: u64,
    /// The piece the two places name.
    piece: ScopedPiece,
    /// The same piece sorted by how it is begun, with its period where it takes one.
    which: Which,
}

/// A piece sorted by how it is begun, with its period where it takes one. A step takes
/// none, so the variants that hold a step hold no period, and no variant that holds a
/// period can hold a step: a [`Kernel`]'s run is never an owner's piece, and an observer's
/// piece is named by its seat.
///
/// No value holds a step with a period, so nothing that takes one has a case for it:
///
/// ```compile_fail,E0599
/// use sos_kernel::begin::Which;
/// use sos_parts::tables::Doing;
/// use sos_period::{Period, Piece};
///
/// fn a_step_with_a_period(doing: Doing, now: Period) -> Which {
///     Which::Piece(Piece::Step(doing), now)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// A piece of the kernel's own, of either scope, run in its mode, in its period.
    Kernel(Kernel),
    /// A piece of the observer in this seat, its look or a member's step 4, or a member's
    /// entry for the program or its references, entered in user mode, in this period.
    Observer(Seat, Period),
    /// A doing's step, entered in user mode, which takes no period.
    Step(Doing),
    /// A look of the observer of the program's ring in this seat, entered in user mode in
    /// the program's domain of it, in this period.
    ProgramObserver(Seat, Period),
    /// The program's step, entered in user mode in its domain, which takes no period.
    ProgramStep,
}

/// A piece of the kernel's own, as begun: its run, the period it runs in, and its places,
/// which the piece after it is found from. Made only where a [`Begin`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kernel {
    /// The entry's place in the schedule with a program.
    entry: u64,
    /// The piece's place in its entry.
    place: u64,
    /// The piece, as the kernel's mode runs it.
    run: Run,
    /// The period it runs in.
    now: Period,
}

impl Kernel {
    /// The piece, as the kernel's mode runs it.
    pub const fn run(self) -> Run {
        self.run
    }

    /// The period it runs in.
    pub const fn now(self) -> Period {
        self.now
    }
}

/// H0's drain, begun by the edge of its in slice in the first half of that slice, in a
/// period that runs: the leave the kernel's act of draining takes, with interrupts closed,
/// and spends. Made only by [`at_edge`], from the one reading that edge makes, so no drain
/// is begun that the clock did not name with room, on any hart but the one `period` names
/// for it (`records/briefs/104`, decided 6):
///
/// ```compile_fail,E0451
/// use sos_kernel::begin::In;
/// use sos_period::Period;
///
/// fn made_up(now: Period) -> In {
///     In { entry: 0, now }
/// }
/// ```
///
/// It is neither `Copy` nor `Clone`, so one leave begins one drain, and the drain takes it
/// by value:
///
/// ```compile_fail,E0382
/// use sos_kernel::begin::In;
///
/// fn twice(leave: In) -> (In, In) {
///     (leave, leave)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use sos_kernel::begin::In;
///
/// fn kept(leave: &In) -> In {
///     leave.clone()
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct In {
    /// The drain's entry's place in the schedule.
    entry: u64,
    /// The period it runs in.
    now: Period,
}

impl In {
    /// The period it runs in.
    pub const fn now(&self) -> Period {
        self.now
    }

    /// The words of the drain's one piece, the first of its entry, which a stop of it
    /// names.
    pub const fn words(&self) -> Words {
        Words {
            entry: EntryWord(self.entry),
            place: PlaceWord(FIRST_PLACE),
            period: PeriodWord(self.now.tick().get()),
        }
    }
}

/// H0's send, begun by the edge of its out slice in the first half of that slice, in a
/// period that runs: the leave the kernel's act of sending takes, with interrupts closed,
/// and spends. Made only by [`at_edge`], from the one reading that edge makes, so no send is
/// begun that the clock did not name with room, on any hart but the one `period` names for
/// it.
///
/// ```compile_fail,E0451
/// use sos_kernel::begin::Out;
/// use sos_period::Period;
///
/// fn made_up(now: Period) -> Out {
///     Out { entry: 6, now }
/// }
/// ```
///
/// It is neither `Copy` nor `Clone`, so one leave begins one send, and the send takes it by
/// value and spends it (`records/briefs/107`):
///
/// ```compile_fail,E0382
/// use sos_kernel::begin::Out;
///
/// fn twice(out: Out) -> (Out, Out) {
///     (out, out)
/// }
/// ```
///
/// ```compile_fail,E0599
/// use sos_kernel::begin::Out;
///
/// fn kept(out: &Out) -> Out {
///     out.clone()
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Out {
    /// The send's entry's place in the schedule.
    entry: u64,
    /// The period it runs in.
    now: Period,
}

impl Out {
    /// The period it runs in.
    pub const fn now(&self) -> Period {
        self.now
    }

    /// The words of the send's one piece, the first of its entry, which a stop of it names.
    pub const fn words(&self) -> Words {
        Words {
            entry: EntryWord(self.entry),
            place: PlaceWord(FIRST_PLACE),
            period: PeriodWord(self.now.tick().get()),
        }
    }
}

/// Which piece to begin, as the three words the routine between two pieces is handed in
/// registers, and nothing else. Each word is a type of its own, made only here, by
/// [`Begin::words`], so no two can be changed over and compile (`records/briefs/65`, decided
/// 3): neither where they are handed on,
///
/// ```compile_fail,E0308
/// use sos_kernel::begin::{Between, Words};
///
/// fn changed_over(words: Words, between: Between) -> ! {
///     between(words.place, words.entry, words.period)
/// }
/// ```
///
/// nor where they are taken back:
///
/// ```compile_fail,E0308
/// use sos_kernel::begin::{EntryWord, PeriodWord, PlaceWord, Words};
///
/// fn taken_back(entry: EntryWord, place: PlaceWord, period: PeriodWord) -> Words {
///     Words { entry: place, place: entry, period }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    /// The entry's place in the schedule.
    pub entry: EntryWord,
    /// The piece's place in its entry, from 0.
    pub place: PlaceWord,
    /// The period the piece runs in, or 0 for a step, which takes none. No period that
    /// runs is 0.
    pub period: PeriodWord,
}

/// The routine between two pieces, as it is handed the words: the entry in `a0`, the place
/// in `a1` and the period in `a2`, the C convention's first three registers. The routine
/// keeps those three and makes every other register zero, so what it is handed, where it
/// enters Rust takes, by [`AtAfresh`]; a hart's kernel holds its routine to this type and
/// where it enters Rust to that one, so the two cannot take the words in two orders.
pub type Between = extern "C" fn(EntryWord, PlaceWord, PeriodWord) -> !;

/// Where the routine between two pieces enters Rust, as it is handed the words, in the
/// registers [`Between`] hands them in, and, in `a3`, the next, `C`: what the kernel's
/// machine makes of that register, a value that says the routine closed interrupts, which
/// no Rust code of the kernel's makes (`records/briefs/71`, decided 1). Changed over with
/// the words of [`Between`], they do not compile:
///
/// ```compile_fail,E0308
/// use sos_kernel::begin::{AtAfresh, EntryWord, PeriodWord, PlaceWord};
///
/// extern "C" fn at_afresh(place: PlaceWord, entry: EntryWord, period: PeriodWord, _: u64) -> ! {
///     loop {}
/// }
///
/// const _: AtAfresh<u64> = at_afresh;
/// ```
pub type AtAfresh<C> = extern "C" fn(EntryWord, PlaceWord, PeriodWord, C) -> !;

/// The word that says an entry's place in the schedule. Made only here, and laid as a
/// register's word alone. The slice the entry runs in is not in the words: it is the one
/// in which the hart that is handed them runs that entry.
///
/// ```compile_fail,E0423
/// let entry = sos_kernel::begin::EntryWord(4);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryWord(u64);

/// The word that says a piece's place in its entry. Made only here, and laid as a
/// register's word alone.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaceWord(u64);

/// The word that says the period a piece runs in, or 0 for a step. Made only here, and
/// laid as a register's word alone.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeriodWord(u64);

impl EntryWord {
    /// The number it says.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl PlaceWord {
    /// The number it says.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl PeriodWord {
    /// The number it says.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for EntryWord {
    /// The number, as a stop's line says it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.0)
    }
}

impl fmt::Display for PlaceWord {
    /// The number, as a stop's line says it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.0)
    }
}

impl fmt::Display for PeriodWord {
    /// The number, as a stop's line says it.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.0)
    }
}

impl Words {
    /// Words of any three numbers, for the tests alone: on the machine words are made only
    /// by [`Begin::words`], or handed back by the routine between two pieces.
    #[cfg(test)]
    pub(crate) const fn of(entry: u64, place: u64, period: u64) -> Words {
        Words {
            entry: EntryWord(entry),
            place: PlaceWord(place),
            period: PeriodWord(period),
        }
    }
}
impl Begin {
    /// The piece at `place` in the entry at `entry` in the schedule with a program, in the
    /// clock's period `now`, which a step drops, for `hart`'s kernel; `None` if the places
    /// name no piece, or name a piece of another hart's.
    fn at(hart: Hart, entry: u64, place: u64, now: Period) -> Option<Begin> {
        let piece = mine(hart, piece_at(entry, place)?)?;
        Begin::made(entry, place, piece, now).ok()
    }

    /// The first piece of the entry at `entry` in the schedule, `first`, which the clock's
    /// slice names and [`mine`] found to be the asking hart's, in the clock's period `now`;
    /// or, for the drain and the send, that only their edge's leave begins them. Every
    /// entry has a first piece, by its type, and it is the piece its first place names,
    /// which a test holds for the whole schedule: so this begin is the one [`Begin::at`]
    /// would make.
    fn first(entry: u64, first: ScopedPiece, now: Period) -> Result<Begin, AtEdge> {
        Begin::made(entry, FIRST_PLACE, first, now)
    }

    /// The begin of `piece`, at `place` in the entry at `entry`, in the clock's period `now`,
    /// which a step drops, sorted once by `Run::of`; or, where `Run::of` says only the edge
    /// begins it, the drain or the send, no begin. So no `Begin` holds either, and neither
    /// is begun as an open piece, by the type (`records/briefs/107`).
    fn made(entry: u64, place: u64, piece: ScopedPiece, now: Period) -> Result<Begin, AtEdge> {
        let which = match Run::of(piece) {
            Ok(run) => Which::Kernel(Kernel {
                entry,
                place,
                run,
                now,
            }),
            Err(NoRun::User(user)) => user_begun(user, now),
            Err(NoRun::Edge(edge)) => return Err(edge),
        };
        Ok(Begin {
            entry,
            place,
            piece,
            which,
        })
    }

    /// The piece `words` name, for `hart`'s kernel, or `None` if they name none of its: an
    /// entry past the schedule, a place past its entry's pieces, a piece of another hart's, a
    /// period of 0 for a piece that takes one, or any period for a step. Held to the clock
    /// only by [`afresh`].
    fn of_words(hart: Hart, words: Words) -> Option<Begin> {
        let (entry, place) = (words.entry.get(), words.place.get());
        let piece = mine(hart, piece_at(entry, place)?)?;
        // No period that runs is 0, so a period word of 0 is none.
        let period = Period::new(Tick::new(words.period.get()));
        let which = match (Run::of(piece), period) {
            (Ok(run), Some(now)) => Which::Kernel(Kernel {
                entry,
                place,
                run,
                now,
            }),
            (Err(NoRun::User(user)), period) => user_which(user, period)?,
            (Ok(_), None) | (Err(NoRun::Edge(_)), _) => return None,
        };
        Some(Begin {
            entry,
            place,
            piece,
            which,
        })
    }

    /// The piece to begin.
    pub const fn piece(self) -> ScopedPiece {
        self.piece
    }

    /// The period it runs in, or `None` for a step.
    pub const fn period(self) -> Option<Period> {
        match self.which {
            Which::Kernel(kernel) => Some(kernel.now),
            Which::Observer(_, now) | Which::ProgramObserver(_, now) => Some(now),
            Which::Step(_) | Which::ProgramStep => None,
        }
    }

    /// The piece, sorted by how it is begun, with its period where it takes one.
    pub const fn which(self) -> Which {
        self.which
    }

    /// The words the routine between two pieces is handed.
    pub const fn words(self) -> Words {
        let period = match self.period() {
            Some(now) => now.tick(),
            None => Tick::BOOT,
        };
        Words {
            entry: EntryWord(self.entry),
            place: PlaceWord(self.place),
            period: PeriodWord(period.get()),
        }
    }
}

/// How a piece entered in user mode in `user` is begun in the clock's period `now`: with
/// it, but for a step, which takes none.
const fn user_begun(user: User, now: Period) -> Which {
    match user {
        User::Observer(seat) => Which::Observer(seat, now),
        User::Program(ProgramDomain::Observer(seat)) => Which::ProgramObserver(seat, now),
        User::Step(doing) => Which::Step(doing),
        User::Program(ProgramDomain::Step) => Which::ProgramStep,
    }
}

/// How a piece entered in user mode in `user` is begun, with `period` where it takes one:
/// an observer's piece, or an OS member's for the program, and an observer of the program's
/// ring, each with its period; a doing's step, and the program's step, with none. `None`
/// where a piece that takes a period has none, or a step has one.
const fn user_which(user: User, period: Option<Period>) -> Option<Which> {
    match (user, period) {
        (User::Observer(seat), Some(now)) => Some(Which::Observer(seat, now)),
        (User::Program(ProgramDomain::Observer(seat)), Some(now)) => {
            Some(Which::ProgramObserver(seat, now))
        }
        (User::Step(doing), None) => Some(Which::Step(doing)),
        (User::Program(ProgramDomain::Step), None) => Some(Which::ProgramStep),
        (User::Observer(_) | User::Program(ProgramDomain::Observer(_)), None)
        | (User::Step(_) | User::Program(ProgramDomain::Step), Some(_)) => None,
    }
}

/// What the edge begins on one hart. It holds the drain's leave when it begins the drain,
/// which is neither `Copy` nor `Clone`, so neither is an edge.
#[derive(Debug, PartialEq, Eq)]
pub enum Edge {
    /// Nothing: the reading is in period 0, in which no piece runs. The timer is set for
    /// `ends`, and the hart waits.
    Nothing {
        /// The edge at which the slice ends, as the clock reckons it.
        ends: EdgeAt,
    },
    /// The wait: the hart runs nothing in the slice, which is another hart's repair, the
    /// work of a row the step table names it for no doing of, the program's work on a hart
    /// that is not its step's, or the in or the out slice on a hart that is not H0, or on
    /// H0 past the slice's first half. The timer is set for `ends`, and the hart waits
    /// through the slice.
    Wait {
        /// The edge at which the slice ends, as the clock reckons it.
        ends: EdgeAt,
    },
    /// The first piece of the hart's entry the slice, or its half, begins at the reading,
    /// with the reading's period, and the edge at which that entry's time ends.
    Begin {
        /// The piece, and its period.
        begin: Begin,
        /// The edge at which the slice ends, or for the first of two halves the slice's
        /// middle, as the clock reckons it.
        ends: EdgeAt,
    },
    /// H0's drain, in the in slice of a period that runs, begun in the first half of it.
    Drain {
        /// The drain's leave, which the drain spends.
        leave: In,
        /// The edge at which the slice ends, as the clock reckons it.
        ends: EdgeAt,
    },
    /// H0's send, in the out slice of a period that runs, begun in the first half of it.
    Send {
        /// The send.
        out: Out,
        /// The edge at which the slice ends, as the clock reckons it.
        ends: EdgeAt,
    },
    /// A stop: the clock named an entry the schedule does not hold, which `period`'s tests
    /// hold it never does.
    Unscheduled,
}

/// What the edge at `reading` begins on `hart`: what that hart runs in the slice the
/// reading names, by the clock's slice and `period`'s one function, from the slice's edge
/// or, where it runs two entries in the slice's halves, from the half the reading is in.
/// Every hart takes every edge, so the harts of a phase each begin their own entry at the
/// same edge; a hart that runs two entries in two halves sets its timer to the slice's
/// middle in the first, so it takes the middle as an edge too.
///
/// It takes a reading of the counter, which only a read of the counter makes, and no bare
/// number, so no edge long past is reckoned from one (`records/briefs/71`, decided 3):
///
/// ```compile_fail,E0308
/// use sos_kernel::begin;
/// use sos_types::Hart;
///
/// let long_past = begin::at_edge(Hart::H0, 0);
/// ```
pub fn at_edge(hart: Hart, reading: Reading) -> Edge {
    let when = sos_clock::at(reading);
    let half = Half::of(reading);
    match named(hart, when, half) {
        Named::Unscheduled => Edge::Unscheduled,
        Named::Boot => Edge::Nothing { ends: when.ends },
        Named::Nothing => Edge::Wait { ends: when.ends },
        // Every entry of the schedule has a first piece, by its type, so the one case left
        // is whose it is: the asking hart's, begun, or another's, waited through. The one
        // function gives a hart only its own, which its tests hold, so the second does not
        // come. The drain and the send make no `Begin`, by `Run::of`: the drain is begun as
        // an `In` and the send as an `Out`, each only in the first half of its slice; past
        // it, the wait, and nothing is drained or sent this period.
        Named::Entry {
            at,
            entry,
            now,
            ends,
            ..
        } => match mine(hart, entry.first_piece()) {
            None => Edge::Wait { ends },
            Some(first) => match Begin::first(at, first, now) {
                Ok(begin) => Edge::Begin { begin, ends },
                Err(_) if half == Half::Second => Edge::Wait { ends },
                Err(AtEdge::Drain) => Edge::Drain {
                    leave: In { entry: at, now },
                    ends,
                },
                Err(AtEdge::Send) => Edge::Send {
                    out: Out { entry: at, now },
                    ends,
                },
            },
        },
    }
}

/// `piece`, if it is `hart`'s own, and otherwise `None`: the one test every `Begin` is made
/// through, so no kernel makes one of another hart's piece.
fn mine(hart: Hart, piece: ScopedPiece) -> Option<ScopedPiece> {
    (piece.hart() == hart).then_some(piece)
}

/// The piece after `ended`, a piece of the kernel's own whose entry goes on, given a fresh
/// `reading`: the piece at the next place of its entry, or where its entry has none, the
/// first piece of the entry its hart runs after it in the slice, if the reading still names
/// a slice, and a half, in which its hart runs that entry, in `ended`'s period; otherwise
/// `None`, and the hart waits for the edge. The piece after runs in that period.
///
/// Only a piece of the kernel's own is handed here: an owner's piece ends in user mode, by
/// a trap, and what follows its call is [`at_call`]'s.
pub fn after(ended: Kernel, reading: Reading) -> Option<Begin> {
    let hart = ended.run.piece().hart();
    let now = ended.now;
    let next = ended.place.checked_add(NEXT_PLACE)?;
    match piece_at(ended.entry, next) {
        Some(_) => {
            in_course(hart, reading, ended.entry, now)?;
            Begin::at(hart, ended.entry, next, now)
        }
        None => following(hart, reading, ended.entry, now),
    }
}

/// The piece after `ended`, a piece whose entry ends with it, given a fresh `reading`: a
/// piece of the kernel's own whose entry ends, or a user piece the kernel did not enter,
/// whose entry ends with it as `period` begins it (`period::begins`). The first piece of
/// the entry its hart runs after it in the slice, if the reading still names the slice, and
/// the half, in which its hart runs `ended`'s entry, in its period; for a step, which takes
/// none, in the reading's. Otherwise `None`, and the hart waits for the edge.
pub fn past(ended: Begin, reading: Reading) -> Option<Begin> {
    let hart = ended.piece.hart();
    let now = match ended.period() {
        Some(now) => now,
        None => Period::new(sos_clock::at(reading).period)?,
    };
    following(hart, reading, ended.entry, now)
}

/// The first piece of the entry `hart` runs after the entry at `entry` in the slice
/// `reading` names, if the reading names the slice, and the half, in which `hart` runs that
/// entry, in period `now`.
fn following(hart: Hart, reading: Reading, entry: u64, now: Period) -> Option<Begin> {
    let at = in_course(hart, reading, entry, now)?.after(entry)?;
    Begin::at(hart, at, FIRST_PLACE, now)
}

/// The course `hart` runs from `reading`, if it holds the entry at `entry` and the reading
/// is in period `now`.
fn in_course(hart: Hart, reading: Reading, entry: u64, now: Period) -> Option<Course> {
    let when = sos_clock::at(reading);
    if Period::new(when.period)? != now {
        return None;
    }
    let course = Course::of(when.slice.runs(hart), Half::of(reading));
    course.holds(entry).then_some(course)
}

/// The piece a call from user mode begins on `hart`, given the `reading` the kernel made at
/// the trap: the kernel's piece that follows the one user piece `hart` enters in the slice
/// that reading names, in a period that runs, with that reading's period. That is a doing's
/// copy after its step; the program's copy after its step, only where the call comes in
/// the first half of the slice, since a later call is refused and nothing is copied
/// (`programs.md`, "A period, with a program"; `records/briefs/135`, decided 5); and the
/// hart's kernel's repair for the program after a member's step 4 and its references, which
/// that member's one entry into its domain runs. Otherwise `None`, and nothing more runs in
/// the slice, or its half. The call is not trusted to say which slice it was made in: a
/// copy's own rule, that the stage's period is this period, makes a call taken for the next
/// slice copy nothing.
pub fn at_call(hart: Hart, reading: Reading) -> Option<Begin> {
    let when = sos_clock::at(reading);
    let now = Period::new(when.period)?;
    let half = Half::of(reading);
    let (at, place, piece) = Course::of(when.slice.runs(hart), half).after_the_call()?;
    if piece == ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf)) && half == Half::Second
    {
        return None;
    }
    Begin::at(hart, at, place, now)
}

/// What the kernel does with the three words the routine between two pieces hands it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afresh {
    /// The words and the clock agree: this piece is begun.
    Begin(Begin),
    /// The words are behind the clock: nothing is begun, and the hart waits for the edge.
    Wait,
    /// The words are of no piece the clock could name: the machine stops.
    Stop(Unbegun),
}

/// Why words handed between two pieces stop the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unbegun {
    /// They name no piece.
    NoPiece,
    /// They name an entry's first piece, which only an edge begins: an entry that is not
    /// begun where the hart's entry before it in its slice ends.
    FirstPiece,
    /// They are ahead of the clock, at this reading: a later slice or a later period, which
    /// time passing cannot make.
    Ahead {
        /// The count of the reading the kernel made.
        reading: u64,
    },
}

/// What `hart`'s kernel does with `words`, given the `reading` it made on being handed
/// them. Two things must agree before the piece is begun: the words and the clock.
///
/// Words that name no piece of `hart`'s stop the hart, and so do words of an entry's first
/// piece that only an edge begins: the first piece of an entry begun where the hart's entry
/// before it in the same slice ends, the program's after the kernel's scope's, may be
/// named. Otherwise the words are held to the reading as a place in time, the period and
/// then the slice: the period the words carry, or for a step, which carries none, the
/// reading's own; and the slice in which `hart` runs the words' entry, by the one function.
/// Ahead of the reading, which time passing cannot make, they stop the hart; and a reading
/// in period 0 is before every piece, since no piece runs there. Behind it, time has moved
/// on since the piece before ended: nothing is begun, and the hart waits for the edge.
/// Level with it, the piece is begun, unless the reading is in a slice whose entry the
/// schedule does not hold, or in a half of it in which the hart does not run the words'
/// entry: then too the hart waits, and the edge, which the timer already owes, stops it or
/// begins what it begins.
pub fn afresh(hart: Hart, words: Words, reading: Reading) -> Afresh {
    let Some(begin) = Begin::of_words(hart, words) else {
        return Afresh::Stop(Unbegun::NoPiece);
    };
    let entry = begin.piece.entry();
    if begin.place == FIRST_PLACE && !begun_where_one_ends(hart, entry) {
        return Afresh::Stop(Unbegun::FirstPiece);
    }
    let Some(slice) = slice_of(hart, entry) else {
        return Afresh::Stop(Unbegun::NoPiece);
    };
    let when = sos_clock::at(reading);
    let ahead = Afresh::Stop(Unbegun::Ahead {
        reading: reading.count(),
    });
    let Some(now) = Period::new(when.period) else {
        return ahead;
    };
    let period = begin.period().unwrap_or(now).tick().get();
    let words_at = (period, slice.get());
    let clock_at = (now.tick().get(), when.slice.get());
    match words_at.cmp(&clock_at) {
        Ordering::Greater => ahead,
        Ordering::Less => Afresh::Wait,
        Ordering::Equal
            if Course::of(when.slice.runs(hart), Half::of(reading)).holds(begin.entry) =>
        {
            Afresh::Begin(begin)
        }
        Ordering::Equal => Afresh::Wait,
    }
}

/// Which half of its slice a reading is in, by the clock: the first, where H0's drain and
/// send may begin and a program's step's call is taken, or the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Half {
    /// The first half.
    First,
    /// The second half.
    Second,
}

impl Half {
    /// The half `reading` is in.
    fn of(reading: Reading) -> Half {
        if sos_clock::in_first_half(reading) {
            Half::First
        } else {
            Half::Second
        }
    }
}

/// What a reading's place in time names on one hart.
enum Named {
    /// An entry the schedule does not hold.
    Unscheduled,
    /// Period 0, in which no piece runs.
    Boot,
    /// A slice of a period that runs in which the hart runs nothing.
    Nothing,
    /// A slice in which the hart begins an entry of its own at the reading's edge, in a
    /// period that runs.
    Entry {
        /// The entry's place in the schedule with a program.
        at: u64,
        /// The entry.
        entry: Scoped,
        /// The period.
        now: Period,
        /// The edge at which its time ends: the slice's end, or for the first of two halves
        /// the slice's middle.
        ends: EdgeAt,
    },
}

/// What `when`, a reading in half `half` of its slice, names on `hart` at an edge. No
/// period stops a hart (`records/briefs/115`, decided 2): every period after boot's runs.
/// What a hart runs in a slice is the clock's slice's to say, by `period`'s one function,
/// as it is for the observers' programs. An entry the schedule does not hold would name
/// nothing to begin, and the hart stops.
fn named(hart: Hart, when: When, half: Half) -> Named {
    let Some(now) = Period::new(when.period) else {
        return Named::Boot;
    };
    let runs = when.slice.runs(hart);
    let ends = match (runs, half) {
        (Runs::Halves(..), Half::First) => when.middle,
        _ => when.ends,
    };
    let Some(entry) = Course::of(runs, half).first() else {
        return Named::Nothing;
    };
    match place_of(entry) {
        Some(at) => Named::Entry {
            at,
            entry,
            now,
            ends,
        },
        None => Named::Unscheduled,
    }
}

/// The entries a hart runs from a reading in half `half` of a slice, one after another: the
/// one, the kernel's scope's and then the program's, or of two in the slice's halves the
/// half's. At most two, each with its place in the schedule with a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Course {
    /// The first entry, begun at the edge, if there is one.
    first: Option<Scoped>,
    /// The entry begun where the first ends, if there is one.
    then: Option<Scoped>,
}

impl Course {
    /// The course of `runs` from a reading in half `half`.
    fn of(runs: Runs, half: Half) -> Course {
        let (first, then) = match (runs, half) {
            (Runs::Nothing, _) => (None, None),
            (Runs::One(entry), _) => (Some(entry), None),
            (Runs::Then(kernel, program), _) => {
                (Some(Scoped::Kernel(kernel)), Some(Scoped::Program(program)))
            }
            (Runs::Halves(first, _), Half::First) => (Some(Scoped::Program(first)), None),
            (Runs::Halves(_, second), Half::Second) => (Some(Scoped::Program(second)), None),
        };
        Course { first, then }
    }

    /// The entry begun at the edge.
    const fn first(self) -> Option<Scoped> {
        self.first
    }

    /// Its entries, in order.
    fn entries(self) -> impl Iterator<Item = Scoped> {
        self.first.into_iter().chain(self.then)
    }

    /// Whether it holds the entry at place `at` of the schedule with a program.
    fn holds(self, at: u64) -> bool {
        self.entries().any(|entry| place_of(entry) == Some(at))
    }

    /// The place of the entry after the one at place `at`, if it holds both.
    fn after(self, at: u64) -> Option<u64> {
        let mut entries = self
            .entries()
            .skip_while(|entry| place_of(*entry) != Some(at));
        entries.next()?;
        place_of(entries.next()?)
    }

    /// Every piece of its entries, in order, each with its entry's place and its own place
    /// in its entry.
    fn pieces(self) -> impl Iterator<Item = (u64, u64, ScopedPiece)> {
        self.entries().flat_map(|entry| {
            let at = place_of(entry).unwrap_or(u64::MAX);
            (0..)
                .zip(pieces_of(entry))
                .map(move |(place, piece)| (at, place, piece))
        })
    }

    /// The kernel's piece that follows the one run of user pieces in its pieces, of one
    /// domain, entered once: its entry's place, its own place, and the piece; `None` where
    /// it has no user piece, or none of the kernel's after it.
    fn after_the_call(self) -> Option<(u64, u64, ScopedPiece)> {
        let mut pieces = self
            .pieces()
            .skip_while(|(_, _, piece)| !piece.domain().is_user());
        let (_, _, user) = pieces.next()?;
        let mut rest = pieces.skip_while(|(_, _, piece)| piece.domain() == user.domain());
        rest.next()
            .filter(|(_, _, piece)| !piece.domain().is_user())
    }
}

/// Whether the entry `entry` is begun on `hart` where the hart's entry before it in its
/// slice ends, and not by an edge: the program's entry after the kernel's scope's in the
/// vote, the record and a repair.
fn begun_where_one_ends(hart: Hart, entry: Scoped) -> bool {
    Slice::every().any(|slice| {
        matches!(slice.runs(hart), Runs::Then(_, program) if Scoped::Program(program) == entry)
    })
}

/// The place of `entry` in the schedule with a program, or `None` if it does not hold it.
fn place_of(entry: Scoped) -> Option<u64> {
    let place = with_a_program().position(|each| each == entry)?;
    u64::try_from(place).ok()
}

/// The piece at `place` in the entry at `entry` in the schedule with a program, or `None`
/// if they name none. The one function that says which piece two places name.
fn piece_at(entry: u64, place: u64) -> Option<ScopedPiece> {
    let entry = with_a_program().nth(usize::try_from(entry).ok()?)?;
    pieces_of(entry).nth(usize::try_from(place).ok()?)
}

/// The slice in which `hart` runs `entry`, by the one function, or `None` if it runs it in
/// none: a walk of the period's slices, a fixed few. Every entry is run in one slice by its
/// own hart, which `period`'s tests hold. The clock walks the slices, `Slice::every`, so no
/// reading is made up to name each.
fn slice_of(hart: Hart, entry: Scoped) -> Option<Slice> {
    Slice::every().find(|slice| slice.runs(hart).entries().any(|one| one == entry))
}

/// Every piece of `entry`, in order, from its first, each the `next` of the one before; and
/// for the program's doing, after its step, its copy as the machine takes it: on a call in
/// the first half of the slice, since a later one is refused.
fn pieces_of(entry: Scoped) -> impl Iterator<Item = ScopedPiece> {
    let copy = match entry {
        Scoped::Program(ProgramEntry::Doing) => {
            Some(ScopedPiece::Program(ProgramPiece::Copy(Call::InFirstHalf)))
        }
        Scoped::Program(_) | Scoped::Kernel(_) => None,
    };
    core::iter::successors(Some(entry.first_piece()), |piece: &ScopedPiece| {
        piece.next()
    })
    .chain(copy)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
