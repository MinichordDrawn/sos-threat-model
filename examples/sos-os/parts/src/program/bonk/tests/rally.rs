//! A long rally: `records/briefs/150`, decided 1, and what to build, 1. With paddles that
//! never miss, the ball meets each paddle in eight different rows, from each serve.

use super::*;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use Across::{Left, Right};
use UpDown::{Down, Up};

/// The keys that bring `paddle` towards its middle row being the ball's row `row`, as near
/// as the walls let it: `up` for each row up, `down` for each row down, three at most.
fn following(paddle: Paddle, row: usize, (up, down): (u8, u8)) -> Vec<u8> {
    let to = row.saturating_sub(1).min(COURT_ROWS - PADDLE_LEN);
    let top = paddle.top();
    let (key, rows) = if to < top {
        (up, top - to)
    } else {
        (down, to - top)
    };
    core::iter::repeat_n(key, rows.min(3)).collect()
}

/// The keys of a period in which both paddles follow the ball, so neither misses it.
fn never_missing(state: &Bonk) -> Input {
    let row = state.row().get();
    let mut typed = following(state.left(), row, (b'w', b's'));
    typed.extend(following(state.right(), row, (b'o', b'l')));
    keys(&typed)
}

/// The paddles met in a rally of `periods` from `serve`, in order, each with the ball's
/// row beside it: a paddle is met where the ball's way across turns.
fn meetings(serve: Bonk, periods: usize) -> Vec<(Across, usize)> {
    let mut state = serve;
    let mut met = Vec::new();
    for _ in 0..periods {
        let after = state.next(&never_missing(&state));
        assert_eq!(
            (after.left_score(), after.right_score()),
            (state.left_score(), state.right_score()),
            "a paddle that never misses gives no point"
        );
        if after.across() != state.across() {
            met.push((state.across(), state.row().get()));
        }
        state = after;
    }
    met
}

/// The four serves: towards each player, up and down.
fn serves() -> [Bonk; 4] {
    let serve = |column, row, across, updown| Bonk {
        column,
        row,
        across,
        updown,
        ..Bonk::START
    };
    [
        serve(BallColumn::SERVE_LEFT, BallRow::SERVE_UP, Left, Up),
        serve(BallColumn::SERVE_LEFT, BallRow::SERVE_DOWN, Left, Down),
        serve(BallColumn::SERVE_RIGHT, BallRow::SERVE_UP, Right, Up),
        serve(BallColumn::SERVE_RIGHT, BallRow::SERVE_DOWN, Right, Down),
    ]
}

/// From each serve, over a rally of thousands of periods, each paddle is met in eight
/// different rows: a crossing is no whole number of the rows the ball goes, so a paddle's
/// meetings walk the court.
#[test]
fn over_a_long_rally_from_each_serve_each_paddle_is_met_in_eight_different_rows() {
    for serve in serves() {
        let met = meetings(serve, 20_000);
        assert!(met.len() > 200, "{serve:?}: {}", met.len());
        for paddle in [Left, Right] {
            let rows: BTreeSet<usize> = met
                .iter()
                .filter(|(at, _)| *at == paddle)
                .map(|(_, row)| *row)
                .collect();
            assert_eq!(rows.len(), 8, "{serve:?}, {paddle:?}: {rows:?}");
        }
    }
}

/// The first meetings from the start, a serve up towards the left, worked out apart from
/// the code: a crossing is seventy-three periods, and the ball's row goes back on itself
/// every thirty, so from one meeting of a paddle to its next the row moves on by four.
#[test]
fn from_the_start_the_paddles_are_met_in_rows_written_here() {
    let met = meetings(Bonk::START, 37 + 7 * 73 + 1);
    assert_eq!(
        met,
        [
            (Left, 1),
            (Right, 12),
            (Left, 5),
            (Right, 8),
            (Left, 9),
            (Right, 4),
            (Left, 13),
            (Right, 0),
        ]
    );
}
