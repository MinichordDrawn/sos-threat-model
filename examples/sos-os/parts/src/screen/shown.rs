//! Where the send's rows lie on the screen, and which of the value's rows a send sends: the
//! status's from the first row down, and the value's rows the ones below them.
//! `edge.md`, "Output", "The send" and "The scan"; `records/briefs/100`, decided 3: the
//! status takes whole rows of the screen, from the first row down, and the value's rows are
//! below them; `records/briefs/121`, decided 1 and 2: the value has two rows, at the two
//! places below the status's, and a send sends [`ROWS_A_SEND`] of them, by the scan.
//!
//! The status's cells are `rules`' function of the status, and the value's are
//! [`super::value`]'s function of the part, both at the screen's width; here each is made a
//! row at its place. The screen holds the status and the value's rows, and is wide enough
//! for both, or this does not build. Which of the value's rows a send sends is `rules`'
//! scan of the period, the value's count of rows and [`ROWS_A_SEND`], applied here once,
//! by [`scan`].

use super::row::{Place, Row};
use super::value::{self, VALUE_ROWS};
use super::{COLUMNS, ROWS};
use crate::kernel_part::KernelPart;
use sos_rules::row::{period_of, status_rows, STATUS_COLUMNS, STATUS_ROWS};
use sos_rules::scan::Scan;
use sos_rules::status::Status;
use sos_types::Tick;

/// How many of the value's rows a send sends: a fixed count, this one constant (`edge.md`,
/// "The scan"). It is two, so every send that sends rows sends both (`records/briefs/121`,
/// decided 2).
pub const ROWS_A_SEND: usize = 2;

// The status's fields fit the screen's width, and its rows and the value's fit its height.
const _: () = assert!(
    STATUS_COLUMNS <= COLUMNS,
    "the status is wider than the screen"
);
const _: () = assert!(
    STATUS_ROWS + VALUE_ROWS <= ROWS,
    "the status and the value's rows do not fit the screen"
);
// A send sends some of the value's rows, and no more than it has.
const _: () = assert!(
    0 < ROWS_A_SEND && ROWS_A_SEND <= VALUE_ROWS,
    "a send sends none of the value's rows, or more than it has"
);

/// The places of the status's rows: the screen's first rows, from the top.
pub const STATUS: [Place; STATUS_ROWS] = places::<STATUS_ROWS>(0);

/// The places of the value's rows: the ones below the status's, in the value's order.
pub const VALUE: [Place; VALUE_ROWS] = places::<VALUE_ROWS>(STATUS_ROWS);

/// `N` places one below the other, from the row `from`: every place, from the top, as the
/// two above and the lower screen's are taken from. A row past the screen's is never asked,
/// by the assertions above and the lower screen's; it would be left the first row.
pub(super) const fn places<const N: usize>(from: usize) -> [Place; N] {
    let mut places = [Place::TOP; N];
    let mut rest: &mut [Place] = &mut places;
    let mut screen: &[Place] = match super::row::PLACES.split_at_checked(from) {
        Some((_, below)) => below,
        None => &[],
    };
    while let ([place, tail @ ..], [one, more @ ..]) = (rest, screen) {
        *place = *one;
        rest = tail;
        screen = more;
    }
    places
}

/// The status's rows, each at its place: `rules`' cells of `status`, at the screen's width.
pub fn status(status: &Status) -> [Row; STATUS_ROWS] {
    let cells = status_rows::<COLUMNS>(status);
    let mut rows = [Row::new(Place::TOP, &[b' '; COLUMNS]); STATUS_ROWS];
    for ((row, place), cells) in rows.iter_mut().zip(STATUS).zip(&cells) {
        *row = Row::new(place, cells);
    }
    rows
}

/// The value's rows of `part`, each at its place: [`value::cells`] of the part. Total: every
/// value has its rows.
pub fn value(part: &KernelPart) -> [Row; VALUE_ROWS] {
    let cells = value::cells(part);
    let mut rows = [Row::new(Place::TOP, &[b' '; COLUMNS]); VALUE_ROWS];
    for ((row, place), cells) in rows.iter_mut().zip(VALUE).zip(&cells) {
        *row = Row::new(place, cells);
    }
    rows
}

/// Which of the value's rows the send of `period` sends, in order: `rules`' scan of the
/// period, the value's [`VALUE_ROWS`] and [`ROWS_A_SEND`], each the row's number in
/// [`VALUE`], from 0.
pub fn scan(period: Tick) -> Scan {
    sos_rules::scan::scan(period, VALUE_ROWS, ROWS_A_SEND)
}

/// The period a status's row says, if `row` is the status's row the period lies in and
/// shows one: how the tool beside the machine finds the machine's first period.
pub fn period(row: &Row) -> Option<Tick> {
    let of_status = STATUS.iter().position(|place| *place == row.place())?;
    let cells = row.cells().map(|cell| cell.get());
    period_of(of_status, &cells)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
