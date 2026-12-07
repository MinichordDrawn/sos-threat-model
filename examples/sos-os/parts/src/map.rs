//! The memory map: every stored thing of `protocol.md`'s table, and every doing's stage,
//! has exactly one place in one flat run of bytes. `protocol.md`, "Everything that is
//! stored"; `design.md`, "What the system controls", where state lives.
//!
//! Each stored thing has a typed name, and a name has one place and, in each phase, one
//! writer, but a stage's bytes, which its doing's step writes as well, in the work phase:
//! `Name::written_by` is the whole answer to who may write. A stage is its period, the
//! period it was last filled in, then its bytes. All this is
//! worked out from the counts and lengths in `types` and from the scope's tables, and
//! nothing about them is stored: a part added to the tables, or a count changed in
//! `types`, moves every place with it. [`Name::all`] goes through every name in the order
//! of their places, which run end to end from zero to [`MAP_LEN`] with no gap.
//!
//! The map is flat and has no pages: it is the simulator's packed run, which has no pages to
//! protect. Where each name lies in the pages of stage 3, each writer's things and each
//! instance on pages of their own, is `paged`, from the same names and the same lengths.
//!
//! The stacks have no place in this map: the kernel's stack and each user domain's are
//! pages of `page`, and nothing of them is a name. The simulator has none.

use crate::fixed::{Fixed, FIXED};
use crate::input::{CopyId, COPIES, DEVICE, INPUT_LEN};

use crate::tables::{Doing, Row, PARTS, PART_TABLE, STEPS};
use sos_rules::view::PartRow;
use sos_types::{
    FixedId, Hart, Instance, Phase, Seat, Side, SlotId, Third, ANSWER_LEN, HARTS, INSTANCES,
    LABEL_LEN, MEMBERS, OBSERVERS, ROUND_LEN, SIDES, SLOTS, TICK_LEN, VOTE_LEN,
};

/// The length of every piece of code and every page table, and of every reference of one,
/// in this stage. In the simulator they are bytes that are compared and copied, and every
/// byte of one is tried alike, so one word loses nothing. Real code and page tables come
/// with the kernel, and their lengths with it.
pub const FIXED_LEN: usize = 8;

// A fixed thing of no bytes would have a place that covers nothing, and a change to it
// could never be seen. Such a length does not build.
const _: () = assert!(FIXED_LEN > 0, "a fixed thing has no bytes");

/// How many bytes the map has: every place, end to end.
pub const MAP_LEN: usize = INPUTS_AT + COPIES * INPUT_LEN;

// The map is in runs, one for each kind of name, in this order. Each run's start is worked
// out when compiled, where an overflow does not build. The two runs whose length depends on
// the parts' sizes, the slots and the stages, are summed by `run_len`, the one function for
// it, here and at run time alike. It saturates rather than fail, so that it is total at run
// time, and a sum that saturated here would be `usize::MAX`, which the starts and `MAP_LEN`
// below then add to: an overflow, which does not build.

/// The size of each part, in table order: the part table's sizes, kept once when compiled
/// so that `run_len` can be handed them both here and at run time.
const SIZES: [usize; PARTS] = {
    let mut sizes = [0; PARTS];
    let mut out: &mut [usize] = &mut sizes;
    let mut rows: &[PartRow] = &PART_TABLE;
    while let ([size, out_tail @ ..], [row, rows_tail @ ..]) = (out, rows) {
        *size = row.size();
        out = out_tail;
        rows = rows_tail;
    }
    sizes
};

/// The bytes one part of size `size` takes in a run where each part takes `copies` things
/// of `header` bytes and then the part's bytes: a slot is a label and the part's bytes, a
/// stage the part's bytes alone.
const fn part_len(size: usize, copies: usize, header: usize) -> usize {
    copies.saturating_mul(header.saturating_add(size))
}

/// The bytes the first `rows` parts of `sizes` take in a run, each taking
/// [`part_len`]. Every part's start in a run, and every run's length, is this.
const fn run_len(sizes: &[usize], rows: usize, copies: usize, header: usize) -> usize {
    let mut rest = sizes;
    let mut left = rows;
    let mut len: usize = 0;
    while let [size, tail @ ..] = rest {
        if left == 0 {
            break;
        }
        len = len.saturating_add(part_len(*size, copies, header));
        left = left.saturating_sub(1);
        rest = tail;
    }
    len
}

/// The bytes of every part's slots: for each part in table order, its instances in the
/// order of `Instance::ALL`, each instance's slots in the order of `SlotId::ALL`, and each
/// slot its label and then its bytes.
const SLOTS_LEN: usize = run_len(&SIZES, PARTS, SLOTS_PER_PART, LABEL_LEN);

/// How many slots a part has: two for each instance.
const SLOTS_PER_PART: usize = INSTANCES * SLOTS;

/// Where the round numbers start: one for each hart, in hart order.
const ROUNDS_AT: usize = SLOTS_LEN;

/// Where the first answers start: for each observer in seat order, a copy for each hart.
const FIRSTS_AT: usize = ROUNDS_AT + HARTS * ROUND_LEN;

/// Where the second answers start, laid out as the first.
const SECONDS_AT: usize = FIRSTS_AT + OBSERVERS * HARTS * ANSWER_LEN;

/// Where the votes start: for each hart that votes, a copy for each hart.
const VOTES_AT: usize = SECONDS_AT + OBSERVERS * HARTS * ANSWER_LEN;

/// Where the references start: for each member, one of each fixed thing in id order.
const REFERENCES_AT: usize = VOTES_AT + HARTS * HARTS * VOTE_LEN;

/// Where the fixed things themselves start, in id order.
const FIXED_AT: usize = REFERENCES_AT + MEMBERS * FIXED * FIXED_LEN;

/// Where the stages start: for each step in table order, one for each side.
const STAGES_AT: usize = FIXED_AT + FIXED * FIXED_LEN;

/// The bytes of every stage: for each step in table order, one for each side. A stage is
/// as long as its step's part.
const STAGES_LEN: usize = run_len(&SIZES, PARTS, SIDES, TICK_LEN);

/// Where the input copies start: the three, in the order the drain writes them.
const INPUTS_AT: usize = STAGES_AT + STAGES_LEN;

/// How many names there are: one for each place in the map.
pub const NAMES: usize = NAMES_PER_SLOT * PARTS * INSTANCES * SLOTS
    + HARTS
    + LOOKS * OBSERVERS * HARTS
    + HARTS * HARTS
    + MEMBERS * FIXED
    + FIXED
    + NAMES_PER_STAGE * STEPS * SIDES
    + COPIES;

/// How many names a slot has: its label and its bytes, which are two writes.
const NAMES_PER_SLOT: usize = 2;

/// How many names a stage has: its period and its bytes, which are two writes.
const NAMES_PER_STAGE: usize = 2;

/// How many looks a period has, the first and the second, and so how many answers each
/// observer writes for each hart.
const LOOKS: usize = 2;

/// The name of a stored thing, or of a doing's stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    /// A slot's label: of a part, in one of its instances, one of the two slots.
    Label {
        /// The part's row.
        row: Row,
        /// Whose instance.
        instance: Instance,
        /// Which of the instance's two slots.
        slot: SlotId,
    },
    /// A slot's bytes: of a part, in one of its instances, one of the two slots.
    Bytes {
        /// The part's row.
        row: Row,
        /// Whose instance.
        instance: Instance,
        /// Which of the instance's two slots.
        slot: SlotId,
    },
    /// A hart's round number.
    Round(Hart),
    /// One copy of a first answer: the one the observer in `by` writes for `copy`.
    First {
        /// The observer that writes it.
        by: Seat,
        /// The hart whose copy it is, and whose gate reads it.
        copy: Hart,
    },
    /// One copy of a second answer: the one the observer in `by` writes for `copy`.
    Second {
        /// The observer that writes it.
        by: Seat,
        /// The hart whose copy it is, and whose gate reads it.
        copy: Hart,
    },
    /// One copy of a vote: the one hart `by` writes for `copy`.
    Vote {
        /// The hart that voted.
        by: Hart,
        /// The hart whose copy it is, and whose record reads it.
        copy: Hart,
    },
    /// A member's reference of a fixed thing.
    Reference {
        /// The member that holds it.
        member: Third,
        /// The fixed thing it is a reference of.
        of: Fixed,
    },
    /// A piece of code or a page table itself.
    Fixed(Fixed),
    /// The period a doing's stage was last filled in: the first part of the stage,
    /// written by its doing's kernel after the fill's pattern, and never by the step.
    StagePeriod(Doing),
    /// A doing's stage's bytes: filled with the pattern by its doing's kernel, then
    /// written by its step.
    Stage(Doing),
    /// An input copy: written by the device's hart's kernel, in its drain, and by nobody
    /// else (`edge.md`, "Input").
    Input(CopyId),
}

impl Name {
    /// Every name, in the order of their places in the map.
    pub fn all() -> impl Iterator<Item = Name> {
        let slots = Row::all().flat_map(|row| {
            Instance::ALL.into_iter().flat_map(move |instance| {
                SlotId::ALL.into_iter().flat_map(move |slot| {
                    [
                        Name::Label {
                            row,
                            instance,
                            slot,
                        },
                        Name::Bytes {
                            row,
                            instance,
                            slot,
                        },
                    ]
                })
            })
        });
        let rounds = Hart::ALL.map(Name::Round);
        let firsts = Seat::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::First { by, copy }));
        let seconds = Seat::ALL
            .into_iter()
            .flat_map(|by| Hart::ALL.map(|copy| Name::Second { by, copy }));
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
            .chain(votes)
            .chain(references)
            .chain(Fixed::all().map(Name::Fixed))
            .chain(Doing::all().flat_map(|doing| [Name::StagePeriod(doing), Name::Stage(doing)]))
            .chain(CopyId::ALL.map(Name::Input))
    }

    /// The name whose place holds byte `offset` of the map, or `None` at or past
    /// [`MAP_LEN`]. The inverse of [`Name::place`]: worked out from the same runs and
    /// counts, a fixed number of comparisons to find the run and a division to find the
    /// thing in it, and never a search through every name.
    pub fn at(offset: usize) -> Option<Name> {
        if offset < ROUNDS_AT {
            slot_name_at(offset)
        } else if offset < FIRSTS_AT {
            Hart::from_index(nth(offset, ROUNDS_AT, ROUND_LEN)?).map(Name::Round)
        } else if offset < SECONDS_AT {
            let (by, copy) = cell(nth(offset, FIRSTS_AT, ANSWER_LEN)?, HARTS)?;
            let (by, copy) = (Seat::from_index(by)?, Hart::from_index(copy)?);
            Some(Name::First { by, copy })
        } else if offset < VOTES_AT {
            let (by, copy) = cell(nth(offset, SECONDS_AT, ANSWER_LEN)?, HARTS)?;
            let (by, copy) = (Seat::from_index(by)?, Hart::from_index(copy)?);
            Some(Name::Second { by, copy })
        } else if offset < REFERENCES_AT {
            let (by, copy) = cell(nth(offset, VOTES_AT, VOTE_LEN)?, HARTS)?;
            let (by, copy) = (Hart::from_index(by)?, Hart::from_index(copy)?);
            Some(Name::Vote { by, copy })
        } else if offset < FIXED_AT {
            let (member, of) = cell(nth(offset, REFERENCES_AT, FIXED_LEN)?, FIXED)?;
            let member = Third::from_index(member)?;
            let of = Fixed::from_id(FixedId::new(of)?)?;
            Some(Name::Reference { member, of })
        } else if offset < STAGES_AT {
            let id = FixedId::new(nth(offset, FIXED_AT, FIXED_LEN)?)?;
            Fixed::from_id(id).map(Name::Fixed)
        } else if offset < INPUTS_AT {
            stage_name_at(offset)
        } else if offset < MAP_LEN {
            CopyId::from_index(nth(offset, INPUTS_AT, INPUT_LEN)?).map(Name::Input)
        } else {
            None
        }
    }

    /// Where this thing is in the map.
    pub fn place(self) -> Place {
        match self {
            Name::Label {
                row,
                instance,
                slot,
            } => Place {
                offset: slot_at(row, instance, slot),
                length: LABEL_LEN,
            },
            Name::Bytes {
                row,
                instance,
                slot,
            } => Place {
                offset: slot_at(row, instance, slot).saturating_add(LABEL_LEN),
                length: row.part_row().size(),
            },
            Name::Round(hart) => Place::nth(ROUNDS_AT, hart.index(), ROUND_LEN),
            Name::First { by, copy } => {
                Place::nth(FIRSTS_AT, grid(by.index(), copy.index(), HARTS), ANSWER_LEN)
            }
            Name::Second { by, copy } => Place::nth(
                SECONDS_AT,
                grid(by.index(), copy.index(), HARTS),
                ANSWER_LEN,
            ),
            Name::Vote { by, copy } => {
                Place::nth(VOTES_AT, grid(by.index(), copy.index(), HARTS), VOTE_LEN)
            }
            Name::Reference { member, of } => Place::nth(
                REFERENCES_AT,
                grid(member.index(), of.id().index(), FIXED),
                FIXED_LEN,
            ),
            Name::Fixed(fixed) => Place::nth(FIXED_AT, fixed.id().index(), FIXED_LEN),
            Name::StagePeriod(doing) => Place {
                offset: stage_at(doing),
                length: TICK_LEN,
            },
            Name::Stage(doing) => Place {
                offset: stage_at(doing).saturating_add(TICK_LEN),
                length: doing.row().part_row().size(),
            },
            Name::Input(copy) => Place::nth(INPUTS_AT, copy.index(), INPUT_LEN),
        }
    }

    /// The one writer of this thing in phase `phase`: `protocol.md`'s column "Its one
    /// writer". A piece of code or a page table is written by nobody outside the repair
    /// phase, and in it by the hart [`Fixed::repair_writer`] names, or by nobody for a
    /// hart's own kernel. Every other name has one writer in every phase. A side's slots
    /// are written by the kernel of the hart the step table names for that side, and a
    /// member's copy by its member. A stage is in no row of the table: the writer named
    /// here is the kernel of the hart that does the doing, which fills it. It has a second
    /// writer, the doing's step, and is written in the work phase only: who may write a
    /// thing, and when, is [`Name::written_by`]. An input copy is written by the device's
    /// hart's kernel, `edge.md`, "Input", in the in slice alone.
    pub fn writer(self, phase: Phase) -> Writer {
        match self {
            Name::Label { row, instance, .. } | Name::Bytes { row, instance, .. } => match instance
            {
                Instance::Side(side) => Writer::Kernel(Doing::new(row, side).hart()),
                Instance::Member(member) => Writer::Observer(Seat::Member(member)),
            },
            Name::Round(hart) | Name::Vote { by: hart, .. } => Writer::Kernel(hart),
            Name::First { by, .. } | Name::Second { by, .. } => Writer::Observer(by),
            Name::Reference { member, .. } => Writer::Observer(Seat::Member(member)),
            Name::Fixed(fixed) => match (phase, fixed.repair_writer()) {
                (Phase::Repair, Some(hart)) => Writer::Kernel(hart),
                _ => Writer::Nobody,
            },
            Name::Stage(doing) | Name::StagePeriod(doing) => Writer::Kernel(doing.hart()),
            Name::Input(_) => Writer::Kernel(DEVICE),
        }
    }

    /// Whether `by` may write this thing in phase `phase`. A stage is written in the work
    /// phase only: its bytes by its doing's kernel, which fills them, and by its doing's
    /// step, which writes what it leaves; its period by its doing's kernel alone, after the
    /// fill. In no other phase, by nobody else. An input copy is written by its one writer
    /// in the phase of the in slice alone, the first look's: the in slice lies before the
    /// first look, and `types` has no phase of its own for it. Every other thing is
    /// written by its one writer of [`Name::writer`] in that phase. Nobody writes nothing.
    pub fn written_by(self, phase: Phase, by: Writer) -> bool {
        match (self, by) {
            (_, Writer::Nobody) => false,
            (Name::Stage(doing), Writer::Step(step)) => phase == Phase::Work && step == doing,
            (Name::Stage(_) | Name::StagePeriod(_), _) => {
                phase == Phase::Work && self.writer(phase) == by
            }
            (Name::Input(_), _) => phase == Phase::FirstLook && self.writer(phase) == by,
            _ => self.writer(phase) == by,
        }
    }
}

// Below, offsets are worked out at run time with saturating arithmetic, which is total.
// It never saturates: every offset worked out is at most `MAP_LEN`, which was added up
// exactly when compiled, and the tests go through every name and hold each place inside
// the map. Saturating, rather than checked, keeps every function here total with no
// `None` that could never come.

/// Where slot `slot` of `instance` of `row`'s part starts: its label, then its bytes.
fn slot_at(row: Row, instance: Instance, slot: SlotId) -> usize {
    let size = row.part_row().size();
    let slot_len = LABEL_LEN.saturating_add(size);
    let parts_before = run_len(&SIZES, row.number(), SLOTS_PER_PART, LABEL_LEN);
    at(
        parts_before,
        grid(instance.index(), slot.index(), SLOTS),
        slot_len,
    )
}

/// The name of the slot whose label or bytes hold byte `offset`, which is in the run of
/// slots: the row whose slots hold it, then the slot in that row, then whether the byte
/// is in its label or its bytes.
fn slot_name_at(offset: usize) -> Option<Name> {
    let (row, within) = row_at(offset, 0, SLOTS_PER_PART, LABEL_LEN)?;
    let slot_len = LABEL_LEN.saturating_add(row.part_row().size());
    let (instance, slot) = cell(within.checked_div(slot_len)?, SLOTS)?;
    let (instance, slot) = (Instance::from_index(instance)?, SlotId::from_index(slot)?);
    if within.checked_rem(slot_len)? < LABEL_LEN {
        Some(Name::Label {
            row,
            instance,
            slot,
        })
    } else {
        Some(Name::Bytes {
            row,
            instance,
            slot,
        })
    }
}

/// Where `doing`'s stage starts: its period, then its bytes.
fn stage_at(doing: Doing) -> usize {
    let row = doing.row();
    let stage_len = TICK_LEN.saturating_add(row.part_row().size());
    let stages_before = run_len(&SIZES, row.number(), SIDES, TICK_LEN);
    at(
        STAGES_AT.saturating_add(stages_before),
        doing.side().index(),
        stage_len,
    )
}

/// The name of the stage's period or bytes that holds byte `offset`, which is in the run
/// of stages.
fn stage_name_at(offset: usize) -> Option<Name> {
    let (row, within) = row_at(offset, STAGES_AT, SIDES, TICK_LEN)?;
    let stage_len = TICK_LEN.saturating_add(row.part_row().size());
    let side = Side::from_index(within.checked_div(stage_len)?)?;
    let doing = Doing::new(row, side);
    if within.checked_rem(stage_len)? < TICK_LEN {
        Some(Name::StagePeriod(doing))
    } else {
        Some(Name::Stage(doing))
    }
}

/// The row of a run that starts at `base`, laid out as [`run_len`] adds it up, whose
/// bytes hold `offset`, and how far into that row's bytes it is.
fn row_at(offset: usize, base: usize, copies: usize, header: usize) -> Option<(Row, usize)> {
    Row::all().find_map(|row| {
        let start = base.saturating_add(run_len(&SIZES, row.number(), copies, header));
        let within = offset.checked_sub(start)?;
        let length = part_len(row.part_row().size(), copies, header);
        (within < length).then_some((row, within))
    })
}

/// The index of the thing that holds byte `offset` in a run of things of `length` bytes
/// each that starts at `base`: the inverse of [`at`].
fn nth(offset: usize, base: usize, length: usize) -> Option<usize> {
    offset.checked_sub(base)?.checked_div(length)
}

/// The pair `(row, column)` at place `index` of a grid with `columns` to a row: the
/// inverse of [`grid`].
pub(crate) fn cell(index: usize, columns: usize) -> Option<(usize, usize)> {
    Some((index.checked_div(columns)?, index.checked_rem(columns)?))
}

/// `base + index * stride`.
const fn at(base: usize, index: usize, stride: usize) -> usize {
    base.saturating_add(index.saturating_mul(stride))
}

/// The place of the pair `(row, column)` in a grid with `columns` to a row, counted along
/// the rows.
pub(crate) const fn grid(row: usize, column: usize, columns: usize) -> usize {
    at(column, row, columns)
}

/// Where a stored thing is: its first byte's offset in the map, and its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    offset: usize,
    length: usize,
}

impl Place {
    /// The place of the thing at `index` in a run of things of `length` bytes each that
    /// starts at `base`.
    const fn nth(base: usize, index: usize, length: usize) -> Place {
        Place {
            offset: at(base, index, length),
            length,
        }
    }

    /// The offset of its first byte from the start of the map.
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// How many bytes it has.
    pub const fn length(self) -> usize {
        self.length
    }

    /// The offset just past its last byte: at most [`MAP_LEN`].
    pub const fn end(self) -> usize {
        self.offset.saturating_add(self.length)
    }
}

/// Who writes a stored thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writer {
    /// A hart's kernel.
    Kernel(Hart),
    /// An observer of the kernel's ring.
    Observer(Seat),
    /// A doing's step: the second writer of its stage, in the work phase.
    Step(Doing),
    /// Nobody.
    Nobody,
}

impl Writer {
    /// The hart whose kernel the writer runs in: a kernel's own hart, or the hart that
    /// carries the observer. `None` for nobody.
    pub const fn hart(self) -> Option<Hart> {
        match self {
            Writer::Kernel(hart) => Some(hart),
            Writer::Observer(seat) => Some(seat.hart()),
            Writer::Step(doing) => Some(doing.hart()),
            Writer::Nobody => None,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::fixed::Owner;
    use crate::input::InputCopy;
    use crate::kernel_part::KERNEL_PART_LEN;
    use crate::tables::KERNEL_PART;
    use crate::tables::STEP_TABLE;
    use sos_types::{First, Label, Round, Say, Second, Side, Tick, Verdict, Vote};

    /// How many names of each kind there are, worked out from the counts.
    const KINDS_OF_NAME: [usize; 11] = [
        PARTS * INSTANCES * SLOTS,
        PARTS * INSTANCES * SLOTS,
        HARTS,
        OBSERVERS * HARTS,
        OBSERVERS * HARTS,
        HARTS * HARTS,
        MEMBERS * FIXED,
        FIXED,
        STEPS * SIDES,
        STEPS * SIDES,
        3,
    ];

    /// Which of the eleven kinds a name is, in the order of the map.
    fn kind(name: Name) -> usize {
        match name {
            Name::Label { .. } => 0,
            Name::Bytes { .. } => 1,
            Name::Round(_) => 2,
            Name::First { .. } => 3,
            Name::Second { .. } => 4,
            Name::Vote { .. } => 5,
            Name::Reference { .. } => 6,
            Name::Fixed(_) => 7,
            Name::StagePeriod(_) => 8,
            Name::Stage(_) => 9,
            Name::Input(_) => 10,
        }
    }

    #[test]
    fn every_name_is_gone_through_once_and_there_are_as_many_as_the_counts_give() {
        let mut counts = [0; 11];
        for name in Name::all() {
            counts[kind(name)] += 1;
            assert_eq!(
                Name::all().filter(|other| *other == name).count(),
                1,
                "{name:?}"
            );
        }
        assert_eq!(counts, KINDS_OF_NAME);
        assert_eq!(
            counts.iter().sum::<usize>(),
            159,
            "the first scope's count, by hand"
        );
        assert_eq!(NAMES, 159);
    }

    /// The length of the byte form of what `name` names, taken from the types themselves.
    fn form_length(name: Name) -> usize {
        let clear = Verdict::Clear { round: Round::ZERO };
        match name {
            Name::Label { .. } => Label::Empty.encode().len(),
            Name::Bytes { row, .. } => row.part_row().start().len(),
            Name::Round(_) => Round::ZERO.encode().len(),
            Name::First { .. } => First::new(Tick::BOOT, clear).encode().len(),
            Name::Second { .. } => Second::new(Tick::BOOT, clear).encode().len(),
            Name::Vote { .. } => Vote::new(Tick::BOOT, Say::No).encode().len(),
            Name::Reference { .. } | Name::Fixed(_) => FIXED_LEN,
            Name::StagePeriod(_) => Tick::BOOT.encode().len(),
            Name::Stage(doing) => doing.row().part_row().start().len(),
            Name::Input(_) => InputCopy::BOOT.encode().len(),
        }
    }

    #[test]
    fn every_place_has_the_length_its_type_s_byte_form_has() {
        for name in Name::all() {
            assert_eq!(name.place().length(), form_length(name), "{name:?}");
        }
        let row = Row::of(KERNEL_PART).unwrap();
        let bytes = Name::Bytes {
            row,
            instance: Instance::Side(Side::A),
            slot: SlotId::Zero,
        };
        assert_eq!(bytes.place().length(), KERNEL_PART_LEN);
        let stage = Name::Stage(Doing::new(row, Side::B));
        assert_eq!(stage.place().length(), KERNEL_PART_LEN);
    }

    #[test]
    fn every_place_has_a_length_above_zero() {
        for name in Name::all() {
            assert!(name.place().length() > 0, "{name:?} has no bytes");
        }
    }

    #[test]
    fn a_piece_of_code_a_page_table_and_a_reference_are_each_one_word_of_eight_bytes() {
        let word = 8;
        assert_eq!(FIXED_LEN, word);
        for name in Name::all() {
            if matches!(name, Name::Reference { .. } | Name::Fixed(_)) {
                assert_eq!(name.place().length(), word, "{name:?}");
            }
        }
    }

    #[test]
    fn no_two_places_overlap_and_together_they_cover_every_byte_from_zero_to_the_total() {
        let mut covered = [0_usize; MAP_LEN];
        for name in Name::all() {
            let place = name.place();
            assert!(
                place.offset() + place.length() <= MAP_LEN,
                "{name:?} is past the end"
            );
            assert_eq!(place.end(), place.offset() + place.length());
            for byte in &mut covered[place.offset()..place.end()] {
                *byte += 1;
            }
        }
        for (at, count) in covered.iter().enumerate() {
            assert_eq!(*count, 1, "byte {at} is in {count} places");
        }
    }

    #[test]
    fn every_byte_of_the_map_gives_back_the_name_whose_place_holds_it() {
        let mut seen = 0;
        for name in Name::all() {
            let place = name.place();
            for offset in place.offset()..place.end() {
                assert_eq!(Name::at(offset), Some(name), "byte {offset}");
                seen += 1;
            }
        }
        assert_eq!(seen, MAP_LEN);
    }

    #[test]
    fn no_byte_at_or_past_the_end_of_the_map_has_a_name() {
        for offset in [MAP_LEN, MAP_LEN + 1, MAP_LEN + 4096, usize::MAX] {
            assert_eq!(Name::at(offset), None, "{offset}");
        }
    }

    #[test]
    fn the_names_go_through_the_map_end_to_end_in_order() {
        let mut at = 0;
        for name in Name::all() {
            assert_eq!(name.place().offset(), at, "{name:?}");
            at += name.place().length();
        }
        assert_eq!(at, MAP_LEN);
    }

    #[test]
    fn a_run_is_as_long_as_its_rows_parts_each_taken_so_many_times_with_a_header() {
        let sizes = [3, 5];
        let (slots, label) = (10, 17);
        assert_eq!(run_len(&sizes, 0, slots, label), 0);
        assert_eq!(run_len(&sizes, 1, slots, label), 10 * (17 + 3));
        assert_eq!(
            run_len(&sizes, 2, slots, label),
            10 * (17 + 3) + 10 * (17 + 5)
        );
        assert_eq!(
            run_len(&sizes, 3, slots, label),
            10 * (17 + 3) + 10 * (17 + 5)
        );
        let sides = 2;
        assert_eq!(run_len(&sizes, 1, sides, 0), 2 * 3);
        assert_eq!(run_len(&sizes, 2, sides, 0), 2 * 3 + 2 * 5);
        assert_eq!(part_len(5, slots, label), 10 * (17 + 5));
    }

    #[test]
    fn the_map_s_sums_are_the_one_run_length_over_the_part_table() {
        assert_eq!(SIZES, PART_TABLE.map(|row| row.size()));
        assert_eq!(SLOTS_LEN, run_len(&SIZES, PARTS, SLOTS_PER_PART, LABEL_LEN));
        assert_eq!(STAGES_LEN, run_len(&SIZES, PARTS, SIDES, TICK_LEN));
    }

    #[test]
    fn the_first_scope_s_map_is_as_long_as_its_things_added_by_hand() {
        let slots = 5 * 2 * (17 + 72);
        let rounds = 4 * 8;
        let answers = 2 * 4 * 4 * 18;
        let votes = 4 * 4 * 18;
        let references = 3 * 20 * FIXED_LEN;
        let fixed = 20 * FIXED_LEN;
        let stages = 2 * (8 + 72);
        let inputs = 3 * (8 + 16 + 8);
        let total = slots + rounds + answers + votes + references + fixed + stages + inputs;
        assert_eq!(MAP_LEN, total);
        assert_eq!(MAP_LEN, 2682);
    }

    /// The writer `protocol.md`'s table gives, row by row, said again here apart from the
    /// code under test, in phase `phase`.
    fn table_writer(name: Name, phase: Phase) -> Writer {
        match name {
            // "A part's value. A side's instance: the hart of that side that the step table
            // names for the part. A copy: its member."
            Name::Label { row, instance, .. } | Name::Bytes { row, instance, .. } => match instance
            {
                Instance::Side(side) => {
                    let step = STEP_TABLE
                        .iter()
                        .find(|step| step.part() == row.part_row().part())
                        .unwrap();
                    Writer::Kernel(step.hart(side))
                }
                Instance::Member(member) => Writer::Observer(Seat::Member(member)),
            },
            // "The round number: its hart."
            Name::Round(hart) => Writer::Kernel(hart),
            // "A first answer, a second answer: its observer."
            Name::First { by, .. } | Name::Second { by, .. } => Writer::Observer(by),
            // "A vote: its hart."
            Name::Vote { by, .. } => Writer::Kernel(by),
            // "A reference: its member."
            Name::Reference { member, .. } => Writer::Observer(Seat::Member(member)),
            // "An observer's code and page table: nobody, in work. Its hart, in repair." "A
            // step's: nobody, in work. The hart the step table names for that side, in
            // repair." "A hart's kernel code and page table: nobody."
            Name::Fixed(fixed) if phase == Phase::Repair => match fixed.owner() {
                Owner::Observer(seat) => {
                    Writer::Kernel(Hart::ALL.into_iter().find(|h| h.seat() == seat).unwrap())
                }
                Owner::Doing(doing) => {
                    let step = STEP_TABLE
                        .iter()
                        .find(|step| step.part() == doing.row().part_row().part())
                        .unwrap();
                    Writer::Kernel(step.hart(doing.side()))
                }
                Owner::Kernel(_) => Writer::Nobody,
            },
            Name::Fixed(_) => Writer::Nobody,
            // Not in the table. "The kernel fills it, then its step writes it": both on the
            // hart that does the doing.
            Name::Stage(doing) | Name::StagePeriod(doing) => {
                Writer::Kernel(doing.row().step_row().hart(doing.side()))
            }
            // `edge.md`, "Input": "their one writer is H0's kernel, in the in slice."
            Name::Input(_) => Writer::Kernel(Hart::H0),
        }
    }

    #[test]
    fn every_name_s_one_writer_is_the_one_protocol_md_s_table_gives() {
        for phase in Phase::ALL {
            for name in Name::all() {
                let writer = name.writer(phase);
                assert_eq!(writer, table_writer(name, phase), "{phase:?} {name:?}");
            }
        }
    }

    /// The one writer of each name, from `protocol.md`'s table and "Who is where", written
    /// out here apart from the code and from the tables: side A's slots by H0 and side B's
    /// by H2, the hart the step table names; a member's copy, its references and its
    /// answers by the member; a round number and a vote by its hart; a stage by its doing's
    /// hart; a fixed thing by nobody but in repair, where an observer's is written by its
    /// hart and a step's by its side's.
    fn page_writer(name: Name, phase: Phase) -> Writer {
        let member = |third| Writer::Observer(Seat::Member(third));
        let side_hart = |side| match side {
            Side::A => Hart::H0,
            Side::B => Hart::H2,
        };
        match name {
            Name::Label { instance, .. } | Name::Bytes { instance, .. } => match instance {
                Instance::Side(side) => Writer::Kernel(side_hart(side)),
                Instance::Member(third) => member(third),
            },
            Name::Round(hart) => Writer::Kernel(hart),
            Name::First { by, .. } | Name::Second { by, .. } => Writer::Observer(by),
            Name::Vote { by, .. } => Writer::Kernel(by),
            Name::Reference { member: third, .. } => member(third),
            Name::Stage(doing) | Name::StagePeriod(doing) => {
                Writer::Kernel(side_hart(doing.side()))
            }
            Name::Input(_) => Writer::Kernel(Hart::H0),
            Name::Fixed(fixed) if phase == Phase::Repair => match fixed.owner() {
                Owner::Observer(Seat::Coordinator) => Writer::Kernel(Hart::H0),
                Owner::Observer(Seat::Member(Third::Zero)) => Writer::Kernel(Hart::H1),
                Owner::Observer(Seat::Member(Third::One)) => Writer::Kernel(Hart::H2),
                Owner::Observer(Seat::Member(Third::Two)) => Writer::Kernel(Hart::H3),
                Owner::Doing(doing) => Writer::Kernel(side_hart(doing.side())),
                Owner::Kernel(_) => Writer::Nobody,
            },
            Name::Fixed(_) => Writer::Nobody,
        }
    }

    #[test]
    fn every_name_s_writer_in_every_phase_is_the_page_s() {
        for phase in Phase::ALL {
            for name in Name::all() {
                let writer = name.writer(phase);
                assert_eq!(writer, page_writer(name, phase), "{phase:?} {name:?}");
            }
        }
    }

    #[test]
    fn a_fixed_thing_is_written_only_in_the_repair_phase_and_a_kernel_s_never() {
        for fixed in Fixed::all() {
            for phase in Phase::ALL {
                let writer = Name::Fixed(fixed).writer(phase);
                let expected = match (phase, fixed.repair_writer()) {
                    (Phase::Repair, Some(hart)) => Writer::Kernel(hart),
                    _ => Writer::Nobody,
                };
                assert_eq!(writer, expected, "{phase:?} {fixed:?}");
            }
        }
    }

    #[test]
    fn the_kernel_s_part_s_side_a_slots_are_written_by_h0_s_kernel_and_side_b_s_by_h2_s() {
        let row = Row::of(KERNEL_PART).unwrap();
        for slot in SlotId::ALL {
            for (side, hart) in [(Side::A, Hart::H0), (Side::B, Hart::H2)] {
                let instance = Instance::Side(side);
                let label = Name::Label {
                    row,
                    instance,
                    slot,
                };
                let bytes = Name::Bytes {
                    row,
                    instance,
                    slot,
                };
                for phase in Phase::ALL {
                    assert_eq!(label.writer(phase), Writer::Kernel(hart), "{phase:?}");
                    assert_eq!(bytes.writer(phase), Writer::Kernel(hart), "{phase:?}");
                }
            }
        }
        for side in Side::ALL {
            let hart = Doing::new(row, side).hart();
            assert_eq!(
                Name::Stage(Doing::new(row, side)).writer(Phase::Work),
                Writer::Kernel(hart)
            );
        }
    }

    #[test]
    fn no_two_instances_of_one_part_have_the_same_writer() {
        for row in Row::all() {
            for slot in SlotId::ALL {
                for a in Instance::ALL {
                    for b in Instance::ALL.into_iter().filter(|b| *b != a) {
                        let writer = |instance| {
                            Name::Bytes {
                                row,
                                instance,
                                slot,
                            }
                            .writer(Phase::Repair)
                        };
                        assert_ne!(writer(a), writer(b), "{a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_writer_runs_in_its_own_hart_s_kernel_or_in_the_kernel_of_the_hart_carrying_it() {
        for hart in Hart::ALL {
            assert_eq!(Writer::Kernel(hart).hart(), Some(hart));
            assert_eq!(Writer::Observer(hart.seat()).hart(), Some(hart));
        }
        assert_eq!(Writer::Nobody.hart(), None);
    }

    #[test]
    fn no_hart_writes_both_sides_instances_of_a_part() {
        for row in Row::all() {
            let writer = |side| {
                Name::Bytes {
                    row,
                    instance: Instance::Side(side),
                    slot: SlotId::Zero,
                }
                .writer(Phase::Work)
            };
            let writers = (writer(Side::A), writer(Side::B));
            assert!(
                matches!(
                    writers,
                    (Writer::Kernel(a), Writer::Kernel(b))
                        if a.side() == Side::A && b.side() == Side::B
                ),
                "{writers:?}"
            );
        }
    }

    #[test]
    fn no_fixed_thing_has_a_writer_in_work() {
        for fixed in Fixed::all() {
            for phase in Phase::ALL.into_iter().filter(|p| *p != Phase::Repair) {
                let writer = Name::Fixed(fixed).writer(phase);
                assert_eq!(writer, Writer::Nobody, "{phase:?} {fixed:?}");
            }
        }
    }

    /// Every writer there is: each hart's kernel, each observer, each doing's step, and
    /// nobody.
    fn writers() -> impl Iterator<Item = Writer> {
        Hart::ALL
            .map(Writer::Kernel)
            .into_iter()
            .chain(Seat::ALL.map(Writer::Observer))
            .chain(Doing::all().map(Writer::Step))
            .chain([Writer::Nobody])
    }

    #[test]
    fn a_stage_is_written_in_work_by_its_doing_s_kernel_and_its_step_and_by_nobody_else() {
        for doing in Doing::all() {
            let stage = Name::Stage(doing);
            for phase in Phase::ALL {
                for by in writers() {
                    let may = phase == Phase::Work
                        && (by == Writer::Kernel(page_writer_hart(doing))
                            || by == Writer::Step(doing));
                    assert_eq!(
                        stage.written_by(phase, by),
                        may,
                        "{doing:?} {phase:?} {by:?}"
                    );
                }
            }
        }
    }

    /// The hart that does `doing`, from "Who is where": side A's on H0, side B's on H2.
    fn page_writer_hart(doing: Doing) -> Hart {
        match doing.side() {
            Side::A => Hart::H0,
            Side::B => Hart::H2,
        }
    }

    #[test]
    fn every_other_name_is_written_by_its_one_writer_alone_and_nobody_writes_nothing() {
        for phase in Phase::ALL {
            for name in Name::all().filter(|name| {
                !matches!(name, Name::Stage(_) | Name::StagePeriod(_) | Name::Input(_))
            }) {
                for by in writers() {
                    let may = by != Writer::Nobody && page_writer(name, phase) == by;
                    assert_eq!(name.written_by(phase, by), may, "{phase:?} {name:?} {by:?}");
                }
            }
        }
    }

    #[test]
    fn a_doing_s_step_runs_on_the_hart_that_does_the_doing() {
        for doing in Doing::all() {
            assert_eq!(Writer::Step(doing).hart(), Some(page_writer_hart(doing)));
        }
    }

    #[test]
    fn a_stage_is_its_period_then_its_bytes_end_to_end() {
        for doing in Doing::all() {
            let period = Name::StagePeriod(doing).place();
            let bytes = Name::Stage(doing).place();
            assert_eq!(period.length(), TICK_LEN, "{doing:?}");
            assert_eq!(period.end(), bytes.offset(), "{doing:?}");
            assert_eq!(bytes.length(), doing.row().part_row().size(), "{doing:?}");
        }
    }

    #[test]
    fn an_input_copy_is_written_by_h0_s_kernel_alone_in_the_phase_of_the_in_slice() {
        // The in slice lies before the first look, in its phase: `types` has no phase of
        // its own for it, and no look reads a copy.
        for copy in CopyId::ALL {
            let input = Name::Input(copy);
            for phase in Phase::ALL {
                for by in writers() {
                    let may = phase == Phase::FirstLook && by == Writer::Kernel(Hart::H0);
                    assert_eq!(
                        input.written_by(phase, by),
                        may,
                        "{copy:?} {phase:?} {by:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_three_input_copies_lie_last_in_the_map_one_after_another_in_their_order() {
        let mut at = Name::Stage(Doing::all().last().unwrap()).place().end();
        for copy in CopyId::ALL {
            let place = Name::Input(copy).place();
            assert_eq!((place.offset(), place.length()), (at, 32), "{copy:?}");
            at = place.end();
        }
        assert_eq!(at, MAP_LEN);
    }

    #[test]
    fn a_stage_s_period_is_written_in_work_by_its_doing_s_kernel_alone() {
        for doing in Doing::all() {
            let period = Name::StagePeriod(doing);
            for phase in Phase::ALL {
                for by in writers() {
                    let may = phase == Phase::Work && by == Writer::Kernel(page_writer_hart(doing));
                    assert_eq!(
                        period.written_by(phase, by),
                        may,
                        "{doing:?} {phase:?} {by:?}"
                    );
                }
            }
        }
    }
}
