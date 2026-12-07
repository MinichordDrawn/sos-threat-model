//! What the machine sent, cut into rows. `records/briefs/100`, decided 8: the tool reads
//! rows, cut at the code that begins one; a row is its code for a place of the screen and
//! then exactly its count of cells, so a byte more or less is a difference, and so is a
//! place the screen does not have. `edge.md`, "The device, and its hart": boot's last line
//! ends with the terminal's code that clears it, which ends with the code that hides the
//! cursor (`records/briefs/122`, decided 1), and once boot is over a kernel sends rows
//! and nothing else. So what comes before the first row's code is boot's only to the end of
//! that code, [`boot`], and every byte after it is a row or is said (`records/briefs/106`,
//! item 1). A boot that ends with the clearing but not the hiding sent no clear code.
//!
//! The bytes are cut at every code that places a row, of any two digits, whether or not
//! the screen has that row: `parts`' `begins_with_a_place`. Each piece runs from one code to
//! the next, or to the end of what was heard, and is read by `parts`' `Row::read`, which
//! takes exactly a row's bytes, a place the screen has, and cells that print. Nothing is
//! trimmed: a piece is a row or it is bytes that are no row, which the run says whole.
//!
//! One piece that is no row may come, and only last: the leaving, which a send that asks
//! the end sends after its rows (`records/briefs/115`, decided 3). The kernel hands the
//! firmware `parts`' leaving, a place's code, the code that shows the cursor
//! (`records/briefs/122`, decided 1), and then a carriage return and a newline; the
//! firmware sends a carriage return before every newline it is handed
//! (`records/briefs/93-handback.md`, try 4), so what is heard is [`leaving`]: the place's
//! code, the showing, two carriage returns and the newline. The showing names no row, so
//! nothing cuts the leaving in two. A piece that is exactly that is [`Piece::Leaving`];
//! where it may come is the run's to say.

use sos_parts::screen::row::{begins_with_a_place, Row};
use sos_parts::screen::{CLEAR, LEAVING};

/// What the firmware sends of `bytes` it is handed: each newline after a carriage return of
/// its own, every other byte as it is (`records/briefs/93-handback.md`, try 4). Said once
/// here, for the one thing sent that holds a newline, the leaving.
pub fn as_the_firmware_sends(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .flat_map(|byte| match byte {
            b'\n' => vec![b'\r', b'\n'],
            other => vec![*other],
        })
        .collect()
}

/// The leaving as it is heard: `parts`' leaving as the firmware sends it.
pub fn leaving() -> Vec<u8> {
    as_the_firmware_sends(&LEAVING)
}

/// `before`, what came before the first row's code, cut at the end of boot's clear code, the
/// first: boot's bytes, to that code's end, and what follows it, which no boot sends; or
/// `None` where it holds no clear code.
pub fn boot(before: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = before
        .windows(CLEAR.len())
        .position(|window| window == CLEAR)?;
    Some(before.split_at(at.checked_add(CLEAR.len())?))
}

/// One piece of what was heard, from one row's code to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Exactly a row.
    Row(Row),
    /// Exactly the leaving, as it is heard.
    Leaving,
    /// Bytes that are no row: a byte more or fewer, a place the screen does not have, or a
    /// cell that does not print.
    Not(Vec<u8>),
}

/// `bytes` cut at every code that begins a row: what comes before the first, and each
/// piece from one code to the next or to the end.
pub fn cut(bytes: &[u8]) -> (&[u8], Vec<&[u8]>) {
    let starts: Vec<usize> = (0..bytes.len())
        .filter(|at| bytes.get(*at..).is_some_and(begins_with_a_place))
        .collect();
    let Some(first) = starts.first() else {
        return (bytes, Vec::new());
    };
    let ends = starts.iter().skip(1).copied().chain([bytes.len()]);
    let pieces = starts
        .iter()
        .zip(ends)
        .filter_map(|(from, to)| bytes.get(*from..to))
        .collect();
    (bytes.get(..*first).unwrap_or_default(), pieces)
}

/// Each piece of `bytes` read as a row, or as the leaving, or kept as bytes that are no row,
/// with what comes before the first row's code.
pub fn pieces(bytes: &[u8]) -> (Vec<u8>, Vec<Piece>) {
    let (before, pieces) = cut(bytes);
    let leaving = leaving();
    let read = pieces
        .into_iter()
        .map(|piece| match Row::read(piece) {
            Some(row) => Piece::Row(row),
            None if piece == leaving.as_slice() => Piece::Leaving,
            None => Piece::Not(piece.to_vec()),
        })
        .collect();
    (before.to_vec(), read)
}

/// Bytes of `piece` as they were heard.
pub fn bytes_of(piece: &Piece) -> Vec<u8> {
    match piece {
        Piece::Row(row) => row.bytes().to_vec(),
        Piece::Leaving => leaving(),
        Piece::Not(bytes) => bytes.clone(),
    }
}

/// Bytes as text: each printing byte as itself, and every other as `\xNN`, so nothing that
/// was sent is hidden.
pub fn shown(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if (0x20..0x7F).contains(byte) && *byte != b'\\' {
                char::from(*byte).to_string()
            } else {
                format!("\\x{byte:02x}")
            }
        })
        .collect()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::screen::row::Place;
    use sos_parts::screen::{CLEAR, COLUMNS, ROW_LEN};

    /// A row at `place` of cells all `byte`.
    fn row(place: usize, byte: u8) -> Row {
        Row::new(Place::new(place).unwrap(), &[byte; COLUMNS])
    }

    #[test]
    fn what_is_heard_is_cut_at_each_row_s_code_and_what_comes_before_the_first_is_boot_s() {
        let mut bytes = b"boot\r\nlast".to_vec();
        bytes.extend_from_slice(&CLEAR);
        let rows = [row(0, b'a'), row(1, b'b'), row(4, b'c')];
        for one in &rows {
            bytes.extend_from_slice(&one.bytes());
        }
        let (before, read) = pieces(&bytes);
        let mut boot = b"boot\r\nlast".to_vec();
        boot.extend_from_slice(&CLEAR);
        assert_eq!(before, boot);
        assert_eq!(read, rows.map(Piece::Row));
        let (before, read) = pieces(b"no row at all");
        assert_eq!(
            (before.as_slice(), read),
            (&b"no row at all"[..], Vec::new())
        );
    }

    #[test]
    fn a_byte_more_or_fewer_or_a_place_the_screen_does_not_have_is_no_row_and_is_kept_whole() {
        let one = row(2, b'x').bytes();
        // A byte more: the line a hart prints, after a row.
        let mut more = one.to_vec();
        more.extend_from_slice(b"stopping\r\n");
        let next = row(3, b'y').bytes();
        more.extend_from_slice(&next);
        let (_, read) = pieces(&more);
        assert_eq!(
            read,
            [
                Piece::Not([one.as_slice(), b"stopping\r\n"].concat()),
                Piece::Row(row(3, b'y'))
            ]
        );
        // A byte fewer.
        let (_, read) = pieces(&one[..ROW_LEN - 1]);
        assert_eq!(read, [Piece::Not(one[..ROW_LEN - 1].to_vec())]);
        // A place the screen does not have is cut at, and is no row.
        let mut far = one;
        far[2..4].copy_from_slice(b"25");
        let (_, read) = pieces(&far);
        assert_eq!(read, [Piece::Not(far.to_vec())]);
        // A space at a row's end is a cell: nothing is trimmed.
        let spaces = row(0, b' ').bytes();
        let (_, read) = pieces(&spaces[..ROW_LEN - 1]);
        assert_eq!(read, [Piece::Not(spaces[..ROW_LEN - 1].to_vec())]);
    }

    #[test]
    fn boot_s_bytes_end_with_its_clear_code_and_what_follows_is_kept_apart() {
        let mut bytes = b"boot\r\nlast".to_vec();
        bytes.extend_from_slice(&CLEAR);
        let (boot_s, after) = boot(&bytes).unwrap();
        assert_eq!((boot_s, after), (bytes.as_slice(), &b""[..]));
        bytes.extend_from_slice(b"H0 begins\r\n");
        let (boot_s, after) = boot(&bytes).unwrap();
        assert_eq!(boot_s.len(), 10 + CLEAR.len());
        assert_eq!(after, b"H0 begins\r\n");
        assert_eq!(boot(b"no clear code\r\n"), None);
    }

    /// `records/briefs/122`, decided 1: boot's clear code ends with the code that hides the
    /// cursor, so a boot whose last line ends with the clearing and the going to the first
    /// cell alone, with no hiding, sent no clear code.
    #[test]
    fn boot_s_end_is_the_clear_code_with_the_hiding_and_not_without_it() {
        let (boot_s, after) = boot(b"last\x1b[2J\x1b[H\x1b[?25l").unwrap();
        assert_eq!(
            (boot_s, after),
            (&b"last\x1b[2J\x1b[H\x1b[?25l"[..], &b""[..])
        );
        assert_eq!(boot(b"last\x1b[2J\x1b[H"), None);
    }

    /// `records/briefs/115`, decided 3: the leaving is heard as the firmware sends it, a
    /// carriage return before its newline, and is a piece of its own after the rows; the
    /// leaving as the kernel hands it, or one byte more or fewer, is no leaving.
    #[test]
    fn the_leaving_is_heard_with_the_firmware_s_carriage_return_and_is_a_piece_of_its_own() {
        assert_eq!(leaving(), b"\x1b[24;01H\x1b[?25h\r\r\n");
        let mut bytes = row(4, b'v').bytes().to_vec();
        bytes.extend_from_slice(&leaving());
        let (_, read) = pieces(&bytes);
        assert_eq!(read, [Piece::Row(row(4, b'v')), Piece::Leaving]);
        let (_, read) = pieces(&LEAVING);
        assert_eq!(read, [Piece::Not(LEAVING.to_vec())]);
        let mut more = leaving();
        more.push(b'x');
        let (_, read) = pieces(&more);
        assert_eq!(read, [Piece::Not(more.clone())]);
        assert_eq!(bytes_of(&Piece::Leaving), leaving());
    }

    #[test]
    fn bytes_are_shown_with_every_byte_that_does_not_print_as_its_number() {
        assert_eq!(
            shown(b"a\x1b[01;01H b\r\n\\"),
            "a\\x1b[01;01H b\\x0d\\x0a\\x5c"
        );
    }

    /// A printing byte is one from the space, 0x20, to the tilde, 0x7E: the byte either side
    /// of each end is shown by its number (`records/briefs/111-handback.md`, break 2).
    #[test]
    fn a_printing_byte_runs_from_the_space_to_the_tilde_and_no_further() {
        assert_eq!(shown(&[0x1F, 0x20, 0x7E, 0x7F]), "\\x1f ~\\x7f");
        assert_eq!(shown(&[0x00, 0x80, 0xFF]), "\\x00\\x80\\xff");
    }
}
