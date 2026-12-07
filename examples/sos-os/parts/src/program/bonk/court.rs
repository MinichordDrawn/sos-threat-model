//! Bonk's court, and each field of its state as a type that holds only what the court
//! has. `programs.md`, "Bonk": a court of seventy-six columns and sixteen rows, two
//! paddles of three cells, a game to nine; `records/briefs/139`, decided 2, and
//! `records/briefs/150`, decided 1 and 3.
//!
//! Each number of the state is a type of its own that holds a number below its count, and
//! nothing else: a paddle's top row, the ball's row, the ball's column and a score. Each
//! is made from a stored byte by one function, `of`, which brings any byte inside by its
//! remainder, so no byte is refused and none is out of the court. A way is one of two, by a
//! type with two values, read from a byte's lowest bit. So a paddle outside the court, a
//! ball in a wall or a score of ten cannot be written, and nothing that moves them needs a
//! check that they are still inside.
//!
//! The paddles stand in the court's first and last columns, against the walls; the ball
//! moves in the seventy-four columns between them, so it is never on a paddle or behind one.

use core::cmp::Ordering;
use core::num::NonZeroUsize;

/// How many rows the court has.
pub const COURT_ROWS: usize = 16;

/// How many columns the court has: the paddles' two and the ball's seventy-four between them.
pub const COURT_COLUMNS: usize = 76;

/// How many rows a paddle covers.
pub const PADDLE_LEN: usize = 3;

/// The score that wins a game.
pub const WIN: usize = 9;

/// How many rows a paddle's top can be in: as many as leave the paddle whole in the court.
const PADDLE_PLACES: usize = COURT_ROWS - PADDLE_LEN + 1;

/// How many of a paddle's rows are above its middle row, and as many are below it.
const ABOVE_MIDDLE: usize = PADDLE_LEN / 2;

// A paddle has one middle row, which a ball met in keeps its way, and as many rows above it
// as below: so no row of a paddle is both or neither.
const _: () = assert!(PADDLE_LEN % 2 == 1);

/// How many columns the ball can be in: every column of the court but the paddles' two.
const BALL_COLUMNS: usize = COURT_COLUMNS - 2;

/// How many scores there are: from none to [`WIN`].
const SCORES: usize = WIN + 1;

// Each count is above nought, so a remainder by it is defined, and at most 256, so each
// number below it is stored in one byte as itself.
const _: () = assert!(PADDLE_PLACES > 0 && PADDLE_PLACES <= 256);
const _: () = assert!(COURT_ROWS > 0 && COURT_ROWS <= 256);
const _: () = assert!(BALL_COLUMNS > 0 && BALL_COLUMNS <= 256);
const _: () = assert!(SCORES > 0 && SCORES <= 256);
// A serve begins in the middle of the court, with room to move every way from it.
const _: () = assert!(COURT_ROWS >= 4 && BALL_COLUMNS >= 4);
// A crossing, from beside one paddle to beside the other, is a period for each ball
// column but one; the ball's row goes from wall to wall in a period for each court row but
// one. Were a crossing a whole number of those, a ball would come back to a paddle in the
// row and the way it left it, and each paddle would meet the ball in one row for ever: so
// the court was at seventy-eight columns, seventy-five periods a crossing against fifteen
// rows. Not a whole number, the rows of a paddle's meetings walk the court. This holds only
// that they walk: how many rows they walk is held by the rally's test.
const _: () = assert!(!(BALL_COLUMNS - 1).is_multiple_of(COURT_ROWS - 1));

/// [`PADDLE_PLACES`] as a count above nought, which a remainder by is defined for.
const PADDLE_COUNT: NonZeroUsize = count(PADDLE_PLACES);

/// [`COURT_ROWS`] as a count above nought.
const ROW_COUNT: NonZeroUsize = count(COURT_ROWS);

/// [`BALL_COLUMNS`] as a count above nought.
const COLUMN_COUNT: NonZeroUsize = count(BALL_COLUMNS);

/// [`SCORES`] as a count above nought.
const SCORE_COUNT: NonZeroUsize = count(SCORES);

// Each is its count: none was lifted to one.
const _: () = assert!(PADDLE_COUNT.get() == PADDLE_PLACES && ROW_COUNT.get() == COURT_ROWS);
const _: () = assert!(COLUMN_COUNT.get() == BALL_COLUMNS && SCORE_COUNT.get() == SCORES);

/// `count` as a count above nought, for the constants above, made when compiled. Below one
/// it would be one, which the assertions above never let compile.
const fn count(count: usize) -> NonZeroUsize {
    NonZeroUsize::MIN.saturating_add(count.saturating_sub(1))
}

/// The number `byte` says, brought inside a run of `count` numbers from nought: its
/// remainder by the count. A remainder by a count above nought is defined for every byte.
fn inside(byte: u8, count: NonZeroUsize) -> usize {
    usize::from(byte) % count
}

/// The byte a number below 256 is stored as: its lowest, which is the number itself.
fn stored(number: usize) -> u8 {
    let [low, ..] = number.to_le_bytes();
    low
}

/// A paddle: the row of its top cell, so that all [`PADDLE_LEN`] of its rows are in the
/// court.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paddle(usize);

impl Paddle {
    /// Where a paddle stands at the start of a game: as near the middle as its length lets.
    pub const MIDDLE: Paddle = Paddle((COURT_ROWS - PADDLE_LEN) / 2);

    /// The paddle `byte` says, brought inside the court.
    pub fn of(byte: u8) -> Paddle {
        Paddle(inside(byte, PADDLE_COUNT))
    }

    /// The byte it is stored as.
    pub fn byte(self) -> u8 {
        stored(self.0)
    }

    /// The row of its top cell, from nought at the top of the court.
    pub const fn top(self) -> usize {
        self.0
    }

    /// Whether it covers the court's row `row`.
    pub fn covers(self, row: usize) -> bool {
        row.checked_sub(self.0)
            .is_some_and(|below| below < PADDLE_LEN)
    }

    /// The way up or down a ball met beside it in `row`, moving `way`, leaves it: up from
    /// above its middle row, down from below it, and the way it had from the middle row. A
    /// ball met corner to corner is above or below, as its row is. `records/briefs/150`,
    /// decided 3.
    pub fn sends(self, row: BallRow, way: UpDown) -> UpDown {
        match row.get().cmp(&self.0.saturating_add(ABOVE_MIDDLE)) {
            Ordering::Less => UpDown::Up,
            Ordering::Greater => UpDown::Down,
            Ordering::Equal => way,
        }
    }

    /// The paddle one row up, or this one where it is at the top wall.
    pub fn up(self) -> Paddle {
        self.0.checked_sub(1).map_or(self, Paddle)
    }

    /// The paddle one row down, or this one where it is at the bottom wall.
    pub fn down(self) -> Paddle {
        self.0
            .checked_add(1)
            .filter(|top| *top < PADDLE_PLACES)
            .map_or(self, Paddle)
    }
}

/// The ball's way across: towards the left paddle or the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Across {
    /// Towards the left paddle.
    Left,
    /// Towards the right paddle.
    Right,
}

impl Across {
    /// The way `byte` says: left where its lowest bit is nought, right where it is one.
    pub fn of(byte: u8) -> Across {
        if byte & 1 == 0 {
            Across::Left
        } else {
            Across::Right
        }
    }

    /// The byte it is stored as: nought for left, one for right.
    pub fn byte(self) -> u8 {
        match self {
            Across::Left => 0,
            Across::Right => 1,
        }
    }

    /// The other way.
    pub fn turned(self) -> Across {
        match self {
            Across::Left => Across::Right,
            Across::Right => Across::Left,
        }
    }
}

/// The ball's way up or down the court.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpDown {
    /// Towards the top row.
    Up,
    /// Towards the bottom row.
    Down,
}

impl UpDown {
    /// The way `byte` says: up where its lowest bit is nought, down where it is one.
    pub fn of(byte: u8) -> UpDown {
        if byte & 1 == 0 {
            UpDown::Up
        } else {
            UpDown::Down
        }
    }

    /// The byte it is stored as: nought for up, one for down.
    pub fn byte(self) -> u8 {
        match self {
            UpDown::Up => 0,
            UpDown::Down => 1,
        }
    }

    /// The other way.
    pub fn turned(self) -> UpDown {
        match self {
            UpDown::Up => UpDown::Down,
            UpDown::Down => UpDown::Up,
        }
    }
}

/// The ball's row in the court, from nought at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallRow(usize);

impl BallRow {
    /// The row a serve up begins in: the lower of the two middle rows, so that it is as far
    /// from the top as a serve down is from the bottom.
    pub const SERVE_UP: BallRow = BallRow(COURT_ROWS / 2);

    /// The row a serve down begins in: the upper of the two middle rows.
    pub const SERVE_DOWN: BallRow = BallRow(COURT_ROWS / 2 - 1);

    /// The row `byte` says, brought inside the court.
    pub fn of(byte: u8) -> BallRow {
        BallRow(inside(byte, ROW_COUNT))
    }

    /// The byte it is stored as.
    pub fn byte(self) -> u8 {
        stored(self.0)
    }

    /// The row, from nought at the top of the court.
    pub const fn get(self) -> usize {
        self.0
    }

    /// The row one along `way`, or nothing where this is the row at that wall.
    fn ahead(self, way: UpDown) -> Option<BallRow> {
        match way {
            UpDown::Up => self.0.checked_sub(1),
            UpDown::Down => self.0.checked_add(1).filter(|row| *row < COURT_ROWS),
        }
        .map(BallRow)
    }

    /// The row the ball moves to along `way`, and its way after: at the top or the bottom
    /// row, moving to that wall, it turns and moves one row back. A court of one row would
    /// keep it where it is; the assertions above give the court more.
    pub fn moved(self, way: UpDown) -> (BallRow, UpDown) {
        let turned = way.turned();
        self.ahead(way)
            .map(|row| (row, way))
            .or_else(|| self.ahead(turned).map(|row| (row, turned)))
            .unwrap_or((self, way))
    }
}

/// The ball's column, one of the seventy-four between the paddles' two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallColumn(usize);

impl BallColumn {
    /// The column a serve towards the left begins in: the right of the court's two middle
    /// columns, so it is as far from the left paddle as a serve to the right is from the
    /// right paddle.
    pub const SERVE_LEFT: BallColumn = BallColumn(BALL_COLUMNS / 2);

    /// The column a serve towards the right begins in: the left of the two middle columns.
    pub const SERVE_RIGHT: BallColumn = BallColumn(BALL_COLUMNS / 2 - 1);

    /// The column `byte` says, brought inside the columns between the paddles.
    pub fn of(byte: u8) -> BallColumn {
        BallColumn(inside(byte, COLUMN_COUNT))
    }

    /// The byte it is stored as: the column less one, since the left paddle's is the first.
    pub fn byte(self) -> u8 {
        stored(self.0)
    }

    /// The column of the court, from nought at the left paddle's: one to seventy-four.
    pub fn court_column(self) -> usize {
        self.0.saturating_add(1)
    }

    /// The column one along `way`, or nothing where this one is beside the paddle at that
    /// end: the ball would go past it.
    pub fn ahead(self, way: Across) -> Option<BallColumn> {
        match way {
            Across::Left => self.0.checked_sub(1),
            Across::Right => self
                .0
                .checked_add(1)
                .filter(|column| *column < BALL_COLUMNS),
        }
        .map(BallColumn)
    }
}

/// One player's score: from none to [`WIN`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score(usize);

impl Score {
    /// No points.
    pub const NONE: Score = Score(0);

    /// The score `byte` says, brought inside nought to nine.
    pub fn of(byte: u8) -> Score {
        Score(inside(byte, SCORE_COUNT))
    }

    /// The byte it is stored as.
    pub fn byte(self) -> u8 {
        stored(self.0)
    }

    /// How many points it is.
    pub const fn get(self) -> usize {
        self.0
    }

    /// Whether it has won the game.
    pub const fn won(self) -> bool {
        self.0 == WIN
    }

    /// The score with one point more, or this one where it has won: never above [`WIN`].
    pub fn added(self) -> Score {
        self.0
            .checked_add(1)
            .filter(|points| *points <= WIN)
            .map_or(self, Score)
    }

    /// The byte that shows it on the screen: its digit.
    pub fn digit(self) -> u8 {
        b'0'.saturating_add(stored(self.0))
    }
}
