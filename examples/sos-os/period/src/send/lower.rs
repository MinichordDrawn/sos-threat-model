//! What the send sends below the kernel's rows: the lower screen. `programs.md`, "A
//! program's screen"; `records/briefs/141`, decided 5 and 6.
//!
//! The send reads what is shown from the kernel's value for its round, each side's slot as
//! the two sides agree on it, and nothing of the lower screen where they do not. With the
//! menu shown, the lower rows are the kernel's: each side's are worked out apart, from its
//! own value, at hand-out, and compared row by row as the value's rows are. With a program
//! shown, H0 reads the program as [`Program`] says: with its own permit for the program, by
//! the program's gate, and the slot for that round labelled for it, the rows that changed,
//! the lowest first and four at most, and then the scan's group, each row's cells as the
//! slot holds them, copied out with the slot; with no permit, or no such slot, nothing.
//! Either way the status says who has the lower screen, and for a program whose answer
//! stopped it.
//!
//! The rows are read with everything else the send reads, before any is handed out, so
//! the send still reads first and sends after.

use crate::program::{shown, ProgramStore};
use crate::Store;
use sos_parts::menu::ProgramAt;
use sos_parts::program::{ProgramRow, System, ALONE, PROGRAMS};
use sos_parts::screen::lower::LOWER_A_SEND;
use sos_parts::screen::row::Row;
use sos_rules::status::{Lower as Says, Stopped};
use sos_types::{Round, Tick, ANSWER_LEN, OBSERVERS};

/// The menu's names, one for each program of the system's table, in its order: what the
/// menu draws after each mark.
pub type Names = [&'static [u8]; PROGRAMS];

/// What a send has of the lower screen to hand out: nothing, the menu, which is worked out
/// from each side's value at hand-out, or a program's rows, read with the send. A struct
/// over two options, made only by its three makers so never both, and not an enum of the
/// three, because a program's rows are many times larger than the menu's names, which an
/// enum of them may not be: as [`super::Sent`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lower {
    /// The menu's names, where the menu is to be drawn.
    menu: Option<Names>,
    /// A program's rows, where a program's are to be sent.
    program: Option<ProgramRows>,
}

impl Lower {
    /// Nothing of the lower screen.
    pub(crate) const NOTHING: Lower = Lower {
        menu: None,
        program: None,
    };

    /// The menu, drawn with these names.
    pub(crate) const fn menu(names: Names) -> Lower {
        Lower {
            menu: Some(names),
            program: None,
        }
    }

    /// A program's rows.
    pub(crate) const fn program(rows: ProgramRows) -> Lower {
        Lower {
            menu: None,
            program: Some(rows),
        }
    }

    /// The menu's names, where the menu is to be drawn.
    pub(crate) const fn names(&self) -> Option<&Names> {
        self.menu.as_ref()
    }

    /// A program's rows, where a program's are to be sent.
    pub(crate) const fn program_rows(&self) -> Option<&ProgramRows> {
        self.program.as_ref()
    }
}

/// The rows of a program shown that a send sends, each at its place, in the order they
/// are sent: the rows that changed, the lowest first, then the scan's group, a row of both
/// once. Made only where H0 had its permit for the program and the slot for that round
/// labelled for it, of the bytes that slot held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramRows {
    rows: [Option<Row>; LOWER_A_SEND],
}

impl ProgramRows {
    /// Of `rows`, in the order they are to be sent.
    pub(crate) const fn new(rows: [Option<Row>; LOWER_A_SEND]) -> ProgramRows {
        ProgramRows { rows }
    }

    /// The rows, in the order they are sent.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().flatten()
    }
}

/// The system's program, as H0's send reads it: the names its menu draws, and what H0
/// reads of a program shown.
pub trait Program<S: Store> {
    /// The menu's names.
    fn names(&self) -> Names;

    /// What H0 reads in period `now` of the program at `at`, shown by the kernel's value
    /// for the kernel's round it holds, `kernel_held`, with its own copies of the kernel's
    /// four first answers, `kernel_first`: what the status says of it, and its rows to
    /// send, or `None` where nothing of the lower screen is sent.
    fn read(
        &self,
        store: &S,
        at: ProgramAt<PROGRAMS>,
        now: Tick,
        kernel_held: Round,
        kernel_first: &[[u8; ANSWER_LEN]; OBSERVERS],
    ) -> Result<(Says, Option<ProgramRows>), S::Stop>;
}

/// The system alone: its menu names the machine's program, which it does not have, so a
/// program shown is no program, and nothing of the lower screen is sent.
pub struct Alone;

impl<S: Store> Program<S> for Alone {
    fn names(&self) -> Names {
        ALONE.names()
    }

    fn read(
        &self,
        _: &S,
        at: ProgramAt<PROGRAMS>,
        _: Tick,
        _: Round,
        _: &[[u8; ANSWER_LEN]; OBSERVERS],
    ) -> Result<(Says, Option<ProgramRows>), S::Stop> {
        let name = ALONE.names().get(at.place()).copied().unwrap_or_default();
        Ok((
            Says::Program {
                name,
                held: None,
                stopped: Some(Stopped::NoProgram),
            },
            None,
        ))
    }
}

/// A system with the program of this row, at the first place of its table.
pub struct With(pub &'static ProgramRow);

impl<S: ProgramStore> Program<S> for With {
    fn names(&self) -> Names {
        System::with(self.0).names()
    }

    fn read(
        &self,
        store: &S,
        at: ProgramAt<PROGRAMS>,
        now: Tick,
        kernel_held: Round,
        kernel_first: &[[u8; ANSWER_LEN]; OBSERVERS],
    ) -> Result<(Says, Option<ProgramRows>), S::Stop> {
        // The table's one program is at its first place; a place past it is no program.
        if at != ProgramAt::FIRST {
            let names = System::with(self.0).names();
            let name = names.get(at.place()).copied().unwrap_or_default();
            return Ok((
                Says::Program {
                    name,
                    held: None,
                    stopped: Some(Stopped::NoProgram),
                },
                None,
            ));
        }
        shown::read(store, self.0, now, kernel_held, kernel_first)
    }
}
