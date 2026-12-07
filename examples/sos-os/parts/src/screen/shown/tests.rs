//! Where the send's rows lie, held to `records/briefs/100`, decided 3.

extern crate alloc;

use super::*;
use crate::input::Input;
use alloc::vec::Vec;
use sos_rules::gate::Reason;
use sos_rules::status::{status as status_of, Gate};
use sos_types::{Round, ANSWER_LEN, HARTS, OBSERVERS, VOTE_LEN};

/// A status of `period`, with no permit and nothing of the period before there: every
/// field written.
fn a_status(period: u64) -> Status {
    let gate = Gate::refused(Reason::NotHeld {
        round: Round::new(7),
        held: Round::new(u64::MAX),
    });
    status_of(
        Tick::new(period),
        gate,
        &[[0; VOTE_LEN]; HARTS],
        &[[0; ANSWER_LEN]; OBSERVERS],
    )
}

#[test]
fn the_status_takes_the_screen_s_first_rows_and_the_value_s_two_rows_are_the_two_below() {
    let indexes: Vec<usize> = STATUS.iter().map(|place| place.index()).collect();
    assert_eq!(indexes, (0..STATUS_ROWS).collect::<Vec<usize>>());
    let value: Vec<usize> = VALUE.iter().map(|place| place.index()).collect();
    assert_eq!(value, [STATUS_ROWS, STATUS_ROWS + 1]);
    assert_eq!(VALUE, [Place::new(4).unwrap(), Place::new(5).unwrap()]);
    assert_eq!(
        (STATUS_COLUMNS, COLUMNS, STATUS_ROWS, ROWS),
        (80, 80, 4, 24)
    );
}

/// `records/briefs/121`, decided 1: each of the value's rows is `value`'s cells of the part,
/// at its place, every cell as written.
#[test]
fn the_value_s_rows_are_its_cells_each_at_its_place() {
    let typed = KernelPart::START
        .next(&Input::of(b"hello").unwrap())
        .unwrap();
    for part in [KernelPart::START, typed] {
        let rows = super::value(&part);
        let cells = value::cells(&part);
        for ((row, place), cells) in rows.iter().zip(VALUE).zip(&cells) {
            assert_eq!(row.place(), place);
            assert_eq!(row.cells().map(|cell| cell.get()), *cells);
        }
    }
}

/// `records/briefs/121`, decided 2: a send sends two of the value's rows, and the value has
/// two, so every period's scan gives both, from the row its number gives.
#[test]
fn a_send_sends_two_of_the_value_s_rows_so_every_period_sends_both() {
    assert_eq!(ROWS_A_SEND, 2);
    for period in [0, 1, 2, 3, 6, 7, u64::MAX - 1, u64::MAX] {
        let got: Vec<usize> = super::scan(Tick::new(period)).collect();
        let first = usize::try_from(period % 2).unwrap();
        assert_eq!(got, [first, 1 - first], "{period}");
    }
}

#[test]
fn the_status_s_rows_are_rules_cells_each_at_its_place_every_cell_as_written() {
    for period in [1, 2, u64::MAX] {
        let status = a_status(period);
        let rows = super::status(&status);
        let narrow = status_rows::<STATUS_COLUMNS>(&status);
        for ((row, place), cells) in rows.iter().zip(STATUS).zip(&narrow) {
            assert_eq!(row.place(), place);
            let shown: Vec<u8> = row.cells().iter().map(|cell| cell.get()).collect();
            assert_eq!(&shown[..STATUS_COLUMNS], cells);
            assert!(shown[STATUS_COLUMNS..].iter().all(|byte| *byte == b' '));
            // Every cell is as `rules` wrote it: none was a byte that does not print, made
            // a dot.
            assert!(cells.iter().all(|byte| (0x20..0x7F).contains(byte)));
        }
        assert!(rows[1].cells().iter().any(|cell| cell.get() != b' '));
        assert!(rows[3].cells().iter().any(|cell| cell.get() != b' '));
    }
}

#[test]
fn the_period_is_read_from_the_status_s_first_row_alone() {
    for period in [0, 1, 6, u64::MAX] {
        let rows = super::status(&a_status(period));
        assert_eq!(super::period(&rows[0]), Some(Tick::new(period)));
        for row in &rows[1..] {
            assert_eq!(super::period(row), None);
        }
        // The same cells at another place say no period.
        let cells = rows[0].cells().map(|cell| cell.get());
        assert_eq!(super::period(&Row::new(VALUE[0], &cells)), None);
    }
}
