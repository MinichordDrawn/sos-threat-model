//! The scope's tables: the part table and the step table, for the one scope of stage 1.
//! `design.md`, "What the system controls" and "The types"; `protocol.md`, "Who is where",
//! "Everything that is stored"; `simulator.md`, "The system for the run".
//!
//! Both tables are plain `static` data in the same order: row `i` of each is part `i` and
//! the step that makes it, step `i`. A [`Row`] holds the two rows at one place, and a
//! [`Doing`] is a row's step on one side. Who does a doing is in the step table, and which
//! hart carries an observer is `Seat::hart` in `types`: both are read, never stored a
//! second time.
//!
//! What a step is handed is said by its row's [`Run`]: its side's slots alone, or, for the
//! step of the kernel's part and no other, its stage's period and the three input copies as
//! well (`edge.md`, "Taking it"; `records/briefs/105`, decided 6). The function's type is
//! what it is handed, so a step whose row does not take cannot be handed the input, and the
//! build refuses a table in which another row's step takes or the kernel's part's does not.

use crate::kernel_part::{self, KernelPart, KERNEL_PART_LEN};
use crate::take::ToTake;
use sos_rules::view::PartRow;
use sos_types::{Hart, Part, PartId, Side, StepId, SIDES};

/// How many parts the scope has: the rows of the part table.
pub const PARTS: usize = 1;

// A scope of no parts would have looks that check nothing and are always clear. The looks
// refuse to be built for one, and the scope's tables do not build as one.
const _: () = assert!(PARTS > 0, "the scope has no parts");

/// A step handed its side's slots alone: makes its own part's next value. It is handed the
/// bytes of its side's slot for the round of each part, in table order, and a stage the
/// caller has filled with the pattern. It writes its part's next value into the stage,
/// whole, or writes nothing.
pub type Step = fn(&[&[u8]; PARTS], &mut [u8]);

/// The step of the kernel's part: as a [`Step`], and handed as well what it reads to take
/// its period's input, its stage's period and the three input copies.
pub type TakingStep = fn(&[&[u8]; PARTS], &ToTake, &mut [u8]);

/// What a row's step is handed, and so how it is run.
#[derive(Clone, Copy, Debug)]
pub enum Run {
    /// Its side's slots alone.
    Slots(Step),
    /// Its side's slots, and its stage's period and the three input copies: the step of the
    /// kernel's part, and no other.
    Takes(TakingStep),
}

/// The kernel's part: the part whose step, and no other, takes the input (`edge.md`, "Taking
/// it"). Said once, here.
pub const KERNEL_PART: PartId = <KernelPart as Part<KERNEL_PART_LEN>>::ID;

/// The part table. The part with id `i` is row `i`, so a step finds its own part's slot in
/// what it is handed by its part's id, and nothing is searched for.
pub static PART_TABLE: [PartRow; PARTS] = [PartRow::of::<KernelPart, KERNEL_PART_LEN>()];

/// How many steps the scope has. Every part has one step and every step makes one part, so
/// the step table has a row for each row of the part table, in the same order.
pub const STEPS: usize = PARTS;

/// The step table. Row `i` is the step that makes the part of row `i` of the part table,
/// and its step id is `i`.
pub static STEP_TABLE: [StepRow; STEPS] = [StepRow::new(
    KERNEL_PART,
    Run::Takes(kernel_part::step),
    [Hart::H0, Hart::H2],
)];

// The step of the kernel's part takes the input, and no other step does: a table in which
// another row's step takes, or the kernel's part's does not, does not build.
const _: () = {
    let mut rest: &[StepRow] = &STEP_TABLE;
    let mut taking = 0_usize;
    while let [row, tail @ ..] = rest {
        let kernel_s = row.part.index() == KERNEL_PART.index();
        assert!(
            row.takes() == kernel_s,
            "a step takes the input that is not the kernel's part's, or the kernel's part's does not"
        );
        if row.takes() {
            taking += 1;
        }
        rest = tail;
    }
    assert!(taking == 1, "no step, or two, take the input");
};

// A row whose doing for a side is on a hart of the other side does not build.
const _: () = {
    let mut rest: &[StepRow] = &STEP_TABLE;
    while let [row, tail @ ..] = rest {
        assert!(
            matches!(row.hart(Side::A).side(), Side::A)
                && matches!(row.hart(Side::B).side(), Side::B),
            "a side's doing is on a hart of the other side"
        );
        rest = tail;
    }
};

/// A row of the step table: plain data, so the table is a `static`.
///
/// It holds its part's id, which the part table holds too: stored twice, so a test can
/// hold the two tables to each other. Its step's id is not stored: a step has its part's
/// index, which `PartId::step` gives. What its step is handed, as its [`Run`]. And for each
/// side, the hart that does that side's doing. The fields are private and only this module
/// makes a row.
#[derive(Clone, Copy, Debug)]
pub struct StepRow {
    part: PartId,
    run: Run,
    harts: [Hart; SIDES],
}

impl StepRow {
    /// The row of the step that makes part `part` by running `run`, and whose doing for
    /// each side, in the order of [`Side::ALL`], is on the hart in `harts`.
    const fn new(part: PartId, run: Run, harts: [Hart; SIDES]) -> StepRow {
        StepRow { part, run, harts }
    }

    /// Whether its step takes the input: is handed its stage's period and the three input
    /// copies. The step of the kernel's part's row alone.
    pub const fn takes(&self) -> bool {
        matches!(self.run, Run::Takes(_))
    }

    /// What its step is handed, and so how it is run.
    pub const fn run(&self) -> Run {
        self.run
    }

    /// The step's id: its part's, as `PartId::step` gives it.
    pub const fn step(&self) -> StepId {
        self.part.step()
    }

    /// The id of the part the step makes.
    pub const fn part(&self) -> PartId {
        self.part
    }

    /// The hart that does `side`'s doing of this step. Taken apart by side rather than
    /// indexed, so there is no index that could miss.
    pub const fn hart(&self, side: Side) -> Hart {
        let [a, b] = self.harts;
        match side {
            Side::A => a,
            Side::B => b,
        }
    }
}

/// One row of each of the scope's two tables, at the same place: a part, and the step that
/// makes it. Holding both rows makes every question about a part or its step a field read,
/// with no search and no index that could miss. Only [`Row::all`] and [`Row::of`] make
/// one, so every `Row` is a row of the tables.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    number: usize,
    part: &'static PartRow,
    step: &'static StepRow,
}

impl Row {
    /// Every row, in table order.
    pub fn all() -> impl Iterator<Item = Row> {
        PART_TABLE
            .iter()
            .zip(&STEP_TABLE)
            .enumerate()
            .map(|(number, (part, step))| Row { number, part, step })
    }

    /// The row of the part `part`, or `None` if the scope has no such part. The row of a
    /// step is the row of its part, `StepId::part`.
    pub fn of(part: PartId) -> Option<Row> {
        Row::all().find(|row| row.part.part() == part)
    }

    /// The row's place in both tables, from zero.
    pub const fn number(self) -> usize {
        self.number
    }

    /// The row of the part table.
    pub const fn part_row(self) -> &'static PartRow {
        self.part
    }

    /// The row of the step table.
    pub const fn step_row(self) -> &'static StepRow {
        self.step
    }
}

/// Two rows are the same row when they are at the same place.
impl PartialEq for Row {
    fn eq(&self, other: &Row) -> bool {
        self.number == other.number
    }
}

impl Eq for Row {}

/// A doing: one step, done on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Doing {
    row: Row,
    side: Side,
}

impl Doing {
    /// The doing of `row`'s step on `side`.
    pub const fn new(row: Row, side: Side) -> Doing {
        Doing { row, side }
    }

    /// Every doing: each step in table order, each on every side in the order of
    /// [`Side::ALL`].
    pub fn all() -> impl Iterator<Item = Doing> {
        Row::all().flat_map(|row| Side::ALL.map(|side| Doing::new(row, side)))
    }

    /// The row of the step this doing runs.
    pub const fn row(self) -> Row {
        self.row
    }

    /// The side this doing is on.
    pub const fn side(self) -> Side {
        self.side
    }

    /// The step this doing runs.
    pub const fn step(self) -> StepId {
        self.row.step.step()
    }

    /// The hart that does this doing, as the step table names it.
    pub const fn hart(self) -> Hart {
        self.row.step.hart(self.side)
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
    use sos_types::{PART_IDS, PATTERN, STEP_IDS};

    #[test]
    fn the_rows_go_through_both_tables_in_order() {
        let mut count = 0;
        for (number, row) in Row::all().enumerate() {
            assert_eq!(row.number(), number);
            assert!(core::ptr::eq(row.part_row(), &PART_TABLE[number]));
            assert!(core::ptr::eq(row.step_row(), &STEP_TABLE[number]));
            count += 1;
        }
        assert_eq!(count, PARTS);
    }

    #[test]
    fn every_step_has_one_doing_on_each_side_in_order_on_the_hart_its_row_names() {
        let mut doings = Doing::all();
        for row in Row::all() {
            for side in Side::ALL {
                let doing = doings.next().unwrap();
                assert_eq!(doing, Doing::new(row, side));
                assert_eq!((doing.row(), doing.side()), (row, side));
                assert_eq!(doing.step(), row.step_row().step());
                assert_eq!(doing.hart(), row.step_row().hart(side));
            }
        }
        assert_eq!(doings.next(), None);
        assert_eq!(Doing::all().count(), STEPS * SIDES);
    }

    #[test]
    fn a_row_is_found_by_its_part_s_id_and_by_its_step_s_id_and_no_other() {
        for row in Row::all() {
            assert_eq!(Row::of(row.part_row().part()), Some(row));
            assert_eq!(Row::of(row.step_row().step().part()), Some(row));
        }
        assert_eq!(Row::of(KERNEL_PART).map(Row::number), Some(0));
        for past in PARTS..PART_IDS {
            assert_eq!(Row::of(PartId::new(past).unwrap()), None, "{past}");
        }
        for past in STEPS..STEP_IDS {
            assert_eq!(Row::of(StepId::new(past).unwrap().part()), None, "{past}");
        }
    }

    #[test]
    fn the_part_table_holds_the_kernel_s_part_and_each_part_is_at_the_row_of_its_id() {
        let [kernel] = &PART_TABLE;
        assert_eq!(kernel.part(), KERNEL_PART);
        assert_eq!(kernel.step(), StepId::of::<0>());
        assert_eq!(kernel.size(), KERNEL_PART_LEN);
        assert_eq!(kernel.size(), 72);
        assert_eq!(
            kernel.start(),
            &<KernelPart as Part<KERNEL_PART_LEN>>::START
        );
        for (number, row) in PART_TABLE.iter().enumerate() {
            assert_eq!(Some(row.part()), PartId::new(number));
            assert!(row.is_value(row.start()), "{number}");
            assert!(!row.is_value(&[PATTERN; 4096][..row.size()]), "{number}");
        }
    }

    #[test]
    fn every_part_has_one_step_and_every_step_one_part() {
        for (number, part) in PART_TABLE.iter().enumerate() {
            let steps = STEP_TABLE
                .iter()
                .filter(|s| s.part() == part.part())
                .count();
            assert_eq!(steps, 1, "{:?}", part.part());
            assert_eq!(STEP_TABLE[number].part(), part.part());
            assert_eq!(STEP_TABLE[number].step(), part.step());
        }
        for (number, step) in STEP_TABLE.iter().enumerate() {
            let parts = PART_TABLE
                .iter()
                .filter(|p| p.part() == step.part())
                .count();
            assert_eq!(parts, 1, "{:?}", step.step());
            let makers = STEP_TABLE
                .iter()
                .filter(|s| s.part() == step.part())
                .count();
            assert_eq!(makers, 1, "{:?}", step.part());
            assert_eq!(Some(step.step()), StepId::new(number));
        }
    }

    #[test]
    fn each_side_s_doing_is_on_a_hart_of_that_side() {
        for step in &STEP_TABLE {
            for side in Side::ALL {
                assert_eq!(step.hart(side).side(), side, "{:?} {side:?}", step.step());
            }
        }
    }

    #[test]
    fn the_kernel_s_part_s_doing_is_on_h0_for_side_a_and_on_h2_for_side_b() {
        let [kernel] = &STEP_TABLE;
        assert_eq!(kernel.part(), KERNEL_PART);
        assert_eq!(kernel.hart(Side::A), Hart::H0);
        assert_eq!(kernel.hart(Side::B), Hart::H2);
    }

    #[test]
    fn a_step_row_s_step_is_its_part_s_step_and_is_not_stored() {
        let row = StepRow::new(
            KERNEL_PART,
            Run::Takes(kernel_part::step),
            [Hart::H0, Hart::H2],
        );
        assert_eq!(row.step(), KERNEL_PART.step());
        for step in &STEP_TABLE {
            assert_eq!(step.step(), step.part().step());
        }
    }

    #[test]
    fn the_step_of_the_kernel_s_part_takes_the_input_and_no_other_step_does() {
        let mut taking = 0;
        for row in &STEP_TABLE {
            assert_eq!(row.takes(), row.part() == KERNEL_PART, "{:?}", row.part());
            assert_eq!(row.takes(), matches!(row.run(), Run::Takes(_)));
            taking += usize::from(row.takes());
        }
        assert_eq!(taking, 1);
        assert_eq!(KERNEL_PART, PartId::of::<0>());
    }

    #[test]
    fn a_step_row_runs_its_step_with_the_input_it_takes() {
        use crate::counter::Counter;
        use crate::input::{Input, InputCopy};
        use sos_types::Tick;
        let [kernel] = &STEP_TABLE;
        let mut ran = 0;
        if let Run::Takes(run) = kernel.run() {
            ran += 1;
            let input = Input::of(b"ab").unwrap();
            let copy = InputCopy::new(input.count(), input.bytes(), Tick::new(5)).encode();
            let to_take = ToTake {
                period: Tick::new(5),
                copies: [copy; 3],
            };
            let before = KernelPart::untyped(Counter::new(6));
            let mut stage = [PATTERN; KERNEL_PART_LEN];
            run(&[&before.encode()], &to_take, &mut stage);
            assert_eq!(stage, before.next(&input).unwrap().encode());
            assert_eq!(
                KernelPart::decode(&stage).unwrap().counter(),
                Counter::new(7)
            );
        }
        assert_eq!(ran, 1, "the kernel's part's step takes");
    }
}
