//! Bonk's step: from the state before and the period's keys, the state after.
//! `programs.md`, "Bonk"; `records/briefs/139`, decided 3, and `records/briefs/150`,
//! decided 3.
//!
//! The keys first, each in its order: `w` and `s` move the left paddle up and down a row,
//! `o` and `l` the right, a paddle at a wall stays, and `n` begins a new game; every other
//! byte does nothing. Then, unless a score is nine, the ball moves one cell each way. It
//! turns at the top and the bottom row. Beside a paddle and moving to it, it turns where the
//! paddle covers the row it is in or the row it moves to, so a ball that meets a paddle's
//! end corner to corner turns too; otherwise it is past the paddle, a point for the other
//! player, and it is served. Where it turns at a paddle, the row it is in chooses its way up
//! or down: above the paddle's middle row up, below it down, in it the way it had, a ball
//! met corner to corner above or below as its row is. Its row then moves by that way, by
//! the one function that moves a row, so it turns at a wall as anywhere else. So where a
//! player meets the ball decides where it goes. A serve begins in the middle and goes
//! towards the player who lost the point, up where the points so far are even and down
//! where they are odd; the point that makes nine is served too, and then the ball stays.
//!
//! Nothing in it is chance, and it reads nothing but its two arguments. Its one loop is over
//! the keys, at most sixteen; it has no index and no division, so it cannot panic or run on.

use super::court::{Across, BallColumn, BallRow, UpDown};
use super::state::Bonk;
use crate::input::Input;

impl Bonk {
    /// The state after a period handed `keys`: the keys in their order, then the ball.
    pub fn next(&self, keys: &Input) -> Bonk {
        keys.typed()
            .fold(*self, |state, key| state.keyed(*key))
            .ball_moved()
    }

    /// The state after one key.
    fn keyed(self, key: u8) -> Bonk {
        match key {
            b'w' => Bonk {
                left: self.left.up(),
                ..self
            },
            b's' => Bonk {
                left: self.left.down(),
                ..self
            },
            b'o' => Bonk {
                right: self.right.up(),
                ..self
            },
            b'l' => Bonk {
                right: self.right.down(),
                ..self
            },
            b'n' => Bonk::START,
            _ => self,
        }
    }

    /// The state after the ball's move: none where the game is won.
    fn ball_moved(self) -> Bonk {
        if self.won() {
            return self;
        }
        let (row, updown) = self.row.moved(self.updown);
        if let Some(column) = self.column.ahead(self.across) {
            return Bonk {
                column,
                row,
                updown,
                ..self
            };
        }
        let paddle = match self.across {
            Across::Left => self.left,
            Across::Right => self.right,
        };
        if paddle.covers(self.row.get()) || paddle.covers(row.get()) {
            let across = self.across.turned();
            // The paddle chooses the way, by the row the ball is in beside it; the row then
            // moves by that way, so a ball sent to a wall from the row against it turns there.
            let (row, updown) = self.row.moved(paddle.sends(self.row, self.updown));
            // Seventy-four columns: the one back from a paddle is always there.
            let column = self.column.ahead(across).unwrap_or(self.column);
            Bonk {
                column,
                row,
                across,
                updown,
                ..self
            }
        } else {
            self.point()
        }
    }

    /// The state after the ball goes past the paddle it moves to: a point for the other
    /// player, and the serve towards the one who lost it.
    fn point(self) -> Bonk {
        let scored = match self.across {
            Across::Left => Bonk {
                right_score: self.right_score.added(),
                ..self
            },
            Across::Right => Bonk {
                left_score: self.left_score.added(),
                ..self
            },
        };
        let points = scored
            .left_score
            .get()
            .saturating_add(scored.right_score.get());
        let (row, updown) = if points & 1 == 0 {
            (BallRow::SERVE_UP, UpDown::Up)
        } else {
            (BallRow::SERVE_DOWN, UpDown::Down)
        };
        let column = match self.across {
            Across::Left => BallColumn::SERVE_LEFT,
            Across::Right => BallColumn::SERVE_RIGHT,
        };
        Bonk {
            column,
            row,
            updown,
            ..scored
        }
    }
}
