//! Bonk's rows: the lower screen as Bonk draws it, from its state. `programs.md`, "A
//! program's screen" and "Bonk"; `records/briefs/139`, decided 4, and `records/briefs/150`,
//! decided 2.
//!
//! Eighteen rows of eighty cells. The first is the line for the score: the left score at
//! column 8, the right at column 71, and between them what the game is at. The next sixteen
//! are the court, in the middle of the eighty columns: a space, a wall, `|`, the court's
//! seventy-six columns, a wall and a space. The paddles, `#`, stand in the court's first
//! and last columns, the screen's third and third last, and the ball in the seventy-four
//! between them, drawn as the line it moves along, `/` or `\`, so its way shows. The last
//! row says the keys.
//!
//! Every cell is a [`Cell`], the screen's own type, which holds a printing byte and nothing
//! else, so a row that does not print cannot be made. Each line of text is laid out when
//! compiled, and the build fails on one that does not fit the screen or does not print.

use super::court::{Across, UpDown, COURT_COLUMNS, COURT_ROWS};
use super::state::Bonk;
use crate::screen::lower::{LowerCells, LOWER_ROWS};
use crate::screen::row::{prints, Cell};
use crate::screen::COLUMNS;

// The lower screen, the screen's rows below the kernel's (`crate::screen::lower`), holds
// the score's line, the court and the keys' line; a court row is a space, a wall, the
// court, a wall and a space.
const _: () = assert!(LOWER_ROWS == 1 + COURT_ROWS + 1);
const _: () = assert!(COLUMNS == 2 + COURT_COLUMNS + 2);

/// The lower screen as Bonk draws it: the lower screen's rows of a cell for every column.
pub type Rows = LowerCells;

/// A wall, on each side of the court.
const WALL: u8 = b'|';

/// A paddle's cell.
const PADDLE: u8 = b'#';

/// The ball, up and right or down and left.
const RISING: u8 = b'/';

/// The ball, up and left or down and right.
const FALLING: u8 = b'\\';

// Each mark prints, and no two are the same, so each shows.
const _: () = assert!(prints(WALL) && prints(PADDLE) && prints(RISING) && prints(FALLING));
const _: () = assert!(WALL != PADDLE && RISING != FALLING && PADDLE != RISING);
const _: () = assert!(WALL != b' ' && PADDLE != b' ' && RISING != b' ' && FALLING != b' ');
const _: () = assert!(PADDLE != FALLING && WALL != RISING && WALL != FALLING);

/// The screen's column of the court's first column, the left paddle's: after a space and
/// the left wall.
const COURT_AT: usize = 2;

/// The screen's column of the left wall: the one before the court.
const LEFT_WALL: usize = COURT_AT - 1;

/// The screen's column of the right wall: the one after the court.
const RIGHT_WALL: usize = COURT_AT + COURT_COLUMNS;

/// The screen's column the left paddle stands in: the court's first.
const LEFT_PADDLE: usize = COURT_AT;

/// The screen's column the right paddle stands in: the court's last.
const RIGHT_PADDLE: usize = RIGHT_WALL - 1;

// The court is in the middle of the screen: as many columns left of its left wall as right
// of its right wall, and the right wall is on the screen.
const _: () = assert!(RIGHT_WALL < COLUMNS && LEFT_WALL == COLUMNS - 1 - RIGHT_WALL);

/// The screen's column of the left score's digit.
const LEFT_DIGIT: usize = 8;

/// The screen's column of the right score's digit: as far from the right edge as the left
/// one is from the left.
const RIGHT_DIGIT: usize = COLUMNS - 1 - LEFT_DIGIT;

/// The left player's name, a space before the left digit.
const LEFT_NAME: &[u8] = b"left";

/// The column the left player's name begins in.
const LEFT_NAME_AT: usize = LEFT_DIGIT - 1 - LEFT_NAME.len();

/// The right player's name, a space after the right digit.
const RIGHT_NAME: &[u8] = b"right";

/// The column the right player's name begins in.
const RIGHT_NAME_AT: usize = RIGHT_DIGIT + 2;

/// What the score's line says between the scores while a game is played.
const PLAYING_TEXT: &[u8] = b"first to 9 wins";

/// What it says there once a game is won.
const OVER_TEXT: &[u8] = b"game over: n for a new game";

/// The keys' line's text, and the column it begins in.
const KEYS_TEXT: &[u8] = b"left: w up, s down        right: o up, l down        n: a new game";

/// The column the keys' text begins in.
const KEYS_AT: usize = 3;

// Every text fits in its place: the names outside the digits, the middle texts between
// them with a space each side, and the keys' text inside the line.
const _: () = assert!(LEFT_NAME.len() < LEFT_DIGIT);
const _: () = assert!(RIGHT_NAME_AT + RIGHT_NAME.len() <= COLUMNS);
const _: () = assert!(LEFT_DIGIT + 1 < middle_at(PLAYING_TEXT));
const _: () = assert!(middle_at(PLAYING_TEXT) + PLAYING_TEXT.len() < RIGHT_DIGIT);
const _: () = assert!(LEFT_DIGIT + 1 < middle_at(OVER_TEXT));
const _: () = assert!(middle_at(OVER_TEXT) + OVER_TEXT.len() < RIGHT_DIGIT);
const _: () = assert!(KEYS_AT + KEYS_TEXT.len() <= COLUMNS);

/// The score's line while a game is played: the scores' digits are laid in after.
const PLAYING: [u8; COLUMNS] = scores_line(PLAYING_TEXT);

/// The score's line once a game is won.
const OVER: [u8; COLUMNS] = scores_line(OVER_TEXT);

/// The keys' line.
const KEYS: [u8; COLUMNS] = laid([b' '; COLUMNS], KEYS_AT, KEYS_TEXT);

/// The column a text in the middle of a line begins in.
const fn middle_at(text: &[u8]) -> usize {
    COLUMNS.saturating_sub(text.len()) / 2
}

/// A score's line with `middle` in its middle and the players' names beside the digits'
/// columns, which hold spaces.
const fn scores_line(middle: &[u8]) -> [u8; COLUMNS] {
    let line = laid([b' '; COLUMNS], LEFT_NAME_AT, LEFT_NAME);
    let line = laid(line, RIGHT_NAME_AT, RIGHT_NAME);
    laid(line, middle_at(middle), middle)
}

/// `line` with `text` laid in from the column `at`: a cell of the text past the line's end
/// would be left out, and the assertions below hold that none is.
const fn laid(line: [u8; COLUMNS], at: usize, text: &[u8]) -> [u8; COLUMNS] {
    let mut line = line;
    let mut cells: &mut [u8] = match line.split_at_mut_checked(at) {
        Some((_, from)) => from,
        None => &mut [],
    };
    let mut text = text;
    while let ([cell, more_cells @ ..], [byte, more_text @ ..]) = (cells, text) {
        *cell = *byte;
        cells = more_cells;
        text = more_text;
    }
    line
}

/// Whether every byte of `line` prints.
const fn all_print(line: &[u8]) -> bool {
    let mut line = line;
    while let [byte, rest @ ..] = line {
        if !prints(*byte) {
            return false;
        }
        line = rest;
    }
    true
}

// Each line prints, and the scores' digits lie where no text does.
const _: () = assert!(all_print(&PLAYING) && all_print(&OVER) && all_print(&KEYS));
const _: () = assert!(PLAYING[LEFT_DIGIT] == b' ' && PLAYING[RIGHT_DIGIT] == b' ');
const _: () = assert!(OVER[LEFT_DIGIT] == b' ' && OVER[RIGHT_DIGIT] == b' ');

impl Bonk {
    /// The lower screen showing this state.
    pub fn rows(&self) -> Rows {
        core::array::from_fn(|row| match row.checked_sub(1) {
            None => self.scores(),
            Some(court) if court < COURT_ROWS => self.court(court),
            Some(_) => KEYS,
        })
        .map(|line| line.map(Cell::of))
    }

    /// The score's line: what the game is at, and the two scores' digits.
    fn scores(&self) -> [u8; COLUMNS] {
        let mut line = if self.won() { OVER } else { PLAYING };
        for (column, cell) in line.iter_mut().enumerate() {
            match column {
                LEFT_DIGIT => *cell = self.left_score.digit(),
                RIGHT_DIGIT => *cell = self.right_score.digit(),
                _ => {}
            }
        }
        line
    }

    /// The court's row `row`, from nought at the top: its walls, the paddles over it and
    /// the ball where it is in it, and a space each side.
    fn court(&self, row: usize) -> [u8; COLUMNS] {
        let ball = (
            self.row.get(),
            self.column.court_column().saturating_add(COURT_AT),
        );
        core::array::from_fn(|column| {
            if column == LEFT_WALL || column == RIGHT_WALL {
                WALL
            } else if (row, column) == ball {
                self.ball_mark()
            } else if (column == LEFT_PADDLE && self.left.covers(row))
                || (column == RIGHT_PADDLE && self.right.covers(row))
            {
                PADDLE
            } else {
                b' '
            }
        })
    }

    /// The ball drawn as the line it moves along.
    fn ball_mark(&self) -> u8 {
        match (self.across, self.updown) {
            (Across::Right, UpDown::Up) | (Across::Left, UpDown::Down) => RISING,
            (Across::Left, UpDown::Up) | (Across::Right, UpDown::Down) => FALLING,
        }
    }
}
