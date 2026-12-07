//! The value's rows held to `records/briefs/121`, decided 1: two rows, the counter on the
//! first; the count typed at a fixed width, the last thirty-two bytes typed oldest first,
//! each a cell with a dot for a byte that does not print, and the end, on the second; every
//! cell a printing byte, for every value the types can hold.

extern crate alloc;

use super::*;
use crate::counter::Counter;
use crate::input::{Input, END_KEY, TYPED};
use crate::kernel_part::KERNEL_PART_LEN;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use sos_types::Part;

/// A row's cells as text.
fn text(cells: &[u8; COLUMNS]) -> String {
    cells.iter().map(|cell| char::from(*cell)).collect()
}

/// `part` after `bytes` were typed, sixteen at most in a period.
fn typed(part: KernelPart, bytes: &[u8]) -> KernelPart {
    bytes.chunks(TYPED).fold(part, |part, chunk| {
        part.next(&Input::of(chunk).unwrap()).unwrap()
    })
}

/// The value whose every field is the largest the byte form holds: counter, count typed,
/// last bytes all `0xFF`, the end set, and the menu with its mark on `exit`.
fn largest() -> KernelPart {
    let mut bytes = [0xFF; KERNEL_PART_LEN];
    bytes[8..16].copy_from_slice(&0_u64.to_le_bytes());
    bytes[56..64].copy_from_slice(&1_u64.to_le_bytes());
    bytes[64..].copy_from_slice(&[1, 1, 0, 0, 0, 0, 0, 0]);
    KernelPart::decode(&bytes).unwrap()
}

#[test]
fn the_value_has_two_rows_and_fits_the_screen_s_width() {
    assert_eq!(VALUE_ROWS, 2);
    assert_eq!((VALUE_COLUMNS, COLUMNS), (79, 80));
}

#[test]
fn the_first_row_is_the_counter_at_twenty_digits() {
    for (counter, digits) in [
        (0, "00000000000000000000"),
        (17, "00000000000000000017"),
        (u64::MAX, "18446744073709551615"),
    ] {
        let rows = cells(&KernelPart::untyped(Counter::new(counter)));
        assert_eq!(
            text(&rows[0]),
            format!("{:<80}", format!("value: counter {digits}"))
        );
    }
}

#[test]
fn the_second_row_at_boot_is_nothing_typed_thirty_two_dots_and_no_end() {
    let rows = cells(&KernelPart::START);
    let want = format!(
        "value: typed 00000000000000000000 last {} end no",
        ".".repeat(32)
    );
    assert_eq!(text(&rows[1]), format!("{want:<80}"));
}

#[test]
fn hello_and_the_end_key_show_the_count_the_bytes_oldest_first_and_the_end() {
    let hello = typed(KernelPart::START, b"hello");
    let want = format!(
        "value: typed 00000000000000000005 last {}hello end no",
        ".".repeat(27)
    );
    assert_eq!(text(&cells(&hello)[1]), format!("{want:<80}"));
    let ended = typed(hello, &[END_KEY]);
    let want = format!(
        "value: typed 00000000000000000006 last {}hello. end yes",
        ".".repeat(26)
    );
    assert_eq!(text(&cells(&ended)[1]), format!("{want:<80}"));
    // The counter's row is the counter's alone, whatever was typed.
    assert_eq!(
        cells(&ended)[0],
        cells(&KernelPart::untyped(Counter::new(2)))[0]
    );
}

/// Every byte there is, typed sixteen a period: after each period the last thirty-two cells
/// of the second row are the part's last bytes, oldest first, each the byte where it prints
/// and a dot where it does not; the count is the count typed.
#[test]
fn every_byte_typed_is_shown_as_itself_where_it_prints_and_as_a_dot_where_it_does_not() {
    let every: Vec<u8> = (0..=u8::MAX).collect();
    let mut part = KernelPart::START;
    for chunk in every.chunks(TYPED) {
        part = typed(part, chunk);
        let row = cells(&part)[1];
        let shown: Vec<u8> = part
            .last()
            .iter()
            .map(|byte| {
                if (0x20..=0x7E).contains(byte) {
                    *byte
                } else {
                    b'.'
                }
            })
            .collect();
        assert_eq!(&row[39..71], shown.as_slice(), "{}", part.typed());
        assert_eq!(&row[13..33], format!("{:020}", part.typed()).as_bytes());
    }
    assert_eq!(part.typed(), 256);
}

#[test]
fn every_cell_of_every_row_is_a_printing_byte_and_the_largest_value_fits() {
    let every: Vec<u8> = (0..=u8::MAX).collect();
    let mut values = Vec::from([KernelPart::START, largest()]);
    let mut part = KernelPart::START;
    for chunk in every.chunks(7) {
        part = typed(part, chunk);
        values.push(part);
    }
    for value in values {
        for row in cells(&value) {
            assert!(
                row.iter().all(|cell| (0x20..=0x7E).contains(cell)),
                "{value:?}"
            );
            assert!(row[VALUE_COLUMNS..].iter().all(|cell| *cell == b' '));
        }
    }
    let rows = cells(&largest());
    assert_eq!(
        text(&rows[0]).trim_end(),
        "value: counter 18446744073709551615"
    );
    assert_eq!(
        text(&rows[1]).trim_end(),
        format!(
            "value: typed 18446744073709551615 last {} end yes",
            ".".repeat(32)
        )
    );
}

/// Where each field lies is the table's: the build refuses two fields that share a cell,
/// and the function that says so finds a share where one is made.
#[test]
fn two_fields_that_share_a_cell_are_found_and_the_table_has_none() {
    assert!(!any_share(&FIELDS));
    let mut moved = FIELDS;
    moved[5].column -= 1;
    assert!(any_share(&moved));
    let mut other_row = FIELDS;
    other_row[5].column -= 1;
    other_row[5].row = 0;
    assert!(!any_share(&other_row[2..]));
}
