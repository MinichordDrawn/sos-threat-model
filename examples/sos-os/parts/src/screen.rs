//! The screen, as data: how many columns and rows it has, the terminal's code that places a
//! row, its codes that hide and show the cursor, its code that clears the screen, which ends
//! with the hiding, and the leaving, what is sent last before the run ends, which holds the
//! showing (`records/briefs/122`, decided 1). Each is said once, here. `edge.md`, "Output":
//! the screen is a fixed grid of rows and columns; a row is sent as its place, by the terminal's code for a row and the first
//! column with each number at two digits, and then its cells; boot's last line ends with
//! the code that clears the screen. `records/briefs/115`, decided 3: where the end is
//! asked, the leaving follows the rows, so the terminal is left below the screen.
//!
//! - [`row`]: a place on the screen, a cell, and a row of cells at its place, a value whose
//!   bytes one total function makes.
//! - [`shown`]: where the send's rows lie: the status's from the first row down, and the
//!   value's two rows below them; and which of the value's rows a send sends, by the scan.
//! - [`value`]: what the value's rows show of the kernel's part, and where each field lies,
//!   as data said once (`records/briefs/121`, decided 1).
//!
//! What the codes do is the terminal's, which nothing here watches (`edge.md`, "What
//! nothing watches here"). They reach the host byte for byte (`records/briefs/93-handback.md`,
//! try 5).

pub mod lower;
pub mod row;
pub mod shown;
pub mod value;

/// How many columns the screen has: every row has a cell in each.
pub const COLUMNS: usize = 80;

/// How many rows the screen has.
pub const ROWS: usize = 24;

/// The escape byte, with which every code of the terminal begins.
pub const ESCAPE: u8 = 0x1B;

/// What comes before a row's number in the code that places it: the escape byte and `[`.
pub const PLACE_BEFORE: [u8; 2] = [ESCAPE, b'['];

/// How many digits a row's number has in the code that places it. The first row is `01`.
pub const PLACE_DIGITS: usize = 2;

/// What comes after a row's number in the code that places it: `;`, the column, which is
/// always the first, `01`, and `H`.
pub const PLACE_AFTER: [u8; 4] = *b";01H";

/// How many bytes the code that places a row is.
pub const PLACE_LEN: usize = PLACE_BEFORE.len() + PLACE_DIGITS + PLACE_AFTER.len();

/// How many bytes every row is: the code that places it, then a cell for every column.
pub const ROW_LEN: usize = PLACE_LEN + COLUMNS;

/// The terminal's code that hides the cursor, `ESC [ ? 2 5 l`: the end of the code that
/// clears the screen, so a person watching a run does not see the cursor cross the screen
/// as each row is drawn (`records/briefs/122`, decided 1). It names no row.
pub const HIDE: [u8; 6] = [ESCAPE, b'[', b'?', b'2', b'5', b'l'];

/// The terminal's code that shows the cursor again, `ESC [ ? 2 5 h`: in the leaving, after
/// the last row's place and before the next line (`records/briefs/122`, decided 1). It
/// names no row.
pub const SHOW: [u8; 6] = [ESCAPE, b'[', b'?', b'2', b'5', b'h'];

/// The code that clears the screen, `ESC [ 2 J`, and then goes to its first cell, `ESC [
/// H`: the clear code's first part, before [`HIDE`]. Its going to the first cell names no
/// row, so the code is never read as a row's.
const CLEAR_AND_HOME: [u8; 7] = [ESCAPE, b'[', b'2', b'J', ESCAPE, b'[', b'H'];

/// How many bytes the clear code is: the clearing and the going to the first cell, then
/// [`HIDE`].
pub const CLEAR_LEN: usize = CLEAR_AND_HOME.len() + HIDE.len();

/// The code that clears the screen, `ESC [ 2 J`, goes to its first cell, `ESC [ H`, and
/// hides the cursor, [`HIDE`]: what boot's last line ends with. No part of it names a row,
/// so it is never read as a row's. A run that does not end by the end key sends no
/// [`SHOW`], and leaves the terminal's cursor hidden, which is the terminal's.
pub const CLEAR: [u8; CLEAR_LEN] = {
    // Laid out by name, so a part of another length does not compile.
    let [e, open, two, j, e_home, open_home, h] = CLEAR_AND_HOME;
    let [e_hide, open_hide, mark, tens, ones, low] = HIDE;
    [
        e, open, two, j, e_home, open_home, h, e_hide, open_hide, mark, tens, ones, low,
    ]
};

/// What takes the terminal to the start of the line below where it is: a carriage return,
/// to the first column, and a newline, a line down. Both are said, so no firmware or
/// terminal is trusted to add the first.
pub const NEXT_LINE: [u8; 2] = *b"\r\n";

/// How many bytes the leaving is: a row's place's code, then [`SHOW`], then
/// [`NEXT_LINE`].
pub const LEAVING_LEN: usize = PLACE_LEN + SHOW.len() + NEXT_LINE.len();

/// The leaving: what H0 sends after the rows of the send that asks the end, before it asks
/// the firmware to shut the machine down (`records/briefs/115`, decided 3). It is the
/// terminal's code for the first column of the screen's last row, which places a row there,
/// then [`SHOW`], which shows the cursor the clear code hid (`records/briefs/122`, decided
/// 1), and then [`NEXT_LINE`], so what is shown after the run, a shell's prompt, lands
/// below the screen and not at the end of the last row sent. It is the one thing a kernel
/// sends that is no row: it is a place's code with no cells after it.
pub const LEAVING: [u8; LEAVING_LEN] = {
    // The place's eight bytes, the showing's six, then the two of the next line: laid out
    // by name, so a code or a next line of another length does not compile.
    let [e, open, tens, ones, semicolon, zero, one, h] = row::Place::LAST.code();
    let [e_show, open_show, mark, two, five, high] = SHOW;
    let [carriage_return, newline] = NEXT_LINE;
    [
        e,
        open,
        tens,
        ones,
        semicolon,
        zero,
        one,
        h,
        e_show,
        open_show,
        mark,
        two,
        five,
        high,
        carriage_return,
        newline,
    ]
};

// Every row's number fits its two digits.
const _: () = assert!(ROWS < 100, "a row's number does not fit two digits");

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_is_eighty_columns_and_twenty_four_rows() {
        assert_eq!((COLUMNS, ROWS), (80, 24));
    }

    #[test]
    fn a_row_is_its_eight_byte_code_and_a_cell_for_every_column() {
        assert_eq!(PLACE_LEN, 8);
        assert_eq!(ROW_LEN, 88);
    }

    /// `records/briefs/122`, decided 1: the code that clears the screen and goes to its first
    /// cell ends with the code that hides the cursor.
    #[test]
    fn the_code_that_clears_is_escape_bracket_2_j_escape_bracket_h_then_the_hiding() {
        assert_eq!(&CLEAR, b"\x1b[2J\x1b[H\x1b[?25l");
    }

    /// `records/briefs/115`, decided 3, and `122`, decided 1: the leaving is the code that
    /// places a row at the screen's last row, its first column, then the code that shows the
    /// cursor, and then a carriage return and a newline, which take the terminal to the
    /// start of the line below the screen.
    #[test]
    fn the_leaving_is_the_last_row_s_code_the_showing_then_a_carriage_return_and_a_newline() {
        assert_eq!(&LEAVING, b"\x1b[24;01H\x1b[?25h\r\n");
        let last = row::Place::new(ROWS - 1).unwrap();
        assert_eq!(LEAVING[..PLACE_LEN], last.code());
    }

    /// `records/briefs/122`, decided 1: the code that hides the cursor is `ESC [ ? 2 5 l`
    /// and the one that shows it `ESC [ ? 2 5 h`; the clear code ends with the first, and
    /// the leaving holds the second between the last row's place and the next line.
    #[test]
    fn the_cursor_is_hidden_by_the_clear_code_s_end_and_shown_by_the_leaving() {
        assert_eq!(&HIDE, b"\x1b[?25l");
        assert_eq!(&SHOW, b"\x1b[?25h");
        assert!(CLEAR.ends_with(&HIDE));
        assert_eq!(LEAVING[PLACE_LEN..LEAVING_LEN - NEXT_LINE.len()], SHOW);
        assert!(LEAVING.ends_with(&NEXT_LINE));
    }

    /// `records/briefs/122`, decided 3: as the clear code's going to the first cell names no
    /// row, neither does the code that hides the cursor or the one that shows it.
    #[test]
    fn neither_code_of_the_cursor_names_a_row() {
        for code in [HIDE, SHOW] {
            assert!(!row::begins_with_a_place(&code));
            assert_eq!(row::Row::read(&code), None);
        }
        assert!(!row::begins_with_a_place(&CLEAR));
        assert!(!row::begins_with_a_place(&LEAVING[PLACE_LEN..]));
    }

    /// The leaving begins as a row does, where the tool beside the machine cuts what it
    /// heard, and is no row: it is the one thing a kernel sends that is not a row.
    #[test]
    fn the_leaving_begins_with_a_place_s_code_and_is_no_row() {
        assert!(row::begins_with_a_place(&LEAVING));
        assert_eq!(row::Row::read(&LEAVING), None);
    }
}
