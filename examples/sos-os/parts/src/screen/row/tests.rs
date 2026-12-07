//! The row of the screen, held to `edge.md`, "Output", and `records/briefs/100`, decided 1
//! and 2: its count of bytes, its place's code for every row of the screen, every cell a
//! printing byte, and the way back from its bytes.

extern crate alloc;

use super::*;
use crate::screen::{CLEAR, ESCAPE};
use alloc::format;
use alloc::vec::Vec;

/// Every byte there is.
fn every_byte() -> impl Iterator<Item = u8> {
    0..=u8::MAX
}

/// Cells of `byte`, every column.
fn all(byte: u8) -> [u8; COLUMNS] {
    [byte; COLUMNS]
}

/// The number of a place's code is two digits and nothing else: of every pair of bytes in
/// its two cells, only the hundred pairs of digits begin a place, the screen's rows and
/// those it does not have. The break of step 3's check (`records/briefs/102-handback.md`,
/// part 7, break 6), any two bytes taken as the number, is caught here.
#[test]
fn a_place_s_number_is_two_digits_and_any_other_two_bytes_begin_no_place() {
    let mut code = Place::TOP.code();
    let mut begun = 0;
    for first in every_byte() {
        for second in every_byte() {
            code[2] = first;
            code[3] = second;
            let digits = first.is_ascii_digit() && second.is_ascii_digit();
            assert_eq!(begins_with_a_place(&code), digits, "{first:#x} {second:#x}");
            begun += usize::from(digits);
        }
    }
    assert_eq!(begun, 100);
}

#[test]
fn the_place_s_code_for_every_row_of_the_screen_is_escape_bracket_its_number_and_the_first_column()
{
    let places: Vec<Place> = Place::all().collect();
    assert_eq!(places.len(), ROWS);
    for (index, place) in places.iter().enumerate() {
        assert_eq!(place.index(), index);
        assert_eq!(Place::new(index), Some(*place));
        let want = format!("\x1b[{:02};01H", index + 1);
        assert_eq!(&place.code(), want.as_bytes(), "{index}");
    }
    assert_eq!(&Place::TOP.code(), b"\x1b[01;01H");
    assert_eq!(&places[ROWS - 1].code(), b"\x1b[24;01H");
    assert_eq!(Place::new(ROWS), None);
    assert_eq!(Place::new(usize::MAX), None);
}

#[test]
fn every_row_at_every_place_is_its_place_s_code_and_then_its_cells_the_same_count_every_time() {
    for place in Place::all() {
        for byte in every_byte() {
            let row = Row::new(place, &all(byte));
            let bytes = row.bytes();
            assert_eq!(bytes.len(), 88);
            assert_eq!(bytes[..PLACE_LEN], place.code());
            let shown = if (0x20..0x7F).contains(&byte) {
                byte
            } else {
                b'.'
            };
            assert!(
                bytes[PLACE_LEN..].iter().all(|cell| *cell == shown),
                "{byte}"
            );
            assert!(!bytes.contains(&b'\n') && !bytes.contains(&b'\r'));
        }
    }
}

#[test]
fn a_byte_that_does_not_print_is_shown_as_a_dot_and_one_that_prints_as_itself() {
    let mut printing = 0;
    for byte in every_byte() {
        let cell = Cell::of(byte);
        assert!((0x20..0x7F).contains(&cell.get()), "{byte}");
        if (0x20..0x7F).contains(&byte) {
            assert_eq!(cell.get(), byte);
            assert_eq!(Cell::holding(byte), Some(cell));
            printing += 1;
        } else {
            assert_eq!(cell, Cell::DOT);
            assert_eq!(Cell::holding(byte), None);
        }
    }
    assert_eq!(printing, 95);
    assert_eq!(Cell::of(ESCAPE), Cell::DOT);
}

#[test]
fn every_row_is_read_back_from_its_bytes() {
    for place in Place::all() {
        for byte in every_byte() {
            let mut cells = all(byte);
            cells[COLUMNS - 1] = b'z';
            let row = Row::new(place, &cells);
            assert_eq!(Row::read(&row.bytes()), Some(row));
        }
    }
}

#[test]
fn a_byte_more_or_fewer_a_place_the_screen_does_not_have_or_a_cell_that_does_not_print_is_no_row() {
    let row = Row::new(Place::new(3).unwrap(), &all(b'a'));
    let bytes = row.bytes();
    assert_eq!(Row::read(&bytes[..ROW_LEN - 1]), None);
    let mut longer = bytes.to_vec();
    longer.push(b' ');
    assert_eq!(Row::read(&longer), None);
    for (number, wrong) in [(0, b"00"), (25, b"25"), (99, b"99")] {
        let mut other = bytes;
        other[2..4].copy_from_slice(wrong);
        assert_eq!(Row::read(&other), None, "{number}");
        assert!(begins_with_a_place(&other), "{number}");
    }
    // A byte of the code changed: no row, or for a digit the row at another place.
    for at in 0..PLACE_LEN {
        let mut other = bytes;
        other[at] ^= 0x01;
        match Row::read(&other) {
            None => {}
            Some(read) => {
                assert!((2..4).contains(&at), "{at}");
                assert_ne!(read.place(), row.place(), "{at}");
            }
        }
    }
    for byte in every_byte().filter(|byte| !(0x20..0x7F).contains(byte)) {
        let mut other = bytes;
        other[PLACE_LEN + 7] = byte;
        assert_eq!(Row::read(&other), None, "{byte}");
    }
}

#[test]
fn a_place_s_code_begins_a_place_and_the_code_that_clears_does_not() {
    for place in Place::all() {
        assert!(begins_with_a_place(&place.code()));
        assert!(begins_with_a_place(&Row::new(place, &all(b' ')).bytes()));
        assert!(!begins_with_a_place(&place.code()[..PLACE_LEN - 1]));
    }
    assert!(!begins_with_a_place(&CLEAR));
    assert!(!begins_with_a_place(b"\x1b[1;01H"));
    assert!(!begins_with_a_place(b"\x1b[01;02H"));
    assert!(!begins_with_a_place(b"status"));
    assert!(!begins_with_a_place(b""));
}
