//! A system with a program and one without, each said once, as data. `records/briefs/130`,
//! decided 2; `records/briefs/133`, decided 2: there is one image, which has the program;
//! `records/briefs/141`, decided 8: the machine's system, [`MACHINE`], is the one with Bonk,
//! and the simulator's system with the counter stays.
//!
//! A [`System`] is the kernel's scope, as built, and a program beside it or none. [`ALONE`]
//! is the kernel's scope alone, which the simulator's fault run is of. [`WITH_A_COUNTER`] and
//! [`WITH_BONK`] have one program each, in its [`ProgramRow`]: its name as the menu draws
//! it, its state's length, its shape, its step and its value at boot. Where a program's
//! things lie and who writes them is `map`'s, the same for every program, so a row cannot
//! name a program without its ring.
//!
//! Whether a program is shown is not the row's to say: it is read from the kernel's value,
//! its field of what is shown, by [`is_shown`], and from nowhere else (`records/briefs/138`,
//! decided 4). The machine's one program is the first of its table, [`MACHINE_PROGRAM_AT`],
//! the first choice of the menu.

use super::bonk;
use super::counter;
use super::map::STATE_LEN;
use super::value::Next;
use crate::input::Input;
use crate::kernel_part::{KernelPart, KERNEL_PART_LEN};
use crate::menu::{ProgramAt, Shown};
use sos_types::{Label, Part, Round, Shape, LABEL_LEN};

/// A program's step: from its state before, the room's bytes of its value, and the period's
/// keys, its next state and its rows. It keeps nothing between rounds. Its rows are the
/// screen's cells, so every byte of them it writes prints (`records/briefs/141`, decided 2).
pub type Step = fn(&[u8; STATE_LEN], &Input) -> Next;

/// The longest name a program may have: the menu draws it, and the status's rows name the
/// program that has the lower screen in a field of fixed width.
pub const NAME_LEN: usize = sos_rules::status::NAME_LEN;

/// A program's row: everything of it that is the program's own (`records/briefs/141`,
/// decided 8).
#[derive(Clone, Copy, Debug)]
pub struct ProgramRow {
    /// Its name, as the menu draws it.
    pub name: &'static [u8],
    /// How long its state is: at most the room for one, [`STATE_LEN`].
    pub state: usize,
    /// Its ring's shape.
    pub shape: Shape,
    /// Its step.
    pub step: Step,
    /// Its value at boot, in slot 0, labelled for its round 0: its start and the start's
    /// rows.
    pub start: fn() -> Next,
}

/// The counter, with a bare ring.
pub const COUNTER: ProgramRow = ProgramRow {
    name: counter::NAME,
    state: counter::STATE_LEN,
    shape: Shape::Bare,
    step: counter::step,
    start: counter::start,
};

/// Bonk, with a bare ring.
pub const BONK: ProgramRow = ProgramRow {
    name: bonk::program::NAME,
    state: bonk::STATE_LEN,
    shape: Shape::Bare,
    step: bonk::program::step,
    start: bonk::program::start,
};

// Each program's state fits the room for one, and its name the menu's and the status's
// fields.
const _: () = assert!(COUNTER.state <= STATE_LEN && BONK.state <= STATE_LEN);
const _: () = assert!(COUNTER.name.len() <= NAME_LEN && BONK.name.len() <= NAME_LEN);

/// A system: the kernel's scope, and a program beside it or none.
#[derive(Clone, Copy, Debug)]
pub struct System {
    program: Option<&'static ProgramRow>,
}

impl System {
    /// The kernel's scope with the program of `row` beside it.
    pub const fn with(row: &'static ProgramRow) -> System {
        System { program: Some(row) }
    }

    /// The program beside the kernel's scope, or `None`.
    pub const fn program(&self) -> Option<&'static ProgramRow> {
        self.program
    }
}

/// Whether the machine's one program is the one shown, by a reading of a side's own slot of
/// the kernel's value for the kernel's round `round`, as a doing of the kernel's reads its
/// value: the label names the round, the bytes are a value, and its field of what is shown
/// says this program. Anything else is not shown (`programs.md`, "A period, with a
/// program"). The step's hart reads it before the step and every hart again at its vote,
/// by this one function.
pub fn is_shown(round: Round, label: &[u8; LABEL_LEN], bytes: &[u8; KERNEL_PART_LEN]) -> bool {
    Label::decode(label).is_some_and(|label| label.names(round))
        && <KernelPart as Part<KERNEL_PART_LEN>>::decode(bytes)
            .is_some_and(|value| value.shown() == Shown::Program(MACHINE_PROGRAM_AT))
}

impl System {
    /// How many programs it has beside the kernel's scope: none, or one.
    pub const fn programs(&self) -> usize {
        match self.program {
            Some(_) => 1,
            None => 0,
        }
    }

    /// The names the menu draws for its choices of a program, in the table's order: its
    /// program's; for a system with none, the machine's table's, as its menu lists the
    /// machine's table (`records/briefs/138`, part 5 of the hand-back, choice 1).
    pub const fn names(&self) -> [&'static [u8]; PROGRAMS] {
        match self.program {
            Some(row) => [row.name],
            None => [MACHINE_PROGRAM.name],
        }
    }
}

/// The kernel's scope alone: the system the simulator's runs without a program and the
/// fault run are of.
pub const ALONE: System = System { program: None };

/// The kernel's scope with the counter beside it: the simulator's, for the runs that have
/// it (`records/briefs/141`, decided 8).
pub const WITH_A_COUNTER: System = System::with(&COUNTER);

/// The kernel's scope with Bonk beside it.
pub const WITH_BONK: System = System::with(&BONK);

/// The machine's system: the system with Bonk (`records/briefs/141`, decided 8). There is
/// one image, and it has the program: its blocks, its pages and its five pieces' images are
/// laid from this, and from nothing else.
pub const MACHINE: System = WITH_BONK;

/// How many programs the machine's system has beside the kernel's scope: one. The blocks a
/// program has are counted from it, and the menu's choices are its programs and `exit`.
pub const PROGRAMS: usize = MACHINE.programs();

/// The machine's one program's place in its table: the first, the menu's first choice.
pub const MACHINE_PROGRAM_AT: ProgramAt<PROGRAMS> = ProgramAt::FIRST;

/// The row of the machine's system's one program: Bonk's. Worked out when compiled from
/// [`MACHINE`], and a machine's system with no program does not build, below; so boot's
/// fill and the program's user programs take the row from here, with nothing to refuse.
pub const MACHINE_PROGRAM: &ProgramRow = match MACHINE.program() {
    Some(row) => row,
    None => &BONK,
};

// The machine's system has its program: the arm above that finds none is never taken.
const _: () = assert!(
    MACHINE.programs() == 1,
    "the machine's system has no program"
);
