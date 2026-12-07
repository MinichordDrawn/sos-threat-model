//! What the lower screen shows: the menu, with the choice its mark is on, or a program; and
//! how a period's keys change it. `programs.md`, "The menu"; `records/briefs/138`, decided
//! 1 to 3.
//!
//! Each type here is over `P`, how many programs the table has. The choices are the table's
//! programs, in its order, and then [`Choice::Exit`]; with no program, `exit` is the one
//! choice. A place past the table has no value: [`ProgramAt`] is made only by
//! [`ProgramAt::new`] and [`ProgramAt::all`], which hold it below `P`, so neither a mark nor
//! a program shown can name a choice there is not. The kernel's part holds a [`Shown`] over
//! the machine's table (`kernel_part`).
//!
//! [`Shown::take`] is the one function by which the kernel's step takes a period's keys, in
//! order, by what is shown before each:
//!
//! | Shown | Key | What it does |
//! | --- | --- | --- |
//! | the menu | `w`, `s` | moves the mark up or down; at the first and the last choice it stays |
//! | the menu | space, newline, carriage return | chooses: a program becomes the one shown; `exit` sets the end |
//! | the menu | the end key | chooses `exit`, wherever the mark is |
//! | the menu | any other | nothing |
//! | a program | the end key | shows the menu, its mark on that program |
//! | a program | any other | nothing: the key is the program's |
//!
//! After a key that changes what is shown, from the menu to a program or back, the rest of
//! the period's keys are left alone, so what is shown changes once in a period at most and
//! two end keys in one period with a program shown return to the menu and do not end the
//! run. Moving the mark and choosing `exit` change what is shown no more than that, and the
//! keys after them are taken.
//!
//! [`may_follow`] is the part's rule for the field and the end: from the menu any mark, any
//! program or the end may follow; from a program, that program or the menu with its mark on
//! it, and the end as it was. An end is never unset.

use crate::input::END_KEY;

/// The key that moves the mark up: `w`.
pub const UP: u8 = b'w';

/// The key that moves the mark down: `s`.
pub const DOWN: u8 = b's';

/// The keys that choose: space, newline and carriage return.
pub const CHOOSE: [u8; 3] = *b" \n\r";

/// The length of the field's byte form: one word.
pub const SHOWN_LEN: usize = 8;

/// The first byte of the field's form for the menu.
const MENU: u8 = 1;

/// The first byte of the field's form for a program.
const PROGRAM: u8 = 2;

/// A program of a table of `P`, by its place in the table's order. Every value is a place
/// the table has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramAt<const P: usize>(u8);

impl<const P: usize> ProgramAt<P> {
    /// The program at `place`, or `None` past the table, or past what one byte holds.
    pub fn new(place: usize) -> Option<ProgramAt<P>> {
        if place >= P {
            return None;
        }
        u8::try_from(place).ok().map(ProgramAt)
    }

    /// The first program of the table, where it has one: built for a table of none it does
    /// not compile.
    pub const FIRST: ProgramAt<P> = {
        assert!(P > 0, "a table of no program has no first");
        ProgramAt(0)
    };

    /// Its place in the table, from 0.
    pub fn place(self) -> usize {
        usize::from(self.0)
    }

    /// Every program of the table, in its order.
    pub fn all() -> impl Iterator<Item = ProgramAt<P>> {
        (0..P).filter_map(ProgramAt::new)
    }
}

/// A choice of the menu: a program of the table, or `exit`, which is last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice<const P: usize> {
    /// A program: choosing it makes it the one shown.
    Program(ProgramAt<P>),
    /// `exit`: choosing it sets the end.
    Exit,
}

impl<const P: usize> Choice<P> {
    /// The first choice: the table's first program, or `exit` where it has none.
    pub const FIRST: Choice<P> = if P == 0 {
        Choice::Exit
    } else {
        Choice::Program(ProgramAt(0))
    };

    /// `exit`'s place in the menu, after the table's programs, as one byte. A table of 255
    /// programs or more does not build.
    const EXIT: u8 = {
        assert!(P < 255, "a menu of more choices than a byte holds");
        let [low, ..] = P.to_le_bytes();
        low
    };

    /// Its place in the menu, from 0: a program's place in the table, and `exit` after them.
    fn place(self) -> usize {
        usize::from(self.byte())
    }

    /// Its place in the menu as one byte.
    const fn byte(self) -> u8 {
        match self {
            Choice::Program(program) => program.0,
            Choice::Exit => Choice::<P>::EXIT,
        }
    }

    /// The choice at `place` in the menu, or `None` past `exit`.
    fn at(place: usize) -> Option<Choice<P>> {
        if place == P {
            return Some(Choice::Exit);
        }
        ProgramAt::new(place).map(Choice::Program)
    }

    /// Every choice, in the menu's order.
    pub fn all() -> impl Iterator<Item = Choice<P>> {
        ProgramAt::all()
            .map(Choice::Program)
            .chain(core::iter::once(Choice::Exit))
    }

    /// The choice above, or this one at the first.
    fn up(self) -> Choice<P> {
        self.place()
            .checked_sub(1)
            .and_then(Choice::at)
            .unwrap_or(self)
    }

    /// The choice below, or this one at the last.
    fn down(self) -> Choice<P> {
        self.place()
            .checked_add(1)
            .and_then(Choice::at)
            .unwrap_or(self)
    }
}

/// What the lower screen shows: the menu, with the choice its mark is on, or a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown<const P: usize> {
    /// The menu, its mark on this choice.
    Menu(Choice<P>),
    /// This program.
    Program(ProgramAt<P>),
}

/// What a period's keys made of what is shown: what is shown after them, and whether one of
/// them chose `exit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken<const P: usize> {
    /// What is shown after the keys.
    pub shown: Shown<P>,
    /// Whether `exit` was chosen.
    pub end: bool,
}

/// What one key does, by what is shown.
enum Act<const P: usize> {
    /// Nothing.
    Nothing,
    /// The mark moves to this choice.
    Mark(Choice<P>),
    /// `exit` is chosen.
    Exit,
    /// What is shown changes to this.
    Show(Shown<P>),
}

impl<const P: usize> Shown<P> {
    /// What is shown at boot: the menu, its mark on the first choice.
    pub const START: Shown<P> = Shown::Menu(Choice::FIRST);

    /// What `keys`, a period's in order, make of this: each taken by what is shown before
    /// it, until one changes what is shown, and the rest left alone.
    pub fn take<'a>(self, keys: impl IntoIterator<Item = &'a u8>) -> Taken<P> {
        let mut taken = Taken {
            shown: self,
            end: false,
        };
        for key in keys {
            match taken.shown.act(*key) {
                Act::Nothing => {}
                Act::Mark(choice) => taken.shown = Shown::Menu(choice),
                Act::Exit => taken.end = true,
                Act::Show(shown) => {
                    taken.shown = shown;
                    break;
                }
            }
        }
        taken
    }

    /// What `key` does with this shown, by the table of the module's comment.
    fn act(self, key: u8) -> Act<P> {
        match self {
            Shown::Menu(mark) => match key {
                UP => Act::Mark(mark.up()),
                DOWN => Act::Mark(mark.down()),
                END_KEY => Act::Exit,
                _ if CHOOSE.contains(&key) => match mark {
                    Choice::Program(program) => Act::Show(Shown::Program(program)),
                    Choice::Exit => Act::Exit,
                },
                _ => Act::Nothing,
            },
            Shown::Program(program) if key == END_KEY => {
                Act::Show(Shown::Menu(Choice::Program(program)))
            }
            Shown::Program(_) => Act::Nothing,
        }
    }

    /// Its byte form: the menu's kind, 1, and its mark's place in the menu; or a program's
    /// kind, 2, and its place in the table; then zeros to the word.
    pub const fn encode(&self) -> [u8; SHOWN_LEN] {
        let (kind, place) = match self {
            Shown::Menu(choice) => (MENU, choice.byte()),
            Shown::Program(program) => (PROGRAM, program.0),
        };
        [kind, place, 0, 0, 0, 0, 0, 0]
    }

    /// The value `form` is, or `None`: a kind the field has, a place the menu or the table
    /// has, and zeros after.
    pub fn decode(form: &[u8; SHOWN_LEN]) -> Option<Shown<P>> {
        let [kind, place, rest @ ..] = form;
        if rest.iter().any(|byte| *byte != 0) {
            return None;
        }
        let place = usize::from(*place);
        match *kind {
            MENU => Choice::at(place).map(Shown::Menu),
            PROGRAM => ProgramAt::new(place).map(Shown::Program),
            _ => None,
        }
    }
}

/// Whether what is shown and the end of a value, `after`, may follow those of the value
/// before it, `before`, each as (what is shown, whether the end is set): from the menu, any
/// mark, any program or the end; from a program, that program or the menu with its mark on
/// it, and the end as it was. An end is never unset.
pub fn may_follow<const P: usize>(before: (Shown<P>, bool), after: (Shown<P>, bool)) -> bool {
    let ((shown, was), (next, is)) = (before, after);
    match shown {
        Shown::Menu(_) => is || !was,
        Shown::Program(program) => {
            is == was
                && (next == Shown::Program(program)
                    || next == Shown::Menu(Choice::Program(program)))
        }
    }
}

pub mod drawn;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
