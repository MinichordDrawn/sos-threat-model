//! The value's rows: the rows of the value of a round that the send sends after the
//! status's rows, worked out from the bytes of a side's slots for the round. `edge.md`, "The
//! send": a row is worked out whole, a number is shown at a fixed width; `records/briefs/121`,
//! decided 1: the value has two rows, at the two places below the status's, each a total
//! function of the part's value. What each row shows, and where, is `parts`' screen's
//! (`screen::value`); here the bytes are decoded as the kernel's part, and its rows made at
//! their places by `parts`' `screen::shown::value`. The send keeps each side's decoded value,
//! not its bytes, so that what a piece did stays small enough to be a plain value with the
//! part grown by what is shown (`records/briefs/138`, part 5 of the hand-back).

use sos_parts::kernel_part::{KernelPart, KERNEL_PART_LEN};
use sos_parts::screen::row::Row;
use sos_parts::screen::shown;
use sos_parts::screen::value::VALUE_ROWS;
use sos_parts::tables::{KERNEL_PART, PARTS};
use sos_types::Part;

/// The kernel's part's value in `slots`, the bytes of a side's slot for the round of each
/// part in table order, by the part's own decoding; or `None` where its bytes are not a
/// value. The send decodes each side's copying-out by this once, as it copies it out, and
/// keeps the two values, each side's of its own bytes: what the value's rows and the end are
/// worked out of (`send::spent`'s `Twice`).
pub(crate) fn kernel_value(slots: &[&[u8]; PARTS]) -> Option<KernelPart> {
    let bytes = slots.get(KERNEL_PART.index())?;
    <KernelPart as Part<KERNEL_PART_LEN>>::decode(<&[u8; KERNEL_PART_LEN]>::try_from(*bytes).ok()?)
}

/// The value's rows of `value`, a side's decoded value, or `None` where its bytes were not a
/// value, each row at its place. The same value gives the same rows every time. The crate's
/// alone: the send makes the rows of each side's copying-out with a permit spent, so the
/// value's rows it hands out to be sent come only of a permit spent (`records/briefs/125`,
/// item 3). The rows themselves are any crate's to make of a decoded value, by `parts`'
/// `screen::shown::value`, which this calls.
pub(crate) fn rows_of_value(value: Option<&KernelPart>) -> Option<[Row; VALUE_ROWS]> {
    value.map(shown::value)
}

/// The value's rows of `slots`, the bytes of a side's slot for the round of each part in
/// table order: [`rows_of_value`] of [`kernel_value`], for the tests, which hold the rows of
/// bytes.
#[cfg(test)]
pub(crate) fn value_rows(slots: &[&[u8]; PARTS]) -> Option<[Row; VALUE_ROWS]> {
    rows_of_value(kernel_value(slots).as_ref())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;
    use sos_parts::counter::Counter;
    use sos_parts::input::{Input, END_KEY};
    use sos_parts::screen::shown::VALUE;
    use sos_types::PATTERN;

    fn rows(value: u64) -> Option<[Row; VALUE_ROWS]> {
        value_rows(&[&KernelPart::untyped(Counter::new(value)).encode()])
    }

    /// A row's cells as text.
    fn text(row: &Row) -> String {
        row.cells()
            .iter()
            .map(|cell| char::from(cell.get()))
            .collect()
    }

    #[test]
    fn the_value_s_first_row_is_the_counter_at_twenty_digits_at_the_first_value_place() {
        for (value, digits) in [
            (0, "00000000000000000000"),
            (17, "00000000000000000017"),
            (u64::MAX, "18446744073709551615"),
        ] {
            let rows = rows(value).unwrap();
            assert_eq!(rows[0].place(), VALUE[0]);
            assert_eq!(
                text(&rows[0]),
                format!("{:<80}", format!("value: counter {digits}"))
            );
            let bytes: Vec<u8> = rows[0].bytes().to_vec();
            assert_eq!(&bytes[..8], b"\x1b[05;01H");
            assert_eq!(bytes.len(), 88);
        }
    }

    /// `records/briefs/121`, decided 1: the second row shows the count typed, the last
    /// bytes typed with a dot for each that does not print, and the end, at the second
    /// value place, the row below the first.
    #[test]
    fn the_value_s_second_row_shows_what_was_typed_at_the_second_value_place() {
        let typed = KernelPart::untyped(Counter::new(16))
            .next(&Input::of(b"a\x04b").unwrap())
            .unwrap();
        let rows = value_rows(&[&typed.encode()]).unwrap();
        assert_eq!(rows[0], self::rows(17).unwrap()[0]);
        assert_eq!(rows[1].place(), VALUE[1]);
        assert_eq!(&rows[1].bytes()[..8], b"\x1b[06;01H");
        let want = format!(
            "value: typed 00000000000000000003 last {}a.b end yes",
            ".".repeat(29)
        );
        assert_eq!(text(&rows[1]), format!("{want:<80}"));
        assert_eq!(END_KEY, 0x04);
    }

    #[test]
    fn bytes_that_are_not_a_value_have_no_rows() {
        let mut bytes = KernelPart::untyped(Counter::new(5)).encode();
        bytes[3] ^= 0x10;
        assert_eq!(value_rows(&[&bytes]), None);
        assert_eq!(value_rows(&[&[PATTERN; KERNEL_PART_LEN]]), None);
        assert_eq!(value_rows(&[&[0; KERNEL_PART_LEN - 1]]), None);
    }
}
