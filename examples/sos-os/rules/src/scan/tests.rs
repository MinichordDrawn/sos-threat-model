//! The scan held to `records/briefs/121`, decided 2, for the counts the stage meets, two rows
//! and two a send, and for counts it does not yet meet.

extern crate alloc;

use super::*;
use alloc::vec;
use alloc::vec::Vec;

/// The rows `scan` gives, as a list.
fn rows_of(period: u64, rows: usize, sends: usize) -> Vec<usize> {
    scan(Tick::new(period), rows, sends).collect()
}

/// Periods at both ends of a period's range, and a run of small ones.
fn periods() -> Vec<u64> {
    let mut periods: Vec<u64> = (0..40).collect();
    periods.extend([u64::MAX - 2, u64::MAX - 1, u64::MAX]);
    periods
}

#[test]
fn with_two_rows_and_two_a_send_every_period_sends_both_starting_from_its_number_s_remainder() {
    assert_eq!(rows_of(0, 2, 2), [0, 1]);
    assert_eq!(rows_of(1, 2, 2), [1, 0]);
    assert_eq!(rows_of(2, 2, 2), [0, 1]);
    assert_eq!(rows_of(7, 2, 2), [1, 0]);
    assert_eq!(rows_of(u64::MAX, 2, 2), [1, 0]);
    assert_eq!(rows_of(u64::MAX - 1, 2, 2), [0, 1]);
}

#[test]
fn a_send_starts_at_the_period_s_remainder_over_the_rows_and_goes_round_each_row_once() {
    for rows in 1..=9 {
        for sends in 1..=11 {
            for period in periods() {
                let got = rows_of(period, rows, sends);
                assert_eq!(got.len(), sends.min(rows), "{period} {rows} {sends}");
                let start = usize::try_from(period % u64::try_from(rows).unwrap()).unwrap();
                let want: Vec<usize> = (0..sends.min(rows)).map(|k| (start + k) % rows).collect();
                assert_eq!(got, want, "{period} {rows} {sends}");
                let mut seen = got.clone();
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(seen.len(), got.len(), "{period} {rows} {sends}");
                assert!(got.iter().all(|row| *row < rows), "{period} {rows} {sends}");
            }
        }
    }
}

/// `edge.md`, "What is claimed", 4: every row is sent again within a fixed count of periods
/// that send rows one after another. With the scan as said, that count is `rows - sends + 1`
/// where a send sends fewer rows than the value has, and one where it sends them all: no
/// fewer periods are enough.
#[test]
fn every_row_is_sent_in_any_rows_less_sends_and_one_periods_one_after_another_and_no_fewer() {
    for rows in 1..=9 {
        for sends in 1..=11 {
            let count = rows - sends.min(rows) + 1;
            for from in periods().into_iter().filter(|from| *from < u64::MAX - 12) {
                let mut sent = vec![false; rows];
                for period in from..from + u64::try_from(count).unwrap() {
                    for row in scan(Tick::new(period), rows, sends) {
                        sent[row] = true;
                    }
                }
                assert!(sent.iter().all(|one| *one), "{from} {rows} {sends}");
                if count > 1 {
                    let mut fewer = vec![false; rows];
                    for period in from..from + u64::try_from(count - 1).unwrap() {
                        for row in scan(Tick::new(period), rows, sends) {
                            fewer[row] = true;
                        }
                    }
                    assert!(!fewer.iter().all(|one| *one), "{from} {rows} {sends}");
                }
            }
        }
    }
}

#[test]
fn a_value_of_no_rows_or_a_send_of_none_gives_no_row() {
    for period in periods() {
        assert_eq!(rows_of(period, 0, 2), []);
        assert_eq!(rows_of(period, 0, 0), []);
        assert_eq!(rows_of(period, 3, 0), []);
    }
}

/// The rows `group` gives, as a list.
fn group_of(period: u64, rows: usize, size: usize) -> Vec<usize> {
    group(Tick::new(period), rows, size).collect()
}

/// `records/briefs/141`, decided 5: the lower screen's eighteen rows in groups of three, one
/// group a period, the groups in turn by the period's number.
#[test]
fn eighteen_rows_in_groups_of_three_give_one_group_a_period_in_turn_by_its_number() {
    assert_eq!(group_of(0, 18, 3), [0, 1, 2]);
    assert_eq!(group_of(1, 18, 3), [3, 4, 5]);
    assert_eq!(group_of(5, 18, 3), [15, 16, 17]);
    assert_eq!(group_of(6, 18, 3), [0, 1, 2]);
    assert_eq!(group_of(13, 18, 3), [3, 4, 5]);
    // u64::MAX is 3 more than a multiple of 6.
    assert_eq!(group_of(u64::MAX, 18, 3), [9, 10, 11]);
}

/// Claim 4 of `edge.md`, for the lower rows: in any run of as many periods as there are
/// groups, one after another, every row is given; and in one period fewer, never every row.
#[test]
fn every_row_is_given_in_any_run_of_as_many_periods_as_there_are_groups() {
    for (rows, size) in [(18usize, 3usize), (18, 6), (18, 1), (6, 2), (5, 5)] {
        let groups = u64::try_from(rows / size).unwrap();
        // A period's number never goes round: the clock ends before it would.
        for from in periods()
            .into_iter()
            .filter(|from| from.checked_add(groups).is_some())
        {
            let mut seen = vec![false; rows];
            for period in (0..groups).map(|step| from + step) {
                for row in group(Tick::new(period), rows, size) {
                    seen[row] = true;
                }
            }
            assert!(seen.iter().all(|one| *one), "{from} {rows} {size}");
        }
        if groups > 1 {
            let mut seen = vec![false; rows];
            for period in 0..groups - 1 {
                for row in group(Tick::new(period), rows, size) {
                    seen[row] = true;
                }
            }
            assert!(!seen.iter().all(|one| *one), "{rows} {size}");
        }
    }
}

#[test]
fn a_group_of_no_rows_gives_none_and_a_group_past_the_rows_is_cut() {
    for period in periods() {
        assert_eq!(group_of(period, 0, 3), []);
        assert_eq!(group_of(period, 18, 0), []);
        assert!(group_of(period, 7, 3).iter().all(|row| *row < 7));
    }
    assert_eq!(group_of(2, 7, 3), [6]);
}

#[test]
fn the_scan_gives_its_rows_and_then_nothing_for_ever() {
    let mut scan = scan(Tick::new(5), 3, 2);
    assert_eq!(scan.next(), Some(2));
    assert_eq!(scan.next(), Some(0));
    for _ in 0..4 {
        assert_eq!(scan.next(), None);
    }
}
