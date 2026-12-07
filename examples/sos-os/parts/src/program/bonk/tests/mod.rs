//! Bonk's tests: its state and bytes, its step, its rows, whole games and a long rally.

extern crate alloc;

use super::*;
use crate::input::Input;

mod game;
mod rally;
mod rows;
mod state;
mod step;

/// A small generator, apart from the code.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[0]
    }

    fn bytes(&mut self) -> [u8; STATE_LEN] {
        core::array::from_fn(|_| self.byte())
    }

    /// Keys of a drawn count, each one of Bonk's keys more often than not.
    fn keys(&mut self) -> Input {
        let count = usize::try_from(self.next() % 17).unwrap();
        let typed: alloc::vec::Vec<u8> = (0..count)
            .map(|_| match self.next() % 8 {
                0 => b'w',
                1 => b's',
                2 => b'o',
                3 => b'l',
                4 => {
                    // A new game now and then: about once in a hundred periods.
                    if self.next().is_multiple_of(128) {
                        b'n'
                    } else {
                        b'w'
                    }
                }
                _ => self.byte(),
            })
            .collect();
        Input::of(&typed).unwrap()
    }
}

/// A state written out field by field, each as the game says it: the paddles' top rows, the
/// ball's column of the court (one to seventy-four) and row, its ways, and the scores.
fn at(
    left: usize,
    right: usize,
    (column, row): (usize, usize),
    across: Across,
    updown: UpDown,
    (left_score, right_score): (usize, usize),
) -> Bonk {
    let byte = |n: usize| u8::try_from(n).unwrap();
    assert!(left <= COURT_ROWS - PADDLE_LEN && right <= COURT_ROWS - PADDLE_LEN);
    assert!((1..COURT_COLUMNS - 1).contains(&column) && row < COURT_ROWS);
    assert!(left_score <= WIN && right_score <= WIN);
    Bonk {
        left: Paddle::of(byte(left)),
        right: Paddle::of(byte(right)),
        column: BallColumn::of(byte(column - 1)),
        row: BallRow::of(byte(row)),
        across,
        updown,
        left_score: Score::of(byte(left_score)),
        right_score: Score::of(byte(right_score)),
    }
}

/// The keys `typed`.
fn keys(typed: &[u8]) -> Input {
    Input::of(typed).unwrap()
}

/// Every field of `state` is inside the court: each paddle whole in it, the ball in a
/// column between the paddles and a row of it, and each score nine at most.
fn holds_inside(state: &Bonk) {
    assert!(state.left().top() + PADDLE_LEN <= COURT_ROWS, "{state:?}");
    assert!(state.right().top() + PADDLE_LEN <= COURT_ROWS, "{state:?}");
    let column = state.column().court_column();
    assert!((1..=COURT_COLUMNS - 2).contains(&column), "{state:?}");
    assert!(state.row().get() < COURT_ROWS, "{state:?}");
    assert!(state.left_score().get() <= WIN, "{state:?}");
    assert!(state.right_score().get() <= WIN, "{state:?}");
}

/// The rows of `state` as text, a line each.
fn text(state: &Bonk) -> alloc::vec::Vec<alloc::string::String> {
    state
        .rows()
        .iter()
        .map(|row| row.iter().map(|cell| char::from(cell.get())).collect())
        .collect()
}
