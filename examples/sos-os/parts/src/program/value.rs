//! A program's value as bytes: its state, then its rows. `programs.md`, "A program's
//! screen": a program's rows are bytes of its part, eighteen rows of eighty, sent at their
//! fixed places below the kernel's; `records/briefs/141`, decided 2 and 3.
//!
//! What a step gives is a [`Next`]: its next state, in the room for a state, and its rows as
//! the screen's own cells, [`LowerCells`], so a step cannot give a row's byte that does not
//! print. [`Next::encode`] is the one function that makes a value's bytes of it, the state
//! and then each row's cells, so every byte of the rows a step writes prints. A value read
//! back is any run of bytes: a bare program's value is checked by nothing, so its rows are
//! read by [`cells_of`], which shows a byte that does not print as a dot, and its state by
//! [`state_of`]. [`changed`] is the kernel's comparison of two values' rows, row by row,
//! which its copy makes: of fixed size, every row compared.

use super::map::{ROWS_LEN, STATE_LEN, VALUE_LEN};
use crate::screen::lower::{Changed, LowerCells, LowerRow};
use crate::screen::row::Cell;
use crate::screen::COLUMNS;

/// What a program's step gives: its next state and its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Next {
    state: [u8; STATE_LEN],
    rows: LowerCells,
}

impl Next {
    /// The next value of a program whose state is `N` bytes long: `state`, then zeros to the
    /// room's end, and `rows`. A state longer than the room does not build.
    pub const fn new<const N: usize>(state: &[u8; N], rows: LowerCells) -> Next {
        const { assert!(N <= STATE_LEN, "a state longer than the room for one") };
        let mut room = [0; STATE_LEN];
        let mut to: &mut [u8] = &mut room;
        let mut from: &[u8] = state;
        while let ([cell, more_to @ ..], [byte, more_from @ ..]) = (to, from) {
            *cell = *byte;
            to = more_to;
            from = more_from;
        }
        Next { state: room, rows }
    }

    /// Its bytes, as a program's value: the state, then every row's cells, a byte to a cell,
    /// from the first row's first column. Every byte of the rows prints.
    pub fn encode(&self) -> [u8; VALUE_LEN] {
        let mut value = [0; VALUE_LEN];
        let (state, rows) = value.split_at_mut(STATE_LEN);
        state.copy_from_slice(&self.state);
        for (to, row) in rows.as_chunks_mut::<COLUMNS>().0.iter_mut().zip(&self.rows) {
            for (byte, cell) in to.iter_mut().zip(row) {
                *byte = cell.get();
            }
        }
        value
    }
}

// The rows lie after the state and fill the value to its end.
const _: () = assert!(STATE_LEN + ROWS_LEN == VALUE_LEN);

/// The state of a value: its first [`STATE_LEN`] bytes.
pub fn state_of(value: &[u8; VALUE_LEN]) -> [u8; STATE_LEN] {
    let mut state = [0; STATE_LEN];
    for (to, from) in state.iter_mut().zip(value) {
        *to = *from;
    }
    state
}

/// The bytes of a value's row `row`, as they are stored.
pub fn row_of(value: &[u8; VALUE_LEN], row: LowerRow) -> [u8; COLUMNS] {
    let mut bytes = [0; COLUMNS];
    let from = STATE_LEN.saturating_add(row.index().saturating_mul(COLUMNS));
    if let Some(stored) = value.get(from..from.saturating_add(COLUMNS)) {
        bytes.copy_from_slice(stored);
    }
    bytes
}

/// The cells of a value's row `row`: each byte that prints, and a dot for each that does not.
/// Total: every run of bytes has its rows.
pub fn cells_of(value: &[u8; VALUE_LEN], row: LowerRow) -> [Cell; COLUMNS] {
    row_of(value, row).map(Cell::of)
}

/// The rows of `after` whose bytes differ from the same row of `before`: every row compared,
/// whatever they hold, and the state never.
pub fn changed(before: &[u8; VALUE_LEN], after: &[u8; VALUE_LEN]) -> Changed {
    Changed::of(|row| row_of(before, row) != row_of(after, row))
}
