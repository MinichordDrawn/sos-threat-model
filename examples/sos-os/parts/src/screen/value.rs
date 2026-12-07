//! The value's rows: what the screen shows of the kernel's part, laid out by data said once
//! here. `edge.md`, "Output": each row is worked out whole, every cell a printing byte, a
//! number at a fixed width, a byte that does not print shown as a dot; "The scan": at stage
//! 5 the value has two rows. `records/briefs/121`, decided 1: the first row shows the
//! counter; the second how many bytes were ever typed, at a fixed width, the last thirty-two
//! bytes typed, one cell each, oldest first, and whether the end was typed; since
//! `records/briefs/138`, whether it was chosen, as the end key or a choosing key on `exit`
//! chooses it from the menu.
//!
//! The layout is [`FIELDS`]: each field a row of the value, a column, a width, and what it
//! shows. A field's words are written from its first cell and the rest of it is spaces, so
//! every cell no field writes is a space. How many rows the value has, [`VALUE_ROWS`], and
//! how wide it is, [`VALUE_COLUMNS`], are worked out from the table, and the build fails
//! where a field lies past the screen's width or two fields share a cell: a field moved or
//! widened is a change to the table alone. [`cells`] is a total function of the part's
//! value: every value has its rows, and each cell is written by the table and nothing else.

use super::row::Cell;
use super::COLUMNS;
use crate::kernel_part::{KernelPart, LAST};

/// The width of every number the value shows: twenty digits, the most a 64-bit number has.
const NUMBER: usize = 20;

/// What the end shows where it was typed.
const END_TYPED: &[u8] = b"yes";

/// What the end shows where it was not.
const END_NOT_TYPED: &[u8] = b"no";

/// The width of the end's field: the longer of its two words.
const END: usize = if END_TYPED.len() > END_NOT_TYPED.len() {
    END_TYPED.len()
} else {
    END_NOT_TYPED.len()
};

/// The words before the counter, on the value's first row.
const COUNTER_WORDS: &[u8] = b"value: counter ";

/// The words before the count typed, on the value's second row.
const TYPED_WORDS: &[u8] = b"value: typed ";

/// The words before the last bytes typed.
const LAST_WORDS: &[u8] = b"last ";

/// The words before whether the end was chosen.
const END_WORDS: &[u8] = b"end ";

/// What one field of the value shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// These words, as they are.
    Words(&'static [u8]),
    /// The counter, at its fixed width.
    Counter,
    /// How many bytes were ever typed, at its fixed width.
    Typed,
    /// The last bytes typed, oldest first, one cell each: a byte that does not print is a
    /// dot, and so is each zero before any byte was typed.
    Last,
    /// Whether the end was chosen: `yes` or `no`.
    End,
}

/// One field of the value: which of its rows, from 0, at which column, how many cells, and
/// what it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Field {
    row: usize,
    column: usize,
    width: usize,
    shows: Shows,
}

impl Field {
    /// A field of `words`, at `row` and `column`, exactly as wide as the words.
    const fn words(row: usize, column: usize, words: &'static [u8]) -> Field {
        Field {
            row,
            column,
            width: words.len(),
            shows: Shows::Words(words),
        }
    }

    /// A field showing `shows` right after `before`, on its row, one space between them
    /// where `space`, at the width what it shows takes.
    const fn after(before: Field, space: bool, shows: Shows) -> Field {
        let width = match shows {
            Shows::Words(words) => words.len(),
            Shows::Counter | Shows::Typed => NUMBER,
            Shows::Last => LAST,
            Shows::End => END,
        };
        let gap = if space { 1 } else { 0 };
        Field {
            row: before.row,
            column: before.end().saturating_add(gap),
            width,
            shows,
        }
    }

    /// The column just past this field.
    const fn end(&self) -> usize {
        self.column.saturating_add(self.width)
    }
}

/// The counter's words, at the first row's first column.
const COUNTER_HEAD: Field = Field::words(0, 0, COUNTER_WORDS);
/// The counter.
const COUNTER: Field = Field::after(COUNTER_HEAD, false, Shows::Counter);
/// The count typed's words, at the second row's first column.
const TYPED_HEAD: Field = Field::words(1, 0, TYPED_WORDS);
/// The count typed.
const TYPED: Field = Field::after(TYPED_HEAD, false, Shows::Typed);
/// The last bytes' words.
const LAST_HEAD: Field = Field::after(TYPED, true, Shows::Words(LAST_WORDS));
/// The last bytes typed.
const LAST_BYTES: Field = Field::after(LAST_HEAD, false, Shows::Last);
/// The end's words.
const END_HEAD: Field = Field::after(LAST_BYTES, true, Shows::Words(END_WORDS));
/// Whether the end was chosen.
const END_FIELD: Field = Field::after(END_HEAD, false, Shows::End);

/// The value's layout, the one place it is said: which part of the value lies in which row,
/// at which column, and how wide. Row 0 the counter; row 1 the count typed, the last bytes
/// typed and whether the end was chosen.
const FIELDS: [Field; 8] = [
    COUNTER_HEAD,
    COUNTER,
    TYPED_HEAD,
    TYPED,
    LAST_HEAD,
    LAST_BYTES,
    END_HEAD,
    END_FIELD,
];

/// How many rows the value has: one past the last row any field lies in.
pub const VALUE_ROWS: usize = {
    let mut rows = 0;
    let mut fields: &[Field] = &FIELDS;
    while let [field, rest @ ..] = fields {
        if field.row + 1 > rows {
            rows = field.row + 1;
        }
        fields = rest;
    }
    rows
};

/// How many columns the value needs: the column just past the field that reaches furthest.
pub const VALUE_COLUMNS: usize = {
    let mut columns = 0;
    let mut fields: &[Field] = &FIELDS;
    while let [field, rest @ ..] = fields {
        if field.end() > columns {
            columns = field.end();
        }
        fields = rest;
    }
    columns
};

/// Whether any two fields of `fields` share a cell: the same row, and columns that meet.
const fn any_share(fields: &[Field]) -> bool {
    let mut rest = fields;
    while let [one, others @ ..] = rest {
        let mut against = others;
        while let [other, more @ ..] = against {
            if one.row == other.row && one.column < other.end() && other.column < one.end() {
                return true;
            }
            against = more;
        }
        rest = others;
    }
    false
}

// The value fits the screen's width, and no cell is written by two fields.
const _: () = assert!(
    VALUE_COLUMNS <= COLUMNS,
    "the value is wider than the screen"
);
const _: () = assert!(
    !any_share(&FIELDS),
    "two of the value's fields share a cell"
);

/// The value's rows of `part`, each `COLUMNS` cells: every field of [`FIELDS`] laid into its
/// row at its column, every other cell a space. Total: every value has its rows, and the
/// same value gives the same cells every time.
pub fn cells(part: &KernelPart) -> [[u8; COLUMNS]; VALUE_ROWS] {
    let mut rows = [[b' '; COLUMNS]; VALUE_ROWS];
    for field in &FIELDS {
        let Some(cells) = rows
            .get_mut(field.row)
            .and_then(|row| row.get_mut(field.column..field.end()))
        else {
            continue;
        };
        let mut words = Words { cells, at: 0 };
        match field.shows {
            Shows::Words(text) => words.text(text),
            Shows::Counter => words.number(part.counter().get()),
            Shows::Typed => words.number(part.typed()),
            Shows::Last => part
                .last()
                .iter()
                .for_each(|byte| words.byte(Cell::of(*byte).get())),
            Shows::End => words.text(if part.end() { END_TYPED } else { END_NOT_TYPED }),
        }
    }
    rows
}

/// The digits, each at its own value.
const DIGITS: [u8; 10] = *b"0123456789";

/// A field's cells, being written from the first: a byte past the last is dropped.
struct Words<'c> {
    cells: &'c mut [u8],
    at: usize,
}

impl Words<'_> {
    /// One byte, in the next cell, if there is one.
    fn byte(&mut self, byte: u8) {
        if let Some(cell) = self.cells.get_mut(self.at) {
            *cell = byte;
            self.at = self.at.saturating_add(1);
        }
    }

    /// `text`, a byte to a cell.
    fn text(&mut self, text: &[u8]) {
        text.iter().for_each(|byte| self.byte(*byte));
    }

    /// `number` at [`NUMBER`] digits, the first the highest: zeros before it. Every 64-bit
    /// number fits.
    fn number(&mut self, number: u64) {
        let mut shown = [b'0'; NUMBER];
        let mut left = number;
        for cell in shown.iter_mut().rev() {
            let digit = left
                .checked_rem(10)
                .and_then(|digit| usize::try_from(digit).ok())
                .and_then(|digit| DIGITS.get(digit));
            if let Some(digit) = digit {
                *cell = *digit;
            }
            left = left.checked_div(10).unwrap_or(0);
        }
        self.text(&shown);
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
