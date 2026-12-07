//! The map of a program's stored things: each has one place in the program's own run of
//! bytes, which the simulator lays after the kernel's scope's map for a system that has a
//! program. `programs.md`, "Everything stored for a program", and "Where a program's pages
//! lie": its stored things in a block of its own, and its value in a block apart.
//!
//! As the kernel's map: each thing a typed name, a place worked out from the counts and the
//! lengths, and in each phase its writers, [`Name::written_by`] the whole answer. The places
//! run end to end from zero to [`PROGRAM_MAP_LEN`], in the order of [`Name::all`]: the
//! value's two slots, each its bytes, the rows that changed and its label
//! (`records/briefs/141`, decided 2), the round numbers, the ring's first and second
//! answers, the OS members' answers, the votes, the references, the fixed things, and the
//! stage. Where they lie in the machine's pages is `paged`'s.
//!
//! A value is a program's state, in a room as long as the longest state a program of the
//! tables says, [`STATE_LEN`], and then its rows, the lower screen's, [`ROWS_LEN`]; the
//! stage's body is one value, as the step writes it.

use super::fixed::{Fixed, STEP_HART};
use crate::input::{COUNT_LEN, TYPED};
use crate::map::FIXED_LEN;
use crate::screen::lower::{CHANGED_LEN, LOWER_ROWS};
use crate::screen::COLUMNS;
use sos_types::program::FIXED;
use sos_types::{
    Hart, Phase, Seat, SlotId, Third, ANSWER_LEN, HARTS, LABEL_LEN, MEMBERS, OBSERVERS, ROUND_LEN,
    SLOTS, TICK_LEN, VOTE_LEN,
};

/// The room for a program's state at the start of its value: the longest state any program
/// of the tables says it has, the counter's or Bonk's (`records/briefs/141`, decided 2). A
/// program's state shorter than the room is followed by zeros.
pub const STATE_LEN: usize = {
    let mut longest = 0;
    let mut states: &[usize] = &[super::counter::STATE_LEN, super::bonk::STATE_LEN];
    while let [state, rest @ ..] = states {
        if *state > longest {
            longest = *state;
        }
        states = rest;
    }
    longest
};

/// The length of a program's rows in its value: the lower screen's rows, of the screen's
/// width, a byte to a cell.
pub const ROWS_LEN: usize = LOWER_ROWS * COLUMNS;

/// The length of a program's value: its state, then its rows (`programs.md`, "A program's
/// screen"; `records/briefs/141`, decided 2).
pub const VALUE_LEN: usize = STATE_LEN + ROWS_LEN;

/// The length of a stage's head: the taking of the period's keys, a count as a word and
/// sixteen bytes, as an input copy holds them (`programs.md`, "Keys").
pub const HEAD_LEN: usize = COUNT_LEN + TYPED;

/// How long one of the value's slots is: its bytes, then the rows that changed, then its
/// label.
const SLOT_LEN: usize = VALUE_LEN + CHANGED_LEN + LABEL_LEN;

/// Where the round numbers start: after the value's two slots.
const ROUNDS_AT: usize = SLOTS * SLOT_LEN;

/// Where the first answers of the program's ring start: for each observer in seat order, a
/// copy for each hart.
const FIRSTS_AT: usize = ROUNDS_AT + HARTS * ROUND_LEN;

/// Where the second answers start, laid out as the first.
const SECONDS_AT: usize = FIRSTS_AT + OBSERVERS * HARTS * ANSWER_LEN;

/// Where the OS members' answers about the program start: for each member, a copy for each
/// hart.
const ABOUTS_AT: usize = SECONDS_AT + OBSERVERS * HARTS * ANSWER_LEN;

/// Where the votes for the program start: for each hart, a copy for each hart.
const VOTES_AT: usize = ABOUTS_AT + MEMBERS * HARTS * ANSWER_LEN;

/// Where the OS members' references of the program's fixed things start.
const REFERENCES_AT: usize = VOTES_AT + HARTS * HARTS * VOTE_LEN;

/// Where the fixed things themselves start, in id order.
const FIXED_AT: usize = REFERENCES_AT + MEMBERS * FIXED * FIXED_LEN;

/// Where the stage starts: its period, then its head, then its body.
const STAGE_AT: usize = FIXED_AT + FIXED * FIXED_LEN;

/// How many bytes a program's map has: every place, end to end.
pub const PROGRAM_MAP_LEN: usize = STAGE_AT + TICK_LEN + HEAD_LEN + VALUE_LEN;

/// How many names a program has.
pub const NAMES: usize = SLOTS
    + SLOTS
    + SLOTS
    + HARTS
    + OBSERVERS * HARTS
    + OBSERVERS * HARTS
    + MEMBERS * HARTS
    + HARTS * HARTS
    + MEMBERS * FIXED
    + FIXED
    + 3;

/// The name of a stored thing of a program, or of its stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    /// The label of one of the value's two slots.
    Label(SlotId),
    /// The bytes of one of the value's two slots: the program's state, then its rows.
    Bytes(SlotId),
    /// Which rows of one of the value's two slots changed from the slot before it, as the
    /// kernel's copy found them (`records/briefs/141`, decided 3).
    Changed(SlotId),
    /// A hart's round number for the program.
    Round(Hart),
    /// One copy of a first answer of the program's ring.
    First {
        /// The observer of the program's ring that writes it.
        by: Seat,
        /// The hart whose copy it is, and whose gate reads it.
        copy: Hart,
    },
    /// One copy of a second answer of the program's ring.
    Second {
        /// The observer of the program's ring that writes it.
        by: Seat,
        /// The hart whose copy it is.
        copy: Hart,
    },
    /// One copy of an OS member's answer about the program.
    About {
        /// The member of the OS's ring that writes it.
        by: Third,
        /// The hart whose copy it is, and whose gate reads it.
        copy: Hart,
    },
    /// One copy of a vote for the program.
    Vote {
        /// The hart that voted.
        by: Hart,
        /// The hart whose copy it is, and whose record reads it.
        copy: Hart,
    },
    /// An OS member's reference of a program's piece of code or page table.
    Reference {
        /// The member of the OS's ring that holds it.
        member: Third,
        /// The fixed thing it is a reference of.
        of: Fixed,
    },
    /// A program's piece of code or page table itself.
    Fixed(Fixed),
    /// The period the stage was last filled in, written last at the fill.
    StagePeriod,
    /// The stage's head: the period's keys, as the kernel took them.
    Head,
    /// The stage's body: the pattern at the fill, then what the step writes.
    Body,
}

impl Name {
    /// Every name of a program, in the order of their places.
    pub fn all() -> impl Iterator<Item = Name> {
        let slots = SlotId::ALL
            .into_iter()
            .flat_map(|slot| [Name::Bytes(slot), Name::Changed(slot), Name::Label(slot)]);
        let rounds = Hart::ALL.map(Name::Round);
        let firsts = Seat::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::First { by, copy }));
        let seconds = Seat::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::Second { by, copy }));
        let abouts = Third::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::About { by, copy }));
        let votes = Hart::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::Vote { by, copy }));
        let references = Third::ALL
            .into_iter()
            .flat_map(|member| Fixed::all().map(move |of| Name::Reference { member, of }));
        slots
            .chain(rounds)
            .chain(firsts)
            .chain(seconds)
            .chain(abouts)
            .chain(votes)
            .chain(references)
            .chain(Fixed::all().map(Name::Fixed))
            .chain([Name::StagePeriod, Name::Head, Name::Body])
    }

    /// Where this thing is in the program's map.
    pub fn place(self) -> Place {
        let grid = |row: usize, column: usize, columns: usize| {
            row.saturating_mul(columns).saturating_add(column)
        };
        match self {
            Name::Bytes(slot) => Place::nth(0, slot.index(), SLOT_LEN, VALUE_LEN),
            Name::Changed(slot) => Place::nth(VALUE_LEN, slot.index(), SLOT_LEN, CHANGED_LEN),
            Name::Label(slot) => {
                Place::nth(VALUE_LEN + CHANGED_LEN, slot.index(), SLOT_LEN, LABEL_LEN)
            }
            Name::Round(hart) => Place::nth(ROUNDS_AT, hart.index(), ROUND_LEN, ROUND_LEN),
            Name::First { by, copy } => Place::nth(
                FIRSTS_AT,
                grid(by.index(), copy.index(), HARTS),
                ANSWER_LEN,
                ANSWER_LEN,
            ),
            Name::Second { by, copy } => Place::nth(
                SECONDS_AT,
                grid(by.index(), copy.index(), HARTS),
                ANSWER_LEN,
                ANSWER_LEN,
            ),
            Name::About { by, copy } => Place::nth(
                ABOUTS_AT,
                grid(by.index(), copy.index(), HARTS),
                ANSWER_LEN,
                ANSWER_LEN,
            ),
            Name::Vote { by, copy } => Place::nth(
                VOTES_AT,
                grid(by.index(), copy.index(), HARTS),
                VOTE_LEN,
                VOTE_LEN,
            ),
            Name::Reference { member, of } => Place::nth(
                REFERENCES_AT,
                grid(member.index(), of.id().index(), FIXED),
                FIXED_LEN,
                FIXED_LEN,
            ),
            Name::Fixed(fixed) => Place::nth(FIXED_AT, fixed.id().index(), FIXED_LEN, FIXED_LEN),
            Name::StagePeriod => Place::nth(STAGE_AT, 0, TICK_LEN, TICK_LEN),
            Name::Head => Place::nth(STAGE_AT + TICK_LEN, 0, HEAD_LEN, HEAD_LEN),
            Name::Body => Place::nth(STAGE_AT + TICK_LEN + HEAD_LEN, 0, VALUE_LEN, VALUE_LEN),
        }
    }

    /// Whether `by` may write this thing in phase `phase`: `programs.md`, "Everything stored
    /// for a program", the column "Its one writer". The value, its slots' bytes, rows that
    /// changed and labels, the stage's period and its head by the kernel of the step's
    /// hart, in the work alone; the stage's body by that
    /// kernel and by the step, in the work alone. A round number and a vote by its hart's
    /// kernel; an answer of the program's ring by its observer; an OS member's answer about
    /// it and its references by that member. A piece's code or page table by nobody, and in
    /// repair by the kernel of the hart that enters the piece. Nobody writes nothing.
    pub fn written_by(self, phase: Phase, by: Writer) -> bool {
        let work = phase == Phase::Work;
        let step_kernel = by == Writer::Kernel(STEP_HART);
        match self {
            Name::Label(_) | Name::Bytes(_) | Name::Changed(_) | Name::StagePeriod | Name::Head => {
                work && step_kernel
            }
            Name::Body => work && (step_kernel || by == Writer::Step),
            Name::Round(hart) | Name::Vote { by: hart, .. } => by == Writer::Kernel(hart),
            Name::First { by: seat, .. } | Name::Second { by: seat, .. } => {
                by == Writer::Observer(seat)
            }
            Name::About { by: member, .. } | Name::Reference { member, .. } => {
                by == Writer::Member(member)
            }
            Name::Fixed(fixed) => phase == Phase::Repair && by == Writer::Kernel(fixed.hart()),
        }
    }
}

/// Where a program's stored thing is: its first byte's offset in the program's map, and
/// its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    offset: usize,
    length: usize,
}

impl Place {
    /// The place of the thing at `index` in a run of things `stride` apart that starts at
    /// `base`, `length` long.
    const fn nth(base: usize, index: usize, stride: usize, length: usize) -> Place {
        Place {
            offset: base.saturating_add(index.saturating_mul(stride)),
            length,
        }
    }

    /// The offset of its first byte from the start of the program's map.
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// How many bytes it has.
    pub const fn length(self) -> usize {
        self.length
    }

    /// The offset just past its last byte: at most [`PROGRAM_MAP_LEN`].
    pub const fn end(self) -> usize {
        self.offset.saturating_add(self.length)
    }
}

/// Who writes a stored thing of a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writer {
    /// A hart's kernel.
    Kernel(Hart),
    /// A member of the OS's ring, in its entry for the program.
    Member(Third),
    /// An observer of the program's ring.
    Observer(Seat),
    /// The program's step: the second writer of its stage's body.
    Step,
    /// Nobody.
    Nobody,
}
