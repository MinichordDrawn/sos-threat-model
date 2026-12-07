//! Bonk's state: the two paddles, the ball, its two ways and the two scores, and its bytes.
//! `records/briefs/139`, decided 2: a type of its own with private fields, its bytes a
//! fixed count, [`STATE_LEN`], and `read` total.
//!
//! Every run of [`STATE_LEN`] bytes is a state, the pattern the stage is filled with among
//! them: [`Bonk::read`] brings each byte inside by its field's own type
//! ([`super::court`]), so there is nothing to refuse (`programs.md`, "Bonk"). The bytes, in
//! order: the left paddle's top row, the right paddle's, the ball's column less one, its
//! row, its way across, nought left and one right, its way up or down, nought up and one
//! down, the left score and the right score.

use super::court::{Across, BallColumn, BallRow, Paddle, Score, UpDown};

/// How many bytes Bonk's state is: a byte for each of its eight fields.
pub const STATE_LEN: usize = 8;

/// Bonk's state: everything its step goes on from. Its fields are seen by the module's own
/// files, its step and its rows, and by nothing outside it, where only [`Bonk::START`],
/// [`Bonk::read`] and the step make one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bonk {
    pub(super) left: Paddle,
    pub(super) right: Paddle,
    pub(super) column: BallColumn,
    pub(super) row: BallRow,
    pub(super) across: Across,
    pub(super) updown: UpDown,
    pub(super) left_score: Score,
    pub(super) right_score: Score,
}

impl Bonk {
    /// A new game: both paddles in the middle, no points, and the ball served towards the
    /// left as after no points, up.
    pub const START: Bonk = Bonk {
        left: Paddle::MIDDLE,
        right: Paddle::MIDDLE,
        column: BallColumn::SERVE_LEFT,
        row: BallRow::SERVE_UP,
        across: Across::Left,
        updown: UpDown::Up,
        left_score: Score::NONE,
        right_score: Score::NONE,
    };

    /// The state these bytes are. Total: every run of [`STATE_LEN`] bytes is one, each
    /// byte brought inside the court by its field's type.
    pub fn read(bytes: &[u8; STATE_LEN]) -> Bonk {
        let [left, right, column, row, across, updown, left_score, right_score] = *bytes;
        Bonk {
            left: Paddle::of(left),
            right: Paddle::of(right),
            column: BallColumn::of(column),
            row: BallRow::of(row),
            across: Across::of(across),
            updown: UpDown::of(updown),
            left_score: Score::of(left_score),
            right_score: Score::of(right_score),
        }
    }

    /// Its bytes, in the order [`Bonk::read`] reads them.
    pub fn encode(&self) -> [u8; STATE_LEN] {
        [
            self.left.byte(),
            self.right.byte(),
            self.column.byte(),
            self.row.byte(),
            self.across.byte(),
            self.updown.byte(),
            self.left_score.byte(),
            self.right_score.byte(),
        ]
    }

    /// The left paddle.
    pub const fn left(&self) -> Paddle {
        self.left
    }

    /// The right paddle.
    pub const fn right(&self) -> Paddle {
        self.right
    }

    /// The ball's column.
    pub const fn column(&self) -> BallColumn {
        self.column
    }

    /// The ball's row.
    pub const fn row(&self) -> BallRow {
        self.row
    }

    /// The ball's way across.
    pub const fn across(&self) -> Across {
        self.across
    }

    /// The ball's way up or down.
    pub const fn updown(&self) -> UpDown {
        self.updown
    }

    /// The left player's score.
    pub const fn left_score(&self) -> Score {
        self.left_score
    }

    /// The right player's score.
    pub const fn right_score(&self) -> Score {
        self.right_score
    }

    /// Whether the game is over: a score is nine.
    pub const fn won(&self) -> bool {
        self.left_score.won() || self.right_score.won()
    }
}
