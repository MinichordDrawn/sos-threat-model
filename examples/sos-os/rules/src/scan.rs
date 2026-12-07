//! The scan: which of a value's rows a send sends. `edge.md`, "The scan": a period that sends
//! rows sends a fixed count of the value's rows, one constant in `parts` (`ROWS_A_SEND`),
//! starting from the row its period's number gives, the remainder of the number over the
//! count of rows, and going round. `records/briefs/121`, decided 2: the scan is one function of the period's
//! number, the count of the value's rows and how many a send sends, said once here.
//!
//! [`scan`] gives the rows' numbers, from 0, in the order they are sent. It is total: no
//! row is given twice in one send, so a send that may send more rows than the value has
//! sends each once; and a value of no rows gives none. Each period starts one row later
//! than the period before, so with `rows` rows and `sends` of them sent in each period,
//! every row is sent in any `rows - sends + 1` periods that send rows one after another.
//!
//! [`group`] is the scan of the lower screen (`programs.md`, "A program's screen";
//! `records/briefs/141`, decided 5): its rows in groups of one size, one group a period, the
//! groups in turn by the period's number, so every row is sent in any run of as many periods
//! as there are groups that send rows one after another.

use sos_types::Tick;

/// Which of a value's `rows` rows the send of period `period` sends, `sends` of them at
/// most, in order: from the row the period's number gives, its remainder over `rows`, and
/// going round, each row once.
pub fn scan(period: Tick, rows: usize, sends: usize) -> Scan {
    // A count of no rows has no remainder, and gives no row: `left` is then 0, so `next` is
    // never given.
    let next = period
        .get()
        .checked_rem(wide(rows))
        .map_or(0, |start| usize::from_le_bytes(start.to_le_bytes()));
    Scan {
        next,
        rows,
        left: sends.min(rows),
    }
}

/// Which rows of a lower screen of `rows` rows, in groups of `size`, the send of period
/// `period` sends by the scan, in order: the group the period's number gives, its remainder
/// over the count of groups, each of its rows once (`programs.md`, "A program's screen";
/// `records/briefs/141`, decided 5). Every row is given in any run of as many periods as
/// there are groups, one after another. Total: a size of nought or rows of none give no
/// row, and where the rows are not a whole number of groups the last group is short.
pub fn group(period: Tick, rows: usize, size: usize) -> Scan {
    // As many groups as it takes to hold every row: a last group may be short.
    let groups = match size {
        0 => 0,
        _ => rows.div_ceil(size),
    };
    let start = period
        .get()
        .checked_rem(wide(groups))
        .map_or(0, |group| usize::from_le_bytes(group.to_le_bytes()))
        .saturating_mul(size);
    // A group lies inside the rows, so the scan never goes round.
    Scan {
        next: start,
        rows,
        left: if start < rows {
            size.min(rows.saturating_sub(start))
        } else {
            0
        },
    }
}

/// A count as a 64-bit number, which it is on the machine and on the host: a target of
/// another width does not build.
const fn wide(count: usize) -> u64 {
    u64::from_le_bytes(count.to_le_bytes())
}

/// The rows a send sends, as [`scan`] gives them: each a row's number, from 0, below the
/// count of rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scan {
    /// The row given next.
    next: usize,
    /// How many rows the value has.
    rows: usize,
    /// How many rows are still to be given.
    left: usize,
}

impl Iterator for Scan {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        self.left = self.left.checked_sub(1)?;
        let this = self.next;
        let after = this.saturating_add(1);
        self.next = if after < self.rows { after } else { 0 };
        Some(this)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
