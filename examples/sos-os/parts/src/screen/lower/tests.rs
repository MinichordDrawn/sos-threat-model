//! The lower screen held to `records/briefs/141`, decided 1, 3 and 5.

extern crate alloc;

use super::*;
use crate::screen::shown::{STATUS, VALUE};
use alloc::vec::Vec;

/// The rows `send` sends, as their indexes.
fn indexes(send: &LowerSend) -> Vec<usize> {
    send.rows().map(LowerRow::index).collect()
}

/// The lower rows of these indexes.
fn rows(indexes: &[usize]) -> Vec<LowerRow> {
    indexes
        .iter()
        .map(|index| LowerRow::new(*index).unwrap())
        .collect()
}

#[test]
fn the_lower_screen_is_the_eighteen_rows_below_the_status_and_the_value() {
    assert_eq!(LOWER_ROWS, 18);
    assert_eq!(LOWER_ROWS, ROWS - STATUS.len() - VALUE.len());
    let indexes: Vec<usize> = LOWER.iter().map(|place| place.index()).collect();
    assert_eq!(indexes, (6..24).collect::<Vec<usize>>());
    for (row, place) in LowerRow::ALL.iter().zip(LOWER) {
        assert_eq!(row.place(), place);
    }
    assert_eq!(LowerRow::new(18), None);
}

#[test]
fn a_send_sends_four_rows_that_changed_at_most_and_a_group_of_three_six_groups_in_all() {
    assert_eq!((CHANGED_A_SEND, GROUP, GROUPS, LOWER_A_SEND), (4, 3, 6, 7));
}

#[test]
fn the_rows_that_changed_are_empty_or_every_row_and_read_back_as_written() {
    assert_eq!(Changed::NONE.rows().count(), 0);
    assert_eq!(
        Changed::EVERY.rows().collect::<Vec<_>>(),
        LowerRow::ALL.to_vec()
    );
    let some = Changed::of(|row| row.index() % 5 == 1);
    assert_eq!(
        some.rows().map(LowerRow::index).collect::<Vec<_>>(),
        [1, 6, 11, 16]
    );
    for changed in [Changed::NONE, Changed::EVERY, some] {
        assert_eq!(Changed::decode(&changed.encode()), changed);
    }
    assert_eq!(Changed::NONE.encode(), [0; CHANGED_LEN]);
}

/// Decided 3: a total function, for which a bit past the eighteenth names no row.
#[test]
fn a_bit_past_the_eighteenth_names_no_row() {
    let past = (1u64 << 18).to_le_bytes();
    assert_eq!(Changed::decode(&past), Changed::NONE);
    let all = [0xFF; CHANGED_LEN];
    assert_eq!(Changed::decode(&all), Changed::EVERY);
    let pattern = [sos_types::PATTERN; CHANGED_LEN];
    assert!(Changed::decode(&pattern)
        .rows()
        .all(|row| row.index() < LOWER_ROWS));
}

/// Decided 5: the rows that changed, the lowest first, four at most, then the period's
/// group; a row both changed and of the group is sent once.
#[test]
fn a_send_sends_the_first_rows_lowest_first_then_the_group_each_once() {
    let changed = Changed::of(|row| [2, 4, 7, 9, 12].contains(&row.index()));
    // Period 1's group is rows 3, 4 and 5.
    let send = LowerSend::of(changed.rows(), Tick::new(1));
    assert_eq!(indexes(&send), [2, 4, 7, 9, 3, 5]);
    // Period 6's is 0, 1 and 2.
    let send = LowerSend::of(Changed::NONE.rows(), Tick::new(6));
    assert_eq!(indexes(&send), [0, 1, 2]);
    let send = LowerSend::of(Changed::EVERY.rows(), Tick::new(5));
    assert_eq!(indexes(&send), [0, 1, 2, 3, 15, 16, 17]);
    // The first rows given in another order are sent as given.
    let send = LowerSend::of(rows(&[17, 0]), Tick::new(0));
    assert_eq!(indexes(&send), [17, 0, 1, 2]);
}

#[test]
fn a_send_never_sends_more_than_seven_and_never_a_row_twice() {
    for bits in [0u64, 1, 0x3_FFFF, 0x2_AAAA, 0x1_5555, 0x3_F000, 0x0_0FFF] {
        let changed = Changed::decode(&bits.to_le_bytes());
        for period in 0..12 {
            let sent = indexes(&LowerSend::of(changed.rows(), Tick::new(period)));
            assert!(sent.len() <= LOWER_A_SEND);
            let mut sorted = sent.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), sent.len(), "{bits:x} {period}");
        }
    }
}

/// Claim 4, for the lower rows: in any run of as many periods as there are groups, one after
/// another and each sending rows, every lower row is sent, whatever changed.
#[test]
fn every_lower_row_is_sent_in_any_six_periods_one_after_another_whatever_changed() {
    for bits in [0u64, 0x3_FFFF, 0x2_AAAA] {
        let changed = Changed::decode(&bits.to_le_bytes());
        for from in 0..20 {
            let mut seen = [false; LOWER_ROWS];
            for period in from..from + u64::try_from(GROUPS).unwrap() {
                for row in LowerSend::of(changed.rows(), Tick::new(period)).rows() {
                    seen[row.index()] = true;
                }
            }
            assert!(seen.iter().all(|one| *one), "{bits:x} {from}");
        }
    }
}

#[test]
fn the_rows_of_a_lower_screen_of_spaces_are_spaces_each_at_its_place() {
    let made = lower_rows(&SPACES);
    for (row, place) in made.iter().zip(LOWER) {
        assert_eq!(row.place(), place);
        assert!(row.cells().iter().all(|cell| *cell == Cell::SPACE));
    }
}
