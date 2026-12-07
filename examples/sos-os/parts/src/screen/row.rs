//! A row of the screen as a value: which row it is, its place, and its cells, one for every
//! column, each a printing byte. `edge.md`, "Output": each row is worked out whole, a byte
//! that does not print is shown as a dot, and a row is sent as its place's code and then
//! its cells, the same count of bytes every time, no newline. `records/briefs/100`, decided
//! 2: a row is a value before it is bytes, and a total function makes its bytes.
//!
//! A [`Place`] is one of the screen's rows and nothing else: there is one for each, made
//! with its code when the crate is compiled, and no other. A [`Cell`] holds a printing byte
//! and nothing else. So a [`Row`] can hold no place the screen does not have and no byte
//! that does not print, and [`Row::bytes`] has nothing to refuse: it is the place's code
//! and then the cells, [`ROW_LEN`] bytes, always. [`Row::read`] is the way back, for the
//! tool beside the machine, which holds what the machine sent: exactly a row's bytes, a
//! place the screen has, and cells that print, or no row.

use super::{COLUMNS, PLACE_AFTER, PLACE_BEFORE, PLACE_DIGITS, PLACE_LEN, ROWS, ROW_LEN};

/// One row of the screen, from the top, and the terminal's code that places it there.
/// Every place there is is in [`Place::all`]; no other is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// Its row, from 0 at the top.
    index: usize,
    /// The code that places a row there.
    code: [u8; PLACE_LEN],
}

/// Every place of the screen, from the top, each with its code: made once, when compiled.
pub(super) const PLACES: [Place; ROWS] = {
    let mut places = [Place {
        index: 0,
        code: [0; PLACE_LEN],
    }; ROWS];
    // The row's number from 1, beside its index from 0: under a hundred, by the screen's
    // assertion, so a byte holds it.
    let mut index = 0;
    let mut number: u8 = 1;
    let mut rest: &mut [Place] = &mut places;
    while let [place, tail @ ..] = rest {
        let mut code = [0; PLACE_LEN];
        code[0] = PLACE_BEFORE[0];
        code[1] = PLACE_BEFORE[1];
        code[2] = b'0' + number / 10;
        code[3] = b'0' + number % 10;
        code[4] = PLACE_AFTER[0];
        code[5] = PLACE_AFTER[1];
        code[6] = PLACE_AFTER[2];
        code[7] = PLACE_AFTER[3];
        *place = Place { index, code };
        index += 1;
        number += 1;
        rest = tail;
    }
    places
};

// The code above is laid out for two digits between what comes before and after.
const _: () = assert!(PLACE_BEFORE.len() == 2 && PLACE_DIGITS == 2 && PLACE_AFTER.len() == 4);

impl Place {
    /// The first row of the screen, at the top.
    pub const TOP: Place = PLACES[0];

    /// The last row of the screen, at the bottom: where the leaving places the terminal
    /// (`records/briefs/115`, decided 3).
    pub const LAST: Place = PLACES[ROWS - 1];

    /// The row `index` from the top, or `None` past the screen's last.
    pub fn new(index: usize) -> Option<Place> {
        PLACES.get(index).copied()
    }

    /// Every row of the screen, from the top.
    pub fn all() -> impl Iterator<Item = Place> {
        PLACES.into_iter()
    }

    /// Its row, from 0 at the top.
    pub const fn index(self) -> usize {
        self.index
    }

    /// The terminal's code that places a row here: the escape byte, `[`, the row's number
    /// from 1 at two digits, `;`, the first column, `01`, and `H`.
    pub const fn code(self) -> [u8; PLACE_LEN] {
        self.code
    }

    /// The place whose code `code` is, or `None` for a code of a place the screen does not
    /// have, or no code at all.
    pub fn of_code(code: &[u8]) -> Option<Place> {
        Place::all().find(|place| place.code.as_slice() == code)
    }
}

/// Whether `bytes` begin with a code that places a row, of any two digits, whether or not
/// the screen has that row: where the tool beside the machine cuts what it heard.
pub fn begins_with_a_place(bytes: &[u8]) -> bool {
    let Some((before, rest)) = bytes.split_first_chunk::<2>() else {
        return false;
    };
    let Some((digits, rest)) = rest.split_first_chunk::<PLACE_DIGITS>() else {
        return false;
    };
    let Some((after, _)) = rest.split_first_chunk::<4>() else {
        return false;
    };
    *before == PLACE_BEFORE && digits.iter().all(u8::is_ascii_digit) && *after == PLACE_AFTER
}

/// One cell of the screen: a printing byte, from the space to the tilde, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell(u8);

impl Cell {
    /// A space.
    pub const SPACE: Cell = Cell(b' ');

    /// The dot, which shows a byte that does not print.
    pub const DOT: Cell = Cell(b'.');

    /// The cell that shows `byte`: the byte itself where it prints, and a dot where it does
    /// not.
    pub const fn of(byte: u8) -> Cell {
        if prints(byte) {
            Cell(byte)
        } else {
            Cell::DOT
        }
    }

    /// The cell that holds `byte`, or `None` where it does not print.
    pub const fn holding(byte: u8) -> Option<Cell> {
        if prints(byte) {
            Some(Cell(byte))
        } else {
            None
        }
    }

    /// Its byte, which prints.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Whether `byte` prints: the space to the tilde.
pub const fn prints(byte: u8) -> bool {
    matches!(byte, b' '..=b'~')
}

/// A row of the screen: its place, and a cell for every column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
    place: Place,
    cells: [Cell; COLUMNS],
}

impl Row {
    /// The row at `place` showing `bytes`, a byte to a cell: each byte that does not print
    /// is shown as a dot.
    pub fn new(place: Place, bytes: &[u8; COLUMNS]) -> Row {
        Row {
            place,
            cells: bytes.map(Cell::of),
        }
    }

    /// The row at `place` of `cells`, each a printing byte already.
    pub const fn of_cells(place: Place, cells: [Cell; COLUMNS]) -> Row {
        Row { place, cells }
    }

    /// Its place.
    pub const fn place(&self) -> Place {
        self.place
    }

    /// Its cells, a cell for every column.
    pub const fn cells(&self) -> &[Cell; COLUMNS] {
        &self.cells
    }

    /// Its bytes: the code that places it, then its cells, [`ROW_LEN`] of them and no
    /// newline. The same row gives the same bytes every time.
    pub fn bytes(&self) -> [u8; ROW_LEN] {
        let mut bytes = [0; ROW_LEN];
        let (code, cells) = bytes.split_at_mut(PLACE_LEN);
        code.copy_from_slice(&self.place.code);
        for (byte, cell) in cells.iter_mut().zip(&self.cells) {
            *byte = cell.get();
        }
        bytes
    }

    /// The row whose bytes `bytes` are, or `None`: a byte more or fewer than a row's, a
    /// code of a place the screen does not have, or no code, or a byte past it that does
    /// not print, is no row.
    pub fn read(bytes: &[u8]) -> Option<Row> {
        let bytes: &[u8; ROW_LEN] = bytes.try_into().ok()?;
        let (code, cells) = bytes.split_first_chunk::<PLACE_LEN>()?;
        let place = Place::of_code(code)?;
        let mut held = [Cell::SPACE; COLUMNS];
        for (cell, byte) in held.iter_mut().zip(cells) {
            *cell = Cell::holding(*byte)?;
        }
        Some(Row { place, cells: held })
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
