//! The menu as drawn on the lower screen: `programs.md`, "The menu" and "A program's
//! screen"; `records/briefs/141`, decided 5, and `records/briefs/150`, decided 6. The
//! kernel draws it from its own value, where what is shown is the menu: the first lower row
//! says [`TITLE`]; the row after it is blank; then one row for each choice, the table's
//! programs in its order and then `exit`, each [`MARK`] and its name, and the choice the
//! mark is on with [`ON`] after its name, so it is told apart by how it is drawn; every
//! other lower row is spaces.
//!
//! [`cells`] is a total function of the mark and the table's names: a name's byte that does
//! not print is drawn as a dot, and a name too long for its row is cut at the row's end.
//! [`rows`] are the menu's rows, the title's, the blank one and the choices', which every
//! send with the menu shown sends before the scan's group; they are no more than a send's
//! first rows, or this does not build.

use super::{Choice, ProgramAt};
use crate::screen::lower::{LowerCells, LowerRow, CHANGED_A_SEND, LOWER_ROWS, SPACES};
use crate::screen::row::Cell;

/// What the menu's first row says.
pub const TITLE: &[u8] = b"SOS OS";

/// What every choice's row begins with, before its name.
pub const MARK: &[u8] = b"> ";

/// What follows the name of the choice the mark is on.
pub const ON: &[u8] = b" <";

/// `exit`'s name.
pub const EXIT: &[u8] = b"exit";

/// How many rows come before the choices: the title's and the blank one after it.
const HEAD_ROWS: usize = 2;

/// How many rows the menu of `P` programs takes: the title's, the blank one, one for each
/// program and one for `exit`.
pub const fn menu_rows<const P: usize>() -> usize {
    P.saturating_add(HEAD_ROWS).saturating_add(1)
}

/// The menu's rows, the title's, the blank one and the choices', from the top of the lower
/// screen.
pub fn rows<const P: usize>() -> impl Iterator<Item = LowerRow> {
    const { assert!(menu_rows::<P>() <= CHANGED_A_SEND && menu_rows::<P>() <= LOWER_ROWS) };
    LowerRow::ALL.into_iter().take(menu_rows::<P>())
}

/// The lower screen as the menu draws it, its mark on `mark`, the table's programs named
/// `names` in its order.
pub fn cells<const P: usize>(mark: Choice<P>, names: &[&[u8]; P]) -> LowerCells {
    let mut drawn = SPACES;
    if let Some(title) = drawn.first_mut() {
        put(title, &[TITLE]);
    }
    let choices = ProgramAt::<P>::all()
        .zip(names)
        .map(|(at, name)| (Choice::Program(at), *name))
        .chain(core::iter::once((Choice::Exit, EXIT)));
    // The choices begin after the head; the blank row in it keeps its spaces.
    for ((choice, name), line) in choices.zip(drawn.iter_mut().skip(HEAD_ROWS)) {
        let on: &[u8] = if choice == mark { ON } else { b"" };
        put(line, &[MARK, name, on]);
    }
    drawn
}

/// `texts` laid into `line` one after another from its first cell, each byte a cell, a byte
/// that does not print a dot; a byte past the line's end is dropped.
fn put(line: &mut [Cell], texts: &[&[u8]]) {
    let mut cells = line.iter_mut();
    for byte in texts.iter().flat_map(|text| text.iter()) {
        if let Some(cell) = cells.next() {
            *cell = Cell::of(*byte);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
