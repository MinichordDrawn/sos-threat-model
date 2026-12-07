//! The lower screen: the screen's rows below the kernel's, the status's and the value's, where
//! the menu or the rows of the program shown are drawn; which of its rows changed; and which
//! of them a send sends. `programs.md`, "A program's screen"; `records/briefs/141`, decided
//! 1, 3 and 5.
//!
//! How many rows it has, [`LOWER_ROWS`], is worked out from the screen's rows less the
//! status's and the value's, and [`LOWER`] are their places, the ones below the value's. A
//! [`LowerRow`] is one of them and nothing else. [`Changed`] is a set over the eighteen: it
//! is read back by a total function for which a bit past the eighteenth names no row, so no
//! reading of it names a row the lower screen does not have.
//!
//! A send sends some rows first, the rows that changed or the menu's, the lowest first and
//! [`CHANGED_A_SEND`] at most, and then the scan's group for its period, `rules`' one
//! function of the period, the rows and [`GROUP`], a row of both sent once: [`LowerSend`].
//! The eighteen are a whole number of groups, or this does not build. So in any run of
//! [`GROUPS`] periods one after another, each sending rows, every lower row is sent, whatever
//! changed (claim 4 of `programs.md` and of `edge.md`, for the lower rows).

use super::row::{Cell, Place, Row};
use super::shown::{STATUS, VALUE};
use super::{COLUMNS, ROWS};
use sos_types::Tick;

/// How many rows the lower screen has: the screen's, less the status's and the value's.
pub const LOWER_ROWS: usize = ROWS - STATUS.len() - VALUE.len();

/// The places of the lower screen's rows: the ones below the value's, from the top.
pub const LOWER: [Place; LOWER_ROWS] = super::shown::places::<LOWER_ROWS>(ROWS - LOWER_ROWS);

/// The lower screen's cells: a printing cell for every column of every lower row.
pub type LowerCells = [[Cell; COLUMNS]; LOWER_ROWS];

/// A lower screen of spaces.
pub const SPACES: LowerCells = [[Cell::SPACE; COLUMNS]; LOWER_ROWS];

/// How many of the rows that changed a send sends at most, the lowest first: the rest wait
/// for the scan.
pub const CHANGED_A_SEND: usize = 4;

/// How many rows a group of the scan has: one group goes in every send.
pub const GROUP: usize = 3;

/// How many groups the lower screen's rows make: as many periods as every row is sent in.
pub const GROUPS: usize = LOWER_ROWS / GROUP;

/// How many lower rows a send sends at most: the rows that changed it sends and a group.
pub const LOWER_A_SEND: usize = CHANGED_A_SEND + GROUP;

// The lower screen has rows, and they are a whole number of groups; a send sends some of
// the rows that changed and a group.
const _: () = assert!(LOWER_ROWS > 0 && GROUP > 0 && CHANGED_A_SEND > 0);
const _: () = assert!(
    LOWER_ROWS.is_multiple_of(GROUP),
    "the lower rows are not a whole number of groups"
);
const _: () = assert!(CHANGED_A_SEND <= LOWER_ROWS && GROUP <= LOWER_ROWS);

/// One row of the lower screen, from the top, and nothing else: there is one for each of the
/// [`LOWER_ROWS`], made when compiled, and no other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LowerRow(usize);

impl LowerRow {
    /// Every lower row, from the top.
    pub const ALL: [LowerRow; LOWER_ROWS] = {
        let mut all = [LowerRow(0); LOWER_ROWS];
        let mut index = 0;
        let mut rest: &mut [LowerRow] = &mut all;
        while let [row, tail @ ..] = rest {
            *row = LowerRow(index);
            index += 1;
            rest = tail;
        }
        all
    };

    /// The lower row `index` from the top, or `None` past the last.
    pub fn new(index: usize) -> Option<LowerRow> {
        LowerRow::ALL.get(index).copied()
    }

    /// Its index, from 0 at the top of the lower screen.
    pub const fn index(self) -> usize {
        self.0
    }

    /// Its place on the screen.
    pub fn place(self) -> Place {
        LOWER.get(self.0).copied().unwrap_or(Place::LAST)
    }

    /// Its bit in a set of rows.
    const fn bit(self) -> u64 {
        1 << self.0
    }
}

/// How many bytes the rows that changed are stored in: one word, little-endian.
pub const CHANGED_LEN: usize = 8;

/// Which of the lower rows changed: a set over the eighteen. Read back from its bytes by
/// [`Changed::decode`], a total function for which a bit past the eighteenth names no row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Changed(u64);

/// The bits of every lower row.
const EVERY_BIT: u64 = {
    let mut bits = 0;
    let mut rows: &[LowerRow] = &LowerRow::ALL;
    while let [row, rest @ ..] = rows {
        bits |= row.bit();
        rows = rest;
    }
    bits
};

// Every lower row has a bit of the set's word.
const _: () = assert!(LOWER_ROWS < 64);

impl Changed {
    /// No row: the rows that changed at boot.
    pub const NONE: Changed = Changed(0);

    /// Every row.
    pub const EVERY: Changed = Changed(EVERY_BIT);

    /// The rows for which `differs` says yes, each asked once.
    pub fn of(mut differs: impl FnMut(LowerRow) -> bool) -> Changed {
        Changed(
            LowerRow::ALL
                .into_iter()
                .filter(|row| differs(*row))
                .fold(0, |bits, row| bits | row.bit()),
        )
    }

    /// Whether `row` is among them.
    pub const fn has(self, row: LowerRow) -> bool {
        self.0 & row.bit() != 0
    }

    /// The rows among them, the lowest first.
    pub fn rows(self) -> impl Iterator<Item = LowerRow> {
        LowerRow::ALL.into_iter().filter(move |row| self.has(*row))
    }

    /// Its bytes: the set as a word, little-endian, a bit for each row from the lowest.
    pub const fn encode(self) -> [u8; CHANGED_LEN] {
        self.0.to_le_bytes()
    }

    /// The set these bytes hold: total, and a bit past the eighteenth names no row.
    pub const fn decode(bytes: &[u8; CHANGED_LEN]) -> Changed {
        Changed(u64::from_le_bytes(*bytes) & EVERY_BIT)
    }
}

/// The lower rows one send sends, in order: some rows first, [`CHANGED_A_SEND`] at most, and
/// then the scan's group of the send's period, each row once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LowerSend {
    rows: [Option<LowerRow>; LOWER_A_SEND],
}

impl LowerSend {
    /// The rows a send of `period` sends: the first [`CHANGED_A_SEND`] of `first`, as given,
    /// the rows that changed lowest first or the menu's; then the period's group, by `rules`'
    /// scan, but a row already among them.
    pub fn of(first: impl IntoIterator<Item = LowerRow>, period: Tick) -> LowerSend {
        let mut rows = [None; LOWER_A_SEND];
        let mut at = 0;
        let leading = first.into_iter().take(CHANGED_A_SEND);
        for row in leading.chain(group(period)) {
            if rows.contains(&Some(row)) {
                continue;
            }
            if let Some(to) = rows.get_mut(at) {
                *to = Some(row);
                at = at.saturating_add(1);
            }
        }
        LowerSend { rows }
    }

    /// The rows, in the order they are sent.
    pub fn rows(&self) -> impl Iterator<Item = LowerRow> + '_ {
        self.rows.iter().flatten().copied()
    }
}

/// The scan's group of the lower rows for `period`: `rules`' one function of the period, the
/// lower screen's rows and [`GROUP`].
pub fn group(period: Tick) -> impl Iterator<Item = LowerRow> {
    sos_rules::scan::group(period, LOWER_ROWS, GROUP).filter_map(LowerRow::new)
}

/// The lower screen's rows of `cells`, each at its place. Total.
pub fn lower_rows(cells: &LowerCells) -> [Row; LOWER_ROWS] {
    let mut rows = [Row::new(Place::TOP, &[b' '; COLUMNS]); LOWER_ROWS];
    for ((row, place), cells) in rows.iter_mut().zip(LOWER).zip(cells) {
        *row = Row::of_cells(place, *cells);
    }
    rows
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
